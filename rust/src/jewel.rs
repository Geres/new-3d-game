//! Дрібне спорядження на герої: пояси з усім, що на них висить, амулети, регалії й реліквії.
//! Пояс облягає саме той одяг, який зараз на герої: форму знято з точок сітки.
use crate::art::rod;
use crate::db::item;
use crate::g::g;
use crate::util::*;
use godot::classes::mesh::{ArrayType, PrimitiveType};
use godot::classes::*;
use godot::obj::EngineEnum;
use godot::prelude::*;

type M = Gd<StandardMaterial3D>;

/// Точки одягу в поставі спокою.
fn cloud(sk: &Gd<Skeleton3D>) -> Vec<Vector3> {
    let mut l = vec![];
    for m in sk.get_children().iter_shared().filter_map(|c| c.try_cast::<MeshInstance3D>().ok()) {
        let (Some(q), true) = (m.get_mesh(), m.get_skin().is_some()) else { continue };
        for i in 0..q.get_surface_count() {
            let a = q.surface_get_arrays(i);
            let v = a.at(ArrayType::VERTEX.ord() as usize).to::<PackedVector3Array>();
            l.extend(v.as_slice().iter().filter(|p| p.x.abs() < 0.3 && p.y > 0.75 && p.y < 1.6));
        }
    }
    l
}
/// Відстань від осі тіла до одягу на висоті `y` за 40 напрямами, згладжена.
fn girth(l: &[Vector3], y: f32) -> Vec<f32> {
    const N: usize = 40;
    let mut r = vec![0.0f32; N];
    for p in l.iter().filter(|p| (p.y - y).abs() < 0.035 && p.x.abs() < 0.24) {
        let k = ((p.x.atan2(p.z) / TAU).rem_euclid(1.0) * N as f32) as usize % N;
        r[k] = r[k].max(p.x.hypot(p.z));
    }
    // де точок бракує, беремо сусідні
    for _ in 0..N {
        for k in 0..N {
            if r[k] == 0.0 {
                r[k] = r[(k + 1) % N].max(r[(k + N - 1) % N]) * 0.995;
            }
        }
    }
    (0..N).map(|k| (0..5).map(|d| r[(k + N + d - 2) % N]).fold(0.0, f32::max) * 0.55 + (0..5).map(|d| r[(k + N + d - 2) % N]).sum::<f32>() * 0.09).map(|r| r.clamp(0.08, 0.26)).collect()
}
/// Кріпить вузол до кістки; місце задано в осях постаті від землі.
pub fn pin(sk: &mut Gd<Skeleton3D>, bone: &str, n: &Gd<Node3D>) {
    let i = sk.find_bone(bone);
    if i < 0 {
        return;
    }
    let t = sk.get_bone_global_rest(i).affine_inverse() * n.get_transform();
    n.clone().set_transform(t);
    crate::art::hold_node(sk, bone, n);
}
struct Waist {
    y: f32,
    r: Vec<f32>,
}
impl Waist {
    /// Точка на поясі: `a` у градусах, 0 спереду, 90 ліворуч від героя.
    fn at(&self, a: f32, out: f32) -> Vector3 {
        let n = self.r.len() as f32;
        let k = (a / 360.0).rem_euclid(1.0) * n - 0.5;
        let (i, f) = (k.floor(), k - k.floor());
        let q = |i: f32| self.r[i.rem_euclid(n) as usize];
        let r = lerp(q(i), q(i + 1.0), f) + out;
        v3(rad(a).sin() * r, self.y, rad(a).cos() * r)
    }
    /// Стрічка довкола стану.
    fn strap(&self, h: f32, out: f32, m: &M) -> Gd<Node3D> {
        let mut st = SurfaceTool::new_gd();
        st.begin(PrimitiveType::TRIANGLES);
        let n = 80;
        // переріз: низ, груди ременя, верх
        let cut = [(-h, 0.0), (-h * 0.8, out), (h * 0.8, out), (h, 0.0)];
        for k in 0..=n {
            let a = k as f32 / n as f32 * 360.0;
            for (y, o) in cut {
                st.add_vertex(self.at(a, o) + v3(0.0, y, 0.0));
            }
        }
        for k in 0..n {
            for c in 0..3 {
                let i = k * 4 + c;
                for q in [i, i + 1, i + 4, i + 1, i + 5, i + 4] {
                    st.add_index(q);
                }
            }
        }
        st.generate_normals();
        let mut m = m.clone();
        m.set_cull_mode(base_material_3d::CullMode::DISABLED);
        st.set_material(&m);
        mi(&st.commit().unwrap()).upcast()
    }
}

fn put(n: &mut Gd<Node3D>, m: &Gd<Mesh>, p: Vector3, s: Vector3) {
    let mut o = mi_at(m, p);
    o.set_scale(s);
    n.add_child(&o);
}
fn disc(r: f32, h: f32, m: &M) -> Gd<Mesh> {
    let mut c = CylinderMesh::new_gd();
    c.set_top_radius(r);
    c.set_bottom_radius(r);
    c.set_height(h);
    c.set_radial_segments(20);
    c.set_material(m);
    c.upcast()
}
fn hoop(r: f32, t: f32, m: &M) -> Gd<Mesh> {
    let mut c = TorusMesh::new_gd();
    c.set_outer_radius(r);
    c.set_inner_radius(r - t);
    c.set_rings(20);
    c.set_ring_segments(8);
    c.set_material(m);
    c.upcast()
}
fn spike(n: &mut Gd<Node3D>, a: Vector3, b: Vector3, r: f32, m: &M) {
    let mut o = rod(a, b, r, m);
    let mut c: Gd<CylinderMesh> = o.get_mesh().unwrap().cast();
    c.set_top_radius(r * 0.08);
    o.set_mesh(&c);
    n.add_child(&o);
}
fn leather() -> M {
    mat(rgb(0.2, 0.11, 0.06), 0.75, 0.0, 0.0)
}
fn gold() -> M {
    mat(rgb(0.85, 0.62, 0.26), 0.3, 0.85, 0.0)
}
fn steel() -> M {
    mat(rgb(0.62, 0.64, 0.68), 0.34, 0.8, 0.0)
}
fn bone() -> M {
    mat(rgb(0.86, 0.8, 0.66), 0.55, 0.0, 0.0)
}
fn wood() -> M {
    mat(rgb(0.42, 0.27, 0.15), 0.8, 0.0, 0.0)
}

/// Дрібничка довкола початку координат; `z` дивиться від тіла, звисає вниз.
fn charm(kind: &str, c: Color, glow: f32) -> Gd<Node3D> {
    let mut n = node3();
    let m = mat(c, if glow > 0.0 { 0.2 } else { 0.45 }, 0.0, glow * 0.55);
    let (g, s, one) = (gold(), steel(), Vector3::ONE);
    match kind {
        "orb" => {
            put(&mut n, &ball(0.017, &m).upcast(), v3(0.0, -0.022, 0.008), one);
            let mut h = mi_at(&hoop(0.02, 0.0045, &g), v3(0.0, -0.022, 0.006));
            h.set_rotation_degrees(v3(90.0, 0.0, 0.0));
            n.add_child(&h);
        }
        "disc" => {
            for (r, h, q) in [(0.024, 0.006, &g), (0.018, 0.009, &m)] {
                let mut h = mi_at(&disc(r, h, q), v3(0.0, -0.026, 0.005));
                h.set_rotation_degrees(v3(90.0, 0.0, 0.0));
                n.add_child(&h);
            }
        }
        "bell" => {
            let mut c = CylinderMesh::new_gd();
            c.set_top_radius(0.008);
            c.set_bottom_radius(0.02);
            c.set_height(0.032);
            c.set_material(&m);
            put(&mut n, &c.upcast(), v3(0.0, -0.022, 0.008), one);
            put(&mut n, &hoop(0.022, 0.005, &m), v3(0.0, -0.038, 0.008), one);
            put(&mut n, &ball(0.006, &s).upcast(), v3(0.0, -0.042, 0.008), one);
        }
        "tooth" => {
            put(&mut n, &ball(0.009, &g).upcast(), v3(0.0, -0.006, 0.006), v3(1.0, 1.1, 1.0));
            for (a, b, r) in [(v3(0.0, -0.008, 0.007), v3(0.004, -0.03, 0.012), 0.0085), (v3(0.004, -0.027, 0.0115), v3(0.0, -0.058, 0.006), 0.0075)] {
                spike(&mut n, a, b, r, &m);
            }
        }
        "star" => {
            for k in 0..8 {
                let a = TAU * k as f32 / 8.0;
                let l = if k % 2 == 0 { 0.03 } else { 0.017 };
                spike(&mut n, v3(0.0, -0.028, 0.006), v3(a.sin() * l, -0.028 + a.cos() * l, 0.006), 0.007, &m);
            }
        }
        "leaf" | "feather" => {
            let long = if kind == "leaf" { 0.045 } else { 0.085 };
            put(&mut n, &ball(0.012, &m).upcast(), v3(0.0, -0.006 - long * 0.5, 0.006), v3(1.05, long / 0.024, 0.18));
            n.add_child(&rod(v3(0.0, 0.0, 0.008), v3(0.0, -long, 0.009), 0.0018, &g));
        }
        "key" => {
            let mut h = mi_at(&hoop(0.013, 0.004, &m), v3(0.0, -0.013, 0.005));
            h.set_rotation_degrees(v3(90.0, 0.0, 0.0));
            n.add_child(&h);
            n.add_child(&rod(v3(0.0, -0.025, 0.005), v3(0.0, -0.066, 0.005), 0.0032, &m));
            for y in [-0.052, -0.062] {
                n.add_child(&rod(v3(0.0, y, 0.005), v3(0.012, y, 0.005), 0.003, &m));
            }
        }
        "shard" => {
            spike(&mut n, v3(0.0, -0.016, 0.006), v3(0.0, 0.002, 0.006), 0.011, &m);
            spike(&mut n, v3(0.0, -0.016, 0.006), v3(0.004, -0.055, 0.007), 0.011, &m);
        }
        "shield" => {
            put(&mut n, &ball(0.02, &g).upcast(), v3(0.0, -0.024, 0.002), v3(1.05, 1.25, 0.35));
            put(&mut n, &ball(0.016, &m).upcast(), v3(0.0, -0.024, 0.005), v3(1.05, 1.25, 0.38));
        }
        "pipe" => {
            n.add_child(&rod(v3(-0.012, -0.01, 0.008), v3(0.014, -0.075, 0.01), 0.0065, &m));
            n.add_child(&rod(v3(-0.012, -0.01, 0.008), v3(-0.0145, -0.004, 0.008), 0.0078, &g));
        }
        "nail" => {
            put(&mut n, &disc(0.011, 0.005, &m), v3(0.0, -0.006, 0.006), one);
            spike(&mut n, v3(0.0, -0.006, 0.006), v3(0.0, -0.062, 0.006), 0.0055, &m);
        }
        "fork" => {
            n.add_child(&rod(v3(0.0, 0.0, 0.006), v3(0.0, -0.028, 0.006), 0.003, &m));
            for x in [-0.009, 0.009] {
                n.add_child(&rod(v3(0.0, -0.027, 0.006), v3(x, -0.034, 0.006), 0.003, &m));
                n.add_child(&rod(v3(x, -0.033, 0.006), v3(x, -0.066, 0.006), 0.003, &m));
            }
        }
        "note" => {
            put(&mut n, &boxed(v3(0.036, 0.048, 0.004), &m).upcast(), v3(0.0, -0.03, 0.006), one);
            put(&mut n, &ball(0.007, &mat(rgb(0.6, 0.06, 0.05), 0.4, 0.0, 0.0)).upcast(), v3(0.0, -0.03, 0.009), v3(1.0, 1.0, 0.5));
        }
        // те, що носять на поясі
        "pouch" => {
            put(&mut n, &ball(0.036, &m).upcast(), v3(0.0, -0.05, 0.02), v3(1.0, 1.1, 0.72));
            put(&mut n, &disc(0.021, 0.02, &leather()), v3(0.0, -0.013, 0.016), one);
            put(&mut n, &ball(0.006, &g).upcast(), v3(0.0, -0.045, 0.046), one);
        }
        "vial" => {
            put(&mut n, &disc(0.0125, 0.05, &m), v3(0.0, -0.045, 0.014), one);
            put(&mut n, &disc(0.008, 0.016, &wood()), v3(0.0, -0.014, 0.014), one);
            put(&mut n, &hoop(0.0145, 0.004, &g), v3(0.0, -0.028, 0.014), one);
        }
        "knife" => {
            n.add_child(&rod(v3(0.0, 0.016, 0.012), v3(0.0, -0.03, 0.012), 0.008, &wood()));
            put(&mut n, &boxed(v3(0.026, 0.1, 0.012), &m).upcast(), v3(0.0, -0.085, 0.012), one);
            put(&mut n, &boxed(v3(0.03, 0.008, 0.016), &s).upcast(), v3(0.0, -0.033, 0.012), one);
        }
        "ladle" => {
            n.add_child(&rod(v3(0.0, 0.01, 0.014), v3(0.012, -0.16, 0.02), 0.005, &m));
            put(&mut n, &ball(0.026, &m).upcast(), v3(0.014, -0.18, 0.03), v3(1.0, 0.7, 1.0));
        }
        "sock" => {
            put(&mut n, &disc(0.017, 0.075, &m), v3(0.0, -0.045, 0.016), one);
            put(&mut n, &ball(0.018, &m).upcast(), v3(0.0, -0.085, 0.03), v3(0.95, 0.85, 1.7));
            put(&mut n, &disc(0.0185, 0.014, &mat(rgb(0.85, 0.82, 0.75), 0.95, 0.0, 0.0)), v3(0.0, -0.015, 0.016), one);
        }
        "drum" => {
            let mut d = mi_at(&disc(0.05, 0.045, &m), v3(0.0, -0.05, 0.03));
            d.set_rotation_degrees(v3(90.0, 0.0, 0.0));
            n.add_child(&d);
            let mut d = mi_at(&disc(0.046, 0.05, &bone()), v3(0.0, -0.05, 0.031));
            d.set_rotation_degrees(v3(90.0, 0.0, 0.0));
            n.add_child(&d);
        }
        "lamp" => {
            for y in [-0.015, -0.07] {
                put(&mut n, &disc(0.02, 0.008, &s), v3(0.0, y, 0.024), one);
            }
            put(&mut n, &ball(0.016, &m).upcast(), v3(0.0, -0.043, 0.024), v3(1.0, 1.4, 1.0));
            for k in 0..4 {
                let a = TAU * (k as f32 + 0.5) / 4.0;
                let p = v3(a.sin() * 0.018, 0.0, 0.024 + a.cos() * 0.018);
                n.add_child(&rod(p + v3(0.0, -0.015, 0.0), p + v3(0.0, -0.07, 0.0), 0.002, &s));
            }
        }
        "knot" => {
            for k in 0..3 {
                put(&mut n, &ball(0.012, &m).upcast(), v3(0.0, -0.012 - k as f32 * 0.026, 0.012), v3(1.15, 0.9, 1.0));
            }
            n.add_child(&rod(v3(0.0, 0.0, 0.012), v3(0.0, -0.1, 0.012), 0.005, &m));
        }
        "tail" => {
            for k in 0..9 {
                let x = (k as f32 - 4.0) * 0.006;
                spike(&mut n, v3(x * 0.5, 0.0, 0.012), v3(x * 1.7, -0.13 - (k % 3) as f32 * 0.02, 0.014), 0.007, &m);
            }
        }
        "chain" => {
            for k in 0..5 {
                let mut h = mi_at(&hoop(0.013, 0.0045, &m), v3(0.0, -0.012 - k as f32 * 0.02, 0.014));
                h.set_rotation_degrees(v3(90.0, if k % 2 == 0 { 0.0 } else { 90.0 }, 0.0));
                n.add_child(&h);
            }
        }
        "cup" => {
            let mut c = CylinderMesh::new_gd();
            c.set_top_radius(0.028);
            c.set_bottom_radius(0.012);
            c.set_height(0.04);
            c.set_material(&g);
            put(&mut n, &c.upcast(), v3(0.0, -0.035, 0.03), one);
            put(&mut n, &disc(0.024, 0.006, &m), v3(0.0, -0.015, 0.03), one);
            put(&mut n, &disc(0.018, 0.006, &g), v3(0.0, -0.075, 0.03), one);
            put(&mut n, &disc(0.005, 0.03, &g), v3(0.0, -0.06, 0.03), one);
        }
        "rod" => {
            n.add_child(&rod(v3(0.0, 0.1, 0.02), v3(0.03, -0.32, 0.02), 0.009, &g));
            put(&mut n, &ball(0.028, &m).upcast(), v3(-0.002, 0.125, 0.02), one);
            put(&mut n, &hoop(0.034, 0.008, &g), v3(-0.002, 0.108, 0.02), one);
        }
        _ => godot_warn!("немає дрібнички {kind}"),
    }
    n
}

/// Амулет: що висить на шнурку, якого кольору й чи світиться.
fn amulet_of(id: &str) -> (&'static str, Color, f32) {
    match id {
        "a_ember" | "a_ember_n" => ("orb", rgb(1.0, 0.36, 0.08), 1.6),
        "a_oath" => ("disc", rgb(0.6, 0.12, 0.1), 0.0),
        "a_lamp" => ("orb", rgb(1.0, 0.75, 0.3), 2.0),
        "a_bell" => ("bell", rgb(0.72, 0.6, 0.35), 0.0),
        "a_shard" => ("shard", rgb(0.72, 0.6, 0.35), 0.0),
        "a_owl" => ("orb", rgb(1.0, 0.7, 0.1), 0.5),
        "a_wolf" => ("tooth", rgb(0.86, 0.82, 0.72), 0.0),
        "a_merch" => ("disc", rgb(0.85, 0.7, 0.35), 0.0),
        "a_glass" => ("star", rgb(0.8, 0.92, 1.0), 1.2),
        "a_herb" => ("leaf", rgb(0.55, 0.5, 0.25), 0.0),
        "a_well" => ("key", rgb(0.45, 0.75, 0.95), 0.4),
        "a_nut" => ("orb", rgb(0.5, 0.3, 0.14), 0.0),
        "a_tooth" => ("tooth", rgb(0.95, 0.93, 0.86), 0.0),
        "a_seed" => ("leaf", rgb(0.35, 0.75, 0.25), 0.5),
        "a_mirror" => ("disc", rgb(0.85, 0.9, 0.95), 0.25),
        "a_shield" => ("shield", rgb(0.5, 0.12, 0.1), 0.0),
        "a_flute" => ("pipe", rgb(0.6, 0.42, 0.22), 0.0),
        "a_nail" => ("nail", rgb(0.36, 0.33, 0.32), 0.0),
        "a_sun" => ("star", rgb(1.0, 0.78, 0.25), 1.8),
        "a_blood" => ("shard", rgb(0.75, 0.02, 0.04), 0.7),
        "a_north" => ("star", rgb(0.55, 0.8, 1.0), 1.6),
        "t_fang" => ("tooth", rgb(0.93, 0.88, 0.74), 0.0),
        "a_diver" => ("bell", rgb(0.35, 0.62, 0.6), 0.0),
        "t_compass" => ("disc", rgb(0.88, 0.84, 0.72), 0.0),
        "a_tune" => ("fork", rgb(0.75, 0.77, 0.8), 0.0),
        "a_echo" => ("shard", rgb(0.6, 0.58, 0.66), 0.25),
        "a_verse" | "a_letter" => ("note", rgb(0.88, 0.82, 0.66), 0.0),
        "a_thorn" => ("shard", rgb(0.2, 0.36, 0.12), 0.0),
        "t_leaf" => ("leaf", rgb(0.75, 0.45, 0.12), 0.0),
        "a_song" => ("leaf", rgb(1.0, 0.75, 0.3), 1.0),
        "a_talon" => ("tooth", rgb(0.22, 0.19, 0.17), 0.0),
        "a_tooth_n" => ("tooth", rgb(0.68, 0.72, 0.5), 0.0),
        "a_feather" => ("feather", rgb(0.95, 0.95, 1.0), 0.15),
        "z_light" => ("orb", rgb(1.0, 0.85, 0.45), 2.6),
        _ => ("disc", item(id).rarity_col(), 0.0),
    }
}
type Hang = (&'static str, f32, Color, f32);
/// Пояс: колір ременя, чи він металевий або хутряний, пряжка, а далі все, що на ньому висить (що, кут, колір, світло).
fn belt_of(id: &str) -> (Color, char, Color, Vec<Hang>) {
    let (br, au, ag) = (rgb(0.3, 0.17, 0.09), rgb(0.85, 0.62, 0.26), rgb(0.65, 0.67, 0.7));
    let p = |c: Color| ("pouch", 62.0, c, 0.0);
    match id {
        "t_belt" => (br, 's', ag, vec![p(rgb(0.36, 0.22, 0.12))]),
        "t_iron" => (rgb(0.42, 0.43, 0.46), 'm', ag, vec![]),
        "t_frost" => (rgb(0.85, 0.87, 0.9), 'f', ag, vec![]),
        "t_reed" => (rgb(0.34, 0.44, 0.17), 's', rgb(0.6, 0.55, 0.3), vec![("tail", 65.0, rgb(0.3, 0.45, 0.15), 0.0), ("tail", -65.0, rgb(0.36, 0.42, 0.15), 0.0)]),
        "t_miller" => (rgb(0.75, 0.7, 0.6), 's', rgb(0.45, 0.3, 0.17), vec![("pouch", 58.0, rgb(0.8, 0.75, 0.64), 0.0), ("pouch", -58.0, rgb(0.74, 0.69, 0.58), 0.0)]),
        "t_claw" => (rgb(0.16, 0.12, 0.1), 's', rgb(0.84, 0.78, 0.64), vec![("tooth", 28.0, rgb(0.84, 0.78, 0.64), 0.0), ("tooth", -28.0, rgb(0.84, 0.78, 0.64), 0.0), ("tooth", 50.0, rgb(0.84, 0.78, 0.64), 0.0), ("tooth", -50.0, rgb(0.84, 0.78, 0.64), 0.0)]),
        "t_merch" => (rgb(0.4, 0.1, 0.12), 's', au, vec![("pouch", 55.0, rgb(0.5, 0.33, 0.12), 0.0), ("pouch", 80.0, rgb(0.42, 0.16, 0.14), 0.0)]),
        "t_forge" => (rgb(0.3, 0.27, 0.26), 'm', rgb(1.0, 0.4, 0.1), vec![("chain", 40.0, rgb(0.45, 0.4, 0.38), 0.0), ("chain", -40.0, rgb(0.45, 0.4, 0.38), 0.0)]),
        "t_herb" => (rgb(0.3, 0.32, 0.14), 's', rgb(0.55, 0.42, 0.22), vec![p(rgb(0.4, 0.42, 0.2)), ("leaf", 40.0, rgb(0.35, 0.55, 0.2), 0.0), ("leaf", 84.0, rgb(0.5, 0.55, 0.2), 0.0)]),
        "t_watch" => (rgb(0.34, 0.12, 0.08), 's', au, vec![("lamp", 62.0, rgb(1.0, 0.6, 0.2), 2.2)]),
        "t_rope" => (rgb(0.66, 0.54, 0.34), 'r', rgb(0.66, 0.54, 0.34), vec![("knot", 25.0, rgb(0.66, 0.54, 0.34), 0.0)]),
        "t_purse" => (br, 's', au, vec![("pouch", 55.0, rgb(0.55, 0.12, 0.14), 0.0), ("pouch", -60.0, rgb(0.2, 0.3, 0.45), 0.0)]),
        "t_heal" => (rgb(0.45, 0.32, 0.2), 's', ag, vec![("vial", 40.0, rgb(0.9, 0.15, 0.15), 0.4), ("vial", 56.0, rgb(0.2, 0.75, 0.35), 0.4), ("vial", 72.0, rgb(0.25, 0.5, 0.95), 0.4)]),
        "t_hunt" => (rgb(0.24, 0.2, 0.11), 's', rgb(0.6, 0.5, 0.3), vec![("knife", -60.0, rgb(0.3, 0.2, 0.12), 0.0), ("tail", 62.0, rgb(0.55, 0.3, 0.14), 0.0)]),
        "t_chain" => (rgb(0.5, 0.5, 0.52), 'c', ag, vec![("chain", 35.0, rgb(0.5, 0.5, 0.52), 0.0)]),
        "t_drum" => (rgb(0.45, 0.16, 0.1), 's', au, vec![("drum", 66.0, rgb(0.5, 0.18, 0.12), 0.0)]),
        "t_seven" => (rgb(0.55, 0.08, 0.08), 'r', au, vec![("knot", 20.0, rgb(0.75, 0.15, 0.1), 0.0), ("knot", 34.0, rgb(0.8, 0.6, 0.2), 0.0), ("knot", -20.0, rgb(0.75, 0.15, 0.1), 0.0)]),
        "t_bear" => (rgb(0.26, 0.16, 0.1), 'f', rgb(0.84, 0.78, 0.64), vec![("tooth", 24.0, rgb(0.84, 0.78, 0.64), 0.0), ("tooth", -24.0, rgb(0.84, 0.78, 0.64), 0.0)]),
        "t_three" => (rgb(0.2, 0.1, 0.1), 's', au, vec![("leaf", 18.0, rgb(0.75, 0.14, 0.16), 0.0), ("leaf", 0.0, rgb(0.8, 0.2, 0.2), 0.0), ("leaf", -18.0, rgb(0.75, 0.14, 0.16), 0.0)]),
        "t_ladle" => (rgb(0.6, 0.5, 0.38), 's', ag, vec![("ladle", 62.0, rgb(0.55, 0.56, 0.58), 0.0)]),
        "t_thirst" => (rgb(0.34, 0.03, 0.09), 's', au, vec![("vial", 55.0, rgb(0.5, 0.0, 0.08), 0.5), ("vial", -55.0, rgb(0.5, 0.0, 0.08), 0.5)]),
        "t_beard" => (rgb(0.72, 0.5, 0.28), 'r', au, vec![("tail", 0.0, rgb(0.72, 0.5, 0.28), 0.0)]),
        "t_wind" => (rgb(0.55, 0.75, 0.85), 's', ag, vec![("feather", 45.0, rgb(0.85, 0.95, 1.0), 0.3), ("feather", 60.0, rgb(0.6, 0.85, 1.0), 0.3), ("feather", -50.0, rgb(0.85, 0.95, 1.0), 0.3)]),
        "t_shadow" => (rgb(0.07, 0.06, 0.1), 's', rgb(0.4, 0.35, 0.55), vec![("knife", 40.0, rgb(0.12, 0.1, 0.16), 0.0), ("knife", 58.0, rgb(0.12, 0.1, 0.16), 0.0), ("knife", -40.0, rgb(0.12, 0.1, 0.16), 0.0), ("knife", -58.0, rgb(0.12, 0.1, 0.16), 0.0)]),
        "t_drum_n" => (rgb(0.55, 0.2, 0.1), 's', au, [-60.0, -40.0, -20.0, 20.0, 40.0, 60.0].map(|a| ("bell", a, rgb(0.88, 0.68, 0.3), 0.0)).to_vec()),
        "t_socks" => (rgb(0.5, 0.35, 0.22), 'r', rgb(0.8, 0.75, 0.65), vec![("sock", 45.0, rgb(0.75, 0.2, 0.2), 0.0), ("sock", 66.0, rgb(0.2, 0.45, 0.7), 0.0), ("sock", -50.0, rgb(0.85, 0.65, 0.2), 0.0)]),
        "t_mane" => (rgb(0.62, 0.38, 0.13), 'f', au, vec![("tail", 50.0, rgb(0.6, 0.34, 0.1), 0.0), ("tail", -50.0, rgb(0.6, 0.34, 0.1), 0.0)]),
        "z_keep" => (rgb(0.45, 0.07, 0.05), 's', rgb(1.0, 0.65, 0.2), vec![("lamp", 58.0, rgb(1.0, 0.55, 0.15), 2.6), ("key", -50.0, rgb(0.85, 0.65, 0.3), 0.0)]),
        _ => (br, 's', item(id).rarity_col(), vec![]),
    }
}
fn belt(sk: &mut Gd<Skeleton3D>, w: &Waist, id: &str) {
    let (c, kind, buckle, hang) = belt_of(id);
    let mut n = node3();
    let m = match kind {
        'm' => mat(c, 0.38, 0.8, 0.0),
        'f' => mat(c, 1.0, 0.0, 0.0),
        _ => mat(c, 0.7, 0.0, 0.0),
    };
    match kind {
        'c' => {
            for k in 0..44 {
                let a = k as f32 * 360.0 / 44.0;
                let mut h = mi_at(&hoop(0.018, 0.006, &mat(c, 0.35, 0.85, 0.0)), w.at(a, 0.008));
                h.set_basis(Basis::from_axis_angle(Vector3::UP, rad(a)) * Basis::from_axis_angle(Vector3::RIGHT, if k % 2 == 0 { PI * 0.5 } else { 0.0 }));
                n.add_child(&h);
            }
        }
        'r' => {
            // мотузка або коса: два скручені пасма
            for s in [0.0f32, PI] {
                for k in 0..72 {
                    let q = |k: i32| {
                        let t = k as f32 / 72.0;
                        let p = t * TAU * 18.0 + s;
                        w.at(t * 360.0, 0.009 + p.cos() * 0.006) + v3(0.0, p.sin() * 0.009, 0.0)
                    };
                    n.add_child(&rod(q(k), q(k + 1), 0.0075, &m));
                }
            }
        }
        'f' => {
            n.add_child(&w.strap(0.026, 0.016, &m));
            let mut d = 7u32;
            let mut r = || {
                d = d.wrapping_mul(1664525).wrapping_add(1013904223);
                (d >> 8) as f32 / 16777216.0
            };
            let mut st = SurfaceTool::new_gd();
            st.begin(PrimitiveType::TRIANGLES);
            for _ in 0..2600 {
                let a = r() * 360.0;
                let o = w.at(a, 0.012) + v3(0.0, (r() - 0.5) * 0.056, 0.0);
                let out = v3(rad(a).sin(), -0.7, rad(a).cos());
                let tip = o + out * (0.018 + r() * 0.016) + v3(r() - 0.5, r() - 0.5, r() - 0.5) * 0.012;
                let side = v3(rad(a).cos(), 0.0, -rad(a).sin()) * 0.003;
                for v in [o - side, o + side, tip] {
                    st.set_normal(out.normalized());
                    st.add_vertex(v);
                }
            }
            let mut m = m.clone();
            m.set_cull_mode(base_material_3d::CullMode::DISABLED);
            st.set_material(&m);
            n.add_child(&mi(&st.commit().unwrap()));
        }
        _ => {
            n.add_child(&w.strap(0.021, 0.009, &m));
            if kind == 'm' {
                // заклепки
                for k in 0..18 {
                    n.add_child(&mi_at(&ball(0.0065, &gold()), w.at(k as f32 * 20.0 + 10.0, 0.011)));
                }
            }
        }
    }
    // пряжка
    if kind != 'r' {
        let b = mat(buckle, 0.3, 0.8, if id == "t_forge" { 1.2 } else { 0.0 });
        let p = w.at(0.0, 0.012);
        n.add_child(&mi_at(&boxed(v3(0.056, 0.05, 0.01), &b), p));
        n.add_child(&mi_at(&boxed(v3(0.036, 0.03, 0.013), &leather()), p));
        n.add_child(&mi_at(&boxed(v3(0.006, 0.034, 0.017), &b), p));
    }
    for (k, a, c, glow) in hang {
        let mut q = charm(k, c, glow);
        q.set_position(w.at(a, 0.006) - v3(0.0, 0.012, 0.0));
        q.set_rotation(v3(0.0, rad(a), 0.0));
        n.add_child(&q);
    }
    pin(sk, "pelvis", &n);
}
/// Реліквії висять на поясі ззаду справа: камінці кольору рідкісності.
fn relics(sk: &mut Gd<Skeleton3D>, w: &Waist, ids: &[Id]) {
    let mut n = node3();
    for (k, i) in ids.iter().enumerate() {
        let a = -96.0 - k as f32 * 17.0;
        let mut q = charm("orb", item(i).rarity_col(), if item(i).rar > 2 { 0.7 } else { 0.15 });
        q.set_scale(Vector3::ONE * 1.25);
        q.set_position(w.at(a, 0.008) - v3(0.0, 0.016, 0.0));
        q.set_rotation(v3(0.0, rad(a), 0.0));
        n.add_child(&q);
    }
    pin(sk, "pelvis", &n);
}
use crate::db::Id;
/// Шнурок лягає на груди по одягу, амулет висить посередині.
fn amulet(sk: &mut Gd<Skeleton3D>, l: &[Vector3], id: &str) {
    let neck = sk.get_bone_global_rest(sk.find_bone("neck_01")).origin;
    let front = |x: f32, y: f32| l.iter().filter(|p| (p.x - x).abs() < 0.028 && (p.y - y).abs() < 0.028).map(|p| p.z).fold(neck.z + 0.03, f32::max);
    let low = neck.y - 0.17;
    let at = |t: f32| {
        // t від -1 до 1: від лівого плеча через груди до правого
        let (x, y) = (t * 0.085, low + t.abs().powf(1.5) * 0.17);
        v3(x, y, if t.abs() > 0.9 { neck.z + 0.02 } else { front(x, y) + 0.007 })
    };
    let mut n = node3();
    let c = mat(if item(id).rar > 1 { rgb(0.8, 0.62, 0.3) } else { rgb(0.16, 0.09, 0.05) }, 0.5, if item(id).rar > 1 { 0.7 } else { 0.0 }, 0.0);
    for k in 0..16 {
        n.add_child(&rod(at(k as f32 / 8.0 - 1.0), at((k + 1) as f32 / 8.0 - 1.0), 0.0028, &c));
    }
    let (k, col, glow) = amulet_of(id);
    let mut q = charm(k, col, glow);
    q.set_position(at(0.0));
    q.set_scale(Vector3::ONE * if id == "t_fang" { 1.9 } else { 1.3 });
    n.add_child(&q);
    pin(sk, "spine_03", &n);
}
/// Одягає на готову постать пояс, амулет, реліквії й регалію.
pub fn adorn(root: &Gd<Node3D>) {
    let eq = |k: &str| g().eq.get(k).copied();
    let mut sk = root.get_node_as::<Skeleton3D>("Skeleton3D");
    let relic: Vec<Id> = ["relic1", "relic2", "relic3"].iter().filter_map(|k| eq(k)).collect();
    let (b, a, q) = (eq("belt"), eq("amulet"), eq("regalia"));
    if b.is_none() && a.is_none() && q.is_none() && relic.is_empty() {
        return;
    }
    let l = cloud(&sk);
    if l.is_empty() {
        return;
    }
    let hip = sk.get_bone_global_rest(sk.find_bone("spine_01")).origin.y;
    let w = Waist { y: hip + 0.005, r: girth(&l, hip + 0.005) };
    if let Some(b) = &b {
        belt(&mut sk, &w, b);
    }
    if !relic.is_empty() {
        relics(&mut sk, &w, &relic);
    }
    if let Some(a) = &a {
        amulet(&mut sk, &l, a);
    }
    match q.as_ref().map(|q| q.s()) {
        Some("q_scept") => {
            let mut n = node3();
            let mut c = charm("rod", rgb(0.35, 0.6, 1.0), 1.4);
            c.set_position(w.at(-72.0, 0.006));
            c.set_rotation(v3(0.0, rad(-72.0), 0.0));
            n.add_child(&c);
            pin(&mut sk, "pelvis", &n);
        }
        Some("q_cup") => {
            let mut n = node3();
            let mut c = charm("cup", rgb(0.3, 0.8, 1.0), 1.4);
            c.set_position(w.at(-48.0, 0.008));
            c.set_rotation(v3(0.0, rad(-48.0), 0.0));
            c.set_scale(Vector3::ONE * 1.3);
            n.add_child(&c);
            pin(&mut sk, "pelvis", &n);
        }
        Some("q_orb") => {
            // держава пливе над лівим плечем
            let mut n = node3();
            let p = v3(0.27, 1.66, -0.12);
            n.add_child(&mi_at(&ball(0.055, &mat(rgb(1.0, 0.42, 0.1), 0.2, 0.0, 2.2)), p));
            for r in [0.0, 90.0] {
                let mut h = mi_at(&hoop(0.062, 0.008, &gold()), p);
                h.set_rotation_degrees(v3(r, 0.0, 20.0));
                n.add_child(&h);
            }
            pin(&mut sk, "spine_03", &n);
        }
        Some("q_mant") => ["furcape|0.9,0.92,0.96|0.7,0.8,0.95", "furcollar|0.92,0.94,0.98"].iter().for_each(|t| crate::trim::put(&mut sk, t)),
        Some("q_crown") => crate::trim::put(&mut sk, "+crown_king|Head|0,0,0|0,0,0|1.02,1.02,1.02"),
        _ => {}
    }
}
