# Vector Valley — Garden Adventure

> **Explore the garden. Dodge the cats. Find the cheese.**  
> Petualangan pixel art yang menghidupkan konsep Aljabar Linear melalui permainan interaktif.


## Langsung bermain

Ekstrak semua isi ZIP ke satu folder yang bisa ditulisi. Pilih salah satu mode.

- **Windows 10/11 x64 dengan SQLite** — Klik dua kali `Vector-Valley.exe`. Browser akan terbuka. Jika perlu, buka alamat yang tercetak di terminal. Masuk dengan akun sebelumnya atau isi nama baru dan kata sandi khusus game untuk membuat akun. Klik **Simpan ke SQLite** sebelum keluar. Biarkan terminal terbuka selama bermain. Tutup dengan Ctrl+C.
- **Main langsung di browser** — Buka `Main-Offline.html` di Chrome atau Edge. Klik **Simpan di browser** untuk menyimpan progres pada browser, profil dan lokasi file yang sama. Mode ini memiliki satu slot lokal terpisah dari akun SQLite.

Kedua mode memakai WASM yang sudah dikompilasi. Untuk menguji database tugas, gunakan mode SQLite. Aset dan server saling membutuhkan, jadi pertahankan susunan folder.

### Jika mengedit kode

- Setelah mengubah Rust di `game_wasm`, jalankan `wasm-pack build --target web --out-dir ../public/pkg` dari folder tersebut.
- Untuk menjalankan kode server terbaru, gunakan `cargo run --locked` di `server`. Untuk memperbarui EXE di Windows, hentikan game, jalankan `cargo build --release --locked` di `server` dan salin `target/release/server.exe` menjadi `Vector-Valley.exe` di folder utama.
- Setelah mengubah tampilan atau WASM, jalankan `python scripts/offline.py` dari folder utama untuk memperbarui HTML mandiri.

## Tentang Proyek

Vector Valley — Garden Adventure merupakan pengembangan starter kit praktikum Aljabar Linear Bab 3 menjadi game petualangan bertema kebun. Pemain mengendalikan seekor tikus untuk mencari keju, melewati lantai es dan zona angin, serta menghindari dua kucing penjaga. Game menggabungkan matematika vektor Euclidean, rendering pixel art bergaya GBA, WebAssembly, dan penyimpanan progres berbasis SQLite.

| Informasi | Keterangan |
|---|---|
| Mata kuliah | Aljabar Linear (Praktikum) — 25TI2103 |
| Materi | Bab 3: Ruang Vektor Euclidean — Howard Anton |
| Kelas / kelompok | 2B / B7 — Konco Konco Adudu |
| Program studi | D4 Teknik Informatika, Politeknik Negeri Bandung |
| Starter kit | [kyeiki/25ti2103-alin](https://github.com/kyeiki/25ti2103-alin) |
| Penyusun starter kit | Muhammad Rizqi Sholahuddin |

## Level 1 — The Forbidden Garden

Ambil keju, lanjutkan atau lewati komik, lalu dekati portal dan tekan **E**. Cari empat kristal, pedang dan perisai. Di papan sebelah timur kolam, tekan **E** untuk membangun jembatan. Ambil pelontar, usir dua kucing dan masuk portal terakhir dengan **E**. Spasi untuk menebas, Q untuk melontar, Shift untuk berlindung dan Esc untuk jeda. Tombol V menampilkan vektor. Gunakan **Simpan ke SQLite** sebelum keluar.

| Konsep | Implementasi dan cara memeriksa |
|---|---|
| Posisi, norm dan kecepatan | Di `garden.rs`, `State::tick` menghitung p baru = p + v. Arah (1,1) dibagi √2 sebelum dikali laju 0,076 tile per tick. Bandingkan norm saat bergerak lurus dan diagonal di tanah biasa. |
| Pandangan dan penghalang | `Cat::tick` memakai `trainer_can_see` dari `linalg.rs`. Hasil dot dua arah satuan harus mencapai cos(FOV/2). Fungsi `clear` menguji jalur melalui semak dan dinding. |
| Proyeksi | `slide` memakai `slide_along_wall`. Saat v = (2,3) dan n = (1,0), hasil v − ((v·n)/(n·n))n adalah (0,3). Coba tekan dua tombol arah ke pagar. |
| Pusaran | `current` menormalkan selisih posisi terhadap (15,7) menjadi u. Arah putaran (−uy,ux) dipadukan dengan tarikan −u. Dorongan lebih kecil dari laju jalan. Uji dengan bergerak ke luar kolam. |
| Kamera | Di `public/garden-art.js`, `project` memetakan selisih terhadap kamera ke (120 + 16dx − 3dy, 80 + 12dy). Tabrakan tetap dihitung dalam tile. |
| Basis dan span | Di `basis.rs`, kolom a,b merentang seluruh bidang jika nilai absolut ax·by − ay·bx melebihi 10⁻⁶. A dan B segaris sehingga hanya merentang garis. |
| Aturan Cramer | `coordinates_in_basis` membagi det(t,b) dan det(a,t) dengan det(a,b). Untuk t = (4,2), det(C,D) = −2. Maka 3C + D = t. Menukar kolom menjadi D,C memberi koordinat (1,3). Coba keduanya lewat `Garden::unlock`. |

Jalankan `cargo test --locked` di `game_wasm` dan `server`. Uji `entrance_to_exit` memainkan satu rute hingga tamat. Server memeriksa skema sebelum menjalankan migrasi 02 dan 03. Kolom `garden` menyimpan fase cerita dan keadaan dunia, termasuk checkpoint dan inventori. Simpan, restart server, lalu login ulang untuk memeriksa hasilnya.

## Fitur Gameplay & Desain

| Fitur | Deskripsi |
|---|---|
| Karakter tikus | Sprite pixel art 16×16 dengan tampilan arah hadap. |
| Pencarian keju | Pemain menjelajahi kebun; HUD memberi notifikasi ketika mendekati keju. |
| Dua kucing penjaga | Kucing patroli bergerak bolak-balik dan kucing kedua menjaga area dengan sudut pandang berbeda. |
| Lantai es | Momentum dipertahankan saat input dilepas; perubahan arah berlangsung bertahap. |
| Wind Zone | Zona angin memberi dorongan tambahan ke arah kanan. |
| Sliding collision | Karakter meluncur mengikuti permukaan dinding tanpa menembusnya. |
| Line-of-Sight | Deteksi berdasarkan jarak dan sudut pandang; pemain yang tertangkap kembali ke titik awal. |
| Visualisasi vektor | Garis arah dan area pandang dapat ditampilkan atau disembunyikan. |
| Peta kebun | Latar PPM, sprite berpalet warna, arena 18×12 tile dan kamera pada framebuffer 240×160 piksel. |
| Kontrol interaktif | Tombol jeda, HUD koordinat, status permainan, serta D-pad virtual. |
| Persistensi | Login dan Save & Load posisi melalui API; frontend mendukung statistik `distance_walked` jika dikirim backend. |

## Pengembangan Visual dan Antarmuka

- Latar kebun menggunakan aset PPM yang dirender melalui framebuffer berukuran 240×160 piksel.
- Sprite berbasis palet warna lokal, dengan variasi arah hadap dan animasi kucing berjalan.
- Kamera mengikuti posisi pemain pada dunia yang lebih besar dari viewport.
- Efek tertangkap berupa karakter membeku dan berkedip sebelum kembali ke titik awal.
- Panel permainan bertema hijau dan krem, dengan HUD koordinat, status deteksi, status medan dan petunjuk penemuan keju.
- Tombol visualisasi vektor dan jeda/lanjut, serta kontrol arah virtual untuk perangkat layar sentuh.

## Kontrol

| Tombol | Aksi |
|---|---|
| W / Panah atas | Atas |
| A / Panah kiri | Kiri |
| S / Panah bawah | Bawah |
| D / Panah kanan | Kanan |
| V | Tampilkan/sembunyikan visualisasi vektor |
| P | Jeda/lanjutkan permainan |
| D-pad virtual | Kontrol arah pada perangkat layar sentuh |
| Simpan ke SQLite | Simpan progres permainan |

## Implementasi Aljabar Linear

Enam fungsi utama berada di `game_wasm/src/linalg.rs`.

| Fungsi | Konsep | Penerapan |
|---|---|---|
| `dot()` | Hasil kali titik | Sudut pandang NPC |
| `norm()` | Panjang vektor Euclidean | Jarak pemain dan kecepatan |
| `normalize()` | Vektor satuan | Arah gerak dengan kecepatan konsisten |
| `project_onto()` | Proyeksi ortogonal | Komponen kecepatan normal dinding |
| `slide_along_wall()` | Pengurangan proyeksi | Gerak sejajar dinding |
| `trainer_can_see()` | Norma dan dot product | Deteksi pemain dalam FOV |

Rumus utama:

- Dot product: $u \cdot v = u_xv_x + u_yv_y$
- Norma: $\|v\| = \sqrt{v_x^2+v_y^2}$
- Normalisasi: $\hat{v}=v/\|v\|$; gunakan vektor nol jika norma kurang dari $10^{-6}$.
- Proyeksi: $\mathrm{proj}_a(v)=\frac{v\cdot a}{a\cdot a}a$
- Sliding: $v_{\mathrm{slide}}=v-\mathrm{proj}_n(v)$

## Tantangan Modifikasi Vektor

Keempat opsi berikut terdapat pada source UI Kebun yang dikembangkan:

| Opsi | Implementasi |
|---|---|
| 1 — Wind Zone | Penambahan vektor angin $w=(0.8,0)$ pada kecepatan pemain di tile 3. |
| 2 — NPC Trainer Patroli | Kucing bergerak antara (152, 96) dan (208, 96) dengan normalisasi vektor selisih dan laju 0.45. |
| 3 — Custom Map & Obstacle | Arena 18×12 tile dengan es, dinding, zona angin, serta dua penjaga dengan FOV 60° dan 90° (jangkauan 72 dan 64 piksel). |
| 4 — Visualisasi Vektor / Sprite | Sprite tikus, kucing dan keju, latar kebun serta visualisasi arah dan FOV yang dapat diaktifkan/dinonaktifkan. |

Interpolasi kecepatan pada lantai es menggunakan $v_{baru}=v+0.1(v_{target}-v)$ saat terdapat input. Deteksi penjaga menggunakan syarat jarak dan dot product antara vektor arah ternormalisasi.

### Pengembangan tambahan berbasis vektor

Empat opsi di atas merupakan kategori resmi tantangan jobsheet. Di luar kategori tersebut, terdapat beberapa penerapan dan pengembangan pendukung:

| Fitur tambahan | Penerapan |
|---|---|
| Momentum lantai es | Interpolasi vektor kecepatan dan pemeliharaan momentum tanpa input. |
| Sliding collision | Proyeksi ortogonal untuk mempertahankan gerak sejajar dinding. |
| Deteksi dua penjaga | Norma Euclidean dan dot product untuk menentukan jarak serta sudut pandang. |
| Indikator jarak menuju keju | Norma vektor selisih antara posisi pemain dan posisi keju. |
| HUD kecepatan dan medan | Informasi posisi, komponen kecepatan, kelajuan, serta kondisi medan. |
| Kamera mengikuti pemain | Penyesuaian koordinat dunia terhadap viewport 240×160 piksel. |
| Respawn dan efek tertangkap | Pemain berkedip sebelum kembali ke posisi awal (32, 112). |
| Statistik jarak tempuh | Akumulasi panjang perpindahan pemain pada frontend jika backend mendukung `distance_walked`. |
| Kontrol visual interaktif | Pengaturan tampilan vektor dan FOV, jeda/lanjut, serta D-pad virtual. |

Momentum es, sliding collision, dan deteksi dasar merupakan mekanisme starter yang didukung oleh implementasi fungsi matematika; fitur lainnya memperluas pengalaman permainan pada source UI Kebun.

## Teknologi & Arsitektur

```mermaid
flowchart LR
    A[Input pemain / HTML Canvas] --> B[Rust + WebAssembly]
    B --> C[Operasi vektor dan game engine]
    C --> A
    A -->|Login / Save| D[Axum REST API]
    D <--> E[(SQLite game.db)]
```

Rust menangani logika permainan dan rendering framebuffer, WebAssembly menjalankannya di browser, HTML/CSS/JavaScript menyediakan antarmuka, sedangkan Axum dan SQLite menangani autentikasi dan penyimpanan progres.

## Struktur Proyek

```text
├── game_wasm/
│   ├── Cargo.toml
│   └── src/
│       ├── linalg.rs       # Operasi vektor dan unit test
│       ├── lib.rs          # Game engine dan modifikasi gameplay
│       ├── art.rs          # Sprite dan aset visual
│       └── art/
│           └── kebun.ppm   # Latar kebun
├── migrations/
│   ├── 01_init.sql
│   └── 02_add_stats.sql    # Migrasi statistik pemain
├── public/
│   ├── index.html          # UI, HUD, kontrol, API client
│   └── pkg/                # Hasil build WASM
├── server/
│   ├── Cargo.toml
│   ├── src/main.rs         # Backend Axum
│   └── game.db             # Database lokal hasil pengujian
├── docs/                   # Panduan dan jobsheet
└── README.md
```

## Cara Menjalankan

### Prasyarat

- Rust dan Cargo, Git, browser modern, serta C/C++ Build Tools sesuai sistem operasi.
- Target WebAssembly dan wasm-pack.
- Panduan tambahan: [PANDUAN_INSTALASI.md](docs/PANDUAN_INSTALASI.md).

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-pack
```

### 1. Clone repository kelompok

```bash
git clone https://github.com/alfnaazzh/tubes-alin-034-035-060.git
cd tubes-alin-034-035-060
```

Jika menggunakan ZIP pengumpulan, ekstrak dan buka terminal di root proyek sebagai pengganti langkah clone.

### 2. Jalankan unit test

```bash
cd game_wasm
cargo test
```

Target pengujian: `test result: ok. 3 passed; 0 failed` dengan blok unit test asli.

### 3. Build WebAssembly

```bash
wasm-pack build --target web --out-dir ../public/pkg
```

Ulangi build setiap kali kode Rust atau aset yang disertakan dalam WASM berubah.

### 4. Jalankan server

```bash
cd ../server
cargo run
```

Buka **[http://127.0.0.1:3000](http://127.0.0.1:3000)**, login menggunakan akun uji, dan mulai bermain. Untuk menghentikan server, tekan `Ctrl+C`.

## Penyimpanan Progres

Frontend menggunakan `/api/login` dan `/api/save` untuk memuat dan menyimpan posisi. Dukungan jarak tempuh pada HUD dan payload penyimpanan aktif ketika respons backend menyediakan `distance_walked` berupa angka. Database final harus menyertakan migrasi statistik, akun uji, dan progres pemain; gunakan akun uji khusus, bukan kredensial pribadi. Starter kit menggunakan hash password Argon2id.

## Pengujian

| Pengujian | Kriteria keberhasilan |
|---|---|
| `test_dot_and_norm` | Dot product, norma dan normalisasi nol benar |
| `test_projection_and_slide` | Proyeksi dan sliding benar, termasuk vektor nol |
| `test_trainer_los` | Deteksi jarak dan FOV sesuai kasus uji |
| Gameplay | Sliding, es, angin, patroli, visualisasi dan respawn bekerja |
| Persistensi | Posisi dan statistik kembali setelah save, restart dan login ulang |

Log server yang tersedia menunjukkan kompilasi berhasil dan server aktif pada `http://127.0.0.1:3000`. Kode `STATUS_CONTROL_C_EXIT` setelah `Ctrl+C` menunjukkan penghentian proses secara manual, bukan kegagalan kompilasi. Jalankan kembali seluruh pengujian pada versi terintegrasi sebelum pengumpulan.

## Tim Pengembang — B7 Konco Konco Adudu

| Nama | Kontribusi utama |
|---|---|
| Alfina Azizah Anggrhaeni | Migrasi SQLite, backend dan persistensi. |
| Alia Ardani | Implementasi vektor Euclidean, unit test, build WASM, pengujian gameplay awal, kontribusi pada aset visual dan antarmuka game. |
| Nazwa Rizqika Azzahra | Modifikasi kreatif berbasis vektor dan pengembangan visual gameplay. |

## Kesimpulan Modifikasi Vektor

Vector Valley dikembangkan menjadi petualangan kebun dengan zona angin, kucing patroli, peta rintangan khusus, dan visualisasi vektor melalui sprite pixel art. Zona angin menggunakan penjumlahan vektor gaya, sedangkan pergerakan kucing patroli menerapkan vektor selisih dan normalisasi arah. Lantai es memanfaatkan interpolasi kecepatan dan dinding menggunakan proyeksi ortogonal, sementara deteksi dua penjaga menggunakan norma Euclidean serta dot product. Pengujian awal mendokumentasikan sliding, momentum es, Line-of-Sight dan pemulihan posisi melalui SQLite, sedangkan seluruh fitur tambahan perlu diuji kembali pada versi terintegrasi.

---

```text
 /\_/\ 
( ^.^ )
 > ^ <
```

**Vector Valley — Garden Adventure** · B7 Konco Konco Adudu · Aljabar Linear 2026

*Mathematics in motion, one vector at a time.*
