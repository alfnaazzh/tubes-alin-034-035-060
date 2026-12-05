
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

// ==================================================
// OPSI 1 - WIND ZONE
// Penjumlahan vektor kecepatan dan dorongan angin
// ==================================================
const WIND_TILE: u8 = 3;
const WIND_FORCE_X: f32 = 0.8;
const WIND_FORCE_Y: f32 = 0.0;

// ==================================================
// OPSI 2 - NPC TRAINER PATROLI
// Vektor selisih, norm, dan normalisasi arah
// ==================================================
const PATROL_START_X: f32 = 152.0;
const PATROL_END_X: f32 = 208.0;
const PATROL_Y: f32 = 96.0;
const PATROL_SPEED: f32 = 0.45;
const TRAINER_RANGE: f32 = 72.0;
const TRAINER_FOV: f32 = 60.0;

// 0 = Rumput, 1 = Dinding, 2 = Lantai Es, 3 = Wind Zone
const MAP: [[u8; 15]; 10] = [
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 2, 2, 2, 2, 2, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 2, 2, 2, 2, 2, 0, 0, 1, 1, 0, 0, 1],
    [1, 0, 0, 2, 2, 2, 2, 2, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 3, 3, 3, 3, 0, 0, 0, 0, 0, 1],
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
    spotted: bool,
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
            spotted: false,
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

        let tile = self.tile_at(
            self.player_pos.x + 8.0,
            self.player_pos.y + 8.0,
        );

        // Mekanisme lantai es bawaan
        if tile == 2 {
            if input.norm() > 0.0 {
                let target = input.normalize().scale(1.6);
                self.player_vel = self.player_vel.add(
                    target.sub(self.player_vel).scale(0.1),
                );
            }
        } else {
            self.player_vel = input.normalize().scale(1.5);
        }

        // OPSI 1 - Wind Zone
        // v_baru = v_pemain + w
        if tile == WIND_TILE {
            let wind = Vec2::new(WIND_FORCE_X, WIND_FORCE_Y);
            self.player_vel = self.player_vel.add(wind);
        }

        // Mekanisme sliding collision bawaan
        let mut next = self.player_pos.add(self.player_vel);

        if self.hits_wall(next.x, self.player_pos.y) {
            self.player_vel = self.player_vel.slide_along_wall(
                Vec2::new(1.0, 0.0),
            );
            next.x = self.player_pos.x;
        }

        if self.hits_wall(next.x, next.y) {
            self.player_vel = self.player_vel.slide_along_wall(
                Vec2::new(0.0, 1.0),
            );
            next.y = self.player_pos.y;
        }

        self.player_pos = next;

        // OPSI 2 - Memperbarui posisi dan arah NPC
        self.update_trainer_patrol();

        // Deteksi pemain berdasarkan posisi dan arah terbaru NPC
        self.spotted = trainer_can_see(
            self.trainer_pos,
            self.trainer_dir,
            self.player_pos,
            TRAINER_RANGE,
            TRAINER_FOV,
        );

        self.render();
    }

    // ==================================================
    // OPSI 2 - LOGIKA NPC TRAINER PATROLI
    // ==================================================
    fn update_trainer_patrol(&mut self) {
        // Vektor selisih posisi menuju titik tujuan
        let displacement =
            self.trainer_patrol_target.sub(self.trainer_pos);

        // Jarak Euclidean menuju target
        let distance = displacement.norm();

        // Menghindari NPC melewati titik tujuan
        if distance <= PATROL_SPEED {
            self.trainer_pos = self.trainer_patrol_target;

            // Mengganti tujuan ketika mencapai batas patroli
            if self.trainer_patrol_target.x == PATROL_START_X {
                self.trainer_patrol_target =
                    Vec2::new(PATROL_END_X, PATROL_Y);
            } else {
                self.trainer_patrol_target =
                    Vec2::new(PATROL_START_X, PATROL_Y);
            }

            // Memperbarui arah menuju tujuan berikutnya
            self.trainer_dir = self.trainer_patrol_target
                .sub(self.trainer_pos)
                .normalize();
        } else {
            // Normalisasi menjadi vektor satuan
            let direction = displacement.normalize();

            // Perkalian skalar kecepatan
            let movement = direction.scale(PATROL_SPEED);

            // Penjumlahan vektor posisi dan perpindahan
            self.trainer_pos = self.trainer_pos.add(movement);

            // Arah pandang mengikuti arah pergerakan
            self.trainer_dir = direction;
        }
    }

    fn tile_at(&self, px: f32, py: f32) -> u8 {
        let tx = (px.floor() as i32)
            .div_euclid(16)
            .clamp(0, 14) as usize;

        let ty = (py.floor() as i32)
            .div_euclid(16)
            .clamp(0, 9) as usize;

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

    fn draw_rect(
        &mut self,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        rgba: [u8; 4],
    ) {
        for dy in 0..h {
            for dx in 0..w {
                let (px, py) = (x + dx, y + dy);

                if px >= 0
                    && px < WIDTH as i32
                    && py >= 0
                    && py < HEIGHT as i32
                {
                    let idx =
                        ((py as usize) * WIDTH + (px as usize)) * 4;

                    self.buffer[idx..idx + 4]
                        .copy_from_slice(&rgba);
                }
            }
        }
    }

    fn render(&mut self) {
        // Rendering seluruh tile MAP
        for ty in 0..10 {
            for tx in 0..15 {
                let tile = MAP[ty][tx];

                let c = match tile {
                    1 => [45, 90, 55, 255],
                    2 => [165, 225, 250, 255],
                    WIND_TILE => [80, 200, 180, 255],
                    _ => [130, 200, 100, 255],
                };

                let px = tx as i32 * 16;
                let py = ty as i32 * 16;

                self.draw_rect(px, py, 16, 16, c);

                // OPSI 1 - Visualisasi arah dorongan Wind Zone
                if tile == WIND_TILE {
                    let arrow_color = [22, 105, 95, 255];

                    // Batang panah
                    self.draw_rect(
                        px + 3, py + 7, 10, 2, arrow_color,
                    );

                    // Kepala panah bagian atas
                    self.draw_rect(
                        px + 9, py + 4, 2, 2, arrow_color,
                    );
                    self.draw_rect(
                        px + 11, py + 6, 2, 2, arrow_color,
                    );

                    // Kepala panah bagian bawah
                    self.draw_rect(
                        px + 11, py + 8, 2, 2, arrow_color,
                    );
                    self.draw_rect(
                        px + 9, py + 10, 2, 2, arrow_color,
                    );
                }
            }
        }

        // ==================================================
        // OPSI 2 - VISUALISASI JALUR PATROLI
        // ==================================================
        let patrol_color = [235, 245, 210, 255];
        let patrol_y = PATROL_Y as i32 + 8;

        // Garis putus-putus jalur patroli
        for x in ((PATROL_START_X as i32 + 8)
            ..=(PATROL_END_X as i32 + 8))
            .step_by(6)
        {
            self.draw_rect(x, patrol_y, 3, 1, patrol_color);
        }

        // Penanda titik awal patroli
        self.draw_rect(
            PATROL_START_X as i32 + 6,
            PATROL_Y as i32 + 6,
            4,
            4,
            patrol_color,
        );

        // Penanda titik akhir patroli
        self.draw_rect(
            PATROL_END_X as i32 + 6,
            PATROL_Y as i32 + 6,
            4,
            4,
            patrol_color,
        );

        // Rendering NPC Trainer
        let (tx, ty) = (
            self.trainer_pos.x as i32,
            self.trainer_pos.y as i32,
        );

        self.draw_rect(
            tx + 2, ty + 2, 12, 12, [40, 80, 220, 255],
        );

        // Indikator arah hadap Trainer
        let face_x =
            tx + 7 + (self.trainer_dir.x * 4.0) as i32;

        let face_y =
            ty + 7 + (self.trainer_dir.y * 4.0) as i32;

        self.draw_rect(
            face_x, face_y, 2, 2, [255, 235, 120, 255],
        );

        // Tanda seru ketika pemain terdeteksi
        if self.spotted {
            self.draw_rect(
                tx + 6, ty - 12, 4, 8, [255, 50, 50, 255],
            );

            self.draw_rect(
                tx + 6, ty - 2, 4, 2, [255, 50, 50, 255],
            );
        }

        // Rendering karakter pemain
        self.draw_rect(
            self.player_pos.x as i32 + 2,
            self.player_pos.y as i32 + 2,
            12,
            12,
            [225, 55, 55, 255],
        );
    }
}
