//! Тиха Драговина: болото, село на гаті, дзвони з мелодією та серце болота.
use crate::art::{self, Part, merged, part};
use crate::db::{Look, Map};
use crate::g::{self, changed, gm, toast};
use crate::terrain::{BOG_FLATS, on, y};
use crate::util::*;
use crate::world::{Act, Loader, World, cell_free, cell_of, folk, held, particles};
use crate::{rt, snd, world};
use godot::classes::base_material_3d::BillboardMode;
use godot::classes::particle_process_material::{EmissionShape, Parameter};
use godot::classes::*;
use godot::prelude::*;
use std::collections::HashSet;

const TONE: Color = Color::from_rgb(0.66, 0.72, 0.62);
/// Середина двору з дзвонами.
const O: Vector2 = Vector2::new(56.0, -6.0);
/// Мелодія: номери дзвонів.
pub const TUNE: [usize; 5] = [2, 0, 3, 1, 0];
const BELLS: [(f32, f32, [f32; 3], &str); 4] = [(-6.0, -4.0, [1.0, 0.45, 0.35], "Червоний дзвін"), (-2.0, -7.5, [1.0, 0.85, 0.35], "Жовтий дзвін"), (3.0, -7.5, [0.45, 0.95, 0.5], "Зелений дзвін"), (7.0, -4.0, [0.5, 0.7, 1.0], "Синій дзвін")];

pub struct Bog {
    pub motes: Gd<GpuParticles3D>,
    lamps: Vec<Gd<OmniLight3D>>,
    bells: Vec<Gd<Node3D>>,
    heard: usize,
}
fn col(c: [f32; 3]) -> Color {
    rgb(c[0], c[1], c[2])
}

impl World {
    pub async fn build_bog(&mut self, ld: &Loader) {
        let motes = motes();
        self.add(&motes);
        self.bog = Some(Bog { motes, lamps: vec![], bells: vec![], heard: 0 });
        ld.step(0.35, "Наливаю воду").await;
        self.light();
        self.bog_wood();
        ld.step(0.6, "Мощу гать").await;
        self.bog_village();
        self.bog_heart();
        ld.step(0.78, "Вішаю дзвони").await;
        self.bells();
        self.stones();
        self.finds();
        self.camp(36.0, 60.0, 215.0, rgb(0.25, 0.4, 0.2), rgb(0.8, 0.78, 0.55));
        self.portal(on(0.0, 97.0), rgb(0.45, 0.95, 0.5), 1.25, true);
        self.spot(Act::Gate("snow"), 0.0, 97.0, 3.0, "Увійти в портал: Білий Кряж");
        // портал у піски спалахує, коли дзвони задзвонили
        self.portal(on(-9.0, 88.0), rgb(1.0, 0.6, 0.25), 1.1, g::g().bog >= 6);
        self.spot(Act::Gate("sand"), -9.0, 88.0, 3.0, "Увійти в портал: Вигорілі Піски");
    }
    fn bog_clear(&self, x: f32, z: f32, road: f32) -> bool {
        BOG_FLATS.iter().all(|f| dist2(x, z, f[0], f[1]) >= f[2] + 1.0) && self.def.boxes.iter().all(|b| dist2(x, z, b.x, b.z) >= 3.5) && self.t.road(x, z) > road && self.quiet(x, z)
    }
    fn bog_wood(&mut self) {
        let mut k: Map<Vec<Transform3D>> = Map::new();
        let mut used = HashSet::new();
        let mut dens = FastNoiseLite::new_gd();
        dens.set_seed(23);
        dens.set_frequency(0.026);
        for _ in 0..3600 {
            let (x, z) = (self.rr(-122.0, 122.0), self.rr(-122.0, 122.0));
            let edge = x.abs().max(z.abs()) > 92.0;
            if !self.bog_clear(x, z, 4.6) || dens.get_noise_2d(x, z) < if edge { -0.05 } else { 0.06 } || self.t.normal(x, z).y < 0.7 || !cell_free(&used, x, z, 4.0) {
                continue;
            }
            used.insert(cell_of(x, z, 4.0));
            let n = ["DeadTree_1", "DeadTree_3", "DeadTree_5", "TwistedTree_2", "TwistedTree_4", "DeadTree_2"][self.rng.randi() as usize % 6];
            let s = if n.starts_with("Tw") { self.rr(0.5, 0.85) } else { self.rr(0.6, 1.05) };
            let t = self.plant(x, z, s, 0.15, 0.1);
            k.entry(n.into()).or_default().push(t);
            self.solid(x, z, if n.starts_with("Tw") { 0.7 } else { 0.38 }, 4.0);
        }
        for (n, l) in k {
            let m = self.mesh_of(&n, 7.0, 0.05, rgb(0.5, 0.66, 0.42), 0.3);
            self.scatter(&m, &l, 64.0, 0.0, true, false);
        }
        // велетенські гриби: світяться поночі
        let mut caps: Map<Vec<Transform3D>> = Map::new();
        for _ in 0..260 {
            let (x, z) = (self.rr(-108.0, 108.0), self.rr(-108.0, 108.0));
            if !self.bog_clear(x, z, 4.5) || y(x, z) < 0.1 {
                continue;
            }
            let s = self.rr(2.6, 6.5);
            let t = self.plant(x, z, s, 0.05, 0.15);
            caps.entry("Mushroom_Common".into()).or_default().push(t);
            if s > 4.4 {
                self.solid(x, z, 0.09 * s, 2.5);
                if self.rng.randf() < 0.35 {
                    let p = on(x, z) + v3(0.0, 0.3 * s, 0.0);
                    self.far_lamp(rgb(0.45, 1.0, 0.6), 0.9, 5.0, p, 38.0);
                }
            }
        }
        for (n, l) in caps {
            let m = self.mesh_of(&n, 1.0, 0.0, rgb(0.8, 1.0, 0.85), 0.2);
            self.scatter(&m, &l, 64.0, 0.0, true, false);
        }
        let mut rocks: Map<Vec<Transform3D>> = Map::new();
        for _ in 0..150 {
            let (x, z) = (self.rr(-116.0, 116.0), self.rr(-116.0, 116.0));
            if !self.bog_clear(x, z, 4.0) {
                continue;
            }
            let s = self.rr(0.35, 1.1) * if x.abs().max(z.abs()) > 92.0 { 2.4 } else { 1.0 };
            let n = format!("Rock_Medium_{}", self.rng.randi_range(1, 3));
            let t = self.plant(x, z, s, 0.25 * s, 0.3);
            rocks.entry(n.as_str().into()).or_default().push(t);
            self.solid(x, z, 1.35 * s, 3.0);
        }
        for (n, l) in rocks {
            let m = self.mesh_of(&n, 1.0, 0.0, Color::WHITE, 0.0);
            self.scatter(&m, &l, 64.0, 0.0, true, false);
        }
        for (n, cnt, a, b, tint) in [("Grass_Wispy_Tall", 15000, 0.45, 0.95, rgb(0.8, 0.95, 0.5)), ("Grass_Common_Short", 15000, 0.28, 0.5, rgb(0.75, 0.9, 0.45)), ("Fern_1", 900, 0.5, 0.9, rgb(0.6, 0.85, 0.5)), ("Plant_7", 500, 0.6, 1.1, rgb(0.6, 0.8, 0.5))] {
            let mut l = vec![];
            for _ in 0..cnt {
                let (x, z) = (self.rr(-104.0, 104.0), self.rr(-104.0, 104.0));
                let h = y(x, z);
                // очерет тримається берега, решта — сухого
                let ok = if n == "Grass_Wispy_Tall" { (-0.35..0.9).contains(&h) } else { h > 0.35 };
                if !ok || self.t.road(x, z) < 2.4 || dist2(x, z, -26.0, 56.0) < 15.0 || self.t.normal(x, z).y < 0.82 {
                    continue;
                }
                let s = self.rr(a, b);
                l.push(self.plant(x, z, s, 0.02, 0.0));
            }
            let m = self.mesh_of(n, 1.6, 0.14, tint, 1.0);
            self.scatter(&m, &l, 16.0, 46.0, false, true);
        }
        self.quality();
    }
    fn bog_village(&mut self) {
        for (x, z, ry, w, d, f) in [(-37.0, 62.0, 70.0, 6, 8, 1), (-28.0, 70.0, 175.0, 6, 6, 2), (-39.0, 48.0, 100.0, 6, 6, 1), (-17.0, 69.0, 205.0, 4, 6, 1)] {
            self.house(x, z, ry, w, d, f, false, TONE, false);
        }
        // дощатий майдан
        let mut l: Vec<Part> = vec![];
        for i in 0..6 {
            for j in 0..6 {
                if (i == 0 || i == 5) && (j == 0 || j == 5) {
                    continue;
                }
                let (x, z) = (-31.0 + i as f32 * 2.0, 52.0 + j as f32 * 2.0);
                l.push(part("village/Floor_WoodDark", mv(x, y(-26.0, 56.0) + 0.05, z)));
            }
        }
        self.add(&merged(&l, rgb(0.72, 0.72, 0.62)));
        self.props(
            &[("props/Barrel", -31.8, 63.4, 0.0, 1.0, 0.0), ("props/Barrel", -32.6, 64.0, 0.0, 1.0, 0.0), ("village/Prop_Crate", -21.5, 65.0, 20.0, 1.0, 0.0), ("props/Bench", -25.0, 50.4, 10.0, 1.0, 0.0), ("props/Stall_Empty", -33.2, 56.0, 90.0, 1.0, 0.0), ("props/Bucket_Wooden_1", -23.0, 63.0, 0.0, 1.0, 0.0), ("props/Bag", -33.0, 58.6, 40.0, 1.0, 0.0), ("props/Table_Large", -21.0, 50.0, 30.0, 1.0, 0.0)],
            TONE,
        );
        for b in [[-32.2, 63.7, 0.8], [-21.5, 65.0, 0.8], [-33.2, 56.0, 1.1], [-21.0, 50.0, 1.2]] {
            self.solid(b[0], b[1], b[2], 1.8);
        }
        self.fire(on(-26.0, 57.0) + v3(0.0, 0.08, 0.0), 0.8, false);
        self.solid(-26.0, 57.0, 0.5, 0.8);
        for (x, z) in [(-19.5, 54.0), (-32.0, 50.0), (-24.0, 66.5)] {
            let p = on(x, z);
            let mut n = node3();
            n.set_position(p);
            self.add(&n);
            cyl(&mut n, 0.05, 0.07, 2.4, 1.2, &paint(rgb(0.22, 0.16, 0.1)));
            n.add_child(&mi_at(&ball(0.16, &mat(rgb(0.6, 1.0, 0.55), 0.3, 0.0, 3.5)), v3(0.0, 2.45, 0.0)));
            self.far_lamp(rgb(0.6, 1.0, 0.5), 1.3, 7.0, p + v3(0.0, 2.6, 0.0), 45.0);
        }
        self.npc(&Look { tint: Some(rgb(0.55, 0.75, 0.7)), right: held("@staff", 1.0), ..folk("Female_Peasant", "Hair_Bob", rgb(0.3, 0.2, 0.12)) }, -22.5, 59.0, 200.0, "Idle_Talking");
        self.npc(&folk("Male_Peasant", "Hair_Balding Hair_Beard", rgb(0.6, 0.6, 0.58)), -29.5, 61.0, 120.0, "Fixing_Kneeling");
        self.crowd(on(-26.0, 52.0), 13.0, 4, rgb(0.75, 0.9, 0.7));
        self.spot(Act::Odarka, -22.5, 59.0, 3.2, "Поговорити: Одарка-перевізниця");
        self.scroll(on(-13.0, 45.0), "Дошка на гаті", "«Хто йде далі, той іде сам. Дід Мочар не забирає силоміць. Він просто чекає, доки ти сядеш перепочити.»", "Прочитати дошку");
    }
    /// Серце Драговини: коло грибів, покручі та зелене світло.
    fn bog_heart(&mut self) {
        let mut caps = vec![];
        let mut twist = vec![];
        for i in 0..14 {
            let a = TAU * i as f32 / 14.0;
            let (x, z) = (a.cos() * 22.0, -70.0 + a.sin() * 21.0);
            if z > -54.0 && x.abs() < 7.0 {
                continue;
            }
            if i % 2 == 0 {
                caps.push(self.plant(x, z, 8.5, 0.1, 0.1));
                self.solid(x, z, 0.8, 4.0);
                self.far_lamp(rgb(0.4, 1.0, 0.5), 1.6, 9.0, on(x, z) + v3(0.0, 2.6, 0.0), 55.0);
            } else {
                twist.push(self.plant(x, z, 0.95, 0.3, 0.1));
                self.solid(x, z, 1.2, 5.0);
            }
        }
        let big = self.plant(0.0, -97.0, 2.1, 0.6, 0.0);
        twist.push(big);
        self.solid(0.0, -97.0, 2.6, 9.0);
        self.far_lamp(rgb(0.5, 1.0, 0.45), 2.6, 16.0, on(0.0, -92.0) + v3(0.0, 4.0, 0.0), 80.0);
        for (n, l, t) in [("Mushroom_Common", caps, rgb(0.75, 1.0, 0.8)), ("TwistedTree_4", twist, rgb(0.45, 0.6, 0.4))] {
            let m = self.mesh_of(n, 7.0, 0.03, t, 0.3);
            self.scatter(&m, &l, 64.0, 0.0, true, false);
        }
    }
    fn bells(&mut self) {
        let wood = paint(rgb(0.24, 0.17, 0.11));
        for (i, b) in BELLS.iter().enumerate() {
            let p = on(O.x + b.0, O.y + b.1);
            let mut n = node3();
            n.set_position(p);
            n.set_rotation(v3(0.0, (-b.0).atan2(-b.1 + 3.0), 0.0));
            self.add(&n);
            for s in [-1.0, 1.0] {
                cyl(&mut n, 0.1, 0.13, 3.0, 1.5, &wood).set_position(v3(s, 1.5, 0.0));
            }
            let mut beam = mi_at(&boxed(v3(2.5, 0.18, 0.2), &wood), v3(0.0, 3.0, 0.0));
            beam.set_rotation(v3(0.0, 0.0, 0.02));
            n.add_child(&beam);
            // сам дзвін гойдається довкола балки
            let mut h = node3();
            h.set_position(v3(0.0, 2.95, 0.0));
            n.add_child(&h);
            let metal = mat(rgb(0.62, 0.47, 0.22).lerp(col(b.2), 0.35), 0.35, 0.85, 0.0);
            for (r0, r1, hh, yy) in [(0.62, 0.5, 0.18, -1.32), (0.5, 0.34, 0.5, -0.98), (0.34, 0.2, 0.3, -0.58)] {
                let mut c = CylinderMesh::new_gd();
                c.set_bottom_radius(r0);
                c.set_top_radius(r1);
                c.set_height(hh);
                c.set_material(&metal);
                h.add_child(&mi_at(&c, v3(0.0, yy, 0.0)));
            }
            h.add_child(&mi_at(&ball(0.12, &metal), v3(0.0, -1.46, 0.0)));
            h.add_child(&mi_at(&ball(0.1, &mat(col(b.2), 0.3, 0.0, 2.2)), v3(0.0, -0.36, 0.0)));
            self.solid(p.x, p.z, 1.0, 3.0);
            let l = lamp(col(b.2), 0.0, 7.0, p + v3(0.0, 2.0, 0.0));
            self.add(&l);
            let g = self.bog.as_mut().unwrap();
            g.lamps.push(l);
            g.bells.push(h);
            self.spot(Act::Bell(i), p.x, p.z, 2.7, &format!("Ударити: {}", b.3.to_lowercase()));
        }
        let p = on(O.x, O.y + 4.0);
        let mut m = art::monolith();
        m.set_position(p);
        m.set_scale(Vector3::ONE * 0.75);
        self.add(&m);
        self.solid(p.x, p.z, 0.7, 2.0);
        self.glow(p + v3(0.0, 1.4, 0.0), rgb(0.6, 1.0, 0.6), 1.6);
        self.spot(Act::Tune, p.x, p.z, 2.8, "Послухати камінь");
        self.story_box("bell_chest", on(O.x + 11.0, O.y + 5.0), -110.0, 2.8, 320, "a_bell", Some("bells"));
    }
    /// Звук і спалах одного дзвона.
    fn ring_bell(&mut self, i: usize) {
        snd::pitched("horn", 0.8, [0.72, 0.9, 1.14, 1.42][i]);
        let b = self.bog.as_mut().unwrap();
        b.lamps[i].set_param(light_3d::Param::ENERGY, 5.0);
        slide(&b.lamps[i], "light_energy", 0.0f32, 0.8);
        let h = b.bells[i].clone();
        rt::spawn(async move {
            for (a, t) in [(0.35f32, 0.16), (-0.25, 0.26), (0.13, 0.24), (0.0, 0.22)] {
                if !h.is_instance_valid() {
                    return;
                }
                slide(&h, "rotation:x", a, t);
                rt::sleep(t as f64).await;
            }
        });
    }
}

/// Камінь співає мелодію.
pub async fn sing() {
    if g::found("bells") {
        toast("Камінь мовчить: усе вже сказано");
        return;
    }
    world::wm().bog.as_mut().unwrap().heard = 0;
    rt::sleep(0.4).await;
    for i in TUNE {
        world::wm().ring_bell(i);
        rt::sleep(0.75).await;
    }
    toast("Повтори мелодію: удар дзвони в тому самому порядку");
}
/// Ярина б'є в дзвін.
pub fn strike(i: usize) {
    let mut w = world::wm();
    w.ring_bell(i);
    if g::found("bells") {
        return;
    }
    let b = w.bog.as_mut().unwrap();
    b.heard = if TUNE[b.heard] == i {
        b.heard + 1
    } else if TUNE[0] == i {
        1
    } else {
        if b.heard > 0 {
            toast("Не та нота. Мелодія починається спочатку");
        }
        0
    };
    if b.heard < TUNE.len() {
        return;
    }
    b.heard = 0;
    {
        let mut s = gm();
        s.found.push("bells".into());
        if s.bog == 3 {
            s.bog = 4;
        }
    }
    snd::play("ok", 1.0);
    toast("Дзвони відповіли один одному. Туман над північчю розступився");
    changed();
}
/// Світляки над водою.
fn motes() -> Gd<GpuParticles3D> {
    let mut pm = ParticleProcessMaterial::new_gd();
    pm.set_emission_shape(EmissionShape::BOX);
    pm.set_emission_box_extents(v3(24.0, 2.6, 24.0));
    pm.set_direction(Vector3::UP);
    pm.set_spread(180.0);
    pm.set_param_min(Parameter::INITIAL_LINEAR_VELOCITY, 0.1);
    pm.set_param_max(Parameter::INITIAL_LINEAR_VELOCITY, 0.5);
    pm.set_gravity(Vector3::ZERO);
    pm.set_turbulence_enabled(true);
    pm.set_turbulence_noise_strength(0.8);
    let m = sprite_mat(Some(&art::blob()), rgba(0.75, 1.5, 0.5, 0.9), true, BillboardMode::ENABLED);
    let mut g = particles(&pm, &m, v2(0.12, 0.12), 170, 6.0, 30);
    g.set_use_local_coordinates(false);
    g.set_visibility_aabb(Aabb::new(v3(-30.0, -12.0, -30.0), v3(60.0, 24.0, 60.0)));
    g
}
