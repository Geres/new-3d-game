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
    scenes: HashMap<String, Gd<PackedScene>>,
    lib: Option<Gd<AnimationLibrary>>,
    tints: HashMap<(InstanceId, u32, u32, bool), Gd<Material>>,
    ash: HashMap<InstanceId, Gd<Material>>,
    fog: HashMap<InstanceId, Gd<Material>>,
    overs: HashMap<bool, Gd<ShaderMaterial>>,
    parts: HashMap<String, Vec<(Gd<Mesh>, Transform3D)>>,
    mats: HashMap<String, Gd<Material>>,
    blob: Option<Gd<Texture2D>>,
}
thread_local!(static A: RefCell<Cache> = RefCell::new(Cache::default()));

/// Прибирає кеші, щоб рушій закрився чисто.
pub fn drop_cache() {
    A.with(|a| *a.borrow_mut() = Cache::default());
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

fn adopt(sk: &mut Gd<Skeleton3D>, m: &mut Gd<MeshInstance3D>) {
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
        let show = own_body && (d.parts.is_empty() || d.parts.iter().any(|p| nm.contains(p.s()))) && !d.hide.iter().any(|h| nm.contains(h.s()));
        if !show {
            sk.remove_child(&m);
            m.free();
        }
    }
    let head = if body.starts_with("Female") { "Regular_Female_OnlyHead" } else { "Regular_Male_OnlyHead" };
    for e in std::iter::once(head).chain(d.hair.iter().map(|h| h.s())) {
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
    let mut ap = AnimationPlayer::new_alloc();
    ap.set_name("AP");
    root.add_child(&ap);
    ap.add_animation_library("", &lib());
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
    root.set_scale(Vector3::ONE * d.size());
    root
}

/// Одяг із шарів на одному скелеті.
pub fn dressed(layers: &[Wear], hair: &[&str], hair_col: Color, right: Option<Held>) -> Gd<Node3D> {
    let d = Look { body: Some("Female_Ranger".into()), hair: hair.iter().map(|h| Id::new(h)).collect(), hair_col: Some(hair_col), right, ..Look::default() };
    let root = build_human(&d, false);
    let mut sk = root.get_node_as::<Skeleton3D>("Skeleton3D");
    for l in layers {
        let src = inst(&format!("res://assets/chars/{}.gltf", l.outfit));
        for mut m in meshes(&src) {
            let nm = m.get_name().to_string();
            if l.parts.iter().any(|p| nm.contains(p.s())) {
                adopt(&mut sk, &mut m);
                tint(&mut m, l.tint, true, l.metal);
            }
        }
        src.free();
    }
    meshes(&sk).iter_mut().for_each(crate::beast::weather);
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
    let steel = mat(rgb(0.72, 0.74, 0.78), 0.35, 0.8, 0.0);
    let mut a = mi_at(&prism(v3(0.34, 0.3, 0.025), &steel), v3(0.0, 1.16, 0.17));
    a.set_rotation(v3(-PI / 2.0, 0.0, PI / 2.0));
    n.add_child(&a);
    let mut h = mi_at(&prism(v3(0.1, 0.18, 0.025), &steel), v3(0.0, 1.16, -0.1));
    h.set_rotation(v3(PI / 2.0, 0.0, PI / 2.0));
    n.add_child(&h);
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
    let mut o = weapon(&h.model);
    b.add_child(&o);
    o.set_position(h.pos);
    o.set_rotation_degrees(h.rot);
    o.set_scale(Vector3::ONE * h.scale);
}

fn effects(root: &Gd<Node3D>, d: &Look) {
    if d.ash {
        meshes(root).iter_mut().for_each(ashen);
    }
    if d.fog {
        meshes(root).iter_mut().for_each(foggy);
    }
    if d.frost || d.dark {
        meshes(root).iter_mut().for_each(|m| m.set_material_overlay(&over(d.frost)));
    }
}

pub fn tint(m: &mut Gd<MeshInstance3D>, c: Color, cloth: bool, metal: bool) {
    for i in 0..m.get_mesh().unwrap().get_surface_count() {
        let Some(mt) = m.get_active_material(i) else { continue };
        let nm = mt.get_name().to_string();
        if cloth && !["MI_Ranger", "MI_Peasant", "MI_Knight", "MI_Wizard", "MI_Noble"].contains(&nm.as_str()) {
            continue;
        }
        // яскравість буває більшою за 1, тому ключ — біти кольору
        let k = (mt.instance_id(), c.r.to_bits() ^ c.g.to_bits().rotate_left(11), c.b.to_bits(), metal);
        let new = A.with(|a| {
            a.borrow_mut()
                .tints
                .entry(k)
                .or_insert_with(|| {
                    let mut n: Gd<BaseMaterial3D> = mt.duplicate_resource().cast();
                    n.set_albedo(c);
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
                        if name == "ash" {
                            s.set_shader_parameter("base", &b.get_albedo().to_variant());
                            s.set_shader_parameter("nrm", &b.get_texture(TextureParam::NORMAL).to_variant());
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
    let mut a = shape(&Look { beast: Some(m.file), scale: Some(m.scale), tint: m.paint.first().map(|c| rgb(c[0], c[1], c[2])), ..Look::default() });
    a.set_name("A");
    let mut hold = a.get_node_as::<Node3D>("M");
    root.add_child(&a);
    hold.add_child(&h);
    crate::hero::sit(&mut h, m.seat, "RideArms");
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
    // удар вершника: махає він, а кінь лише робить крок
    if n.get_name().to_string().starts_with("Mount")
        && let Some(r) = n.find_child_ex("Rider").owned(false).done()
    {
        let r: Gd<Node3D> = r.cast();
        play(&r, if nm == "Attack" { "RideHit" } else { "RideArms" }, 0.1, 1.0);
    }
    let Some(mut ap) = player_of(n) else { return };
    let mut name = nm.to_owned();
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
pub fn parts_of(key: &str) -> Vec<(Gd<Mesh>, Transform3D)> {
    if let Some(l) = A.with(|a| a.borrow().parts.get(key).cloned()) {
        return l;
    }
    let n = inst(&format!("res://assets/{key}.gltf"));
    let mut l = vec![];
    flat_parts(&n.clone().upcast(), Transform3D::IDENTITY, &mut l);
    n.free();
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
    for (k, mut st) in by {
        st.commit_ex().existing(&am).done();
        let m = A.with(|a| a.borrow().mats[&k].clone());
        let n = am.get_surface_count() - 1;
        am.surface_set_material(n, &m);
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
    let mut st = SurfaceTool::new_gd();
    st.begin(PrimitiveType::TRIANGLES);
    let pts: Vec<Vector3> = (0..13)
        .map(|i| {
            let t = lerp(-1.0, 1.0, i as f32 / 12.0);
            v3(0.0, t * 0.62, 0.16 - 0.2 * t * t + 0.05 * t.abs().powi(6))
        })
        .collect();
    for i in 0..12 {
        for k in 0..6 {
            let (a0, a1) = (TAU * k as f32 / 6.0, TAU * (k + 1) as f32 / 6.0);
            let r0 = 0.02 * (1.15 - (i as f32 - 6.0).abs() / 8.0);
            let r1 = 0.02 * (1.15 - (i as f32 - 5.0).abs() / 8.0);
            let q = [pts[i] + v3(a0.cos(), 0.0, a0.sin()) * r0, pts[i] + v3(a1.cos(), 0.0, a1.sin()) * r0, pts[i + 1] + v3(a1.cos(), 0.0, a1.sin()) * r1, pts[i + 1] + v3(a0.cos(), 0.0, a0.sin()) * r1];
            for j in [0, 2, 1, 0, 3, 2] {
                st.add_vertex(q[j]);
            }
        }
    }
    st.generate_normals();
    st.set_material(&paint(rgb(0.42, 0.25, 0.12)));
    n.add_child(&mi(&st.commit().unwrap()));
    cyl(&mut n, 0.004, 0.004, 1.24, 0.0, &paint(rgb(0.9, 0.88, 0.8))).set_position(v3(0.0, 0.0, 0.01));
    n
}
fn staff() -> Gd<Node3D> {
    let mut n = node3();
    cyl(&mut n, 0.02, 0.026, 1.7, 0.1, &paint(rgb(0.28, 0.18, 0.12)));
    n.add_child(&mi_at(&ball(0.075, &mat(rgb(0.35, 0.8, 1.0), 0.2, 0.0, 2.5)), v3(0.0, 1.02, 0.0)));
    n
}
fn spear() -> Gd<Node3D> {
    let mut n = node3();
    cyl(&mut n, 0.018, 0.018, 2.0, 0.3, &paint(rgb(0.35, 0.22, 0.12)));
    cyl(&mut n, 0.045, 0.0, 0.28, 1.44, &mat(rgb(0.7, 0.72, 0.75), 0.35, 0.8, 0.0));
    cyl(&mut n, 0.03, 0.03, 0.08, 1.28, &mat(rgb(0.45, 0.3, 0.12), 0.5, 0.6, 0.0));
    n
}
fn scythe() -> Gd<Node3D> {
    let mut n = node3();
    cyl(&mut n, 0.018, 0.022, 1.75, 0.25, &paint(rgb(0.42, 0.3, 0.18)));
    let mut st = SurfaceTool::new_gd();
    st.begin(PrimitiveType::TRIANGLES);
    let edge = |i: i32| {
        let t = i as f32 / 8.0;
        let p = v3(0.0, 1.1 - 0.22 * t * t, 0.72 * t);
        [p, p - v3(0.0, 0.085 * (1.0 - t * 0.9), 0.0)]
    };
    for i in 1..9 {
        let (l, c) = (edge(i - 1), edge(i));
        for v in [l[0], c[0], l[1], c[0], c[1], l[1], l[0], l[1], c[0], c[0], l[1], c[1]] {
            st.add_vertex(v);
        }
    }
    st.generate_normals();
    st.set_material(&mat(rgb(0.7, 0.72, 0.74), 0.35, 0.8, 0.0));
    n.add_child(&mi(&st.commit().unwrap()));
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
    let mut st = SurfaceTool::new_gd();
    st.begin(PrimitiveType::TRIANGLES);
    let k = 12;
    for i in 0..k {
        let c = if i == 0 { rgb(0.06, 0.04, 0.03) } else if i % 2 == 1 { c1 } else { c2 };
        let (a, b) = (TAU * (i as f32 - 0.5) / k as f32, TAU * (i as f32 + 0.5) / k as f32);
        let p: Vec<[Vector3; 2]> = [(1.75, 0.0), (1.7, 1.25), (1.95, 1.2), (0.75, 2.1), (0.0, 2.9)].iter().map(|&(r, y)| [v3(a.sin() * r, y, a.cos() * r), v3(b.sin() * r, y, b.cos() * r)]).collect();
        for q in [0, 2, 3] {
            st.set_color(if q == 0 || i != 0 { c } else { c2 });
            for v in [p[q][0], p[q + 1][0], p[q][1], p[q][1], p[q + 1][0], p[q + 1][1]] {
                st.add_vertex(v);
            }
        }
    }
    st.generate_normals();
    let mut m = mat(Color::WHITE, 0.9, 0.0, 0.0);
    m.set_flag(Flags::ALBEDO_FROM_VERTEX_COLOR, true);
    m.set_flag(Flags::SRGB_VERTEX_COLOR, true);
    m.set_cull_mode(CullMode::DISABLED);
    st.set_material(&m);
    n.add_child(&mi(&st.commit().unwrap()));
    cyl(&mut n, 0.03, 0.03, 0.9, 3.2, &paint(rgb(0.35, 0.22, 0.12)));
    let mut f = mi_at(&prism(v3(0.3, 0.6, 0.02), &paint(c1)), v3(0.32, 3.5, 0.0));
    f.set_rotation(v3(0.0, 0.0, -PI / 2.0));
    n.add_child(&f);
    n.set_scale(Vector3::ONE * s);
    n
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
