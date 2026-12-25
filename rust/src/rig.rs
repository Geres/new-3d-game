//! Істоти, збудовані кодом на людському скелеті: големи з брил, стихії, духи.
use crate::art::{find, inst};
use crate::db::Look;
use crate::util::*;
use godot::classes::base_material_3d::{BlendMode, CullMode, Transparency};
use godot::classes::mesh::PrimitiveType;
use godot::classes::*;
use godot::prelude::*;
use std::cell::RefCell;
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Shape {
    Rock,
    Block,
    Crystal,
}
struct Kind {
    shape: Shape,
    main: Color,
    side: Color,
    glow: Color,
    /// Скільки світла в серцевині й очах.
    power: f32,
    metal: f32,
    /// Прозорість тіла: 1 — суцільне.
    solid: f32,
    /// Дух: замість ніг хвіст.
    tail: bool,
}
fn kind(n: &str) -> Kind {
    let k = |shape, main, side, glow, power, metal, solid, tail| Kind { shape, main, side, glow, power, metal, solid, tail };
    use Shape::*;
    match n {
        "clay" => k(Rock, rgb(0.62, 0.36, 0.22), rgb(0.5, 0.27, 0.16), rgb(1.0, 0.75, 0.35), 1.6, 0.0, 1.0, false),
        "iron" => k(Block, rgb(0.5, 0.53, 0.6), rgb(0.33, 0.35, 0.4), rgb(0.4, 0.8, 1.0), 2.4, 0.75, 1.0, false),
        "bronze" => k(Block, rgb(0.62, 0.42, 0.2), rgb(0.3, 0.2, 0.12), rgb(0.3, 1.0, 0.8), 2.6, 0.7, 1.0, false),
        "first" => k(Block, rgb(0.13, 0.13, 0.17), rgb(0.85, 0.65, 0.25), rgb(1.0, 0.35, 0.8), 3.0, 0.7, 1.0, false),
        "stone" => k(Rock, rgb(0.46, 0.46, 0.44), rgb(0.33, 0.42, 0.26), rgb(0.7, 1.0, 0.5), 1.4, 0.0, 1.0, false),
        "fire" => k(Rock, rgb(0.14, 0.09, 0.08), rgb(1.0, 0.35, 0.06), rgb(1.0, 0.55, 0.12), 3.2, 0.0, 1.0, false),
        "ice" => k(Crystal, rgb(0.55, 0.8, 0.95), rgb(0.8, 0.95, 1.0), rgb(0.5, 0.85, 1.0), 1.8, 0.1, 1.0, false),
        "wind" => k(Rock, rgb(0.75, 0.9, 0.95), rgb(0.55, 0.8, 0.9), rgb(0.8, 1.0, 1.0), 1.6, 0.0, 0.45, true),
        "light" => k(Crystal, rgb(1.0, 0.88, 0.55), rgb(1.0, 0.97, 0.8), rgb(1.0, 0.9, 0.5), 2.4, 0.0, 0.6, true),
        "dark" => k(Rock, rgb(0.2, 0.13, 0.3), rgb(0.33, 0.18, 0.45), rgb(0.85, 0.3, 1.0), 2.6, 0.0, 0.7, true),
        n => panic!("немає будови {n}"),
    }
}
thread_local! {
    static MESH: RefCell<HashMap<(Shape, u32), Gd<ArrayMesh>>> = RefCell::new(HashMap::new());
    static MATS: RefCell<HashMap<(String, u8), Gd<StandardMaterial3D>>> = RefCell::new(HashMap::new());
}
pub fn drop_all() {
    MESH.with(|m| m.borrow_mut().clear());
    MATS.with(|m| m.borrow_mut().clear());
}

/// Гранчаста форма висотою й шириною 1 навколо нуля.
fn form(s: Shape, seed: u32) -> Gd<ArrayMesh> {
    if let Some(m) = MESH.with(|m| m.borrow().get(&(s, seed)).cloned()) {
        return m;
    }
    let mut r = seeded(seed as u64 * 71 + 5);
    let mut rnd = |a: f32, b: f32| r.randf_range(a, b);
    // кільця точок від низу до верху
    let (rings, sides): (Vec<(f32, f32)>, usize) = match s {
        Shape::Rock => (vec![(-0.5, 0.24), (-0.3, 0.43), (0.05, 0.5), (0.34, 0.4), (0.5, 0.2)], 7),
        Shape::Block => (vec![(-0.5, 0.52), (-0.42, 0.62), (0.42, 0.62), (0.5, 0.52)], 4),
        Shape::Crystal => (vec![(-0.5, 0.08), (-0.28, 0.42), (0.22, 0.46), (0.62, 0.02)], 6),
    };
    let wild = if s == Shape::Rock { 0.16 } else if s == Shape::Crystal { 0.07 } else { 0.0 };
    let pts: Vec<Vec<Vector3>> = rings
        .iter()
        .enumerate()
        .map(|(k, (y, w))| {
            (0..sides)
                .map(|i| {
                    let a = (i as f32 + if s == Shape::Rock { k as f32 * 0.5 } else { 0.5 }) / sides as f32 * TAU;
                    let q = w * (1.0 + rnd(-wild, wild));
                    v3(a.cos() * q, y + rnd(-wild, wild) * 0.3, a.sin() * q)
                })
                .collect()
        })
        .collect();
    let mut st = SurfaceTool::new_gd();
    st.begin(PrimitiveType::TRIANGLES);
    st.set_smooth_group(u32::MAX);
    let mut tri = |a: Vector3, mut b: Vector3, mut c: Vector3| {
        if (b - a).cross(c - a).dot((a + b + c) / 3.0) > 0.0 {
            std::mem::swap(&mut b, &mut c);
        }
        for p in [a, b, c] {
            st.add_vertex(p);
        }
    };
    for k in 0..rings.len() - 1 {
        for i in 0..sides {
            let j = (i + 1) % sides;
            tri(pts[k][i], pts[k][j], pts[k + 1][i]);
            tri(pts[k][j], pts[k + 1][j], pts[k + 1][i]);
        }
    }
    for (k, y) in [(0, rings[0].0), (rings.len() - 1, rings[rings.len() - 1].0)] {
        for i in 0..sides {
            tri(v3(0.0, y, 0.0), pts[k][i], pts[k][(i + 1) % sides]);
        }
    }
    st.generate_normals();
    let m = st.commit().unwrap();
    MESH.with(|x| x.borrow_mut().insert((s, seed), m.clone()));
    m
}
/// Матеріал: 0 — тіло, 1 — другий колір, 2 — світло.
fn skin(n: &str, k: &Kind, i: u8) -> Gd<StandardMaterial3D> {
    MATS.with(|m| {
        m.borrow_mut()
            .entry((n.into(), i))
            .or_insert_with(|| {
                let hot = n == "fire" && i == 1;
                let mut q = match i {
                    0 => mat(k.main, if k.metal > 0.3 { 0.42 } else { 0.88 }, k.metal, 0.0),
                    1 => mat(k.side, if k.metal > 0.3 { 0.5 } else { 0.85 }, k.metal, if hot { 1.6 } else { 0.0 }),
                    _ => mat(k.glow, 0.5, 0.0, k.power),
                };
                if k.solid < 1.0 && i < 2 {
                    let mut c = if i == 0 { k.main } else { k.side };
                    c.a = k.solid;
                    q.set_albedo(c);
                    q.set_transparency(Transparency::ALPHA);
                    q.set_cull_mode(CullMode::BACK);
                    q.set_blend_mode(BlendMode::MIX);
                    q.set_feature(base_material_3d::Feature::EMISSION, true);
                    q.set_emission(c);
                    q.set_emission_energy_multiplier(0.35);
                }
                q
            })
            .clone()
    })
}

/// Збирає істоту: брили тримаються за кістки, тож рухаються, як людина.
pub fn build(d: &Look) -> Gd<Node3D> {
    let n = d.build.unwrap();
    let k = kind(&n);
    let mut root = node3();
    let src = inst("res://assets/chars/Male_Peasant.gltf");
    let mut sk: Gd<Skeleton3D> = find(&src.clone().upcast()).unwrap();
    sk.get_parent().unwrap().remove_child(&sk);
    sk.set_owner(Gd::null_arg());
    for mut m in sk.get_children().iter_shared() {
        sk.remove_child(&m);
        m.set_owner(Gd::null_arg());
        m.free();
    }
    src.free();
    sk.set_name("Skeleton3D");
    root.add_child(&sk);
    let mut ap = AnimationPlayer::new_alloc();
    ap.set_name("AP");
    root.add_child(&ap);
    ap.add_animation_library("", &crate::art::lib());
    let rest = |b: &str| {
        let i = sk.find_bone(b);
        assert!(i >= 0, "немає кістки {b}");
        sk.get_bone_global_rest(i)
    };
    let (heavy, slim) = (if k.shape == Shape::Block { 1.12 } else { 1.0 }, if k.tail { 0.78 } else { 1.0 });
    // кістка, до якої кістки тягнеться, ширина, глибина, матеріал, запас довжини
    let mut l: Vec<(&str, &str, f32, f32, u8, f32)> = vec![
        ("spine_01", "spine_03", 0.4, 0.3, 1, 1.5),
        ("spine_03", "neck_01", 0.62, 0.44, 0, 1.9),
        ("upperarm_l", "lowerarm_l", 0.24, 0.24, 0, 1.15),
        ("upperarm_r", "lowerarm_r", 0.24, 0.24, 0, 1.15),
        ("lowerarm_l", "hand_l", 0.25, 0.25, 1, 1.2),
        ("lowerarm_r", "hand_r", 0.25, 0.25, 1, 1.2),
        ("hand_l", "middle_02_l", 0.26, 0.24, 0, 1.7),
        ("hand_r", "middle_02_r", 0.26, 0.24, 0, 1.7),
    ];
    if !k.tail {
        l.extend([
            ("pelvis", "spine_01", 0.44, 0.34, 0, 2.4),
            ("thigh_l", "calf_l", 0.27, 0.27, 0, 1.05),
            ("thigh_r", "calf_r", 0.27, 0.27, 0, 1.05),
            ("calf_l", "foot_l", 0.25, 0.25, 1, 1.05),
            ("calf_r", "foot_r", 0.25, 0.25, 1, 1.05),
            ("foot_l", "ball_l", 0.24, 0.2, 0, 1.9),
            ("foot_r", "ball_r", 0.24, 0.2, 0, 1.9),
        ]);
    }
    let add = |bone: &str, m: Gd<MeshInstance3D>| {
        let mut b = BoneAttachment3D::new_alloc();
        sk.clone().add_child(&b);
        b.set_bone_name(bone);
        b.add_child(&m);
    };
    let piece = |s: Shape, seed: u32, i: u8| {
        let mut m = mi(&form(s, seed));
        m.set_material_override(&skin(&n, &k, i));
        if k.solid < 1.0 {
            no_shadow(&mut m);
        }
        m
    };
    for (i, (a, b, w, dp, c, more)) in l.into_iter().enumerate() {
        let t = rest(a);
        let z = t.affine_inverse() * rest(b).origin;
        let len = z.length().max(0.02);
        let y = z / len;
        // глибина дивиться туди, куди дивиться істота
        let mut f = t.basis.inverse() * Vector3::BACK;
        f = (f - y * f.dot(y)).normalized_or_zero();
        let f = if f.length() < 0.5 { y.cross(Vector3::RIGHT).normalized_or_zero() } else { f };
        let r = y.cross(f);
        let mut m = piece(k.shape, i as u32 % 5, c);
        m.set_transform(xform(Basis::from_cols(r * w * heavy * slim, y * len * more, f * dp * heavy * slim), z * 0.5));
        add(a, m);
    }
    // голова й очі, серцевина на грудях
    let t = rest("Head");
    let inv = t.basis.inverse();
    let at = |p: Vector3| inv * p;
    let up = |x: f32, y: f32, z: f32| Basis::from_cols(inv * v3(x, 0.0, 0.0), inv * v3(0.0, y, 0.0), inv * v3(0.0, 0.0, z));
    let mut h = piece(k.shape, 3, 0);
    h.set_transform(xform(up(0.29 * heavy, 0.32, 0.29), at(v3(0.0, 0.1, 0.02))));
    add("Head", h);
    for s in [-1.0, 1.0] {
        let mut e = piece(Shape::Rock, 1, 2);
        e.set_transform(xform(up(0.06, 0.04, 0.05), at(v3(0.062 * s, 0.12, 0.145))));
        add("Head", e);
    }
    let c = rest("spine_03");
    let ci = c.basis.inverse();
    let bas = |x: f32, y: f32, z: f32| Basis::from_cols(ci * v3(x, 0.0, 0.0), ci * v3(0.0, y, 0.0), ci * v3(0.0, 0.0, z));
    let mut core = piece(if k.shape == Shape::Block { Shape::Block } else { Shape::Crystal }, 2, 2);
    core.set_transform(xform(bas(0.14, 0.18, 0.1), ci * v3(0.0, 0.12, 0.2 * heavy)));
    add("spine_03", core);
    match n.s() {
        // язики полум'я й крижані шпилі на плечах і голові
        "fire" | "ice" => {
            for (i, (x, y, z, h, a)) in [(-0.24, 0.3, -0.04, 0.42, 0.5), (0.24, 0.3, -0.04, 0.42, -0.5), (0.0, 0.34, -0.14, 0.55, 0.0), (-0.12, 0.38, -0.1, 0.36, 0.25), (0.12, 0.38, -0.1, 0.36, -0.25)].into_iter().enumerate() {
                let mut m = piece(Shape::Crystal, i as u32 % 4, if n == "fire" { 2 } else { 1 });
                m.set_transform(xform(ci * Basis::from_axis_angle(Vector3::BACK, a) * Basis::from_scale(v3(0.14, h, 0.14)), ci * v3(x, y, z)));
                add("spine_03", m);
            }
        }
        "stone" => {
            for (i, x) in [-0.27, 0.27].into_iter().enumerate() {
                let mut m = piece(Shape::Rock, 4 - i as u32, 1);
                m.set_transform(xform(bas(0.34, 0.26, 0.36), ci * v3(x, 0.24, 0.0)));
                add("spine_03", m);
            }
        }
        "iron" | "bronze" | "first" => {
            for x in [-0.32, 0.32] {
                let mut m = piece(Shape::Block, 0, 1);
                m.set_transform(xform(bas(0.24, 0.16, 0.34), ci * v3(x, 0.2, 0.0)));
                add("spine_03", m);
            }
        }
        _ => {}
    }
    if k.tail {
        let t = rest("spine_01");
        let i = t.basis.inverse();
        for (j, (y, w, h)) in [(-0.12, 0.34, 0.4), (-0.38, 0.24, 0.36), (-0.6, 0.14, 0.32)].into_iter().enumerate() {
            let mut m = piece(k.shape, j as u32, (j % 2) as u8);
            m.set_transform(xform(Basis::from_cols(i * v3(w, 0.0, 0.0), i * v3(0.0, -h, 0.0), i * v3(0.0, 0.0, w)), i * v3(0.0, y, -0.03 * j as f32)));
            add("spine_01", m);
        }
        sk.set_position(v3(0.0, 0.25, 0.0));
    }
    if let Some(h) = &d.right {
        crate::art::hold(&mut sk, "hand_r", h);
    }
    root.set_scale(Vector3::ONE * d.size());
    root
}
