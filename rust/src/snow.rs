//! Білий Кряж: засніжені гори, замерзле озеро, обсерваторія лінз і замок Білий Іклан.
use crate::art::{self, Part, merged, part};
use crate::db::{Look, Map};
use crate::g::{self, changed, g, gm, toast};
use crate::snd;
use crate::terrain::{SNOW_FLATS, on, y};
use crate::util::*;
use crate::world::{Act, Loader, World, cell_free, cell_of, folk, held};
use godot::classes::base_material_3d::{BillboardMode, Feature};
use godot::classes::*;
use godot::prelude::*;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

const TONE: Color = Color::from_rgb(0.72, 0.78, 0.9);
const KEEP: Color = Color::from_rgb(0.5, 0.58, 0.72);
/// Середина обсерваторії.
const O: Vector2 = Vector2::new(58.0, -4.0);
const DIRS: [[f32; 2]; 8] = [[1.0, 0.0], [1.0, 1.0], [0.0, 1.0], [-1.0, 1.0], [-1.0, 0.0], [-1.0, -1.0], [0.0, -1.0], [1.0, -1.0]];

#[derive(Clone, Copy, PartialEq)]
enum Ray {
    Red,
    Blue,
    Violet,
}
impl Ray {
    fn col(self) -> Color {
        match self {
            Ray::Red => rgb(1.0, 0.25, 0.15),
            Ray::Blue => rgb(0.25, 0.5, 1.0),
            Ray::Violet => rgb(0.8, 0.35, 1.0),
        }
    }
}
/// Лінзи: місце та чи фарбує вона промінь.
const LENS: [(f32, f32, bool); 4] = [(0.0, -5.0, false), (0.0, 5.0, false), (5.0, 8.0, false), (5.0, -10.0, true)];
const SRC: [(f32, f32, Ray); 2] = [(-10.0, -5.0, Ray::Red), (-10.0, 8.0, Ray::Blue)];
const GOAL: [(f32, f32, Ray); 2] = [(10.0, 5.0, Ray::Red), (-5.0, -10.0, Ray::Violet)];

pub struct Snow {
    lens: Vec<Gd<Node3D>>,
    goals: Vec<Gd<MeshInstance3D>>,
    beams: Option<Gd<Node3D>>,
    ice: Gd<Node3D>,
    ice_col: Option<Gd<CollisionShape3D>>,
}
fn at(x: f32, z: f32, h: f32) -> Vector3 {
    v3(O.x + x, y(O.x, O.y) + h, O.y + z)
}

impl World {
    pub async fn build_snow(&mut self, ld: &Loader) {
        let ice = node3();
        self.add(&ice);
        self.snow = Some(Snow { lens: vec![], goals: vec![], beams: None, ice, ice_col: None });
        ld.step(0.35, "Засипаю дороги снігом").await;
        self.light();
        self.forest();
        ld.step(0.55, "Топлю печі в Зимівнику").await;
        self.winter_village();
        self.castle();
        ld.step(0.75, "Шліфую лінзи").await;
        self.observatory();
        self.winter_folk();
        self.stones();
        self.finds();
        self.camp(36.0, 62.0, 215.0, rgb(0.2, 0.42, 0.45), rgb(0.92, 0.88, 0.75));
    }
    fn snowy<T: Inherits<Node> + GodotClass>(&self, n: &Gd<T>) {
        for mut m in art::meshes(n) {
            let Some(mesh) = m.get_mesh() else { continue };
            for i in 0..mesh.get_surface_count() {
                if let Some(f) = m.get_active_material(i).and_then(|q| snowed(&q)) {
                    m.set_surface_override_material(i, &f);
                }
            }
        }
    }
    /// Кладе сніг на все, що додано після `from`.
    pub fn snow_since(&self, from: i32) {
        for i in from..self.root.get_child_count() {
            self.snowy(&self.root.get_child(i).unwrap());
        }
    }
    fn clear(&self, x: f32, z: f32) -> bool {
        self.t.open(x, z) < -0.6 && self.def.finds.iter().all(|f| dist2(f.x, f.z, x, z) >= 1.6) && SNOW_FLATS.iter().all(|f| dist2(x, z, f[0], f[1]) >= f[2] + 1.0) && self.def.boxes.iter().all(|b| dist2(x, z, b.x, b.z) >= 3.5) && !(x.abs() < 26.0 && z < -8.0) && self.t.road(x, z) > 4.5 && self.quiet(x, z)
    }
    fn forest(&mut self) {
        let mut k: Map<Vec<Transform3D>> = Map::new();
        let mut used = HashSet::new();
        let mut dens = FastNoiseLite::new_gd();
        dens.set_seed(11);
        dens.set_frequency(0.024);
        for _ in 0..4200 {
            let (x, z) = (self.rr(-122.0, 122.0), self.rr(-122.0, 122.0));
            if !self.clear(x, z) || dens.get_noise_2d(x, z) < 0.03 || self.t.normal(x, z).y < 0.72 || !cell_free(&used, x, z, 3.6) {
                continue;
            }
            used.insert(cell_of(x, z, 3.6));
            let n = ["Pine_1", "Pine_3", "Pine_1", "Pine_2", "DeadTree_1"][self.rng.randi() as usize % 5];
            let n = crate::wild::breed(self.land, n);
            let s = self.rr(0.9, 1.7) * if n == "DeadTree_1" { 0.6 } else { 1.0 };
            let t = self.plant(x, z, s, 0.1, 0.0);
            k.entry(n.into()).or_default().push(t);
            self.solid(x, z, 0.38, 4.0);
        }
        for (n, l) in k {
            let m = self.mesh_of(&n, 7.0, 0.05, rgb(0.75, 0.9, 0.95), 0.3);
            for i in 0..m.0.get_surface_count() {
                if let Some(mut s) = m.0.surface_get_material(i).and_then(|x| x.try_cast::<ShaderMaterial>().ok()) {
                    s.set_shader_parameter("snow", &(if crate::wild::turn_of(self.land).is_some() { 0.0 } else { 0.85 }).to_variant());
                }
            }
            let one = m.0.get_surface_count() == 1;
            let out = self.scatter(&m, &l, 96.0, 0.0, true, false);
            if one {
                self.cap_all(out);
            }
        }
        let mut rocks: Map<Vec<Transform3D>> = Map::new();
        for _ in 0..230 {
            let (x, z) = (self.rr(-118.0, 118.0), self.rr(-118.0, 118.0));
            if !self.clear(x, z) {
                continue;
            }
            let s = self.rr(0.4, 1.3) * if x.abs().max(z.abs()) > 92.0 { 2.4 } else { 1.0 };
            let n = format!("Rock_Medium_{}", self.rng.randi_range(1, 3));
            let t = self.plant(x, z, s, 0.25 * s, 0.3);
            rocks.entry(n.as_str().into()).or_default().push(t);
            self.solid(x, z, 1.35 * s, 3.0);
        }
        for (n, l) in rocks {
            let m = self.mesh_of(&n, 1.0, 0.0, Color::WHITE, 0.0);
            let out = self.scatter(&m, &l, 96.0, 0.0, true, false);
            self.cap_all(out);
        }
    }
    pub(crate) fn cap_all(&self, l: Vec<Gd<MultiMeshInstance3D>>) {
        // усі клітинки ділять одну сітку, тож міняємо матеріал раз
        if let Some(m) = l.first().and_then(|m| m.get_multimesh()).and_then(|m| m.get_mesh()) {
            cap(&m);
        }
    }
    /// Крижані скалки, що світяться зсередини.
    fn shard(&mut self, p: Vector3, h: f32, n: i32) -> Gd<Node3D> {
        let mut r = node3();
        r.set_position(p);
        self.add(&r);
        let mut m = mat(rgba(0.45, 0.78, 1.0, 0.85), 0.06, 0.0, 0.12);
        see_through(&mut m);
        m.set_feature(Feature::RIM, true);
        for _ in 0..n {
            let size = v3(0.35, 1.0, 0.32) * h * self.rr(0.5, 1.0);
            let mut i = mi_at(&prism(size, &m), v3(self.rr(-0.3, 0.3) * h, size.y * 0.42, self.rr(-0.3, 0.3) * h));
            i.set_rotation(v3(self.rr(-0.35, 0.35), self.rng.randf() * TAU, self.rr(-0.35, 0.35)));
            r.add_child(&i);
        }
        art::fuse(&r, "");
        r
    }
    fn winter_village(&mut self) {
        let from = self.root.get_child_count();
        for (x, z, ry, w, d, f) in [(-38.0, 64.0, 60.0, 6, 8, 2), (-30.0, 74.0, 170.0, 6, 6, 1), (-40.0, 52.0, 95.0, 6, 8, 1), (-20.0, 72.0, 215.0, 6, 6, 2)] {
            self.house(x, z, ry, w, d, f, true, TONE, false);
        }
        self.props(
            &[("village/Prop_Wagon", -31.0, 50.0, 40.0, 1.0, 0.0), ("props/Barrel", -25.5, 62.5, 0.0, 1.0, 0.0), ("props/Barrel", -26.3, 63.2, 0.0, 1.0, 0.0), ("village/Prop_Crate", -33.5, 57.0, 20.0, 1.0, 0.0), ("props/Bench", -26.0, 54.0, 15.0, 1.0, 0.0), ("props/Anvil_Log", -34.0, 68.0, 0.0, 1.0, 0.0), ("props/Stall_Empty", -18.5, 63.5, 235.0, 1.0, 0.0)],
            TONE,
        );
        for b in [[-31.0, 50.0, 1.6], [-26.0, 62.8, 0.7], [-33.5, 57.0, 0.8], [-18.5, 63.5, 1.1]] {
            self.solid(b[0], b[1], b[2], 1.8);
        }
        self.snow_since(from);
        self.fire(on(-27.0, 58.0), 0.9, false);
        let f: Vec<_> = (0..6).map(|i| ("village/Prop_WoodenFence_Single", -48.0, 48.0 + i as f32 * 2.0, 90.0, 1.0, 0.0)).collect();
        self.props(&f, TONE);
        for q in [[9.0, 78.0, 2.2], [-12.0, 38.0, 1.8], [19.0, 20.0, 2.6], [-20.0, 18.0, 2.4], [18.0, -10.0, 2.8], [-18.0, -14.0, 3.0], [-44.0, 8.0, 2.0], [-74.0, 6.0, 3.2], [-72.0, -16.0, 2.6]] {
            self.shard(on(q[0], q[1]), q[2], 5);
            self.solid(q[0], q[1], q[2] * 0.4, 2.0);
        }
    }
    /// Мур між двома точками, з обох боків.
    fn wall_line(&mut self, a: (f32, f32), b: (f32, f32), floors: i32) {
        let (a, b) = (v3(a.0, 0.0, a.1), v3(b.0, 0.0, b.1));
        let len = a.distance_to(b);
        let d = (b - a).normalized();
        let ry = (-d.z).atan2(d.x).to_degrees();
        let gy = y(a.x, a.z).min(y(b.x, b.z)) - 0.4;
        let mut l: Vec<Part> = vec![];
        for i in 0..(len / 2.0).round().max(1.0) as i32 {
            let c = a + d * (i as f32 * 2.0 + 1.0);
            for f in 0..floors {
                for s in [0.0, 180.0] {
                    l.push(part("village/Wall_UnevenBrick_Straight", xf(c.x, gy + f as f32 * 3.0, c.z, ry + s, 1.0)));
                }
            }
            if i % 2 == 0 {
                l.push(part("village/Corner_ExteriorWide_Brick", xform(Basis::IDENTITY.scaled(v3(1.4, 0.35, 1.4)), v3(c.x, gy + floors as f32 * 3.0, c.z))));
            }
        }
        self.add(&merged(&l, KEEP));
        let o = (a + b) * 0.5;
        self.wall_box(v3(o.x, gy + floors as f32 * 1.5, o.z), v3(len, floors as f32 * 3.0, 0.7), ry, true);
    }
    /// Замок: брама, двір, тронна тераса.
    fn castle(&mut self) {
        let from = self.root.get_child_count();
        for s in [-1.0, 1.0] {
            self.wall_line((s * 4.0, -45.0), (s * 22.0, -45.0), 2);
            self.wall_line((s * 23.0, -47.0), (s * 23.0, -75.0), 2);
            self.wall_line((s * 23.0, -78.0), (s * 23.0, -108.0), 2);
            self.wall_line((s * 7.0, -76.0), (s * 21.0, -76.0), 1);
            for (x, z, f) in [(6.0, -45.0, 4), (23.0, -45.0, 3), (23.0, -76.0, 4), (23.0, -109.0, 3)] {
                self.tower(s * x, z, f, KEEP, true, 0.4);
            }
        }
        self.wall_line((-21.0, -110.0), (21.0, -110.0), 3);
        self.tower(0.0, -111.0, 6, KEEP, true, 0.4);
        self.props(&[("props/Banner_1", -9.0, -108.4, 0.0, 1.6, 5.0), ("props/Banner_1", 9.0, -108.4, 0.0, 1.6, 5.0), ("props/Barrel", -19.0, -52.0, 0.0, 1.0, 0.0), ("village/Prop_Crate", 18.5, -53.0, 20.0, 1.0, 0.0), ("props/WeaponStand", 19.0, -66.0, 270.0, 1.0, 0.0), ("props/Dummy", -18.0, -66.0, 80.0, 1.0, 0.0)], KEEP);
        self.snow_since(from);
        self.shard(v3(0.0, y(0.0, -106.0), -106.3), 5.0, 9);
        for q in [[-12.0, -100.0, 2.6], [12.0, -100.0, 2.6], [-17.0, -60.0, 2.0], [17.0, -60.0, 2.0]] {
            self.shard(on(q[0], q[1]), q[2], 6);
        }
        // крига в брамі
        for x in [-2.6, -0.9, 0.9, 2.6] {
            let mut r = self.shard(on(x, -45.0) - v3(0.0, 0.2, 0.0), 3.6, 5);
            r.reparent(&self.snow.as_ref().unwrap().ice);
        }
        let c = self.wall_box(v3(0.0, y(0.0, -45.0) + 3.0, -45.0), v3(8.4, 6.0, 1.4), 0.0, false);
        self.snow.as_mut().unwrap().ice_col = Some(c);
        self.gate_state();
    }
    /// Брама відкрита, лише коли замок уже взято.
    pub fn gate_state(&mut self) {
        let open = g::won("s_throne");
        let thaw = g().snow >= 4;
        if let Some(s) = &mut self.snow {
            if let Some(c) = &mut s.ice_col {
                c.set_disabled(open);
            }
            s.ice.set_visible(!open && !thaw);
        }
    }
    fn winter_folk(&mut self) {
        self.npc(&Look { tint: Some(rgb(0.75, 0.85, 1.05)), right: held("@staff", 1.0), ..folk("Female_Peasant", "Hair_Bob", rgb(0.82, 0.82, 0.85)) }, -22.0, 58.0, 130.0, "Idle_Talking");
        self.npc(&Look { tint: Some(rgb(0.8, 0.8, 0.9)), ..folk("Male_Peasant", "Hair_Beard Hair_Buzzed", rgb(0.45, 0.3, 0.18)) }, -29.0, 60.0, 60.0, "Idle_FoldArms");
        self.npc(&folk("Male_Peasant", "Hair_SlickBack Hair_Moustache", rgb(0.2, 0.15, 0.1)), -34.5, 69.2, 200.0, "Fixing_Kneeling");
        self.crowd(on(-28.0, 60.0), 14.0, 4, rgb(0.85, 0.9, 1.1));
        self.spot(Act::Horytsvita, -22.0, 58.0, 3.2, "Поговорити: Горицвіта, старша Зимівника");
        self.way_in("city", rgb(0.45, 0.75, 1.0), "Увійти в портал: місто Сутінь");
        // дорогу далі відкриває відлига
        self.way_out("bog", rgb(0.45, 0.95, 0.5), g().snow >= 6, "Увійти в портал: Тиха Драговина");
        self.story_box("lens_chest", on(70.0, -6.0), -90.0, 2.8, 250, "", Some("lens"));
    }

    // ---------- обсерваторія ----------
    fn post(&mut self, x: f32, z: f32, a: f32, b: f32, h: f32, m: &Gd<StandardMaterial3D>) -> Gd<Node3D> {
        let mut n = node3();
        let p = at(x, z, 0.0);
        n.set_position(p);
        self.add(&n);
        cyl(&mut n, a, b, h, 0.55, m);
        self.solid(p.x, p.z, a.max(0.6), 2.0);
        n
    }
    fn gem(&mut self, x: f32, z: f32, c: Color, s: f32) -> Gd<MeshInstance3D> {
        let m = mi_at(&prism(v3(0.5, 0.9, 0.5) * s, &gem_mat(c, true)), at(x, z, 1.65));
        self.add(&m);
        m
    }
    fn observatory(&mut self) {
        let stone = mat(rgb(0.42, 0.46, 0.55), 0.9, 0.0, 0.0);
        let brass = mat(rgb(0.8, 0.6, 0.28), 0.35, 0.8, 0.0);
        for i in 0..10 {
            let a = TAU * i as f32 / 10.0 + 0.3;
            let p = on(O.x + a.cos() * 14.5, O.y + a.sin() * 14.5);
            let mut n = node3();
            n.set_position(p);
            self.add(&n);
            let h = if i % 3 != 0 { 3.4 } else { 1.7 };
            cyl(&mut n, 0.55, 0.45, h, h * 0.47, &stone);
            cyl(&mut n, 0.75, 0.75, 0.3, 0.15, &stone);
            self.solid(p.x, p.z, 0.7, 3.0);
            art::fuse(&n, "");
            self.snowy(&n);
        }
        for (i, l) in LENS.iter().enumerate() {
            let mut n = self.post(l.0, l.1, 0.6, 0.42, 1.15, &stone);
            let mut h = node3();
            h.set_position(v3(0.0, 1.65, 0.0));
            n.add_child(&h);
            let mut t = TorusMesh::new_gd();
            t.set_inner_radius(0.42);
            t.set_outer_radius(0.55);
            t.set_material(&brass);
            let mut r = mi(&t);
            r.set_rotation(v3(0.0, 0.0, PI / 2.0));
            h.add_child(&r);
            let mut gm = mat(if l.2 { rgba(0.8, 0.45, 1.0, 0.6) } else { rgba(0.7, 0.9, 1.0, 0.45) }, 0.02, 0.0, 0.25);
            see_through(&mut gm);
            let mut b = mi(&ball(0.42, &gm));
            b.set_scale(v3(0.35, 1.0, 1.0));
            h.add_child(&b);
            let mut a = mi_at(&prism(v3(0.28, 0.4, 0.12), &brass), v3(0.8, 0.0, 0.0));
            a.set_rotation(v3(0.0, 0.0, -PI / 2.0));
            h.add_child(&a);
            self.snow.as_mut().unwrap().lens.push(h);
            self.spot(Act::Lens(i), O.x + l.0, O.y + l.1, 2.2, "Повернути лінзу");
        }
        for s in SRC {
            self.post(s.0, s.1, 0.7, 0.5, 1.1, &stone);
            self.gem(s.0, s.1, s.2.col(), 1.2);
        }
        for q in GOAL {
            self.post(q.0, q.1, 0.7, 0.55, 1.1, &stone);
            let m = self.gem(q.0, q.1, q.2.col(), 1.5);
            self.snow.as_mut().unwrap().goals.push(m);
        }
        self.scroll(on(O.x - 13.0, O.y + 1.5), "Запис зоряра", "«Лінза приймає промінь звідусіль, а віддає лише туди, куди дивиться стрілка. Червоне світло має дійти до червоного кристала на сході. Синє спершу йде на північ, у фіалковій лінзі змінює колір і повертає на захід.»", "Прочитати запис");
        self.trace(true);
    }
    pub fn turn_lens(&mut self, k: usize) {
        if g::found("lens") {
            toast("Промені вже на місці");
            return;
        }
        {
            let mut s = gm();
            s.lens[k] = (s.lens[k] + 1) % 8;
        }
        snd::pitched("wood", 0.7, 1.3);
        self.trace(false);
    }
    /// Веде обидва промені від лінзи до лінзи й перевіряє цілі.
    fn trace(&mut self, quiet: bool) {
        let dir = |i: usize| {
            let d = DIRS[g().lens[i] as usize % 8];
            v2(d[0], d[1])
        };
        let mut beams = node3();
        self.add(&beams);
        let s = self.snow.as_mut().unwrap();
        kill(s.beams.replace(beams.clone()));
        for (i, l) in s.lens.iter_mut().enumerate() {
            let d = dir(i);
            l.set_rotation(v3(0.0, (-d.y).atan2(d.x), 0.0));
        }
        let mut hit = [false; 2];
        for q in SRC {
            let (mut p, mut d, mut c) = (v2(q.0, q.1), v2(1.0, 0.0), q.2);
            let mut seen = HashSet::new();
            for _ in 0..8 {
                // найближча лінза або кристал на шляху променя
                let along = |x: f32, z: f32| {
                    let v = v2(x, z) - p;
                    let a = v.dot(d);
                    (a > 0.6 && (v.x * d.y - v.y * d.x).abs() < 0.7).then_some(a)
                };
                let lens = LENS.iter().enumerate().filter_map(|(i, l)| Some((along(l.0, l.1)?, i, false)));
                let goal = GOAL.iter().enumerate().filter_map(|(i, l)| Some((along(l.0, l.1)?, i, true)));
                let best = lens.chain(goal).filter(|q| q.0 < 26.0).min_by(|a, b| a.0.total_cmp(&b.0));
                beam(&mut beams, p, p + d * best.map_or(26.0, |b| b.0), c.col());
                let Some((_, i, is_goal)) = best else { break };
                if is_goal {
                    hit[i] |= GOAL[i].2 == c;
                    break;
                }
                if !seen.insert(i) {
                    break;
                }
                p = v2(LENS[i].0, LENS[i].1);
                d = dir(i).normalized();
                if LENS[i].2 && c == Ray::Blue {
                    c = Ray::Violet;
                }
            }
        }
        for i in 0..2 {
            let m = s.goals[i].get_mesh().unwrap().cast::<PrismMesh>();
            m.clone().set_material(&gem_mat(GOAL[i].2.col(), hit[i]));
        }
        if hit == [true, true] && !g::found("lens") && !quiet {
            {
                let mut s = gm();
                s.found.push("lens".into());
                if s.snow == 3 {
                    s.snow = 4;
                }
            }
            snd::play("ok", 1.0);
            toast("Кристали спалахнули. Крига в брамі замку тріснула");
            self.gate_state();
            changed();
        }
    }
}

fn gem_mat(c: Color, lit: bool) -> Gd<StandardMaterial3D> {
    if lit { mat(c, 0.1, 0.0, 2.8) } else { mat(c.darkened(0.55), 0.1, 0.0, 0.05) }
}
fn beam(host: &mut Gd<Node3D>, a: Vector2, b: Vector2, c: Color) {
    let (p, q) = (at(a.x, a.y, 1.65), at(b.x, b.y, 1.65));
    let d = q - p;
    for (w, col, al) in [(0.05, c.lerp(Color::WHITE, 0.5), 1.0), (0.16, c, 0.4)] {
        let m = sprite_mat(None, times(col, 1.6).with_alpha(al), true, BillboardMode::DISABLED);
        let mut i = mi_at(&boxed(v3(w, w, d.length()), &m), (p + q) * 0.5);
        no_shadow(&mut i);
        i.set_rotation(v3(0.0, d.x.atan2(d.z), 0.0));
        host.add_child(&i);
    }
}

/// Кладе сніг на сітку, яку ділять усі копії.
pub fn cap(m: &Gd<Mesh>) {
    let mut m = m.clone();
    for i in 0..m.get_surface_count() {
        if let Some(f) = m.surface_get_material(i).and_then(|q| snowed(&q)) {
            m.surface_set_material(i, &f);
        }
    }
}
thread_local!(static FROST: RefCell<HashMap<InstanceId, (Gd<Material>, Gd<Material>)>> = RefCell::default());
/// Та сама поверхня, але вже зі снігом зверху: окремий прозорий шар малював би все вдруге.
/// Прозоре, світне й намальоване шейдером лишається без снігу.
fn snowed(m: &Gd<Material>) -> Option<Gd<Material>> {
    use base_material_3d::{TextureParam, Transparency};
    // у фіналі час відтанув
    if crate::wild::turn_of(crate::terrain::Land::Snow).is_some() {
        return None;
    }
    if let Some(q) = FROST.with(|f| f.borrow().get(&m.instance_id()).map(|q| q.1.clone())) {
        return Some(q);
    }
    let b = m.clone().try_cast::<BaseMaterial3D>().ok()?;
    if b.get_transparency() != Transparency::DISABLED || b.get_feature(Feature::EMISSION) {
        return None;
    }
    let mut s = shader("snowed");
    for (k, p) in [("tex", TextureParam::ALBEDO), ("rough_tex", TextureParam::ROUGHNESS)] {
        if let Some(t) = b.get_texture(p) {
            s.set_shader_parameter(k, &t.to_variant());
        }
    }
    if b.get_feature(Feature::NORMAL_MAPPING)
        && let Some(t) = b.get_texture(TextureParam::NORMAL)
    {
        s.set_shader_parameter("nrm", &t.to_variant());
        s.set_shader_parameter("bump", &b.get_normal_scale().to_variant());
    }
    s.set_shader_parameter("col", &b.get_albedo().to_variant());
    s.set_shader_parameter("rough", &b.get_roughness().to_variant());
    s.set_shader_parameter("metal", &b.get_metallic().to_variant());
    s.set_shader_parameter("spec", &b.get_specular().to_variant());
    s.set_shader_parameter("painted", &(if b.get_flag(base_material_3d::Flags::ALBEDO_FROM_VERTEX_COLOR) { if b.get_flag(base_material_3d::Flags::SRGB_VERTEX_COLOR) { 2.0f32 } else { 1.0 } } else { 0.0 }).to_variant());
    let (k, o) = (b.get_uv1_scale(), b.get_uv1_offset());
    s.set_shader_parameter("uv_s", &v2(k.x, k.y).to_variant());
    s.set_shader_parameter("uv_o", &v2(o.x, o.y).to_variant());
    let s: Gd<Material> = s.upcast();
    // первісний матеріал тримаємо теж: його номер не має дістатися іншому
    FROST.with(|f| f.borrow_mut().insert(m.instance_id(), (m.clone(), s.clone())));
    Some(s)
}
/// Звільняє засніжені матеріали разом зі світом.
pub fn thaw() {
    FROST.with(|f| f.borrow_mut().clear());
}
