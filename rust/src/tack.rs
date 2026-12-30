//! Збруя: сідло, попона, вуздечка й повід облягають тіло коня. Форму знімаємо променями з самої моделі.
use crate::art::{find, meshes};
use crate::util::*;
use godot::classes::base_material_3d::CullMode;
use godot::classes::mesh::{ArrayType, PrimitiveType};
use godot::classes::*;
use godot::prelude::*;
use std::cell::RefCell;

/// Вісь, навколо якої кладемо смугу: початок, напрям, верх.
#[derive(Clone, Copy)]
struct Axis(Vector3, Vector3, Vector3);
type Part = (&'static str, u8, Gd<ArrayMesh>);
/// Що одягнуто: 0 шкіра, 1 тканина, 2 метал, 3 облямівка.
#[derive(Clone, Copy, PartialEq)]
pub enum Dress {
    /// Лише сідло й вуздечка.
    Plain,
    /// Коротка попона під сідлом.
    Cloth,
    /// Довга бойова попона.
    War,
}
thread_local! {
    static PARTS: RefCell<Vec<(u8, Vec<Part>)>> = const { RefCell::new(vec![]) };
}
pub fn drop_all() {
    PARTS.with(|p| p.borrow_mut().clear());
}

struct Body(Vec<[Vector3; 3]>);
impl Body {
    fn of(h: &Gd<Node3D>) -> Body {
        let m = meshes(h).remove(0).get_mesh().unwrap();
        let a = m.surface_get_arrays(0);
        let v = a.at(ArrayType::VERTEX.ord() as usize).to::<PackedVector3Array>();
        let i = a.at(ArrayType::INDEX.ord() as usize).to::<PackedInt32Array>();
        Body(i.as_slice().chunks(3).map(|t| [v[t[0] as usize], v[t[1] as usize], v[t[2] as usize]]).collect())
    }
    /// Найдальша від осі точка тіла в цьому боці.
    fn skin(&self, x: Axis, s: f32, th: f32) -> Vector3 {
        let o = x.0 + x.1 * s;
        let side = x.2.cross(x.1).normalized_or_zero();
        let d = x.2 * th.cos() + side * th.sin();
        let (from, dir) = (o + d * 0.62, -d);
        let mut best = 0.62f32;
        for t in &self.0 {
            let (e1, e2) = (t[1] - t[0], t[2] - t[0]);
            let p = dir.cross(e2);
            let det = e1.dot(p);
            if det.abs() < 1e-9 {
                continue;
            }
            let q = from - t[0];
            let u = q.dot(p) / det;
            if !(-0.001..=1.001).contains(&u) {
                continue;
            }
            let r = q.cross(e1);
            let v = dir.dot(r) / det;
            if v < -0.001 || u + v > 1.001 {
                continue;
            }
            let k = e2.dot(r) / det;
            if k > 0.0 && k < best {
                best = k;
            }
        }
        from + dir * best
    }
}
fn strip(rows: &[Vec<Vector3>], closed: bool) -> Gd<ArrayMesh> {
    let mut st = SurfaceTool::new_gd();
    st.begin(PrimitiveType::TRIANGLES);
    for w in rows.windows(2) {
        let n = w[0].len();
        for i in 0..if closed { n } else { n - 1 } {
            let j = (i + 1) % n;
            for p in [w[0][i], w[0][j], w[1][i], w[0][j], w[1][j], w[1][i]] {
                st.add_vertex(p);
            }
        }
    }
    st.index();
    st.generate_normals();
    st.commit().unwrap()
}
/// Латка на тілі: `s` вздовж осі, `th` навколо; `lift` — висота над шкірою.
fn patch(b: &Body, x: Axis, s: (f32, f32), th: (f32, f32), n: (usize, usize), lift: impl Fn(f32, f32) -> f32) -> Gd<ArrayMesh> {
    let rows: Vec<Vec<Vector3>> = (0..=n.0)
        .map(|i| {
            let u = i as f32 / n.0 as f32;
            (0..=n.1)
                .map(|j| {
                    let v = j as f32 / n.1 as f32;
                    let (q, a) = (lerp(s.0, s.1, u), lerp(th.0, th.1, v));
                    let p = b.skin(x, q, a);
                    p + (p - (x.0 + x.1 * q)).normalized_or_zero() * lift(u, v)
                })
                .collect()
        })
        .collect();
    strip(&rows, false)
}
fn tube(pts: &[Vector3], r: f32) -> Gd<ArrayMesh> {
    let rows: Vec<Vec<Vector3>> = pts
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let d = (pts[(i + 1).min(pts.len() - 1)] - pts[i.saturating_sub(1)]).normalized_or_zero();
            let a = d.cross(if d.y.abs() > 0.9 { Vector3::RIGHT } else { Vector3::UP }).normalized_or_zero();
            let c = d.cross(a);
            (0..5).map(|k| { let t = k as f32 / 5.0 * TAU; *p + (a * t.cos() + c * t.sin()) * r }).collect()
        })
        .collect();
    strip(&rows, true)
}
fn curve(a: Vector3, m: Vector3, z: Vector3, n: usize) -> Vec<Vector3> {
    (0..=n).map(|i| { let t = i as f32 / n as f32; a.lerp(m, t).lerp(m.lerp(z, t), t) }).collect()
}

const CHEST: &str = "DEF-spine.005";
fn parts(h: &Gd<Node3D>, d: Dress) -> Vec<Part> {
    let key = d as u8;
    if let Some(p) = PARTS.with(|p| p.borrow().iter().find(|q| q.0 == key).map(|q| q.1.clone())) {
        return p;
    }
    let b = Body::of(h);
    let trunk = Axis(v3(0.0, 1.12, 0.0), Vector3::BACK, Vector3::UP);
    let nose = v3(0.0, -0.2, 0.38).normalized_or_zero();
    let head = Axis(v3(0.0, 1.85, 1.16), nose, v3(0.0, nose.z, -nose.y));
    let mut l: Vec<Part> = vec![];
    const B: &str = "DEF-spine.004";
    const H: &str = "DEF-head";
    let deg = |a: f32| rad(a);
    // край латки сходить до шкіри, тож видно товщину
    let edge = |u: f32, v: f32, k: f32| ((u * (1.0 - u) * 4.0).min(1.0) * (v * (1.0 - v) * 4.0).min(1.0)).powf(k);
    match d {
        Dress::Plain => {}
        Dress::Cloth => {
            l.push((B, 1, patch(&b, trunk, (-0.36, 0.48), (deg(-82.0), deg(82.0)), (10, 22), |_, _| 0.018)));
            l.push((B, 3, patch(&b, trunk, (-0.385, -0.35), (deg(-83.0), deg(83.0)), (1, 22), |_, _| 0.022)));
            for s in [-1.0, 1.0] {
                l.push((B, 3, patch(&b, trunk, (-0.385, 0.49), (deg(s * 78.0), deg(s * 84.0)), (10, 1), |_, _| 0.023)));
            }
        }
        Dress::War => {
            // довга попона спадає з боків прямо донизу
            for s in [-1.0f32, 1.0] {
                let rows: Vec<Vec<Vector3>> = (0..=16)
                    .map(|i| {
                        let z = lerp(-0.62, 0.5, i as f32 / 16.0);
                        let mut r: Vec<Vector3> = (0..=8).map(|j| { let a = deg(s * j as f32 * 10.0); let p = b.skin(trunk, z, a); p + (p - trunk.0 - Vector3::BACK * z).normalized_or_zero() * 0.02 }).collect();
                        let low = *r.last().unwrap();
                        let wave = (i as f32 * 1.35).sin() * 0.018;
                        for k in 1..=5 {
                            r.push(v3(low.x + s * (0.012 * k as f32 + wave * k as f32 * 0.4), low.y - 0.085 * k as f32, low.z));
                        }
                        r
                    })
                    .collect();
                let hem: Vec<Vec<Vector3>> = rows.iter().map(|r| r[r.len() - 2..].iter().map(|p| *p + v3(s * 0.004, 0.0, 0.0)).collect()).collect();
                l.push((B, 1, strip(&rows, false)));
                l.push((B, 3, strip(&hem, false)));
            }
        }
    }
    // сідло: крила, сидіння з високою задньою лукою й передньою лукою
    let base = if d == Dress::Plain { 0.0 } else { 0.02 };
    l.push((B, 0, patch(&b, trunk, (-0.12, 0.36), (deg(-66.0), deg(66.0)), (8, 18), move |u, v| base + 0.028 * edge(u, v, 0.35))));
    l.push((B, 4, patch(&b, trunk, (-0.24, 0.36), (deg(-30.0), deg(30.0)), (14, 12), move |u, v| {
        let w = 1.0 - ((v - 0.5).abs() * 2.0).powi(2);
        let back = (1.0 - u / 0.22).clamp(0.0, 1.0).powf(1.3) * 0.13;
        let front = ((u - 0.82) / 0.18).clamp(0.0, 1.0).powf(1.2) * 0.12;
        base + 0.03 + (0.028 + (back + front) * w.powf(0.5)) * edge(u.clamp(0.012, 0.988), v, 0.2)
    })));
    // попруга й нагрудник
    l.push((B, 0, patch(&b, trunk, (0.17, 0.25), (deg(60.0), deg(300.0)), (1, 26), move |_, _| 0.012)));
    let chest = Axis(v3(0.0, 1.22, 0.3), v3(0.0, 0.3, 0.954), v3(0.0, 0.954, -0.3));
    l.push((CHEST, 0, patch(&b, chest, (0.16, 0.205), (deg(62.0), deg(298.0)), (1, 26), |_, _| 0.014)));
    // стремена
    for s in [-1.0f32, 1.0] {
        let (a, z) = (v3(0.3 * s, 1.36, 0.2), v3(0.375 * s, 0.9, 0.3));
        l.push((B, 0, tube(&curve(a, v3(0.4 * s, 1.2, 0.22), z, 6), 0.011)));
        let ring: Vec<Vector3> = (0..=12).map(|i| { let t = i as f32 / 12.0 * TAU; z + v3(t.sin() * 0.062, -0.062 + t.cos() * 0.062, 0.0) }).collect();
        l.push((B, 2, tube(&ring, 0.009)));
    }
    // вуздечка: нахрапник, налобник, щічні ремені, вудила, повід
    l.push((H, 0, patch(&b, head, (0.235, 0.262), (0.0, TAU), (1, 26), |_, _| 0.006)));
    l.push((H, 0, patch(&b, head, (0.03, 0.055), (deg(-115.0), deg(115.0)), (1, 24), |_, _| 0.007)));
    l.push((H, 0, patch(&b, head, (-0.03, -0.005), (deg(-140.0), deg(140.0)), (1, 24), |_, _| 0.008)));
    for s in [-1.0f32, 1.0] {
        l.push((H, 0, patch(&b, head, (-0.02, 0.33), (deg(s * 96.0), deg(s * 106.0)), (10, 1), |_, _| 0.007)));
        let bit = b.skin(head, 0.335, deg(s * 110.0)) + v3(s * 0.006, 0.0, 0.0);
        let ring: Vec<Vector3> = (0..=10).map(|i| { let t = i as f32 / 10.0 * TAU; bit + v3(0.0, t.sin() * 0.026, t.cos() * 0.026) }).collect();
        l.push((H, 2, tube(&ring, 0.006)));
        l.push(("DEF-neck.002", 0, tube(&curve(bit, v3(s * 0.17, 1.42, 0.95), v3(s * 0.075, 1.72, 0.44), 10), 0.007)));
    }
    PARTS.with(|p| p.borrow_mut().push((key, l.clone())));
    l
}

/// Одягає коня; попередню збрую знімає.
pub fn put_on(h: &Gd<Node3D>, d: Dress, cloth: Color, leather: Color) {
    let mut sk: Gd<Skeleton3D> = find(&h.clone().upcast()).unwrap();
    for c in sk.get_children().iter_shared() {
        if c.get_name().to_string().starts_with("Tack") {
            sk.remove_child(&c);
            c.free();
        }
    }
    let two = |mut m: Gd<StandardMaterial3D>| {
        m.set_cull_mode(CullMode::DISABLED);
        m
    };
    let mats = [
        two(mat(leather.darkened(0.25), 0.72, 0.0, 0.0)),
        two(mat(cloth, 0.95, 0.0, 0.0)),
        mat(rgb(0.55, 0.52, 0.47), 0.42, 0.8, 0.0),
        two(mat(cloth.lerp(rgb(0.72, 0.56, 0.3), 0.75), 0.8, 0.1, 0.0)),
        two(mat(leather, 0.6, 0.0, 0.0)),
    ];
    // на голому скелеті ремені по шкірі не тримаються: вуздечку він має свою
    let bare = crate::kit::skin().is_some_and(|s| s == "s_bone");
    for (i, (bone, k, m)) in parts(h, d).into_iter().enumerate() {
        if bare && (bone == "DEF-head" || bone == CHEST) {
            continue;
        }
        let (mut a, inv) = bind(&mut sk, bone);
        a.set_name(&format!("Tack{i}"));
        let mut q = mi(&m);
        q.set_material_override(&mats[k as usize]);
        q.set_transform(inv);
        a.add_child(&q);
    }
}
/// Кріплення до кістки; друге значення повертає координати моделі.
pub fn bind(sk: &mut Gd<Skeleton3D>, bone: &str) -> (Gd<BoneAttachment3D>, Transform3D) {
    let mut i = sk.find_bone(bone);
    if i < 0 {
        i = sk.find_bone(&bone.replace('.', "_"));
    }
    assert!(i >= 0, "немає кістки {bone}");
    let mut a = BoneAttachment3D::new_alloc();
    sk.add_child(&a);
    a.set_bone_idx(i);
    // шкіра прив'язана до кісток своєю поставою, не спокоєм скелета
    let name = sk.get_bone_name(i).to_string();
    let skin = find::<MeshInstance3D>(&sk.clone().upcast()).and_then(|m| m.get_skin());
    let inv = skin.and_then(|s| (0..s.get_bind_count()).find(|q| s.get_bind_name(*q).to_string() == name || (s.get_bind_name(*q).is_empty() && s.get_bind_bone(*q) == i)).map(|q| s.get_bind_pose(q)));
    (a, inv.unwrap_or_else(|| sk.get_bone_global_rest(i).affine_inverse()))
}
/// Місце вершника: рухається разом зі спиною коня. Координати — від землі під конем.
pub fn seat(h: &Gd<Node3D>) -> Gd<Node3D> {
    let mut sk: Gd<Skeleton3D> = find(&h.clone().upcast()).unwrap();
    if let Some(s) = sk.find_child_ex("Seat").owned(false).done() {
        return s.cast();
    }
    let (mut a, inv) = bind(&mut sk, "DEF-spine.004");
    let mut s = node3();
    s.set_name("Seat");
    s.set_transform(inv);
    a.add_child(&s);
    s
}
/// Висота сидіння над землею.
pub const SEAT: f32 = 1.52;
