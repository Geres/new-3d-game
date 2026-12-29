//! Оздоби на людях: плащі, пір'я, хутро, кристали, сагайдаки. Кожна сідає на свою кістку.
use crate::art::{hold_node, rod};
use crate::util::*;
use godot::classes::base_material_3d::CullMode;
use godot::classes::mesh::PrimitiveType;
use godot::classes::*;
use godot::prelude::*;

/// Одна оздоба: назва й кольори через «|», наприклад `cape|0.4,0.05,0.05|0.8,0.6,0.2|1`.
pub fn put(sk: &mut Gd<Skeleton3D>, s: &str) {
    if s.starts_with('+') {
        return crate::folk::put(sk, s);
    }
    if s.starts_with('~') {
        return crate::folk::mist(sk, s);
    }
    let mut p = s.split('|');
    let k = p.next().unwrap_or("");
    let mut col = |d: Color| -> Color {
        let v: Vec<f32> = p.next().unwrap_or("").split(',').filter_map(|x| x.parse().ok()).collect();
        if v.len() == 3 { rgb(v[0], v[1], v[2]) } else { d }
    };
    match k {
        "cape" | "rags" | "shroud" | "furcape" => {
            let (a, b) = (col(rgb(0.4, 0.05, 0.05)), col(rgb(0.7, 0.5, 0.2)));
            let mark = s.split('|').nth(3).and_then(|x| x.parse().ok()).unwrap_or(0);
            cape(sk, k, a, b, mark);
        }
        "ice" => crystals(sk, false),
        "icecrown" => crystals(sk, true),
        "quiver" => quiver(sk, col(rgb(0.3, 0.18, 0.1)), col(rgb(0.8, 0.8, 0.8))),
        "feathers" => feathers(sk, col(rgb(0.1, 0.25, 0.6)), col(rgb(0.06, 0.06, 0.08))),
        "furcollar" => collar(sk, col(rgb(0.4, 0.28, 0.18))),
        "circlet" => circlet(sk, col(rgb(0.9, 0.7, 0.3)), col(rgb(0.8, 0.1, 0.1))),
        "wreath" => wreath(sk),
        "jester" => jester(sk, col(rgb(0.6, 0.1, 0.35)), col(rgb(0.85, 0.65, 0.15))),
        "kettle" => kettle(sk, col(rgb(0.16, 0.15, 0.15))),
        "runes" => runes(sk, col(rgb(0.4, 0.75, 1.0))),
        "pads" => pads(sk, col(rgb(0.7, 0.72, 0.76)), col(rgb(0.8, 0.6, 0.25))),
        "tusks" => tusks(sk),
        "weeds" => weeds(sk, col(rgb(0.14, 0.24, 0.09))),
        "embers" => embers(sk),
        "bow" => {
            let mut o = crate::art::weapon("@bow");
            o.set_position(v3(-0.05, 0.02, -0.17));
            o.set_rotation_degrees(v3(8.0, 90.0, 32.0));
            hold_node(sk, "spine_03", &o);
        }
        _ => godot_warn!("немає оздоби {k}"),
    }
}
/// Полотнище за спиною, трохи обгортає плечі.
fn cape(sk: &mut Gd<Skeleton3D>, kind: &str, a: Color, b: Color, mark: i32) {
    let (nx, ny) = (64, 36);
    let mut st = SurfaceTool::new_gd();
    st.begin(PrimitiveType::TRIANGLES);
    let long = match kind { "rags" => 1.05, "shroud" => 1.25, "furcape" => 1.0, _ => 1.12 };
    for y in 0..=ny {
        for x in 0..=nx {
            let (u, v) = (x as f32 / nx as f32, y as f32 / ny as f32);
            let s = u * 2.0 - 1.0;
            let half = lerp(0.2, 0.42, v.powf(0.75));
            let wrap_ = (1.0 - v * 0.75) * s.abs().powf(2.0) * 0.2;
            let fold = (u * TAU * 5.0).sin() * 0.022 * v;
            st.set_uv(v2(u, v));
            st.add_vertex(v3(s * half, 0.15 - s.abs().powi(3) * 0.03 * (1.0 - v) - v * long, -0.158 - v.sqrt() * 0.05 + wrap_ + fold));
        }
    }
    for y in 0..ny {
        for x in 0..nx {
            let i = y * (nx + 1) + x;
            for k in [i, i + 1, i + nx + 1, i + 1, i + nx + 2, i + nx + 1] {
                st.add_index(k);
            }
        }
    }
    st.generate_normals();
    let mut m = shader("cape");
    m.set_shader_parameter("col", &a.to_variant());
    m.set_shader_parameter("trim", &b.to_variant());
    m.set_shader_parameter("sign_", &mark.to_variant());
    m.set_shader_parameter("ragged", &(match kind { "rags" | "shroud" => 1.0, "furcape" => 0.45, _ => 0.0 }).to_variant());
    m.set_shader_parameter("ghost", &(if kind == "shroud" { 1.0 } else { 0.0 }).to_variant());
    m.set_shader_parameter("fur", &(if kind == "furcape" { 1.0 } else { 0.0 }).to_variant());
    m.set_shader_parameter("glow", &(if mark == 3 { 1.6 } else { 0.0 }).to_variant());
    st.set_material(&m);
    let mut o = mi(&st.commit().unwrap());
    o.set_name("Cape");
    if kind == "shroud" {
        no_shadow(&mut o);
    }
    hold_node(sk, "spine_03", &o.upcast());
}
/// У вікнах і на портретах крила розкриті на весь розмах.
pub fn spread(n: &Gd<Node3D>) {
    n.clone().set_meta("spread", &true.to_variant());
    for mut m in crate::art::meshes(n) {
        let nm = m.get_name().to_string();
        if nm.starts_with("Wings") {
            m.set_meta("fold", &0.0f32.to_variant());
            m.set_instance_shader_parameter("fold", &0.0f32.to_variant());
        } else if nm == "S" {
            m.set_instance_shader_parameter("open_", &1.0f32.to_variant());
        }
    }
}
/// Як плащ поводиться зараз: біг і сидіння верхи.
pub fn drape(n: &Gd<Node3D>, run: Option<f32>, sit: Option<f32>, still: bool) {
    for mut m in crate::art::meshes(n) {
        if m.get_name().to_string().starts_with("Wings") && run.is_some() {
            // крила: у спокої складені за спиною, у русі й ударі розкриті
            let to = if still && !n.has_meta("spread") { 1.0f32 } else { 0.0 };
            if m.get_meta_ex("fold").default(&(-1.0f32).to_variant()).done().to::<f32>() != to {
                let fresh = !m.has_meta("fold") || !m.is_inside_tree();
                m.set_meta("fold", &to.to_variant());
                if fresh {
                    m.set_instance_shader_parameter("fold", &to.to_variant());
                } else {
                    m.create_tween().tween_property(&m, "instance_shader_parameters/fold", &to.to_variant(), if to > 0.5 { 0.5 } else { 0.18 });
                }
            }
        }
        if m.get_name().to_string().starts_with("Cape") {
            if let Some(r) = run {
                m.set_instance_shader_parameter("run", &r.to_variant());
            }
            if let Some(s) = sit {
                m.set_instance_shader_parameter("sit", &s.to_variant());
            }
        }
    }
}
fn cone(a: Vector3, b: Vector3, r: f32, sides: i32, m: &Gd<StandardMaterial3D>) -> Gd<MeshInstance3D> {
    let mut o = rod(a, b, r, m);
    let mut c: Gd<CylinderMesh> = o.get_mesh().unwrap().cast();
    c.set_top_radius(0.0);
    c.set_radial_segments(sides);
    o.set_mesh(&c);
    o
}
fn crystals(sk: &mut Gd<Skeleton3D>, crown: bool) {
    let mut m = mat(rgb(0.5, 0.76, 0.92), 0.08, 0.15, 0.0);
    m.set_feature(base_material_3d::Feature::EMISSION, true);
    m.set_emission(rgb(0.08, 0.26, 0.42));
    m.set_specular(0.8);
    if crown {
        for k in 0..11 {
            let a = TAU * k as f32 / 11.0;
            let h = 0.12 + 0.12 * ((k * 7 % 5) as f32 / 4.0) + if k % 11 == 3 { 0.1 } else { 0.0 };
            let (x, z) = (a.cos(), a.sin());
            hold_node(sk, "Head", &cone(v3(x * 0.1, 0.14, z * 0.125 + 0.015), v3(x * 0.155, 0.15 + h, z * 0.19 + 0.015), 0.024, 5, &m).upcast());
        }
        return;
    }
    for (bone, side) in [("upperarm_l", 1.0f32), ("upperarm_r", -1.0)] {
        let i = sk.find_bone(bone);
        let inv = sk.get_bone_global_rest(i).basis.orthonormalized().inverse();
        for (o, d, r) in [(v3(0.02, 0.05, 0.0), v3(0.35, 1.0, -0.1), 0.034), (v3(0.05, 0.03, 0.05), v3(0.8, 0.8, 0.3), 0.026), (v3(0.03, 0.03, -0.06), v3(0.5, 0.9, -0.6), 0.03), (v3(0.09, 0.0, 0.0), v3(1.0, 0.45, 0.0), 0.02)] {
            let f = |v: Vector3| inv * v3(v.x * side, v.y, v.z);
            hold_node(sk, bone, &cone(f(o), f(o + d.normalized_or_zero() * (r * 6.0)), r, 5, &m).upcast());
        }
    }
    for (y, z, h) in [(0.02, -0.12, 0.2), (-0.1, -0.13, 0.16), (-0.21, -0.12, 0.12)] {
        hold_node(sk, "spine_03", &cone(v3(0.02, y, z), v3(0.05, y + h * 0.7, z - h * 0.8), 0.03, 5, &m).upcast());
    }
}
fn quiver(sk: &mut Gd<Skeleton3D>, leather: Color, vane: Color) {
    let mut n = node3();
    let m = mat(leather, 0.8, 0.0, 0.0);
    n.add_child(&rod(v3(0.0, -0.28, 0.0), v3(0.0, 0.22, 0.0), 0.055, &m));
    n.add_child(&rod(v3(0.0, 0.18, 0.0), v3(0.0, 0.235, 0.0), 0.062, &mat(leather.darkened(0.4), 0.7, 0.0, 0.0)));
    let wood = mat(rgb(0.6, 0.45, 0.28), 0.8, 0.0, 0.0);
    let mut f = mat(vane, 0.85, 0.0, 0.0);
    f.set_cull_mode(CullMode::DISABLED);
    for k in 0..7 {
        let a = k as f32 * 2.4;
        let (x, z, h) = (a.cos() * 0.032, a.sin() * 0.032, 0.36 + (k % 3) as f32 * 0.025);
        n.add_child(&rod(v3(x, 0.1, z), v3(x * 1.4, h, z * 1.4), 0.0045, &wood));
        for r in 0..2 {
            let mut q = QuadMesh::new_gd();
            q.set_size(v2(0.035, 0.085));
            q.set_material(&f);
            let mut o = mi_at(&q, v3(x * 1.35, h - 0.055, z * 1.35));
            o.set_rotation(v3(0.0, a + r as f32 * PI / 2.0, 0.0));
            n.add_child(&o);
        }
    }
    n.set_position(v3(-0.1, 0.02, -0.18));
    n.set_rotation_degrees(v3(-6.0, 0.0, -24.0));
    hold_node(sk, "spine_03", &n);
}
/// Перо: вигнутий листок із стрижнем.
fn feather(len: f32, a: Color, b: Color) -> Gd<ArrayMesh> {
    let mut st = SurfaceTool::new_gd();
    st.begin(PrimitiveType::TRIANGLES);
    let n = 10;
    let p = |i: i32, s: f32| {
        let t = i as f32 / n as f32;
        let w = (t * PI * 0.93 + 0.12).sin().max(0.0).powf(0.7) * 0.034;
        (v3(s * w, -t * len, t * t * 0.05 + s.abs() * -0.008), if (i / 2) % 2 == 0 && t > 0.15 && t < 0.75 { a.lerp(Color::WHITE, 0.28) } else if t > 0.78 { b } else { a })
    };
    for i in 0..n {
        for s in [-1.0f32, 1.0] {
            for (j, e) in if s > 0.0 { [(i, 0.0), (i, s), (i + 1, 0.0), (i, s), (i + 1, s), (i + 1, 0.0)] } else { [(i, s), (i, 0.0), (i + 1, 0.0), (i, s), (i + 1, 0.0), (i + 1, s)] } {
                let (v, c) = p(j, e);
                st.set_color(c);
                st.add_vertex(v);
            }
        }
    }
    st.generate_normals();
    let mut m = mat(Color::WHITE, 0.6, 0.0, 0.0);
    m.set_flag(base_material_3d::Flags::ALBEDO_FROM_VERTEX_COLOR, true);
    m.set_flag(base_material_3d::Flags::SRGB_VERTEX_COLOR, true);
    m.set_cull_mode(CullMode::DISABLED);
    st.set_material(&m);
    st.commit().unwrap()
}
/// Наплічник із пір'я сойки.
fn feathers(sk: &mut Gd<Skeleton3D>, a: Color, b: Color) {
    let (big, small) = (feather(0.27, a, b), feather(0.19, b.lerp(a, 0.25), b));
    for row in 0..3 {
        let n = 17 - row * 2;
        for k in 0..n {
            let t = k as f32 / (n - 1) as f32 * 2.0 - 1.0;
            // дуга від ключиці через спину до ключиці
            let ang = t * 2.25;
            let r = 0.2 - row as f32 * 0.028;
            let mut o = mi(if row == 2 { &small } else { &big });
            o.set_position(v3(ang.sin() * r * 1.12, 0.1 + row as f32 * 0.045 - t.abs() * 0.015, -ang.cos() * r * 0.72 - 0.0));
            o.set_basis(Basis::from_axis_angle(Vector3::UP, PI - ang) * Basis::from_axis_angle(Vector3::RIGHT, -0.62 - row as f32 * 0.12));
            hold_node(sk, "spine_03", &o.upcast());
        }
    }
}
/// Хутряний комір: багато густих пасм.
fn collar(sk: &mut Gd<Skeleton3D>, c: Color) {
    let mut st = SurfaceTool::new_gd();
    st.begin(PrimitiveType::TRIANGLES);
    let mut d = 17u32;
    let mut r = || {
        d = d.wrapping_mul(1664525).wrapping_add(1013904223);
        (d >> 8) as f32 / 16777216.0
    };
    for _ in 0..7000 {
        let ang = (r() * 2.0 - 1.0) * 2.55;
        let q = r() * TAU;
        let (ring_, tube) = (0.165, 0.062);
        let o = v3(ang.sin() * (ring_ * 1.28 + tube * q.cos()), 0.12 + tube * q.sin() * 0.85, -ang.cos() * (ring_ * 0.82 + tube * q.cos()));
        let out = v3(ang.sin() * q.cos(), q.sin() * 0.6 - 0.55, -ang.cos() * q.cos()).normalized_or_zero();
        let tip = o + (out + v3(r() - 0.5, r() * 0.5 - 0.5, r() - 0.5) * 0.7).normalized_or_zero() * (0.04 + r() * 0.045);
        let side = out.cross(v3(r() - 0.5, r() - 0.5, r() - 0.5)).normalized_or_zero() * 0.0038;
        let k = 0.55 + r() * 0.7;
        for (v, s) in [(o - side, 0.45), (o + side, 0.45), (tip, 1.25)] {
            st.set_color(rgb(c.r * k * s, c.g * k * s, c.b * k * s));
            st.set_normal(out);
            st.add_vertex(v);
        }
    }
    let mut m = mat(Color::WHITE, 0.95, 0.0, 0.0);
    m.set_flag(base_material_3d::Flags::ALBEDO_FROM_VERTEX_COLOR, true);
    m.set_flag(base_material_3d::Flags::SRGB_VERTEX_COLOR, true);
    m.set_cull_mode(CullMode::DISABLED);
    st.set_material(&m);
    hold_node(sk, "spine_03", &mi(&st.commit().unwrap()).upcast());
}
/// Обруч довкола чола: сидить на волоссі, спереду трохи нижче.
fn band(m: &Gd<StandardMaterial3D>, thin: f32) -> Gd<Node3D> {
    let mut n = node3();
    let mut t = TorusMesh::new_gd();
    t.set_inner_radius(0.955);
    t.set_outer_radius(1.0);
    t.set_rings(48);
    t.set_ring_segments(10);
    t.set_material(m);
    let mut o = mi(&t);
    o.set_scale(v3(0.092, thin, 0.118));
    n.add_child(&o);
    n.set_position(v3(0.0, 0.158, 0.012));
    n.set_rotation_degrees(v3(9.0, 0.0, 0.0));
    n
}
fn circlet(sk: &mut Gd<Skeleton3D>, gold: Color, gem: Color) {
    let m = mat(gold, 0.26, 0.85, 0.0);
    let mut n = band(&m, 0.20);
    let stone = mat(gem, 0.06, 0.1, 0.35);
    for (a, s) in [(0.0f32, 1.0f32), (0.34, 0.55), (-0.34, 0.55), (0.62, 0.4), (-0.62, 0.4)] {
        let p = v3(a.sin() * 0.092, 0.0, a.cos() * 0.118);
        let mut g = mi_at(&ball(0.011 * s, &stone), p);
        g.set_scale(v3(0.85, 1.3, 0.6));
        n.add_child(&g);
        let mut r = mi_at(&ball(0.0135 * s, &m), p - v3(a.sin(), 0.0, a.cos()) * 0.003);
        r.set_scale(v3(0.95, 1.35, 0.5));
        n.add_child(&r);
    }
    hold_node(sk, "Head", &n);
}
/// Блазенський ковпак: три роги, на кожному дзвоник.
fn jester(sk: &mut Gd<Skeleton3D>, a: Color, b: Color) {
    let (m, k) = ([mat(a, 0.9, 0.0, 0.0), mat(b, 0.9, 0.0, 0.0)], mat(rgb(0.9, 0.7, 0.3), 0.25, 0.85, 0.0));
    let mut n = node3();
    let mut cap = mi_at(&ball(0.1, &m[0]), v3(0.0, 0.165, -0.004));
    cap.set_scale(v3(1.02, 0.78, 1.24));
    n.add_child(&cap);
    for (i, (yaw, tip)) in [(90.0f32, 0.0f32), (-90.0, 0.0), (180.0, 0.03)].into_iter().enumerate() {
        let d = v3(rad(yaw).sin(), 0.0, rad(yaw).cos());
        let p = |t: f32| v3(0.0, 0.2, 0.0) + d * (0.02 + t * 0.2) + v3(0.0, (t * PI * 0.8).sin() * 0.1 - t * t * 0.12 + tip, 0.0);
        for q in 0..9 {
            let (s, e) = (q as f32 / 9.0, (q + 1) as f32 / 9.0);
            let mut o = rod(p(s), p(e), 0.064 * (1.0 - s * 0.82), &m[(i + 1) % 2]);
            let mut c: Gd<CylinderMesh> = o.get_mesh().unwrap().cast();
            c.set_top_radius(0.064 * (1.0 - e * 0.82));
            o.set_mesh(&c);
            n.add_child(&o);
        }
        n.add_child(&mi_at(&ball(0.02, &k), p(1.0) - v3(0.0, 0.012, 0.0)));
    }
    hold_node(sk, "Head", &n);
}
/// Казанок замість шолома: вінця, дужка й вушка.
fn kettle(sk: &mut Gd<Skeleton3D>, c: Color) {
    let m = mat(c, 0.5, 0.7, 0.0);
    let mut n = node3();
    n.set_position(v3(0.0, 0.135, 0.004));
    let mut pot = mi_at(&ball(0.108, &m), v3(0.0, 0.03, 0.0));
    pot.set_scale(v3(1.0, 0.95, 1.2));
    n.add_child(&pot);
    let mut t = TorusMesh::new_gd();
    t.set_inner_radius(0.1);
    t.set_outer_radius(0.12);
    t.set_material(&m);
    let mut r = mi_at(&t, v3(0.0, 0.015, 0.0));
    r.set_scale(v3(1.0, 0.9, 1.2));
    n.add_child(&r);
    let p = |t: f32| v3((t * PI).cos() * 0.118, 0.03 - (t * PI).sin() * 0.0, (t * PI).sin() * -0.17);
    for k in 0..12 {
        n.add_child(&rod(p(k as f32 / 12.0), p((k + 1) as f32 / 12.0), 0.004, &m));
    }
    hold_node(sk, "Head", &n);
}
/// Вінок знахарки: листя, маки й ромашки довкола голови.
fn wreath(sk: &mut Gd<Skeleton3D>) {
    let mut n = band(&mat(rgb(0.16, 0.22, 0.07), 0.9, 0.0, 0.0), 0.24);
    let green = [mat(rgb(0.14, 0.27, 0.07), 0.8, 0.0, 0.0), mat(rgb(0.22, 0.34, 0.1), 0.8, 0.0, 0.0)];
    let bloom = [mat(rgb(0.62, 0.05, 0.04), 0.7, 0.0, 0.0), mat(rgb(0.85, 0.83, 0.76), 0.7, 0.0, 0.0), mat(rgb(0.2, 0.3, 0.75), 0.7, 0.0, 0.0)];
    for k in 0..64 {
        let a = TAU * k as f32 / 64.0;
        let p = v3(a.sin() * 0.093, 0.0, a.cos() * 0.119);
        let out = v3(a.sin(), 0.0, a.cos());
        let up = if k % 2 == 0 { 0.02 } else { -0.013 };
        n.add_child(&cone(p, p + out * 0.012 + v3(a.cos() * 0.02, up, -a.sin() * 0.02), 0.007, 4, &green[k % 2]));
        if k % 5 == 0 {
            let mut f = mi_at(&ball(0.013, &bloom[(k / 5) % 3]), p + out * 0.005 + v3(0.0, 0.004, 0.0));
            f.set_scale(v3(1.0, 0.75, 1.0));
            n.add_child(&f);
        }
    }
    hold_node(sk, "Head", &n);
}
/// Рунні таблички повільно кружляють довкола.
fn runes(sk: &mut Gd<Skeleton3D>, c: Color) {
    let mut n = node3();
    let stone = mat(rgb(0.16, 0.18, 0.24), 0.5, 0.2, 0.0);
    let lit = mat(c, 0.3, 0.0, 2.2);
    for k in 0..5 {
        let a = TAU * k as f32 / 5.0;
        let mut o = node3();
        let mut b = BoxMesh::new_gd();
        b.set_size(v3(0.062, 0.092, 0.014));
        b.set_material(&stone);
        o.add_child(&mi(&b));
        let z = 0.0085;
        let l: &[(f32, f32, f32, f32)] = match k {
            0 => &[(0.0, -0.03, 0.0, 0.03), (0.0, 0.03, 0.018, 0.012), (0.0, 0.004, 0.018, -0.014)],
            1 => &[(-0.015, -0.03, -0.015, 0.03), (0.015, -0.03, 0.015, 0.03), (-0.015, 0.012, 0.015, -0.012)],
            2 => &[(0.0, 0.03, 0.018, 0.0), (0.018, 0.0, 0.0, -0.03), (0.0, -0.03, -0.018, 0.0), (-0.018, 0.0, 0.0, 0.03)],
            3 => &[(0.0, -0.03, 0.0, 0.03), (-0.018, 0.012, 0.0, 0.03), (0.018, 0.012, 0.0, 0.03)],
            _ => &[(-0.016, 0.03, 0.016, 0.006), (0.016, 0.006, -0.016, -0.008), (-0.016, -0.008, 0.016, -0.03)],
        };
        for s in [1.0f32, -1.0] {
            for q in l {
                o.add_child(&rod(v3(q.0, q.1, z * s), v3(q.2, q.3, z * s), 0.0032, &lit));
            }
        }
        o.set_position(v3(a.sin() * 0.47, -0.08 + (k % 2) as f32 * 0.12, a.cos() * 0.47));
        o.set_rotation(v3(0.0, a, 0.12));
        n.add_child(&o);
    }
    n.set_name("Orbit");
    let me = n.clone();
    on(&n, "ready", move || {
        if !me.is_instance_valid() {
            return;
        }
        let mut t = me.clone().create_tween();
        t.set_loops();
        t.tween_property(&me, "rotation:y", &TAU.to_variant(), 14.0).from(&0.0f32.to_variant());
    });
    hold_node(sk, "spine_01", &n);
}
/// Сталеві наплічники з облямівкою.
fn pads(sk: &mut Gd<Skeleton3D>, c: Color, edge: Color) {
    let (m, e) = (mat(c, 0.32, 0.6, 0.0), mat(edge, 0.3, 0.7, 0.0));
    for (bone, side) in [("upperarm_l", 1.0f32), ("upperarm_r", -1.0)] {
        let i = sk.find_bone(bone);
        let inv = sk.get_bone_global_rest(i).basis.orthonormalized().inverse();
        for k in 0..3 {
            let kf = k as f32;
            let mut s = SphereMesh::new_gd();
            s.set_radius(0.088 - kf * 0.007);
            s.set_height(0.088 - kf * 0.007);
            s.set_is_hemisphere(true);
            s.set_radial_segments(28);
            s.set_rings(12);
            s.set_material(&m);
            let mut o = mi(&s);
            let tilt = Basis::from_axis_angle(v3(0.0, 0.0, 1.0), -side * (0.45 + kf * 0.42));
            o.set_transform(Transform3D::new(inv * tilt, inv * v3(side * (0.0 + kf * 0.038), 0.012 - kf * 0.045, 0.0)));
            hold_node(sk, bone, &o.upcast());
            let mut t = TorusMesh::new_gd();
            t.set_inner_radius(0.082 - kf * 0.007);
            t.set_outer_radius(0.091 - kf * 0.007);
            t.set_rings(28);
            t.set_ring_segments(8);
            t.set_material(&e);
            let mut o = mi(&t);
            o.set_transform(Transform3D::new(inv * tilt, inv * v3(side * (0.0 + kf * 0.038), 0.012 - kf * 0.045, 0.0)));
            hold_node(sk, bone, &o.upcast());
        }
    }
}
/// Наплічник із турячих рогів.
fn tusks(sk: &mut Gd<Skeleton3D>) {
    let bone_ = mat(rgb(0.72, 0.62, 0.46), 0.5, 0.0, 0.0);
    let dark = mat(rgb(0.16, 0.11, 0.08), 0.5, 0.0, 0.0);
    for side in [1.0f32, -1.0] {
        let p = |t: f32| v3(side * (0.17 + 0.13 * (t * 1.9).sin()), 0.13 + 0.26 * t * t + 0.02, -0.03 + 0.1 * t);
        for k in 0..12 {
            let (a, b) = (k as f32 / 12.0, (k + 1) as f32 / 12.0);
            let mut o = rod(p(a), p(b), 0.03 * (1.0 - a * 0.82), if k > 7 { &dark } else { &bone_ });
            let mut c: Gd<CylinderMesh> = o.get_mesh().unwrap().cast();
            c.set_top_radius(0.03 * (1.0 - b * 0.9));
            c.set_radial_segments(14);
            o.set_mesh(&c);
            hold_node(sk, "spine_03", &o.upcast());
        }
    }
}
/// Твань: пасма водоростей на плечах, руках і голові.
fn weeds(sk: &mut Gd<Skeleton3D>, c: Color) {
    let mut st = SurfaceTool::new_gd();
    st.begin(PrimitiveType::TRIANGLES);
    let mut d = 5u32;
    let mut r = || {
        d = d.wrapping_mul(1664525).wrapping_add(1013904223);
        (d >> 8) as f32 / 16777216.0
    };
    for _ in 0..46 {
        let a = r() * TAU;
        let (mut p, len) = (v3(a.sin() * 0.21, 0.11 + r() * 0.05, a.cos() * 0.13), 0.14 + r() * 0.4);
        let w = 0.008 + r() * 0.012;
        let side = v3(a.cos(), 0.0, -a.sin());
        let k = 0.5 + r();
        for i in 0..6 {
            let q = p + v3(a.sin() * 0.012 * (1.5 - i as f32 * 0.4) + (r() - 0.5) * 0.02, -len / 6.0, a.cos() * 0.012 + (r() - 0.5) * 0.02);
            let (w0, w1) = (w * (1.0 - i as f32 / 6.5), w * (1.0 - (i + 1) as f32 / 6.5));
            st.set_color(rgb(c.r * k, c.g * k, c.b * k));
            for v in [p - side * w0, p + side * w0, q - side * w1, p + side * w0, q + side * w1, q - side * w1] {
                st.add_vertex(v);
            }
            p = q;
        }
    }
    st.generate_normals();
    let mut m = mat(Color::WHITE, 0.35, 0.0, 0.0);
    m.set_flag(base_material_3d::Flags::ALBEDO_FROM_VERTEX_COLOR, true);
    m.set_flag(base_material_3d::Flags::SRGB_VERTEX_COLOR, true);
    m.set_cull_mode(CullMode::DISABLED);
    st.set_material(&m);
    hold_node(sk, "spine_03", &mi(&st.commit().unwrap()).upcast());
}
/// Іскри, що здіймаються з тіла.
fn embers(sk: &mut Gd<Skeleton3D>) {
    let mut p = GpuParticles3D::new_alloc();
    let mut m = ParticleProcessMaterial::new_gd();
    m.set_emission_shape(particle_process_material::EmissionShape::BOX);
    m.set_emission_box_extents(v3(0.22, 0.4, 0.14));
    m.set_direction(Vector3::UP);
    m.set_spread(25.0);
    m.set_param_min(particle_process_material::Parameter::INITIAL_LINEAR_VELOCITY, 0.25);
    m.set_param_max(particle_process_material::Parameter::INITIAL_LINEAR_VELOCITY, 0.7);
    m.set_gravity(v3(0.0, 0.25, 0.0));
    let mut q = QuadMesh::new_gd();
    q.set_size(v2(0.014, 0.014));
    let mut s = mat(rgb(1.0, 0.45, 0.1), 1.0, 0.0, 4.0);
    s.set_billboard_mode(base_material_3d::BillboardMode::ENABLED);
    s.set_shading_mode(base_material_3d::ShadingMode::UNSHADED);
    q.set_material(&s);
    p.set_process_material(&m);
    p.set_draw_pass_mesh(0, &q);
    p.set_amount(22);
    p.set_lifetime(1.5);
        hold_node(sk, "spine_02", &p.upcast());
}
