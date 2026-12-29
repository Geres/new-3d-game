//! Народи: будова тіла, голови, оголена шкіра й виліплені деталі рас.
//! Пропорції міняють сам скелет і сітки на ньому, тож усі рухи й хватка зброї лишаються спільні.
use crate::art::{hold_node, inst, meshes};
use crate::db::Look;
use crate::util::*;
use godot::classes::mesh::{ArrayFormat, ArrayType, PrimitiveType};
use godot::classes::*;
use godot::prelude::*;
use std::cell::RefCell;
use std::collections::HashMap;

/// Будова тіла: у скільки разів ширші, глибші й довші частини проти людських.
#[derive(Clone, Copy)]
struct Form {
    wide: f32,
    deep: f32,
    tall: f32,
    /// Розліт плечей.
    span: f32,
    arm: (f32, f32),
    hand: f32,
    leg: (f32, f32),
    foot: f32,
    head: f32,
    neck: (f32, f32),
    /// Голова подана вперед, а живіт випнутий, м.
    fwd: f32,
    belly: f32,
}
const MAN: Form = Form { wide: 1.0, deep: 1.0, tall: 1.0, span: 1.0, arm: (1.0, 1.0), hand: 1.0, leg: (1.0, 1.0), foot: 1.0, head: 1.0, neck: (1.0, 1.0), fwd: 0.0, belly: 0.0 };
fn form(k: &str) -> Option<Form> {
    Some(match k {
        "elf" => Form { wide: 0.9, deep: 0.9, tall: 1.03, span: 0.95, arm: (0.88, 1.05), hand: 0.95, leg: (0.88, 1.09), foot: 0.95, head: 0.94, neck: (0.88, 1.18), ..MAN },
        "dwarf" => Form { wide: 1.3, deep: 1.34, tall: 0.88, span: 1.22, arm: (1.36, 0.84), hand: 1.24, leg: (1.3, 0.6), foot: 1.24, head: 1.2, neck: (1.3, 0.55), fwd: 0.01, belly: 0.05 },
        "orc" => Form { wide: 1.26, deep: 1.2, tall: 1.02, span: 1.3, arm: (1.38, 1.1), hand: 1.28, leg: (1.22, 0.9), foot: 1.16, head: 1.06, neck: (1.55, 0.66), fwd: 0.05, belly: 0.0 },
        "khan" => Form { wide: 1.4, deep: 1.3, tall: 1.04, span: 1.45, arm: (1.52, 1.1), hand: 1.36, leg: (1.32, 0.88), foot: 1.22, head: 1.0, neck: (1.7, 0.6), fwd: 0.05, belly: 0.02 },
        "goblin" => Form { wide: 0.96, deep: 0.98, tall: 0.86, span: 0.94, arm: (0.86, 1.14), hand: 1.4, leg: (0.88, 0.72), foot: 1.42, head: 1.5, neck: (0.8, 0.62), fwd: 0.055, belly: 0.05 },
        "gobking" => Form { wide: 1.6, deep: 1.7, tall: 0.92, span: 1.35, arm: (1.35, 0.98), hand: 1.4, leg: (1.35, 0.6), foot: 1.4, head: 1.55, neck: (1.4, 0.5), fwd: 0.08, belly: 0.2 },
        "ogre" => Form { wide: 1.55, deep: 1.6, tall: 1.02, span: 1.5, arm: (1.75, 1.14), hand: 1.5, leg: (1.6, 0.72), foot: 1.4, head: 0.98, neck: (1.9, 0.5), fwd: 0.09, belly: 0.2 },
        "troll" => Form { wide: 1.34, deep: 1.3, tall: 1.02, span: 1.42, arm: (1.5, 1.42), hand: 1.65, leg: (1.3, 0.74), foot: 1.5, head: 1.15, neck: (1.6, 0.55), fwd: 0.13, belly: 0.05 },
        "imp" => Form { wide: 0.86, deep: 0.9, tall: 0.88, span: 0.95, arm: (0.8, 1.16), hand: 1.3, leg: (0.84, 0.82), foot: 1.2, head: 1.3, neck: (0.8, 0.8), fwd: 0.04, belly: 0.03 },
        "fiend" => Form { wide: 1.2, deep: 1.12, tall: 1.03, span: 1.24, arm: (1.24, 1.1), hand: 1.22, leg: (1.12, 1.0), foot: 1.1, head: 1.03, neck: (1.35, 0.85), fwd: 0.02, belly: 0.0 },
        "titan" => Form { wide: 1.36, deep: 1.24, tall: 1.05, span: 1.4, arm: (1.44, 1.12), hand: 1.32, leg: (1.28, 1.0), foot: 1.2, head: 0.94, neck: (1.6, 0.75), fwd: 0.03, belly: 0.0 },
        "angel" => Form { wide: 1.02, deep: 1.0, tall: 1.04, span: 1.04, arm: (1.02, 1.04), hand: 1.0, leg: (0.98, 1.08), foot: 1.0, head: 0.95, neck: (0.98, 1.08), ..MAN },
        "gaunt" => Form { wide: 0.94, deep: 0.9, tall: 1.05, span: 1.0, arm: (0.88, 1.12), hand: 1.12, leg: (0.88, 1.1), foot: 1.0, head: 0.98, neck: (0.85, 1.1), fwd: 0.03, belly: 0.0 },
        _ => return None,
    })
}
#[derive(Default)]
struct Cache {
    shapes: HashMap<(InstanceId, String), Gd<ArrayMesh>>,
    skins: HashMap<(InstanceId, String), Gd<Skin>>,
    mats: HashMap<String, Gd<Material>>,
}
thread_local!(static F: RefCell<Cache> = RefCell::new(Cache::default()));
pub fn drop_all() {
    F.with(|f| *f.borrow_mut() = Cache::default());
}

/// Перебудовує скелет і все, що на ньому, під пропорції народу. Викликати до зброї й оздоб.
pub fn reshape(sk: &mut Gd<Skeleton3D>, kind: &str) {
    let Some(f) = form(kind) else { return };
    let n = sk.get_bone_count() as usize;
    let old: Vec<Transform3D> = (0..n as i32).map(|i| { let t = sk.get_bone_global_rest(i); Transform3D::new(t.basis.orthonormalized(), t.origin) }).collect();
    let par: Vec<i32> = (0..n as i32).map(|i| sk.get_bone_parent(i)).collect();
    // розтяг кожної кістки в осях світу спокою
    let diag = |x: f32, y: f32, z: f32| Basis::from_scale(v3(x, y, z));
    let along = |b: &Basis, t: f32, l: f32| *b * Basis::from_scale(v3(t, l, t)) * b.transposed();
    let mut s: Vec<Basis> = Vec::with_capacity(n);
    for i in 0..n {
        let nm = sk.get_bone_name(i as i32).to_string();
        let b = &old[i].basis;
        s.push(match nm.as_str() {
            "pelvis" => diag(lerp(f.wide, 1.0, 0.25), f.tall, lerp(f.deep, 1.0, 0.2)),
            q if q.starts_with("spine") => diag(f.wide, f.tall, f.deep),
            q if q.starts_with("neck") => diag(f.neck.0, f.neck.1, f.neck.0),
            q if q.starts_with("Head") => diag(f.head, f.head, f.head),
            q if q.starts_with("clavicle") => along(b, lerp(f.arm.0, 1.0, 0.4), f.span),
            q if q.starts_with("upperarm") || q.starts_with("lowerarm") => along(b, f.arm.0, f.arm.1),
            q if q.starts_with("thigh") => along(b, f.leg.0, f.leg.1),
            q if q.starts_with("calf") => along(b, f.leg.0, f.leg.1),
            q if q.starts_with("foot") || q.starts_with("ball") => diag(f.foot, lerp(f.foot, 1.0, 0.4), f.foot),
            "root" => Basis::IDENTITY,
            _ => diag(f.hand, f.hand, f.hand),
        });
    }
    // нові місця суглобів: кожна кістка несе своїх дітей
    let hip = sk.find_bone("pelvis") as usize;
    let mut at: Vec<Vector3> = vec![Vector3::ZERO; n];
    for i in 0..n {
        at[i] = if par[i] < 0 {
            old[i].origin
        } else {
            let p = par[i] as usize;
            let mut q = at[p] + s[p] * (old[i].origin - old[p].origin);
            if sk.get_bone_name(i as i32).to_string() == "neck_01" {
                q.z += f.fwd;
            }
            q
        };
    }
    // ноги стоять на землі: піднімаємо все на їхню нову довжину
    let calf = |k: &str| sk.find_bone(k) as usize;
    let (hl, fl) = (calf("thigh_l"), calf("foot_l"));
    let drop = (old[hl].origin.y - old[fl].origin.y) - (at[hl].y - at[fl].y);
    let sole = old[fl].origin.y * (lerp(f.foot, 1.0, 0.4) - 1.0);
    let up = v3(0.0, sole - drop, 0.0);
    let high = old[hip].origin.y;
    for (i, a) in at.iter_mut().enumerate() {
        if par[i] >= 0 {
            *a += up;
        }
    }
    let new: Vec<Transform3D> = (0..n).map(|i| Transform3D::new(old[i].basis, at[i])).collect();
    for i in 0..n {
        let r = if par[i] < 0 { new[i] } else { new[par[i] as usize].affine_inverse() * new[i] };
        sk.set_bone_rest(i as i32, r);
    }
    sk.reset_bone_poses();
    sk.set_motion_scale(at[hip].y / high);
    let inv: Vec<Basis> = s.iter().map(|b| b.inverse().transposed()).collect();
    for mut m in sk.get_children().iter_shared().filter_map(|c| c.try_cast::<MeshInstance3D>().ok()).collect::<Vec<_>>() {
        let (Some(mesh), Some(skin)) = (m.get_mesh(), m.get_skin()) else { continue };
        let key = (mesh.instance_id(), kind.to_string());
        // кістка кожного запису шкіри
        let names: Vec<usize> = (0..skin.get_bind_count())
            .map(|i| {
                let nm = skin.get_bind_name(i).to_string();
                if nm.is_empty() { skin.get_bind_bone(i).max(0) as usize } else { sk.find_bone(&nm).max(0) as usize }
            })
            .collect();
        let bust = m.has_meta("bust") && f.wide > 1.05;
        let shape = F.with(|x| x.borrow().shapes.get(&key).cloned()).unwrap_or_else(|| {
            let bend = |v: Vector3, w: &[f32], b: &[i32], nrm: Vector3| -> (Vector3, Vector3) {
                let (mut p, mut q) = (Vector3::ZERO, Vector3::ZERO);
                let mut sum = 0.0;
                for (w, b) in w.iter().zip(b) {
                    if *w > 0.0 {
                        let i = names[*b as usize];
                        p += (at[i] + s[i] * (v - old[i].origin)) * *w;
                        q += inv[i] * nrm * *w;
                        sum += *w;
                    }
                }
                let mut p = if sum > 0.0 { p / sum } else { v };
                // низ шиї ховається під одяг: інакше в широких народів він проступає крізь сорочку
                if bust {
                    let k = lerp(0.7, 1.0, ss(1.485, 1.545, v.y));
                    p = v3(p.x * k, p.y - (1.0 - k) * 0.05, -0.02 + (p.z + 0.02) * k);
                }
                if f.belly > 0.0 && nrm.z > -0.3 {
                    let (x, y) = (v.x / 0.17, (v.y - 1.08) / 0.13);
                    if v.x.abs() < 0.3 && v.y > 0.85 && v.y < 1.4 {
                        p.z += f.belly * (-x * x - y * y).exp() * ss(-0.3, 0.5, nrm.z);
                        p.y -= f.belly * 0.2 * (-x * x - y * y).exp() * ss(-0.3, 0.5, nrm.z);
                    }
                }
                (p, q.normalized_or_zero())
            };
            let out = warp(&mesh, bend);
            F.with(|x| x.borrow_mut().shapes.insert(key, out.clone()));
            out
        });
        let key = (skin.instance_id(), kind.to_string());
        let bound = F.with(|x| x.borrow().skins.get(&key).cloned()).unwrap_or_else(|| {
            let mut q = Skin::new_gd();
            for (i, b) in names.iter().enumerate() {
                q.add_bind(*b as i32, new[*b].affine_inverse());
                q.set_bind_name(i as i32, &StringName::from(&sk.get_bone_name(*b as i32)));
            }
            F.with(|x| x.borrow_mut().skins.insert(key, q.clone()));
            q
        });
        let mats: Vec<Option<Gd<Material>>> = (0..mesh.get_surface_count()).map(|i| m.get_surface_override_material(i)).collect();
        m.set_mesh(&shape);
        m.set_skin(&bound);
        for (i, q) in mats.into_iter().enumerate() {
            if let Some(q) = q {
                m.set_surface_override_material(i as i32, &q);
            }
        }
    }
}
/// Та сама сітка з пересунутими точками; решта даних лишається.
fn warp(mesh: &Gd<Mesh>, bend: impl Fn(Vector3, &[f32], &[i32], Vector3) -> (Vector3, Vector3)) -> Gd<ArrayMesh> {
    let mut out = ArrayMesh::new_gd();
    for i in 0..mesh.get_surface_count() {
        let mut a = mesh.surface_get_arrays(i).duplicate_shallow();
        let v = a.at(ArrayType::VERTEX.ord() as usize).to::<PackedVector3Array>();
        let nr = a.at(ArrayType::NORMAL.ord() as usize).to::<PackedVector3Array>();
        let w = a.at(ArrayType::WEIGHTS.ord() as usize).to::<PackedFloat32Array>();
        let b = a.at(ArrayType::BONES.ord() as usize).to::<PackedInt32Array>();
        let per = w.len() / v.len().max(1);
        let (mut pv, mut pn) = (Vec::with_capacity(v.len()), Vec::with_capacity(v.len()));
        for (k, (p, q)) in v.as_slice().iter().zip(nr.as_slice()).enumerate() {
            let r = k * per..(k + 1) * per;
            let (p, q) = bend(*p, &w.as_slice()[r.clone()], &b.as_slice()[r], *q);
            pv.push(p);
            pn.push(q);
        }
        a.set(ArrayType::VERTEX.ord() as usize, &PackedVector3Array::from(pv).to_variant());
        a.set(ArrayType::NORMAL.ord() as usize, &PackedVector3Array::from(pn).to_variant());
        // додаткові набори розгорток лежать у CUSTOM, їхній вид записано в прапорцях
        let own = mesh.clone().try_cast::<ArrayMesh>().map_or(0, |m| m.surface_get_format(i).ord()) & (0xfff << 13);
        let flags = ArrayFormat::from_ord(own | if per == 8 { ArrayFormat::FLAG_USE_8_BONE_WEIGHTS.ord() } else { 0 });
        out.add_surface_from_arrays_ex(PrimitiveType::TRIANGLES, &a).flags(flags).done();
        let last = out.get_surface_count() - 1;
        if let Some(m) = mesh.surface_get_material(i) {
            out.surface_set_material(last, &m);
        }
    }
    out
}

// ---------- матеріали ----------
/// Виліплене: колір у вершинах, прозорість кольору каже, чи це світло, метал, чи матове.
pub fn clay(dye: Color, glow: f32, flap: f32, ghost: f32) -> Gd<Material> {
    clay_at(dye, glow, flap, ghost, 0.0)
}
/// `low` — звідки знизу привид починає танути.
fn clay_at(dye: Color, glow: f32, flap: f32, ghost: f32, low: f32) -> Gd<Material> {
    let key = format!("clay {dye:?} {glow} {flap} {ghost} {low}");
    if let Some(m) = F.with(|f| f.borrow().mats.get(&key).cloned()) {
        return m;
    }
    let mut m = shader(if ghost > 0.0 { "sculpt_ghost" } else { "sculpt" });
    m.set_shader_parameter("dye", &dye.to_variant());
    m.set_shader_parameter("glow", &glow.to_variant());
    m.set_shader_parameter("flap", &flap.to_variant());
    if ghost > 0.0 {
        m.set_shader_parameter("ghost", &ghost.to_variant());
        m.set_shader_parameter("low", &low.to_variant());
    }
    let m: Gd<Material> = m.upcast();
    F.with(|f| f.borrow_mut().mats.insert(key, m.clone()));
    m
}
/// Жива шкіра іншого кольору: карта людської лишає пори й тіні, а барва своя.
pub fn hide(base: &Gd<Material>, dye: Color, power: f32) -> Gd<Material> {
    let key = format!("hide {} {dye:?} {power}", base.instance_id());
    if let Some(m) = F.with(|f| f.borrow().mats.get(&key).cloned()) {
        return m;
    }
    let mut m: Gd<ShaderMaterial> = base.duplicate_resource().cast();
    m.set_shader_parameter("dye", &dye.with_alpha(power).to_variant());
    let m: Gd<Material> = m.upcast();
    F.with(|f| f.borrow_mut().mats.insert(key, m.clone()));
    m
}
/// Оголене тіло (торс, руки, ноги, стопи) з карт дужого тіла.
fn flesh(sex: &str, dye: Color, power: f32) -> Gd<Material> {
    let key = format!("flesh {sex} {dye:?} {power}");
    if let Some(m) = F.with(|f| f.borrow().mats.get(&key).cloned()) {
        return m;
    }
    let mut m = shader("skin");
    for (p, x) in [("tex", "c"), ("nrm", "n"), ("orm", "r")] {
        m.set_shader_parameter(p, &res::<Texture2D>(&format!("res://assets/races/body_{sex}_{x}.jpg")).to_variant());
    }
    m.set_shader_parameter("dye", &dye.with_alpha(power).to_variant());
    let m: Gd<Material> = m.upcast();
    F.with(|f| f.borrow_mut().mats.insert(key, m.clone()));
    m
}
fn parse(s: Option<&str>) -> Vec<f32> {
    s.unwrap_or("").split(',').filter_map(|x| x.trim().parse().ok()).collect()
}
fn vec(s: Option<&str>, d: Vector3) -> Vector3 {
    let v = parse(s);
    if v.len() == 3 { v3(v[0], v[1], v[2]) } else { d }
}

/// Голі частини тіла: `bare` — Torso, Arms, Legs, Feet, Hands.
pub fn strip(sk: &mut Gd<Skeleton3D>, d: &Look, girl: bool) {
    if d.bare.is_empty() {
        return;
    }
    let sex = if girl { "f" } else { "m" };
    let src = inst(&format!("res://assets/races/body_{sex}.glb"));
    let dye = d.skin.unwrap_or(rgba(1.0, 1.0, 1.0, 0.0));
    for mut m in meshes(&src) {
        let nm = m.get_name().to_string();
        if !d.bare.iter().any(|b| nm.ends_with(b.s())) {
            continue;
        }
        crate::art::adopt(sk, &mut m);
        m.set_surface_override_material(0, &flesh(sex, rgb(dye.r, dye.g, dye.b), dye.a));
    }
    src.free();
}
/// Голова народу: своя форма, спільні карти обличчя `k`, колір шкіри й очей.
pub fn head(sk: &mut Gd<Skeleton3D>, d: &Look, name: &str, k: &str, tone: &str) {
    let src = inst(&format!("res://assets/races/{name}.glb"));
    let dye = d.skin.unwrap_or(rgba(1.0, 1.0, 1.0, 0.0));
    for mut m in meshes(&src) {
        crate::art::adopt(sk, &mut m);
        m.set_meta("bust", &true.to_variant());
        for i in 0..m.get_mesh().unwrap().get_surface_count() {
            let n = m.get_active_material(i).map(|x| x.get_name().to_string()).unwrap_or_default();
            let q = match n.as_str() {
                "Skin" => hide(&crate::art::face_mat(k, &format!("Skin {tone}")), rgb(dye.r, dye.g, dye.b), dye.a),
                "Lash" => crate::art::face_mat(k, "Lash"),
                "Eye" => match d.eyes {
                    Some(c) => lit(c),
                    None => crate::art::face_mat(k, "Eye"),
                },
                _ => clay(Color::WHITE, 1.0, 0.0, 0.0),
            };
            m.set_surface_override_material(i, &q);
        }
    }
    src.free();
}
/// Очі, що світяться; прозорість кольору — сила світла.
fn lit(c: Color) -> Gd<Material> {
    let key = format!("lit {c:?}");
    if let Some(m) = F.with(|f| f.borrow().mats.get(&key).cloned()) {
        return m;
    }
    let mut m = shader("eye_lit");
    m.set_shader_parameter("col", &rgb(c.r, c.g, c.b).to_variant());
    m.set_shader_parameter("power", &c.a.to_variant());
    let m: Gd<Material> = m.upcast();
    F.with(|f| f.borrow_mut().mats.insert(key, m.clone()));
    m
}
/// Виліплена річ з теки races.
pub fn piece(name: &str, dye: Color, glow: f32, flap: f32, ghost: f32) -> Gd<Node3D> {
    let n = inst(&format!("res://assets/races/{name}.glb"));
    for mut m in meshes(&n) {
        if name.starts_with("wings") {
            m.set_name("Wings");
        }
        let low = if ghost > 0.0 { m.get_mesh().unwrap().get_aabb().position.y } else { 0.0 };
        for i in 0..m.get_mesh().unwrap().get_surface_count() {
            m.set_surface_override_material(i, &clay_at(dye, glow, flap, ghost, low));
        }
        if ghost > 0.0 {
            no_shadow(&mut m);
        }
    }
    n
}
/// Оздоба з виліпленої речі: `+назва|кістка|x,y,z|градуси|розмір|r,g,b,світло|мах|прозорість`.
/// Місце й поворот задано в осях постаті (x ліворуч, y вгору, z уперед) від суглоба кістки.
pub fn put(sk: &mut Gd<Skeleton3D>, s: &str) {
    let mut p = s.trim_start_matches('+').split('|');
    let (name, bone) = (p.next().unwrap_or(""), p.next().unwrap_or("Head"));
    let (at, rot) = (vec(p.next(), Vector3::ZERO), vec(p.next(), Vector3::ZERO));
    let size = parse(p.next());
    let c = parse(p.next());
    let flap = parse(p.next()).first().copied().unwrap_or(0.0);
    let ghost = parse(p.next()).first().copied().unwrap_or(0.0);
    let size = match size.len() {
        3 => v3(size[0], size[1], size[2]),
        1 => Vector3::ONE * size[0],
        _ => Vector3::ONE,
    };
    let dye = if c.len() >= 3 { rgb(c[0], c[1], c[2]) } else { Color::WHITE };
    let mut n = piece(name, dye, c.get(3).copied().unwrap_or(1.0), flap, ghost);
    let i = sk.find_bone(bone);
    assert!(i >= 0, "немає кістки {bone}");
    let inv = sk.get_bone_global_rest(i).basis.orthonormalized().inverse();
    let r = Basis::from_euler(EulerOrder::YXZ, rot * (PI / 180.0)) * Basis::from_scale(size);
    n.set_transform(Transform3D::new(inv * r, inv * at));
    hold_node(sk, bone, &n);
}
/// Постать, виліплена цілком на людському скелеті: кістяк.
pub fn frame(sk: &mut Gd<Skeleton3D>, name: &str, dye: Color, glow: f32, hide: &[crate::db::Id]) {
    let src = inst(&format!("res://assets/races/{name}.glb"));
    for mut m in meshes(&src) {
        let nm = m.get_name().to_string();
        if hide.iter().any(|h| nm.contains(h.s())) {
            continue;
        }
        crate::art::adopt(sk, &mut m);
        for i in 0..m.get_mesh().unwrap().get_surface_count() {
            m.set_surface_override_material(i, &clay(dye, glow, 0.0, 0.0));
        }
    }
    src.free();
}
/// Пари, іскри, сніг і світляки, що йдуть від постаті: `~вид|кістка|x,y,z|розмір`.
pub fn mist(sk: &mut Gd<Skeleton3D>, s: &str) {
    let mut p = s.trim_start_matches('~').split('|');
    let (kind, bone) = (p.next().unwrap_or(""), p.next().unwrap_or("spine_02"));
    let at = vec(p.next(), Vector3::ZERO);
    let k = parse(p.next()).first().copied().unwrap_or(1.0);
    let n = cloud(kind, k);
    let i = sk.find_bone(bone);
    let inv = sk.get_bone_global_rest(i.max(0)).basis.orthonormalized().inverse();
    n.clone().set_position(inv * at);
    hold_node(sk, bone, &n);
}
/// Хмарка частинок власного кольору.
pub fn cloud(kind: &str, k: f32) -> Gd<Node3D> {
    use particle_process_material::{EmissionShape, Parameter};
    let (c, size, up, life, n, wide, add) = match kind {
        "steam" => (rgba(0.9, 0.9, 0.92, 0.35), 0.24, 0.9, 1.6, 14, 0.06, false),
        "smoke" => (rgba(0.12, 0.11, 0.12, 0.5), 0.26, 0.7, 2.0, 16, 0.08, false),
        "shade" => (rgba(0.16, 0.06, 0.28, 0.45), 0.42, 0.18, 2.4, 22, 0.55, false),
        "frost" => (rgba(0.65, 0.88, 1.0, 0.55), 0.05, -0.12, 2.4, 26, 0.45, true),
        "holy" => (rgba(1.0, 0.86, 0.5, 0.8), 0.035, 0.3, 2.0, 24, 0.5, true),
        "leaf" => (rgba(0.55, 1.0, 0.6, 0.8), 0.035, 0.14, 2.8, 20, 0.6, true),
        "venom" => (rgba(0.75, 0.35, 1.0, 0.8), 0.035, 0.2, 2.0, 18, 0.4, true),
        "ghostly" => (rgba(0.5, 0.95, 0.9, 0.5), 0.05, 0.25, 2.2, 20, 0.4, true),
        // вогонь
        _ => (rgba(1.0, 0.42, 0.08, 0.9), 0.05, 0.9, 1.1, 26, 0.3, true),
    };
    let mut p = GpuParticles3D::new_alloc();
    let mut m = ParticleProcessMaterial::new_gd();
    m.set_emission_shape(EmissionShape::SPHERE);
    m.set_emission_sphere_radius(wide * k);
    m.set_direction(Vector3::UP);
    m.set_spread(28.0);
    m.set_param_min(Parameter::INITIAL_LINEAR_VELOCITY, up * 0.5 * k);
    m.set_param_max(Parameter::INITIAL_LINEAR_VELOCITY, up * k);
    m.set_gravity(v3(0.0, up * 0.2, 0.0));
    m.set_param_min(Parameter::SCALE, 0.6);
    m.set_param_max(Parameter::SCALE, 1.4);
    let mut g = GradientTexture1D::new_gd();
    g.set_gradient(&crate::art::gradient(&[(0.0, c.with_alpha(0.0)), (0.2, c), (1.0, c.with_alpha(0.0))]));
    m.set_color_ramp(&g);
    let mut q = QuadMesh::new_gd();
    q.set_size(Vector2::ONE * size * k);
    let mut s = sprite_mat(Some(&crate::art::blob()), Color::WHITE, add, base_material_3d::BillboardMode::PARTICLES);
    s.set_flag(base_material_3d::Flags::ALBEDO_FROM_VERTEX_COLOR, true);
    q.set_material(&s);
    p.set_process_material(&m);
    p.set_draw_pass_mesh(0, &q);
    p.set_amount(n);
    p.set_lifetime(life);
    p.upcast()
}

// ---------- політ ----------
/// Крилаті люди: ноги вільно звисають, постать погойдується над землею. Працює після рухів, тож удари рук лишаються ті самі.
#[derive(GodotClass)]
#[class(base=SkeletonModifier3D, init)]
pub struct Hover {
    t: f32,
    /// Кістка, поворот у спокої, розмах гойдання.
    legs: Vec<(i32, Basis, Basis, f32, f32)>,
    hip: i32,
    base: Basis,
    base_: Base<SkeletonModifier3D>,
}
#[godot_api]
impl ISkeletonModifier3D for Hover {
    fn process_modification_with_delta(&mut self, dt: f64) {
        self.t += dt as f32;
        let Some(mut sk) = self.base().get_skeleton() else { return };
        if self.legs.is_empty() {
            self.hip = sk.find_bone("pelvis");
            self.base = sk.get_bone_global_rest(sk.get_bone_parent(self.hip).max(0)).basis.orthonormalized();
            for (b, a, s) in [("thigh_l", -0.28f32, 0.07f32), ("thigh_r", 0.10, 0.09), ("calf_l", 0.62, 0.08), ("calf_r", 0.42, 0.1), ("foot_l", 0.75, 0.05), ("foot_r", 0.7, 0.05)] {
                let i = sk.find_bone(b);
                let g = sk.get_bone_global_rest(i).basis.orthonormalized();
                let up = sk.get_bone_global_rest(sk.get_bone_parent(i)).basis.orthonormalized();
                self.legs.push((i, up.inverse(), g, a, s));
            }
        }
        for (k, (i, up, g, a, s)) in self.legs.iter().enumerate() {
            let w = a + s * (self.t * 1.9 + k as f32 * 0.8).sin();
            sk.set_bone_pose_rotation(*i, (*up * Basis::from_axis_angle(Vector3::RIGHT, w) * *g).orthonormalized().get_quaternion());
        }
        let p = sk.get_bone_pose_position(self.hip);
        sk.set_bone_pose_position(self.hip, p + self.base.inverse() * v3(0.0, (self.t * 2.4).sin() * 0.035, 0.0));
    }
}
/// Піднімає крилату людину над землею.
pub fn hover(root: &mut Gd<Node3D>, sk: &mut Gd<Skeleton3D>, lift: f32) {
    let mut h = Hover::new_alloc();
    h.set_name("Hover");
    sk.add_child(&h);
    sk.set_position(v3(0.0, lift, 0.0));
    root.set_meta("lift", &lift.to_variant());
}
/// Убитий крилатий падає на землю.
pub fn fall(root: &Gd<Node3D>) {
    if !root.has_meta("lift") {
        return;
    }
    let sk = root.get_node_as::<Skeleton3D>("Skeleton3D");
    root.clone().remove_meta("lift");
    let mut t = root.clone().create_tween();
    t.set_parallel();
    let mut q = t.tween_property(&sk, "position:y", &0.0f32.to_variant(), 0.55);
    q.set_trans(tween::TransitionType::QUAD);
    q.set_ease(tween::EaseType::IN);
    t.tween_property(&sk.get_node_as::<Hover>("Hover"), "influence", &0.0f32.to_variant(), 0.3);
}
