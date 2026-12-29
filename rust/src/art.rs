//! Моделі: складання персонажів із частин, рухи, матеріали, злиття деталей.
use crate::db::{self, Held, Id, Look, Wear};
use crate::util::*;
use godot::classes::animation::{LoopMode, TrackType};
use godot::classes::base_material_3d::{CullMode, Flags, TextureParam, Transparency};
use godot::classes::mesh::PrimitiveType;
use godot::classes::*;
use godot::prelude::*;
use std::cell::RefCell;
use std::collections::HashMap;

pub type Part = (String, Transform3D);
pub fn part(n: impl Into<String>, t: Transform3D) -> Part {
    (n.into(), t)
}

#[derive(Default)]
struct Cache {
    fused: HashMap<String, Gd<ArrayMesh>>,
    scenes: HashMap<String, Gd<PackedScene>>,
    lib: Option<Gd<AnimationLibrary>>,
    tints: HashMap<(InstanceId, u32, u32, bool), Gd<Material>>,
    ash: HashMap<InstanceId, Gd<Material>>,
    fog: HashMap<InstanceId, Gd<Material>>,
    ice: HashMap<InstanceId, Gd<Material>>,
    dead: HashMap<InstanceId, Gd<Material>>,
    overs: HashMap<bool, Gd<ShaderMaterial>>,
    parts: HashMap<String, Vec<(Gd<Mesh>, Transform3D)>>,
    mats: HashMap<String, Gd<Material>>,
    blob: Option<Gd<Texture2D>>,
}
thread_local!(static A: RefCell<Cache> = RefCell::new(Cache::default()));

thread_local!(pub static LODS: std::cell::Cell<i32> = const { std::cell::Cell::new(0) });
/// Прибирає кеші, щоб рушій закрився чисто.
pub fn drop_cache() {
    crate::snow::thaw();
    crate::snow::thaw();
    A.with(|a| *a.borrow_mut() = Cache::default());
    crate::moves::drop_all();
    crate::monument::drop_cache();
    crate::folk::drop_all();
}

pub fn scene(p: &str) -> Gd<PackedScene> {
    A.with(|a| a.borrow_mut().scenes.entry(p.to_owned()).or_insert_with(|| res(p)).clone())
}
pub fn inst(p: &str) -> Gd<Node3D> {
    scene(p).instantiate_as::<Node3D>()
}
pub fn prop(n: &str) -> Gd<Node3D> {
    inst(&format!("res://assets/props/{n}.gltf"))
}
pub fn find<T: Inherits<Node> + GodotClass>(n: &Gd<Node>) -> Option<Gd<T>> {
    if let Ok(x) = n.clone().try_cast::<T>() {
        return Some(x);
    }
    n.get_children().iter_shared().find_map(|c| find::<T>(&c))
}
pub fn meshes<T: Inherits<Node> + GodotClass>(n: &Gd<T>) -> Vec<Gd<MeshInstance3D>> {
    fn go(n: Gd<Node>, out: &mut Vec<Gd<MeshInstance3D>>) {
        if let Ok(m) = n.clone().try_cast::<MeshInstance3D>() {
            out.push(m);
        }
        for c in n.get_children().iter_shared() {
            go(c, out);
        }
    }
    let mut out = vec![];
    go(n.clone().upcast(), &mut out);
    out
}

/// Спільна бібліотека рухів (Universal Animation Library), зведена до наших скелетів.
pub fn lib() -> Gd<AnimationLibrary> {
    if let Some(l) = A.with(|a| a.borrow().lib.clone()) {
        return l;
    }
    let mut l = AnimationLibrary::new_gd();
    for f in ["UAL1", "UAL2"] {
        let s = inst(&format!("res://assets/anims/{f}.glb"));
        let ap: Gd<AnimationPlayer> = find(&s.clone().upcast()).unwrap();
        for nm in ap.get_animation_list().as_slice() {
            let n = nm.to_string();
            if n == "RESET" || n.contains("Pistol") || n.contains("Swim") || l.has_animation(&n) {
                continue;
            }
            let mut a: Gd<Animation> = ap.get_animation(&n).unwrap().duplicate_resource_ex().deep_internal().done();
            for t in (0..a.get_track_count()).rev() {
                let bone = a.track_get_path(t).get_concatenated_subnames().to_string();
                let ty = a.track_get_type(t);
                if ty == TrackType::ROTATION_3D || (ty == TrackType::POSITION_3D && bone == "pelvis") {
                    a.track_set_path(t, &format!("Skeleton3D:{bone}"));
                } else {
                    a.remove_track(t);
                }
            }
            let looped = a.get_loop_mode() != LoopMode::NONE || n.contains("Idle");
            a.set_loop_mode(if looped { LoopMode::LINEAR } else { LoopMode::NONE });
            l.add_animation(&n, &a);
        }
        s.free();
    }
    A.with(|a| a.borrow_mut().lib = Some(l.clone()));
    l
}

pub fn adopt(sk: &mut Gd<Skeleton3D>, m: &mut Gd<MeshInstance3D>) {
    if let Some(mut p) = m.get_parent() {
        p.remove_child(&*m);
    }
    m.set_owner(Gd::null_arg());
    sk.add_child(&*m);
    m.set_skeleton_path("..");
}

/// Людина з частин. Корінь має дітей `Skeleton3D` та `AP`.
pub fn human(d: &Look) -> Gd<Node3D> {
    build_human(d, true)
}
fn build_human(d: &Look, own_body: bool) -> Gd<Node3D> {
    let mut root = node3();
    let body = d.body.unwrap_or("Female_Ranger".into());
    let src = inst(&format!("res://assets/chars/{body}.gltf"));
    let mut sk: Gd<Skeleton3D> = find(&src.clone().upcast()).unwrap();
    sk.get_parent().unwrap().remove_child(&sk);
    sk.set_owner(Gd::null_arg());
    for mut m in sk.get_children().iter_shared() {
        m.set_owner(Gd::null_arg());
    }
    src.free();
    sk.set_name("Skeleton3D");
    root.add_child(&sk);
    for m in sk.get_children().iter_shared() {
        let Ok(m) = m.try_cast::<MeshInstance3D>() else { continue };
        let nm = m.get_name().to_string();
        let show = own_body && !d.naked && (d.parts.is_empty() || d.parts.iter().any(|p| nm.contains(p.s()))) && !d.hide.iter().any(|h| nm.contains(h.s()));
        if !show {
            sk.remove_child(&m);
            m.free();
        }
    }
    let head = if body.starts_with("Female") { "Regular_Female_OnlyHead" } else { "Regular_Male_OnlyHead" };
    if let Some(k) = d.face {
        own_head(&mut sk, k.s(), d.hair.is_empty());
    }
    // люди довкола теж мають обличчя, а привиди й попільники лишаються безликими
    let folk = d.face.is_none() && d.frame.is_none() && d.head.is_none_or(|h| h != "none") && !(d.ash || d.fog || d.frost || d.dark);
    if folk {
        folk_head(&mut sk, d, body.starts_with("Female"), own_body);
    }
    crate::folk::strip(&mut sk, d, body.starts_with("Female"));
    if let Some(f) = d.frame {
        let c = d.frame_col.unwrap_or([1.0; 4]);
        crate::folk::frame(&mut sk, f.s(), rgb(c[0], c[1], c[2]), c[3], &d.hide);
    }
    let plain: Vec<&str> = if d.face.is_some() || folk || d.frame.is_some() || d.head.is_some() { vec![] } else { std::iter::once(head).chain(d.hair.iter().map(|h| h.s())).collect() };
    for e in plain {
        let es = inst(&format!("res://assets/chars/{e}.gltf"));
        for mut m in meshes(&es) {
            adopt(&mut sk, &mut m);
            if e.contains("Hair")
                && let Some(c) = d.hair_col
            {
                tint(&mut m, c, false, false);
            }
        }
        es.free();
    }
    if let Some(k) = d.folk {
        crate::folk::reshape(&mut sk, k.s());
    }
    let mut ap = AnimationPlayer::new_alloc();
    ap.set_name("AP");
    root.add_child(&ap);
    ap.add_animation_library("", &lib());
    ap.add_animation_library("own", &crate::moves::shelf(d));
    if let Some(h) = &d.right {
        hold(&mut sk, "hand_r", h);
    }
    if let Some(h) = &d.left {
        hold(&mut sk, "hand_l", h);
    }
    if let Some(c) = d.tint {
        for m in sk.get_children().iter_shared() {
            if let Ok(mut m) = m.try_cast::<MeshInstance3D>() {
                tint(&mut m, c, true, false);
            }
        }
    }
    if own_body && !d.ash && !d.fog {
        meshes(&sk).iter_mut().for_each(crate::beast::weather);
    }
    effects(&root, d);
    d.trim.iter().for_each(|t| crate::trim::put(&mut sk, t));
    if !d.trim.is_empty() {
        let who = d.trim.join(" ");
        fuse_trim(&sk, &format!("{:?} {who}", d.body));
    }
    if d.lift > 0.0 {
        crate::folk::hover(&mut root, &mut sk, d.lift / d.size());
    }
    root.set_scale(Vector3::ONE * d.size());
    if let Some(k) = crate::grip::kind(d) {
        root.set_meta("grip", &k.to_variant());
    }
    GRIP.with(|g| {
        let mut g = g.borrow_mut();
        if g.len() > 600 {
            g.retain(|i, _| Gd::<Node3D>::try_from_instance_id(*i).is_ok());
        }
        g.insert(root.instance_id(), Look { body: d.body, right: d.right.clone(), left: d.left.clone(), folk: d.folk, ..Look::default() });
    });
    root
}
/// Чим озброєна ця людина; `None` — це не людина.
pub fn armed(n: &Gd<Node3D>) -> Option<Look> {
    GRIP.with(|g| g.borrow().get(&n.instance_id()).cloned())
}
thread_local!(static GRIP: RefCell<HashMap<InstanceId, Look>> = RefCell::default());

/// Своя голова героя: обличчя, очі й волосся пасмами; `covered` — під каптуром лише коротке.
fn own_head(sk: &mut Gd<Skeleton3D>, k: &str, covered: bool) {
    let src = inst(&format!("res://assets/heroes/{k}.glb"));
    for mut m in meshes(&src) {
        let nm = m.get_name().to_string();
        // під забралом борода не вміщається, під каптуром видно лише коротке волосся
        if if covered { nm.contains("Hero_Hair") } else { nm.contains("Hero_Under") } {
            continue;
        }
        adopt(sk, &mut m);
        for i in 0..m.get_mesh().unwrap().get_surface_count() {
            let n = m.get_active_material(i).map(|x| x.get_name().to_string()).unwrap_or_default();
            m.set_surface_override_material(i, &face_mat(k, &n));
        }
    }
    src.free();
}
/// Одне з шести облич і зачіска пасмами; хто яке має, вирішує його вигляд.
fn folk_head(sk: &mut Gd<Skeleton3D>, d: &Look, girl: bool, body: bool) {
    let sex = if girl { "Female" } else { "Male" };
    let col = d.hair_col.unwrap_or(rgb(0.2, 0.12, 0.07));
    let mut h = 7u32;
    for x in [col.r, col.g, col.b, d.tint.map_or(0.0, |t| t.r + t.b * 3.0)] {
        h = h.wrapping_mul(1_000_003) ^ (x * 97.0) as u32;
    }
    h = d.hair.iter().fold(h, |h, i| h.wrapping_mul(31).wrapping_add(i.len() as u32));
    // сиве волосся носять старші
    let grey = col.r.min(col.b) > 0.4 && col.r - col.b < 0.2;
    let k = format!("{}{}", if girl { "f" } else { "m" }, if grey { 3 } else { 1 + (h >> 3) % 2 });
    let own = d.head.map(|n| n.s());
    if let Some(n) = own {
        crate::folk::head(sk, d, n, &k, &format!("{:.2},{:.2},{:.2}", col.r, col.g, col.b));
    }
    let src = inst(&format!("res://assets/heroes/{k}.glb"));
    let tone = format!("{:.2},{:.2},{:.2}", col.r, col.g, col.b);
    for mut m in meshes(&src) {
        if own.is_some() {
            break;
        }
        adopt(sk, &mut m);
        if !m.get_name().to_string().contains("Head") {
            // очі й вії здалеку не видно, зайвих малювань не треба
            m.set_visibility_range_end(22.0);
            no_shadow(&mut m);
        }
        let n = m.get_active_material(0).map(|x| x.get_name().to_string()).unwrap_or_default();
        m.set_surface_override_material(0, &face_mat(&k, &if n == "Skin" { format!("Skin {tone}") } else { n }));
    }
    src.free();
    for s in &d.hair {
        let p = format!("res://assets/heroes/{sex}_{s}.glb");
        if !ResourceLoader::singleton().exists(&p) {
            continue;
        }
        let src = inst(&p);
        for mut m in meshes(&src) {
            adopt(sk, &mut m);
            m.set_surface_override_material(0, &face_mat(&k, &format!("Lock {tone}")));
        }
        src.free();
    }
    if body {
        for mut m in meshes(sk) {
            for i in 0..m.get_mesh().unwrap().get_surface_count() {
                if m.get_active_material(i).is_some_and(|x| x.get_name().to_string().contains("Regular")) {
                    let arm = face_mat(&k, "Arm");
                    let q = d.skin.map_or(arm.clone(), |c| crate::folk::hide(&arm, rgb(c.r, c.g, c.b), c.a));
                    m.set_surface_override_material(i, &q);
                }
            }
        }
    }
}
pub fn face_mat(k: &str, n: &str) -> Gd<Material> {
    let key = format!("face {k} {n}");
    if let Some(m) = A.with(|a| a.borrow().mats.get(&key).cloned()) {
        return m;
    }
    let t = |x: &str| res::<Texture2D>(&format!("res://assets/heroes/{x}"));
    let (n, tone) = n.split_once(' ').unwrap_or((n, ""));
    let tone: Vec<f32> = tone.split(',').filter_map(|x| x.parse().ok()).collect();
    let tone = if tone.len() == 3 { rgb(tone[0], tone[1], tone[2]) } else { Color::BLACK };
    let out: Gd<Material> = match n {
        "Lock" => {
            let mut s = shader("hair");
            s.set_shader_parameter("tex", &t("strands.png").to_variant());
            s.set_shader_parameter("a", &tone.darkened(0.45).to_variant());
            s.set_shader_parameter("b", &tone.lightened(0.12).to_variant());
            s.upcast()
        }
        "Skin" => {
            let mut s = shader("skin");
            s.set_shader_parameter("tex", &t(&format!("{k}_skin.jpg")).to_variant());
            s.set_shader_parameter("nrm", &t(&format!("{k}_skin_n.jpg")).to_variant());
            s.set_shader_parameter("orm", &t(&format!("{k}_skin_r.jpg")).to_variant());
            s.set_shader_parameter("hair", &tone.to_variant());
            s.upcast()
        }
        "Garb" => {
            let mut m = StandardMaterial3D::new_gd();
            m.set_texture(TextureParam::ALBEDO, &t(&format!("{k}_c.jpg")));
            m.set_feature(base_material_3d::Feature::NORMAL_MAPPING, true);
            m.set_texture(TextureParam::NORMAL, &t(&format!("{k}_n.jpg")));
            let o = t(&format!("{k}_o.jpg"));
            m.set_feature(base_material_3d::Feature::AMBIENT_OCCLUSION, true);
            m.set_texture(TextureParam::AMBIENT_OCCLUSION, &o);
            m.set_texture(TextureParam::ROUGHNESS, &o);
            m.set_roughness_texture_channel(base_material_3d::TextureChannel::GREEN);
            m.set_texture(TextureParam::METALLIC, &o);
            m.set_metallic_texture_channel(base_material_3d::TextureChannel::BLUE);
            m.set_metallic(1.0);
            let g = format!("res://assets/heroes/{k}_g.jpg");
            if ResourceLoader::singleton().exists(&g) {
                m.set_feature(base_material_3d::Feature::EMISSION, true);
                m.set_texture(TextureParam::EMISSION, &res::<Texture2D>(&g));
                m.set_emission_operator(base_material_3d::EmissionOperator::MULTIPLY);
                m.set_emission(rgb(0.25, 0.6, 1.0));
                m.set_emission_energy_multiplier(2.2);
            }
            m.upcast()
        }
        "Arm" => {
            let mut s = shader("skin");
            for (p, x) in [("tex", "arm.jpg"), ("nrm", "arm_n.jpg"), ("orm", "arm_r.jpg")] {
                s.set_shader_parameter(p, &t(&format!("{k}_{x}")).to_variant());
            }
            s.upcast()
        }
        "Hair" => {
            let h = &crate::db::db().m.heroes[k];
            let mut s = shader("hair");
            s.set_shader_parameter("tex", &t("strands.png").to_variant());
            s.set_shader_parameter("a", &h.hair_col.to_variant());
            s.set_shader_parameter("b", &h.hair_tip.to_variant());
            s.upcast()
        }
        "Eye" => {
            let mut m = StandardMaterial3D::new_gd();
            m.set_texture(TextureParam::ALBEDO, &t(&format!("{k}_eye.png")));
            m.set_roughness(0.06);
            m.set_specular(0.7);
            m.upcast()
        }
        "Lash" => {
            let mut m = StandardMaterial3D::new_gd();
            m.set_albedo(rgb(0.035, 0.022, 0.018));
            m.set_roughness(0.8);
            m.upcast()
        }
        _ => {
            let mut m = StandardMaterial3D::new_gd();
            m.set_albedo(rgb(0.78, 0.58, 0.28));
            m.set_metallic(0.9);
            m.set_roughness(0.34);
            m.upcast()
        }
    };
    A.with(|a| a.borrow_mut().mats.insert(key, out.clone()));
    out
}

/// Герой: одяг шарами на одному скелеті. Крій «@» — його власне вбрання зі своїми картами.
pub fn dressed(body: Id, face: Id, garb: Id, layers: &[Wear], covered: bool, right: Option<Held>, trim: &[String]) -> Gd<Node3D> {
    let d = Look { body: Some(body), face: Some(face), hair: if covered { vec![] } else { vec![garb] }, right, ..Look::default() };
    let root = build_human(&d, false);
    let mut sk = root.get_node_as::<Skeleton3D>("Skeleton3D");
    for l in layers {
        let own = l.outfit == "@";
        let src = inst(&format!("res://assets/chars/{}.gltf", if own { garb } else { l.outfit }));
        for mut m in meshes(&src) {
            let nm = m.get_name().to_string();
            if own && !nm.starts_with(garb.s()) || !l.parts.iter().any(|p| nm.contains(p.s())) {
                continue;
            }
            adopt(&mut sk, &mut m);
            for i in 0..m.get_mesh().unwrap().get_surface_count() {
                let n = m.get_active_material(i).map(|x| x.get_name().to_string()).unwrap_or_default();
                if n.contains("Regular") {
                    m.set_surface_override_material(i, &face_mat(face.s(), "Arm"));
                } else if own {
                    m.set_surface_override_material(i, &face_mat(face.s(), "Garb"));
                }
            }
            if !own {
                tint(&mut m, l.tint, true, l.metal);
                crate::beast::weather(&mut m);
            }
        }
        src.free();
    }
    // під глухим шоломом ні чуба, ні бороди
    if layers.iter().any(|l| l.parts.iter().any(|p| p == "Knight_Head")) {
        for m in meshes(&sk) {
            if ["Hero_Under", "Hero_Beard", "Hero_Rings"].contains(&m.get_name().to_string().as_str()) {
                sk.remove_child(&m);
                m.free();
            }
        }
    }
    trim.iter().for_each(|t| crate::trim::put(&mut sk, t));
    root
}

/// Модель зброї: з файлу або побудована кодом (`@bow`, `@spear`…).
pub fn weapon(m: &str) -> Gd<Node3D> {
    match m {
        "@bow" => bow(),
        "@spear" => spear(),
        "@staff" => staff(),
        "@scythe" => scythe(),
        "@halberd" => halberd(),
        "@crossbow" => crossbow(),
        "@torch" => torch(),
        "@sling" => sling(),
        m if m.starts_with('+') => crate::folk::piece(&m[1..], Color::WHITE, 1.0, 0.0, 0.0),
        m if m.starts_with('!') => forged(&m[1..]),
        _ => prop(m),
    }
}
/// Зброя з набору Medieval Weapons: зводимо до людського зросту, держак униз.
fn forged(m: &str) -> Gd<Node3D> {
    let mut o = inst(&format!("res://assets/weapons/{m}.glb"));
    let b = bounds(&o);
    let len = match m {
        "Dagger" => 0.46,
        "Axe" => 0.8,
        "Hammer_Small" => 0.85,
        "Bow_Wooden2" => 1.3,
        _ => 1.1,
    };
    let k = len / b.size.y.max(0.001);
    o.set_scale(Vector3::ONE * k);
    // метал блищить, держак ні
    for mut q in meshes(&o) {
        for i in 0..q.get_mesh().unwrap().get_surface_count() {
            if let Some(b) = q.get_active_material(i).and_then(|x| x.try_cast::<BaseMaterial3D>().ok()) {
                let mut b: Gd<BaseMaterial3D> = b.duplicate_resource().cast();
                let c = b.get_albedo();
                let gold = c.r > c.b * 1.6 && c.r > 0.35 && m.contains("Golden");
                if gold || c.r.max(c.g).max(c.b) - c.r.min(c.g).min(c.b) < 0.12 && c.g > 0.12 {
                    b.set_metallic(0.55);
                    b.set_roughness(0.34);
                }
                q.set_surface_override_material(i, &b);
            }
        }
    }
    let mut n = node3();
    if m.starts_with("Bow") {
        o.set_rotation(v3(0.0, -PI / 2.0, 0.0));
        o.set_position(v3(0.0, -(b.position.y + b.size.y * 0.5) * k, 0.1));
    } else {
        // долоня тримає за нижню чверть
        o.set_position(v3(0.0, -(b.position.y + b.size.y * 0.16) * k, 0.0));
    }
    n.add_child(&o);
    n
}
fn halberd() -> Gd<Node3D> {
    let mut n = spear();
    let mut st = SurfaceTool::new_gd();
    st.begin(PrimitiveType::TRIANGLES);
    st.set_smooth_group(u32::MAX);
    // сокира спереду, гак позаду: плаский обрис із тонким краєм
    for (o, c) in [(vec![(0.0, 0.8), (0.1, 0.84), (0.25, 0.7), (0.3, 0.86), (0.29, 1.02), (0.22, 1.16), (0.1, 1.0), (0.0, 1.04)], (0.08, 0.92)), (vec![(0.0, 0.86), (0.0, 0.98), (-0.09, 0.95), (-0.2, 0.82), (-0.09, 0.88)], (-0.04, 0.92))] {
        for i in 0..o.len() {
            let (a, b) = (o[i], o[(i + 1) % o.len()]);
            for s in [1.0f32, -1.0] {
                let (p, q, r) = (v3(0.013 * s, c.1, c.0), v3(0.002 * s, a.1, a.0), v3(0.002 * s, b.1, b.0));
                let l = if s > 0.0 { [p, q, r] } else { [p, r, q] };
                l.into_iter().for_each(|v| st.add_vertex(v));
            }
        }
    }
    st.generate_normals();
    let mut m = steel();
    m.set_cull_mode(CullMode::DISABLED);
    st.set_material(&m);
    n.add_child(&mi(&st.commit().unwrap()));
    n
}
/// Межі моделі в її власних координатах.
pub fn bounds(n: &Gd<Node3D>) -> Aabb {
    fn go(n: &Gd<Node>, t: Transform3D, out: &mut Option<Aabb>) {
        let tt = match n.clone().try_cast::<Node3D>() {
            Ok(x) => t * x.get_transform(),
            Err(_) => t,
        };
        if let Ok(m) = n.clone().try_cast::<MeshInstance3D>() {
            let b = tt * m.get_aabb();
            *out = Some(out.map_or(b, |o| o.merge(b)));
        }
        for c in n.get_children().iter_shared() {
            go(&c, tt, out);
        }
    }
    let mut out = None;
    for c in n.get_children().iter_shared() {
        go(&c, Transform3D::IDENTITY, &mut out);
    }
    if out.is_none() {
        go(&n.clone().upcast(), n.get_transform().affine_inverse(), &mut out);
    }
    out.unwrap_or(Aabb::new(Vector3::ZERO, Vector3::ONE))
}
pub fn hold(sk: &mut Gd<Skeleton3D>, bone: &str, h: &Held) {
    let mut b = BoneAttachment3D::new_alloc();
    sk.add_child(&b);
    b.set_bone_name(bone);
    // сталі назви: рухи постаті ведуть і тятиву, стрілу чи пращу
    b.set_name(&format!("Hold{}", &bone[4..]));
    let mut o = weapon(&h.model);
    o.set_name("W");
    b.add_child(&o);
    o.set_position(h.pos);
    o.set_rotation_degrees(h.rot);
    o.rotate_object_local(Vector3::UP, crate::moves::edge(&h.model));
    o.set_scale(Vector3::ONE * h.scale);
}

/// Чіпляє вузол до кістки.
pub fn hold_node(sk: &mut Gd<Skeleton3D>, bone: &str, n: &Gd<Node3D>) {
    // одна прив'язка на кістку, скільки б оздоб на ній не було
    let nm = format!("On_{bone}");
    let mut b = match sk.get_node_or_null(&nm) {
        Some(b) => b,
        None => {
            let mut b = BoneAttachment3D::new_alloc();
            b.set_name(&nm);
            sk.add_child(&b);
            b.set_bone_name(bone);
            b.upcast()
        }
    };
    b.add_child(n);
}
/// Дрібні деталі на кожній кістці стають однією: сагайдак зі стрілами малюється за раз, а не за двадцять два.
fn fuse_trim(sk: &Gd<Skeleton3D>, key: &str) {
    for b in sk.get_children().iter_shared() {
        let nm = b.get_name().to_string();
        if nm.starts_with("On_") {
            fuse(&b.cast(), &format!("{key} {nm}"));
        }
    }
}
/// Зливає нерухомі однотонні деталі вузла в одну сітку: колір іде у вершини, поверхні діляться лише за блиском і сяйвом.
/// Однаковий `key` (якщо не порожній) бере вже зліплену сітку.
pub fn fuse(host: &Gd<Node3D>, key: &str) {
    use base_material_3d::{BillboardMode, Feature, Flags};
    // сітка, перетворення відносно вузла
    let mut parts: Vec<(Gd<MeshInstance3D>, Transform3D, Gd<BaseMaterial3D>)> = vec![];
    fn go(n: &Gd<Node>, t: Transform3D, out: &mut Vec<(Gd<MeshInstance3D>, Transform3D, Gd<BaseMaterial3D>)>) {
        for c in n.get_children().iter_shared() {
            let Ok(q) = c.clone().try_cast::<Node3D>() else { continue };
            if !q.is_visible() {
                continue;
            }
            let t = t * q.get_transform();
            if let Ok(m) = c.clone().try_cast::<MeshInstance3D>()
                && m.get_skin().is_none()
                && m.get_material_overlay().is_none()
                && let Some(mesh) = m.get_mesh()
                && mesh.get_surface_count() == 1
                && let Some(b) = m.get_active_material(0).and_then(|b| b.try_cast::<BaseMaterial3D>().ok())
                && b.get_billboard_mode() == BillboardMode::DISABLED
                && b.get_texture(base_material_3d::TextureParam::ALBEDO).is_none()
                && !b.get_feature(Feature::NORMAL_MAPPING)
            {
                out.push((m, t, b));
            }
            go(&c, t, out);
        }
    }
    go(&host.clone().upcast(), Transform3D::IDENTITY, &mut parts);
    if parts.len() < 3 {
        return;
    }
    let old = A.with(|a| a.borrow().fused.get(key).cloned());
    let mesh = old.unwrap_or_else(|| {
        struct Heap {
            m: Gd<BaseMaterial3D>,
            v: Vec<Vector3>,
            n: Vec<Vector3>,
            c: Vec<Color>,
            i: Vec<i32>,
        }
        let mut heaps: Vec<(String, Heap)> = vec![];
        for (m, t, b) in &parts {
            let glow = b.get_feature(Feature::EMISSION);
            let k = format!("{:?} {:.1} {:.1} {:?} {:?} {}", b.get_transparency(), b.get_roughness(), b.get_metallic(), b.get_cull_mode(), b.get_shading_mode(), if glow { format!("{:?} {}", b.get_emission(), b.get_emission_energy_multiplier()) } else { String::new() });
            let a = m.get_mesh().unwrap().surface_get_arrays(0);
            let (Ok(v), Ok(n)) = (a.at(0).try_to::<PackedVector3Array>(), a.at(1).try_to::<PackedVector3Array>()) else { continue };
            let idx: Vec<i32> = a.at(12).try_to::<PackedInt32Array>().ok().filter(|x| !x.is_empty()).map_or_else(|| (0..v.len() as i32).collect(), |x| x.to_vec());
            let at = heaps.iter().position(|q| q.0 == k).unwrap_or_else(|| {
                let mut m: Gd<BaseMaterial3D> = b.duplicate_resource().cast();
                m.set_albedo(Color::WHITE);
                m.set_flag(Flags::ALBEDO_FROM_VERTEX_COLOR, true);
                m.set_flag(Flags::SRGB_VERTEX_COLOR, true);
                heaps.push((k, Heap { m, v: vec![], n: vec![], c: vec![], i: vec![] }));
                heaps.len() - 1
            });
            let h = &mut heaps[at].1;
            let o = h.v.len() as i32;
            h.v.extend(v.as_slice().iter().map(|q| *t * *q));
            let nb = t.basis.inverse().transposed();
            h.n.extend(n.as_slice().iter().map(|q| (nb * *q).normalized_or_zero()));
            // власні кольори вершин множаться на колір матеріалу
            let own = if b.get_flag(Flags::ALBEDO_FROM_VERTEX_COLOR) { a.at(3).try_to::<PackedColorArray>().ok() } else { None };
            let srgb = b.get_flag(Flags::SRGB_VERTEX_COLOR);
            let k = b.get_albedo();
            match own {
                Some(c) if c.len() == v.len() => h.c.extend(c.as_slice().iter().map(|q| {
                    let q = if srgb { *q } else { q.linear_to_srgb() };
                    rgba(q.r * k.r, q.g * k.g, q.b * k.b, q.a * k.a)
                })),
                _ => h.c.extend(std::iter::repeat_n(k, v.len())),
            }
            // дзеркальний масштаб вивертає трикутники
            let flip = t.basis.determinant() < 0.0;
            h.i.extend(idx.chunks_exact(3).flat_map(|q| if flip { [q[0] + o, q[2] + o, q[1] + o] } else { [q[0] + o, q[1] + o, q[2] + o] }));
        }
        let mut am = ArrayMesh::new_gd();
        for (_, h) in heaps {
            let mut a = VarArray::new();
            a.resize(mesh::ArrayType::MAX.ord() as usize, &Variant::nil());
            a.set(0, &PackedVector3Array::from(h.v).to_variant());
            a.set(1, &PackedVector3Array::from(h.n).to_variant());
            a.set(3, &PackedColorArray::from(h.c).to_variant());
            a.set(12, &PackedInt32Array::from(h.i).to_variant());
            am.add_surface_from_arrays(PrimitiveType::TRIANGLES, &a);
            let n = am.get_surface_count() - 1;
            am.surface_set_material(n, &h.m);
        }
        if !key.is_empty() {
            A.with(|a| a.borrow_mut().fused.insert(key.to_owned(), am.clone()));
        }
        am
    });
    for (mut m, _, _) in parts {
        // вузол із дітьми лишається, зникає тільки його власна сітка
        if m.get_child_count() > 0 {
            m.set_mesh(Gd::null_arg());
        } else {
            m.free();
        }
    }
    let mut o = mi(&mesh);
    o.set_name("Fused");
    host.clone().add_child(&o);
}
fn effects(root: &Gd<Node3D>, d: &Look) {
    if d.ash && d.file.is_some() {
        // звірі без розгортки: темна вуглина з жаром у тріщинах замість шкіри
        meshes(root).iter_mut().for_each(|m| crate::beast::barky(m, rgb(0.30, 0.25, 0.23), 0.0, 1.0));
    } else if d.ash {
        meshes(root).iter_mut().for_each(ashen);
    }
    if d.fog {
        meshes(root).iter_mut().for_each(foggy);
    }
    if d.body.is_some() && d.frost {
        meshes(root).iter_mut().for_each(|m| swap_shader(m, "ice", |c| &mut c.ice));
        return;
    }
    if d.body.is_some() && d.dark {
        meshes(root).iter_mut().for_each(|m| swap_shader(m, "dead", |c| &mut c.dead));
        return;
    }
    if d.frost || d.dark {
        meshes(root).iter_mut().for_each(|m| m.set_material_overlay(&over(d.frost)));
    }
}

pub fn tint(m: &mut Gd<MeshInstance3D>, c: Color, cloth: bool, metal: bool) {
    for i in 0..m.get_mesh().unwrap().get_surface_count() {
        let Some(mt) = m.get_active_material(i).filter(|x| x.is_class("BaseMaterial3D")) else { continue };
        let nm = mt.get_name().to_string();
        if cloth && !["MI_Ranger", "MI_Peasant", "MI_Knight", "MI_Wizard", "MI_Noble"].contains(&nm.as_str()) {
            continue;
        }
        // яскравість буває більшою за 1, тому ключ — біти кольору
        let k = (mt.instance_id(), c.r.to_bits() ^ c.g.to_bits().rotate_left(11) ^ c.a.to_bits().rotate_left(5), c.b.to_bits(), metal);
        let new = A.with(|a| {
            a.borrow_mut()
                .tints
                .entry(k)
                .or_insert_with(|| {
                    let mut n: Gd<BaseMaterial3D> = mt.duplicate_resource().cast();
                    n.set_albedo(rgb(c.r, c.g, c.b));
                    // нульова прозорість відтінку: сукно спершу вибілене, тож барва лягає чиста
                    let pale = format!("res://assets/chars/T_{}_Pale.jpg", nm.trim_start_matches("MI_"));
                    if cloth && c.a < 0.5 && ResourceLoader::singleton().exists(&pale) {
                        n.set_texture(TextureParam::ALBEDO, &res::<Texture2D>(&pale));
                    }
                    if metal {
                        n.set_metallic(0.75);
                        n.set_roughness(0.38);
                        for t in [TextureParam::METALLIC, TextureParam::ROUGHNESS, TextureParam::ORM] {
                            n.set_texture(t, Gd::null_arg());
                        }
                    }
                    n.upcast()
                })
                .clone()
        });
        m.set_surface_override_material(i, &new);
    }
}

fn swap_shader(m: &mut Gd<MeshInstance3D>, name: &str, pickc: fn(&mut Cache) -> &mut HashMap<InstanceId, Gd<Material>>) {
    for i in 0..m.get_mesh().unwrap().get_surface_count() {
        let Some(mt) = m.get_active_material(i) else { continue };
        let new = A.with(|a| {
            pickc(&mut a.borrow_mut())
                .entry(mt.instance_id())
                .or_insert_with(|| {
                    let mut s = shader(name);
                    if let Ok(b) = mt.clone().try_cast::<BaseMaterial3D>() {
                        s.set_shader_parameter("tex", &b.get_texture(TextureParam::ALBEDO).to_variant());
                        s.set_shader_parameter("cut", &(b.get_transparency() != Transparency::DISABLED).to_variant());
                        let nm = b.get_name().to_string();
                        s.set_shader_parameter("base", &b.get_albedo().to_variant());
                        if let Some(t) = b.get_texture(TextureParam::NORMAL) {
                            s.set_shader_parameter("nrm", &t.to_variant());
                        }
                        s.set_shader_parameter("eye", &(if nm.contains("Eyes") { 1.0 } else { 0.0 }).to_variant());
                        if name == "dead" {
                            let c = b.get_albedo();
                            let cloth = ["MI_Ranger", "MI_Peasant", "MI_Knight", "MI_Wizard", "MI_Noble"].contains(&nm.as_str());
                            s.set_shader_parameter("cloth", &cloth.to_variant());
                            // барва тліну йде від одягу: болото зелене, упирі сірі
                            s.set_shader_parameter("rot", &(if cloth { rgb(c.r * 0.72, c.g * 0.72, c.b * 0.72) } else { rgb(0.36, 0.42, 0.33) }).to_variant());
                            s.set_shader_parameter("base", &Color::WHITE.to_variant());
                        }
                    }
                    s.upcast()
                })
                .clone()
        });
        m.set_surface_override_material(i, &new);
    }
}
fn ashen(m: &mut Gd<MeshInstance3D>) {
    swap_shader(m, "ash", |c| &mut c.ash);
}
fn foggy(m: &mut Gd<MeshInstance3D>) {
    swap_shader(m, "fog_unit", |c| &mut c.fog);
    no_shadow(m);
}
/// Крижана кірка або темна шерсть поверх моделі.
fn over(frost: bool) -> Gd<ShaderMaterial> {
    A.with(|a| {
        a.borrow_mut()
            .overs
            .entry(frost)
            .or_insert_with(|| {
                let mut s = shader("frost");
                s.set_shader_parameter("rough", &(if frost { 0.35 } else { 0.9 }).to_variant());
                let c = if frost { rgba(0.42, 0.72, 0.95, 0.62) } else { rgba(0.03, 0.02, 0.05, 0.72) };
                s.set_shader_parameter("col", &c.to_variant());
                s.set_shader_parameter("rim", &(if frost { 1.0 } else { 0.0 }).to_variant());
                s
            })
            .clone()
    })
}

pub fn animal(d: &Look) -> Gd<Node3D> {
    let mut root = node3();
    let mut s = inst(&format!("res://assets/animals/{}", d.file.unwrap()));
    s.set_name("M");
    // ці дві моделі намальовано не обличчям уперед
    let turn_by = match d.file.unwrap().s() {
        "Wasp.glb" => -90.0,
        _ => 0.0,
    };
    s.rotate_y(rad(turn_by));
    root.add_child(&s);
    let ap: Gd<AnimationPlayer> = find(&s.clone().upcast()).unwrap();
    for nm in ap.get_animation_list().as_slice() {
        let n = nm.to_string();
        if n.contains("Idle") || n.contains("Flying") || n.ends_with("_Walk") || ["Idle", "Idle_2", "Walk", "Gallop", "Canter", "Trot", "Graze", "Eating", "Run"].contains(&n.rsplit('|').next().unwrap()) {
            ap.get_animation(&n).unwrap().set_loop_mode(LoopMode::LINEAR);
        }
    }
    if !d.paint.is_empty() && d.bark.is_none() {
        let mut l = meshes(&s);
        // одна модель із кількома поверхнями: колір на кожну поверхню, інакше на кожну частину
        let one = l.len() == 1;
        for (i, m) in l.iter_mut().enumerate() {
            for q in 0..m.get_mesh().unwrap().get_surface_count() {
                let c = d.paint[if one { q as usize } else { i }.min(d.paint.len() - 1)];
                m.set_surface_override_material(q, &mat(rgba(c[0], c[1], c[2], c[3]), 0.9, 0.0, 0.0));
            }
        }
    }
    if d.lift > 0.0 {
        s.set_position(v3(0.0, d.lift / d.size(), 0.0));
    }
    if let Some(b) = d.bark {
        crate::beast::grow(&s, &b);
    }
    if d.fur > 0.0 {
        for mut m in meshes(&s) {
            crate::beast::furry(&mut m, d.fur, d.tint.unwrap_or(Color::WHITE), &["Eye", "Hoov", "Horn", "Nose", "Muzzle", "LightBlue", "Teeth", "Red", "Yellow_"]);
        }
    }
    effects(&root, d);
    root.set_scale(Vector3::ONE * d.size());
    root
}
/// Воїн загону: людина або звір.
pub fn figure(id: &str, k: usize) -> Gd<Node3D> {
    if id == "hero" {
        return crate::hero::battle_hero();
    }
    let l = &db::unit(id).looks;
    let d = &l[k % l.len()];
    shape(d)
}
/// Вигляд за описом: звір, збудована істота, вершник або людина.
pub fn shape(d: &Look) -> Gd<Node3D> {
    if d.file.is_some() {
        return animal(d);
    }
    if d.beast.is_some() {
        return crate::beast::build(d);
    }
    if d.build.is_some() {
        return crate::rig::build(d);
    }
    let Some(m) = &d.mount else { return human(d) };
    // спершу звір: рух загону грає він, а вершник сидить у сідлі
    let mut root = node3();
    root.set_name("Mount");
    let mut h = human(d);
    h.set_name("Rider");
    if m.file == "horse.glb" {
        let mut a = crate::hero::plain_horse(&m.paint);
        a.set_scale(Vector3::ONE * m.scale);
        root.add_child(&a);
        crate::hero::mount(&a, &mut h, "RideArms");
        return root;
    }
    let mut a = shape(&Look { beast: Some(m.file), scale: Some(m.scale), tint: m.paint.first().map(|c| rgba(c[0], c[1], c[2], c[3])), trim: m.trim.clone(), ..Look::default() });
    a.set_name("A");
    let mut hold = a.get_node_as::<Node3D>("M");
    root.add_child(&a);
    hold.add_child(&h);
    crate::hero::sit(&mut h, m.seat, "RideArms");
    // решта залоги сидить, куди посадили, й сама не б'є
    for (i, c) in m.crew.iter().enumerate() {
        let mut q = shape(&c.look);
        q.set_name(&format!("Rider{}", i + 2));
        hold.add_child(&q);
        crate::hero::sit(&mut q, [c.at[1], c.at[2]], "RideArms");
        let mut p = q.get_position();
        p.x = c.at[0];
        q.set_position(p);
        let k = q.get_scale();
        q.set_rotation_degrees(v3(0.0, c.yaw, 0.0));
        q.set_scale(k);
    }
    root
}

pub fn player_of(n: &Gd<Node3D>) -> Option<Gd<AnimationPlayer>> {
    // вершник має власні рухи, до коня вони не стосуються
    fn go(n: &Gd<Node>, top: bool) -> Option<Gd<AnimationPlayer>> {
        if let Ok(a) = n.clone().try_cast::<AnimationPlayer>() {
            return Some(a);
        }
        let nm = n.get_name().to_string();
        if !top && (nm.starts_with("Seat") || nm.starts_with("Rider")) {
            return None;
        }
        n.get_children().iter_shared().find_map(|c| go(&c, false))
    }
    go(&n.clone().upcast(), true)
}
pub fn play(n: &Gd<Node3D>, nm: &str, blend: f32, speed: f32) {
    if nm.starts_with("Die_") || nm.contains("Death") {
        crate::folk::fall(n);
    }
    // удар вершника: махає він, а кінь лише робить крок
    if n.get_name().to_string().starts_with("Mount")
        && let Some(r) = n.find_child_ex("Rider").owned(false).done()
    {
        let r: Gd<Node3D> = r.cast();
        play(&r, if nm == "Attack" { "RideHit" } else if nm.starts_with("Hurt") || nm == "Cheer" { nm } else { "RideArms" }, 0.1, speed.max(1.0));
    }
    crate::trim::drape(n, Some(if nm.contains("Sprint") { 1.0 } else if nm.contains("Jog") { 0.7 } else if nm.contains("Walk") { 0.25 } else if nm == "RideFast" { 0.8 } else { 0.0 }), Some(if nm.starts_with("Ride") { 1.0 } else { 0.0 }), ["Idle", "Guard", "Talking"].iter().any(|k| nm.contains(k)));
    let Some(mut ap) = player_of(n) else { return };
    let mut name = nm.to_owned();
    if let Some(d) = armed(n)
        && let Some(sk) = crate::grip::bones(n)
    {
        // удари, відсахи й смерті починаються з тієї стійки, в якій людина стоїть
        if ["Idle", "Guard", "RideArms"].iter().any(|k| nm.contains(k)) {
            n.clone().set_meta("rest", &nm.to_variant());
        }
        let meta = |m: &str, no: &str| if n.has_meta(m) { n.get_meta(m).to_string() } else { no.to_owned() };
        let (rest, k) = (meta("rest", "Idle"), meta("grip", ""));
        if let Some(x) = crate::moves::name(&k, &sk, &d, nm, &rest) {
            name = x;
        } else if !k.is_empty()
            && let Some(x) = crate::grip::name(&k, &sk, &d, nm)
        {
            name = x;
        }
    }
    if !ap.has_animation(&name) {
        // «~Death» шукає будь-яку схожу назву: у кожного набору моделей вона своя
        let loose = nm.strip_prefix('~');
        let end = format!("|{nm}");
        match ap.get_animation_list().as_slice().iter().map(|x| x.to_string()).find(|x| x.ends_with(&end) || loose.is_some_and(|l| x.ends_with(l) || (l == "Death" && x.ends_with("Dying")))) {
            Some(x) => name = x,
            None => return,
        }
    }
    if !ap.is_inside_tree() {
        ap.set_autoplay(&name);
    }
    ap.play_ex().name(&name).custom_blend(blend as f64).custom_speed(speed).done();
}
/// Швидкість усіх рухів моделі.
pub fn rate(n: &Gd<Node3D>, k: f32) {
    if let Some(mut ap) = player_of(n) {
        ap.set_speed_scale(k);
    }
}
/// Зміна ходи: нова починається з тієї самої частини кроку, де була стара.
pub fn shift(n: &Gd<Node3D>, nm: &str, blend: f32, speed: f32) {
    let at = player_of(n).filter(|a| a.is_playing()).map(|a| a.get_current_animation_position() / a.get_current_animation_length().max(0.01));
    play(n, nm, blend, speed);
    if let (Some(k), Some(mut a)) = (at, player_of(n)) {
        let l = a.get_current_animation_length();
        a.seek(k * l);
    }
}
/// Зсуває рух у випадкове місце, щоб воїни не ворушилися однаково.
pub fn shuffle(n: &Gd<Node3D>, sec: f32) {
    if let Some(mut ap) = player_of(n) {
        ap.seek(sec as f64);
    }
}

// ---------- злиття деталей ----------
fn flat_parts(n: &Gd<Node>, t: Transform3D, out: &mut Vec<(Gd<Mesh>, Transform3D)>) {
    let tt = match n.clone().try_cast::<Node3D>() {
        Ok(x) => t * x.get_transform(),
        Err(_) => t,
    };
    if let Ok(m) = n.clone().try_cast::<MeshInstance3D>() {
        out.push((m.get_mesh().unwrap(), tt));
    }
    for c in n.get_children().iter_shared() {
        flat_parts(&c, tt, out);
    }
}
/// Каміння: одна тріщинувата порода з мохом, накладена з трьох боків, щоб не тягнулась.
fn boulder(m: &mut Gd<Mesh>) {
    let mut n: Gd<Mesh> = m.duplicate_resource().cast();
    for i in 0..n.get_surface_count() {
        let Some(old) = n.surface_get_material(i).and_then(|x| x.try_cast::<BaseMaterial3D>().ok()) else { continue };
        let k = format!("boulder {}", old.get_name());
        let new = A.with(|a| a.borrow().mats.get(&k).cloned()).unwrap_or_else(|| {
            let mut b: Gd<BaseMaterial3D> = old.duplicate_resource().cast();
            b.set_texture(TextureParam::ALBEDO, &res::<Texture2D>("res://assets/nature/Rocks_Diffuse.jpg"));
            b.set_feature(base_material_3d::Feature::NORMAL_MAPPING, true);
            b.set_texture(TextureParam::NORMAL, &res::<Texture2D>("res://assets/nature/Rocks_Normal.jpg"));
            b.set_normal_scale(1.1);
            b.set_flag(base_material_3d::Flags::UV1_USE_TRIPLANAR, true);
            b.set_uv1_scale(Vector3::ONE * 0.42);
            b.set_roughness(0.9);
            b.set_specular(0.25);
            let b: Gd<Material> = b.upcast();
            A.with(|a| a.borrow_mut().mats.insert(k.clone(), b.clone()));
            b
        });
        n.surface_set_material(i, &new);
    }
    *m = n;
}
pub fn parts_of(key: &str) -> Vec<(Gd<Mesh>, Transform3D)> {
    if let Some(l) = A.with(|a| a.borrow().parts.get(key).cloned()) {
        return l;
    }
    if key.starts_with("mon/") {
        // пам'ятники будує код, а не файл
        return vec![(crate::monument::part_mesh(key).upcast(), Transform3D::IDENTITY)];
    }
    let n = inst(&format!("res://assets/{key}.gltf"));
    let mut l = vec![];
    flat_parts(&n.clone().upcast(), Transform3D::IDENTITY, &mut l);
    n.free();
    if key.contains("Rock") || key.contains("Pebble") {
        l.iter_mut().for_each(|(m, _)| boulder(m));
    }
    for (m, _) in &l {
        for i in 0..m.get_surface_count() {
            if let Some(mut b) = m.surface_get_material(i).and_then(|x| x.try_cast::<BaseMaterial3D>().ok()) {
                b.set_texture_filter(base_material_3d::TextureFilter::LINEAR_WITH_MIPMAPS_ANISOTROPIC);
            }
        }
    }
    A.with(|a| a.borrow_mut().parts.insert(key.to_owned(), l.clone()));
    l
}
/// Зливає багато статичних деталей в одну модель (менше викликів малювання).
pub fn merged(parts: &[Part], tone: Color) -> Gd<MeshInstance3D> {
    let mut by: Vec<(String, Gd<SurfaceTool>)> = vec![];
    for (key, t) in parts {
        for (mesh, mt) in parts_of(key) {
            for i in 0..mesh.get_surface_count() {
                let Some(m) = mesh.surface_get_material(i) else { continue };
                let k = format!("{}|{}|{:?}", key.split('/').next().unwrap(), m.get_name(), tone);
                let idx = by.iter().position(|q| q.0 == k).unwrap_or_else(|| {
                    let mut st = SurfaceTool::new_gd();
                    st.begin(PrimitiveType::TRIANGLES);
                    by.push((k.clone(), st));
                    A.with(|a| {
                        a.borrow_mut().mats.entry(k.clone()).or_insert_with(|| {
                            if tone != Color::WHITE
                                && let Ok(b) = m.clone().try_cast::<BaseMaterial3D>()
                            {
                                let mut b: Gd<BaseMaterial3D> = b.duplicate_resource().cast();
                                let c = b.get_albedo();
                                b.set_albedo(rgba(c.r * tone.r, c.g * tone.g, c.b * tone.b, c.a * tone.a));
                                return b.upcast();
                            }
                            m.clone()
                        });
                    });
                    by.len() - 1
                });
                by[idx].1.append_from(&mesh, i, *t * mt);
            }
        }
    }
    let mut am = ArrayMesh::new_gd();
    let mut big = 0;
    for (k, mut st) in by {
        st.index();
        st.commit_ex().existing(&am).done();
        let m = A.with(|a| a.borrow().mats[&k].clone());
        let n = am.get_surface_count() - 1;
        big += am.surface_get_array_len(n);
        am.surface_set_material(n, &m);
    }
    // великі будівлі дістають рівні деталізації: здалеку мур не варт тридцяти тисяч трикутників
    if big > 6000 {
        let t0 = std::time::Instant::now();
        let mut im = ImporterMesh::new_gd();
        for i in 0..am.get_surface_count() {
            im.add_surface_ex(PrimitiveType::TRIANGLES, &am.surface_get_arrays(i)).material(am.surface_get_material(i).as_ref()).flags(am.surface_get_format(i).ord() & !((1u64 << 26) - 1)).done();
        }
        im.generate_lods(40.0, 25.0, &VarArray::new());
        if let Some(m) = im.get_mesh() {
            am = m;
        }
        LODS.set(LODS.get() + t0.elapsed().as_millis() as i32);
    }
    mi(&am)
}

/// М'яка кругла пляма: сяйво, дим, іскри.
pub fn blob() -> Gd<Texture2D> {
    if let Some(b) = A.with(|a| a.borrow().blob.clone()) {
        return b;
    }
    let mut g = GradientTexture2D::new_gd();
    g.set_width(64);
    g.set_height(64);
    g.set_fill(gradient_texture_2d::Fill::RADIAL);
    g.set_fill_from(v2(0.5, 0.5));
    g.set_fill_to(v2(0.5, 0.02));
    g.set_gradient(&gradient(&[(0.0, Color::WHITE), (0.5, rgba(1.0, 1.0, 1.0, 0.45)), (1.0, rgba(1.0, 1.0, 1.0, 0.0))]));
    let t: Gd<Texture2D> = g.upcast();
    A.with(|a| a.borrow_mut().blob = Some(t.clone()));
    t
}
pub fn gradient(p: &[(f32, Color)]) -> Gd<Gradient> {
    let mut g = Gradient::new_gd();
    g.set_offsets(&p.iter().map(|q| q.0).collect::<PackedFloat32Array>());
    g.set_colors(&p.iter().map(|q| q.1).collect::<PackedColorArray>());
    g
}
pub fn noise_tex(size: i32, freq: f32, octaves: i32, ramp: Option<[Color; 2]>) -> Gd<NoiseTexture2D> {
    let mut f = FastNoiseLite::new_gd();
    f.set_frequency(freq);
    f.set_fractal_octaves(octaves);
    let mut t = NoiseTexture2D::new_gd();
    t.set_width(size);
    t.set_height(size);
    t.set_seamless(true);
    t.set_generate_mipmaps(true);
    t.set_noise(&f);
    if let Some([a, b]) = ramp {
        t.set_color_ramp(&gradient(&[(0.0, a), (1.0, b)]));
    }
    t
}

// ---------- речі, побудовані кодом ----------
fn bow() -> Gd<Node3D> {
    let mut n = node3();
    n.add_child(&crate::moves::bow_mesh());
    cyl(&mut n, 0.026, 0.026, 0.13, 0.0, &paint(rgb(0.2, 0.11, 0.07)));
    n.add_child(&crate::moves::arrow(0.78, false));
    n
}
/// Посох: вузлувате дерево, що тримає кристал.
fn staff() -> Gd<Node3D> {
    let mut n = node3();
    let wood = paint(rgb(0.26, 0.17, 0.11));
    cyl(&mut n, 0.017, 0.026, 1.72, -0.2, &wood);
    for y in [-0.12, 0.12, 0.42] {
        cyl(&mut n, 0.026, 0.024, 0.05, y, &paint(rgb(0.4, 0.26, 0.13)));
    }
    let gem = mat(rgb(0.25, 0.62, 0.85), 0.12, 0.1, 0.55);
    let mut g = mi_at(&ball(0.05, &gem), v3(0.0, 0.8, 0.0));
    g.set_scale(v3(0.8, 1.5, 0.8));
    n.add_child(&g);
    for k in 0..4 {
        // гілочки обіймають кристал
        let a = TAU * k as f32 / 4.0;
        for (y, r, h, lean) in [(0.7, 0.036, 0.15, 0.36), (0.84, 0.058, 0.13, -0.3)] {
            let mut c = CylinderMesh::new_gd();
            c.set_top_radius(0.008);
            c.set_bottom_radius(0.012);
            c.set_height(h);
            c.set_radial_segments(8);
            c.set_material(&wood);
            let mut m = mi_at(&c, v3(a.cos() * r, y, a.sin() * r));
            m.set_basis(Basis::from_axis_angle(v3(a.sin(), 0.0, -a.cos()), lean));
            n.add_child(&m);
        }
    }
    cyl(&mut n, 0.028, 0.02, 0.07, -1.06, &mat(rgb(0.4, 0.38, 0.36), 0.45, 0.8, 0.0));
    n
}
pub fn steel() -> Gd<StandardMaterial3D> {
    mat(rgb(0.66, 0.68, 0.72), 0.36, 0.55, 0.0)
}
/// Спис: древко, обмотка, листоподібне вістря з ребром.
fn spear() -> Gd<Node3D> {
    let mut n = node3();
    cyl(&mut n, 0.016, 0.019, 2.05, -0.02, &paint(rgb(0.35, 0.22, 0.12)));
    for (y, h) in [(0.0, 0.24), (0.86, 0.12)] {
        cyl(&mut n, 0.021, 0.021, h, y, &paint(rgb(0.2, 0.12, 0.08)));
    }
    cyl(&mut n, 0.017, 0.026, 0.16, 1.06, &steel());
    n.add_child(&mi(&blade(&[(1.1, 0.012), (1.2, 0.05), (1.32, 0.036), (1.46, 0.0)], 0.013, &steel())));
    cyl(&mut n, 0.022, 0.012, 0.09, -1.08, &steel());
    n
}
/// Двосічне лезо: висоти й пів ширини; `t` — пів товщини посередині.
fn blade(p: &[(f32, f32)], t: f32, m: &Gd<StandardMaterial3D>) -> Gd<ArrayMesh> {
    let mut st = SurfaceTool::new_gd();
    st.begin(PrimitiveType::TRIANGLES);
    st.set_smooth_group(u32::MAX);
    let last = p.len() as f32 - 1.0;
    for i in 1..p.len() {
        let (a, b) = (p[i - 1], p[i]);
        let th = |k: f32| t * (1.0 - k / last * 0.8);
        let (ta, tb) = (th(i as f32 - 1.0), th(i as f32));
        for (sx, sz) in [(1.0f32, 1.0f32), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
            let q = [v3(0.0, a.0, ta * sz), v3(a.1 * sx, a.0, 0.0), v3(b.1 * sx, b.0, 0.0), v3(0.0, b.0, tb * sz)];
            let order = if sx * sz > 0.0 { [0, 2, 1, 0, 3, 2] } else { [0, 1, 2, 0, 2, 3] };
            for k in order {
                st.add_vertex(q[k]);
            }
        }
    }
    st.generate_normals();
    st.set_material(m);
    st.commit().unwrap()
}
/// Коса: довге древко з ручкою та серп, що дивиться вперед.
fn scythe() -> Gd<Node3D> {
    let mut n = node3();
    cyl(&mut n, 0.018, 0.023, 1.85, -0.12, &paint(rgb(0.42, 0.3, 0.18)));
    let mut h = mi_at(&{
        let mut c = CylinderMesh::new_gd();
        c.set_top_radius(0.014);
        c.set_bottom_radius(0.014);
        c.set_height(0.16);
        c.set_material(&paint(rgb(0.3, 0.2, 0.12)));
        c
    }, v3(0.0, -0.36, 0.08));
    h.set_rotation(v3(PI / 2.0, 0.0, 0.0));
    n.add_child(&h);
    cyl(&mut n, 0.027, 0.027, 0.1, 0.76, &steel());
    let mut st = SurfaceTool::new_gd();
    st.begin(PrimitiveType::TRIANGLES);
    st.set_smooth_group(u32::MAX);
    let edge = |i: i32| {
        let t = i as f32 / 18.0;
        let p = v3(0.0, 0.8 + 0.1 * (t * PI * 0.8).sin() - 0.3 * t * t, 0.8 * t);
        // обух товстий, лезо тонке
        [p + v3(0.007, 0.0, 0.0), p - v3(0.007, 0.0, 0.0), p - v3(0.0, 0.1 * (1.0 - t).powf(0.6), 0.0)]
    };
    for i in 1..19 {
        let (l, c) = (edge(i - 1), edge(i));
        for (a, b) in [(0, 1), (1, 2), (2, 0)] {
            for v in [l[a], l[b], c[a], c[a], l[b], c[b]] {
                st.add_vertex(v);
            }
        }
    }
    st.generate_normals();
    let mut m = steel();
    m.set_cull_mode(CullMode::DISABLED);
    st.set_material(&m);
    n.add_child(&mi(&st.commit().unwrap()));
    n
}
/// Самостріл: ложе вздовж осі зброї, сталеві плечі впоперек.
fn crossbow() -> Gd<Node3D> {
    let mut n = node3();
    let wood = paint(rgb(0.33, 0.2, 0.11));
    let bx = |s: Vector3, p: Vector3, m: &Gd<StandardMaterial3D>| {
        let mut b = BoxMesh::new_gd();
        b.set_size(s);
        b.set_material(m);
        mi_at(&b, p)
    };
    n.add_child(&bx(v3(0.045, 0.86, 0.05), v3(0.0, 0.16, 0.05), &wood));
    n.add_child(&bx(v3(0.05, 0.2, 0.1), v3(0.0, -0.3, 0.03), &wood));
    n.add_child(&bx(v3(0.03, 0.05, 0.12), v3(0.0, 0.0, -0.01), &wood));
    n.add_child(&bx(v3(0.052, 0.12, 0.012), v3(0.0, 0.1, 0.078), &steel()));
    // плечі дугою назад, тятива й болт рухаються разом із пострілом
    n.add_child(&crate::moves::prod_mesh());
    n.add_child(&crate::moves::arrow(0.44, true));
    // стремено
    for (a, b) in [(v3(-0.05, 0.6, 0.05), v3(-0.05, 0.68, 0.05)), (v3(0.05, 0.6, 0.05), v3(0.05, 0.68, 0.05)), (v3(-0.05, 0.68, 0.05), v3(0.05, 0.68, 0.05))] {
        n.add_child(&rod(a, b, 0.007, &steel()));
    }
    n
}
/// Паличка між двома точками.
pub fn rod(a: Vector3, b: Vector3, r: f32, m: &Gd<StandardMaterial3D>) -> Gd<MeshInstance3D> {
    let mut c = CylinderMesh::new_gd();
    c.set_top_radius(r);
    c.set_bottom_radius(r);
    c.set_height((b - a).length());
    c.set_radial_segments(10);
    c.set_rings(1);
    c.set_material(m);
    let mut o = mi_at(&c, (a + b) * 0.5);
    let d = (b - a).normalized_or_zero();
    let ax = Vector3::UP.cross(d);
    if ax.length() > 1e-4 {
        o.set_basis(Basis::from_axis_angle(ax.normalized_or_zero(), Vector3::UP.dot(d).clamp(-1.0, 1.0).acos()));
    }
    o
}
/// Смолоскип: руків'я, залізний кошик і живе полум'я.
fn torch() -> Gd<Node3D> {
    let mut n = node3();
    cyl(&mut n, 0.022, 0.017, 0.62, 0.12, &paint(rgb(0.3, 0.19, 0.11)));
    cyl(&mut n, 0.028, 0.026, 0.16, 0.0, &paint(rgb(0.16, 0.1, 0.07)));
    let iron = mat(rgb(0.2, 0.19, 0.19), 0.5, 0.8, 0.0);
    for k in 0..6 {
        let a = TAU * k as f32 / 6.0;
        n.add_child(&rod(v3(a.cos() * 0.024, 0.38, a.sin() * 0.024), v3(a.cos() * 0.06, 0.54, a.sin() * 0.06), 0.006, &iron));
    }
    cyl(&mut n, 0.05, 0.035, 0.12, 0.47, &mat(rgb(0.12, 0.05, 0.02), 0.9, 0.0, 0.0));
    for (s, h, c) in [(0.075, 0.34, rgb(1.0, 0.32, 0.05)), (0.05, 0.25, rgb(1.0, 0.62, 0.15)), (0.027, 0.15, rgb(1.0, 0.92, 0.6))] {
        let mut m = shader("flame");
        m.set_shader_parameter("col", &c.to_variant());
        let mut b = SphereMesh::new_gd();
        b.set_radius(s);
        b.set_height(h);
        b.set_radial_segments(20);
        b.set_rings(14);
        b.set_material(&m);
        let mut o = mi_at(&b, v3(0.0, 0.5 + h * 0.42, 0.0));
        no_shadow(&mut o);
        n.add_child(&o);
    }
    n
}
/// Праща: дві мотузки й шкіряна чашечка з каменем, звисає з кулака.
fn sling() -> Gd<Node3D> {
    let mut n = node3();
    let cord = paint(rgb(0.6, 0.5, 0.34));
    for s in [-1.0f32, 1.0] {
        n.add_child(&rod(v3(0.012 * s, 0.0, 0.0), v3(0.035 * s, 0.4, 0.0), 0.005, &cord));
    }
    let mut p = mi_at(&ball(0.048, &paint(rgb(0.33, 0.2, 0.11))), v3(0.0, 0.42, 0.0));
    p.set_scale(v3(1.0, 0.7, 0.55));
    n.add_child(&p);
    let mut p = mi_at(&ball(0.03, &mat(rgb(0.45, 0.44, 0.42), 0.9, 0.0, 0.0)), v3(0.0, 0.42, 0.018));
    p.set_name("Arrow");
    n.add_child(&p);
    n
}
pub fn hay() -> Gd<Node3D> {
    let mut n = node3();
    let mut st = SurfaceTool::new_gd();
    st.begin(PrimitiveType::TRIANGLES);
    let pr = [(0.95, 0.0), (1.05, 0.45), (0.92, 0.95), (0.55, 1.4), (0.12, 1.68)];
    let mut nz = FastNoiseLite::new_gd();
    nz.set_frequency(0.9);
    let pt = |i: usize, k: i32| {
        let a = TAU * (k % 14) as f32 / 14.0;
        let r = pr[i].0 * (1.0 + nz.get_noise_3d(a.cos() * 2.0, i as f32 * 1.7, a.sin() * 2.0) * 0.28);
        v3(a.cos() * r, pr[i].1, a.sin() * r)
    };
    for i in 0..4 {
        for k in 0..14 {
            for v in [pt(i, k), pt(i + 1, k), pt(i, k + 1), pt(i, k + 1), pt(i + 1, k), pt(i + 1, k + 1)] {
                st.add_vertex(v);
            }
        }
    }
    st.generate_normals();
    let mut m = mat(rgb(0.78, 0.58, 0.24), 1.0, 0.0, 0.0);
    m.set_texture(TextureParam::ALBEDO, &noise_tex(128, 0.09, 5, Some([rgb(0.55, 0.5, 0.42), rgb(1.0, 1.0, 0.95)])));
    m.set_flag(Flags::UV1_USE_TRIPLANAR, true);
    m.set_uv1_scale(v3(1.6, 0.5, 1.6));
    m.set_cull_mode(CullMode::DISABLED);
    st.set_material(&m);
    n.add_child(&mi(&st.commit().unwrap()));
    n
}
/// Камінь мандрів: гранований моноліт із рунами.
pub fn monolith() -> Gd<Node3D> {
    let mut n = node3();
    let g = mat(rgb(0.36, 0.38, 0.42), 0.95, 0.0, 0.0);
    for (b, t, h, y) in [(0.62, 0.5, 0.45, 0.2), (0.42, 0.3, 2.3, 1.4), (0.3, 0.1, 0.25, 2.67)] {
        let mut c = CylinderMesh::new_gd();
        c.set_bottom_radius(b);
        c.set_top_radius(t);
        c.set_height(h);
        c.set_radial_segments(5);
        c.set_rings(1);
        c.set_material(&g);
        n.add_child(&mi_at(&c, v3(0.0, y, 0.0)));
    }
    let rune = mat(rgb(0.35, 0.8, 1.0), 0.4, 0.0, 1.8);
    for i in 0..5 {
        for j in 0..3 {
            let k = (i + j) % 3;
            let mut h = node3();
            h.set_rotation(v3(0.0, TAU * (i as f32 + 0.5) / 5.0, 0.0));
            n.add_child(&h);
            let mut m = mi_at(&boxed(v3([0.18, 0.05, 0.13][k], [0.04, 0.2, 0.04][k], 0.05), &rune), v3(0.0, 0.85 + j as f32 * 0.45, 0.325 - j as f32 * 0.02));
            m.set_rotation(v3(0.0, 0.0, 0.4 * (j as f32 - 1.0)));
            h.add_child(&m);
        }
    }
    n
}
/// Намет у смужку: шатро з невисокими стінками та прапорцем.
pub fn tent(c1: Color, c2: Color, s: f32) -> Gd<Node3D> {
    let mut n = node3();
    let k = 24usize;
    let sg = 3; // на один клин припадає два відрізки кола
    let open = |i: usize| i == 0 || i == k - 1;
    let put = |rows: &[(f32, f32)], v0: f32, vk: f32, uk: f32, tint: &dyn Fn(usize) -> Color, skip: bool, m: &Gd<StandardMaterial3D>, n: &mut Gd<Node3D>| {
        let mut st = SurfaceTool::new_gd();
        st.begin(PrimitiveType::TRIANGLES);
        let mut run = v0;
        for q in rows.windows(2) {
            let (a, b) = (q[0], q[1]);
            let v1 = run + ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt() * vk;
            for i in 0..k {
                if skip && open(i) {
                    continue;
                }
                // тканина трохи провисає між кілочками
                let pt = |r: f32, y: f32, i: usize| {
                    let t = TAU * (i % k) as f32 / k as f32;
                    let r = r * if i % 2 == 1 && r > 0.4 { 0.965 } else { 1.0 };
                    v3(t.sin() * r, y, t.cos() * r)
                };
                let uv = |i: usize, v: f32| v2(i as f32 / k as f32 * uk, v);
                let (p, u) = ([pt(a.0, a.1, i), pt(b.0, b.1, i), pt(a.0, a.1, i + 1), pt(b.0, b.1, i + 1)], [uv(i, run), uv(i, v1), uv(i + 1, run), uv(i + 1, v1)]);
                st.set_color(tint(i));
                for z in [0, 1, 2, 2, 1, 3] {
                    st.set_uv(u[z]);
                    st.add_vertex(p[z]);
                }
            }
            run = v1;
        }
        st.index();
        st.generate_normals();
        st.generate_tangents();
        st.set_material(m);
        n.add_child(&mi(&st.commit().unwrap()));
    };
    let mut m = canvas(Color::WHITE);
    m.set_flag(Flags::ALBEDO_FROM_VERTEX_COLOR, true);
    m.set_flag(Flags::SRGB_VERTEX_COLOR, true);
    let tint = |i: usize| if (i / sg) % 2 == 0 { c1 } else { c2 };
    put(&[(1.72, 1.28), (1.78, 0.6), (1.84, 0.0)], 0.0, 0.42, 4.0, &tint, true, &m, &mut n);
    put(&[(0.0, 2.95), (0.38, 2.5), (0.86, 2.02), (1.42, 1.56), (1.98, 1.3)], 0.0, 0.42, 4.0, &tint, false, &m, &mut n);
    // вишита кайма по краю дашка
    let mut h = canvas(Color::WHITE);
    h.set_texture(TextureParam::ALBEDO, &res::<Texture2D>("res://assets/props/Canvas_Hem.jpg"));
    put(&[(1.99, 1.31), (2.0, 1.03)], 0.0, 1.0 / 0.28, 11.0, &|_| Color::WHITE, false, &h, &mut n);
    // темрява всередині
    let mut d = mat(rgb(0.05, 0.035, 0.03), 1.0, 0.0, 0.0);
    d.set_cull_mode(CullMode::DISABLED);
    put(&[(1.55, 1.3), (1.6, 0.0)], 0.0, 1.0, 1.0, &|_| Color::WHITE, false, &d, &mut n);
    // відгорнуті поли входу
    for x in [-1.0f32, 1.0] {
        let mut q = mi_at(&prism(v3(0.34, 1.25, 0.05), &canvas(c2)), v3(x * 0.47, 0.64, 1.72));
        q.set_rotation(v3(0.0, x * 0.3, 0.0));
        n.add_child(&q);
    }
    let wood = paint(rgb(0.35, 0.22, 0.12));
    cyl(&mut n, 0.03, 0.03, 0.95, 3.3, &wood);
    // кілки й линви тримають дашок
    let rope = paint(rgb(0.62, 0.52, 0.36));
    for i in 0..8 {
        let t = TAU * (i as f32 + 0.5) / 8.0;
        let (a, b) = (v3(t.sin() * 1.98, 1.28, t.cos() * 1.98), v3(t.sin() * 2.75, 0.08, t.cos() * 2.75));
        let mut c = CylinderMesh::new_gd();
        c.set_top_radius(0.012);
        c.set_bottom_radius(0.012);
        c.set_height((a - b).length());
        c.set_radial_segments(4);
        c.set_rings(0);
        c.set_material(&rope);
        let mut o = mi(&c);
        let up = (a - b).normalized();
        let sd = up.cross(v3(t.cos(), 0.0, -t.sin())).normalized();
        o.set_transform(xform(Basis::from_cols(sd.cross(up).normalized() * -1.0, up, sd), (a + b) * 0.5));
        n.add_child(&o);
        let mut p = mi_at(&prism(v3(0.07, 0.32, 0.07), &wood), v3(t.sin() * 2.78, 0.1, t.cos() * 2.78));
        p.set_rotation(v3(0.0, t, 0.0));
        n.add_child(&p);
    }
    let f = cloth(None, v3(0.03, 3.72, 0.0), 0.75, 0.4, 0.2, c1, 0.09);
    n.add_child(&mi(&f));
    n.set_scale(Vector3::ONE * s);
    n
}
/// Матеріал лляного полотна.
pub fn canvas(c: Color) -> Gd<StandardMaterial3D> {
    let mut m = mat(c, 0.92, 0.0, 0.0);
    m.set_texture(TextureParam::ALBEDO, &res::<Texture2D>("res://assets/props/Canvas_BaseColor.jpg"));
    m.set_feature(base_material_3d::Feature::NORMAL_MAPPING, true);
    m.set_texture(TextureParam::NORMAL, &res::<Texture2D>("res://assets/props/Canvas_Normal.jpg"));
    m.set_normal_scale(0.9);
    m.set_texture_filter(base_material_3d::TextureFilter::LINEAR_WITH_MIPMAPS_ANISOTROPIC);
    m.set_cull_mode(CullMode::DISABLED);
    m
}
/// Полотнище, що майорить: `cut` — глибина вирізу хвоста.
pub fn cloth(add: Option<Gd<ArrayMesh>>, at: Vector3, w: f32, h: f32, cut: f32, c: Color, amp: f32) -> Gd<ArrayMesh> {
    let (nx, ny) = (14usize, 4usize);
    let mut st = SurfaceTool::new_gd();
    st.begin(PrimitiveType::TRIANGLES);
    let mut put = |i: usize, j: usize| {
        let (u, v) = (i as f32 / nx as f32, j as f32 / ny as f32);
        // хвіст із вирізом: середина коротша за краї
        let len = w - cut * (1.0 - (v * 2.0 - 1.0).abs()) * u;
        st.set_uv(v2(u, v));
        st.set_normal(v3(0.0, 0.0, 1.0));
        st.add_vertex(at + v3(u * len, -v * h, 0.0));
    };
    for i in 0..nx {
        for j in 0..ny {
            for (a, b) in [(0, 0), (1, 0), (0, 1), (0, 1), (1, 0), (1, 1)] {
                put(i + a, j + b);
            }
        }
    }
    st.index();
    let mut m = shader("flag");
    m.set_shader_parameter("tex", &res::<Texture2D>("res://assets/props/Canvas_BaseColor.jpg").to_variant());
    m.set_shader_parameter("col", &c.to_variant());
    m.set_shader_parameter("amp", &amp.to_variant());
    st.set_material(&m);
    let mut o = match add {
        Some(a) => st.commit_ex().existing(&a).done().unwrap(),
        None => st.commit().unwrap(),
    };
    o.set_custom_aabb(Aabb::new(v3(-0.4, 0.0, -0.6), v3(at.x + w + 0.8, at.y + 0.6, 1.2)));
    o
}
/// Портал: кам'яне кільце з вихором (дитина `Swirl`).
pub fn portal(c: Color, s: f32) -> Gd<Node3D> {
    let mut n = node3();
    let mut t = TorusMesh::new_gd();
    t.set_inner_radius(1.15);
    t.set_outer_radius(1.5);
    t.set_rings(20);
    t.set_ring_segments(6);
    t.set_material(&mat(rgb(0.27, 0.29, 0.34), 0.95, 0.0, 0.0));
    let mut r = mi_at(&t, v3(0.0, 1.45, 0.0));
    r.set_rotation(v3(PI / 2.0, 0.0, 0.0));
    n.add_child(&r);
    let mut q = QuadMesh::new_gd();
    q.set_size(v2(2.4, 2.4));
    let mut m = shader("portal");
    m.set_shader_parameter("col", &c.to_variant());
    q.set_material(&m);
    let mut d = mi_at(&q, v3(0.0, 1.45, 0.0));
    no_shadow(&mut d);
    d.set_name("Swirl");
    n.add_child(&d);
    let mut l = lamp(c, 1.6, 6.0, v3(0.0, 1.5, 0.6));
    l.set_enable_distance_fade(true);
    l.set_distance_fade_begin(40.0);
    n.add_child(&l);
    n.set_scale(Vector3::ONE * s);
    n
}

/// Темна пляма під ногами: видно лише тоді, коли тіні вимкнено.
pub fn spot(n: &mut Gd<Node3D>, r: f32) {
    let mut q = QuadMesh::new_gd();
    q.set_size(v2(r * 2.0, r * 2.0));
    q.set_orientation(plane_mesh::Orientation::Y);
    let m = A.with(|a| a.borrow().mats.get("spot").cloned()).unwrap_or_else(|| {
        let mut m = sprite_mat(Some(&blob()), rgba(0.0, 0.0, 0.0, 0.62), false, base_material_3d::BillboardMode::DISABLED);
        m.set_render_priority(-1);
        let m: Gd<Material> = m.upcast();
        A.with(|a| a.borrow_mut().mats.insert("spot".into(), m.clone()));
        m
    });
    q.set_material(&m);
    let mut i = mi_at(&q, v3(0.0, 0.05, 0.0));
    no_shadow(&mut i);
    i.add_to_group("spots");
    i.set_visible(crate::g::cfg().shade() == 0);
    n.add_child(&i);
}
pub fn spots(on: bool) {
    let mut t = root().get_tree();
    t.set_group("spots", "visible", &on.to_variant());
}
