use argon2::{
    password_hash::{
        Error as PasswordError, PasswordHash, PasswordHasher, PasswordVerifier, SaltString,
    },
    Argon2,
};
use axum::{
    extract::State,
    http::{header, HeaderMap, HeaderValue, StatusCode},
    routing::post,
    Json, Router,
};
use rand_core::{OsRng, RngCore};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, MutexGuard},
    time::{Duration, Instant},
};
use tokio::sync::Semaphore;
use tower_http::services::ServeDir;

const SESSION_COOKIE: &str = "vector_valley_session";
const SESSION_TTL: Duration = Duration::from_secs(8 * 60 * 60);

type ApiError = (StatusCode, Json<ErrRes>);

struct AppState {
    db: Mutex<Connection>,
    sessions: Mutex<HashMap<String, Session>>,
    auth_slots: Semaphore,
}

struct Session {
    user_id: i64,
    expires_at: Instant,
}

#[derive(Deserialize)]
struct AuthReq {
    username: String,
    password: String,
}

#[derive(Serialize)]
struct AuthRes {
    user_id: i64,
    pos_x: f32,
    pos_y: f32,
    distance_walked: f64,
    garden: Option<String>,
}

#[derive(Serialize)]
struct ErrRes {
    error: String,
}

#[derive(Deserialize)]
struct SaveReq {
    pos_x: f32,
    pos_y: f32,
    distance_walked: f64,
    garden: Option<String>,
}

fn api_error(status: StatusCode, message: &str) -> ApiError {
    (
        status,
        Json(ErrRes {
            error: message.to_string(),
        }),
    )
}

fn internal_error(error: impl std::fmt::Display) -> ApiError {
    eprintln!("{error}");
    api_error(
        StatusCode::INTERNAL_SERVER_ERROR,
        "Terjadi kesalahan server.",
    )
}

fn lock<T>(mutex: &Mutex<T>) -> Result<MutexGuard<'_, T>, ApiError> {
    mutex.lock().map_err(internal_error)
}

fn hash_password(password: &str) -> Result<String, PasswordError> {
    let salt = SaltString::generate(&mut OsRng);
    Ok(Argon2::default()
        .hash_password(password.as_bytes(), &salt)?
        .to_string())
}

fn migrate_passwords(conn: &mut Connection) -> Result<(), Box<dyn std::error::Error>> {
    conn.pragma_update(None, "secure_delete", true)?;
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let legacy = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM pragma_table_info('users') WHERE name = 'password')",
        [],
        |row| row.get::<_, bool>(0),
    )?;
    if legacy {
        tx.execute_batch("ALTER TABLE users RENAME COLUMN password TO password_hash;")?;
        let accounts = {
            let mut stmt = tx.prepare("SELECT id, password_hash FROM users")?;
            let rows = stmt.query_map([], |row| {
                Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
            })?;
            rows.collect::<Result<Vec<_>, _>>()?
        };
        for (id, password) in accounts {
            let hash = hash_password(&password).map_err(|error| error.to_string())?;
            tx.execute(
                "UPDATE users SET password_hash = ?1 WHERE id = ?2",
                params![hash, id],
            )?;
        }
    }
    tx.commit()?;
    Ok(())
}

// Migrasi statistik pemain secara idempoten.
fn migrate_stats(conn: &mut Connection) -> rusqlite::Result<()> {
    // Memulai transaksi untuk menjaga konsistensi database.
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;

    // Memeriksa apakah kolom distance_walked sudah tersedia.
    let has_column = tx.query_row(
        "SELECT EXISTS(
            SELECT 1
            FROM pragma_table_info('player_saves')
            WHERE name = 'distance_walked'
        )",
        [],
        |row| row.get::<_, bool>(0),
    )?;

    // Menjalankan migrasi hanya jika kolom belum tersedia.
    if !has_column {
        tx.execute_batch(include_str!("../../migrations/02_add_stats.sql"))?;
    }

    let installed = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM pragma_table_info('player_saves') WHERE name='garden')",
        [],
        |r| r.get::<_, bool>(0),
    )?;
    if !installed {
        tx.execute_batch(include_str!("../../migrations/03_garden.sql"))?;
    }
    // Menyelesaikan transaksi.
    tx.commit()?;

    // Menampilkan informasi status migrasi.
    if has_column {
        println!("Migrasi statistik: kolom distance_walked sudah ada.");
    } else {
        println!("Migrasi statistik: kolom distance_walked berhasil ditambahkan.");
    }

    Ok(())
}

fn resolve_paths() -> (PathBuf, PathBuf) {
    // Paket Windows boleh dibuka dari direktori kerja mana pun.
    if let Ok(executable) = std::env::current_exe() {
        if let Some(root) = executable.parent() {
            if root.join("public/index.html").is_file() && root.join("server").is_dir() {
                return (root.join("server/game.db"), root.join("public"));
            }
        }
    }
    if Path::new("../public").is_dir() {
        (PathBuf::from("game.db"), PathBuf::from("../public"))
    } else {
        let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        (manifest_dir.join("game.db"), manifest_dir.join("../public"))
    }
}

#[tokio::main]
async fn main() {
    let (db_path, public_dir) = resolve_paths();
    let mut conn = Connection::open(&db_path).expect("Gagal membuka game.db");
    let init_sql = include_str!("../../migrations/01_init.sql");
    conn.execute_batch(init_sql)
        .expect("Gagal menjalankan migrasi SQLite");
    migrate_passwords(&mut conn).expect("Gagal menjalankan migrasi kata sandi");
    migrate_stats(&mut conn).expect("Gagal menjalankan migrasi statistik");

    let state = Arc::new(AppState {
        db: Mutex::new(conn),
        sessions: Mutex::new(HashMap::new()),
        auth_slots: Semaphore::new(2),
    });
    let app = Router::new()
        .route("/api/login", post(login_or_register))
        .route("/api/save", post(save_progress))
        .nest_service("/", ServeDir::new(&public_dir))
        .with_state(state);

    // Gunakan port lokal lain jika port 3000 sedang dipakai.
    let listener = match tokio::net::TcpListener::bind("127.0.0.1:3000").await {
        Ok(socket) => socket,
        Err(error) if error.kind() == std::io::ErrorKind::AddrInUse => {
            tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap()
        }
        Err(error) => panic!("Gagal membuka server lokal: {error}"),
    };
    let url = format!("http://{}/", listener.local_addr().unwrap());
    println!("Database SQLite: {}", db_path.display());
    println!("Folder statis: {}", public_dir.display());
    println!("Vector Valley  |  {url}");
    println!("Biarkan jendela ini terbuka selama bermain. Tekan Ctrl+C untuk berhenti.");
    #[cfg(target_os = "windows")]
    if !std::env::args().any(|arg| arg == "--no-browser") {
        // Buka URL melalui aplikasi bawaan Windows.
        let _ = std::process::Command::new("explorer.exe").arg(&url).spawn();
    }
    axum::serve(listener, app).await.unwrap();
}

fn session_token(headers: &HeaderMap) -> Option<&str> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|cookies| cookies.split(';'))
        .filter_map(|cookie| cookie.trim().split_once('='))
        .find_map(|(name, value)| (name == SESSION_COOKIE).then_some(value))
}

fn find_user(conn: &Connection, username: &str) -> rusqlite::Result<Option<(i64, String)>> {
    conn.query_row(
        "SELECT id, password_hash FROM users WHERE username = ?1",
        [username],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
    .optional()
}

fn authenticate(db: &Mutex<Connection>, req: AuthReq) -> Result<AuthRes, ApiError> {
    let username = req.username.trim();
    let existing = {
        let conn = lock(db)?;
        find_user(&conn, username).map_err(internal_error)?
    };
    let (user_id, stored_hash) = match existing {
        Some(user) => user,
        None => {
            let hash = hash_password(&req.password).map_err(internal_error)?;
            let conn = lock(db)?;
            conn.execute(
                "INSERT INTO users (username, password_hash) VALUES (?1, ?2) ON CONFLICT(username) DO NOTHING",
                params![username, hash],
            ).map_err(internal_error)?;
            find_user(&conn, username)
                .map_err(internal_error)?
                .ok_or_else(|| internal_error("Akun tidak ditemukan setelah registrasi"))?
        }
    };
    let parsed_hash = PasswordHash::new(&stored_hash).map_err(internal_error)?;
    match Argon2::default().verify_password(req.password.as_bytes(), &parsed_hash) {
        Ok(()) => (),
        Err(PasswordError::Password) => {
            return Err(api_error(
                StatusCode::UNAUTHORIZED,
                "Kata sandi untuk akun ini salah.",
            ))
        }
        Err(error) => return Err(internal_error(error)),
    }

    let conn = lock(db)?;
    conn.execute(
        "INSERT OR IGNORE INTO player_saves (user_id) VALUES (?1)",
        [user_id],
    )
    .map_err(internal_error)?;

    // Membaca posisi dan statistik yang tersimpan.
    let (pos_x, pos_y, distance_walked, garden) = conn
        .query_row(
            "SELECT pos_x, pos_y, distance_walked, garden
            FROM player_saves
            WHERE user_id = ?1",
            [user_id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .map_err(internal_error)?;

    // Mengirim progres pemain ke frontend.
    Ok(AuthRes {
        user_id,
        pos_x,
        pos_y,
        distance_walked,
        garden,
    })
}

async fn login_or_register(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<AuthReq>,
) -> Result<(HeaderMap, Json<AuthRes>), ApiError> {
    if req.username.trim().is_empty() || req.password.is_empty() {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "Nama pengguna dan kata sandi wajib diisi.",
        ));
    }
    let auth_state = Arc::clone(&state);
    let response = tokio::task::spawn_blocking(move || {
        let _permit = auth_state.auth_slots.try_acquire().map_err(|_| {
            api_error(
                StatusCode::SERVICE_UNAVAILABLE,
                "Server sedang sibuk. Coba login lagi.",
            )
        })?;
        authenticate(&auth_state.db, req)
    })
    .await
    .map_err(internal_error)??;

    let mut random = [0; 32];
    OsRng.try_fill_bytes(&mut random).map_err(internal_error)?;
    let token = SaltString::encode_b64(&random)
        .map_err(internal_error)?
        .to_string();
    let mut response_headers = HeaderMap::new();
    let cookie = format!(
        "{SESSION_COOKIE}={token}; Path=/; HttpOnly; SameSite=Strict; Max-Age={}",
        SESSION_TTL.as_secs(),
    );
    response_headers.insert(
        header::SET_COOKIE,
        HeaderValue::from_str(&cookie).map_err(internal_error)?,
    );
    response_headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));

    let mut sessions = lock(&state.sessions)?;
    let now = Instant::now();
    sessions.retain(|_, session| session.expires_at > now);
    if let Some(previous) = session_token(&headers) {
        sessions.remove(previous);
    }
    sessions.insert(
        token,
        Session {
            user_id: response.user_id,
            expires_at: now + SESSION_TTL,
        },
    );
    Ok((response_headers, Json(response)))
}

async fn save_progress(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<SaveReq>,
) -> Result<&'static str, ApiError> {
    let user_id = {
        let sessions = lock(&state.sessions)?;
        session_token(&headers)
            .and_then(|token| sessions.get(token))
            .filter(|session| session.expires_at > Instant::now())
            .map(|session| session.user_id)
            .ok_or_else(|| {
                api_error(
                    StatusCode::UNAUTHORIZED,
                    "Sesi berakhir. Silakan login kembali.",
                )
            })?
    };

    if req.garden.as_ref().is_some_and(|g| g.len() > 16384) {
        return Err(api_error(StatusCode::BAD_REQUEST, "Progres terlalu besar."));
    }
    // Validasi statistik jarak tempuh pemain.
    if !req.distance_walked.is_finite() || req.distance_walked < 0.0 {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "Jarak tempuh harus berupa angka nonnegatif yang valid.",
        ));
    }

    let conn = lock(&state.db)?;

    // Menyimpan posisi dan statistik pemain ke SQLite.
    let affected = conn
        .execute(
            "UPDATE player_saves
        SET pos_x = ?1,
            pos_y = ?2,
            distance_walked = ?3,
            garden = COALESCE(?5, garden),
            updated_at = CURRENT_TIMESTAMP
        WHERE user_id = ?4",
            params![
                req.pos_x,
                req.pos_y,
                req.distance_walked,
                user_id,
                req.garden
            ],
        )
        .map_err(internal_error)?;
    if affected == 0 {
        return Err(api_error(
            StatusCode::NOT_FOUND,
            "Progres tersimpan untuk akun ini tidak ditemukan.",
        ));
    }
    Ok("OK")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn garden_migration_preserves_existing_saves() -> rusqlite::Result<()> {
        let mut db = Connection::open_in_memory()?;
        db.execute_batch(include_str!("../../migrations/01_init.sql"))?;
        db.execute_batch(
            "INSERT INTO users(id,username,password_hash) VALUES(1,'test','test');
            INSERT INTO player_saves(user_id,pos_x,pos_y) VALUES(1,41,122);",
        )?;
        migrate_stats(&mut db)?;
        db.execute(
            "UPDATE player_saves SET distance_walked=12.5, garden=?1",
            [r#"{"phase":"portal"}"#],
        )?;
        migrate_stats(&mut db)?;
        let row: (f64, f64, f64, String) = db.query_row(
            "SELECT pos_x,pos_y,distance_walked,garden FROM player_saves WHERE user_id=1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )?;
        assert_eq!(row, (41., 122., 12.5, r#"{"phase":"portal"}"#.to_string()));
        Ok(())
    }
}
