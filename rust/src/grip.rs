//! Хватка: як люди тримають зброю. Пози й удари будуються з положення зброї, а руки й ноги дотягуються до неї самі.
use crate::art::{find, lib};
use crate::db::Look;
use crate::util::*;
use godot::classes::animation::{LoopMode, TrackType};
use godot::classes::*;
use godot::prelude::*;

/// Місце руків'я в кисті та поворот зброї відносно кисті.
const PALM: Vector3 = Vector3::new(0.0, 0.09, 0.02);

/// Чим озброєна людина: від цього залежать стійка й удар.
pub fn kind(d: &Look) -> Option<&'static str> {
    let r = d.right.as_ref().map(|h| h.model);
    let l = d.left.as_ref().map(|h| h.model);
    let shield = l.is_some_and(|m| m.starts_with("Shield"));
    let k = match r.as_ref().map(|m| m.s()) {
        Some("@spear") if shield => "guard",
        Some("@spear") => "spear",
        Some("@halberd" | "@scythe") => "pole",
        Some("@staff") => "staff",
        Some("@crossbow") => "cross",
        Some("@torch") => "torch",
        Some("@sling") => return None,
        Some(m) if m.contains("Axe_Double") || m.contains("Hammer_Double") => if shield { "one" } else { "heavy" },
        Some(_) if shield => return None,
        Some(_) if l.is_some() => "two",
        Some(_) => "one",
        None if l.is_some_and(|m| m == "@bow") => "bow",
        None => return None,
    };
    Some(k)
}

#[derive(Clone)]
struct Body {
    q: Vec<Quaternion>,
    pelvis: Vector3,
}
struct Rig {
    sk: Gd<Skeleton3D>,
    par: Vec<i32>,
    rest: Vec<Transform3D>,
    hip: usize,
}
impl Rig {
    fn new(sk: &Gd<Skeleton3D>) -> Rig {
        let n = sk.get_bone_count();
        Rig { sk: sk.clone(), par: (0..n).map(|i| sk.get_bone_parent(i)).collect(), rest: (0..n).map(|i| sk.get_bone_rest(i)).collect(), hip: sk.find_bone("pelvis") as usize }
    }
    fn b(&self, n: &str) -> usize {
        let i = self.sk.find_bone(n);
        assert!(i >= 0, "немає кістки {n}");
        i as usize
    }
    fn still(&self) -> Body {
        Body { q: self.rest.iter().map(|t| t.basis.orthonormalized().get_quaternion()).collect(), pelvis: self.rest[self.hip].origin }
    }
    /// Постава готового руху в мить `t`.
    fn at(&self, a: &Gd<Animation>, t: f64) -> Body {
        let mut b = self.still();
        for k in 0..a.get_track_count() {
            let i = self.sk.find_bone(&a.track_get_path(k).get_concatenated_subnames().to_string());
            if i < 0 {
                continue;
            }
            match a.track_get_type(k) {
                TrackType::ROTATION_3D => b.q[i as usize] = a.rotation_track_interpolate(k, t),
                TrackType::POSITION_3D => b.pelvis = a.position_track_interpolate(k, t),
                _ => {}
            }
        }
        b
    }
    fn globals(&self, b: &Body) -> Vec<Transform3D> {
        let mut g: Vec<Transform3D> = Vec::with_capacity(self.par.len());
        for i in 0..self.par.len() {
            let o = if i == self.hip { b.pelvis } else { self.rest[i].origin };
            let t = Transform3D::new(Basis::from_quaternion(b.q[i]), o);
            g.push(if self.par[i] < 0 { t } else { g[self.par[i] as usize] * t });
        }
        g
    }
    fn turn(&self, b: &mut Body, i: usize, to: Basis) {
        let g = self.globals(b);
        let up = if self.par[i] < 0 { Basis::IDENTITY } else { g[self.par[i] as usize].basis.orthonormalized() };
        b.q[i] = (up.inverse() * to).orthonormalized().get_quaternion();
    }
    fn spin(&self, b: &mut Body, n: &str, axis: Vector3, a: f32) {
        let i = self.b(n);
        let g = self.globals(b)[i].basis.orthonormalized();
        self.turn(b, i, Basis::from_axis_angle(axis, a) * g);
    }
    /// Дві кістки дотягуються до точки; `hint` — куди дивиться лікоть чи коліно.
    fn reach(&self, b: &mut Body, up: usize, lo: usize, end: usize, to: Vector3, hint: Vector3) {
        let g = self.globals(b);
        let a = g[up].origin;
        let (l1, l2) = (self.rest[lo].origin.length(), self.rest[end].origin.length());
        let d = (to - a).length().clamp((l1 - l2).abs() + 0.01, l1 + l2 - 0.004);
        let dir = (to - a).normalized_or_zero();
        let x = (l1 * l1 - l2 * l2 + d * d) / (2.0 * d);
        let h = (l1 * l1 - x * x).max(0.0).sqrt();
        let side = (hint - dir * hint.dot(dir)).normalized_or_zero();
        let elbow = a + dir * x + side * h;
        for (i, next, p) in [(up, lo, elbow), (lo, end, a + dir * d)] {
            let g = self.globals(b);
            let from = (g[next].origin - g[i].origin).normalized_or_zero();
            let want = (p - g[i].origin).normalized_or_zero();
            let ax = from.cross(want);
            if ax.length() > 1e-5 {
                self.turn(b, i, Basis::from_axis_angle(ax.normalized_or_zero(), from.dot(want).clamp(-1.0, 1.0).acos()) * g[i].basis.orthonormalized());
            }
        }
    }
    /// Рука бере зброю: руків'я в точці `at`, зброя дивиться вздовж `dir`, лезо — до `edge` (нуль — як зручно).
    fn grab(&self, b: &mut Body, s: &str, at: Vector3, dir: Vector3, edge: Vector3, held: Basis) {
        let (cl, up, lo, hd) = (self.b(&format!("clavicle_{s}")), self.b(&format!("upperarm_{s}")), self.b(&format!("lowerarm_{s}")), self.b(&format!("hand_{s}")));
        let _ = cl;
        let out = if s == "r" { -1.0 } else { 1.0 };
        let sh = self.globals(b)[up].origin;
        let hint = v3(0.55 * out, -1.0, -0.45);
        let mid = sh + (at - sh) * 0.45 + hint.normalized_or_zero() * 0.17;
        let fore = (at - mid).normalized_or_zero();
        let y = dir.normalized_or_zero();
        let any = if y.x.abs() < 0.8 { Vector3::RIGHT } else { Vector3::BACK };
        let z0 = (any - y * any.dot(y)).normalized_or_zero();
        let mk = |z: Vector3| Basis::from_cols(y.cross(z), y, z) * held.inverse();
        let hand = if edge != Vector3::ZERO {
            mk((edge - y * edge.dot(y)).normalized_or_zero())
        } else {
            // кисть продовжує передпліччя, долоня дивиться досередини
            let inward = v3(-out, 0.0, 0.15);
            (0..48).map(|k| mk(z0.rotated(y, TAU * k as f32 / 48.0))).max_by(|p, q| {
                let w = |m: &Basis| m.col_b().dot(fore) + 0.25 * m.col_a().dot(inward) * out;
                w(p).total_cmp(&w(q))
            }).unwrap()
        };
        self.reach(b, up, lo, hd, at - hand * PALM, hint);
        // скрут кисті ділимо з передпліччям, щоб зап'ясток не перекручувався
        let g = self.globals(b);
        let ax = (g[hd].origin - g[lo].origin).normalized_or_zero();
        let have = g[hd].basis.orthonormalized();
        let flat = |v: Vector3| (v - ax * v.dot(ax)).normalized_or_zero();
        let (p, q) = (flat(have.col_c()), flat(hand.col_c()));
        let tw = p.cross(q).dot(ax).atan2(p.dot(q));
        self.turn(b, lo, Basis::from_axis_angle(ax, tw * 0.55) * g[lo].basis.orthonormalized());
        self.turn(b, hd, hand);
    }
    /// Стискає кулак.
    fn fist(&self, b: &mut Body, s: &str, like: &Body) {
        for f in ["index", "middle", "ring", "pinky", "thumb"] {
            for k in 1..4 {
                let (i, r) = (self.b(&format!("{f}_0{k}_{s}")), self.b(&format!("{f}_0{k}_r")));
                let d = self.rest[r].basis.orthonormalized().get_quaternion().inverse() * like.q[r];
                b.q[i] = self.rest[i].basis.orthonormalized().get_quaternion() * d;
            }
        }
    }
}

/// Рука в мить руху: зсув руків'я від грудей, напрям зброї, лезо.
#[derive(Clone, Copy)]
struct Arm(Vector3, Vector3, Vector3);
#[derive(Clone, Copy)]
struct Key {
    t: f32,
    r: Option<Arm>,
    l: Option<Arm>,
    /// Нахил, поворот грудей, крок уперед, присідання.
    body: [f32; 4],
}
fn key(t: f32, r: Option<Arm>, l: Option<Arm>, body: [f32; 4]) -> Key {
    Key { t, r, l, body }
}
fn mix(a: Option<Arm>, b: Option<Arm>, k: f32) -> Option<Arm> {
    let (a, b) = (a?, b?);
    let dir = |p: Vector3, q: Vector3| {
        let (p, q) = (p.normalized_or_zero(), q.normalized_or_zero());
        let ax = p.cross(q);
        if ax.length() < 1e-4 { q } else { p.rotated(ax.normalized_or_zero(), p.dot(q).clamp(-1.0, 1.0).acos() * k) }
    };
    Some(Arm(a.0.lerp(b.0, k), dir(a.1, b.1), a.2.lerp(b.2, k)))
}
const O: Vector3 = Vector3::ZERO;
const FW: Vector3 = Vector3::new(0.0, 0.0, 1.0);
/// Ліва рука тримається за те саме древко на відстані `k` від правої.
fn on(a: Arm, k: f32) -> Option<Arm> {
    Some(Arm(a.0 + a.1.normalized_or_zero() * k, a.1, O))
}

/// Спокійна стійка: права й ліва рука. `move_` — на ходу.
fn stance(k: &str, move_: bool) -> (Option<Arm>, Option<Arm>) {
    let up = if move_ { 0.12 } else { 0.0 };
    let tilt = if move_ { 0.28 } else { 0.03 };
    match k {
        "spear" | "guard" | "staff" => (Some(Arm(v3(-0.36, -0.14 + up, 0.2), v3(-0.02, 1.0, tilt), O)), None),
        "pole" => (Some(Arm(v3(-0.36, -0.14 + up, 0.2), v3(-0.02, 1.0, tilt), FW)), None),
        "heavy" => {
            let a = Arm(v3(-0.2, -0.17, 0.24), v3(-0.16, 0.74, -0.62), O);
            (Some(a), on(a, -0.13).map(|q| Arm(q.0 + v3(0.02, 0.0, 0.0), q.1, O)))
        }
        "cross" => {
            let a = Arm(v3(-0.2, -0.3, 0.2), v3(0.5, 0.28, 0.8), v3(-0.2, 1.0, -0.2));
            (Some(a), on(a, 0.32).map(|q| Arm(q.0 - v3(0.0, 0.03, 0.0), q.1, O)))
        }
        "torch" => (Some(Arm(v3(-0.42, 0.02, 0.32), v3(-0.05, 1.0, 0.12), O)), None),
        "bow" => (None, Some(Arm(v3(0.36, -0.36, 0.16), v3(0.22, 0.9, 0.35), v3(0.35, -0.3, 1.0)))),
        "two" => (Some(Arm(v3(-0.33, -0.28, 0.27), v3(0.25, 0.7, 0.7), O)), Some(Arm(v3(0.33, -0.28, 0.27), v3(-0.25, 0.7, 0.7), O))),
        _ => (Some(Arm(v3(-0.35, -0.3, 0.27), v3(0.12, 0.8, 0.6), O)), None),
    }
}
/// Удар або постріл: ключі руху й тривалість.
fn action(k: &str) -> (f32, Vec<Key>) {
    let (r, l) = stance(k, false);
    let z = [0.0; 4];
    match k {
        "spear" | "guard" => {
            let two = k == "spear";
            let a = Arm(v3(-0.3, -0.12, -0.12), v3(0.14, 0.06, 1.0), O);
            let c = Arm(v3(-0.1, -0.02, 0.48), v3(0.06, -0.04, 1.0), O);
            let h = |q: Arm, d: f32| if two { on(q, d) } else { None };
            (1.2, vec![key(0.0, r, h(r.unwrap(), -0.25), z), key(0.36, Some(a), h(a, 0.5), [-0.08, 0.5, -0.06, 0.05]), key(0.6, Some(c), h(c, 0.2), [0.26, -0.45, 0.3, 0.16]), key(0.74, Some(c), h(c, 0.2), [0.26, -0.45, 0.3, 0.16]), key(1.2, r, h(r.unwrap(), -0.25), z)])
        }
        "pole" | "staff" | "heavy" => {
            let gap = if k == "heavy" { -0.14 } else { -0.4 };
            let a = Arm(v3(-0.16, 0.38, 0.0), v3(-0.25, 0.66, -0.7), v3(0.0, 0.7, 0.66));
            let m = Arm(v3(-0.1, 0.34, 0.36), v3(-0.05, 0.8, 0.6), v3(0.0, -0.6, 0.8));
            let c = Arm(v3(-0.04, -0.3, 0.5), v3(0.04, -0.28, 1.0), v3(0.0, -1.0, -0.28));
            let l0 = if k == "heavy" { l } else { on(r.unwrap(), -0.3) };
            (1.25, vec![key(0.0, r, l0, z), key(0.38, Some(a), on(a, gap), [-0.16, 0.25, -0.05, 0.0]), key(0.52, Some(m), on(m, gap), [0.05, 0.0, 0.16, 0.06]), key(0.62, Some(c), on(c, gap), [0.42, -0.15, 0.28, 0.18]), key(0.78, Some(c), on(c, gap), [0.42, -0.15, 0.28, 0.18]), key(1.25, r, l0, z)])
        }
        "bow" => {
            let bow = Arm(v3(0.16, 0.13, 0.62), v3(0.1, 1.0, 0.0), FW);
            let pull = |x: f32, zz: f32| Some(Arm(v3(x, 0.13, zz), v3(0.1, 1.0, 0.0), O));
            let t = [0.02, -0.75, 0.08, 0.02];
            (1.3, vec![key(0.0, Some(Arm(v3(-0.34, -0.42, 0.1), v3(0.0, 0.2, 1.0), O)), l, z), key(0.26, pull(0.12, 0.44), Some(bow), t), key(0.5, pull(-0.13, 0.07), Some(bow), t), key(0.64, pull(-0.15, 0.05), Some(bow), t), key(0.7, pull(-0.36, -0.08), Some(bow), t), key(0.9, pull(-0.36, -0.08), Some(bow), t), key(1.3, Some(Arm(v3(-0.34, -0.42, 0.1), v3(0.0, 0.2, 1.0), O)), l, z)])
        }
        _ => {
            let up = v3(0.0, 1.0, 0.0);
            let a = Arm(v3(-0.13, -0.02, 0.17), v3(0.06, 0.0, 1.0), up);
            let c = Arm(v3(-0.14, 0.03, 0.09), v3(0.06, 0.14, 1.0), up);
            let h = |q: Arm| on(q, 0.32).map(|q| Arm(q.0 - v3(0.0, 0.03, 0.0), q.1, O));
            let t = [0.06, -0.35, 0.08, 0.03];
            (1.3, vec![key(0.0, r, l, z), key(0.34, Some(a), h(a), t), key(0.62, Some(a), h(a), t), key(0.68, Some(c), h(c), [-0.04, -0.35, 0.08, 0.03]), key(0.86, Some(a), h(a), t), key(1.3, r, l, z)])
        }
    }
}

fn held(h: &Option<crate::db::Held>) -> Basis {
    let r = h.as_ref().map_or(v3(90.0, 0.0, 0.0), |h| h.rot);
    Basis::from_euler(EulerOrder::YXZ, v3(rad(r.x), rad(r.y), rad(r.z)))
}
struct Take<'a> {
    rig: &'a Rig,
    d: &'a Look,
    like: Body,
}
impl Take<'_> {
    fn arms(&self, b: &mut Body, r: Option<Arm>, l: Option<Arm>) {
        let chest = self.rig.globals(b)[self.rig.b("spine_03")].origin;
        for (s, a, h) in [("r", r, &self.d.right), ("l", l, &self.d.left)] {
            if let Some(Arm(o, dir, edge)) = a {
                let mut dir = dir;
                if h.is_none() && s == "l" && dir.z.abs() > 0.5 {
                    // друга рука береться за древко з іншого боку
                    dir = dir * 1.0;
                }
                self.rig.grab(b, s, chest + o, dir, edge, held(h));
                self.rig.fist(b, s, &self.like);
            }
        }
    }
}
/// Рух для цієї хватки: створює його, якщо такого ще немає. `None` — лишається звичайний.
pub fn name(k: &str, sk: &Gd<Skeleton3D>, d: &Look, nm: &str) -> Option<String> {
    let hit = nm.starts_with("Sword_") && nm != "Sword_Idle" || nm.starts_with("Punch_") || nm == "OverhandThrow";
    if nm.starts_with("Death") || nm.starts_with("Ride") || nm.starts_with("Sitting") || nm.starts_with("Zombie") || nm.starts_with("Fixing") {
        return None;
    }
    if hit && (matches!(k, "one" | "two" | "torch") || (k == "bow" && nm != "OverhandThrow")) {
        return None;
    }
    let sex = if d.body.is_some_and(|b| b.starts_with("Male")) { "m" } else { "f" };
    let full = format!("{}@{k}{sex}", if hit { "Hit" } else { nm });
    let mut l = lib();
    if l.has_animation(&full) {
        return Some(full);
    }
    let base = l.get_animation(if hit { if k == "guard" { "Idle_Shield" } else { "Idle" } } else { nm })?;
    let rig = Rig::new(sk);
    let like = rig.at(&l.get_animation("Sword_Idle")?, 0.1);
    let take = Take { rig: &rig, d, like };
    let mut frames: Vec<(f64, Body)> = vec![];
    let len;
    if hit {
        let (n, keys) = action(k);
        len = n;
        let foot = |s: &str| rig.b(&format!("foot_{s}"));
        let b0 = rig.at(&base, 0.0);
        let g0 = rig.globals(&b0);
        for f in 0..=(n * 30.0) as i32 {
            let t = (f as f32 / 30.0).min(n);
            let i = keys.iter().rposition(|q| q.t <= t).unwrap_or(0).min(keys.len() - 2);
            let (p, q) = (&keys[i], &keys[i + 1]);
            let u = ((t - p.t) / (q.t - p.t)).clamp(0.0, 1.0);
            // удар розганяється, решта рухів м'які
            let e = if (q.t - p.t) < 0.26 && q.body[0] > p.body[0] { u * u } else { u * u * (3.0 - 2.0 * u) };
            let bd: Vec<f32> = (0..4).map(|j| lerp(p.body[j], q.body[j], e)).collect();
            let mut b = b0.clone();
            b.pelvis += v3(0.0, -bd[3], bd[2] * 0.55);
            rig.spin(&mut b, "spine_01", Vector3::UP, bd[1] * 0.4);
            rig.spin(&mut b, "spine_02", Vector3::UP, bd[1] * 0.6);
            rig.spin(&mut b, "spine_01", Vector3::RIGHT, bd[0] * 0.6);
            rig.spin(&mut b, "spine_02", Vector3::RIGHT, bd[0] * 0.4);
            rig.spin(&mut b, "neck_01", Vector3::RIGHT, -bd[0] * 0.6);
            rig.spin(&mut b, "neck_01", Vector3::UP, -bd[1] * 0.85);
            for (s, dz) in [("l", bd[2].max(0.0)), ("r", -bd[2].max(0.0) * 0.35)] {
                let o = g0[foot(s)];
                let lift = if s == "l" { (bd[2] * (0.3 - bd[2]).max(0.0) * 5.0).max(0.0) } else { 0.0 };
                rig.reach(&mut b, rig.b(&format!("thigh_{s}")), rig.b(&format!("calf_{s}")), foot(s), o.origin + v3(0.0, lift, dz), v3(if s == "l" { 0.12 } else { -0.12 }, 0.1, 1.0));
                rig.turn(&mut b, foot(s), o.basis.orthonormalized());
            }
            take.arms(&mut b, mix(p.r, q.r, e), mix(p.l, q.l, e));
            frames.push((t as f64, b));
        }
    } else {
        len = base.get_length();
        let moving = nm.contains("Walk") || nm.contains("Jog") || nm.contains("Sprint") || nm.contains("Run");
        let (r, l) = stance(k, moving);
        let cast = nm.starts_with("Spell_");
        let n = ((len * 24.0) as i32).max(1);
        for f in 0..=n {
            let t = len as f64 * f as f64 / n as f64;
            let mut b = rig.at(&base, t);
            take.arms(&mut b, r, if cast { None } else { l });
            frames.push((t, b));
        }
    }
    let mut a = Animation::new_gd();
    a.set_length(len);
    a.set_loop_mode(if hit { LoopMode::NONE } else { base.get_loop_mode() });
    for i in 0..rig.par.len() {
        let t = a.add_track(TrackType::ROTATION_3D);
        a.track_set_path(t, &format!("Skeleton3D:{}", sk.get_bone_name(i as i32)));
        let mut last = Quaternion::default();
        let still = frames.iter().all(|f| f.1.q[i].dot(frames[0].1.q[i]).abs() > 0.99999);
        for (at, b) in if still { &frames[..1] } else { &frames[..] } {
            let mut q = b.q[i];
            if q.dot(last) < 0.0 {
                q = Quaternion::new(-q.x, -q.y, -q.z, -q.w);
            }
            last = q;
            a.rotation_track_insert_key(t, *at, q);
        }
    }
    let t = a.add_track(TrackType::POSITION_3D);
    a.track_set_path(t, "Skeleton3D:pelvis");
    for (at, b) in &frames {
        a.position_track_insert_key(t, *at, b.pelvis);
    }
    let _ = l.add_animation(&full, &a);
    Some(full)
}
/// Скелет людини.
pub fn bones(n: &Gd<Node3D>) -> Option<Gd<Skeleton3D>> {
    find::<Skeleton3D>(&n.clone().upcast())
}
