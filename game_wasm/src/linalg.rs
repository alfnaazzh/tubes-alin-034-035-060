use serde::{Deserialize, Serialize};
use std::f32::consts::PI;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub fn add(self, o: Vec2) -> Vec2 {
        Vec2::new(self.x + o.x, self.y + o.y)
    }

    pub fn sub(self, o: Vec2) -> Vec2 {
        Vec2::new(self.x - o.x, self.y - o.y)
    }

    pub fn scale(self, s: f32) -> Vec2 {
        Vec2::new(self.x * s, self.y * s)
    }

    /// TUGAS 1 (Bab 3.2): Menghitung hasil kali titik
    /// dua vektor dalam ruang Euclidean R².
    pub fn dot(self, other: Vec2) -> f32 {
        self.x * other.x + self.y * other.y
    }

    /// TUGAS 2 (Bab 3.2): Hitung norma Euclidean (panjang vektor) `||v||`.
    /// menggunakan akar kuadrat hasil kali titik.
    pub fn norm(self) -> f32 {
        self.dot(self).sqrt()
    }

    /// TUGAS 3 (Bab 3.2): Menghasilkan vektor satuan
    /// dengan perlindungan terhadap vektor nol.
    pub fn normalize(self) -> Vec2 {
        let magnitude = self.norm();

        // Mencegah pembagian dengan nol atau nilai sangat kecil.
        if magnitude < 1e-6 {
            return Vec2::new(0.0, 0.0);
        }

        self.scale(1.0 / magnitude)
    }

    /// TUGAS 4 (Bab 3.3): Proyeksikan vektor `u` (`self`) secara ortogonal pada vektor `a`.
    /// Rumus `proj_a(u) = ((u . a) / (a . a)) * a`
    /// Kembalikan `(0, 0)` jika `a . a` kurang dari `1e-12` untuk menghindari pembagian dengan nol.
    pub fn project_onto(self, a: Vec2) -> Vec2 {
        let denominator = a.dot(a);

        // Mencegah pembagian dengan nol atau nilai sangat kecil.
        if denominator < 1e-12 {
            return Vec2::new(0.0, 0.0);
        }
        let scalar = self.dot(a) / denominator;
        a.scale(scalar)
    }

    /// TUGAS 5 (Bab 3.3): Hitung kecepatan luncur dengan mengurangi komponen yang sejajar dengan vektor normal dinding.
    /// Rumus `v_slide = v - proj_normal(v)`
    pub fn slide_along_wall(self, wall_normal: Vec2) -> Vec2 {
        let projection = self.project_onto(wall_normal);
        self.sub(projection)
    }
}

/// TUGAS 6 (Bab 3.2): Deteksi pemain berdasarkan
/// jarak Euclidean dan sudut pandang Trainer.
pub fn trainer_can_see(
    trainer_pos: Vec2,
    trainer_dir: Vec2,
    player_pos: Vec2,
    range: f32,
    fov_degrees: f32,
) -> bool {
    // 1. Vektor dari posisi Trainer menuju pemain.
    let to_player = player_pos.sub(trainer_pos);

    // 2. Menghitung jarak Euclidean.
    let distance = to_player.norm();

    // 3. Pemain berada di luar jangkauan.
    if distance > range {
        return false;
    }

    // 4. Pemain berada sangat dekat dengan Trainer.
    if distance < 1e-6 {
        return true;
    }

    // 5. Normalisasi kedua vektor arah.
    let direction_to_player = to_player.normalize();
    let facing_direction = trainer_dir.normalize();

    // 6. Menghitung ambang sudut pandang.
    let half_fov_rad = fov_degrees * 0.5 * PI / 180.0;
    let cos_threshold = half_fov_rad.cos();

    // 7. Membandingkan dot product dengan ambang.
    facing_direction.dot(direction_to_player) >= cos_threshold
}

// ==========================================
// UJI UNIT (Jalankan cargo test)
// ==========================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dot_and_norm() {
        let u = Vec2::new(3.0, 4.0);
        let v = Vec2::new(-4.0, 3.0);
        assert!((u.norm() - 5.0).abs() < 1e-4);
        assert!(u.dot(v).abs() < 1e-4); // Ortogonal
        assert_eq!(Vec2::new(0.0, 0.0).normalize(), Vec2::new(0.0, 0.0));
    }

    #[test]
    fn test_projection_and_slide() {
        let vel = Vec2::new(2.0, 3.0);
        let wall_normal = Vec2::new(1.0, 0.0);
        let proj = vel.project_onto(wall_normal);
        assert!((proj.x - 2.0).abs() < 1e-4 && proj.y.abs() < 1e-4);

        let slide = vel.slide_along_wall(wall_normal);
        assert!(slide.x.abs() < 1e-4 && (slide.y - 3.0).abs() < 1e-4);
        assert_eq!(vel.project_onto(Vec2::new(0.0, 0.0)), Vec2::new(0.0, 0.0));
    }

    #[test]
    fn test_trainer_los() {
        let t_pos = Vec2::new(100.0, 100.0);
        let t_dir = Vec2::new(-1.0, 0.0); // Menghadap kiri
        assert!(trainer_can_see(t_pos, t_dir, Vec2::new(60.0, 100.0), 70.0, 60.0));
        assert!(!trainer_can_see(t_pos, t_dir, Vec2::new(140.0, 100.0), 70.0, 60.0)); // Di belakang
        assert!(!trainer_can_see(t_pos, t_dir, Vec2::new(20.0, 100.0), 70.0, 60.0)); // Terlalu jauh
        assert!(!trainer_can_see(t_pos, t_dir, Vec2::new(100.0, 60.0), 70.0, 60.0)); // Di luar FOV
    }
}
