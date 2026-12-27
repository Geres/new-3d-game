//! Вечір і ніч: вікна, що світяться й гаснуть, ліхтарі, іскри й дим із коминів.
use crate::art::Part;
use crate::g::{cfg, g, won};
use crate::terrain::{Land, on};
use crate::util::*;
use crate::world::World;
use godot::classes::*;
use godot::prelude::*;

/// Джерело тепла, яке поруч із героєм світить по-справжньому.
struct Source {
    p: Vector3,
    e: f32,
    r: f32,
    /// Вікно світиться за своїм розкладом, ліхтар — щоночі.
    pane: Option<Vector2>,
}
struct Bulb {
    light: Gd<OmniLight3D>,
    at: Option<usize>,
    k: f32,
}
pub struct Night {
    mat: Gd<ShaderMaterial>,
    iron: Gd<StandardMaterial3D>,
    dice: Gd<RandomNumberGenerator>,
    sources: Vec<Source>,
    bulbs: Vec<Bulb>,
    best: Vec<usize>,
    wait: f32,
    /// Місця перед дверима: сюди мешканці йдуть спати.
    pub doors: Vec<Vector3>,
    /// Багаття й вогнища: звідси чути тріск.
    pub fires: Vec<Vector3>,
}
impl Default for Night {
    fn default() -> Self {
        let mut iron = mat(Color::WHITE, 0.75, 0.1, 0.0);
        iron.set_flag(base_material_3d::Flags::ALBEDO_FROM_VERTEX_COLOR, true);
        iron.set_flag(base_material_3d::Flags::SRGB_VERTEX_COLOR, true);
        Night { mat: shader("night"), iron, dice: seeded(4_711), sources: vec![], bulbs: vec![], best: vec![], wait: 0.0, doors: vec![], fires: vec![] }
    }
}
/// Година для вечірніх справ: 0 полудень, 0.25 захід, 0.5 північ, 0.75 схід.
pub fn hour() -> f32 {
    (g().clock + 0.5) % 1.0
}
/// Той самий розклад вікон, що й у шейдері `night`.
fn pane_lit(h: Vector2, hour: f32, always: f32) -> f32 {
    if always > 0.0 {
        return if h.x <= always { 1.0 } else { 0.0 };
    }
    let on = 0.232 + h.y * 0.06;
    let off = if h.x > 0.92 { 0.79 } else { 0.36 + (h.x * 7.3).fract() * 0.2 };
    if (0.24..=0.94).contains(&h.x) && hour > on && hour < off { 1.0 } else { 0.0 }
}
const PANE: f32 = 0.0;
const WALL: f32 = 1.0;
const HALO: f32 = 2.0;
const SPARK: f32 = 3.0;
const SMOKE: f32 = 4.0;
const EMBER: f32 = 5.0;

/// Складає світні клаптики в одну сітку.
struct Glow {
    st: Gd<SurfaceTool>,
    lo: Vector3,
    hi: Vector3,
    n: usize,
}
impl Glow {
    fn new() -> Self {
        let mut st = SurfaceTool::new_gd();
        st.begin(mesh::PrimitiveType::TRIANGLES);
        Glow { st, lo: Vector3::ONE * 1e6, hi: Vector3::ONE * -1e6, n: 0 }
    }
    fn quad(&mut self, kind: f32, size: f32, c: Color, p: [Vector3; 4]) {
        for i in [0, 1, 2, 0, 2, 3] {
            self.st.set_color(c);
            self.st.set_uv([v2(0.0, 0.0), v2(1.0, 0.0), v2(1.0, 1.0), v2(0.0, 1.0)][i]);
            self.st.set_uv2(v2(kind, size));
            self.st.add_vertex(p[i]);
            self.lo = self.lo.coord_min(p[i]);
            self.hi = self.hi.coord_max(p[i]);
        }
        self.n += 1;
    }
    fn dot(&mut self, kind: f32, size: f32, c: Color, p: Vector3) {
        self.quad(kind, size, c, [p; 4]);
    }
    /// `grow` — наскільки шейдер виносить клаптики за межі сітки.
    fn done(mut self, m: &Gd<ShaderMaterial>, grow: Vector3) -> Option<Gd<MeshInstance3D>> {
        if self.n == 0 {
            return None;
        }
        self.st.set_material(m);
        let mut i = mi(&self.st.commit()?);
        no_shadow(&mut i);
        i.set_custom_aabb(Aabb::new(self.lo - v3(grow.x, 1.0, grow.z), self.hi - self.lo + v3(grow.x * 2.0, grow.y + 1.0, grow.z * 2.0)));
        i.set_visibility_range_end([130.0, 190.0, 260.0][cfg().look()]);
        Some(i)
    }
}
/// Коробка для ліхтарів і стовпів.
fn block(st: &mut Gd<SurfaceTool>, t: Transform3D, size: Vector3, c: Color) {
    let mut b = BoxMesh::new_gd();
    b.set_size(size);
    let a = b.surface_get_arrays(0);
    let v: PackedVector3Array = a.at(mesh::ArrayType::VERTEX.ord() as usize).to();
    let n: PackedVector3Array = a.at(mesh::ArrayType::NORMAL.ord() as usize).to();
    let x: PackedInt32Array = a.at(mesh::ArrayType::INDEX.ord() as usize).to();
    for i in x.as_slice() {
        st.set_color(c);
        st.set_normal((t.basis * n[*i as usize]).normalized());
        st.add_vertex(t * v[*i as usize]);
    }
}
const IRON: Color = Color::from_rgb(0.09, 0.09, 0.1);
const HORN: Color = Color::from_rgb(0.95, 0.72, 0.36);
/// Ліхтар: дашок, рогові шибки в залізних ребрах, денце. Висить на `t`.
fn lantern(st: &mut Gd<SurfaceTool>, t: Transform3D) {
    for (p, s, c) in [
        (v3(0.0, -0.17, 0.0), v3(0.15, 0.22, 0.15), HORN),
        (v3(0.0, -0.03, 0.0), v3(0.25, 0.04, 0.25), IRON),
        (v3(0.0, 0.02, 0.0), v3(0.13, 0.07, 0.13), IRON),
        (v3(0.0, -0.3, 0.0), v3(0.22, 0.04, 0.22), IRON),
        (v3(0.0, 0.1, 0.0), v3(0.02, 0.12, 0.02), IRON),
    ] {
        block(st, t * mv(p.x, p.y, p.z), s, c);
    }
    for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        block(st, t * mv(a * 0.085, -0.17, b * 0.085), v3(0.022, 0.24, 0.022), IRON);
    }
}

impl World {
    /// Чи Сутінь досі під прокляттям: там вечір ніколи не минає.
    fn gloom(&self) -> bool {
        self.land == Land::City && !won("c_lady")
    }
    fn warm(&mut self, p: Vector3, e: f32, r: f32, pane: Option<Vector2>) {
        // перебудована хата світить з того самого місця
        self.night.sources.retain(|s| s.p.distance_squared_to(p) > 0.09);
        self.night.sources.push(Source { p, e, r, pane });
        self.night.best.clear();
        self.night.bulbs.iter_mut().for_each(|b| b.at = None);
    }
    fn chance(&mut self) -> f32 {
        self.night.dice.randf()
    }
    fn hue(&mut self) -> Color {
        rgb(self.chance(), self.chance(), self.chance())
    }
    /// Шибки, дим і ліхтар біля дверей для хати, складеної з частин `l`.
    pub fn hearthside(&mut self, house: &mut Gd<MeshInstance3D>, l: &[Part], empty: bool) {
        if empty {
            return;
        }
        let at = house.get_transform();
        let q = cfg().look();
        let mut m = Glow::new();
        // у Сутіні зрідка хтось ще палить свічку, а димарі давно холодні
        let gloom = self.gloom();
        let lived = !gloom || self.chance() < 0.7;
        for (name, t) in l {
            let glass = match name.as_str() {
                "village/Window_Wide_Flat1" => Some((-0.5, 0.5, 1.1, 2.35, 0.012)),
                "village/Door_1_Flat" => Some((0.17, 0.86, 1.32, 1.76, 0.036)),
                _ => None,
            };
            if let Some((x0, x1, y0, y1, z)) = glass {
                if !lived {
                    continue;
                }
                let c = self.hue();
                let e = |a: f32, b: f32, z: f32| *t * v3(a, b, z);
                m.quad(PANE, 0.0, c, [e(x0, y1, z), e(x1, y1, z), e(x1, y0, z), e(x0, y0, z)]);
                let (cx, cy) = ((x0 + x1) * 0.5, (y0 + y1) * 0.5);
                let (w, h) = ((x1 - x0) * 1.45, (y1 - y0) * 1.25);
                m.quad(WALL, 0.0, c, [e(cx - w, cy + h, 0.13), e(cx + w, cy + h, 0.13), e(cx + w, cy - h, 0.13), e(cx - w, cy - h, 0.13)]);
                if t.origin.y < 1.0 && name.ends_with("Flat1") {
                    self.warm(at * e(0.0, 1.35, 1.15), 0.9, 5.5, Some(v2(c.r, c.g)));
                }
            }
            if name == "village/Door_1_Flat" {
                // двері зсунуто на пів метра від середини стіни
                self.night.doors.push(at * (*t * v3(0.51, 0.0, 1.25)));
                if lived && self.chance() < 0.7 {
                    let p = *t * v3(1.42, 2.12, 0.27);
                    let mut st = SurfaceTool::new_gd();
                    st.begin(mesh::PrimitiveType::TRIANGLES);
                    block(&mut st, *t * mv(1.42, 2.25, 0.14), v3(0.035, 0.035, 0.32), IRON);
                    lantern(&mut st, xform(t.basis, p));
                    st.set_material(&self.night.iron);
                    let mut b = mi(&st.commit().unwrap());
                    no_shadow(&mut b);
                    b.set_visibility_range_end(38.0);
                    house.add_child(&b);
                    let c = self.hue();
                    m.dot(HALO, 0.85, c, p - v3(0.0, 0.17, 0.0));
                    self.warm(at * (p + t.basis * v3(0.0, -0.1, 0.35)), 1.5, 7.0, None);
                }
            }
            if name == "village/Prop_Chimney" && !gloom && self.chance() < 0.75 {
                let n = [5, 8, 11][q as usize];
                let (thick, off) = (0.7 + self.chance() * 0.5, self.chance());
                for i in 0..n {
                    let c = rgb((i as f32 / n as f32 + off).fract(), self.chance(), self.chance());
                    m.dot(SMOKE, thick, c, *t * v3(0.0, 3.1, 0.0));
                }
            }
        }
        if let Some(i) = m.done(&self.night.mat, v3(5.5, 7.0, 5.5)) {
            house.add_child(&i);
        }
    }
    /// Іскри й заграва багаття.
    pub fn sparks(&mut self, p: Vector3, s: f32) {
        self.night.fires.push(p);
        let mut m = Glow::new();
        let c = self.hue();
        m.dot(EMBER, 1.7 * s + 0.7, c, v3(0.0, 0.5 * s, 0.0));
        for _ in 0..[5, 9, 14][cfg().look()] {
            let c = self.hue();
            m.dot(SPARK, 0.6 + 0.6 * s, c, v3(0.0, 0.25, 0.0));
        }
        if let Some(mut i) = m.done(&self.night.mat, v3(2.5, 4.5, 2.5)) {
            i.set_position(p);
            i.set_visibility_range_end(110.0);
            self.add(&i);
        }
    }
    /// М'який ореол довкола вже поставленого ліхтаря.
    pub fn halo(&mut self, p: Vector3, size: f32) {
        let mut m = Glow::new();
        let c = self.hue();
        m.dot(HALO, size, c, Vector3::ZERO);
        if let Some(mut i) = m.done(&self.night.mat, v3(size, size, size)) {
            i.set_position(p);
            i.set_visibility_range_end(110.0);
            self.add(&i);
        }
    }
    /// Стовпи з ліхтарями: x, z і куди дивиться гак, у градусах. Зайняті місця пропускаємо.
    pub fn posts(&mut self, l: &[(f32, f32, f32)]) {
        let mut st = SurfaceTool::new_gd();
        st.begin(mesh::PrimitiveType::TRIANGLES);
        let mut m = Glow::new();
        let c0 = l.first().map_or(Vector3::ZERO, |q| on(q.0, q.1));
        let wood = rgb(0.25, 0.17, 0.1);
        for (x, z, ry) in l {
            if !self.vacant(*x, *z, 0.7) {
                continue;
            }
            let t = xform(turn(*ry), on(*x, *z) - c0);
            block(&mut st, t * mv(0.0, 1.3, 0.0), v3(0.13, 2.9, 0.13), wood);
            block(&mut st, t * mv(0.0, 0.12, 0.0), v3(0.26, 0.4, 0.26), wood * 0.8);
            block(&mut st, t * mv(0.0, 2.62, 0.27), v3(0.08, 0.08, 0.75), wood);
            block(&mut st, t * xform(Basis::from_axis_angle(Vector3::RIGHT, -0.8), v3(0.0, 2.38, 0.2)), v3(0.06, 0.06, 0.52), wood);
            let p = t * v3(0.0, 2.42, 0.56);
            lantern(&mut st, xform(t.basis, p));
            let c = self.hue();
            m.dot(HALO, 1.15, c, p - v3(0.0, 0.17, 0.0));
            self.warm(c0 + p - v3(0.0, 0.2, 0.0), 2.1, 9.5, None);
            self.solid(*x, *z, 0.16, 3.0);
        }
        let Some(mut i) = m.done(&self.night.mat, v3(1.5, 1.5, 1.5)) else { return };
        i.set_position(c0);
        self.add(&i);
        st.set_material(&self.night.iron);
        let mut b = mi_at(&st.commit().unwrap(), c0);
        b.set_visibility_range_end(110.0);
        self.add(&b);
    }
    /// Кілька стовпів довкола майдану там, де не заважають дорозі.
    pub fn plaza(&mut self, c: Vector3, r: f32, n: usize) {
        let mut l: Vec<(f32, f32, f32)> = vec![];
        for _ in 0..200 {
            if l.len() >= n {
                break;
            }
            let (a, d) = (self.chance() * TAU, r * (0.4 + self.chance() * 0.55));
            let (x, z) = (c.x + a.sin() * d, c.z + a.cos() * d);
            let road = self.t.road(x, z);
            if (1.9..7.0).contains(&road) && on(x, z).y > 0.45 && self.t.normal(x, z).y > 0.9 && self.vacant(x, z, 1.3) && l.iter().all(|q| dist2(q.0, q.1, x, z) > r * 0.75) {
                l.push((x, z, a.to_degrees() + 180.0));
            }
        }
        self.posts(&l);
    }
    fn vacant(&self, x: f32, z: f32, gap: f32) -> bool {
        self.blockers.iter().all(|q| dist2(q[0], q[1], x, z) > q[2] + gap) && self.uses.iter().all(|u| dist2(u.pos.x, u.pos.z, x, z) > 2.2)
    }
    /// Щокадру: година для шибок і кілька справжніх ламп біля героя.
    pub fn nightfall(&mut self, dt: f32, p: Vector3) {
        if self.land == Land::Crypt {
            return;
        }
        let gloom = self.gloom();
        let dark = if self.land == Land::City && !gloom { 0.12 } else { self.dark() };
        let always = if self.land == Land::City { if gloom { 0.4 } else { 0.0001 } } else { 0.0 };
        let h = hour();
        let haze = self.env.get_fog_density();
        let m = &mut self.night.mat;
        m.set_shader_parameter("hour", &h.to_variant());
        m.set_shader_parameter("dark", &dark.to_variant());
        m.set_shader_parameter("always", &always.to_variant());
        m.set_shader_parameter("haze", &haze.to_variant());
        let n = [2, 4, 6][cfg().look()];
        while self.night.bulbs.len() < n {
            let mut l = lamp(rgb(1.0, 0.68, 0.34), 0.0, 6.0, p);
            l.set_visible(false);
            self.add(&l);
            self.night.bulbs.push(Bulb { light: l, at: None, k: 0.0 });
        }
        let s = &mut self.night;
        s.wait -= dt;
        if s.wait <= 0.0 || s.best.is_empty() {
            s.wait = 0.4;
            let mut l: Vec<(f32, usize)> = if dark < 0.05 {
                vec![]
            } else {
                s.sources.iter().enumerate().map(|(i, q)| (q.p.distance_to(p), i)).filter(|q| q.0 < 34.0 && s.sources[q.1].pane.is_none_or(|x| pane_lit(x, h, always) > 0.0)).collect()
            };
            l.sort_by(|a, b| a.0.total_cmp(&b.0));
            s.best = l.into_iter().take(n).map(|q| q.1).collect();
        }
        let mut free: Vec<usize> = s.best.iter().copied().filter(|i| s.bulbs.iter().all(|b| b.at != Some(*i))).collect();
        for (j, b) in s.bulbs.iter_mut().enumerate() {
            let keep = j < n && b.at.is_some_and(|i| s.best.contains(&i));
            b.k = if keep { (b.k + dt * 1.6).min(1.0) } else { (b.k - dt * 2.2).max(0.0) };
            if !keep && b.k <= 0.0 {
                b.at = if j < n { free.pop() } else { None };
                if let Some(i) = b.at {
                    b.light.set_position(s.sources[i].p);
                    b.light.set_param(light_3d::Param::RANGE, s.sources[i].r);
                }
            }
            let e = b.at.map_or(0.0, |i| {
                let q = &s.sources[i];
                q.e * b.k * dark * ss(34.0, 22.0, q.p.distance_to(p)) * (0.95 + 0.05 * (p.x + h * 90_000.0 + i as f32 * 3.0).sin())
            });
            b.light.set_visible(e > 0.01);
            b.light.set_param(light_3d::Param::ENERGY, e);
        }
    }
}
