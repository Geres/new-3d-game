//! Дрібне життя довкола героя: птахи, метелики, світлячки, листя й курява з-під копит.
use crate::art;
use crate::g::{cfg, won};
use crate::night::hour;
use crate::player;
use crate::terrain::{Land, edge, on, y};
use crate::util::*;
use crate::world::{World, particles, ramp, ready, wm};
use godot::classes::base_material_3d::{BillboardMode, Flags};
use godot::classes::particle_process_material::{EmissionShape, Parameter};
use godot::classes::*;
use godot::prelude::*;
use std::collections::HashMap;

/// Рій, прив'язаний до точок довкола героя: далекі точки по одній переїжджають ближче.
struct Swarm {
    mm: Gd<MultiMesh>,
    node: Gd<MultiMeshInstance3D>,
    mat: Gd<ShaderMaterial>,
    pts: Vec<Option<Vector3>>,
    next: usize,
    r: f32,
    up: f32,
}
impl Swarm {
    fn new(w: &mut World, mesh: &Gd<Mesh>, mat: Gd<ShaderMaterial>, n: usize, r: f32) -> Swarm {
        let (mm, node) = many(w, mesh, n);
        Swarm { mm, node, mat, pts: vec![None; n], next: 0, r, up: -1.0 }
    }
    fn step(&mut self, p: Vector3, up: f32, mut find: impl FnMut() -> Option<(Vector3, f32, Color)>) {
        let up = (up * 50.0).round() / 50.0;
        if up != self.up {
            self.up = up;
            self.mat.set_shader_parameter("up", &up.to_variant());
            self.node.set_visible(up > 0.0);
        }
        if up <= 0.0 {
            return;
        }
        // порожній рій заповнюється одразу, далі по кілька точок за кадр
        let all = self.pts.iter().all(|q| q.is_none_or(|q| q.distance_to(p) > self.r + 6.0));
        for _ in 0..if all { self.pts.len() } else { 2 } {
            let i = self.next;
            self.next = (i + 1) % self.pts.len();
            if self.pts[i].is_some_and(|q| dist2(q.x, q.z, p.x, p.z) < self.r + 3.0) {
                continue;
            }
            let new = find();
            if new.is_none() && self.pts[i].is_none() && !all {
                continue;
            }
            self.pts[i] = new.map(|q| q.0);
            let (q, s, c) = new.unwrap_or((v3(0.0, -500.0, 0.0), 0.001, Color::BLACK));
            self.mm.set_instance_transform(i as i32, xform(Basis::IDENTITY.scaled(Vector3::ONE * s), q));
            self.mm.set_instance_custom_data(i as i32, c);
        }
    }
}
/// Багато копій однієї сітки за одне малювання; межі не відсікаються.
fn many(w: &mut World, mesh: &Gd<Mesh>, n: usize) -> (Gd<MultiMesh>, Gd<MultiMeshInstance3D>) {
    let mut mm = MultiMesh::new_gd();
    mm.set_transform_format(multi_mesh::TransformFormat::TRANSFORM_3D);
    mm.set_use_custom_data(true);
    mm.set_mesh(mesh);
    mm.set_instance_count(n as i32);
    for i in 0..n as i32 {
        mm.set_instance_transform(i, xform(Basis::IDENTITY.scaled(Vector3::ONE * 0.001), v3(0.0, -500.0, 0.0)));
    }
    let mut node = MultiMeshInstance3D::new_alloc();
    node.set_multimesh(&mm);
    no_shadow(&mut node);
    node.set_custom_aabb(Aabb::new(Vector3::ONE * -700.0, Vector3::ONE * 1400.0));
    w.add(&node);
    (mm, node)
}
#[derive(Clone, Copy)]
struct Bird {
    from: Vector3,
    to: Vector3,
    yaw: f32,
    t: f32,
    len: f32,
    wait: f32,
    seed: f32,
}
/// Зграйка, що дзьобає на землі й зривається, коли хтось підходить.
struct Flock {
    mm: Gd<MultiMesh>,
    node: Gd<MultiMeshInstance3D>,
    birds: Vec<Bird>,
    at: Option<Vector3>,
    air: bool,
    rest: f32,
    /// Ворони: більші, чорні, по три-чотири; інакше горобці.
    crow: bool,
    /// Коли подасть голос.
    call: f32,
}
/// Зграя в небі: коло або клин.
struct Sky {
    mm: Gd<MultiMesh>,
    node: Gd<MultiMeshInstance3D>,
    n: usize,
    kind: Color,
    size: f32,
    c: Vector3,
    t: f32,
    yaw: f32,
    wedge: bool,
}
#[derive(Default)]
pub struct Critters {
    made: bool,
    flies: Option<Swarm>,
    wings: Option<Swarm>,
    leaves: Option<Swarm>,
    flocks: Vec<Flock>,
    sky: Vec<Sky>,
    dust: Option<Gd<GpuParticles3D>>,
    /// Де ростуть квіти: клітинка -> місця.
    blooms: HashMap<(i32, i32), Vec<Vector3>>,
    /// Дерева поруч, з яких летить листя.
    trees: Vec<(Vector3, bool)>,
    near_blooms: Vec<Vector3>,
    seen_at: Option<Vector3>,
    fresh: bool,
    scan: f32,
    was: Vector3,
    speed: f32,
    idle: f32,
}
fn quad(size: f32, m: &Gd<ShaderMaterial>) -> Gd<Mesh> {
    let mut st = SurfaceTool::new_gd();
    st.begin(mesh::PrimitiveType::TRIANGLES);
    // дві половини, щоб крила згиналися посередині
    for (a, b) in [(0.0, 0.5), (0.5, 1.0)] {
        for (u, v) in [(a, 0.0), (b, 0.0), (b, 1.0), (a, 0.0), (b, 1.0), (a, 1.0)] {
            st.set_uv(v2(u, v));
            st.set_normal(Vector3::UP);
            st.add_vertex(v3((u - 0.5) * size, 0.0, (0.5 - v) * size));
        }
    }
    st.set_material(m);
    st.commit().unwrap().upcast()
}
/// Птах завширшки 2: тулуб, хвіст і крила, які махають у шейдері.
fn bird(m: &Gd<ShaderMaterial>) -> Gd<Mesh> {
    let mut st = SurfaceTool::new_gd();
    st.begin(mesh::PrimitiveType::TRIANGLES);
    let rings = [(-0.42, 0.02, 0.02), (-0.2, 0.065, 0.0), (0.05, 0.088, 0.0), (0.26, 0.07, 0.015), (0.35, 0.05, 0.04), (0.43, 0.062, 0.055), (0.51, 0.03, 0.05), (0.66, 0.002, 0.035)];
    let pt = |i: usize, k: i32| {
        let a = TAU * k as f32 / 6.0;
        v3(a.cos() * rings[i].1, a.sin() * rings[i].1 + rings[i].2, rings[i].0)
    };
    for i in 0..rings.len() - 1 {
        for k in 0..6 {
            for q in [pt(i, k), pt(i + 1, k), pt(i, k + 1), pt(i, k + 1), pt(i + 1, k), pt(i + 1, k + 1)] {
                st.add_vertex(q);
            }
        }
    }
    let mut four = |a: Vector3, b: Vector3, c: Vector3, d: Vector3| {
        for q in [a, b, c, a, c, d] {
            st.add_vertex(q);
        }
    };
    four(v3(-0.03, 0.02, -0.34), v3(0.03, 0.02, -0.34), v3(0.086, 0.02, -0.76), v3(-0.086, 0.02, -0.76));
    for s in [-1.0, 1.0] {
        let l = [(0.05, 0.2, -0.14), (0.4, 0.27, -0.16), (0.72, 0.2, -0.14), (1.09, -0.04, -0.12)];
        for k in 0..3 {
            let (a, b) = (l[k], l[k + 1]);
            four(v3(a.0 * s, 0.04, a.1), v3(b.0 * s, 0.04, b.1), v3(b.0 * s, 0.04, b.2), v3(a.0 * s, 0.04, a.2));
        }
    }
    st.generate_normals();
    st.set_material(m);
    st.commit().unwrap().upcast()
}
fn dust(c: Color) -> Gd<GpuParticles3D> {
    let mut pm = ParticleProcessMaterial::new_gd();
    pm.set_emission_shape(EmissionShape::BOX);
    pm.set_emission_box_extents(v3(0.45, 0.05, 0.7));
    pm.set_direction(Vector3::UP);
    pm.set_spread(70.0);
    pm.set_param_min(Parameter::INITIAL_LINEAR_VELOCITY, 0.4);
    pm.set_param_max(Parameter::INITIAL_LINEAR_VELOCITY, 1.5);
    pm.set_gravity(v3(0.2, 0.15, 0.0));
    pm.set_param_min(Parameter::ANGLE, 0.0);
    pm.set_param_max(Parameter::ANGLE, 360.0);
    pm.set_param_min(Parameter::DAMPING, 0.8);
    pm.set_param_max(Parameter::DAMPING, 1.4);
    let mut cu = Curve::new_gd();
    cu.add_point(v2(0.0, 0.3));
    cu.add_point(v2(1.0, 1.0));
    let mut ct = CurveTexture::new_gd();
    ct.set_curve(&cu);
    pm.set_param_texture(Parameter::SCALE, &ct);
    pm.set_color_ramp(&ramp(&[(0.0, c.with_alpha(0.0)), (0.12, c.with_alpha(0.34)), (1.0, c.with_alpha(0.0))]));
    let mut m = sprite_mat(Some(&art::blob()), Color::WHITE, false, BillboardMode::PARTICLES);
    m.set_flag(Flags::ALBEDO_FROM_VERTEX_COLOR, true);
    m.set_shading_mode(base_material_3d::ShadingMode::PER_VERTEX);
    let mut g = particles(&pm, &m, v2(1.5, 1.5), [12, 22, 34][cfg().look()], 1.3, 0);
    g.set_pre_process_time(0.0);
    g.set_use_local_coordinates(false);
    g.set_emitting(false);
    g.set_visibility_aabb(Aabb::new(v3(-26.0, -4.0, -26.0), v3(52.0, 12.0, 52.0)));
    g
}
/// Щокадру, навіть коли мандрівка стоїть: курява не лишається висіти під час розмов і боїв.
pub fn breathe(dt: f32) {
    if !ready() {
        return;
    }
    let c = &mut wm().critters;
    c.idle += dt;
    if c.idle > 0.12
        && let Some(d) = c.dust.as_mut()
        && d.is_emitting()
    {
        d.set_emitting(false);
    }
}

impl Critters {
    /// Для перевірок: скільки світлячків, метеликів, листя й квітучих місць поруч.
    pub fn birds(&self) -> (usize, usize) {
        let n = |c: bool| self.flocks.iter().filter(|f| f.crow == c && f.at.is_some()).map(|f| f.birds.len()).sum();
        (n(false), n(true))
    }
    pub fn count(&self) -> [usize; 5] {
        let n = |s: &Option<Swarm>| s.as_ref().map_or(0, |s| if s.up > 0.0 { s.pts.iter().flatten().count() } else { 0 });
        [n(&self.flies), n(&self.wings), n(&self.leaves), self.trees.len(), self.near_blooms.len()]
    }
}
impl World {
    /// Запам'ятовує, де посаджено квіти.
    pub fn bloom(&mut self, mesh: &Gd<Mesh>, l: &[Transform3D]) {
        if !mesh.get_name().to_string().contains("Flower") {
            return;
        }
        self.critters.fresh = true;
        for x in l {
            let p = x.origin;
            let v = self.critters.blooms.entry(((p.x / 16.0).floor() as i32, (p.z / 16.0).floor() as i32)).or_default();
            if v.len() < 12 {
                v.push(p);
            }
        }
    }
    /// Чи відкрита суха земля: сюди сідають птахи й тут літають світлячки.
    fn lawn(&self, x: f32, z: f32) -> bool {
        x.abs().max(z.abs()) < edge() && y(x, z) > 0.35 && self.t.normal(x, z).y > 0.86 && (matches!(self.land, Land::City | Land::Bog | Land::Snow | Land::Wild(_)) || self.t.river(x, z) > 9.0) && self.t.open(x, z) < -1.0
    }
    fn hatch(&mut self) {
        let q = cfg().look();
        let mode = |k: i32| {
            let mut m = shader("critter");
            m.set_shader_parameter("mode", &k.to_variant());
            m
        };
        let green = matches!(self.land.base(), Land::Home | Land::Bog);
        if green {
            let m = shader("firefly");
            let mesh = {
                let mut b = QuadMesh::new_gd();
                b.set_material(&m);
                b.upcast()
            };
            let s = Swarm::new(self, &mesh, m, [22, 48, 80][q], 25.0);
            self.critters.flies = Some(s);
            let m = mode(1);
            let s = Swarm::new(self, &quad(0.27, &m), m, [6, 12, 20][q], 15.0);
            self.critters.wings = Some(s);
            let m = mode(2);
            let s = Swarm::new(self, &quad(0.23, &m), m, [30, 70, 120][q], 15.0);
            self.critters.leaves = Some(s);
        }
        let m = mode(3);
        let mesh = bird(&m);
        // горобці й ворони в кожній землі: через одну зграйку
        for i in 0..[2, 4, 5][q] {
            let (mm, node) = many(self, &mesh, 8);
            self.critters.flocks.push(Flock { mm, node, birds: vec![], at: None, air: false, rest: 0.0, crow: i % 2 == 1, call: rr(2.0, 9.0) });
        }
        // гайворони кружляють усюди, у пісках шуліки; журавлиний клин пролітає над рештою земель
        let sand = self.land.base() == Land::Sand;
        let n = if sand { 4 } else { [7, 11, 16][q] };
        let (mm, node) = many(self, &mesh, n);
        self.critters.sky.push(Sky { mm, node, n, kind: rgba(0.0, 1.0, if sand { 2.0 } else { 0.0 }, if sand { 0.9 } else { 0.1 }), size: if sand { 1.0 } else { 0.62 }, c: Vector3::INF, t: 0.0, yaw: 0.0, wedge: false });
        if self.land != Land::City && !sand {
            let n = [7, 9, 13][q];
            let (mm, node) = many(self, &mesh, n);
            self.critters.sky.push(Sky { mm, node, n, kind: rgba(0.0, 1.0, 2.0, 0.6), size: 1.25, c: Vector3::INF, t: 0.35, yaw: 0.0, wedge: true });
        }
        if self.land.wild() && !self.def.cycle {
            // під землею й у Розломі небо порожнє
            for q in self.critters.sky.drain(..) {
                kill(Some(q.node));
            }
        }
        let c = match self.land.base() {
            Land::Snow => rgb(0.9, 0.93, 1.0),
            Land::Sand => rgb(0.85, 0.66, 0.42),
            Land::City => rgb(0.42, 0.44, 0.5),
            Land::Bog => rgb(0.42, 0.4, 0.3),
            _ => rgb(0.6, 0.5, 0.37),
        };
        let d = dust(c);
        self.add(&d);
        self.critters.dust = Some(d);
    }
    /// Щокадру: хто літає, повзає й сиплеться поруч із героєм.
    pub fn wildlife(&mut self, dt: f32, p: Vector3) {
        if self.land == Land::Crypt {
            return;
        }
        if !self.critters.made {
            self.critters.made = true;
            self.hatch();
        }
        let gloom = self.land == Land::City && !won("c_lady");
        let dark = if self.land == Land::City { if gloom { 0.4 } else { 0.0 } } else { self.dark() };
        let mut c = std::mem::take(&mut self.critters);
        c.idle = 0.0;
        self.scan(&mut c, dt, p);
        // світлячки: від сутінків до глупої ночі
        let h = hour();
        if let Some(s) = c.flies.as_mut() {
            let up = ss(0.24, 0.29, h) * ss(0.72, 0.62, h);
            let bog = self.land.base() == Land::Bog;
            s.step(p, up, || {
                for _ in 0..6 {
                    let (a, d) = (rnd() * TAU, rr(3.0, 25.0));
                    let (x, z) = (p.x + a.sin() * d, p.z + a.cos() * d);
                    if (self.lawn(x, z) || bog) && self.t.road(x, z) > 2.0 && self.t.ash(x, z) < 0.15 {
                        return Some((v3(x, y(x, z).max(0.0) + rr(0.5, 1.7), z), 1.0, rgba(rnd(), rnd(), rnd() * rnd(), 0.0)));
                    }
                }
                None
            });
        }
        if let Some(s) = c.wings.as_mut() {
            let l = &c.near_blooms;
            s.step(p, ss(0.45, 0.15, dark), || {
                if l.is_empty() {
                    return None;
                }
                let q = pick(l);
                (dist2(q.x, q.z, p.x, p.z) < 15.0).then(|| (q + v3(0.0, rr(0.45, 0.9), 0.0), rr(0.8, 1.2), rgba(rnd(), 1.0, if rnd() < 0.35 { 1.0 } else { 0.0 }, rnd())))
            });
        }
        if let Some(s) = c.leaves.as_mut() {
            s.mat.set_shader_parameter("day", &(1.0 - dark).to_variant());
            let l = &c.trees;
            s.step(p, if l.is_empty() { 0.0 } else { 1.0 }, || {
                if l.is_empty() {
                    return None;
                }
                let (q, gold) = pick(l);
                // у зеленому лісі падає лише де-не-де листок
                if (!gold && rnd() < 0.72) || dist2(q.x, q.z, p.x, p.z) > 15.0 {
                    return None;
                }
                let (a, d) = (rnd() * TAU, rr(0.4, 2.8));
                let g = on(q.x + a.sin() * d, q.z + a.cos() * d);
                Some((g, rr(0.8, 1.3), rgba(rnd(), rr(0.6, 1.0), 0.0, if gold { rnd() * 0.9 } else { rr(0.0, 1.0).max(0.2) })))
            });
        }
        self.sparrows(&mut c, dt, p, dark < 0.62, gloom);
        for s in &mut c.sky {
            s.step(dt, p, dark < 0.75, gloom);
        }
        // курява з-під копит
        let v = dist2(p.x, p.z, c.was.x, c.was.z) / dt.max(0.004);
        c.was = p;
        c.speed = lerp(c.speed, v.min(20.0), (dt * 6.0).min(1.0));
        let (mounted, face) = if player::ready() { (player::p().mounted, player::p().vis.get_rotation().y) } else { (false, 0.0) };
        if let Some(d) = c.dust.as_mut() {
            let g = y(p.x, p.z);
            let dry = g > 0.3 && p.y - g < 0.6;
            let on = mounted && c.speed > 8.5 && dry;
            if on {
                d.set_position(v3(p.x - face.sin() * 0.9, g + 0.18, p.z - face.cos() * 0.9));
                d.set_rotation(v3(0.0, face, 0.0));
                // битим шляхом курить дужче, ніж травою
                let road = self.t.road(p.x, p.z) < 2.6 || matches!(self.land.base(), Land::Sand | Land::Snow);
                d.set_amount_ratio(if road { 1.0 } else { 0.45 });
            }
            if on != d.is_emitting() {
                d.set_emitting(on);
            }
        }
        self.critters = c;
    }
    /// Раз на кілька метрів шукає дерева й квіти довкола.
    fn scan(&self, c: &mut Critters, dt: f32, p: Vector3) {
        c.scan -= dt;
        // щойно засіяні клітинки теж рахуються, навіть якщо герой стоїть
        if c.scan > 0.0 || c.leaves.is_none() || (!c.fresh && c.seen_at.is_some_and(|q| q.distance_to(p) < 6.0)) {
            return;
        }
        c.scan = 1.0;
        c.seen_at = Some(p);
        c.fresh = false;
        c.trees = self
            .blockers
            .iter()
            .filter(|b| b[2] == 0.38 && (b[0] - p.x).abs() < 24.0 && (b[1] - p.z).abs() < 24.0)
            .filter_map(|b| {
                let zone = self.t.zone(b[0], b[1]);
                let gold = matches!(zone, "autumn" | "birch");
                let leafy = gold || matches!(zone, "base" | "meadow" | "lake" | "flowers" | "orchard");
                // біля застави самі сосни й згарище
                let bare = b[0].abs().max(b[1].abs()) < 122.0 && (b[1] < -20.0 || y(b[0], b[1]) > 7.5);
                (leafy && !bare && self.land == Land::Home && self.t.ash(b[0], b[1]) < 0.1).then(|| (on(b[0], b[1]), gold))
            })
            .collect();
        let k = ((p.x / 16.0).floor() as i32, (p.z / 16.0).floor() as i32);
        c.near_blooms = (-1..=1).flat_map(|i| (-1..=1).map(move |j| (k.0 + i, k.1 + j))).filter_map(|k| c.blooms.get(&k)).flatten().copied().collect();
        if c.blooms.len() > 1500 {
            c.blooms.retain(|q, _| (q.0 - k.0).abs().max((q.1 - k.1).abs()) < 14);
        }
    }
    fn perch(&self, p: Vector3, near: f32, far: f32, away: Option<f32>) -> Option<Vector3> {
        for _ in 0..12 {
            let a = away.map_or(rnd() * TAU, |a| a + rr(-1.1, 1.1));
            let d = rr(near, far);
            let (x, z) = (p.x + a.sin() * d, p.z + a.cos() * d);
            if self.lawn(x, z) && self.blockers.iter().all(|b| dist2(b[0], b[1], x, z) > b[2] + 1.4) {
                return Some(on(x, z));
            }
        }
        None
    }
    fn sparrows(&self, c: &mut Critters, dt: f32, p: Vector3, day: bool, gloom: bool) {
        let scare = if c.speed > 6.0 { 9.0 } else { 5.0 };
        for f in &mut c.flocks {
            if f.node.is_visible() != day {
                f.node.set_visible(day);
            }
            if !day {
                f.at = None;
                continue;
            }
            // у проклятому місті самі ворони
            let crow = f.crow || gloom;
            let kind = |b: &Bird, fly: f32| rgba(b.seed, fly, if crow { 0.0 } else { 1.0 }, if crow { 0.1 } else { 0.4 });
            let size = if crow { v3(0.4, 0.42, 0.34) } else { v3(0.2, 0.22, 0.155) };
            f.call -= dt;
            if f.call < 0.0
                && let Some(q) = f.at
            {
                f.call = if crow { rr(9.0, 24.0) } else { rr(5.0, 14.0) };
                let k = 1.0 - dist2(q.x, q.z, p.x, p.z) / 46.0;
                if k > 0.0 {
                    crate::snd::play(if crow { "v_crow" } else { "v_sparrow" }, if crow { 0.4 } else { 0.28 } * k);
                }
            }
            let gone = f.at.is_none_or(|q| dist2(q.x, q.z, p.x, p.z) > 46.0);
            if gone {
                f.rest -= dt;
                if f.rest > 0.0 {
                    continue;
                }
                f.rest = 1.5;
                let Some(at) = self.perch(p, 9.0, 26.0, None) else { continue };
                f.at = Some(at);
                f.air = false;
                let (n, r) = if crow { (3 + (rnd() * 2.9) as i32, 2.6) } else { (5 + (rnd() * 3.9) as i32, 1.7) };
                for i in n..8 {
                    f.mm.set_instance_transform(i, xform(Basis::IDENTITY.scaled(Vector3::ONE * 0.001), v3(0.0, -500.0, 0.0)));
                }
                f.birds = (0..n)
                    .map(|_| {
                        let g = on(at.x + rr(-r, r), at.z + rr(-r, r));
                        Bird { from: g, to: g, yaw: rnd() * TAU, t: 1.0, len: 1.0, wait: 0.0, seed: rnd() }
                    })
                    .collect();
                for (i, b) in f.birds.iter().enumerate() {
                    f.mm.set_instance_transform(i as i32, xform(Basis::from_axis_angle(Vector3::UP, b.yaw).scaled(size), b.to + v3(0.0, size.y * 0.1, 0.0)));
                    f.mm.set_instance_custom_data(i as i32, kind(b, 0.0));
                }
                continue;
            }
            let at = f.at.unwrap();
            if !f.air && dist2(at.x, at.z, p.x, p.z) < scare {
                let away = (at.x - p.x).atan2(at.z - p.z);
                let to = self.perch(p, 17.0, 30.0, Some(away)).unwrap_or(at + v3(away.sin() * 40.0, 0.0, away.cos() * 40.0));
                f.air = true;
                f.at = Some(to);
                crate::snd::pitched("cloth", 0.22, if crow { 1.2 } else { 1.9 });
                if crow {
                    crate::snd::play("v_crow", 0.4);
                }
                for b in &mut f.birds {
                    b.from = b.to;
                    b.to = on(to.x + rr(-2.0, 2.0), to.z + rr(-2.0, 2.0));
                    b.t = 0.0;
                    b.len = b.from.distance_to(b.to) / rr(7.5, 9.5);
                    b.wait = rnd() * 0.45;
                    b.yaw = (b.to.x - b.from.x).atan2(b.to.z - b.from.z);
                }
            }
            if !f.air {
                continue;
            }
            f.air = false;
            for (i, b) in f.birds.iter_mut().enumerate() {
                if b.t >= 1.0 {
                    continue;
                }
                f.air = true;
                b.wait -= dt;
                if b.wait > 0.0 {
                    continue;
                }
                b.t = (b.t + dt / b.len).min(1.0);
                let arc = |t: f32| {
                    let q = b.from.lerp(b.to, t);
                    q + v3((t * 9.0 + b.seed * 20.0).sin() * 0.5 * (t * PI).sin(), (t * PI).sin().max(0.0).powf(0.7) * (3.0 + b.seed * 2.5), 0.0)
                };
                let (a, z) = (arc(b.t), arc((b.t + 0.03).min(1.0)));
                let d = z - a;
                let tilt = if b.t < 0.97 { (-d.y).atan2(v2(d.x, d.z).length().max(0.01)) * 0.7 } else { 0.0 };
                let r = Basis::from_axis_angle(Vector3::UP, b.yaw) * Basis::from_axis_angle(Vector3::RIGHT, tilt);
                let fly = ss(0.0, 0.03, b.t) * ss(1.0, 0.96, b.t);
                f.mm.set_instance_transform(i as i32, xform(r * Basis::IDENTITY.scaled(size), a + v3(0.0, size.y * 0.1, 0.0)));
                f.mm.set_instance_custom_data(i as i32, kind(b, fly));
            }
        }
    }
}
impl Sky {
    fn step(&mut self, dt: f32, p: Vector3, day: bool, gloom: bool) {
        if self.node.is_visible() != day {
            self.node.set_visible(day);
        }
        if !day {
            return;
        }
        let gold = |i: usize, k: f32| (i as f32 * 0.618 * k + 0.13 * k).fract();
        if self.wedge {
            // клин перетинає небо, потім довго нікого
            self.t += dt / 46.0;
            if self.t > 1.0 {
                self.t = -rr(0.3, 1.2);
                self.c = Vector3::INF;
            }
            if self.t < 0.0 {
                return;
            }
            if !self.c.is_finite() || dist2(self.c.x, self.c.z, p.x, p.z) > 160.0 {
                self.yaw = rnd() * TAU;
                self.c = p + v3(rr(-30.0, 30.0), 0.0, rr(-30.0, 30.0));
            }
            let b = Basis::from_axis_angle(Vector3::UP, self.yaw);
            let o = self.c + b * v3(0.0, 0.0, (self.t - 0.5) * 560.0) + v3(0.0, 48.0, 0.0);
            for i in 0..self.n {
                let (side, k) = (if i % 2 == 0 { 1.0 } else { -1.0 }, i.div_ceil(2) as f32);
                let sway = (self.t * 60.0 + i as f32 * 1.7).sin() * 0.5;
                let q = o + b * v3(side * k * 2.3 + sway * 0.4, sway, -k * 2.7);
                self.put(i, b, q);
            }
            return;
        }
        self.t += dt;
        let want = if gloom { v3(p.x * 0.6, 0.0, p.z - 26.0) } else { v3(p.x + 26.0, 0.0, p.z - 22.0) };
        if !self.c.is_finite() || dist2(self.c.x, self.c.z, p.x, p.z) > 140.0 {
            self.c = want;
        }
        // коло повільно пливе за героєм
        self.c = self.c.lerp(want, (dt * 0.04).min(1.0));
        let base = y(self.c.x, self.c.z).max(p.y - 3.0);
        for i in 0..self.n {
            let (r, v) = (11.0 + gold(i, 1.0) * 17.0, 0.27 + gold(i, 2.0) * 0.14);
            let a = self.t * v + gold(i, 3.0) * TAU;
            let q = self.c + v3(a.sin() * r, base + 19.0 + gold(i, 5.0) * 13.0 + (self.t * 0.3 + i as f32).sin() * 1.5, a.cos() * r);
            let b = Basis::from_axis_angle(Vector3::UP, a + PI / 2.0) * Basis::from_axis_angle(v3(0.0, 0.0, 1.0), -0.3);
            self.put(i, b, q);
        }
    }
    fn put(&mut self, i: usize, b: Basis, p: Vector3) {
        self.mm.set_instance_transform(i as i32, xform(b * Basis::IDENTITY.scaled(Vector3::ONE * self.size), p));
        let k = self.kind;
        self.mm.set_instance_custom_data(i as i32, rgba((i as f32 * 0.618).fract(), k.g, k.b, k.a));
    }
}
