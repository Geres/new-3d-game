//! Далекі терени: краєвиди, оселі, святилища, цікаві місця й довантаження всього довкола героїні.
use crate::art::{self, Part, merged, part};
use crate::db::{Id, Look, Poi, db};
use crate::flora::Dice;
use crate::g::{self, g, toast};
use crate::terrain::{Land, edge, on, y};
use crate::util::*;
use crate::world::{Act, World, folk, noble};
use godot::classes::*;
use godot::prelude::*;
use std::collections::{HashMap, HashSet};

/// Далі від середини землі рослини садить цей модуль, а ближче — модуль самої землі.
const INNER: f32 = 122.0;
const CELL: f32 = crate::flora::CELL;
const NEAR: f32 = 165.0;

#[derive(Default)]
pub struct Stream {
    chunks: Vec<(Gd<Node3D>, Option<Gd<Node3D>>)>,
    /// Стовбури й камені: x, z, радіус, висота.
    solids: HashMap<(i32, i32), Vec<[f32; 4]>>,
    bodies: HashMap<(i32, i32), Gd<StaticBody3D>>,
    grass: HashMap<(i32, i32), Vec<Gd<Node3D>>>,
    kinds: Vec<Sprout>,
    pub turf: Option<crate::flora::Turf>,
}
/// Підлісок: модель, скільки на клітинку, розмір, де росте.
struct Sprout {
    mesh: crate::world::MeshPart,
    n: usize,
    size: (f32, f32),
    zones: &'static [&'static str],
}
fn cell(x: f32, z: f32) -> (i32, i32) {
    ((x / CELL).floor() as i32, (z / CELL).floor() as i32)
}
type Tree = (&'static [&'static str], (f32, f32), [f32; 3], f32);
/// Що росте в краю: породи, розмір, відтінок листя, густота.
fn trees_of(land: Land, zone: &str) -> Option<Tree> {
    Some(match (land, zone) {
        (Land::Sand, "oasis") => (&["@Palm"], (0.8, 1.3), [0.75, 1.0, 0.5], 0.62),
        (Land::Sand, "burnt") => (&["DeadTree_1", "DeadTree_3"], (0.5, 0.9), [1.0, 1.0, 1.0], 0.3),
        (Land::Sand, "glass") => (&["@Glass"], (0.6, 2.0), [1.0, 1.0, 1.0], 0.42),
        (Land::Sand, "stones") => (&["@Cactus", "DeadTree_5"], (0.7, 1.2), [1.0, 1.0, 1.0], 0.16),
        (Land::Sand, "salt") => return None,
        (Land::Sand, _) => (&["@Cactus"], (0.6, 1.35), [1.0, 1.0, 1.0], 0.2),
        (_, "autumn") => (&["CommonTree_3", "CommonTree_1", "CommonTree_2"], (0.85, 1.4), [1.35, 0.68, 0.3], 0.75),
        (_, "birch") => (&["CommonTree_4", "CommonTree_2"], (0.8, 1.25), [1.25, 1.2, 0.55], 0.7),
        (Land::City, "pine") => (&["Pine_2", "Pine_4"], (0.9, 1.6), [0.5, 0.65, 0.75], 0.65),
        (_, "pine") => (&["Pine_1", "Pine_3", "Pine_4", "Pine_5"], (1.0, 1.9), [0.72, 0.9, 0.75], 0.95),
        (_, "flowers") => (&["CommonTree_5", "CommonTree_1"], (0.8, 1.2), [1.1, 0.95, 0.8], 0.12),
        (Land::City, "meadow") => (&["DeadTree_2", "Pine_2"], (0.6, 1.0), [0.5, 0.62, 0.7], 0.15),
        (_, "meadow") => (&["CommonTree_1", "CommonTree_5"], (0.9, 1.5), [0.95, 0.95, 0.7], 0.14),
        (_, "burnt") => (&["DeadTree_1", "DeadTree_3", "DeadTree_4"], (0.6, 1.0), [1.0, 1.0, 1.0], 0.5),
        (Land::Snow, "stones") => (&["Pine_2"], (0.6, 1.0), [0.7, 0.85, 0.95], 0.12),
        (_, "stones") => (&["Pine_2", "DeadTree_5"], (0.6, 1.0), [0.8, 0.85, 0.65], 0.16),
        (Land::Bog, "lake") => (&["DeadTree_2", "TwistedTree_3"], (0.5, 0.8), [0.5, 0.66, 0.42], 0.25),
        (Land::Snow, "lake") => (&["Pine_1", "Pine_2"], (0.8, 1.3), [0.75, 0.9, 0.95], 0.3),
        (_, "lake") => (&["CommonTree_4", "CommonTree_2"], (0.8, 1.2), [0.8, 1.0, 0.7], 0.35),
        (_, "orchard") => (&["CommonTree_5"], (0.65, 0.85), [0.8, 0.85, 1.1], 0.5),
        (_, "quarter") => (&["DeadTree_1", "DeadTree_4"], (0.5, 0.85), [0.6, 0.6, 0.6], 0.12),
        (_, "dead") => (&["DeadTree_1", "DeadTree_2", "DeadTree_3", "DeadTree_5"], (0.6, 1.1), [1.0, 1.0, 1.0], 0.8),
        (_, "taiga") => (&["Pine_1", "Pine_3", "Pine_5"], (1.0, 2.0), [0.72, 0.88, 0.95], 1.0),
        (_, "spring") => (&["CommonTree_2", "Pine_1"], (0.8, 1.2), [0.9, 1.1, 0.7], 0.3),
        (_, "ice") => return None,
        (_, "shroom") => (&["@Mushroom_Common"], (2.5, 8.5), [0.85, 0.8, 1.15], 0.8),
        (_, "reeds") => (&["DeadTree_2"], (0.4, 0.7), [1.0, 1.0, 1.0], 0.1),
        (_, "moss") => (&["TwistedTree_2", "TwistedTree_4", "TwistedTree_5"], (0.6, 1.1), [0.45, 0.7, 0.35], 0.6),
        (Land::City, _) => (&["DeadTree_1", "Pine_2", "DeadTree_3"], (0.55, 0.95), [0.5, 0.62, 0.72], 0.3),
        (Land::Snow, _) => (&["Pine_1", "Pine_3", "Pine_2"], (0.9, 1.7), [0.75, 0.9, 0.95], 0.6),
        (Land::Bog, _) => (&["DeadTree_1", "DeadTree_3", "TwistedTree_2"], (0.6, 1.0), [0.5, 0.66, 0.42], 0.5),
        _ => (&["CommonTree_1", "CommonTree_3", "Pine_3"], (0.85, 1.35), [0.95, 0.95, 0.75], 0.5),
    })
}

/// Відбитки осель для пошуку найму: назва списку -> кого наймати.
/// Зі списку лишає спільних і тих, хто служить саме цьому героєві.
pub fn mine(l: &[Id]) -> Vec<Id> {
    let h = crate::g::g().hero;
    let (own, all): (Vec<Id>, Vec<Id>) = l.iter().filter(|i| crate::db::unit(i).only.is_none_or(|o| o == h)).partition(|i| crate::db::unit(i).only.is_some());
    own.into_iter().chain(all).collect()
}
pub fn recruits(k: &str) -> &'static [Id] {
    let u = &db().u;
    match k {
        "recruits_city" => &u.recruits_city,
        "recruits_snow" => &u.recruits_snow,
        "recruits_bog" => &u.recruits_bog,
        "recruits_sand" => &u.recruits_sand,
        "recruits_camp" => &u.recruits_camp,
        // «recruits_salt» і решта нових земель
        k => k.strip_prefix("recruits_").and_then(|l| u.recruits_far.get(l)).unwrap_or(if k == "recruits" { &u.recruits } else { &u.recruits_camp }),
    }
}
pub fn poi_key(land: Land, i: usize) -> Id {
    Id::new(&format!("p_{}{i}", land.id()))
}

impl World {
    pub async fn build_far(&mut self) {
        if self.land == Land::Crypt {
            return;
        }
        for (i, p) in self.def.pois.iter().enumerate() {
            match p.kind.s() {
                "hamlet" if self.land.wild() => self.wild_hamlet(i, p),
                "well" | "view" if self.land.wild() => self.wild_poi(i, p),
                "hamlet" => self.hamlet(i, p),
                "shrine" => self.shrine(i, p),
                "well" => self.well(i, p),
                "school" => self.school(i, p),
                "altar" => self.altar(i, p),
                _ => self.landmark(p),
            }
        }
        let cols = [(rgb(0.55, 0.2, 0.45), rgb(0.9, 0.8, 0.6)), (rgb(0.2, 0.42, 0.3), rgb(0.88, 0.84, 0.65)), (rgb(0.65, 0.4, 0.12), rgb(0.85, 0.82, 0.78))];
        for (i, c) in self.def.camps.iter().enumerate() {
            let (a, b) = cols[i % 3];
            self.camp(c.x, c.z, c.yaw, a, b);
        }
        if self.land == Land::City {
            self.quarters();
        }
    }
    /// Чи вільне місце від доріг, води, майданчиків і речей.
    pub fn far_free(&self, x: f32, z: f32, road: f32) -> bool {
        let h = y(x, z);
        self.t.road(x, z) > road && (self.land == Land::City || self.t.river(x, z) > 10.5 || (self.land == Land::Bog && h > 0.2)) && self.t.normal(x, z).y > 0.74 && self.def.flats.iter().all(|f| (x - f[0]).abs() > f[2] || (z - f[1]).abs() > f[2] || dist2(x, z, f[0], f[1]) > f[2] + 1.0) && self.quiet(x, z) && self.def.boxes.iter().all(|b| dist2(x, z, b.x, b.z) > 3.5) && self.def.stones.iter().all(|b| dist2(x, z, b.x, b.z) > 4.0) && self.def.finds.iter().all(|b| dist2(x, z, b.x, b.z) > 1.6)
    }
    /// Колізія, що з'являється лише поруч із героїнею.
    pub(crate) fn lazy(&mut self, x: f32, z: f32, r: f32, h: f32) {
        self.stream.solids.entry(cell(x, z)).or_default().push([x, z, r, h]);
        self.blockers.push([x, z, r]);
    }
    /// Ліси, каміння й гриби далеких теренів.
    pub fn far_wood(&mut self) {
        // нові землі розсипають усе самі, за своїми списками
        if self.land == Land::Crypt || self.land.wild() {
            return;
        }
        // за туманом Кряжа й Драговини дерев однаково не видно
        let seen = match self.land {
            Land::Snow => 215.0,
            Land::Bog => 200.0,
            _ => 260.0,
        };
        let mut d = Dice(0x9E37_79B9_7F4A_7C15 ^ (self.land.num() as u64 + 3) * 7_919);
        let mut dens = FastNoiseLite::new_gd();
        dens.set_seed(61);
        dens.set_frequency(0.02);
        let mut used: HashSet<(i32, i32)> = HashSet::new();
        let mut sets: indexmap::IndexMap<(&'static str, [u32; 3]), Vec<Transform3D>> = indexmap::IndexMap::new();
        let lim = edge() + 6.0;
        for _ in 0..62000 {
            let (x, z) = (d.range(-lim, lim), d.range(-lim, lim));
            if x.abs().max(z.abs()) < INNER || (self.land == Land::City && x.abs() < 62.0 && (-108.0..92.0).contains(&z)) {
                continue;
            }
            let zone = self.t.zone(x, z);
            let Some((names, size, tint, thick)) = trees_of(self.land, zone) else { continue };
            // сади стоять рядами
            let (x, z) = if zone == "orchard" { ((x / 6.0).round() * 6.0, (z / 6.0).round() * 6.0) } else { (x, z) };
            let step = if zone == "orchard" { 6.0 } else { 4.2 };
            let key = ((x / step).round() as i32, (z / step).round() as i32);
            if used.contains(&key) || dens.get_noise_2d(x, z) * 0.9 + 0.32 > thick + d.next() * 0.25 || !self.far_free(x, z, 4.6) {
                continue;
            }
            used.insert(key);
            let n = d.pick(names);
            let s = d.range(size.0, size.1);
            let b = Basis::from_axis_angle(Vector3::UP, d.next() * TAU).scaled(Vector3::ONE * s);
            sets.entry((n, tint.map(|c| c.to_bits()))).or_default().push(xform(b, v3(x, y(x, z) - 0.1, z)));
            if self.land == Land::Sand && n.starts_with('@') {
                self.lazy(x, z, if n == "@Glass" { 0.5 * s } else { 0.3 }, 3.0);
            } else if n.starts_with('@') {
                if s > 4.0 {
                    self.lazy(x, z, 0.09 * s, 2.5);
                }
            } else {
                self.lazy(x, z, if n.starts_with("Tw") { 0.7 } else { 0.38 }, 4.0);
            }
        }
        for ((n, tint), l) in sets {
            let t = tint.map(f32::from_bits);
            if self.land == Land::Sand && n.starts_with('@') {
                let m = self.own_mesh(n);
                self.scatter(&m, &l, 64.0, seen, true, false);
                continue;
            }
            let m = self.mesh_of(n.trim_start_matches('@'), 7.0, if self.land == Land::Home { 0.14 } else { 0.05 }, rgb(t[0], t[1], t[2]), 0.33);
            if self.land == Land::Snow && t[2] > 0.9 {
                for i in 0..m.0.get_surface_count() {
                    if let Some(mut s) = m.0.surface_get_material(i).and_then(|x| x.try_cast::<ShaderMaterial>().ok()) {
                        s.set_shader_parameter("snow", &0.85.to_variant());
                    }
                }
            }
            self.scatter(&m, &l, 64.0, seen, true, false);
        }
        // каміння: на кам'яних полях його багато й воно більше
        let mut rocks: HashMap<&'static str, Vec<Transform3D>> = HashMap::new();
        for _ in 0..5200 {
            let (x, z) = (d.range(-lim, lim), d.range(-lim, lim));
            if x.abs().max(z.abs()) < INNER || (self.land == Land::City && x.abs() < 62.0) {
                continue;
            }
            let field = self.t.zone(x, z) == "stones";
            if (!field && d.next() < 0.72) || !self.far_free(x, z, 4.0) {
                continue;
            }
            let s = if field { d.range(0.5, 2.6) } else { d.range(0.35, 1.1) };
            let b = Basis::from_axis_angle(Vector3::UP, d.next() * TAU).scaled(v3(s, s * d.range(0.8, 1.5), s));
            rocks.entry(d.pick(&["Rock_Medium_1", "Rock_Medium_2", "Rock_Medium_3"])).or_default().push(xform(b, v3(x, y(x, z) - 0.25 * s, z)));
            self.lazy(x, z, 1.3 * s, 3.0);
        }
        for (n, l) in rocks {
            let m = self.mesh_of(n, 1.0, 0.0, if self.land == Land::City { rgb(0.6, 0.66, 0.78) } else { Color::WHITE }, 0.0);
            if self.land == Land::Sand {
                crate::sand::warm(&m);
            }
            let out = self.scatter(&m, &l, 64.0, seen, true, false);
            if self.land == Land::Snow {
                self.cap_all(out);
            }
        }
        self.sprouts();
    }
    /// Папороть, гриби й кущики, що довантажуються; траву сіє `flora.rs`.
    fn sprouts(&mut self) {
        type S = (&'static str, usize, (f32, f32), [f32; 3], &'static [&'static str]);
        let l: &[S] = match self.land {
            Land::Home => &[
                ("Fern_1", 60, (0.5, 0.95), [0.8, 0.95, 0.6], &["pine", "birch"]),
                ("Bush_Common", 9, (0.5, 0.9), [0.6, 0.7, 0.45], &["autumn"]),
                ("Mushroom_Common", 14, (0.5, 1.1), [1.0, 1.0, 1.0], &["pine", "autumn"]),
            ],
            Land::City | Land::Wild(_) => &[],
            Land::Snow => &[
                ("Fern_1", 40, (0.5, 0.9), [0.7, 1.0, 0.6], &["spring"]),
            ],
            Land::Sand => &[
                ("Fern_1", 50, (0.5, 1.0), [0.75, 1.0, 0.5], &["oasis"]),
                ("Plant_7", 30, (0.6, 1.1), [0.8, 1.0, 0.5], &["oasis"]),
            ],
            _ => &[
                ("Fern_1", 60, (0.6, 1.1), [0.6, 0.85, 0.5], &["moss", "base", "shroom"]),
                ("Mushroom_Common", 46, (0.6, 1.8), [0.8, 1.0, 1.1], &["shroom"]),
                ("Mushroom_Laetiporus", 10, (0.8, 1.6), [1.0, 1.0, 1.0], &["shroom", "moss"]),
                ("Plant_7", 26, (0.6, 1.1), [0.6, 0.8, 0.5], &["base", "flowers"]),
            ],
        };
        for q in l {
            let m = self.mesh_of(q.0, 1.5, 0.13, rgb(q.3[0], q.3[1], q.3[2]), 1.0);
            self.stream.kinds.push(Sprout { mesh: m, n: q.1, size: q.2, zones: q.4 });
        }
    }
    fn sow(&mut self, c: (i32, i32)) -> Vec<Gd<Node3D>> {
        let mut out = self.sow_turf(c);
        let kinds = std::mem::take(&mut self.stream.kinds);
        for (k, s) in kinds.iter().enumerate() {
            let mut d = Dice(((c.0 + 4096) as u64) << 32 | ((c.1 + 4096) as u64) << 8 | (k as u64 + 1));
            (0..4).for_each(|_| {
                d.next();
            });
            let mut l = vec![];
            for _ in 0..s.n {
                let (x, z) = ((c.0 as f32 + d.next()) * CELL, (c.1 as f32 + d.next()) * CELL);
                let (turn, size) = (d.next(), d.range(s.size.0, s.size.1));
                if x.abs().max(z.abs()) < 101.0 || x.abs().max(z.abs()) > edge() + 4.0 || !s.zones.contains(&self.t.zone(x, z)) || self.t.road(x, z) < 2.5 {
                    continue;
                }
                let h = y(x, z);
                let ok = match self.land {
                    Land::Bog => h > 0.3,
                    Land::Home | Land::Snow | Land::Sand => self.t.river(x, z) > 8.5,
                    _ => true,
                };
                if ok && self.t.normal(x, z).y > 0.84 {
                    l.push(xform(Basis::from_axis_angle(Vector3::UP, turn * TAU).scaled(Vector3::ONE * size), v3(x, h - 0.01, z)));
                }
            }
            if l.is_empty() {
                continue;
            }
            // дрібніші клаптики: дальні не малюються
            for m in self.scatter(&s.mesh, &l, 16.0, 46.0, false, true) {
                out.push(m.upcast());
            }
        }
        self.stream.kinds = kinds;
        out
    }

    /// Довантажує землю, траву, колізії та ворогів довкола героїні; `all` — усе одразу.
    pub fn follow(&mut self, p: Vector3, all: bool) {
        if self.land == Land::Crypt && !self.stream.chunks.is_empty() {
            self.fill_sites(p, all);
            return;
        }
        if self.stream.chunks.is_empty() {
            let side = self.t.chunks();
            for i in 0..side * side {
                // під землею потрібен лише клаптик довкола
                let (mx, mz) = self.t.middle(i % side, i / side);
                if self.land == Land::Crypt && mx.abs().max(mz.abs()) > 200.0 {
                    continue;
                }
                let m = self.t.chunk(i % side, i / side, if self.land == Land::Crypt { 1 } else { 4 });
                self.root.add_child(&m);
                self.stream.chunks.push((m.upcast(), None));
            }
            if self.land == Land::Crypt {
                self.fill_sites(p, all);
                return;
            }
        }
        let side = self.t.chunks();
        let mut budget = if all { usize::MAX } else { 1 };
        for i in 0..self.stream.chunks.len() {
            let (cx, cz) = (i % side, i / side);
            let (mx, mz) = self.t.middle(cx, cz);
            let d = (mx - p.x).abs().max((mz - p.z).abs());
            let q = &mut self.stream.chunks[i];
            if q.1.is_none() && d < 128.0 && budget > 0 {
                let m = self.t.chunk(cx, cz, 1);
                self.root.add_child(&m);
                q.0.set_visible(false);
                q.1 = Some(m.upcast());
                budget -= 1;
            } else if q.1.is_some() && d > 176.0 {
                kill(q.1.take());
                q.0.set_visible(true);
            }
        }
        let c = cell(p.x, p.z);
        // колізії поруч
        for j in -1..=1 {
            for i in -1..=1 {
                let k = (c.0 + i, c.1 + j);
                if self.stream.bodies.contains_key(&k) {
                    continue;
                }
                let mut b = StaticBody3D::new_alloc();
                for q in self.stream.solids.get(&k).into_iter().flatten() {
                    let mut s = CylinderShape3D::new_gd();
                    s.set_radius(q[2]);
                    s.set_height(q[3]);
                    let mut n = CollisionShape3D::new_alloc();
                    n.set_shape(&s);
                    n.set_position(v3(q[0], y(q[0], q[1]) + q[3] * 0.5 - 0.3, q[1]));
                    b.add_child(&n);
                }
                self.root.add_child(&b);
                self.stream.bodies.insert(k, b);
            }
        }
        let far: Vec<_> = self.stream.bodies.keys().copied().filter(|k| (k.0 - c.0).abs().max((k.1 - c.1).abs()) > 2).collect();
        for k in far {
            kill(self.stream.bodies.remove(&k));
        }
        self.brush(p);
        if self.stream.turf.is_none() {
            self.stream.turf = Some(self.turf());
            self.flora_quality(g::cfg().look());
        }
        // трава: одна клітинка за кадр
        let mut budget = if all { usize::MAX } else { 1 };
        let mut l: Vec<(i32, i32)> = (-2..=2).flat_map(|j| (-2..=2).map(move |i| (c.0 + i, c.1 + j))).filter(|k| !self.stream.grass.contains_key(k)).collect();
        l.sort_by_key(|k| (k.0 - c.0).abs().max((k.1 - c.1).abs()));
        for k in l {
            if budget == 0 {
                break;
            }
            budget -= 1;
            let v = self.sow(k);
            self.stream.grass.insert(k, v);
        }
        let far: Vec<_> = self.stream.grass.keys().copied().filter(|k| (k.0 - c.0).abs().max((k.1 - c.1).abs()) > 3).collect();
        for k in far {
            for n in self.stream.grass.remove(&k).unwrap() {
                kill(Some(n));
            }
        }
        self.fill_sites(p, all);
    }
    /// Вороги на полі з'являються здалеку й зникають, коли героїня пішла геть.
    fn fill_sites(&mut self, p: Vector3, all: bool) {
        let near = |s: &crate::world::Site| dist2(s.pos.x, s.pos.z, p.x, p.z);
        let far: Vec<Id> = self.sites.iter().filter(|(_, s)| s.filled && near(s) > NEAR + 40.0).map(|q| *q.0).collect();
        for id in far {
            let s = &mut self.sites[&id];
            clear_kids(&s.node);
            s.filled = false;
        }
        let new: Vec<Id> = self.sites.iter().filter(|(_, s)| s.live && !s.filled && near(s) < NEAR).map(|q| *q.0).collect();
        for id in new.into_iter().take(if all { 99 } else { 1 }) {
            self.muster(id);
        }
        // що героїня бачила, те з'являється на карті
        let mut seen: Vec<Id> = self.sites.iter().filter(|(_, s)| near(s) < NEAR).map(|q| *q.0).collect();
        seen.extend(self.def.pois.iter().enumerate().filter(|(_, q)| dist2(q.x, q.z, p.x, p.z) < 90.0).map(|(i, _)| poi_key(self.land, i)));
        // нерозкриті скрині, повз які проходила
        seen.extend(self.uses.iter().filter_map(|u| match &u.act {
            Act::Box { key, .. } if dist2(u.pos.x, u.pos.z, p.x, p.z) < 32.0 && !g::found(key) => Some(box_seen(key)),
            _ => None,
        }));
        seen.retain(|k| !g().seen.contains(k));
        if !seen.is_empty() {
            g::gm().seen.extend(seen);
        }
    }
    /// Повертає несюжетних ворогів, коли минув їхній час.
    pub fn revive(&mut self, p: Vector3) {
        self.lay(Some(p));
        let now = g::now();
        for (id, s) in self.sites.iter_mut().filter(|(id, s)| !s.live && db().battles[*id].again) {
            if g().felled.get(id).is_none_or(|t| now >= *t) && dist2(s.pos.x, s.pos.z, p.x, p.z) > 60.0 {
                s.live = true;
                s.filled = false;
                s.node.set_visible(true);
            }
        }
    }

    // ---------- оселі ----------
    fn hamlet(&mut self, i: usize, p: &'static Poi) {
        let tone = match self.land {
            Land::City => rgb(0.55, 0.6, 0.72),
            Land::Snow => rgb(0.72, 0.78, 0.9),
            Land::Bog => rgb(0.66, 0.72, 0.62),
            Land::Sand => rgb(1.15, 0.95, 0.72),
            _ => Color::WHITE,
        };
        let q: Vec<&str> = p.key.split('|').collect();
        let from = self.root.get_child_count();
        let b = turn(p.yaw);
        let at = |a: f32, c: f32| {
            let v = v3(p.x, 0.0, p.z) + b * v3(a, 0.0, c);
            (v.x, v.z)
        };
        let brick = i % 2 == 0 || self.land == Land::Snow;
        for (k, (a, c, r, w, d)) in [(-12.0, -6.0, 65.0, 6, 8), (0.0, -14.0, 0.0, 6, 6), (12.5, -5.0, -70.0, 6, 6), (-9.0, 11.0, 140.0, 4, 6)].into_iter().enumerate() {
            if k == 3 && i % 3 == 0 {
                continue;
            }
            let (x, z) = at(a, c);
            self.house(x, z, p.yaw + r, w, d, if (k + i) % 3 == 0 { 2 } else { 1 }, brick, tone, false);
        }
        for (k, (n, a, c, r)) in [("props/Barrel", 5.0, -8.0, 1.0), ("village/Prop_Crate", -5.5, -9.0, 0.9), ("props/Bench", 3.6, 1.6, 0.0), ("props/Stall_Cart_Empty", -4.6, 3.0, 1.2), ("village/Prop_Wagon", 9.0, 6.5, 1.6), ("props/Bucket_Wooden_1", 1.8, -5.0, 0.0)].into_iter().enumerate() {
            let (x, z) = at(a, c);
            self.props(&[(n, x, z, p.yaw + k as f32 * 50.0, 1.0, 0.0)], tone);
            if r > 0.0 {
                self.solid(x, z, r, 1.7);
            }
        }
        let f = at(0.0, 0.0);
        if self.land == Land::Snow {
            self.snow_since(from);
        }
        self.fire(on(f.0, f.1), 0.85, false);
        self.solid(f.0, f.1, 0.5, 0.8);
        let col = |t: &str| {
            let c: Vec<f32> = t.split(',').map(|x| x.parse().unwrap()).collect();
            rgb(c[0], c[1], c[2])
        };
        let mut l = if q[2] == "Male_Noble" { noble(q[3], col(q[4])) } else { folk(q[2], q[3], col(q[4])) };
        if q[2] == "Male_Wizard" {
            l.parts = vec!["Wizard".into()];
        }
        l.tint = Some(col(q[5]));
        let (x, z) = at(-2.4, 5.0);
        self.npc(&l, x, z, p.yaw, "Idle_Talking");
        self.spot(Act::Hamlet(i), x, z, 3.2, &format!("{}: {}", p.name, p.text.split('|').next().unwrap()));
        let she = i % 2 == 0;
        let (x, z) = at(3.4, -3.4);
        self.npc(&Look { tint: Some(tone), ..folk(if she { "Female_Peasant" } else { "Male_Peasant" }, if she { "Hair_Long" } else { "Hair_Buzzed" }, rgb(0.35, 0.22, 0.12)) }, x, z, p.yaw + 200.0, ["Idle", "Fixing_Kneeling", "Idle_FoldArms"][i % 3]);
        self.crowd(on(p.x, p.z), 9.0, 2, tone);
    }
    /// Святилище: коло каменів і світло, що чекає одного дотику.
    pub fn shrine(&mut self, i: usize, p: &'static Poi) {
        let c = on(p.x, p.z);
        let g_ = mat(rgb(0.42, 0.44, 0.48), 0.95, 0.0, 0.0);
        for k in 0..6 {
            let a = TAU * k as f32 / 6.0 + p.yaw;
            let o = on(p.x + a.cos() * 4.6, p.z + a.sin() * 4.6);
            let h = 2.0 + (k % 3) as f32 * 0.7;
            let mut m = mi_at(&boxed(v3(0.8, h, 0.5), &g_), o + v3(0.0, h * 0.45, 0.0));
            m.set_rotation(v3(0.06 * (k as f32 - 2.5), -a, 0.05));
            self.add(&m);
            self.solid(o.x, o.z, 0.5, 2.5);
        }
        let mut m = art::monolith();
        m.set_position(c);
        m.set_scale(Vector3::ONE * 0.62);
        self.add(&m);
        self.solid(c.x, c.z, 0.6, 2.0);
        let key = poi_key(self.land, i);
        if !g::found(&key) {
            let l = self.glow(c + v3(0.0, 1.5, 0.0), rgb(1.0, 0.85, 0.5), 2.6);
            self.glows.insert(key, l);
            self.far_lamp(rgb(1.0, 0.8, 0.45), 2.0, 8.0, c + v3(0.0, 1.8, 0.0), 60.0);
        }
        self.spot(Act::Shrine(i), p.x, p.z, 3.0, &p.name);
    }
    /// Вівтар предків: кам'яне коло на узвишші, чаша з вогнем і плита. Більший за святилище, і дар дає більший.
    fn altar(&mut self, i: usize, p: &'static Poi) {
        let c = on(p.x, p.z);
        let turn = Basis::from_axis_angle(Vector3::UP, p.yaw.to_radians());
        let (stone, trim) = match self.land {
            Land::Home => (rgb(0.5, 0.48, 0.44), rgb(1.0, 0.72, 0.3)),
            Land::City => (rgb(0.36, 0.36, 0.42), rgb(0.7, 0.55, 1.0)),
            Land::Snow => (rgb(0.62, 0.7, 0.78), rgb(0.4, 0.75, 1.0)),
            Land::Bog => (rgb(0.34, 0.4, 0.32), rgb(0.45, 1.0, 0.6)),
            Land::Wild(_) => {
                let t = crate::wild::tone(self.land).unwrap();
                let c = |k: usize| (t.rock2[k] * 1.6).min(0.8);
                (rgb(c(0), c(1), c(2)), if t.liq == [0.0; 3] { rgb(1.0, 0.78, 0.4) } else { rgb(t.liq[0], t.liq[1], t.liq[2]).lerp(rgb(1.0, 0.8, 0.5), 0.35) })
            }
            _ => (rgb(0.7, 0.52, 0.36), rgb(1.0, 0.5, 0.25)),
        };
        let s = mat(stone, 0.95, 0.0, 0.0);
        let dark = mat(stone.darkened(0.35), 0.9, 0.0, 0.0);
        let gem = mat(trim, 0.3, 0.0, 2.2);
        let mut n = node3();
        n.set_position(c);
        n.set_basis(turn);
        self.add(&n);
        cyl(&mut n, 5.6, 5.9, 0.24, 0.02, &s);
        cyl(&mut n, 3.3, 3.6, 0.2, 0.2, &dark);
        // стовпи з капітелями; два з них давно впали
        for k in 0..8 {
            let a = TAU * (k as f32 + 0.5) / 8.0;
            let o = v3(a.sin() * 4.9, 0.0, a.cos() * 4.9);
            let h = [3.6, 3.4, 1.2, 3.5, 3.6, 3.3, 0.9, 3.5][k];
            cyl(&mut n, 0.34, 0.42, h, h * 0.5, &s).set_position(o + v3(0.0, h * 0.5, 0.0));
            cyl(&mut n, 0.55, 0.55, 0.24, 0.2, &dark).set_position(o + v3(0.0, 0.2, 0.0));
            if h > 2.0 {
                n.add_child(&mi_at(&boxed(v3(0.95, 0.24, 0.95), &dark), o + v3(0.0, h + 0.1, 0.0)));
                n.add_child(&mi_at(&boxed(v3(0.12, 0.5, 0.12), &gem), o * 0.925 + v3(0.0, 1.9, 0.0)));
            } else {
                let mut m = mi_at(&boxed(v3(0.62, 0.62, 2.1), &s), o * 1.28 + v3(0.0, 0.2, 0.0));
                m.set_rotation(v3(0.1, a + 0.7, 0.3));
                n.add_child(&m);
            }
            let g = c + turn * o;
            self.solid(g.x, g.z, 0.5, 3.0);
        }
        // плита й чаша
        n.add_child(&mi_at(&boxed(v3(1.5, 0.8, 0.8), &dark), v3(0.0, 0.7, 0.0)));
        n.add_child(&mi_at(&boxed(v3(2.3, 0.22, 1.3), &s), v3(0.0, 1.2, 0.0)));
        n.add_child(&mi_at(&boxed(v3(1.6, 0.1, 0.06), &gem), v3(0.0, 0.8, 0.41)));
        cyl(&mut n, 0.5, 0.22, 0.3, 1.45, &dark);
        self.solid(c.x, c.z, 1.1, 1.4);
        let key = poi_key(self.land, i);
        if !g::found(&key) {
            let mut b = mi_at(&ball(0.26, &gem), v3(0.0, 2.05, 0.0));
            no_shadow(&mut b);
            n.add_child(&b);
            let mut t = b.create_tween();
            t.set_loops();
            for y in [2.25, 1.95] {
                t.tween_property(&b, "position:y", &f32::to_variant(&y), 1.6).set_trans(tween::TransitionType::SINE);
            }
            let mut l = self.glow(c + v3(0.0, 2.1, 0.0), trim, 3.6);
            l.set_visibility_range_end(140.0);
            self.glows.insert(key, l);
            self.far_lamp(trim, 3.2, 11.0, c + v3(0.0, 2.4, 0.0), 70.0);
        }
        self.spot(Act::Altar(i), p.x, p.z, 3.4, &p.name);
    }
    /// Школа чарів просто неба: коло рунних каменів, кафедра з книгою, ліхтарі й учителька.
    fn school(&mut self, i: usize, p: &'static Poi) {
        let c = on(p.x, p.z);
        let from = self.root.get_child_count();
        let hue = rgb(0.45, 0.6, 1.0);
        for k in 0..5 {
            // спереду коло відкрите, щоб зайти
            let a = p.yaw.to_radians() + PI * 0.5 + TAU * (k as f32 + 1.0) / 6.0;
            let o = on(p.x + a.cos() * 4.4, p.z + a.sin() * 4.4);
            let mut m = art::monolith();
            m.set_position(o);
            m.set_rotation(v3(0.0, -a, 0.0));
            m.set_scale(Vector3::ONE * [0.72, 0.9, 1.1, 0.9, 0.72][k]);
            self.add(&m);
            self.solid(o.x, o.z, 0.6, 3.0);
            self.glow(o + v3(0.0, 1.6, 0.0), hue, 1.2);
        }
        let b = turn(p.yaw);
        let at = |a: f32, z: f32| {
            let v = v3(p.x, 0.0, p.z) + b * v3(a, 0.0, z);
            (v.x, v.z)
        };
        for (n, a, z, r, s, h) in [("props/Table_Large", 0.0, -1.7, 0.0, 0.8, 0.0), ("props/Bench", -1.6, 1.2, 0.0, 1.0, 0.0), ("props/Bench", 1.6, 1.2, 0.0, 1.0, 0.0), ("props/Scroll_1", 0.4, -1.7, 40.0, 1.5, 0.75), ("props/Potion_1", -0.5, -1.7, 0.0, 1.6, 0.75)] {
            let (x, z) = at(a, z);
            self.props(&[(n, x, z, p.yaw + r, s, h)], Color::WHITE);
        }
        self.solid(at(0.0, -1.7).0, at(0.0, -1.7).1, 0.9, 1.0);
        if self.land == Land::Snow {
            self.snow_since(from);
        }
        let (x, z) = at(1.7, -0.6);
        let blue = Some(rgb(0.55, 0.6, 1.0));
        let look = if p.text.split('|').next().is_some_and(|n| n.ends_with(['а', 'я'])) { Look { body: Some("Female_Ranger".into()), hair: vec!["Hair_Long".into()], hair_col: Some(rgb(0.8, 0.8, 0.86)), hide: vec!["Hood".into()], tint: blue, ..Look::default() } } else { Look { parts: vec!["Wizard".into()], tint: blue, ..folk("Male_Wizard", "Hair_Beard Hair_Balding", rgb(0.85, 0.86, 0.9)) } };
        self.npc(&look, x, z, p.yaw, "Idle_Talking");
        self.far_lamp(hue, 2.2, 9.0, c + v3(0.0, 2.2, 0.0), 70.0);
        self.spot(Act::School(i), x, z, 3.4, &format!("Школа чарів: {}", p.text.split('|').next().unwrap()));
    }
    fn well(&mut self, i: usize, p: &'static Poi) {
        let c = on(p.x, p.z);
        let mut n = node3();
        n.set_position(c);
        self.add(&n);
        let s = mat(rgb(0.45, 0.45, 0.46), 0.95, 0.0, 0.0);
        let w = paint(rgb(0.33, 0.22, 0.13));
        cyl(&mut n, 1.0, 0.95, 0.9, 0.45, &s);
        cyl(&mut n, 0.78, 0.78, 0.04, 0.9, &mat(rgb(0.05, 0.12, 0.16), 0.1, 0.0, 0.0));
        for sd in [-0.95, 0.95] {
            cyl(&mut n, 0.07, 0.07, 2.4, 1.2, &w).set_position(v3(sd, 1.2, 0.0));
        }
        let mut r = mi_at(&prism(v3(1.9, 0.7, 2.6), &w), v3(0.0, 2.65, 0.0));
        r.set_rotation(v3(0.0, PI / 2.0, 0.0));
        n.add_child(&r);
        self.solid(c.x, c.z, 1.0, 1.4);
        self.spot(Act::Well(i), p.x, p.z, 3.0, &format!("{}: набрати трав і води", p.name));
    }
    /// Місце, повз яке не проїдеш: вежа, коло каменів, велетенське дерево, розбитий обоз, кладовище.
    fn landmark(&mut self, p: &'static Poi) {
        let tone = match self.land {
            Land::City => rgb(0.48, 0.52, 0.64),
            Land::Snow => rgb(0.6, 0.68, 0.82),
            Land::Bog => rgb(0.45, 0.5, 0.42),
            Land::Sand => rgb(0.95, 0.75, 0.52),
            _ => rgb(0.62, 0.58, 0.55),
        };
        let c = on(p.x, p.z);
        let from = self.root.get_child_count();
        let mut d = Dice((p.x * 13.0 + p.z * 7.0).to_bits() as u64 + 99);
        match p.key.as_str() {
            "tower" => {
                let l: Vec<Part> = World::tower_parts(4, 2, None).into_iter().filter(|(_, t)| t.origin.y < 5.0 || d.next() < 0.45).collect();
                let mut m = merged(&l, tone);
                m.set_position(c - v3(0.0, 0.3, 0.0));
                m.set_rotation_degrees(v3(0.0, p.yaw, 0.0));
                self.add(&m);
                self.wall_box(c + v3(0.0, 4.0, 0.0), v3(4.6, 8.0, 4.6), p.yaw, true);
                for k in 0..5 {
                    let a = d.next() * TAU;
                    let o = (p.x + a.cos() * d.range(4.0, 7.0), p.z + a.sin() * d.range(4.0, 7.0));
                    self.props(&[("village/Prop_Brick1", o.0, o.1, k as f32 * 40.0, 1.3, 0.0)], tone);
                }
            }
            "circle" => {
                let g_ = mat(rgb(0.4, 0.42, 0.45), 0.95, 0.0, 0.0);
                for k in 0..9 {
                    let a = TAU * k as f32 / 9.0;
                    let o = on(p.x + a.cos() * 7.0, p.z + a.sin() * 7.0);
                    let h = d.range(2.2, 4.0);
                    let fall = k == 4;
                    let mut m = mi_at(&boxed(v3(1.3, h, 0.7), &g_), o + v3(0.0, if fall { 0.4 } else { h * 0.44 }, 0.0));
                    m.set_rotation(v3(if fall { 1.5 } else { d.range(-0.1, 0.1) }, -a + PI / 2.0, d.range(-0.08, 0.08)));
                    self.add(&m);
                    self.solid(o.x, o.z, 0.7, 3.0);
                }
                self.fire(c, 0.7, false);
            }
            "tree" => {
                let (n, t) = if self.land == Land::Bog { ("TwistedTree_4", rgb(0.45, 0.7, 0.4)) } else { ("CommonTree_1", rgb(1.0, 0.9, 0.5)) };
                let m = self.mesh_of(n, 9.0, 0.08, t, 0.33);
                let x = self.plant(p.x, p.z, 2.6, 0.4, 0.0);
                self.scatter(&m, &[x], 64.0, 0.0, true, false);
                self.solid(p.x, p.z, 1.6, 6.0);
                self.props(&[("props/Bench", p.x + 3.4, p.z + 1.0, 70.0, 1.0, 0.0)], tone);
                for k in 0..4 {
                    let a = k as f32 * 1.6;
                    self.glow(c + v3(a.cos() * 3.4, 3.4 + (k % 2) as f32, a.sin() * 3.4), rgb(1.0, 0.8, 0.4), 0.9);
                }
            }
            "wreck" => {
                for (n, a, z, r) in [("village/Prop_Wagon", 0.0, 0.0, 1.6), ("village/Prop_Wagon", 5.0, 3.0, 1.6), ("village/Prop_Crate", -3.0, 2.4, 0.8), ("props/Barrel", 2.6, -2.2, 0.5), ("props/Bag", -1.6, -3.0, 0.0), ("props/Barrel", -4.0, -1.0, 0.5)] {
                    let (x, zz) = (p.x + a, p.z + z);
                    self.props(&[(n, x, zz, d.next() * 360.0, 1.0, if n.contains("Wagon") { -0.15 } else { 0.0 })], tone);
                    if r > 0.0 {
                        self.solid(x, zz, r, 1.7);
                    }
                }
            }
            "graves" => {
                let s = mat(rgb(0.44, 0.45, 0.48), 0.95, 0.0, 0.0);
                let e = paint(if self.land == Land::Snow { rgb(0.7, 0.74, 0.8) } else { rgb(0.2, 0.17, 0.13) });
                for k in 0..12 {
                    let (x, z) = (p.x + ((k % 4) as f32 - 1.5) * 3.0 + d.range(-0.3, 0.3), p.z + ((k / 4) as f32 - 1.0) * 3.6);
                    let o = on(x, z);
                    let h = d.range(0.8, 1.4);
                    let mut m = mi_at(&boxed(v3(0.75, h, 0.18), &s), o + v3(0.0, h * 0.42, 0.0));
                    m.set_rotation(v3(d.range(-0.18, 0.12), d.range(-0.15, 0.15), d.range(-0.1, 0.1)));
                    self.add(&m);
                    self.add(&mi_at(&boxed(v3(0.9, 0.22, 1.7), &e), o + v3(0.0, 0.05, 1.0)));
                }
            }
            "arch" => {
                let l: Vec<Part> = (0..5).flat_map(|k| [part("village/Wall_UnevenBrick_Door_Round", mv(0.0, 0.0, k as f32 * 3.2 - 6.4)), part("village/Corner_Exterior_Brick", mv(1.0, 0.0, k as f32 * 3.2 - 6.4)), part("village/Corner_Exterior_Brick", mv(-1.0, 0.0, k as f32 * 3.2 - 6.4))]).collect();
                let mut m = merged(&l, tone);
                m.set_position(c - v3(0.0, 0.15, 0.0));
                m.set_rotation_degrees(v3(0.0, p.yaw, 0.0));
                self.add(&m);
            }
            "shards" => {
                for _ in 0..7 {
                    let a = d.next() * TAU;
                    let o = (p.x + a.cos() * d.range(1.0, 7.5), p.z + a.sin() * d.range(1.0, 7.5));
                    let h = d.range(1.8, 4.6);
                    self.crystal(on(o.0, o.1), h, self.shard_col());
                    self.solid(o.0, o.1, h * 0.35, 2.0);
                }
                self.far_lamp(self.shard_col(), 2.4, 12.0, c + v3(0.0, 3.0, 0.0), 70.0);
            }
            _ => {
                let m = self.mesh_of("Mushroom_Common", 1.0, 0.0, rgb(0.9, 0.85, 1.2), 0.2);
                let mut l = vec![];
                for _ in 0..9 {
                    let a = d.next() * TAU;
                    let o = (p.x + a.cos() * d.range(2.0, 8.0), p.z + a.sin() * d.range(2.0, 8.0));
                    let s = d.range(5.0, 12.0);
                    l.push(self.plant(o.0, o.1, s, 0.1, 0.12));
                    self.solid(o.0, o.1, s * 0.09, 3.0);
                }
                self.scatter(&m, &l, 64.0, 0.0, true, false);
                self.far_lamp(rgb(0.7, 0.6, 1.0), 2.2, 12.0, c + v3(0.0, 2.5, 0.0), 60.0);
            }
        }
        if self.land == Land::Snow && !matches!(p.key.as_str(), "shards" | "graves") {
            self.snow_since(from);
        }
    }
    /// Колір кристалів цієї землі.
    fn shard_col(&self) -> Color {
        match self.land {
            Land::Snow => rgb(0.45, 0.78, 1.0),
            Land::Sand => rgb(0.55, 0.95, 0.95),
            _ => rgb(0.45, 1.0, 0.6),
        }
    }
    fn crystal(&mut self, p: Vector3, h: f32, c: Color) {
        let mut m = mat(c.with_alpha(0.88), 0.06, 0.0, 0.35);
        see_through(&mut m);
        for k in 0..3 {
            let mut i = mi_at(&prism(v3(0.4 * h * 0.5, h * (1.0 - k as f32 * 0.25), 0.4 * h * 0.5), &m), p + v3((k as f32 - 1.0) * 0.28 * h * 0.5, h * 0.42, (k % 2) as f32 * 0.4));
            i.set_rotation(v3((k as f32 - 1.0) * 0.2, k as f32 * 1.3, (k as f32 - 1.0) * -0.22));
            self.add(&i);
        }
    }
    /// Мертві квартали передмість Сутіні.
    fn quarters(&mut self) {
        let mut d = Dice(777_123);
        for q in self.def.zones.iter().filter(|q| q.kind == "quarter") {
            let mut n = 0;
            for _ in 0..140 {
                if n >= 7 {
                    break;
                }
                let (x, z) = (((q.x + d.range(-62.0, 62.0)) / 15.0).round() * 15.0, ((q.z + d.range(-62.0, 62.0)) / 17.0).round() * 17.0);
                if x.abs().max(z.abs()) > 450.0 || !self.far_free(x, z, 9.5) || self.blockers.iter().any(|b| dist2(b[0], b[1], x, z) < b[2] + 7.5) {
                    continue;
                }
                let (w, dd) = d.pick(&[(6, 8), (6, 6), (4, 6), (6, 10)]);
                let (ry, fl, open) = (d.pick(&[0.0, 90.0, 180.0, 270.0]), d.pick(&[1, 2, 2]), d.next() < 0.55);
                self.house(x, z, ry, w, dd, fl, true, rgb(0.5, 0.55, 0.68), open);
                n += 1;
            }
        }
    }
}

/// Дотик до святилища: дар на все життя.
/// Під яким ім'ям карта пам'ятає побачену скриню.
pub fn box_seen(key: &str) -> Id {
    Id::new(&format!("box:{key}"))
}
pub fn bless(i: usize) -> Option<(&'static Poi, Id, i32)> {
    let w = crate::world::w();
    let p = &w.def.pois[i];
    let key = poi_key(w.land, i);
    if g::found(&key) {
        toast("Святилище вже дало тобі своє");
        return None;
    }
    let (k, v) = p.key.split_once(':').unwrap();
    Some((p, k.into(), v.parse().unwrap()))
}
