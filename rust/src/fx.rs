//! Видовища бою: хвилі, промені, тріщини, уламки, сліди зброї. Кожне живе саме й прибирає за собою;
//! сліди на землі й застряглі стріли лишаються до кінця бою, найстаріші зникають, коли їх забагато.
use crate::art::{self, merged, part};
use crate::g::cfg;
use crate::rt;
use crate::terrain::y;
use crate::util::*;
use godot::classes::base_material_3d::{BillboardMode, CullMode, Feature, Flags};
use godot::classes::cpu_particles_3d::{EmissionShape, Parameter as P, ParticleFlags};
use godot::classes::mesh::PrimitiveType;
use godot::classes::*;
use godot::prelude::*;
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;

const FIRE: Color = Color { r: 1.0, g: 0.42, b: 0.08, a: 1.0 };
const EMBER: Color = Color { r: 1.0, g: 0.75, b: 0.25, a: 1.0 };
const SUN: Color = Color { r: 1.0, g: 0.8, b: 0.32, a: 1.0 };
const ICE: Color = Color { r: 0.45, g: 0.8, b: 1.0, a: 1.0 };
const STORM: Color = Color { r: 0.5, g: 0.62, b: 1.0, a: 1.0 };
const LIFE: Color = Color { r: 0.5, g: 1.0, b: 0.4, a: 1.0 };
const DARK: Color = Color { r: 0.55, g: 0.2, b: 1.0, a: 1.0 };
const STEEL: Color = Color { r: 0.82, g: 0.9, b: 1.0, a: 1.0 };
const DUST: Color = Color { r: 0.62, g: 0.54, b: 0.43, a: 0.8 };

/// З чого зроблено частинку.
#[derive(Clone, Copy, PartialEq)]
pub enum Look {
    /// М'яке сяйво.
    Glow,
    /// Дим або пил.
    Smoke,
    /// Витягнута іскра, що летить уздовж свого шляху.
    Spark,
    /// Камінець.
    Chip,
    Leaf,
}
/// Частинки: усе, чого не вказано, має звичайне значення.
#[derive(Clone)]
pub struct Dots {
    pub look: Look,
    pub n: i32,
    pub life: f32,
    /// Колір на початку й наприкінці.
    pub col: [Color; 2],
    pub size: f32,
    /// Розмір на початку й наприкінці, частка.
    pub grow: [f32; 2],
    pub speed: [f32; 2],
    pub dir: Vector3,
    pub spread: f32,
    pub fall: f32,
    /// Радіус, з якого вилітають: куля або, коли `ring`, коло на землі.
    pub r: f32,
    pub ring: bool,
    /// 1 — усі разом, 0 — рівно протягом життя.
    pub pop: f32,
    pub damp: f32,
    /// Прискорення вбік (закручує) і від середини.
    pub swirl: f32,
    pub pull: f32,
}
impl Default for Dots {
    fn default() -> Self {
        Dots { look: Look::Glow, n: 24, life: 0.8, col: [EMBER, FIRE], size: 0.12, grow: [1.0, 0.2], speed: [1.0, 3.0], dir: Vector3::UP, spread: 70.0, fall: -5.0, r: 0.1, ring: false, pop: 0.95, damp: 0.0, swirl: 0.0, pull: 0.0 }
    }
}
/// Плями на землі, у тому ж порядку, що й у шейдері.
#[derive(Clone, Copy)]
pub enum Scar {
    Scorch,
    Crack,
    Frost,
    Dark,
    Furrow,
    Ash,
}

struct Kit {
    ground: Gd<Shader>,
    scar: Gd<Shader>,
    trail: Gd<Shader>,
    beam: Gd<Shader>,
    shell: Gd<Shader>,
    arrow: [Gd<ArrayMesh>; 2],
}
#[derive(Clone)]
pub struct Fx {
    root: Gd<Node3D>,
    kit: Rc<Kit>,
    scars: Rc<RefCell<VecDeque<Gd<Node3D>>>>,
    props: Rc<RefCell<VecDeque<Gd<Node3D>>>>,
    /// Скільки труситься камера, м.
    pub shake: Rc<Cell<f32>>,
    fast: f32,
    /// Наскільки сітка вища за землю.
    lift: f32,
    /// Світла земля: сяйво має й затемнювати, інакше його не видно.
    pale: bool,
    /// Напрямок до глядача.
    pub eye: Vector3,
}

/// Стріла вістрям униз по -Y: держак і пір'я.
fn arrow_mesh(ash: bool) -> Gd<ArrayMesh> {
    let wood = if ash { mat(rgb(0.22, 0.12, 0.09), 0.8, 0.0, 0.0) } else { paint(rgb(0.55, 0.4, 0.22)) };
    let mut c = CylinderMesh::new_gd();
    c.set_top_radius(0.022);
    c.set_bottom_radius(0.022);
    c.set_height(0.9);
    c.set_radial_segments(5);
    c.set_rings(0);
    let mut st = SurfaceTool::new_gd();
    st.append_from(&c, 0, mv(0.0, 0.0, 0.0));
    st.set_material(&wood);
    let m = st.commit().unwrap();
    let mut st = SurfaceTool::new_gd();
    let mut b = BoxMesh::new_gd();
    b.set_size(v3(0.15, 0.24, 0.012));
    for a in [0.0, 90.0] {
        st.append_from(&b, 0, xform(turn(a), v3(0.0, 0.33, 0.0)));
    }
    st.set_material(&paint(if ash { rgb(0.75, 0.2, 0.08) } else { rgb(0.9, 0.86, 0.74) }));
    st.commit_ex().existing(&m).done().unwrap()
}

// ---------- складники ----------
impl Fx {
    pub fn new(root: &Gd<Node3D>, lift: f32, pale: bool) -> Fx {
        let s = |n: &str| res::<Shader>(&format!("res://shaders/fx_{n}.gdshader"));
        let kit = Kit { ground: s("ground"), scar: s("scar"), trail: s("trail"), beam: s("beam"), shell: s("shell"), arrow: [arrow_mesh(false), arrow_mesh(true)] };
        Fx { root: root.clone(), kit: Rc::new(kit), scars: Rc::default(), props: Rc::default(), shake: Rc::default(), fast: 1.0, lift, pale, eye: v3(0.0, 0.8, 0.6) }
    }
    pub fn at(&self, fast: f32) -> Fx {
        Fx { fast, ..self.clone() }
    }
    fn many(&self, n: i32) -> i32 {
        ((n as f32 * [0.4, 0.75, 1.0][cfg().look()]) as i32).max(3)
    }
    pub fn ground(&self, p: Vector3) -> Vector3 {
        v3(p.x, y(p.x, p.z) + self.lift - 0.07, p.z)
    }
    /// Точка поруч: кут і відстань.
    fn near(&self, c: Vector3, a: f32, r: f32) -> Vector3 {
        self.ground(c + v3(a.cos() * r, 0.0, a.sin() * r))
    }
    pub fn tremble(&self, a: f32) {
        self.shake.set(self.shake.get().max(a));
        crate::inp::rumble(a, a * 1.6, 0.18 + a * 0.6);
    }
    /// Веде `f` від 0 до 1 за `t` секунд бою; потім, якщо не `stay`, прибирає вузол.
    fn drive(&self, n: &Gd<impl Inherits<Node> + GodotClass>, t: f32, stay: bool, mut f: impl FnMut(f32) + 'static) {
        let n = n.clone().upcast::<Node>();
        let t = (t / self.fast) as f64;
        f(0.0);
        rt::spawn(async move {
            let from = rt::now();
            loop {
                rt::next_frame().await;
                if !n.is_instance_valid() {
                    return;
                }
                let k = ((rt::now() - from) / t).min(1.0) as f32;
                f(k);
                if k >= 1.0 {
                    break;
                }
            }
            if !stay {
                kill(Some(n));
            }
        });
    }
    /// Виконує дію трохи згодом.
    pub fn later(&self, t: f32, f: impl FnOnce(&Fx) + 'static) {
        let me = self.clone();
        rt::spawn(async move {
            rt::sleep((t / me.fast) as f64).await;
            if me.root.is_instance_valid() {
                f(&me);
            }
        });
    }
    fn material(&self, s: &Gd<Shader>, order: i32, set: &[(&str, Variant)]) -> Gd<ShaderMaterial> {
        let mut m = ShaderMaterial::new_gd();
        m.set_shader(s);
        m.set_render_priority(order);
        for (k, v) in set {
            m.set_shader_parameter(*k, v);
        }
        m
    }
    fn body(&self, k: f32) -> Variant {
        (if self.pale { (k * 2.2).min(0.95) } else { k }).to_variant()
    }
    fn put(&self, m: &Gd<ArrayMesh>, mt: &Gd<ShaderMaterial>) -> Gd<MeshInstance3D> {
        let mut i = mi(m);
        i.set_material_override(mt);
        no_shadow(&mut i);
        self.root.clone().add_child(&i);
        i
    }
    /// Клапоть, що лежить точно по землі; UV.y росте вздовж `yaw`.
    fn patch(&self, c: Vector3, hx: f32, hz: f32, yaw: f32, up: f32, mt: &Gd<ShaderMaterial>) -> Gd<MeshInstance3D> {
        let cut = |h: f32| ((h * 2.0 / 0.4).ceil() as i32).clamp(2, 26);
        let (nx, nz) = (cut(hx), cut(hz));
        let b = Basis::from_axis_angle(Vector3::UP, yaw);
        let mut st = SurfaceTool::new_gd();
        st.begin(PrimitiveType::TRIANGLES);
        for j in 0..=nz {
            for i in 0..=nx {
                let (u, v) = (i as f32 / nx as f32, j as f32 / nz as f32);
                let p = c + b * v3((u * 2.0 - 1.0) * hx, 0.0, (v * 2.0 - 1.0) * hz);
                st.set_uv(v2(u, v));
                st.set_normal(Vector3::UP);
                st.set_color(Color::WHITE);
                st.add_vertex(self.ground(p) + v3(0.0, up, 0.0));
            }
        }
        for j in 0..nz {
            for i in 0..nx {
                let q = j * (nx + 1) + i;
                for v in [q, q + 1, q + nx + 1, q + nx + 1, q + 1, q + nx + 2] {
                    st.add_index(v);
                }
            }
        }
        self.put(&st.commit().unwrap(), mt)
    }
    fn glow(&self, kind: i32, c: Vector3, hx: f32, hz: f32, yaw: f32, col: Color, power: f32, t: f32) {
        let m = self.material(&self.kit.ground, 2, &[("kind", kind.to_variant()), ("col", vivid(col).to_variant()), ("power", power.to_variant()), ("body", self.body(0.4)), ("seed", rnd().to_variant())]);
        let n = self.patch(c, hx, hz, yaw, 0.12, &m);
        let mut m = m;
        self.drive(&n, t, false, move |k| m.set_shader_parameter("k", &k.to_variant()));
    }
    /// Хвиля, що розходиться землею.
    pub fn ring(&self, c: Vector3, r: f32, col: Color, t: f32) {
        self.glow(0, c, r, r, 0.0, col, 1.25, t);
    }
    /// Пляма світла.
    pub fn pool(&self, c: Vector3, r: f32, col: Color, t: f32) {
        self.glow(1, c, r, r, 0.0, col, 1.0, t);
    }
    /// Коло рун.
    pub fn runes(&self, c: Vector3, r: f32, col: Color, t: f32) {
        self.glow(2, c, r, r, 0.0, col, 1.35, t);
    }
    /// Слід на землі. `heat` — чи тліє спершу; `keep` — скільки сліду лишається до кінця бою (0 — зникає).
    #[allow(clippy::too_many_arguments)]
    pub fn scar(&self, kind: Scar, c: Vector3, hx: f32, hz: f32, yaw: f32, t: f32, heat: f32, hot: Color, keep: f32) {
        let size = if self.pale { 0.75 } else { 1.0 };
        let set = [("kind", (kind as i32).to_variant()), ("seed", rr(0.0, 40.0).to_variant()), ("size", hx.max(0.6).to_variant()), ("hot", hot.to_variant())];
        let m = self.material(&self.kit.scar, -1, &set);
        let n = self.patch(c, hx, hz, yaw, 0.045, &m);
        let mut mt = m;
        let long = 2.6;
        // спершу швидко розростається, далі поволі холоне
        self.drive(&n, t + long, keep > 0.0, move |k| {
            let s = k * (t + long);
            let g = (s / t).min(1.0);
            let cool = ((s - t) / long).clamp(0.0, 1.0);
            mt.set_shader_parameter("grow", &(1.0 - (1.0 - g).powi(3)).to_variant());
            mt.set_shader_parameter("heat", &(heat * g.min(1.0) * (1.0 - cool).powi(2)).to_variant());
            mt.set_shader_parameter("fade", &(lerp(1.0, keep, cool) * size).to_variant());
        });
        if keep > 0.0 {
            Self::store(&self.scars, n.upcast(), [8, 16, 26]);
        }
    }
    fn store(l: &Rc<RefCell<VecDeque<Gd<Node3D>>>>, n: Gd<Node3D>, most: [usize; 3]) {
        let mut l = l.borrow_mut();
        l.push_back(n);
        while l.len() > most[cfg().look()] {
            kill(l.pop_front());
        }
    }
    /// Стрічка між двома рядами точок.
    fn ribbon(&self, lines: &[Vec<(Vector3, Vector3)>], mt: &Gd<ShaderMaterial>) -> Gd<MeshInstance3D> {
        let mut st = SurfaceTool::new_gd();
        st.begin(PrimitiveType::TRIANGLES);
        let mut base = 0;
        for l in lines {
            for (i, (a, b)) in l.iter().enumerate() {
                let u = i as f32 / (l.len() - 1) as f32;
                for (v, p) in [(0.0, a), (1.0, b)] {
                    st.set_uv(v2(u, v));
                    st.add_vertex(*p);
                }
                if i > 0 {
                    let q = base + i as i32 * 2;
                    for v in [q - 2, q - 1, q, q, q - 1, q + 1] {
                        st.add_index(v);
                    }
                }
            }
            base += l.len() as i32 * 2;
        }
        self.put(&st.commit().unwrap(), mt)
    }
    fn streak(&self, kind: i32, lines: &[Vec<(Vector3, Vector3)>], col: Color, power: f32, t: f32) {
        let m = self.material(&self.kit.trail, 3, &[("kind", kind.to_variant()), ("col", vivid(col).to_variant()), ("power", power.to_variant()), ("body", self.body(0.35))]);
        let n = self.ribbon(lines, &m);
        let mut m = m;
        self.drive(&n, t, false, move |k| m.set_shader_parameter("k", &k.to_variant()));
    }
    /// Слід удару: дуга навколо `c`, повернута в бік `yaw`; `tilt` нахиляє її площину.
    #[allow(clippy::too_many_arguments)]
    pub fn slash(&self, c: Vector3, yaw: f32, tilt: f32, r: f32, span: f32, width: f32, col: Color, t: f32) {
        let b = Basis::from_axis_angle(Vector3::UP, yaw) * Basis::from_axis_angle(v3(0.0, 0.0, 1.0), tilt);
        let n = 26;
        let l = (0..=n)
            .map(|i| {
                let u = i as f32 / n as f32;
                let a = (u - 0.5) * span;
                let d = b * v3(a.sin(), 0.0, a.cos());
                let w = width * (u * PI).sin().max(0.0).powf(0.6);
                (c + d * r, c + d * (r - w))
            })
            .collect();
        self.streak(0, &[l], col, 1.25, t);
    }
    /// Вузол виростає з землі.
    pub fn sprout(&self, n: &Gd<Node3D>, t: f32) {
        let mut o = n.clone();
        self.drive(n, t, true, move |k| o.set_scale(v3(1.0, (ss(0.0, 0.75, k) * (1.0 + 0.25 * (k * PI).sin())).max(0.02), 1.0)));
    }
    /// Хтось поліг: курява, а від воїна часом лишається щит чи меч.
    pub fn fell(&self, p: Vector3, last: bool, man: bool, huge: bool) {
        self.dust(p, if huge { 2.0 } else { 1.0 }, if last { 18 } else { 8 });
        if man && (last || rnd() < 0.3) {
            self.later(0.45, move |f| f.fallen(p));
        }
        if last && huge {
            self.later(0.5, move |f| {
                f.tremble(0.2);
                f.scar(Scar::Crack, p, 1.5, 1.5, 0.0, 0.2, 0.0, FIRE, 0.6);
            });
        }
    }
    /// Потік, що в'ється вгору навколо `c`.
    pub fn helix(&self, c: Vector3, r: f32, h: f32, turns: f32, arms: i32, col: Color, t: f32) {
        let l: Vec<Vec<(Vector3, Vector3)>> = (0..arms)
            .map(|j| {
                (0..=30)
                    .map(|i| {
                        let u = i as f32 / 30.0;
                        let a = u * turns * TAU + j as f32 * TAU / arms as f32;
                        let p = c + v3(a.cos(), 0.0, a.sin()) * r * (1.0 - u * 0.35) + v3(0.0, u * h, 0.0);
                        (p, p + v3(0.0, 0.16 + 0.12 * u, 0.0))
                    })
                    .collect()
            })
            .collect();
        self.streak(2, &l, col, 1.6, t);
    }
    /// Труба світла від `a` до `z`; `pillar` — стовп, що тане вгорі.
    #[allow(clippy::too_many_arguments)]
    pub fn tube(&self, a: Vector3, z: Vector3, r: [f32; 2], col: Color, power: f32, core: f32, pillar: bool, t: f32) {
        let d = z - a;
        let up = d.normalized_or_zero();
        let sx = if up.y.abs() > 0.95 { Vector3::RIGHT } else { up.cross(Vector3::UP).normalized() };
        let sz = sx.cross(up);
        let mut st = SurfaceTool::new_gd();
        st.begin(PrimitiveType::TRIANGLES);
        let (n, m) = (16, 6);
        for j in 0..=m {
            let v = j as f32 / m as f32;
            for i in 0..=n {
                let q = TAU * i as f32 / n as f32;
                let o = sx * q.cos() + sz * q.sin();
                st.set_uv(v2(i as f32 / n as f32, v));
                st.set_normal(o);
                st.add_vertex(z - d * v + o * lerp(r[1], r[0], v));
            }
        }
        for j in 0..m {
            for i in 0..n {
                let q = j * (n + 1) + i;
                for v in [q, q + 1, q + n + 1, q + n + 1, q + 1, q + n + 2] {
                    st.add_index(v);
                }
            }
        }
        let set = [("col", vivid(col).to_variant()), ("power", power.to_variant()), ("core", core.to_variant()), ("pillar", pillar.to_variant()), ("body", self.body(0.4)), ("speed", (if pillar { 2.0f32 } else { 7.0 }).to_variant())];
        let mt = self.material(&self.kit.beam, 3, &set);
        let n = self.put(&st.commit().unwrap(), &mt);
        let mut mt = mt;
        self.drive(&n, t, false, move |k| mt.set_shader_parameter("k", &k.to_variant()));
    }
    pub fn pillar(&self, c: Vector3, r: f32, h: f32, col: Color, t: f32) {
        self.tube(c, c + v3(0.0, h, 0.0), [r, r * 0.82], col, 0.9, 1.6, true, t);
    }
    /// Захисна оболонка.
    pub fn shell(&self, c: Vector3, r: f32, col: Color, t: f32) {
        let mut b = SphereMesh::new_gd();
        (b.set_radius(r), b.set_height(r * 2.0), b.set_radial_segments(28), b.set_rings(14));
        let mt = self.material(&self.kit.shell, 3, &[("col", vivid(col).to_variant()), ("power", 1.2f32.to_variant()), ("body", self.body(0.3))]);
        let mut i = mi_at(&b, c + v3(0.0, r * 0.62, 0.0));
        i.set_material_override(&mt);
        i.set_scale(v3(1.0, 1.15, 1.0));
        no_shadow(&mut i);
        self.root.clone().add_child(&i);
        let mut mt = mt;
        self.drive(&i, t, false, move |k| mt.set_shader_parameter("k", &k.to_variant()));
    }
    /// Спалах світла, що осяває все навколо.
    pub fn flash(&self, p: Vector3, col: Color, energy: f32, range: f32, t: f32) {
        let mut l = lamp(col, energy, range, p);
        self.root.clone().add_child(&l);
        let n = l.clone();
        self.drive(&n, t, false, move |k| l.set_param(light_3d::Param::ENERGY, energy * (1.0 - k) * (1.0 - k)));
    }
    /// Яскрава зірка на мить удару.
    pub fn star(&self, p: Vector3, col: Color, size: f32, t: f32) {
        let mut q = QuadMesh::new_gd();
        q.set_size(v2(1.0, 1.0));
        let mut m = sprite_mat(Some(&art::blob()), times(col, 1.35), true, BillboardMode::ENABLED);
        m.set_flag(Flags::BILLBOARD_KEEP_SCALE, true);
        m.set_flag(Flags::DISABLE_FOG, true);
        m.set_render_priority(4);
        q.set_material(&m);
        let mut n = node3();
        n.set_position(p);
        for s in [v3(1.0, 1.0, 1.0), v3(2.6, 0.16, 1.0), v3(0.16, 2.0, 1.0)] {
            let mut i = mi(&q);
            no_shadow(&mut i);
            i.set_scale(s);
            n.add_child(&i);
        }
        self.root.clone().add_child(&n);
        let mut o = n.clone();
        self.drive(&n, t, false, move |k| {
            o.set_scale(Vector3::ONE * (size * (0.35 + 0.65 * (k * 4.0).min(1.0)) * (1.0 - k * k)).max(0.01));
        });
    }
    /// Викид частинок.
    pub fn dots(&self, p: Vector3, d: Dots) -> Gd<CpuParticles3D> {
        let x = self.emitter(&d, true);
        let mut x = x;
        x.set_position(p);
        self.root.clone().add_child(&x);
        x.set_emitting(true);
        let n = x.clone();
        let t = (d.life * 1.35 + (1.0 - d.pop) * d.life + 0.15) / self.fast;
        rt::spawn(async move {
            rt::sleep(t as f64).await;
            kill(Some(n));
        });
        x
    }
    fn emitter(&self, d: &Dots, once: bool) -> Gd<CpuParticles3D> {
        let mut x = CpuParticles3D::new_alloc();
        x.set_emitting(false);
        x.set_one_shot(once);
        x.set_amount(self.many(d.n));
        x.set_lifetime(d.life as f64);
        x.set_speed_scale(self.fast as f64);
        x.set_explosiveness_ratio(if once { d.pop } else { 0.0 });
        x.set_lifetime_randomness(0.35);
        x.set_direction(d.dir);
        x.set_spread(d.spread);
        x.set_gravity(v3(0.0, d.fall, 0.0));
        x.set_param_min(P::INITIAL_LINEAR_VELOCITY, d.speed[0]);
        x.set_param_max(P::INITIAL_LINEAR_VELOCITY, d.speed[1]);
        x.set_param_min(P::SCALE, 0.6);
        x.set_param_max(P::SCALE, 1.3);
        for (q, v) in [(P::DAMPING, d.damp), (P::TANGENTIAL_ACCEL, d.swirl), (P::RADIAL_ACCEL, d.pull)] {
            x.set_param_min(q, v * 0.8);
            x.set_param_max(q, v);
        }
        if d.ring {
            x.set_emission_shape(EmissionShape::RING);
            x.set_emission_ring_axis(Vector3::UP);
            x.set_emission_ring_radius(d.r);
            x.set_emission_ring_inner_radius(d.r * 0.8);
            x.set_emission_ring_height(0.05);
        } else {
            x.set_emission_shape(EmissionShape::SPHERE);
            x.set_emission_sphere_radius(d.r);
        }
        let mut c = Curve::new_gd();
        c.set_max_value(d.grow[0].max(d.grow[1]).max(1.0));
        c.add_point(v2(0.0, d.grow[0]));
        c.add_point(v2(1.0, d.grow[1]));
        x.set_param_curve(P::SCALE, &c);
        let [a, z] = d.col;
        x.set_color_ramp(&match d.look {
            Look::Glow | Look::Spark => art::gradient(&[(0.0, a), (0.55, z), (1.0, z.with_alpha(0.0))]),
            Look::Smoke => art::gradient(&[(0.0, a.with_alpha(0.0)), (0.15, a), (0.5, z.with_alpha(z.a * 0.7)), (1.0, z.with_alpha(0.0))]),
            _ => art::gradient(&[(0.0, a), (1.0, z)]),
        });
        let mesh: Gd<Mesh> = match d.look {
            Look::Glow | Look::Smoke => {
                let glow = d.look == Look::Glow;
                let mut m = sprite_mat(Some(&art::blob()), if glow { times(Color::WHITE, if d.size > 0.2 { 1.5 } else { 1.7 }) } else { Color::WHITE }, glow && !self.pale && d.size <= 0.2, BillboardMode::PARTICLES);
                m.set_flag(Flags::ALBEDO_FROM_VERTEX_COLOR, true);
                m.set_flag(Flags::SRGB_VERTEX_COLOR, true);
                m.set_flag(Flags::DISABLE_FOG, glow);
                m.set_render_priority(if glow { 4 } else { 3 });
                let mut q = QuadMesh::new_gd();
                q.set_size(Vector2::ONE * d.size * if d.size > 0.2 { 2.4 } else { 3.4 });
                q.set_material(&m);
                x.set_param_max(P::ANGLE, 360.0);
                q.upcast()
            }
            Look::Spark => {
                let mut m = sprite_mat(None, times(Color::WHITE, 2.4), false, BillboardMode::DISABLED);
                m.set_flag(Flags::ALBEDO_FROM_VERTEX_COLOR, true);
                m.set_flag(Flags::SRGB_VERTEX_COLOR, true);
                m.set_flag(Flags::DISABLE_FOG, true);
                m.set_render_priority(4);
                x.set_particle_flag(ParticleFlags::ALIGN_Y_TO_VELOCITY, true);
                boxed(v3(d.size * 0.42, d.size * 3.6, d.size * 0.42), &m).upcast()
            }
            Look::Chip | Look::Leaf => {
                let mut m = mat(Color::WHITE, 0.9, 0.0, 0.0);
                m.set_flag(Flags::ALBEDO_FROM_VERTEX_COLOR, true);
                m.set_flag(Flags::SRGB_VERTEX_COLOR, true);
                m.set_cull_mode(CullMode::DISABLED);
                x.set_particle_flag(ParticleFlags::ROTATE_Y, true);
                x.set_param_max(P::ANGLE, 360.0);
                x.set_param_min(P::ANGULAR_VELOCITY, -540.0);
                x.set_param_max(P::ANGULAR_VELOCITY, 540.0);
                let s = d.size * 1.6;
                prism(if d.look == Look::Chip { v3(s, s * 0.9, s * 1.1) } else { v3(s * 0.9, s * 1.7, s * 0.06) }, &m).upcast()
            }
        };
        x.set_mesh(&mesh);
        no_shadow(&mut x);
        x
    }
    /// Іскри на всі боки.
    pub fn sparks(&self, p: Vector3, n: i32, col: Color, speed: f32) {
        self.dots(p, Dots { look: Look::Spark, n, life: 0.45, col: [rgb(1.0, 0.97, 0.85), col], size: 0.13, grow: [1.0, 0.25], speed: [speed * 0.45, speed], spread: 110.0, fall: -11.0, ..Dots::default() });
    }
    /// Клуби пилу колом.
    pub fn dust(&self, c: Vector3, r: f32, n: i32) {
        let col = if self.pale { rgba(0.86, 0.84, 0.82, 0.5) } else { DUST };
        self.dots(self.ground(c) + v3(0.0, 0.2, 0.0), Dots { look: Look::Smoke, n, life: 1.0, col: [col, col], size: 0.42, grow: [0.5, 1.5], speed: [r * 0.7, r * 1.7], spread: 90.0, dir: Vector3::UP, fall: 0.2, r: r * 0.35, ring: true, damp: r * 2.0, pull: r * 2.5, ..Dots::default() });
    }
    fn smoke(&self, p: Vector3, n: i32, col: Color, size: f32) {
        self.dots(p, Dots { look: Look::Smoke, n, life: 1.3, col: [col, col], size, grow: [0.5, 1.6], speed: [0.5, 1.6], spread: 50.0, fall: 1.0, r: size, pop: 0.7, ..Dots::default() });
    }
    /// Уламки підскакують і падають; частина лишається лежати.
    pub fn rocks(&self, c: Vector3, r: f32, n: i32, size: f32, high: f32, tone: Color, stay: bool) {
        for i in 0..self.many(n) {
            let a = rnd() * TAU;
            let s = size * rr(0.6, 1.25);
            let from = self.near(c, a, r * rr(0.15, 0.8));
            let to = self.near(c, a + rr(-0.3, 0.3), r * rr(0.7, 1.15));
            let mut n = merged(&[part(format!("nature/Rock_Medium_{}", 1 + i % 3), Transform3D::IDENTITY.scaled(Vector3::ONE * s))], tone);
            no_shadow(&mut n);
            self.root.clone().add_child(&n);
            let (h, spin, ax) = (high * rr(0.5, 1.0), rr(3.0, 9.0), v3(rr(-1.0, 1.0), 0.4, rr(-1.0, 1.0)).normalized());
            let stays = stay && i % 3 == 0;
            let mut o = n.clone();
            self.drive(&n, 0.5 + h * 0.18, stays, move |k| {
                let p = from.lerp(to, k) + v3(0.0, h * 4.0 * k * (1.0 - k) - s * 0.25, 0.0);
                o.set_transform(xform(Basis::from_axis_angle(ax, spin * k), p));
            });
            if stays {
                Self::store(&self.props, n.upcast(), [10, 22, 34]);
            }
        }
    }
    /// Кристали виростають із землі, стоять і тануть.
    pub fn crystals(&self, at: &[Vector3], h: f32, delay: f32, t: f32) {
        let mut m = mat(rgba(0.55, 0.85, 1.0, 0.86), 0.08, 0.0, 0.0);
        see_through(&mut m);
        m.set_feature(Feature::EMISSION, true);
        m.set_emission(rgb(0.15, 0.45, 0.8));
        m.set_emission_energy_multiplier(0.7);
        m.set_feature(Feature::RIM, true);
        let mesh = prism(v3(0.34, 1.0, 0.3), &m);
        for (i, p) in at.iter().enumerate() {
            let mut n = node3();
            n.set_position(self.ground(*p) - v3(0.0, 0.05, 0.0));
            for j in 0..3 {
                let s = h * rr(0.55, 1.1) * if j == 0 { 1.0 } else { 0.6 };
                let mut q = mi_at(&mesh, v3(rr(-0.25, 0.25), s * 0.45, rr(-0.25, 0.25)));
                let at = q.get_position();
                q.set_transform(xform(Basis::from_euler(EulerOrder::YXZ, v3(rr(-0.4, 0.4), rnd() * TAU, rr(-0.4, 0.4))).scaled(v3(1.0, s, 1.0)), at));
                no_shadow(&mut q);
                n.add_child(&q);
            }
            self.root.clone().add_child(&n);
            let mut o = n.clone();
            let d = delay * i as f32 / at.len() as f32;
            let all = t + d;
            self.drive(&n, all, false, move |k| {
                let s = k * all - d;
                let up = (s / 0.16).clamp(0.0, 1.0);
                let down = ((all - d - s) / 0.45).clamp(0.0, 1.0);
                let v = (up * (1.0 + 0.35 * (up * PI).sin()) * down).max(0.01);
                o.set_scale(v3(v.max(0.05).sqrt(), v, v.max(0.05).sqrt()));
            });
        }
    }
    /// Блискавка з гілками. `w` — ширина стрічки, м.
    pub fn bolt(&self, a: Vector3, z: Vector3, col: Color, w: f32, arms: i32, t: f32) {
        let far = a.distance_to(z);
        let path = |a: Vector3, z: Vector3, n: usize, amp: f32| -> Vec<Vector3> {
            (0..=n).map(|i| a.lerp(z, i as f32 / n as f32) + if i == 0 || i == n { Vector3::ZERO } else { v3(rr(-amp, amp), rr(-amp, amp) * 0.4, rr(-amp, amp)) }).collect()
        };
        let main = path(a, z, 12, far * 0.05 + 0.08);
        let mut all = vec![(main.clone(), w)];
        for _ in 0..arms {
            let i = 2 + (rnd() * 8.0) as usize;
            let d = v3(rr(-1.0, 1.0), rr(-0.9, -0.2), rr(-1.0, 1.0)) * far * 0.26;
            all.push((path(main[i], main[i] + d, 5, far * 0.03), w * 0.5));
        }
        let eye = self.eye;
        let l: Vec<Vec<(Vector3, Vector3)>> = all
            .iter()
            .map(|(p, w)| {
                (0..p.len())
                    .map(|i| {
                        let d = p[(i + 1).min(p.len() - 1)] - p[i.saturating_sub(1)];
                        let s = d.cross(eye).normalized_or_zero() * *w * if *w < all[0].1 { 1.0 - i as f32 / p.len() as f32 * 0.8 } else { 1.0 };
                        (p[i] + s, p[i] - s)
                    })
                    .collect()
            })
            .collect();
        self.streak(1, &l, col, 1.5, t);
    }

    // ---------- речі на полі ----------
    /// Стріла, застрягла в землі біля `c`.
    pub fn stuck(&self, c: Vector3, from: Vector3, ash: bool) {
        // край клітинки, щоб не заступати постать
        let p = self.near(c, rnd() * TAU, rr(0.75, 1.1));
        let d = (v3(c.x - from.x, 0.0, c.z - from.z).normalized_or_zero() * rr(0.5, 0.9) - v3(rr(-0.15, 0.15), 1.0, rr(-0.15, 0.15))).normalized();
        let mut n = mi(&self.kit.arrow[ash as usize]);
        n.set_transform(xform(up_to(-d), p - d * 0.3));
        no_shadow(&mut n);
        self.root.clone().add_child(&n);
        Self::store(&self.props, n.upcast(), [10, 22, 34]);
        self.dots(p, Dots { look: Look::Smoke, n: 5, life: 0.5, col: [DUST, DUST], size: 0.1, grow: [0.5, 1.4], speed: [0.4, 1.0], fall: 0.0, ..Dots::default() });
    }
    /// Щит або меч полеглого.
    pub fn fallen(&self, c: Vector3) {
        let a = rnd() * TAU;
        let p = self.near(c, a, rr(0.75, 0.95));
        let shield = rnd() < 0.6;
        let mut n = merged(&[part(if shield { "props/Shield_Wooden" } else { "props/Sword_Bronze" }, Transform3D::IDENTITY)], rgb(0.8, 0.76, 0.72));
        // модель лягає пласко, хоч би як вона стояла
        let q = n.get_aabb();
        let s = q.size;
        let b = if s.y <= s.x.max(s.z) * 0.5 { Basis::IDENTITY } else if s.z < s.x { Basis::from_axis_angle(Vector3::RIGHT, PI * 0.5) } else { Basis::from_axis_angle(v3(0.0, 0.0, 1.0), PI * 0.5) };
        let k = if shield { 0.8 } else { 1.05 } / s.x.max(s.y).max(s.z);
        let b = turn(rnd() * 360.0) * Basis::from_axis_angle(Vector3::RIGHT, rr(-0.12, 0.12)) * b.scaled(Vector3::ONE * k);
        n.set_transform(xform(b, p + v3(0.0, 0.1, 0.0) - b * (q.position + s * 0.5)));
        self.root.clone().add_child(&n);
        Self::store(&self.props, n.upcast(), [10, 22, 34]);
    }
}
/// Поворот, що ставить вісь Y уздовж `d`.
fn up_to(d: Vector3) -> Basis {
    let x = if d.y.abs() > 0.98 { Vector3::RIGHT } else { d.cross(Vector3::UP).normalized() };
    Basis::from_cols(x, d, x.cross(d))
}
fn yaw_of(d: Vector3) -> f32 {
    d.x.atan2(d.z)
}

// ---------- цілі видовища ----------
impl Fx {
    /// «Промінь світанку»: спалах у пащі, сліпучий промінь уздовж ліній, розпечена борозна.
    pub fn dawn(&self, p: Vector3, z: Vector3, far: f32) {
        let d = v3(z.x - p.x, 0.0, z.z - p.z).normalized_or_zero();
        let end = self.ground(p + d * far) + v3(0.0, 0.7, 0.0);
        let from = p + d * 1.5 + v3(0.0, 2.3, 0.0);
        self.star(from, SUN, 2.6, 0.5);
        self.dots(from, Dots { n: 26, life: 0.35, col: [SUN, EMBER], size: 0.1, speed: [0.2, 0.6], r: 1.8, pull: -26.0, fall: 0.0, ..Dots::default() });
        self.later(0.24, move |f| {
            f.tube(from, end, [0.25, 0.5], SUN, 1.5, 1.1, false, 0.95);
            f.tube(from, end, [0.75, 1.5], rgb(1.0, 0.5, 0.08), 0.85, 1.4, false, 1.0);
            let (mid, yaw) = ((p + d * (far * 0.5 + 0.8)), yaw_of(d));
            f.glow(3, mid, 1.7, far * 0.5 - 0.6, yaw, SUN, 1.5, 1.2);
            f.scar(Scar::Furrow, mid, 0.62, far * 0.5 - 0.6, yaw, 0.35, 1.0, FIRE, 0.75);
            f.star(from, SUN, 2.8, 0.9);
            f.star(end, SUN, 3.0, 0.8);
            f.flash(p + d * far * 0.45 + v3(0.0, 2.5, 0.0), SUN, 9.0, far + 3.0, 1.0);
            f.tremble(0.12);
            let n = (far * 1.4) as i32;
            for i in 0..n {
                let q = f.ground(p + d * (1.5 + (far - 1.5) * i as f32 / n as f32));
                f.dots(q + v3(0.0, 0.2, 0.0), Dots { n: 6, life: 0.9, col: [SUN, FIRE], size: 0.09, speed: [1.0, 4.0], spread: 60.0, fall: 1.5, r: 0.5, pop: 0.4, ..Dots::default() });
            }
        });
    }
    /// Подих уздовж лінії: полум'я або холод.
    pub fn breath(&self, p: Vector3, z: Vector3, far: f32, cold: bool) {
        let d = v3(z.x - p.x, 0.0, z.z - p.z).normalized_or_zero();
        let (a, b) = if cold { (rgb(0.9, 1.0, 1.0), ICE) } else { (rgb(1.0, 0.85, 0.35), FIRE) };
        self.dots(p + d * 1.1 + v3(0.0, 1.5, 0.0), Dots { n: 90, life: 0.55, col: [a, b], size: 0.3, grow: [0.35, 1.5], speed: [far * 1.3, far * 2.0], dir: (d * far - v3(0.0, 1.2, 0.0)).normalized(), spread: 7.0, fall: 0.0, r: 0.12, pop: 0.35, ..Dots::default() });
        let mid = p + d * (far * 0.5 + 0.7);
        self.scar(if cold { Scar::Frost } else { Scar::Furrow }, mid, 0.8, far * 0.5 - 0.5, yaw_of(d), 0.5, 0.9, FIRE, 0.6);
        self.flash(mid + v3(0.0, 1.5, 0.0), b, 4.0, far, 0.8);
    }
    /// «Землетрус»: від велетня до цілі розходиться тріщина, скелі підстрибують.
    pub fn quake(&self, p: Vector3, z: Vector3, big: bool) {
        let s = if big { 1.0 } else { 0.6 };
        self.tremble(0.42 * s);
        for (c, r, w) in [(p, 2.7 * s, 0.0), (z, 2.4 * s, 0.1)] {
            self.later(w, move |f| {
                f.scar(Scar::Crack, c, r, r, rnd() * TAU, 0.3, if big { 1.2 } else { 0.5 }, FIRE, 0.85);
                f.ring(c, r * 1.35, rgb(1.0, 0.78, 0.5), 0.55);
                f.dust(c, r * 0.8, 26);
                f.rocks(c, r * 0.8, (13.0 * s) as i32, 0.17 * (0.6 + 0.4 * s), 2.3 * s, rgb(0.62, 0.56, 0.52), true);
                f.dots(f.ground(c), Dots { look: Look::Chip, n: 34, life: 0.9, col: [rgb(0.42, 0.36, 0.3), rgb(0.26, 0.21, 0.17)], size: 0.12, grow: [1.0, 0.7], speed: [3.0, 7.5], spread: 42.0, fall: -13.0, r: r * 0.5, ..Dots::default() });
            });
        }
        let d = v3(z.x - p.x, 0.0, z.z - p.z);
        if d.length() > 2.6 {
            self.scar(Scar::Crack, p + d * 0.5, 1.0, d.length() * 0.62, yaw_of(d), 0.22, 1.0, FIRE, 0.8);
        }
    }
    /// «Народитися знову»: постать згорає на попіл і встає з полум'я.
    pub fn rebirth(&self, p: Vector3, fig: Option<Gd<Node3D>>) {
        let fire = move |f: &Fx, n: i32, up: f32| {
            f.dots(f.ground(p) + v3(0.0, 0.3, 0.0), Dots { n, life: 0.7, col: [rgb(1.0, 0.86, 0.4), FIRE], size: 0.3, grow: [1.0, 0.15], speed: [up * 0.4, up], spread: 16.0, fall: 2.0, r: 0.8, pop: 0.55, ..Dots::default() });
        };
        fire(self, 60, 4.5);
        self.pillar(p, 1.0, 4.6, FIRE, 0.5);
        self.scar(Scar::Ash, p, 1.35, 1.35, 0.0, 0.3, 1.0, FIRE, 0.6);
        self.smoke(p + v3(0.0, 1.4, 0.0), 14, rgba(0.12, 0.1, 0.1, 0.55), 0.4);
        self.flash(p + v3(0.0, 2.0, 0.0), FIRE, 6.0, 9.0, 0.5);
        self.later(0.52, move |f| {
            fire(f, 80, 7.0);
            f.pillar(p, 1.5, 7.5, SUN, 0.95);
            f.ring(p, 3.6, EMBER, 0.75);
            f.star(p + v3(0.0, 2.2, 0.0), EMBER, 3.0, 0.6);
            f.flash(p + v3(0.0, 2.5, 0.0), SUN, 9.0, 11.0, 0.9);
            f.sparks(p + v3(0.0, 1.5, 0.0), 40, FIRE, 8.0);
            // два вогняні крила
            for (y, tilt) in [(0.0, 0.95), (PI, -0.95)] {
                let yaw = yaw_of(f.eye) + PI * 0.5 + y;
                f.slash(p + v3(0.0, 1.7, 0.0), yaw, tilt * 0.0, 2.9, 2.0, 1.2, EMBER, 0.75);
            }
            f.helix(p, 1.5, 4.2, 1.2, 3, FIRE, 0.8);
        });
        if let Some(n) = fig {
            let full = n.get_scale();
            let mut o = n.clone();
            self.drive(&n, 1.05, true, move |k| {
                let s = if k < 0.3 { 1.0 - ss(0.0, 0.3, k) } else if k < 0.5 { 0.0 } else { let u = ss(0.5, 0.92, k); u * (1.0 + 0.18 * (u * PI).sin()) };
                let s = if k >= 1.0 { 1.0 } else { s.max(0.02) };
                o.set_scale(full * v3(s.sqrt(), s, s.sqrt()));
            });
        }
    }
    /// «Мить тиші»: крижане коло шириною `r`, на гребені виростають кристали.
    pub fn silence(&self, p: Vector3, r: f32, grand: bool) {
        self.ring(p, r * 1.12, rgb(0.6, 0.9, 1.0), 0.75);
        self.scar(Scar::Frost, p, r, r, rnd() * TAU, 0.45, 0.8, ICE, 0.28);
        self.star(p + v3(0.0, 1.8, 0.0), ICE, 2.8, 0.5);
        self.flash(p + v3(0.0, 2.5, 0.0), ICE, 6.0, r + 4.0, 0.9);
        self.dots(p + v3(0.0, 0.6, 0.0), Dots { n: 60, life: 1.1, col: [rgb(0.95, 1.0, 1.0), ICE], size: 0.09, speed: [r * 1.2, r * 2.2], spread: 85.0, fall: -1.0, damp: r * 1.6, r: 0.4, ..Dots::default() });
        self.dots(self.ground(p) + v3(0.0, 0.3, 0.0), Dots { look: Look::Smoke, n: 26, life: 1.3, col: [rgba(0.8, 0.93, 1.0, 0.45); 2], size: 0.5, grow: [0.6, 1.7], speed: [0.2, 0.7], fall: 0.1, r: r * 0.7, ring: true, pull: 3.0, ..Dots::default() });
        self.tremble(0.1);
        let (n, h) = if grand { (22, 1.15) } else { (10, 0.75) };
        let n = self.many(n);
        let l: Vec<Vector3> = (0..n).map(|i| { let a = TAU * i as f32 / n as f32; self.near(p, a, r * if i % 2 == 0 { 0.93 } else { 0.72 }) }).collect();
        self.crystals(&l, h, 0.12, 1.7);
        self.later(0.18, move |f| f.ring(p, r * 0.8, ICE, 0.6));
    }
    /// «Вирок із темряви»: пітьма затягує обох, з неї вихоплюються пазурі.
    pub fn doom(&self, p: Vector3, z: Vector3) {
        let d = v3(z.x - p.x, 0.0, z.z - p.z);
        self.scar(Scar::Dark, p, 2.1, 2.1, 0.0, 0.15, 0.5, DARK, 0.0);
        self.scar(Scar::Dark, z, 3.0, 3.0, 0.0, 0.25, 1.0, DARK, 0.0);
        let ink = rgba(0.02, 0.01, 0.045, 0.8);
        for i in 0..6 {
            let q = p + d * (i as f32 / 5.0);
            self.later(0.05 * i as f32, move |f| f.smoke(q + v3(0.0, 1.2, 0.0), 12, ink, 0.5));
        }
        let yaw = yaw_of(d);
        self.later(0.55, move |f| {
            for (i, t) in [0.75, 0.35, -0.55].into_iter().enumerate() {
                f.slash(z + v3(0.0, 1.3 + 0.35 * i as f32, 0.0), yaw + PI, t, 1.9, 2.7, 0.55, if i == 1 { rgb(1.0, 0.25, 0.55) } else { DARK }, 0.42 + 0.08 * i as f32);
            }
            f.star(z + v3(0.0, 1.5, 0.0), DARK, 3.0, 0.4);
            f.ring(z, 3.2, DARK, 0.6);
            f.smoke(z + v3(0.0, 0.8, 0.0), 26, ink, 0.55);
            f.dots(z + v3(0.0, 1.2, 0.0), Dots { n: 40, life: 0.9, col: [rgb(0.85, 0.5, 1.0), DARK], size: 0.11, speed: [2.0, 5.0], spread: 120.0, fall: 1.0, damp: 4.0, ..Dots::default() });
            f.flash(z + v3(0.0, 2.0, 0.0), DARK, 7.0, 7.0, 0.6);
            f.tremble(0.16);
        });
    }
    /// «Навала бивнів»: курява вздовж бігу, удар, зорана земля.
    pub fn stampede(&self, p: Vector3, z: Vector3) {
        let d = v3(z.x - p.x, 0.0, z.z - p.z);
        let far = d.length();
        for i in 0..6 {
            let q = p + d * (i as f32 / 6.0);
            self.later(0.05 * i as f32, move |f| {
                f.dust(q, 1.3, 14);
                f.dots(f.ground(q), Dots { look: Look::Chip, n: 9, life: 0.7, col: [rgb(0.4, 0.33, 0.26), rgb(0.24, 0.19, 0.15)], size: 0.11, speed: [2.0, 5.0], spread: 45.0, fall: -12.0, r: 0.6, ..Dots::default() });
            });
        }
        self.tremble(0.2);
        self.scar(Scar::Furrow, p + d * 0.5, 0.85, far * 0.5, yaw_of(d), 0.35, 0.0, FIRE, 0.7);
        self.later(0.6, move |f| {
            f.ring(z, 2.8, rgb(1.0, 0.86, 0.66), 0.5);
            f.dust(z, 2.2, 30);
            f.star(z + v3(0.0, 1.3, 0.0), rgb(1.0, 0.85, 0.6), 2.4, 0.3);
            f.rocks(z, 1.7, 7, 0.14, 1.6, rgb(0.62, 0.56, 0.52), true);
            f.scar(Scar::Crack, z, 1.6, 1.6, 0.0, 0.2, 0.0, FIRE, 0.7);
            f.slash(z + v3(0.0, 1.1, 0.0) - d.normalized_or_zero() * 0.8, yaw_of(d), 0.5, 1.9, 2.4, 0.6, rgb(1.0, 0.95, 0.85), 0.35);
            f.tremble(0.4);
        });
    }
    /// «Небо навпіл»: товста блискавка з гілками, кола на землі, випалений слід. `k` — сила.
    pub fn skysplit(&self, c: Vector3, k: f32) {
        let hit = self.ground(c) + v3(0.0, 0.25, 0.0);
        let top = c + v3(rr(-1.5, 1.5), 10.5, rr(-1.5, 1.5));
        self.bolt(top, hit, STORM, 0.3 * k, (4.0 * k) as i32 + 1, 0.42);
        for i in 0..2 {
            self.later(0.12 + 0.1 * i as f32, move |f| f.bolt(top + v3(rr(-2.0, 2.0), 0.0, rr(-2.0, 2.0)), hit, STORM, 0.16 * k, 2, 0.24));
        }
        self.pillar(c, 0.7 * k, 9.0, STORM, 0.4);
        self.ring(c, 2.6 * k, STORM, 0.55);
        self.pool(c, 2.8 * k, STORM, 0.5);
        self.star(hit + v3(0.0, 0.5, 0.0), STORM, 1.9 * k, 0.35);
        self.flash(c + v3(0.0, 3.0, 0.0), rgb(0.65, 0.78, 1.0), 10.0 * k, 12.0, 0.5);
        self.scar(Scar::Scorch, c, 1.4 * k, 1.4 * k, 0.0, 0.15, 1.3, STORM, 0.8);
        self.sparks(hit, (30.0 * k) as i32, STORM, 9.0);
        self.tremble(0.22 * k);
        // іскри ще перебігають землею
        for i in 0..4 {
            self.later(0.2 + 0.13 * i as f32, move |f| {
                let a = rnd() * TAU;
                f.bolt(f.near(c, a, 0.3) + v3(0.0, 0.3, 0.0), f.near(c, a + rr(-0.7, 0.7), rr(1.3, 2.0) * k) + v3(0.0, 0.2, 0.0), STORM, 0.06, 1, 0.2);
            });
        }
    }
    /// Коротка блискавка між двома точками.
    pub fn zap(&self, a: Vector3, z: Vector3) {
        self.bolt(a, z, STORM, 0.13, 2, 0.32);
        self.sparks(z, 14, STORM, 6.0);
        self.star(z, STORM, 1.5, 0.25);
    }
    /// «Помах вікового гілля»: гілля змітає коло, летить листя.
    pub fn boughs(&self, p: Vector3) {
        for (h, r, w, c) in [(0.9, 2.9, 1.0, LIFE), (1.5, 2.5, 0.55, rgb(0.75, 0.6, 0.3)), (0.5, 2.2, 0.4, rgb(0.8, 1.0, 0.45))] {
            self.slash(p + v3(0.0, h, 0.0), rnd() * TAU, rr(-0.08, 0.08), r, 5.9, w, c, 0.6);
        }
        // саме гілля: вигнуті шпичаки, що біжать колом
        let bark = paint(rgb(0.26, 0.18, 0.1));
        for i in 0..5 {
            let a0 = TAU * i as f32 / 5.0;
            let mut n = node3();
            for j in 0..5 {
                let u = j as f32 / 5.0;
                let s = 0.2 * (1.0 - u * 0.75);
                let mut q = mi(&boxed(v3(s, s, 0.62), &bark));
                q.set_transform(xform(Basis::from_axis_angle(Vector3::UP, 0.32 * j as f32), v3(0.55 * u * u * 2.2, 0.75 - 0.1 * u, 0.7 + u * 2.0)));
                no_shadow(&mut q);
                n.add_child(&q);
            }
            n.set_position(p);
            self.root.clone().add_child(&n);
            let mut o = n.clone();
            self.drive(&n, 0.6, false, move |k| {
                let s = (k * 6.0).min(1.0) * ((1.0 - k) * 4.0).min(1.0);
                o.set_transform(xform(Basis::from_axis_angle(Vector3::UP, a0 - k * 4.2).scaled(Vector3::ONE * s.max(0.02)), p));
            });
        }
        self.leaves(p + v3(0.0, 1.0, 0.0), 70, 2.2);
        self.dust(p, 2.0, 18);
        self.ring(p, 3.0, LIFE, 0.55);
        self.tremble(0.12);
    }
    fn leaves(&self, p: Vector3, n: i32, r: f32) {
        for (a, b) in [(rgb(0.4, 0.66, 0.2), rgb(0.25, 0.4, 0.12)), (rgb(0.85, 0.65, 0.2), rgb(0.55, 0.32, 0.1))] {
            self.dots(p, Dots { look: Look::Leaf, n: n / 2, life: 1.25, col: [a, b], size: 0.15, grow: [1.0, 0.5], speed: [r, r * 2.4], spread: 85.0, fall: -2.6, r: r * 0.4, damp: r, swirl: 5.0, ..Dots::default() });
        }
    }
    /// Удар колом: вихор криці.
    pub fn whirl(&self, p: Vector3, r: f32, gold: bool) {
        let c = if gold { SUN } else { STEEL };
        for (i, h) in [0.8, 1.25, 1.65].into_iter().enumerate() {
            self.later(0.09 * i as f32, move |f| f.slash(p + v3(0.0, h, 0.0), i as f32 * 2.2, rr(-0.14, 0.14), r - 0.25 * i as f32, 5.6, 0.62, c, 0.42));
        }
        self.dust(p, r * 0.8, 16);
        self.sparks(p + v3(0.0, 1.1, 0.0), 14, c, 6.0);
        self.ring(p, r * 1.15, c, 0.5);
    }
    /// Помах зброї від `p` у бік `z`: криця, пазурі або важкий удар.
    pub fn swing(&self, p: Vector3, z: Vector3, claws: bool, heavy: bool, col: Option<Color>) {
        let yaw = yaw_of(z - p);
        let d = v3(z.x - p.x, 0.0, z.z - p.z).normalized_or_zero();
        let side = if rnd() < 0.5 { 1.0 } else { -1.0 };
        let c = z - d * 1.1 + v3(0.0, if heavy { 1.6 } else { 1.25 }, 0.0);
        let k = if heavy { 1.45 } else { 1.0 };
        let col = col.unwrap_or(if claws { rgb(1.0, 0.84, 0.66) } else { STEEL });
        if claws {
            for i in 0..3 {
                self.slash(c + v3(0.0, 0.32 * (i as f32 - 1.0) * k, 0.0), yaw, 0.65 * side, 1.15 * k, 2.1, 0.2 * k, col, 0.3 + 0.03 * i as f32);
            }
        } else {
            self.slash(c, yaw, rr(0.45, 0.8) * side, 1.3 * k, 2.5, 0.55 * k, col, 0.3);
        }
    }
    /// Мить удару: спалах, іскри; щит дзвенить, велетень здіймає куряву.
    pub fn clash(&self, z: Vector3, from: Vector3, shield: bool, heavy: bool, col: Option<Color>) {
        let d = v3(from.x - z.x, 0.0, from.z - z.z).normalized_or_zero();
        let c = z + d * 0.55 + v3(0.0, 1.2, 0.0);
        let hot = col.unwrap_or(rgb(1.0, 0.7, 0.3));
        self.star(c, hot, if heavy { 1.9 } else { 1.25 }, 0.22);
        self.sparks(c, if shield { 26 } else { 12 }, hot, if shield { 7.5 } else { 5.0 });
        if shield {
            // щит відбиває удар половинкою хвилі
            self.slash(z + v3(0.0, 1.15, 0.0), yaw_of(d), 0.0, 1.15, 2.2, 0.35, rgb(0.6, 0.8, 1.0), 0.35);
            self.slash(z + v3(0.0, 1.15, 0.0), yaw_of(d), PI * 0.5, 1.15, 1.7, 0.35, rgb(0.6, 0.8, 1.0), 0.35);
        }
        if heavy {
            self.dust(z, 1.5, 16);
            self.ring(z, 1.9, rgb(1.0, 0.85, 0.65), 0.4);
            self.tremble(0.12);
        }
    }
    /// Влучання чар: барва каже, що за стихія.
    pub fn splash(&self, z: Vector3, col: Color, big: bool) {
        let c = z + v3(0.0, 1.1, 0.0);
        let k = if big { 1.7 } else { 1.0 };
        self.star(c, col, 1.5 * k, 0.28);
        self.dots(c, Dots { n: (16.0 * k) as i32, life: 0.55, col: [mix(col, Color::WHITE, 0.6), col], size: 0.1 * k, speed: [1.5, 4.0 * k], spread: 120.0, fall: -3.0, ..Dots::default() });
        self.ring(z, 1.4 * k, col, 0.4);
        if big {
            self.sparks(c, 18, col, 7.0);
            self.flash(c, col, 4.0, 5.0, 0.4);
            if col.r > 0.8 {
                self.scar(Scar::Scorch, z, 1.1, 1.1, 0.0, 0.2, 1.0, FIRE, 0.55);
            } else if col.b > 0.9 {
                self.scar(Scar::Frost, z, 1.2, 1.2, 0.0, 0.2, 0.4, ICE, 0.45);
            }
        }
    }
    /// Підсилення або прокляття на загоні: оболонка, хвиля й іскри вгору.
    pub fn boon(&self, p: Vector3, col: Color, shell: bool) {
        if shell {
            self.shell(p, 1.35, col, 0.95);
        } else {
            self.pillar(p, 0.95, 3.4, col, 0.8);
        }
        self.ring(p, 1.7, col, 0.6);
        self.dots(self.ground(p) + v3(0.0, 0.1, 0.0), Dots { n: 14, life: 0.9, col: [mix(col, Color::WHITE, 0.5), col], size: 0.07, speed: [1.2, 2.8], spread: 8.0, fall: 0.6, r: 0.9, ring: true, pop: 0.5, ..Dots::default() });
    }
    /// Клич: кілька хвиль поспіль від того, хто кричить.
    pub fn cry(&self, p: Vector3, r: f32, col: Color, hard: bool) {
        for i in 0..3 {
            self.later(0.13 * i as f32, move |f| f.ring(p, r * (1.0 - 0.12 * i as f32), col, 0.75));
        }
        self.star(p + v3(0.0, 1.9, 0.0), col, 1.8, 0.4);
        self.dots(p + v3(0.0, 1.4, 0.0), Dots { n: 30, life: 0.7, col: [mix(col, Color::WHITE, 0.5), col], size: 0.1, speed: [2.5, 6.0], spread: 85.0, fall: 0.0, damp: 5.0, ..Dots::default() });
        if hard {
            self.dust(p, r * 0.55, 26);
            self.tremble(0.2);
            self.rocks(p, 1.7, 5, 0.09, 0.9, rgb(0.62, 0.56, 0.52), false);
        }
    }
    /// Ривок: потоки повітря й курява під ногами.
    pub fn gust(&self, p: Vector3, col: Color) {
        self.helix(self.ground(p), 1.25, 1.9, 1.1, 3, col, 0.65);
        self.dust(p, 1.4, 14);
        self.ring(p, 1.8, col, 0.45);
    }
    /// Зцілення: стовп світла, живе коло, порошинки вгору.
    pub fn mend(&self, p: Vector3, col: Color, big: bool) {
        let k = if big { 1.25 } else { 1.0 };
        self.pillar(p, 1.0 * k, 4.2 * k, col, 0.95);
        self.helix(self.ground(p), 1.15 * k, 2.7 * k, 1.4, 2, col, 0.85);
        self.pool(p, 1.9 * k, col, 0.9);
        self.dots(self.ground(p) + v3(0.0, 0.2, 0.0), Dots { n: 28, life: 1.1, col: [rgb(1.0, 1.0, 0.85), col], size: 0.085, grow: [0.4, 1.0], speed: [1.0, 2.6], spread: 10.0, fall: 0.5, r: 0.95, pop: 0.35, swirl: 1.5, ..Dots::default() });
    }
    /// Прапор у землі тримається кілька миттєвостей, від нього розходиться світло.
    pub fn banner(&self, p: Vector3, r: f32) {
        let at = self.near(p, yaw_of(self.eye) * 0.0 + PI, 0.95);
        let mut n = node3();
        cyl(&mut n, 0.045, 0.035, 3.4, 1.7, &paint(rgb(0.42, 0.28, 0.14)));
        n.add_child(&mi(&art::cloth(None, v3(0.04, 3.3, 0.0), 1.35, 0.85, 0.3, rgb(0.72, 0.08, 0.06), 0.1)));
        n.set_position(at);
        self.root.clone().add_child(&n);
        let mut o = n.clone();
        self.drive(&n, 2.4, false, move |k| {
            let drop = (1.0 - (k * 12.0).min(1.0)) * 3.0;
            o.set_position(at + v3(0.0, drop - ss(0.9, 1.0, k) * 3.6, 0.0));
        });
        self.later(0.2, move |f| {
            f.ring(p, r, SUN, 0.9);
            f.pool(p, r * 0.7, SUN, 0.8);
            f.dust(at, 1.0, 10);
            f.tremble(0.08);
        });
    }

    // ---------- закляття ----------
    /// Закляття `id` на місці `c`; `from` — звідки читають.
    pub fn spell(&self, id: &str, c: Vector3, col: Color) {
        match id {
            "fire" => {
                self.star(c + v3(0.0, 1.0, 0.0), EMBER, 4.0, 0.4);
                self.dots(c + v3(0.0, 0.7, 0.0), Dots { n: 54, life: 0.65, col: [rgb(1.0, 0.9, 0.5), FIRE], size: 0.42, grow: [0.5, 1.25], speed: [1.5, 5.0], spread: 85.0, fall: 2.5, damp: 6.0, r: 0.4, ..Dots::default() });
                self.smoke(c + v3(0.0, 1.6, 0.0), 18, rgba(0.1, 0.085, 0.08, 0.55), 0.5);
                self.sparks(c + v3(0.0, 0.9, 0.0), 40, FIRE, 9.0);
                self.dots(c + v3(0.0, 0.5, 0.0), Dots { n: 24, life: 1.5, col: [EMBER, FIRE], size: 0.055, speed: [1.0, 3.5], spread: 60.0, fall: 1.0, r: 0.8, pop: 0.6, ..Dots::default() });
                self.ring(c, 2.7, FIRE, 0.5);
                self.pool(c, 3.0, FIRE, 0.7);
                self.flash(c + v3(0.0, 1.6, 0.0), FIRE, 9.0, 9.0, 0.7);
                self.scar(Scar::Scorch, c, 1.75, 1.75, 0.0, 0.2, 1.4, FIRE, 0.85);
                self.tremble(0.2);
            }
            "heal" => self.mend(c, SUN, true),
            "stone" => {
                self.stones(c);
                self.shell(c, 1.45, rgb(1.0, 0.75, 0.4), 1.0);
                self.dust(c, 1.6, 18);
                self.ring(c, 1.9, rgb(1.0, 0.75, 0.4), 0.5);
            }
            "bolt" => self.skysplit(c, 0.85),
            "frost" => {
                let l: Vec<Vector3> = (0..8).map(|i| self.near(c, TAU * i as f32 / 8.0, if i % 2 == 0 { 0.95 } else { 0.7 })).collect();
                self.crystals(&l, 1.25, 0.18, 1.5);
                self.scar(Scar::Frost, c, 1.8, 1.8, rnd() * TAU, 0.3, 0.8, ICE, 0.6);
                self.ring(c, 2.2, ICE, 0.55);
                self.star(c + v3(0.0, 1.2, 0.0), ICE, 2.4, 0.35);
                self.flash(c + v3(0.0, 1.8, 0.0), ICE, 5.0, 6.0, 0.8);
                self.dots(c + v3(0.0, 3.2, 0.0), Dots { n: 36, life: 0.9, col: [rgb(0.95, 1.0, 1.0), ICE], size: 0.075, grow: [1.0, 0.5], speed: [1.5, 3.5], dir: v3(0.0, -1.0, 0.0), spread: 25.0, fall: -2.0, r: 0.9, pop: 0.4, ..Dots::default() });
                self.smoke(c, 12, rgba(0.8, 0.93, 1.0, 0.4), 0.45);
            }
            "curse" => {
                self.runes(c, 1.75, DARK, 1.3);
                self.scar(Scar::Dark, c, 1.6, 1.6, 0.0, 0.25, 0.6, DARK, 0.0);
                self.dots(c + v3(0.0, 0.8, 0.0), Dots { n: 40, life: 0.8, col: [rgb(0.8, 0.5, 1.0), DARK], size: 0.1, speed: [0.1, 0.5], fall: 0.0, r: 2.0, pull: -9.0, swirl: 6.0, pop: 0.5, ..Dots::default() });
                self.smoke(c + v3(0.0, 0.4, 0.0), 16, rgba(0.05, 0.02, 0.09, 0.7), 0.42);
                self.helix(self.ground(c), 1.2, 2.6, -1.3, 3, DARK, 0.9);
            }
            "fury" => {
                self.cry(c, 2.0, FIRE, false);
                self.helix(self.ground(c), 1.15, 2.6, 1.6, 4, FIRE, 0.75);
                self.dots(self.ground(c) + v3(0.0, 0.1, 0.0), Dots { n: 40, life: 0.6, col: [rgb(1.0, 0.8, 0.35), rgb(1.0, 0.15, 0.05)], size: 0.2, grow: [1.0, 0.2], speed: [1.5, 3.8], spread: 8.0, fall: 1.0, r: 0.95, ring: true, pop: 0.35, ..Dots::default() });
                self.flash(c + v3(0.0, 1.6, 0.0), FIRE, 4.0, 5.0, 0.7);
            }
            "wind" => {
                let c2 = rgb(0.6, 1.0, 0.85);
                self.gust(c, c2);
                self.later(0.15, move |f| f.helix(f.ground(c), 1.6, 3.0, 1.6, 3, c2, 0.8));
                self.leaves(c + v3(0.0, 0.6, 0.0), 22, 1.4);
            }
            "wolfcall" => {
                self.runes(c, 1.9, rgb(0.6, 0.75, 1.0), 1.4);
                self.pillar(c, 1.2, 5.5, rgb(0.65, 0.78, 1.0), 0.95);
                self.smoke(c + v3(0.0, 0.5, 0.0), 26, rgba(0.72, 0.8, 0.92, 0.5), 0.55);
                self.cry(c, 2.6, rgb(0.6, 0.75, 1.0), false);
            }
            "hop" => {
                let blue = rgb(0.4, 0.55, 1.0);
                self.runes(c, 1.6, blue, 1.0);
                self.pillar(c, 0.9, 6.0, blue, 0.7);
                self.ring(c, 2.0, blue, 0.5);
                self.star(c + v3(0.0, 1.2, 0.0), blue, 2.4, 0.3);
                self.dots(c + v3(0.0, 1.0, 0.0), Dots { n: 40, life: 0.7, col: [rgb(0.85, 0.92, 1.0), blue], size: 0.09, speed: [0.5, 2.0], fall: 5.0, r: 0.8, swirl: 8.0, ..Dots::default() });
            }
            "icewall" => {
                self.scar(Scar::Frost, c, 1.5, 1.5, rnd() * TAU, 0.3, 0.6, ICE, 0.6);
                self.ring(c, 1.7, ICE, 0.45);
                self.smoke(c + v3(0.0, 0.3, 0.0), 12, rgba(0.82, 0.93, 1.0, 0.45), 0.42);
                self.dots(c + v3(0.0, 0.3, 0.0), Dots { look: Look::Chip, n: 16, life: 0.8, col: [rgb(0.8, 0.95, 1.0), ICE], size: 0.1, speed: [2.0, 5.0], spread: 50.0, fall: -10.0, r: 0.5, ..Dots::default() });
            }
            _ => self.boon(c, col, false),
        }
    }
    /// Брили виростають довкола загону й замикаються в коло.
    fn stones(&self, c: Vector3) {
        for i in 0..6 {
            let a = TAU * i as f32 / 6.0;
            let s = rr(0.2, 0.27);
            let mut n = merged(&[part(format!("nature/Rock_Medium_{}", 1 + i % 3), Transform3D::IDENTITY)], rgb(0.95, 0.78, 0.6));
            no_shadow(&mut n);
            self.root.clone().add_child(&n);
            let (at, mut o, w) = (self.ground(c), n.clone(), rr(0.0, 0.1));
            self.drive(&n, 1.25, false, move |k| {
                let up = ss(w, 0.3 + w, k);
                let q = a + k * 2.2;
                let r = 1.2 - 0.15 * ss(0.5, 0.75, k);
                let h = -0.6 + up * 1.75 - ss(0.8, 1.0, k) * 2.0;
                o.set_transform(xform(Basis::from_axis_angle(Vector3::UP, q).scaled(v3(s, s * 1.5, s)), at + v3(q.cos() * r, h, q.sin() * r)));
            });
        }
    }
    /// Сокіл світла: крила махають, позаду тягнеться золотий слід.
    pub fn bird(&self, a: Vector3, z: Vector3, t: f32) {
        let m = mat(rgb(1.0, 0.72, 0.25), 0.4, 0.0, 3.0);
        let mut n = node3();
        let mut body = mi(&prism(v3(0.2, 0.8, 0.14), &m));
        body.set_rotation(v3(-PI * 0.5, 0.0, 0.0));
        no_shadow(&mut body);
        n.add_child(&body);
        let mut wings = vec![];
        for s in [-1.0f32, 1.0] {
            let mut w = node3();
            let mut q = mi(&prism(v3(0.42, 0.95, 0.04), &m));
            q.set_transform(xform(Basis::from_euler(EulerOrder::YXZ, v3(PI * 0.5, 0.0, -s * PI * 0.5)), v3(s * 0.5, 0.0, 0.05)));
            no_shadow(&mut q);
            w.add_child(&q);
            n.add_child(&w);
            wings.push((w, s));
        }
        n.add_child(&lamp(SUN, 2.0, 4.0, Vector3::ZERO));
        n.set_position(a);
        self.root.clone().add_child(&n);
        self.tail(&n, SUN, 0.13, 34);
        let mut o = n.clone();
        let mut was = a;
        self.drive(&n, t, false, move |k| {
            let p = a.lerp(z, k) + v3(0.0, 2.6 * (k * PI).sin() * (1.0 - k * 0.5), 0.0);
            let d = p - was;
            let b = if d.length() > 0.01 && d.normalized().y.abs() < 0.98 { Basis::looking_at(d) } else { o.get_basis() };
            o.set_transform(xform(b, p));
            was = p;
            for (w, s) in &mut wings {
                w.set_rotation(v3(0.0, 0.0, *s * 0.75 * (k * 26.0).sin()));
            }
        });
        self.later(t, move |f| {
            f.star(z, SUN, 2.0, 0.3);
            f.sparks(z, 22, SUN, 6.0);
        });
    }
    /// Слід за рухомим вузлом; живе разом із ним.
    pub fn tail(&self, n: &Gd<Node3D>, col: Color, size: f32, count: i32) {
        let d = Dots { n: count, life: 0.4, col: [mix(col, Color::WHITE, 0.55), col], size, grow: [1.0, 0.1], speed: [0.0, 0.4], fall: 0.0, r: size * 0.4, ..Dots::default() };
        let mut x = self.emitter(&d, false);
        x.set_use_local_coordinates(false);
        n.clone().add_child(&x);
        x.set_emitting(true);
    }
}
/// Насиченіша барва: яскраве сяйво на екрані й так біліє.
fn vivid(c: Color) -> Color {
    rgba(c.r.powf(1.6), c.g.powf(1.6), c.b.powf(1.6), c.a)
}
pub fn mix(a: Color, b: Color, k: f32) -> Color {
    a.lerp(b, k as f64)
}
