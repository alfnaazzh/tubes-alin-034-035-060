mod art;
mod basis;
mod garden;
mod linalg;
use art::{
    Sprite, CAT, CAT_WALK, CHEESE, CHEESE_COLORS, MOUSE, MOUSE_BACK, MOUSE_COLORS, PATROL_CAT,
    WATCH_CAT,
};

use linalg::{trainer_can_see, Vec2};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

const WIDTH: usize = 240;
const HEIGHT: usize = 160;
const WORLD_W: usize = MAP[0].len() * 16;
const WORLD_H: usize = MAP.len() * 16;
const SPAWN_X: f32 = 32.0;
const SPAWN_Y: f32 = 112.0;
const DEATH_FRAMES: u8 = 42;
const CHEESE_X: f32 = 264.0;
const CHEESE_Y: f32 = 168.0;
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
const MAP: [[u8; 18]; 12] = [
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 2, 2, 2, 2, 2, 0, 0, 0, 0, 0, 0, 0, 1, 0, 1],
    [1, 0, 0, 2, 2, 1, 2, 2, 0, 0, 1, 1, 0, 0, 0, 1, 0, 1],
    [1, 0, 0, 2, 2, 2, 2, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 2, 2, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 1, 0, 0, 3, 3, 3, 3, 0, 0, 0, 0, 0, 0, 2, 0, 1],
    [1, 0, 0, 1, 1, 3, 3, 3, 3, 0, 0, 0, 0, 0, 0, 2, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 1],
    [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1],
    [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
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
    landscape: Vec<u8>,
    camera_x: usize,
    camera_y: usize,
    death_timer: u8,
    show_vectors: bool,
    portal: bool,
    hit_wall: bool,
    frame: u32,
    facing: Vec2,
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
        // PPM biner berisi header ASCII, lalu WORLD_W × WORLD_H piksel RGB.
        let rgb = &art::LANDSCAPE[art::LANDSCAPE.len() - WORLD_W * WORLD_H * 3..];
        let mut landscape = Vec::with_capacity(WORLD_W * WORLD_H * 4);
        for pixel in rgb.chunks_exact(3) {
            landscape.extend_from_slice(&[pixel[0], pixel[1], pixel[2], 255]);
        }
        let mut engine = Self {
            landscape,
            camera_x: 0,
            camera_y: 0,
            death_timer: 0,
            hit_wall: false,
            show_vectors: true,
            portal: false,
            frame: 0,
            facing: Vec2::new(0.0, 1.0),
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

        // Peta lama dapat memiliki lantai di tempat rintangan baru.
        if !pos_x.is_finite() || !pos_y.is_finite() || engine.hits_wall(pos_x, pos_y) {
            engine.player_pos = Vec2::new(SPAWN_X, SPAWN_Y);
        }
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

    pub fn set_vectors(&mut self, visible: bool) {
        self.show_vectors = visible;
        self.render();
    }

    pub fn hit_wall_last_step(&self) -> bool {
        self.hit_wall
    }

    pub fn open_portal(&mut self) {
        self.portal = true;
        self.render();
    }
    pub fn portal_x(&self) -> i32 {
        232 - self.camera_x as i32
    }
    pub fn portal_y(&self) -> i32 {
        152 - self.camera_y as i32
    }

    pub fn cheese_distance(&self) -> f32 {
        let center = self.player_pos.add(Vec2::new(8.0, 8.0));
        Vec2::new(CHEESE_X, CHEESE_Y).sub(center).norm()
    }

    pub fn update(&mut self) {
        self.frame = self.frame.wrapping_add(1);
        // Tikus membeku dan berkedip sesaat sebelum kembali ke titik awal peta.
        if self.death_timer > 0 {
            self.death_timer -= 1;
            if self.death_timer == 0 {
                self.player_pos = Vec2::new(SPAWN_X, SPAWN_Y);
                self.facing = Vec2::new(0.0, 1.0);
                self.input_mask = 0;
                self.spotted = false;
                self.spotted_by_trainer1 = false;
                self.spotted_by_trainer2 = false;
            }
            self.render();
            return;
        }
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
        self.hit_wall = false;
        let mut next = self.player_pos.add(self.player_vel);

        if self.hits_wall(next.x, self.player_pos.y) {
            self.hit_wall = true;
            self.player_vel = self.player_vel.slide_along_wall(Vec2::new(1.0, 0.0));
            next.x = self.player_pos.x;
        }

        if self.hits_wall(next.x, next.y) {
            self.hit_wall = true;
            self.player_vel = self.player_vel.slide_along_wall(Vec2::new(0.0, 1.0));
            next.y = self.player_pos.y;
        }

        self.player_pos = next;
        if input.norm() > 0.0 {
            self.facing = input;
        }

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

        self.spotted_by_trainer1 &= self.clear_path(self.trainer_pos);
        self.spotted_by_trainer2 &= self.clear_path(self.trainer2_pos);
        // Status terdeteksi jika salah satu Trainer melihat pemain
        self.spotted = self.spotted_by_trainer1 || self.spotted_by_trainer2;
        if self.spotted {
            self.death_timer = DEATH_FRAMES;
            self.player_vel = Vec2::new(0.0, 0.0);
        }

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
        let tx = (px.floor() as i32)
            .div_euclid(16)
            .clamp(0, MAP[0].len() as i32 - 1) as usize;

        let ty = (py.floor() as i32)
            .div_euclid(16)
            .clamp(0, MAP.len() as i32 - 1) as usize;

        MAP[ty][tx]
    }

    fn clear_path(&self, start: Vec2) -> bool {
        let delta = self.player_pos.sub(start);
        let steps = delta.norm().ceil() as usize;
        (1..steps).all(|i| {
            let p = start.add(delta.scale(i as f32 / steps as f32));
            !self.is_solid(p.x + 8.0, p.y + 8.0)
        })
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
                let (px, py) = (x + dx - self.camera_x as i32, y + dy - self.camera_y as i32);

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

    fn sprite(&mut self, x: i32, y: i32, rows: &Sprite, palette: &[u32; 10], flip: bool) {
        for (dy, row) in rows.iter().enumerate() {
            for (dx, code) in row.iter().copied().enumerate() {
                if code == b'.' {
                    continue;
                }
                let rgb = palette[(code - b'0') as usize].to_be_bytes();
                let sx = if flip { 15 - dx as i32 } else { dx as i32 };
                self.draw_rect(x + sx, y + dy as i32, 1, 1, [rgb[1], rgb[2], rgb[3], 255]);
            }
        }
    }

    fn shadow(&mut self, x: i32, y: i32) {
        self.draw_rect(x + 3, y + 14, 10, 1, [111, 143, 97, 255]);
        self.draw_rect(x + 5, y + 15, 6, 1, [132, 158, 105, 255]);
    }

    fn cat(&mut self, pos: Vec2, dir: Vec2, walking: bool, spotted: bool, palette: &[u32; 10]) {
        let (x, y) = (pos.x.round() as i32, pos.y.round() as i32);
        self.shadow(x, y);
        let bob = i32::from(walking && self.frame / 16 % 2 == 1);
        let sprite = if walking { &CAT_WALK } else { &CAT };
        self.sprite(x, y - bob, sprite, palette, dir.x > 0.0);
        if self.show_vectors {
            self.draw_vector(
                pos.add(Vec2::new(8.0, 8.0)).add(dir.scale(7.0)),
                dir,
                9.0,
                [86, 71, 87, 255],
            );
        }
        if spotted {
            self.draw_rect(x + 5, y - 9, 7, 9, [119, 64, 59, 255]);
            self.draw_rect(x + 6, y - 8, 5, 7, [255, 245, 214, 255]);
            self.draw_rect(x + 8, y - 7, 1, 3, [187, 63, 55, 255]);
            self.draw_rect(x + 8, y - 3, 1, 1, [187, 63, 55, 255]);
        }
    }

    fn render(&mut self) {
        self.camera_x = (self.player_pos.x.round() as i32 + 8 - WIDTH as i32 / 2)
            .clamp(0, (WORLD_W - WIDTH) as i32) as usize;
        self.camera_y = (self.player_pos.y.round() as i32 + 8 - HEIGHT as i32 / 2)
            .clamp(0, (WORLD_H - HEIGHT) as i32) as usize;
        for (y, row) in self.buffer.chunks_exact_mut(WIDTH * 4).enumerate() {
            let start = ((self.camera_y + y) * WORLD_W + self.camera_x) * 4;
            row.copy_from_slice(&self.landscape[start..start + WIDTH * 4]);
        }
        if !self.portal {
            self.sprite(
                CHEESE_X as i32 - 8,
                CHEESE_Y as i32 - 8,
                &CHEESE,
                &CHEESE_COLORS,
                false,
            );
        }
        if self.show_vectors {
            let patrol_y = PATROL_Y as i32 + 8;
            for x in ((PATROL_START_X as i32 + 8)..=(PATROL_END_X as i32 + 8)).step_by(5) {
                self.draw_rect(x, patrol_y, 2, 1, [110, 112, 77, 255]);
            }
            self.draw_fov(
                self.trainer_pos,
                self.trainer_dir,
                TRAINER_RANGE,
                TRAINER_FOV,
                [170, 111, 67, 255],
            );
            self.draw_fov(
                self.trainer2_pos,
                self.trainer2_dir,
                TRAINER2_RANGE,
                TRAINER2_FOV,
                [143, 108, 151, 255],
            );
        }
        self.cat(
            self.trainer_pos,
            self.trainer_dir,
            true,
            self.spotted_by_trainer1,
            &PATROL_CAT,
        );
        self.cat(
            self.trainer2_pos,
            self.trainer2_dir,
            false,
            self.spotted_by_trainer2,
            &WATCH_CAT,
        );
        let (x, y) = (
            self.player_pos.x.round() as i32,
            self.player_pos.y.round() as i32,
        );
        if self.death_timer > 0 && (self.death_timer / 5) % 2 == 0 {
            return;
        }
        self.shadow(x, y);
        let bob = i32::from(self.player_vel.norm() > 0.05 && self.frame / 8 % 2 == 1);
        let rows = if self.facing.y < 0.0 {
            &MOUSE_BACK
        } else {
            &MOUSE
        };
        self.sprite(x, y - bob, rows, &MOUSE_COLORS, self.facing.x < 0.0);
        if self.show_vectors {
            let origin = self.player_pos.add(Vec2::new(8.0, 8.0));
            self.draw_vector(origin, self.player_vel, 12.0, [47, 89, 77, 255]);
        }
    }
}

#[cfg(test)]
mod prologue_tests {
    use super::*;

    #[test]
    fn cheese_is_reachable_and_portal_is_persistent() {
        let mut e = GameEngine::new(SPAWN_X, SPAWN_Y);
        for (mask, count) in [(BTN_DOWN, 32), (BTN_RIGHT, 149)] {
            e.set_input(mask);
            for _ in 0..count {
                e.update();
                assert!(!e.is_spotted());
            }
        }
        assert!(e.cheese_distance() < 9.0);
        e.open_portal();
        e.update();
        assert!(e.portal);
    }

    #[test]
    fn caught_mouse_returns_to_spawn() {
        let mut e = GameEngine::new(TRAINER2_X, TRAINER2_Y + 16.);
        e.update();
        assert!(e.is_spotted());
        for _ in 0..DEATH_FRAMES {
            e.update();
        }
        assert!(!e.is_spotted());
        assert_eq!(e.player_pos, Vec2::new(SPAWN_X, SPAWN_Y));
    }
}
