// Semua koordinat simulasi diukur dalam tile. Proyeksi hanya digunakan saat menggambar.
use crate::{
    art, basis,
    linalg::{trainer_can_see, Vec2},
};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;
use Vec2 as V;
fn v(x: f32, y: f32) -> V {
    V::new(x, y)
}
fn zero() -> V {
    v(0., 0.)
}
const COLS: usize = 36;
const ROWS: usize = 15;
// Bit inventori 0–3 = A–D, 4 = pedang, 5 = perisai, 6 = pelontar.
const ITEMS: [(u8, u8); 7] = [(3, 9), (8, 3), (12, 8), (18, 6), (8, 5), (17, 7), (24, 7)];
const BASIS: [(f32, f32); 4] = [(1., 2.), (2., 4.), (1., 1.), (1., -1.)];
fn item(i: usize) -> V {
    let (x, y) = ITEMS[i];
    v(x.into(), y.into())
}
fn basis_vec(i: usize) -> V {
    let (x, y) = BASIS[i];
    v(x, y)
}
fn tile(x: i32, y: i32) -> char {
    match (x, y) {
        (1..=34, 1..=13) => {}
        _ => return '#',
    }
    match (x, y) {
        (20..=21, 7) => '=',
        (20..=21, _) => '~',
        (26, 7) => '|',
        (26, _) => '#',
        (4, 1..=5 | 7..=10 | 12..=13)
        | (7, 2..=4 | 6..=9 | 11..=13)
        | (10, 1..=3 | 5..=10 | 12..=13)
        | (5..=6, 8)
        | (8..=9, 9)
        | (1..=2, 7)
        | (11..=13, 2)
        | (23..=24, 4)
        | (23..=24, 10) => '#',
        (4, 6) | (6, 5) | (9, 11) | (12, 10) | (18, 4) => 'b',
        (13..=17, 4..=10) => 'w',
        (5..=6, 10..=11) => 'm',
        (11..=12, 5) => 'f',
        (6, 6) | (12, 11) | (18, 8) => '^',
        (3, 11) | (11, 7) | (19, 7) | (25, 7) => '!',
        (_, 7) | (2, 8..=11) | (3..=19, 11) | (5..=10, 5) | (18, 5..=10) => '.',
        _ => ' ',
    }
}
fn at(p: V) -> char {
    tile(p.x.round() as i32, p.y.round() as i32)
}
fn solid(p: V, bridge: bool, arena: bool) -> bool {
    match at(p) {
        '#' | '~' => true,
        '=' => !bridge,
        '|' => !arena,
        _ => false,
    }
}
fn blocked(p: V, bridge: bool, arena: bool) -> bool {
    [-0.23, 0.23].iter().any(|dx| {
        [-0.23, 0.23]
            .iter()
            .any(|dy| solid(p.add(v(*dx, *dy)), bridge, arena))
    })
}
fn slide(p: V, velocity: V, bridge: bool, arena: bool) -> V {
    let mut a = velocity;
    if blocked(p.add(v(a.x, 0.)), bridge, arena) {
        a = a.slide_along_wall(v(1., 0.));
    }
    if blocked(p.add(a), bridge, arena) {
        a = a.slide_along_wall(v(0., 1.));
    }
    a
}
fn clear(from: V, to: V) -> bool {
    let d = to.sub(from);
    let n = (d.norm() * 12.).ceil().min(512.) as usize;
    (1..n).all(|i| {
        !matches!(
            at(from.add(d.scale(i as f32 / n as f32))),
            '#' | '~' | 'b' | '|'
        )
    })
}
fn current(p: V) -> V {
    let r = p.sub(v(15., 7.));
    let u = r.normalize();
    let tangent = v(-u.y, u.x);
    tangent
        .scale(0.041)
        .sub(u.scale(0.015))
        .scale((1. - r.norm() / 3.3).clamp(0., 1.))
}
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
enum Action {
    Patrol,
    Detect,
    Chase,
    Attack,
    Recover,
    Retreat,
}
#[derive(Serialize, Deserialize, Clone, Copy)]
struct Cat {
    pos: V,
    dir: V,
    home: V,
    hp: u8,
    action: Action,
    timer: u16,
}
impl Cat {
    fn new(x: f32, y: f32) -> Self {
        Self {
            pos: v(x, y),
            dir: v(-1., 0.),
            home: v(x, y),
            hp: 3,
            action: Action::Patrol,
            timer: 0,
        }
    }
    fn change(&mut self, action: Action, timer: u16) {
        self.action = action;
        self.timer = timer;
    }
    fn push(&mut self, dir: V, n: usize) {
        for _ in 0..n {
            let next = self.pos.add(dir.scale(0.1));
            if blocked(next, true, true) || (self.home.x > 26. && next.x < 26.8) {
                break;
            }
            self.pos = next;
        }
    }
    fn hit(&mut self, dir: V, arena: bool) {
        if self.hp == 0 {
            return;
        }
        self.push(dir, 8);
        if arena {
            self.hp -= 1;
        }
        if self.hp == 0 {
            self.change(Action::Retreat, 44)
        } else {
            self.change(Action::Recover, 38)
        }
    }
    // Perilaku deterministik. Untuk Sprint 3, pilih aksi berikutnya di sini
    // dari distribusi kolom P x, lalu jalankan aksi dengan aturan fisika yang sama.
    fn tick(&mut self, p: V, second: bool, arena: bool, time: u32) -> bool {
        self.timer = self.timer.saturating_sub(1);
        if self.action == Action::Retreat {
            if self.timer > 0 {
                self.pos.x += 0.09;
                self.dir = v(1., 0.)
            }
            return false;
        }
        let d = p.sub(self.pos);
        let visible = at(p) != 'b' && clear(self.pos, p) && (arena || p.x > 4.5);
        let seen = visible
            && trainer_can_see(
                self.pos,
                self.dir,
                p,
                if arena { 9. } else { 3.8 },
                if second { 90. } else { 110. },
            );
        match self.action {
            Action::Patrol => {
                if seen {
                    self.change(Action::Detect, 18);
                    return false;
                }
                let target = self.home.add(if arena {
                    v(0., if time % 220 < 110 { 1.5 } else { -1.5 })
                } else {
                    v(0., if time % 280 < 140 { 1.8 } else { -1.8 })
                });
                let delta = target.sub(self.pos);
                if delta.norm() > 0.04 {
                    self.dir = delta.normalize();
                    self.push(self.dir.scale(0.34), 1);
                } else {
                    self.dir = v(-1., 0.);
                }
                if arena && time % 100 < 35 {
                    self.dir = d.normalize();
                }
            }
            Action::Detect if self.timer == 0 => self.change(Action::Chase, 145),
            Action::Chase => {
                if self.timer == 0 || !visible || d.norm() > 9. {
                    self.change(Action::Recover, 50);
                } else if d.norm() < 1.14 {
                    self.change(Action::Attack, 27);
                } else {
                    let dir = d.normalize();
                    let flank = if second && d.norm() > 2. {
                        v(-dir.y, dir.x).scale(0.47)
                    } else {
                        zero()
                    };
                    self.dir = dir.add(flank).normalize();
                    self.push(self.dir.scale(if second { 0.37 } else { 0.49 }), 1);
                }
            }
            Action::Attack if self.timer == 0 => {
                self.change(Action::Recover, 60);
                return visible && d.norm() < 1.43 && d.normalize().dot(self.dir) >= -0.05;
            }
            Action::Recover if self.timer == 0 => self.change(Action::Patrol, 0),
            _ => {}
        }
        false
    }
}
#[derive(Serialize, Deserialize, Clone, Copy)]
struct Shot {
    p: V,
    vel: V,
    life: u8,
}
#[derive(Serialize, Deserialize)]
struct State {
    p: V,
    vel: V,
    dir: V,
    force: V,
    items: u8,
    bridge: bool,
    opening: u8,
    checkpoint: u8,
    arena: bool,
    won: bool,
    exit: bool,
    hp: u8,
    shield: bool,
    inv: u8,
    slash: u8,
    reload: u8,
    shot: Option<Shot>,
    cats: [Cat; 2],
    time: u32,
    steps: f64,
    leaf: V,
    acorn: V,
    thorns: bool,
}
fn checkpoint(n: u8) -> V {
    match n {
        1 => v(11., 7.),
        2 => v(25., 7.),
        _ => v(2., 11.),
    }
}
fn guards() -> [Cat; 2] {
    [Cat::new(30., 5.), Cat::new(32., 9.)]
}
impl State {
    fn new() -> Self {
        Self {
            p: checkpoint(0),
            vel: zero(),
            dir: v(1., 0.),
            force: zero(),
            items: 0,
            bridge: false,
            opening: 0,
            checkpoint: 0,
            arena: false,
            won: false,
            exit: false,
            hp: 5,
            shield: false,
            inv: 0,
            slash: 0,
            reload: 0,
            shot: None,
            cats: [Cat::new(8., 6.), Cat::new(18., 10.)],
            time: 0,
            steps: 0.,
            leaf: v(15., 9.),
            acorn: v(12., 12.),
            thorns: false,
        }
    }
    fn equipped(&self) -> bool {
        self.items & 112 == 112 && self.bridge && self.opening == 0
    }
    fn hurt(&mut self, dir: V) {
        if self.inv > 0 {
            return;
        }
        if !self.shield {
            self.hp -= 1;
        }
        self.inv = if self.shield { 64 } else { 90 };
        self.vel = zero();
        for _ in 0..if self.shield { 2 } else { 7 } {
            let next = self.p.add(slide(
                self.p,
                dir.scale(0.1),
                self.bridge && self.opening == 0,
                self.equipped(),
            ));
            if self.arena && next.x < 26.8 {
                break;
            }
            self.p = next;
        }
        if self.hp == 0 {
            self.hp = 5;
            self.p = checkpoint(self.checkpoint);
            self.shot = None;
            if self.arena {
                self.cats = guards();
                self.arena = false;
            }
        }
    }
    // 60 tick/detik. Bit input 0–3 = arah, 4–7 = Spasi, Q, Shift, E.
    fn tick(&mut self, mask: u8) {
        if self.exit {
            return;
        }
        self.time = self.time.wrapping_add(1);
        let t = (self.time % 3600) as f32;
        self.inv = self.inv.saturating_sub(1);
        self.slash = self.slash.saturating_sub(1);
        self.reload = self.reload.saturating_sub(1);
        self.opening = self.opening.saturating_sub(1);
        self.thorns = self.time % 150 >= 90;
        self.acorn = v(11. + (t % 180.) / 24., 12.);
        let before = self.leaf;
        self.leaf = v(15. + 2.45 * (t * std::f32::consts::TAU / 300.).sin(), 9.);
        let input = v(
            i32::from(mask & 8 != 0) as f32 - i32::from(mask & 4 != 0) as f32,
            i32::from(mask & 2 != 0) as f32 - i32::from(mask & 1 != 0) as f32,
        )
        .normalize();
        if input.norm() > 0. {
            self.dir = input;
        }
        self.shield = mask & 64 != 0 && self.items & 32 != 0;
        let target = input.scale(if self.shield { 0.041 } else { 0.076 });
        let ground = at(self.p);
        let motion = if ground == 'm' {
            self.vel.add(target.sub(self.vel).scale(0.12))
        } else {
            target
        };
        self.force = if self.p.sub(before).norm() < 0.59 {
            self.leaf.sub(before)
        } else if ground == 'w' {
            current(self.p)
        } else if ground == 'f' {
            v(0.035, 0.)
        } else {
            zero()
        };
        self.vel = slide(
            self.p,
            motion.add(self.force),
            self.bridge && self.opening == 0,
            self.equipped(),
        );
        if self.arena && self.p.x + self.vel.x < 26.8 {
            self.vel.x = 0.;
        }
        self.p = self.p.add(self.vel);
        self.steps += f64::from(self.vel.norm()) * 16.;
        for i in 0..ITEMS.len() {
            if self.p.sub(item(i)).norm() < 0.59 {
                self.items |= 1 << i;
            }
        }
        if self.p.x >= 11. && self.checkpoint == 0 {
            self.checkpoint = 1;
        }
        if self.equipped() && self.p.x >= 24. && self.checkpoint < 2 {
            self.checkpoint = 2;
            self.hp = 5;
        }
        if self.p.x >= 26.8 && !self.arena && self.equipped() {
            self.arena = true;
            self.cats = guards();
            self.shot = None;
        }
        if (self.thorns && at(self.p) == '^') || self.acorn.sub(self.p).norm() < 0.52 {
            self.hurt(v(-1., 0.));
        }
        if mask & 16 != 0 && self.items & 16 != 0 && self.slash == 0 && !self.shield {
            self.slash = 25;
            for c in &mut self.cats {
                let d = c.pos.sub(self.p);
                if d.norm() <= 1.85 && d.normalize().dot(self.dir) >= -0.15 && clear(self.p, c.pos)
                {
                    c.hit(self.dir, self.arena);
                }
            }
        }
        if mask & 32 != 0 && self.items & 64 != 0 && self.reload == 0 && !self.shield {
            self.shot = Some(Shot {
                p: self.p,
                vel: self.dir.scale(0.20),
                life: 43,
            });
            self.reload = 48;
        }
        if let Some(mut shot) = self.shot.take() {
            shot.p = shot.p.add(shot.vel);
            shot.life -= 1;
            if !solid(shot.p, self.bridge, self.equipped()) {
                if let Some(c) = self
                    .cats
                    .iter_mut()
                    .find(|c| c.hp > 0 && c.pos.sub(shot.p).norm() < 0.68)
                {
                    c.hit(shot.vel.normalize(), self.arena);
                } else if shot.life > 0 {
                    self.shot = Some(shot);
                }
            }
        }
        for i in 0..2 {
            if self.cats[i].tick(self.p, i == 1, self.arena, self.time) {
                self.hurt(self.p.sub(self.cats[i].pos).normalize());
            }
        }
        self.won = self.arena && self.cats.iter().all(|c| c.hp == 0 && c.timer == 0);
        if self.won && self.p.sub(v(34., 7.)).norm() <= 0.75 && mask & 128 != 0 {
            self.exit = true;
        }
    }
}
#[wasm_bindgen]
pub struct Garden {
    state: State,
}
#[wasm_bindgen]
impl Garden {
    #[wasm_bindgen(constructor)]
    pub fn new(saved: &str) -> Self {
        let state = serde_json::from_str::<State>(saved)
            .ok()
            .filter(|s| {
                s.hp > 0
                    && s.hp <= 5
                    && s.checkpoint <= 2
                    && !blocked(s.p, s.bridge, s.equipped())
                    && s.shot.is_none_or(|shot| shot.life > 0)
            })
            .unwrap_or_else(State::new);
        Self { state }
    }
    pub fn snapshot(&self) -> String {
        serde_json::to_string(&self.state).unwrap()
    }
    pub fn step(&mut self, mask: u8) {
        self.state.tick(mask);
    }
    pub fn layout(&self) -> String {
        let map: Vec<String> = (0..ROWS)
            .map(|y| (0..COLS).map(|x| tile(x as i32, y as i32)).collect())
            .collect();
        serde_json::json!({"map":map,"items":ITEMS,"vectors":BASIS}).to_string()
    }
    pub fn preview(&self, a: usize, b: usize) -> Vec<f32> {
        if a >= 4 || b >= 4 {
            return vec![];
        }
        let (u, w) = (basis_vec(a), basis_vec(b));
        let mut out = vec![basis::determinant(u, w)];
        if let Some(c) = basis::coordinates_in_basis(u, w, v(4., 2.)) {
            out.extend([c.x, c.y]);
        }
        out
    }
    pub fn unlock(&mut self, a: usize, b: usize, x: f32, y: f32) -> bool {
        let s = &self.state;
        if s.bridge || s.items & 63 != 63 || s.p.sub(v(19., 7.)).norm() > 1.2 {
            return false;
        }
        let result = self.preview(a, b);
        if result.len() != 3
            || !x.is_finite()
            || !y.is_finite()
            || (result[1] - x).abs() > 1e-4
            || (result[2] - y).abs() > 1e-4
        {
            return false;
        }
        self.state.bridge = true;
        self.state.opening = 46;
        true
    }
}
// Gunakan sprite dan palet yang persis sama dengan prolog.
#[wasm_bindgen]
pub fn garden_sprites() -> Vec<u8> {
    let mut bytes = Vec::new();
    for (sprite, palette) in [
        (&art::MOUSE, &art::MOUSE_COLORS),
        (&art::MOUSE_BACK, &art::MOUSE_COLORS),
        (&art::CAT, &art::PATROL_CAT),
        (&art::CAT, &art::WATCH_CAT),
        (&art::CAT_WALK, &art::PATROL_CAT),
        (&art::CAT_WALK, &art::WATCH_CAT),
        (&art::CHEESE, &art::CHEESE_COLORS),
    ] {
        for row in sprite {
            for &byte in *row {
                if byte == b'.' {
                    bytes.extend([0; 4]);
                } else {
                    let [_, r, g, b] = palette[(byte - b'0') as usize].to_be_bytes();
                    bytes.extend([r, g, b, 255]);
                }
            }
        }
    }
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn movement_projection_and_cover() {
        let mut s = State::new();
        s.tick(8);
        let speed = s.vel.norm();
        s.tick(9);
        assert!((s.vel.norm() - speed).abs() < 1e-6);
        let edge = v(3.25, 9.);
        assert_eq!(slide(edge, v(0.06, 0.06), false, false), v(0., 0.06));
        assert!(!clear(v(3., 9.), v(5., 9.)));
        assert!(!clear(v(5., 5.), v(7., 5.)));
        assert!(clear(v(8., 4.), v(8., 6.)));
        assert!(blocked(v(20., 7.), false, false));
        assert!(blocked(v(26., 7.), true, false));
    }

    #[test]
    fn pond_and_hazards() {
        assert_eq!(current(v(15., 7.)), zero());
        let f = current(v(16., 7.));
        assert!(f.x < 0. && f.y > 0. && f.norm() < 0.076);
        let mut s = State::new();
        s.p = v(15., 7.);
        for _ in 0..50 {
            s.tick(8);
        }
        assert!(s.p.x > 17.5 && s.p.y.is_finite());
        s.p = s.leaf;
        s.tick(0);
        assert!(s.p.sub(s.leaf).norm() < 1e-5);
        s.p = v(11., 5.);
        s.tick(0);
        assert!(s.force.x > 0.);
        s.p = v(5., 10.);
        s.tick(8);
        assert!(s.vel.x > 0. && s.vel.x < 0.076);
        s.time = 89;
        s.p = v(6., 6.);
        s.tick(0);
        assert_eq!(s.hp, 4);
        s.inv = 0;
        s.p = v(11. + 92. / 24., 12.);
        s.tick(0);
        assert_eq!(s.hp, 3);
    }

    #[test]
    fn bridge_requires_items_and_ordered_coordinates() {
        let mut g = Garden::new("");
        g.state.p = v(19., 7.);
        assert!(!g.unlock(2, 3, 3., 1.));
        g.state.items = 63;
        assert!(!g.unlock(0, 1, 1., 1.));
        assert!(!g.unlock(2, 3, f32::NAN, 1.));
        assert!(!g.unlock(3, 2, 3., 1.));
        assert!(g.unlock(3, 2, 1., 3.));
        let copy = Garden::new(&g.snapshot());
        assert!(copy.state.bridge);
        assert_eq!(copy.state.items, 63);
        assert_eq!(copy.state.p, g.state.p);
    }

    #[test]
    fn equipment_and_checkpoint() {
        let mut s = State::new();
        s.tick(112);
        assert!(!s.shield && s.shot.is_none() && s.slash == 0);
        s.items = 127;
        s.bridge = true;
        s.p = v(27., 7.);
        s.tick(64);
        s.hurt(v(-1., 0.));
        assert_eq!(s.hp, 5);
        assert!(s.p.x >= 26.8);
        s.tick(0);
        s.hp = 1;
        s.inv = 0;
        s.hurt(v(1., 0.));
        assert_eq!(s.p, checkpoint(2));
        assert_eq!(s.hp, 5);
        assert_eq!(s.items, 127);
        assert!(!s.arena && s.bridge);
        s.p = v(34., 7.);
        s.tick(128);
        assert!(!s.exit);
    }

    #[test]
    fn melee_and_projectile_knockback() {
        let mut s = State::new();
        s.items = 127;
        s.bridge = true;
        s.p = v(28., 7.);
        s.tick(0);
        s.cats[0] = Cat::new(29., 7.);
        s.tick(16);
        assert_eq!(s.cats[0].hp, 2);
        assert!(s.cats[0].pos.x > 29.);
        s.tick(16);
        assert_eq!(s.cats[0].hp, 2);
        s.tick(32);
        assert!(s.shot.unwrap().vel.x > 0.);
        for _ in 0..12 {
            s.tick(0);
        }
        assert_eq!(s.cats[0].hp, 1);
    }

    // Satu perjalanan tanpa teleport dari pintu masuk sampai portal terakhir.
    fn walk(g: &mut Garden, x: f32, y: f32) {
        for _ in 0..220 {
            let d = v(x, y).sub(g.state.p);
            let dx = if d.x > 0.09 {
                8
            } else if d.x < -0.09 {
                4
            } else {
                0
            };
            let dy = if d.y > 0.09 {
                2
            } else if d.y < -0.09 {
                1
            } else {
                0
            };
            if dx | dy == 0 {
                return;
            }
            g.step(dx | dy | 16);
        }
        panic!("Rute terhenti di {:?}, tujuan ({x},{y})", g.state.p);
    }

    #[test]
    fn entrance_to_exit() {
        let mut g = Garden::new("");
        for (x, y) in [
            (3., 9.),
            (3., 6.),
            (5., 6.),
            (5., 5.),
            (8., 5.),
            (8., 3.),
            (8., 4.),
            (11., 4.),
            (12., 8.),
            (12., 3.),
            (18., 3.),
            (18., 6.),
            (17., 7.),
            (19., 7.),
        ] {
            walk(&mut g, x, y);
        }
        assert_eq!(g.state.items, 63);
        assert!(g.unlock(2, 3, 3., 1.));
        for _ in 0..46 {
            g.step(0);
        }
        walk(&mut g, 28., 7.);
        assert_eq!(g.state.items, 127);
        assert!(g.state.arena);
        // Arahkan serangan ke kucing terdekat dengan tombol arah biasa.
        for _ in 0..1500 {
            let s = &g.state;
            if s.won {
                break;
            }
            let mut targets = s.cats.iter().filter(|c| c.hp > 0).map(|c| c.pos.sub(s.p));
            let d = targets
                .next()
                .map(|a| targets.next().filter(|b| b.norm() < a.norm()).unwrap_or(a))
                .unwrap_or(zero());
            let mut mask = 16 | 32;
            if d.x.abs() > 0.4 {
                mask |= if d.x > 0. { 8 } else { 4 };
            }
            if d.y.abs() > 0.4 {
                mask |= if d.y > 0. { 2 } else { 1 };
            }
            g.step(mask);
        }
        assert!(g.state.won);
        walk(&mut g, 34., 7.);
        g.step(128);
        assert!(Garden::new(&g.snapshot()).state.exit);
    }
}
