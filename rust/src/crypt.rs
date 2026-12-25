//! Підземелля під каплицею: рунні плити, портали над прірвою, зала Ліхтаря.
use crate::art::{self, Part, merged, part};
use crate::g::{self, changed, gm, toast};
use crate::snd;
use crate::util::*;
use crate::world::{Act, Loader, Use, World};
use godot::classes::environment::{AmbientSource, BgMode};
use godot::classes::light_3d::Param;
use godot::classes::*;
use godot::prelude::*;

const TONE: Color = Color::from_rgb(0.46, 0.5, 0.6);
const PLATES: [&str; 9] = ["hourglass", "fire", "hand", "crown_a", "book_open", "shield", "sword", "skull", "flask_full"];
const ORDER: [&str; 4] = ["fire", "shield", "crown_a", "skull"];
const OFF: Color = Color::from_rgb(0.45, 0.6, 0.75);
const LIT: Color = Color::from_rgb(0.5, 1.0, 0.7);

pub struct Crypt {
    pub plates: Vec<(Vector3, &'static str, Gd<Sprite3D>)>,
    done: usize,
    on: Option<usize>,
    gate: Gd<MeshInstance3D>,
    gate_col: Gd<CollisionShape3D>,
    portals: Vec<(Vector3, Vector3)>,
    inside: bool,
    /// Плити щойно склалися: головний цикл запише гру.
    pub save: bool,
}
pub fn solved() -> bool {
    g::found("crypt_plates")
}

impl World {
    pub async fn build_crypt(&mut self, ld: &Loader) {
        ld.step(0.4, "Спускаюся сходами").await;
        self.light();
        let (e, s) = (&mut self.env, &mut self.sun);
        e.set_background(BgMode::COLOR);
        e.set_bg_color(rgb(0.008, 0.01, 0.016));
        e.set_ambient_source(AmbientSource::COLOR);
        e.set_ambient_light_color(rgb(0.35, 0.45, 0.62));
        e.set_ambient_light_energy(0.85);
        e.set_fog_density(0.014);
        e.set_fog_light_color(rgb(0.03, 0.05, 0.075));
        e.set_fog_aerial_perspective(0.0);
        e.set_fog_sun_scatter(0.0);
        e.set_fog_sky_affect(0.0);
        e.set_glow_intensity(0.8);
        s.set_param(Param::ENERGY, 0.3);
        s.set_color(rgb(0.5, 0.65, 1.0));
        s.set_rotation_degrees(v3(-70.0, 25.0, 0.0));
        self.rooms();
        ld.step(0.7, "Вирізаю руни").await;
        self.plates();
        self.teleports();
        self.crypt_dress();
        self.crypt_far();
        self.finds();
    }
    /// Стіна кімнати, лицем усередину, з отвором посередині або без нього.
    fn side(&mut self, a: (f32, f32), b: (f32, f32), ry: f32, hole: bool) {
        let n = (dist2(a.0, a.1, b.0, b.1) / 2.0) as i32;
        let mut l: Vec<Part> = vec![];
        for i in 0..n {
            let k = (i as f32 + 0.5) / n as f32;
            let (x, z) = (lerp(a.0, b.0, k), lerp(a.1, b.1, k));
            let gap = hole && ((k - 0.5) * n as f32 * 2.0).abs() < 2.0;
            for f in 0..2 {
                if gap && f == 0 {
                    continue;
                }
                for s in if hole { &[0.0, 180.0][..] } else { &[0.0] } {
                    l.push(part("village/Wall_UnevenBrick_Straight", xf(x, f as f32 * 3.0 - 0.05, z, ry + s, 1.0)));
                }
            }
            if !gap {
                self.wall_box(v3(x, 3.0, z), v3(2.0, 6.0, 0.7), ry, true);
            }
        }
        self.add(&merged(&l, TONE));
    }
    fn rooms(&mut self) {
        // бічні зали: костниця праворуч, архів ліворуч
        for s in [-1.0, 1.0] {
            self.side((s * 18.0, -90.0), (s * 18.0, -52.0), -90.0 * s, true);
            let (a, b) = (18.0 * s, 78.0 * s);
            self.side((a, -48.0), (b, -48.0), 180.0, false);
            self.side((a, -94.0), (b, -94.0), 0.0, false);
            self.side((b, -94.0), (b, -48.0), -90.0 * s, false);
            self.side((a, -52.0), (a, -48.0), 90.0 * s, false);
            self.side((a, -94.0), (a, -90.0), 90.0 * s, false);
            self.side((s * 38.0, -156.0), (s * 38.0, -94.0), -90.0 * s, false);
            self.side((a, -94.6), (s * 38.0, -94.6), 180.0, false);
            for (x, z) in [(24.0, -49.0), (52.0, -49.0), (24.0, -93.0), (52.0, -93.0), (76.0, -58.0), (76.0, -84.0), (35.0, -104.0), (35.0, -124.0), (35.0, -146.0)] {
                let p = v3(s * x, 2.4, z);
                self.far_lamp(if s > 0.0 { rgb(1.0, 0.62, 0.3) } else { rgb(0.45, 0.7, 1.0) }, 4.0, 15.0, p, 50.0);
                self.glow(p, if s > 0.0 { rgb(1.0, 0.55, 0.2) } else { rgb(0.4, 0.65, 1.0) }, 1.5);
            }
        }
        // глибока зала за вівтарем
        self.side((-38.0, -156.0), (38.0, -156.0), 0.0, false);
        for (x, z0, z1) in [(8.0, 22.0, 36.0), (12.0, 0.0, 22.0), (14.0, -52.0, 0.0)] {
            self.side((-x, z0), (-x, z1), 90.0, false);
            self.side((x, z0), (x, z1), -90.0, false);
        }
        self.side((-8.0, 36.0), (8.0, 36.0), 180.0, false);
        for (x, z) in [(12.0, 22.0), (14.0, 0.0), (18.0, -52.0)] {
            self.side((-x, z), (x, z), 0.0, true);
        }
        self.side((-18.0, -90.0), (18.0, -90.0), 0.0, true);
        for (x, z) in [(-7.4, 31.0), (7.4, 27.0), (-11.4, 17.0), (11.4, 6.0), (-13.4, -5.0), (13.4, -8.0), (-13.4, -42.0), (13.4, -42.0), (-17.4, -58.0), (17.4, -58.0), (-17.4, -80.0), (17.4, -80.0)] {
            let p = v3(x, 2.2, z);
            let s: f32 = if x < 0.0 { 1.0 } else { -1.0 };
            let mut o = art::prop("Torch_Metal");
            o.set_position(p);
            o.set_rotation(v3(0.0, PI / 2.0 * s, 0.0));
            self.add(&o);
            self.far_lamp(rgb(1.0, 0.62, 0.3), 4.5, 15.0, p + v3(0.5 * s, 0.6, 0.0), 45.0);
            self.glow(p + v3(0.35 * s, 0.45, 0.0), rgb(1.0, 0.55, 0.2), 1.5);
        }
    }
    fn plates(&mut self) {
        let mut plates = vec![];
        let stone = mat(rgb(0.25, 0.28, 0.34), 0.9, 0.0, 0.0);
        for (i, ic) in PLATES.iter().enumerate() {
            let p = v3((i as f32 % 3.0 - 1.0) * 3.4, 0.0, 7.6 + (i / 3) as f32 * 3.4);
            self.add(&mi_at(&boxed(v3(2.2, 0.14, 2.2), &stone), p + v3(0.0, 0.03, 0.0)));
            let mut s = Sprite3D::new_alloc();
            s.set_texture(&res::<Texture2D>(&format!("res://assets/icons/{ic}.png")));
            s.set_pixel_size(1.5 / 128.0);
            s.set_modulate(if solved() && ORDER.contains(ic) { LIT } else { OFF });
            s.set_position(p + v3(0.0, 0.115, 0.0));
            s.set_rotation(v3(-PI / 2.0, 0.0, 0.0));
            self.add(&s);
            plates.push((p, *ic, s));
        }
        let mut gate = merged(&[part("village/Wall_UnevenBrick_Door_Flat", mv(-1.0, 0.0, 0.0)), part("village/Wall_UnevenBrick_Straight", mv(1.0, 0.0, 0.0))], rgb(0.32, 0.36, 0.46));
        self.add(&gate);
        let mut gate_col = self.wall_box(v3(0.0, 1.5, 0.0), v3(4.0, 3.0, 0.7), 0.0, false);
        self.scroll(v3(-6.5, 0.0, 23.2), "Напис на стіні", "«Плити пам'ятають порядок, у якому ми гасили світло: вогонь, щит, корона, череп. Хто помилиться, той почне спочатку.»", "Прочитати напис");
        self.scroll(v3(6.0, 0.0, -2.0), "Напис біля порталів", "«Синій веде до фіалкового. Червоний веде до скарбу. Зелений веде до лайки.»", "Прочитати напис");
        if solved() {
            gate_col.set_disabled(true);
            gate.set_position(v3(0.0, -3.4, 0.0));
        }
        self.crypt = Some(Crypt { plates, done: 0, on: None, gate, gate_col, portals: vec![], inside: false, save: false });
    }
    fn teleports(&mut self) {
        let (blue, red, green, violet, white) = (rgb(0.25, 0.5, 1.0), rgb(1.0, 0.28, 0.2), rgb(0.3, 1.0, 0.4), rgb(0.75, 0.35, 1.0), rgb(0.85, 0.9, 1.0));
        for (c, x, z, to) in [(blue, -8.0, -8.5, v3(-9.0, 0.0, -20.6)), (red, 0.0, -8.5, v3(9.0, 0.0, -22.4)), (green, 8.0, -8.5, v3(0.0, 0.0, 32.0)), (violet, -9.0, -24.2, v3(0.0, 0.0, -37.5)), (white, 7.0, -25.4, v3(0.0, 0.0, -4.0)), (white, -11.0, -37.0, v3(0.0, 0.0, -4.0))] {
            let p = v3(x, 0.0, z);
            self.portal(p, c, 0.9, true);
            self.crypt.as_mut().unwrap().portals.push((p, to));
        }
        self.story_box("crypt_chest", v3(10.6, 0.0, -25.4), -30.0, 2.4, 150, "h_seven", None);
    }
    /// Полиці архіву, саркофаги костниці, стовпи глибокої зали.
    fn crypt_far(&mut self) {
        let st = mat(rgb(0.36, 0.39, 0.46), 0.95, 0.0, 0.0);
        let wood = paint(rgb(0.24, 0.17, 0.12));
        for i in 0..5 {
            for z in [-52.5, -89.5] {
                let x = 27.0 + i as f32 * 11.0;
                // костниця
                self.add(&mi_at(&boxed(v3(2.4, 0.9, 1.1), &st), v3(x, 0.45, z)));
                self.add(&mi_at(&boxed(v3(2.6, 0.16, 1.3), &st), v3(x, 0.98, z)));
                self.solid(x, z, 1.1, 1.2);
                // архів
                self.add(&mi_at(&boxed(v3(3.4, 2.8, 0.7), &wood), v3(-x, 1.4, z)));
                for k in 0..3 {
                    let c = [rgb(0.45, 0.2, 0.16), rgb(0.2, 0.3, 0.45), rgb(0.4, 0.36, 0.2)][(i + k) % 3];
                    self.add(&mi_at(&boxed(v3(3.0, 0.5, 0.74), &paint(c)), v3(-x, 0.6 + k as f32 * 0.8, z)));
                }
                self.solid(-x, z, 1.4, 2.6);
            }
        }
        for s in [-1.0, 1.0] {
            for k in 0..3 {
                let (x, z) = (s * 24.0, -104.0 - k as f32 * 20.0);
                let mut n = node3();
                n.set_position(v3(x, 0.0, z));
                self.add(&n);
                cyl(&mut n, 1.0, 0.8, 5.6, 2.8, &st);
                cyl(&mut n, 1.3, 1.3, 0.4, 0.2, &st);
                self.solid(x, z, 1.1, 5.0);
            }
        }
        for (i, p) in self.def.pois.iter().enumerate() {
            self.shrine(i, p);
        }
    }
    fn crypt_dress(&mut self) {
        self.props(
            &[("props/Barrel", 5.5, 34.0, 0.0, 1.0, 0.0), ("props/Barrel", 6.3, 33.2, 0.0, 1.0, 0.0), ("village/Prop_Crate", -6.0, 34.0, 20.0, 1.0, 0.0), ("props/Bench", 10.0, 12.0, 90.0, 1.0, 0.0), ("village/Prop_Brick1", -10.0, 4.0, 0.0, 1.0, 0.0), ("village/Prop_Brick3", 12.0, -46.0, 0.0, 1.0, 0.0), ("props/Banner_1", -2.4, -89.4, 0.0, 1.4, 5.0), ("props/Banner_1", 3.4, -89.4, 0.0, 1.4, 5.0)],
            TONE,
        );
        self.fire(v3(0.0, 1.1, -86.0), 0.9, false);
        let mut a = node3();
        a.set_position(v3(0.0, 0.0, -86.0));
        self.add(&a);
        cyl(&mut a, 0.9, 0.75, 1.1, 0.55, &mat(rgb(0.3, 0.33, 0.4), 0.9, 0.0, 0.0));
        self.solid(0.0, -86.0, 1.0, 1.5);
        for (p, r, t) in [(v3(0.0, 0.0, 34.6), 2.4, "Піднятися в місто"), (v3(12.0, 0.0, -86.0), 2.6, "Вийти порталом у місто")] {
            self.uses.push(Use { act: Act::Gate("city"), pos: p, r, label: t.into() });
        }
        self.portal(v3(12.0, 0.0, -86.0), rgb(1.0, 0.8, 0.4), 1.0, true);
    }

    /// На якій плиті стоїть Ярина і чи не зайшла вона в портал.
    pub fn tick_crypt(&mut self, p: Vector3) -> Option<Vector3> {
        let c = self.crypt.as_mut().unwrap();
        let hit = c.portals.iter().find(|q| dist2(q.0.x, q.0.z, p.x, p.z) < 1.0).map(|q| q.1);
        if let Some(to) = hit
            && !c.inside
        {
            snd::play("magic", 0.9);
            return Some(to + v3(0.0, 0.2, 0.0));
        }
        c.inside = hit.is_some();
        if solved() {
            return None;
        }
        let n = c.plates.iter().position(|q| (q.0.x - p.x).abs() < 1.0 && (q.0.z - p.z).abs() < 1.0);
        if n == c.on {
            return None;
        }
        c.on = n;
        let n = n?;
        let ic = c.plates[n].1;
        if ic == ORDER[c.done] {
            c.done += 1;
            c.plates[n].2.set_modulate(LIT);
            snd::pitched("wood", 0.8, 0.8 + c.done as f32 * 0.15);
            if c.done == ORDER.len() {
                gm().found.push("crypt_plates".into());
                c.gate_col.set_disabled(true);
                slide(&c.gate, "position:y", -3.4f32, 2.2);
                snd::play("ok", 1.0);
                toast("Плити згадали порядок. Прохід відчинено");
                c.save = true;
                changed();
            }
        } else if !ORDER[..c.done].contains(&ic) {
            if c.done > 0 {
                toast("Плити погасли. Спочатку");
            }
            c.done = 0;
            snd::play("error", 0.6);
            c.plates.iter_mut().for_each(|q| q.2.set_modulate(OFF));
        }
        None
    }
}
