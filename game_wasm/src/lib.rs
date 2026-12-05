mod linalg;

use linalg::{trainer_can_see, Vec2};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

const WIDTH: usize = 240;
const HEIGHT: usize = 160;
const BTN_UP: u8 = 1 << 0;
const BTN_DOWN: u8 = 1 << 1;
const BTN_LEFT: u8 = 1 << 2;
const BTN_RIGHT: u8 = 1 << 3;

// OPSI 1 - WIND ZONE
const WIND_TILE: u8 = 3;
const WIND_FORCE_X: f32 = 0.8;
const WIND_FORCE_Y: f32 = 0.0;

// OPSI 2 - NPC TRAINER PATROLI
const PATROL_START_X: f32 = 152.0;
const PATROL_END_X: f32 = 208.0;
const PATROL_Y: f32 = 96.0;
const PATROL_SPEED: f32 = 0.45;
const TRAINER_RANGE: f32 = 72.0;
const TRAINER_FOV: f32 = 60.0;

// OPSI 3 - TRAINER KEDUA
const TRAINER2_X: f32 = 192.0;
const TRAINER2_Y: f32 = 16.0;
const TRAINER2_RANGE: f32 = 64.0;
const TRAINER2_FOV: f32 = 90.0;

// OPSI 3 - CUSTOM MAP & OBSTACLE
// 0 = Rumput, 1 = Dinding, 2 = Es, 3 = Wind Zone
const MAP: [[u8; 15]; 10] = [
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 2, 2, 2, 2, 2, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 2, 2, 1, 2, 2, 0, 0, 1, 1, 0, 0, 1],
    [1, 0, 0, 2, 2, 2, 2, 2, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 2, 2, 2, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 1, 0, 0, 3, 3, 3, 3, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 1, 1, 3, 3, 3, 3, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
];

#[allow(dead_code)]
#[derive(Serialize, Deserialize)]
pub struct SaveState {
    pub pos_x: f32,
    pub pos_y: f32,
    pub map_id: String,
}

#[wasm_bindgen]
pub struct GameEngine {
    buffer: Vec<u8>,
    player_pos: Vec2,
    player_vel: Vec2,

    trainer_pos: Vec2,
    trainer_dir: Vec2,
    trainer_patrol_target: Vec2,

    trainer2_pos: Vec2,
    trainer2_dir: Vec2,

    spotted: bool,
    spotted_by_trainer1: bool,
    spotted_by_trainer2: bool,

    input_mask: u8,
}

#[wasm_bindgen]
impl GameEngine {
    #[wasm_bindgen(constructor)]
    pub fn new(pos_x: f32, pos_y: f32) -> Self {
        let mut engine = Self {
            buffer: vec![0; WIDTH * HEIGHT * 4],
            player_pos: Vec2::new(pos_x, pos_y),
            player_vel: Vec2::new(0.0, 0.0),

            trainer_pos: Vec2::new(PATROL_END_X, PATROL_Y),
            trainer_dir: Vec2::new(-1.0, 0.0),
            trainer_patrol_target: Vec2::new(PATROL_START_X, PATROL_Y),

            trainer2_pos: Vec2::new(TRAINER2_X, TRAINER2_Y),
            trainer2_dir: Vec2::new(0.0, 1.0),

            spotted: false,
            spotted_by_trainer1: false,
            spotted_by_trainer2: false,
            input_mask: 0,
        };

        engine.render();
        engine
    }

    pub fn set_input(&mut self, mask: u8) {
        self.input_mask = mask;
    }

    pub fn get_buffer_ptr(&self) -> *const u8 {
        self.buffer.as_ptr()
    }

    pub fn is_spotted(&self) -> bool {
        self.spotted
    }

    pub fn get_pos_x(&self) -> f32 {
        self.player_pos.x
    }

    pub fn get_pos_y(&self) -> f32 {
        self.player_pos.y
    }

    // Getter tambahan untuk visualisasi vektor
    pub fn get_vel_x(&self) -> f32 {
        self.player_vel.x
    }

    pub fn get_vel_y(&self) -> f32 {
        self.player_vel.y
    }

    pub fn get_speed(&self) -> f32 {
        self.player_vel.norm()
    }

    pub fn get_current_tile(&self) -> u8 {
        self.tile_at(self.player_pos.x + 8.0, self.player_pos.y + 8.0)
    }

    pub fn update(&mut self) {
        let mut input = Vec2::new(0.0, 0.0);

        if self.input_mask & BTN_UP != 0 {
            input.y -= 1.0;
        }
        if self.input_mask & BTN_DOWN != 0 {
            input.y += 1.0;
        }
        if self.input_mask & BTN_LEFT != 0 {
            input.x -= 1.0;
        }
        if self.input_mask & BTN_RIGHT != 0 {
            input.x += 1.0;
        }

        let tile = self.tile_at(self.player_pos.x + 8.0, self.player_pos.y + 8.0);

        // Mekanisme momentum dan interpolasi lantai es
        if tile == 2 {
            if input.norm() > 0.0 {
                let target = input.normalize().scale(1.6);

                self.player_vel = self.player_vel.add(target.sub(self.player_vel).scale(0.1));
            }
        } else {
            self.player_vel = input.normalize().scale(1.5);
        }

        // OPSI 1 - Penjumlahan vektor dorongan angin
        if tile == WIND_TILE {
            let wind = Vec2::new(WIND_FORCE_X, WIND_FORCE_Y);

            self.player_vel = self.player_vel.add(wind);
        }

        // Sliding collision menggunakan proyeksi ortogonal
        let mut next = self.player_pos.add(self.player_vel);

        if self.hits_wall(next.x, self.player_pos.y) {
            self.player_vel = self.player_vel.slide_along_wall(Vec2::new(1.0, 0.0));
            next.x = self.player_pos.x;
        }

        if self.hits_wall(next.x, next.y) {
            self.player_vel = self.player_vel.slide_along_wall(Vec2::new(0.0, 1.0));
            next.y = self.player_pos.y;
        }

        self.player_pos = next;

        // OPSI 2 - Pergerakan NPC Trainer pertama
        self.update_trainer_patrol();

        // OPSI 3 - Deteksi dari dua NPC Trainer
        self.spotted_by_trainer1 = trainer_can_see(
            self.trainer_pos,
            self.trainer_dir,
            self.player_pos,
            TRAINER_RANGE,
            TRAINER_FOV,
        );

        self.spotted_by_trainer2 = trainer_can_see(
            self.trainer2_pos,
            self.trainer2_dir,
            self.player_pos,
            TRAINER2_RANGE,
            TRAINER2_FOV,
        );

        // Status terdeteksi jika salah satu Trainer melihat pemain
        self.spotted = self.spotted_by_trainer1 || self.spotted_by_trainer2;

        self.render();
    }

    // OPSI 2 - Vektor selisih dan normalisasi arah patroli
    fn update_trainer_patrol(&mut self) {
        let displacement = self.trainer_patrol_target.sub(self.trainer_pos);

        let distance = displacement.norm();

        if distance <= PATROL_SPEED {
            self.trainer_pos = self.trainer_patrol_target;

            if self.trainer_patrol_target.x == PATROL_START_X {
                self.trainer_patrol_target = Vec2::new(PATROL_END_X, PATROL_Y);
            } else {
                self.trainer_patrol_target = Vec2::new(PATROL_START_X, PATROL_Y);
            }

            self.trainer_dir = self.trainer_patrol_target.sub(self.trainer_pos).normalize();
        } else {
            let direction = displacement.normalize();
            let movement = direction.scale(PATROL_SPEED);

            self.trainer_pos = self.trainer_pos.add(movement);
            self.trainer_dir = direction;
        }
    }

    // Fungsi pembacaan tile bawaan
    fn tile_at(&self, px: f32, py: f32) -> u8 {
        let tx = (px.floor() as i32).div_euclid(16).clamp(0, 14) as usize;

        let ty = (py.floor() as i32).div_euclid(16).clamp(0, 9) as usize;

        MAP[ty][tx]
    }

    fn is_solid(&self, px: f32, py: f32) -> bool {
        self.tile_at(px, py) == 1
    }

    fn hits_wall(&self, x: f32, y: f32) -> bool {
        let min_x = x + 2.0;
        let max_x = x + 13.9;
        let min_y = y + 2.0;
        let max_y = y + 13.9;

        self.is_solid(min_x, min_y)
            || self.is_solid(max_x, min_y)
            || self.is_solid(min_x, max_y)
            || self.is_solid(max_x, max_y)
    }

    // Menggambar persegi pada framebuffer
    fn draw_rect(&mut self, x: i32, y: i32, w: i32, h: i32, rgba: [u8; 4]) {
        for dy in 0..h {
            for dx in 0..w {
                let (px, py) = (x + dx, y + dy);

                if px >= 0 && px < WIDTH as i32 && py >= 0 && py < HEIGHT as i32 {
                    let idx = ((py as usize) * WIDTH + px as usize) * 4;

                    self.buffer[idx..idx + 4].copy_from_slice(&rgba);
                }
            }
        }
    }

    // OPSI 4 - Menggambar garis pada framebuffer
    // Menggunakan algoritma Bresenham
    fn draw_line(&mut self, mut x0: i32, mut y0: i32, x1: i32, y1: i32, color: [u8; 4]) {
        let dx = (x1 - x0).abs();
        let dy = -(y1 - y0).abs();

        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };

        let mut error = dx + dy;

        loop {
            self.draw_rect(x0, y0, 1, 1, color);

            if x0 == x1 && y0 == y1 {
                break;
            }

            let e2 = 2 * error;

            if e2 >= dy {
                error += dy;
                x0 += sx;
            }

            if e2 <= dx {
                error += dx;
                y0 += sy;
            }
        }
    }

    // OPSI 4 - Visualisasi vektor berbentuk panah
    fn draw_vector(&mut self, origin: Vec2, vector: Vec2, scale: f32, color: [u8; 4]) {
        let length = vector.norm();

        if length < 1e-6 {
            return;
        }

        // Titik akhir = titik awal + vektor * skalar
        let end = origin.add(vector.scale(scale));

        self.draw_line(
            origin.x.round() as i32,
            origin.y.round() as i32,
            end.x.round() as i32,
            end.y.round() as i32,
            color,
        );

        // Vektor satuan dan vektor tegak lurus
        let direction = vector.normalize();
        let perpendicular = Vec2::new(-direction.y, direction.x);

        let arrow_base = end.sub(direction.scale(5.0));

        let left = arrow_base.add(perpendicular.scale(3.0));

        let right = arrow_base.sub(perpendicular.scale(3.0));

        // Kepala panah
        self.draw_line(
            end.x.round() as i32,
            end.y.round() as i32,
            left.x.round() as i32,
            left.y.round() as i32,
            color,
        );

        self.draw_line(
            end.x.round() as i32,
            end.y.round() as i32,
            right.x.round() as i32,
            right.y.round() as i32,
            color,
        );
    }

    // OPSI 4 - Visualisasi batas Field of View
    fn draw_fov(&mut self, pos: Vec2, dir: Vec2, range: f32, fov: f32, color: [u8; 4]) {
        let origin = pos.add(Vec2::new(8.0, 8.0));

        let direction = dir.normalize();
        let angle = direction.y.atan2(direction.x);
        let half = (fov / 2.0).to_radians();

        // Vektor batas kiri dan kanan sudut pandang
        let left = Vec2::new((angle - half).cos(), (angle - half).sin());

        let right = Vec2::new((angle + half).cos(), (angle + half).sin());

        let end_left = origin.add(left.scale(range));
        let end_right = origin.add(right.scale(range));

        self.draw_line(
            origin.x as i32,
            origin.y as i32,
            end_left.x as i32,
            end_left.y as i32,
            color,
        );

        self.draw_line(
            origin.x as i32,
            origin.y as i32,
            end_right.x as i32,
            end_right.y as i32,
            color,
        );

        // Busur batas jangkauan pandangan
        let mut previous = end_left;

        for step in 1..=16 {
            let theta = angle - half + 2.0 * half * step as f32 / 16.0;

            let point = origin.add(Vec2::new(theta.cos(), theta.sin()).scale(range));

            self.draw_line(
                previous.x as i32,
                previous.y as i32,
                point.x as i32,
                point.y as i32,
                color,
            );

            previous = point;
        }
    }

    // Rendering NPC bergaya pixel art
    fn draw_trainer(&mut self, pos: Vec2, dir: Vec2, spotted: bool, body_color: [u8; 4]) {
        let x = pos.x as i32;
        let y = pos.y as i32;

        // Bayangan
        self.draw_rect(x + 2, y + 13, 12, 2, [48, 75, 50, 255]);

        // Badan
        self.draw_rect(x + 3, y + 2, 10, 12, body_color);

        // Topi
        self.draw_rect(x + 2, y + 1, 12, 4, body_color);

        // Wajah
        self.draw_rect(x + 4, y + 5, 8, 4, [255, 218, 165, 255]);

        // Kaki
        self.draw_rect(x + 4, y + 12, 3, 3, [30, 45, 65, 255]);
        self.draw_rect(x + 9, y + 12, 3, 3, [30, 45, 65, 255]);

        // Indikator arah hadap
        let face_x = x + 7 + (dir.x * 4.0) as i32;
        let face_y = y + 7 + (dir.y * 4.0) as i32;

        self.draw_rect(face_x, face_y, 2, 2, [255, 235, 120, 255]);

        // Panah arah pandangan
        self.draw_vector(
            pos.add(Vec2::new(8.0, 8.0)),
            dir,
            21.0,
            [255, 240, 120, 255],
        );

        // Tanda seru jika pemain terdeteksi
        if spotted {
            self.draw_rect(x + 5, y - 12, 6, 13, [255, 255, 255, 255]);

            self.draw_rect(x + 6, y - 11, 4, 7, [235, 40, 40, 255]);

            self.draw_rect(x + 6, y - 2, 4, 2, [235, 40, 40, 255]);
        }
    }

    fn render(&mut self) {
        // Rendering MAP dan tekstur setiap jenis tile
        for ty in 0..10 {
            for tx in 0..15 {
                let tile = MAP[ty][tx];

                let px = tx as i32 * 16;
                let py = ty as i32 * 16;

                let color = match tile {
                    1 => [45, 90, 55, 255],
                    2 => [165, 225, 250, 255],
                    WIND_TILE => [80, 200, 180, 255],
                    _ => {
                        if (tx + ty) % 2 == 0 {
                            [130, 200, 100, 255]
                        } else {
                            [125, 195, 95, 255]
                        }
                    }
                };

                self.draw_rect(px, py, 16, 16, color);

                match tile {
                    // Tekstur dinding
                    1 => {
                        self.draw_rect(px, py, 16, 2, [65, 115, 72, 255]);

                        self.draw_rect(px, py, 2, 16, [65, 115, 72, 255]);

                        self.draw_rect(px, py + 14, 16, 2, [30, 65, 40, 255]);

                        self.draw_rect(px + 14, py, 2, 16, [30, 65, 40, 255]);
                    }

                    // Tekstur lantai es
                    2 => {
                        let shine = [225, 248, 255, 255];

                        self.draw_line(px + 3, py + 8, px + 8, py + 3, shine);

                        self.draw_line(px + 9, py + 13, px + 13, py + 9, shine);
                    }

                    // OPSI 1 - Panah Wind Zone
                    WIND_TILE => {
                        let arrow_color = [22, 105, 95, 255];

                        self.draw_rect(px + 3, py + 7, 10, 2, arrow_color);

                        self.draw_rect(px + 9, py + 4, 2, 2, arrow_color);

                        self.draw_rect(px + 11, py + 6, 2, 2, arrow_color);

                        self.draw_rect(px + 11, py + 8, 2, 2, arrow_color);

                        self.draw_rect(px + 9, py + 10, 2, 2, arrow_color);
                    }

                    // Tekstur rumput
                    _ => {
                        let grass = [95, 160, 75, 255];

                        self.draw_rect(px + 4, py + 11, 1, 3, grass);

                        self.draw_rect(px + 5, py + 13, 2, 1, grass);

                        self.draw_rect(px + 12, py + 4, 2, 1, grass);
                    }
                }
            }
        }

        // Visualisasi jalur patroli NPC pertama
        let patrol_color = [235, 245, 210, 255];
        let patrol_y = PATROL_Y as i32 + 8;

        for x in ((PATROL_START_X as i32 + 8)..=(PATROL_END_X as i32 + 8)).step_by(6) {
            self.draw_rect(x, patrol_y, 3, 1, patrol_color);
        }

        self.draw_rect(
            PATROL_START_X as i32 + 6,
            PATROL_Y as i32 + 6,
            4,
            4,
            patrol_color,
        );

        self.draw_rect(
            PATROL_END_X as i32 + 6,
            PATROL_Y as i32 + 6,
            4,
            4,
            patrol_color,
        );

        // OPSI 4 - Visualisasi FOV kedua NPC
        let trainer1_pos = self.trainer_pos;
        let trainer1_dir = self.trainer_dir;
        let trainer2_pos = self.trainer2_pos;
        let trainer2_dir = self.trainer2_dir;

        self.draw_fov(
            trainer1_pos,
            trainer1_dir,
            TRAINER_RANGE,
            TRAINER_FOV,
            [255, 225, 85, 255],
        );

        self.draw_fov(
            trainer2_pos,
            trainer2_dir,
            TRAINER2_RANGE,
            TRAINER2_FOV,
            [190, 100, 245, 255],
        );

        // Rendering NPC pertama (biru)
        let spotted1 = self.spotted_by_trainer1;

        self.draw_trainer(trainer1_pos, trainer1_dir, spotted1, [40, 80, 220, 255]);

        // Rendering NPC kedua (ungu)
        let spotted2 = self.spotted_by_trainer2;

        self.draw_trainer(trainer2_pos, trainer2_dir, spotted2, [145, 55, 210, 255]);

        // Rendering karakter pemain bergaya pixel art
        let x = self.player_pos.x as i32;
        let y = self.player_pos.y as i32;

        self.draw_rect(x + 2, y + 13, 12, 2, [48, 75, 50, 255]);

        // Badan pemain
        self.draw_rect(x + 3, y + 2, 10, 12, [225, 55, 55, 255]);

        // Topi pemain
        self.draw_rect(x + 2, y + 1, 12, 4, [175, 35, 35, 255]);

        // Wajah pemain
        self.draw_rect(x + 4, y + 5, 8, 4, [255, 218, 165, 255]);

        // Mata
        self.draw_rect(x + 5, y + 6, 1, 1, [40, 35, 35, 255]);

        self.draw_rect(x + 10, y + 6, 1, 1, [40, 35, 35, 255]);

        // Kaki pemain
        self.draw_rect(x + 4, y + 12, 3, 3, [45, 45, 60, 255]);

        self.draw_rect(x + 9, y + 12, 3, 3, [45, 45, 60, 255]);

        // OPSI 4 - Panah vektor kecepatan pemain
        let velocity = self.player_vel;

        self.draw_vector(
            Vec2::new(self.player_pos.x + 8.0, self.player_pos.y + 8.0),
            velocity,
            12.0,
            [255, 255, 255, 255],
        );
    }
}
