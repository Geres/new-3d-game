//! Хватка: як люди тримають зброю. Пози й удари будуються з положення зброї, а руки й ноги дотягуються до неї самі.
use crate::art::{find, lib};
use crate::db::Look;
use crate::util::*;
use godot::classes::animation::TrackType;
use godot::classes::*;
use godot::prelude::*;

/// Місце руків'я в кисті та поворот зброї відносно кисті.
pub const PALM: Vector3 = Vector3::new(0.0, 0.09, 0.02);

/// Чи це щит: із набору речей або виліплений.
pub fn shield(m: &str) -> bool {
    m.starts_with("Shield") || m.starts_with("+sh_")
}
/// Чим озброєна людина: від цього залежать стійка й удар.
pub fn kind(d: &Look) -> Option<&'static str> {
    let r = d.right.as_ref().map(|h| h.model);
    let l = d.left.as_ref().map(|h| h.model);
    let shield = l.is_some_and(|m| shield(m.s()));
    let k = match r.as_ref().map(|m| m.s()) {
        // виліплена зброя несе хватку в назві
        Some(m) if m.starts_with("+p_") => "pole",
        Some(m) if m.starts_with("+s_") => "staff",
        Some(m) if m.starts_with("+c_") => "cross",
        Some(m) if m.starts_with("+l_") => if shield { "guard" } else { "spear" },
        Some(m) if m.starts_with("+h_") => "heavy",
        Some("@spear") if shield => "guard",
        Some("@spear") => "spear",
        Some("@halberd" | "@scythe") => "pole",
        Some("@staff") => "staff",
        Some("@crossbow") => "cross",
        Some("@torch") => "torch",
        Some("@sling") => "sling",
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
pub struct Body {
    pub q: Vec<Quaternion>,
    pub pelvis: Vector3,
}
pub struct Rig {
    pub sk: Gd<Skeleton3D>,
    par: Vec<i32>,
    pub rest: Vec<Transform3D>,
    pub hip: usize,
    /// Осі кістки, до якої кріпиться таз: у ній «угору» дивиться не Y.
    pub base: Basis,
    /// Довжина рук проти людських: у низьких народів хватка ближче до грудей.
    pub arm: f32,
    /// Скрут передпліч у попередньому кадрі: рука не перескакує через пів оберту.
    twist: std::cell::Cell<[Option<f32>; 2]>,
}
impl Rig {
    pub fn new(sk: &Gd<Skeleton3D>) -> Rig {
        let n = sk.get_bone_count();
        let up = sk.get_bone_parent(sk.find_bone("pelvis"));
        let base = if up < 0 { Basis::IDENTITY } else { sk.get_bone_global_rest(up).basis.orthonormalized() };
        let len = |b: &str| sk.get_bone_rest(sk.find_bone(b).max(0)).origin.length();
        Rig { arm: (len("lowerarm_r") + len("hand_r")) / 0.491, base, twist: Default::default(), sk: sk.clone(), par: (0..n).map(|i| sk.get_bone_parent(i)).collect(), rest: (0..n).map(|i| sk.get_bone_rest(i)).collect(), hip: sk.find_bone("pelvis") as usize }
    }
    pub fn b(&self, n: &str) -> usize {
        let i = self.sk.find_bone(n);
        assert!(i >= 0, "немає кістки {n}");
        i as usize
    }
    pub fn still(&self) -> Body {
        Body { q: self.rest.iter().map(|t| t.basis.orthonormalized().get_quaternion()).collect(), pelvis: self.rest[self.hip].origin }
    }
    /// Постава готового руху в мить `t`.
    pub fn at(&self, a: &Gd<Animation>, t: f64) -> Body {
        let mut b = self.still();
        for k in 0..a.get_track_count() {
            let i = self.sk.find_bone(&a.track_get_path(k).get_concatenated_subnames().to_string());
            if i < 0 {
                continue;
            }
            match a.track_get_type(k) {
                TrackType::ROTATION_3D => b.q[i as usize] = a.rotation_track_interpolate(k, t),
                // низькі й довгоногі народи мають власну висоту таза
                TrackType::POSITION_3D => b.pelvis = a.position_track_interpolate(k, t) * self.sk.get_motion_scale(),
                _ => {}
            }
        }
        b
    }
    pub fn globals(&self, b: &Body) -> Vec<Transform3D> {
        let mut g: Vec<Transform3D> = Vec::with_capacity(self.par.len());
        for i in 0..self.par.len() {
            let o = if i == self.hip { b.pelvis } else { self.rest[i].origin };
            let t = Transform3D::new(Basis::from_quaternion(b.q[i]), o);
            g.push(if self.par[i] < 0 { t } else { g[self.par[i] as usize] * t });
        }
        g
    }
    pub fn turn(&self, b: &mut Body, i: usize, to: Basis) {
        let g = self.globals(b);
        let up = if self.par[i] < 0 { Basis::IDENTITY } else { g[self.par[i] as usize].basis.orthonormalized() };
        b.q[i] = (up.inverse() * to).orthonormalized().get_quaternion();
    }
    pub fn spin(&self, b: &mut Body, n: &str, axis: Vector3, a: f32) {
        let i = self.b(n);
        let g = self.globals(b)[i].basis.orthonormalized();
        self.turn(b, i, Basis::from_axis_angle(axis, a) * g);
    }
    /// Дві кістки дотягуються до точки; `hint` — куди дивиться лікоть чи коліно.
    pub fn reach(&self, b: &mut Body, up: usize, lo: usize, end: usize, to: Vector3, hint: Vector3) {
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
    /// Зсув таза у світі моделі.
    pub fn shift(&self, b: &mut Body, v: Vector3) {
        b.pelvis += self.base.inverse() * v;
    }
    /// Кисть, що тримає древко вздовж `dir` (туди дивиться великий палець), як зручно руці: продовжує передпліччя, долоня досередини.
    pub fn ease(&self, b: &Body, s: &str, at: Vector3, dir: Vector3, hint: Vector3) -> Basis {
        let out = if s == "r" { -1.0 } else { 1.0 };
        let sh = self.globals(b)[self.b(&format!("upperarm_{s}"))].origin;
        let mid = sh + (at - sh) * 0.45 + hint.normalized_or_zero() * 0.17;
        let fore = (at - mid).normalized_or_zero();
        let z = dir.normalized_or_zero();
        let any = if z.x.abs() < 0.8 { Vector3::RIGHT } else { Vector3::BACK };
        let y0 = (any - z * any.dot(z)).normalized_or_zero();
        let y1 = z.cross(y0);
        let inward = v3(-out, 0.0, 0.15) * 0.25 * out;
        // вага лінійна за синусом і косинусом кута, тож найкращий кут відомий одразу: рука не тремтить між кадрами
        let w = |y: Vector3| y.dot(fore) + y.cross(z).dot(inward);
        let a = w(y1).atan2(w(y0));
        hand(z, y0 * a.cos() + y1 * a.sin())
    }
    /// Рука бере зброю: руків'я в точці `at`, кисть повернута як `hand`, лікоть дивиться до `hint`.
    pub fn grab(&self, b: &mut Body, s: &str, at: Vector3, hand: Basis, hint: Vector3) {
        let (cl, up, lo, hd) = (self.b(&format!("clavicle_{s}")), self.b(&format!("upperarm_{s}")), self.b(&format!("lowerarm_{s}")), self.b(&format!("hand_{s}")));
        let to = at - hand * PALM;
        // плече йде слідом за рукою, коли та тягнеться далеко чи високо
        let g = self.globals(b);
        let (from, far) = ((g[up].origin - g[cl].origin).normalized_or_zero(), self.rest[lo].origin.length() + self.rest[hd].origin.length());
        let v = to - g[up].origin;
        let k = ((v.length() / far - 0.72) * 1.4).clamp(0.0, 0.42) + (v.normalized_or_zero().y - 0.2).max(0.0) * 0.3;
        let ax = from.cross(v.normalized_or_zero());
        if k > 0.01 && ax.length() > 1e-3 {
            self.turn(b, cl, Basis::from_axis_angle(ax.normalized_or_zero(), k * ax.length()) * g[cl].basis.orthonormalized());
        }
        self.reach(b, up, lo, hd, to, hint);
        // скрут кисті ділимо з передпліччям, щоб зап'ясток не перекручувався
        let g = self.globals(b);
        let ax = (g[hd].origin - g[lo].origin).normalized_or_zero();
        let have = g[hd].basis.orthonormalized();
        let flat = |v: Vector3| (v - ax * v.dot(ax)).normalized_or_zero();
        let (p, q) = (flat(have.col_c()), flat(hand.col_c()));
        let mut tw = p.cross(q).dot(ax).atan2(p.dot(q));
        let (mut was, i) = (self.twist.get(), (s == "l") as usize);
        if let Some(w) = was[i] {
            tw += ((w - tw) / TAU).round() * TAU;
        }
        was[i] = Some(tw);
        self.twist.set(was);
        self.turn(b, lo, Basis::from_axis_angle(ax, tw * 0.55) * g[lo].basis.orthonormalized());
        self.turn(b, hd, hand);
    }
    /// Стискає кулак.
    pub fn fist(&self, b: &mut Body, s: &str, like: &Body) {
        for f in ["index", "middle", "ring", "pinky", "thumb"] {
            for k in 1..4 {
                let (i, r) = (self.b(&format!("{f}_0{k}_{s}")), self.b(&format!("{f}_0{k}_r")));
                let d = self.rest[r].basis.orthonormalized().get_quaternion().inverse() * like.q[r];
                b.q[i] = self.rest[i].basis.orthonormalized().get_quaternion() * d;
            }
        }
    }
}

/// Кисть: великий палець уздовж `z`, кісточки пальців до `y`.
pub fn hand(z: Vector3, y: Vector3) -> Basis {
    let z = z.normalized_or_zero();
    let y = (y - z * y.dot(z)).normalized_or_zero();
    Basis::from_cols(y.cross(z), y, z)
}
/// Куди дивиться лікоть, коли рука вільна.
pub fn elbow(s: &str) -> Vector3 {
    v3(if s == "r" { -0.55 } else { 0.55 }, -1.0, -0.45)
}

/// Рука в спокої: зсув руків'я від грудей, напрям зброї, лезо (кісточки пальців).
#[derive(Clone, Copy)]
struct Arm(Vector3, Vector3, Vector3);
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
            let a = Arm(v3(-0.2, -0.3, 0.2), v3(0.5, 0.28, 0.8), v3(0.86, 0.06, -0.56));
            (Some(a), on(a, 0.32).map(|q| Arm(q.0 - v3(0.0, 0.03, 0.0), q.1, O)))
        }
        "sling" => (None, None),
        "torch" => (Some(Arm(v3(-0.42, 0.02, 0.32), v3(-0.05, 1.0, 0.12), O)), None),
        "bow" => (None, Some(Arm(v3(0.36, -0.36, 0.16), v3(0.22, 0.9, 0.35), v3(0.35, -0.3, 1.0)))),
        "two" => (Some(Arm(v3(-0.33, -0.28, 0.27), v3(0.25, 0.7, 0.7), O)), Some(Arm(v3(0.33, -0.28, 0.27), v3(-0.25, 0.7, 0.7), O))),
        _ => (Some(Arm(v3(-0.35, -0.3, 0.27), v3(0.12, 0.8, 0.6), O)), None),
    }
}
/// Рух для цієї хватки: створює його, якщо такого ще немає. `None` — лишається звичайний.
pub fn name(k: &str, sk: &Gd<Skeleton3D>, d: &Look, nm: &str) -> Option<String> {
    let hit = nm.starts_with("Sword_") && nm != "Sword_Idle" || nm.starts_with("Punch_") || nm == "OverhandThrow";
    if hit || nm.contains('@') || ["Death", "Ride", "Sitting", "Zombie", "Fixing"].iter().any(|p| nm.starts_with(p)) {
        return None;
    }
    let sex = if d.body.is_some_and(|b| b.starts_with("Male")) { "m" } else { "f" };
    let full = format!("{nm}@{k}{sex}");
    let (l, mut own) = (lib(), crate::moves::shelf(d));
    if own.has_animation(&full) {
        return Some(format!("own/{full}"));
    }
    let base = l.get_animation(nm)?;
    let rig = Rig::new(sk);
    let like = rig.at(&l.get_animation("Sword_Idle")?, 0.1);
    let len = base.get_length();
    let moving = nm.contains("Walk") || nm.contains("Jog") || nm.contains("Sprint") || nm.contains("Run");
    let (r, left) = stance(k, moving);
    let left = if nm.starts_with("Spell_") { None } else { left };
    let n = ((len * 24.0) as i32).max(1);
    let mut frames: Vec<(f64, Body)> = vec![];
    for f in 0..=n {
        let t = len as f64 * f as f64 / n as f64;
        let mut b = rig.at(&base, t);
        let chest = rig.globals(&b)[rig.b("spine_03")].origin;
        for (s, a) in [("r", r), ("l", left)] {
            if let Some(Arm(o, dir, edge)) = a {
                let h = elbow(s);
                let q = if edge == O { rig.ease(&b, s, chest + o * rig.arm, dir, h) } else { hand(dir, edge) };
                rig.grab(&mut b, s, chest + o * rig.arm, q, h);
                rig.fist(&mut b, s, &like);
            }
        }
        frames.push((t, b));
    }
    let mut a = bake(&rig, &frames, len);
    a.set_loop_mode(base.get_loop_mode());
    crate::moves::props(&mut a, &rig, k, &frames, None);
    let _ = own.add_animation(&full, &a);
    Some(format!("own/{full}"))
}
/// Кадри тіла стають рухом: кістки, що не ворушаться, мають один ключ.
pub fn bake(rig: &Rig, frames: &[(f64, Body)], len: f32) -> Gd<Animation> {
    let mut a = Animation::new_gd();
    a.set_length(len);
    for i in 0..rig.par.len() {
        let t = a.add_track(TrackType::ROTATION_3D);
        a.track_set_path(t, &format!("Skeleton3D:{}", rig.sk.get_bone_name(i as i32)));
        let mut last = Quaternion::default();
        let still = frames.iter().all(|f| f.1.q[i].dot(frames[0].1.q[i]).abs() > 0.99999);
        for (at, b) in if still { &frames[..1] } else { frames } {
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
    for (at, b) in frames {
        a.position_track_insert_key(t, *at, b.pelvis / rig.sk.get_motion_scale());
    }
    a
}
/// Скелет людини.
pub fn bones(n: &Gd<Node3D>) -> Option<Gd<Skeleton3D>> {
    find::<Skeleton3D>(&n.clone().upcast())
}
