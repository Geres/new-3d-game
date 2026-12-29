//! Істоти нового вигляду: моделі з текстурами без кісток, що рухаються шейдером, та моделі з кістками.
//! Тут же хутро, кора й «постави», з яких складаються власні рухи.
use crate::art::{find, inst, meshes};
use crate::db::Look;
use crate::util::*;
use godot::classes::animation::{InterpolationType, LoopMode, TrackType};
use godot::classes::base_material_3d::TextureParam;
use godot::classes::mesh::{ArrayFormat, ArrayType, PrimitiveType};
use godot::classes::*;
use godot::prelude::*;
use std::cell::RefCell;
use std::collections::HashMap;

struct Kind {
    /// Де починається крило (частка половини ширини) і висота плеча; 0 — без крил.
    wing: f32,
    hinge: f32,
    hip: f32,
    neck: f32,
    legs: f32,
    sat: f32,
    bones: bool,
    /// Виліплена істота: колір у вершинах, лежить у теці races.
    clay: bool,
    /// Як ступають ноги: 0 навхрест, 1 дві ноги, 2 багато ніг довкола тіла.
    gait: i32,
    /// Хвиля вздовж тіла (змій) і свердло, що крутиться.
    snake: f32,
    drill: f32,
}
fn kind(n: &str) -> Kind {
    let k = |wing, hinge, hip, neck, legs, sat| Kind { wing, hinge, hip, neck, legs, sat, bones: false, clay: n.starts_with("b_"), gait: 0, snake: 0.0, drill: 0.0 };
    match n {
        "dragon" => k(0.3, 0.62, 0.36, 0.68, 1.0, 0.72),
        "crystal_dragon" => k(0.3, 0.6, 0.34, 0.66, 1.0, 0.7),
        "wyvern" => k(0.22, 0.6, 0.3, 0.7, 0.7, 0.75),
        "griffin" => k(0.34, 0.62, 0.36, 0.66, 1.0, 0.62),
        "phoenix" => k(0.3, 0.55, 0.26, 0.7, 0.6, 0.85),
        "hydra" => k(0.0, 0.0, 0.34, 0.6, 1.0, 0.75),
        "mammoth" => k(0.0, 0.0, 0.42, 0.72, 0.8, 0.45),
        "sabertooth_tiger" => k(0.0, 0.0, 0.46, 0.72, 1.0, 0.6),
        "spirit_stag" => k(0.0, 0.0, 0.42, 0.7, 1.0, 0.62),
        "horror_monster" => k(0.0, 0.0, 0.46, 2.0, 1.0, 0.7),
        "unicorn" => k(0.0, 0.0, 0.42, 0.72, 1.0, 1.0),
        "chinese_dragon" => Kind { snake: 1.0, ..k(0.0, 0.0, 0.2, 0.78, 0.5, 0.85) },
        "b_spider" | "b_spider_young" | "b_drider" | "b_spider_queen" => Kind { gait: 2, ..k(0.0, 0.0, 0.3, 2.0, 1.0, 1.0) },
        "b_beetle" => Kind { gait: 2, ..k(0.0, 0.0, 0.3, 0.8, 1.0, 1.0) },
        "b_ram" => k(0.0, 0.0, 0.42, 0.68, 1.0, 1.0),
        "b_wolf" => k(0.0, 0.0, 0.42, 0.68, 1.0, 1.0),
        "b_rat" => k(0.0, 0.0, 0.42, 0.74, 1.0, 1.0),
        "b_lion" => k(0.34, 0.62, 0.34, 0.66, 1.0, 1.0),
        "b_elephant" => k(0.0, 0.0, 0.3, 0.68, 0.8, 1.0),
        "b_bone_horse" => k(0.0, 0.0, 0.42, 0.66, 1.0, 1.0),
        "b_owl" => k(0.14, 0.56, 0.0, 2.0, 0.0, 1.0),
        "b_bone_dragon" => k(0.22, 0.5, 0.3, 0.72, 1.0, 1.0),
        "b_mole" => Kind { drill: 0.66, ..k(0.0, 0.0, 0.0, 2.0, 0.0, 1.0) },
        "b_fort" => k(0.0, 0.0, 0.26, 2.0, 1.0, 1.0),
        "b_hut" => Kind { gait: 1, ..k(0.0, 0.0, 0.3, 2.0, 1.0, 1.0) },
        "b_throne" => k(0.0, 0.0, 0.27, 2.0, 1.0, 1.0),
        "stone_golem" | "werewolf" | "yeti" => Kind { bones: true, ..k(0.0, 0.0, 0.0, 0.0, 0.0, 0.8) },
        n => panic!("немає істоти {n}"),
    }
}

#[derive(Default)]
struct Cache {
    mats: HashMap<String, Gd<ShaderMaterial>>,
    libs: HashMap<String, Gd<AnimationLibrary>>,
    soft: HashMap<(InstanceId, bool), Gd<ArrayMesh>>,
    tints: HashMap<(InstanceId, [u32; 3]), Gd<Material>>,
}
thread_local!(static C: RefCell<Cache> = RefCell::new(Cache::default()));
pub fn drop_all() {
    C.with(|c| *c.borrow_mut() = Cache::default());
    DIRT.with(|d| d.borrow_mut().clear());
}

pub fn build(d: &Look) -> Gd<Node3D> {
    let n = d.beast.unwrap();
    let k = kind(&n);
    let mut root = if k.bones { boned(&n, d) } else { plain(&n, &k, d) };
    if d.lift > 0.0
        && let Some(mut m) = root.get_node_or_null("M").and_then(|m| m.try_cast::<Node3D>().ok())
    {
        let p = m.get_position();
        m.set_position(p + v3(0.0, d.lift, 0.0));
    }
    if let Some(mut m) = root.get_node_or_null("M").and_then(|m| m.try_cast::<Node3D>().ok()) {
        d.trim.iter().for_each(|t| gear(&mut m, t, d.size()));
    }
    root.set_name("Beast");
    root
}
/// Оздоба звіра: `+назва|x,y,z|градуси|розмір|r,g,b,світло|мах` або `~хмарка|x,y,z|розмір`; місця в частках зросту від землі під серединою тіла.
fn gear(m: &mut Gd<Node3D>, t: &str, h: f32) {
    let v = |s: Option<&str>| -> Vec<f32> { s.unwrap_or("").split(',').filter_map(|x| x.trim().parse().ok()).collect() };
    let mut p = t[1..].split('|');
    let name = p.next().unwrap_or("");
    let at = v(p.next());
    let at = if at.len() == 3 { v3(at[0], at[1], at[2]) * h } else { Vector3::ZERO };
    let mut n = if t.starts_with('~') {
        crate::folk::cloud(name, v(p.next()).first().copied().unwrap_or(1.0) * h)
    } else {
        let r = v(p.next());
        let k = v(p.next()).first().copied().unwrap_or(1.0);
        let c = v(p.next());
        let mut n = crate::folk::piece(name, if c.len() >= 3 { rgb(c[0], c[1], c[2]) } else { Color::WHITE }, c.get(3).copied().unwrap_or(1.0), v(p.next()).first().copied().unwrap_or(0.0), 0.0);
        if r.len() == 3 {
            n.set_rotation_degrees(v3(r[0], r[1], r[2]));
        }
        n.set_scale(Vector3::ONE * k * h);
        n
    };
    n.set_position(at);
    m.add_child(&n);
}
fn mode(d: &Look) -> i32 {
    if d.ash { 1 } else if d.stone { 2 } else if d.bone { 3 } else if d.frost { 4 } else if d.dark { 5 } else if d.storm { 6 } else { 0 }
}

// ---------- без кісток ----------
fn plain(n: &str, k: &Kind, d: &Look) -> Gd<Node3D> {
    let src = inst(&format!("res://assets/{}/{n}.glb", if k.clay { "races" } else { "beasts" }));
    let part = meshes(&src).remove(0);
    let mesh = part.get_mesh().unwrap();
    let b = mesh.get_aabb();
    let key = format!("{n}{}{:?}", mode(d), d.tint);
    let m = C.with(|c| c.borrow().mats.get(&key).cloned()).unwrap_or_else(|| {
        let mut m = shader("beast");
        if !k.clay {
            let std: Gd<BaseMaterial3D> = part.get_active_material(0).unwrap().cast();
            m.set_shader_parameter("tex", &std.get_texture(TextureParam::ALBEDO).to_variant());
            m.set_shader_parameter("nrm", &std.get_texture(TextureParam::NORMAL).to_variant());
            m.set_shader_parameter("orm", &std.get_texture(TextureParam::ROUGHNESS).to_variant());
        }
        m.set_shader_parameter("clay", &k.clay.to_variant());
        m.set_shader_parameter("gait", &k.gait.to_variant());
        m.set_shader_parameter("snake", &k.snake.to_variant());
        m.set_shader_parameter("drill", &k.drill.to_variant());
        m.set_shader_parameter("lo", &b.position.to_variant());
        m.set_shader_parameter("size", &b.size.to_variant());
        for (q, v) in [("wing", k.wing), ("hinge", k.hinge), ("hip", k.hip), ("neck", k.neck), ("legs", k.legs), ("sat", k.sat)] {
            m.set_shader_parameter(q, &v.to_variant());
        }
        // прозорість відтінку в таблиці означає насиченість: 1 — власні кольори моделі
        if let Some(t) = d.tint.filter(|t| t.a < 1.0) {
            m.set_shader_parameter("sat", &t.a.to_variant());
        }
        m.set_shader_parameter("mode", &mode(d).to_variant());
        m.set_shader_parameter("tint", &d.tint.unwrap_or(Color::WHITE).to_variant());
        C.with(|c| c.borrow_mut().mats.insert(key.clone(), m.clone()));
        m
    });
    src.free();
    let mut root = node3();
    let mut hold = node3();
    hold.set_name("M");
    root.add_child(&hold);
    let mut s = MeshInstance3D::new_alloc();
    s.set_name("S");
    s.set_mesh(&mesh);
    s.set_material_override(&m);
    // висота моделі дорівнює заданій у таблиці, ноги на землі
    let sc = d.size() / b.size.y;
    s.set_scale(Vector3::ONE * sc);
    s.set_position(v3(-(b.position.x + b.size.x * 0.5) * sc, -b.position.y * sc, -(b.position.z + b.size.z * 0.5) * sc));
    s.set_custom_aabb(b.grow(b.size.length() * 0.35));
    hold.add_child(&s);
    let mut ap = AnimationPlayer::new_alloc();
    ap.set_name("AP");
    root.add_child(&ap);
    ap.add_animation_library("", &moves(d.size(), k.wing > 0.0, d.lift));
    root
}
struct Track<'a>(&'a str, Vec<(f32, f32)>);
/// Рухи для моделей без кісток: доріжки ведуть до величин шейдера та місця моделі.
fn moves(h: f32, wings: bool, lift: f32) -> Gd<AnimationLibrary> {
    let key = format!("m{h:.2}{wings}{lift:.2}");
    if let Some(l) = C.with(|c| c.borrow().libs.get(&key).cloned()) {
        return l;
    }
    let mut lib = AnimationLibrary::new_gd();
    let fly = lift > 0.0;
    let mut add = |name: &str, len: f32, looped: bool, l: Vec<Track>| {
        let mut a = Animation::new_gd();
        a.set_length(len);
        a.set_loop_mode(if looped { LoopMode::LINEAR } else { LoopMode::NONE });
        for t in l {
            let (path, base) = match t.0 {
                "x" => ("M:rotation:x", 0.0),
                "z" => ("M:rotation:z", 0.0),
                "y" => ("M:position:y", lift),
                "fwd" => ("M:position:z", 0.0),
                q => (&*format!("M/S:instance_shader_parameters/{q}"), 0.0),
            };
            let i = a.add_track(TrackType::VALUE);
            a.track_set_path(i, path);
            a.track_set_interpolation_type(i, if t.0 == "phase" { InterpolationType::LINEAR } else { InterpolationType::CUBIC });
            for (at, v) in t.1 {
                a.track_insert_key(i, at as f64, &(v + base).to_variant());
            }
        }
        let _ = lib.add_animation(name, &a);
    };
    let t = |n, l: &[(f32, f32)]| Track(n, l.to_vec());
    // крила в повітрі б'ють увесь час, на землі ледь ворушаться
    let beat = |len: f32, k: f32| if wings { vec![Track("flap", vec![(0.0, 0.45 * k), (len * 0.45, -0.75 * k), (len, 0.45 * k)])] } else { vec![] };
    let shut = |on: f32| if wings { vec![Track("fold", vec![(0.0, on)])] } else { vec![] };
    let still = || vec![t("stride", &[(0.0, 0.0)]), t("x", &[(0.0, 0.0)]), t("z", &[(0.0, 0.0)]), t("fwd", &[(0.0, 0.0)])];
    let mut idle = still();
    idle.push(t("nod", &[(0.0, -0.04), (1.6, 0.1), (3.2, -0.04)]));
    if fly {
        idle.push(Track("y", vec![(0.0, 0.0), (0.4, 0.1 * h), (0.8, 0.0), (1.2, 0.1 * h), (1.6, 0.0), (2.0, 0.1 * h), (2.4, 0.0), (2.8, 0.1 * h), (3.2, 0.0)]));
        if wings {
            idle.push(Track("flap", (0..=8).map(|i| (i as f32 * 0.4, if i % 2 == 0 { 0.5 } else { -0.7 })).collect()));
        }
    } else {
        idle.push(t("y", &[(0.0, 0.0)]));
        if wings {
            idle.push(t("flap", &[(0.0, 0.0), (1.6, 0.12), (3.2, 0.0)]));
        }
    }
    // на землі крила складені, у повітрі розкриті
    idle.extend(shut(if fly { 0.0 } else { 1.0 }));
    add("Idle", 3.2, true, idle);
    // крилаті долають шлях у повітрі
    let air = wings || fly;
    let up = if wings && !fly { 0.3 * h } else { 0.0 };
    let mut walk = vec![t("phase", &[(0.0, 0.0), (0.9, TAU)]), t("stride", &[(0.0, if air { 0.25 } else { 1.0 })]), t("nod", &[(0.0, 0.0), (0.225, 0.06), (0.45, 0.0), (0.675, 0.06), (0.9, 0.0)]), Track("y", vec![(0.0, up), (0.225, up + 0.025 * h), (0.45, up), (0.675, up + 0.025 * h), (0.9, up)]), t("x", &[(0.0, if air { 0.14 } else { 0.0 })]), t("z", &[(0.0, -0.02), (0.45, 0.02), (0.9, -0.02)]), t("fwd", &[(0.0, 0.0)])];
    walk.extend(beat(0.9, 1.2));
    walk.extend(shut(0.0));
    add("Walk", 0.9, true, walk);
    let mut hit = vec![t("stride", &[(0.0, 0.0)]), t("z", &[(0.0, 0.0)]), t("x", &[(0.0, 0.0), (0.25, -0.3), (0.45, 0.28), (0.65, 0.2), (1.0, 0.0)]), Track("y", vec![(0.0, 0.0), (0.25, 0.08 * h), (0.45, 0.0), (1.0, 0.0)]), Track("fwd", vec![(0.0, 0.0), (0.25, -0.12 * h), (0.45, 0.3 * h), (0.65, 0.22 * h), (1.0, 0.0)]), t("nod", &[(0.0, 0.0), (0.25, -0.45), (0.45, 0.55), (0.65, 0.4), (1.0, 0.0)])];
    if wings {
        hit.push(t("flap", &[(0.0, 0.0), (0.25, 0.8), (0.45, -0.6), (1.0, 0.0)]));
        hit.push(t("fold", &[(0.0, 1.0), (0.25, 0.0), (0.7, 0.0), (1.0, 1.0)]));
    }
    add("Attack", 1.0, false, hit);
    add("HitReact", 0.55, false, shut(if fly { 0.0 } else { 1.0 }).into_iter().chain(vec![t("x", &[(0.0, 0.0), (0.12, -0.16), (0.55, 0.0)]), t("z", &[(0.0, 0.0), (0.12, 0.1), (0.55, 0.0)]), t("nod", &[(0.0, 0.0), (0.12, -0.35), (0.55, 0.0)])]).collect());
    let mut die = vec![t("stride", &[(0.0, 0.0)]), t("nod", &[(0.0, 0.0), (0.7, 0.6)]), t("z", &[(0.0, 0.0), (0.35, 0.2), (0.9, 1.45), (1.2, 1.4)]), Track("y", vec![(0.0, 0.0), (0.9, -lift + 0.1 * h), (1.2, -lift + 0.08 * h)])];
    if wings {
        die.push(t("flap", &[(0.0, 0.0), (0.4, 0.9), (1.0, -0.4)]));
    }
    add("Death", 1.4, false, die);
    C.with(|c| c.borrow_mut().libs.insert(key, lib.clone()));
    lib
}

// ---------- постави ----------
/// Напрям кістки до її дитини у світі моделі.
pub type Aim<'a> = (&'a str, &'a str, Vector3);
/// Повороти кісток, за яких вони дивляться в задані боки; решта лишається, як у спокої.
pub fn pose(sk: &Gd<Skeleton3D>, aims: &[Aim], lean: &[(&str, Vector3, f32)]) -> Vec<(i32, Quaternion)> {
    let n = sk.get_bone_count();
    let mut g: Vec<Basis> = Vec::with_capacity(n as usize);
    let mut out = vec![];
    for i in 0..n {
        let p = sk.get_bone_parent(i);
        let up = if p < 0 { Basis::IDENTITY } else { g[p as usize] };
        let rest = sk.get_bone_rest(i).basis.orthonormalized();
        let mut b = up * rest;
        let nm = sk.get_bone_name(i).to_string();
        let mut set = false;
        for (q, axis, a) in lean {
            if *q == nm {
                b = Basis::from_axis_angle(*axis, *a) * b;
                set = true;
            }
        }
        if let Some((_, c, dir)) = aims.iter().find(|a| a.0 == nm) {
            let from = (b * sk.get_bone_rest(sk.find_bone(*c)).origin).normalized_or_zero();
            let to = dir.normalized_or_zero();
            let ax = from.cross(to);
            if ax.length() > 1e-4 {
                b = Basis::from_axis_angle(ax.normalized_or_zero(), from.dot(to).clamp(-1.0, 1.0).acos()) * b;
            }
            set = true;
        }
        g.push(b);
        if set {
            out.push((i, (up.inverse() * b).orthonormalized().get_quaternion()));
        }
    }
    out
}
/// Рух із кількох постав: час і постава. Усі постави мають торкатися тих самих кісток.
pub fn motion(sk: &Gd<Skeleton3D>, path: &str, len: f32, looped: bool, keys: &[(f32, Vec<(i32, Quaternion)>)]) -> Gd<Animation> {
    let mut a = Animation::new_gd();
    a.set_length(len);
    a.set_loop_mode(if looped { LoopMode::LINEAR } else { LoopMode::NONE });
    let mut bones: Vec<i32> = keys.iter().flat_map(|k| k.1.iter().map(|q| q.0)).collect();
    bones.sort();
    bones.dedup();
    for b in bones {
        let t = a.add_track(TrackType::ROTATION_3D);
        a.track_set_path(t, &format!("{path}:{}", sk.get_bone_name(b)));
        for (at, l) in keys {
            let q = l.iter().find(|q| q.0 == b).map_or_else(|| sk.get_bone_rest(b).basis.orthonormalized().get_quaternion(), |q| q.1);
            a.rotation_track_insert_key(t, *at as f64, q);
        }
    }
    a
}

// ---------- з кістками ----------
fn boned(n: &str, d: &Look) -> Gd<Node3D> {
    let mut root = node3();
    let mut s = inst(&format!("res://assets/beasts/{n}.glb"));
    s.set_name("M");
    root.add_child(&s);
    let sk: Gd<Skeleton3D> = find(&s.clone().upcast()).unwrap();
    let mut ap: Gd<AnimationPlayer> = find(&s.clone().upcast()).unwrap();
    let key = format!("b{n}");
    if C.with(|c| !c.borrow().libs.contains_key(&key)) {
        let home = ap.get_node_or_null(&ap.get_root_node()).unwrap();
        let path = home.get_path_to(&sk).to_string();
        let mut lib = ap.get_animation_library("").unwrap();
        for w in ["walk", "run"] {
            if let Some(mut a) = lib.get_animation(w) {
                a.set_loop_mode(LoopMode::LINEAR);
            }
        }
        let wide = if n == "stone_golem" { 0.55 } else { 0.35 };
        // руки: куди дивиться плече й куди передпліччя; права за замовчуванням дзеркальна
        let arms = |a: Vector3, f: Vector3, a2: Vector3, f2: Vector3| -> Vec<Aim> { vec![("LeftArm", "LeftForeArm", a), ("LeftForeArm", "LeftHand", f), ("RightArm", "RightForeArm", v3(-a2.x, a2.y, a2.z)), ("RightForeArm", "RightHand", v3(-f2.x, f2.y, f2.z))] };
        let p = |lean: f32, turn: f32, l: Vec<Aim>| pose(&sk, &l, &[("Spine02", Vector3::RIGHT, lean), ("Spine01", Vector3::UP, turn), ("neck", Vector3::RIGHT, -lean * 0.7)]);
        let (dn, fw) = (v3(wide, -1.0, 0.05), v3(wide * 0.4, -1.0, 0.45));
        let rest = p(0.12, 0.0, arms(dn, fw, dn, fw));
        let deep = p(0.17, 0.02, arms(dn + v3(0.07, 0.0, 0.05), fw, dn + v3(0.07, 0.0, 0.05), fw));
        let up = v3(0.5, 0.9, -0.1);
        let raise = p(-0.22, 0.0, arms(up, v3(0.1, 1.0, 0.1), up, v3(0.1, 1.0, 0.1)));
        let slam = p(0.55, 0.0, arms(v3(0.2, -0.5, 1.0), v3(0.05, -0.8, 1.0), v3(0.2, -0.5, 1.0), v3(0.05, -0.8, 1.0)));
        let claw = p(0.05, 0.5, arms(dn, fw, v3(1.0, 0.35, -0.3), v3(0.7, 0.8, 0.2)));
        let slash = p(0.32, -0.5, arms(dn, fw, v3(-0.1, -0.15, 1.0), v3(-0.6, -0.4, 0.8)));
        let hurt = p(-0.25, 0.15, arms(v3(0.9, -0.4, 0.4), v3(0.2, 0.2, 1.0), v3(0.9, -0.4, 0.4), v3(0.2, 0.2, 1.0)));
        let mut add = |name: &str, len: f32, lp: bool, k: &[(f32, Vec<(i32, Quaternion)>)]| {
            let _ = lib.add_animation(name, &motion(&sk, &path, len, lp, k));
        };
        add("Idle", 3.4, true, &[(0.0, rest.clone()), (1.7, deep), (3.4, rest.clone())]);
        if n == "werewolf" {
            add("Attack", 1.0, false, &[(0.0, rest.clone()), (0.3, claw), (0.46, slash.clone()), (0.62, slash), (1.0, rest.clone())]);
        } else {
            add("Attack", 1.0, false, &[(0.0, rest.clone()), (0.32, raise), (0.48, slam.clone()), (0.65, slam), (1.0, rest.clone())]);
        }
        add("HitReact", 0.6, false, &[(0.0, rest.clone()), (0.14, hurt.clone()), (0.6, rest)]);
        add("Death", 1.0, false, &[(0.0, hurt.clone()), (1.0, hurt)]);
        // коротша назва для ходи, спільна з рештою істот
        if let Some(a) = lib.get_animation(if n == "werewolf" { "run" } else { "walk" }) {
            let _ = lib.add_animation("Walk", &a);
        }
        C.with(|c| c.borrow_mut().libs.insert(key, lib));
    }
    let k = d.size();
    s.set_scale(Vector3::ONE * k);
    for mut m in meshes(&s) {
        for i in 0..m.get_mesh().unwrap().get_surface_count() {
            if let Some(mt) = m.get_active_material(i) {
                let new = shade(&mt.cast(), d);
                m.set_surface_override_material(i, &new);
            }
        }
    }
    ap.set_name("AP");
    root
}
/// Матеріал моделі з кістками: приглушені кольори, без блиску.
fn shade(m: &Gd<BaseMaterial3D>, d: &Look) -> Gd<Material> {
    let c = d.tint.unwrap_or(rgb(0.85, 0.85, 0.85));
    let key = (m.instance_id(), [c.r, c.g, c.b].map(f32::to_bits));
    C.with(|x| {
        x.borrow_mut()
            .tints
            .entry(key)
            .or_insert_with(|| {
                let mut n: Gd<BaseMaterial3D> = m.duplicate_resource().cast();
                n.set_albedo(c);
                n.set_metallic(0.0);
                n.set_specular(0.25);
                n.set_roughness(1.0);
                n.upcast()
            })
            .clone()
    })
}

// ---------- хутро й кора ----------
/// Та сама сітка зі згладженими нормалями й місцем точки у спокої (воно потрібне візерунку).
pub fn soft(mesh: &Gd<Mesh>, smooth: bool) -> Gd<ArrayMesh> {
    let key = (mesh.instance_id(), smooth);
    if let Some(m) = C.with(|c| c.borrow().soft.get(&key).cloned()) {
        return m;
    }
    let mut out = ArrayMesh::new_gd();
    let h = mesh.get_aabb().size.y.max(0.001);
    let key3 = |p: Vector3| ((p.x / h * 2000.0).round() as i32, (p.y / h * 2000.0).round() as i32, (p.z / h * 2000.0).round() as i32);
    let mut sum: HashMap<(i32, i32, i32), Vector3> = HashMap::new();
    let all: Vec<VarArray> = (0..mesh.get_surface_count()).map(|i| mesh.surface_get_arrays(i)).collect();
    let vert = |a: &VarArray| a.at(ArrayType::VERTEX.ord() as usize).to::<PackedVector3Array>();
    let norm = |a: &VarArray| a.at(ArrayType::NORMAL.ord() as usize).to::<PackedVector3Array>();
    for a in &all {
        for (p, n) in vert(a).as_slice().iter().zip(norm(a).as_slice()) {
            *sum.entry(key3(*p)).or_insert(Vector3::ZERO) += *n;
        }
    }
    for (i, a) in all.iter().enumerate() {
        let mut b = a.duplicate_shallow();
        let v = vert(a);
        if smooth {
            let n: PackedVector3Array = v.as_slice().iter().map(|p| sum[&key3(*p)].normalized_or_zero()).collect();
            b.set(ArrayType::NORMAL.ord() as usize, &n.to_variant());
        }
        let c: PackedFloat32Array = v.as_slice().iter().flat_map(|p| [p.x / h, p.y / h, p.z / h]).collect();
        b.set(ArrayType::CUSTOM0.ord() as usize, &c.to_variant());
        b.set(ArrayType::TANGENT.ord() as usize, &Variant::nil());
        let fmt = ArrayFormat::from_ord(6u64 << 13);
        out.add_surface_from_arrays_ex(PrimitiveType::TRIANGLES, &b).flags(fmt).done();
        if let Some(m) = mesh.surface_get_material(i as i32) {
            out.surface_set_material(i as i32, &m);
        }
    }
    C.with(|c| c.borrow_mut().soft.insert(key, out.clone()));
    out
}
/// Вкриває модель хутром; `long` — довжина волосу відносно висоти.
pub fn furry(m: &mut Gd<MeshInstance3D>, long: f32, dye: Color, bare: &[&str]) {
    // модель із власною текстурою хутром не вкриваємо, лише притемнюємо
    if let Some(t) = m.get_active_material(0).and_then(|x| x.try_cast::<BaseMaterial3D>().ok()).filter(|x| x.get_texture(TextureParam::ALBEDO).is_some()) {
        let mut n: Gd<BaseMaterial3D> = t.duplicate_resource().cast();
        n.set_albedo(dye);
        n.set_roughness(0.5);
        m.set_surface_override_material(0, &n);
        weather(m);
        return;
    }
    let Some(mesh) = m.get_mesh() else { return };
    let n = mesh.get_surface_count();
    let cols: Vec<(String, Color)> = (0..n)
        .map(|i| {
            let mt = m.get_active_material(i).and_then(|x| x.try_cast::<BaseMaterial3D>().ok());
            let nm = mesh.surface_get_material(i).map_or(String::new(), |x| x.get_name().to_string());
            (nm, mt.map_or(Color::WHITE, |x| x.get_albedo()) * dye)
        })
        .collect();
    let fine = cols.iter().any(|q| q.0.contains("Whisker"));
    let h = mesh.get_aabb().size.y;
    m.set_mesh(&soft(&mesh, true));
    for (i, (nm, c)) in cols.into_iter().enumerate() {
        if bare.iter().any(|b| nm.contains(b)) {
            m.set_surface_override_material(i as i32, &mat(c.darkened(0.1), 0.4, 0.0, 0.0));
            continue;
        }
        let key = format!("fur{:?}{long}{h}", c);
        let first = C.with(|x| x.borrow().mats.get(&key).cloned()).unwrap_or_else(|| {
            const SHELLS: i32 = 6;
            let mut next: Option<Gd<ShaderMaterial>> = None;
            for s in (0..=SHELLS).rev() {
                let mut q = shader("fur");
                q.set_shader_parameter("col", &c.to_variant());
                q.set_shader_parameter("shell", &(s as f32 / SHELLS as f32).to_variant());
                // кіт має дрібніше хутро: інакше пасма більші за мордочку
                q.set_shader_parameter("dens", &(if fine { 300.0f32 } else { 120.0 }).to_variant());
                q.set_shader_parameter("len", &(long * h).to_variant());
                if let Some(x) = &next {
                    q.set_next_pass(x);
                }
                next = Some(q);
            }
            let f = next.unwrap();
            C.with(|x| x.borrow_mut().mats.insert(key.clone(), f.clone()));
            f
        });
        m.set_surface_override_material(i as i32, &first);
    }
}
/// Кора на моделі: `ember` — вуглина з жаром у тріщинах.
pub fn barky(m: &mut Gd<MeshInstance3D>, tint: Color, mossy: f32, ember: f32) {
    let Some(mesh) = m.get_mesh() else { return };
    m.set_mesh(&soft(&mesh, false));
    let key = format!("bark{tint:?}{mossy}{ember}");
    let q = C.with(|x| x.borrow().mats.get(&key).cloned()).unwrap_or_else(|| {
        let mut q = shader("bark");
        q.set_shader_parameter("tex", &res::<Texture2D>("res://assets/nature/Bark_TwistedTree.jpg").to_variant());
        q.set_shader_parameter("nrm", &res::<Texture2D>("res://assets/nature/Bark_TwistedTree_Normal.jpg").to_variant());
        q.set_shader_parameter("tint", &tint.to_variant());
        q.set_shader_parameter("mossy", &mossy.to_variant());
        q.set_shader_parameter("ember", &ember.to_variant());
        q.set_shader_parameter("k", &3.0f32.to_variant());
        C.with(|x| x.borrow_mut().mats.insert(key.clone(), q.clone()));
        q
    });
    for i in 0..mesh.get_surface_count() {
        m.set_surface_override_material(i, &q);
    }
}

/// Бруд і потертість на одязі: темні плями множаться на текстуру.
pub fn weather(m: &mut Gd<MeshInstance3D>) {
    for i in 0..m.get_mesh().unwrap().get_surface_count() {
        let Some(mt) = m.get_active_material(i).and_then(|x| x.try_cast::<BaseMaterial3D>().ok()) else { continue };
        let nm = mt.get_name().to_string();
        let cloth = ["MI_Ranger", "MI_Peasant", "MI_Knight", "MI_Wizard", "MI_Noble"].contains(&nm.as_str());
        let new = C.with(|x| {
            x.borrow_mut()
                .tints
                .entry((mt.instance_id(), [u32::MAX; 3]))
                .or_insert_with(|| {
                    let mut n: Gd<BaseMaterial3D> = mt.duplicate_resource().cast();
                    let c = n.get_albedo();
                    n.set_albedo(if cloth { c * 1.12 } else { c });
                    n.set_specular(if cloth { 0.3 } else { 0.4 });
                    n.set_feature(base_material_3d::Feature::DETAIL, true);
                    n.set_detail_blend_mode(base_material_3d::BlendMode::MUL);
                    n.set_texture(TextureParam::DETAIL_ALBEDO, &dirt(cloth));
                    n.upcast()
                })
                .clone()
        });
        m.set_surface_override_material(i, &new);
    }
}
thread_local!(static DIRT: RefCell<Vec<(bool, Gd<Texture2D>)>> = const { RefCell::new(vec![]) });
fn dirt(cloth: bool) -> Gd<Texture2D> {
    if let Some(t) = DIRT.with(|d| d.borrow().iter().find(|q| q.0 == cloth).map(|q| q.1.clone())) {
        return t;
    }
    let mut f = FastNoiseLite::new_gd();
    f.set_seed(if cloth { 5 } else { 9 });
    f.set_frequency(if cloth { 0.02 } else { 0.03 });
    f.set_fractal_octaves(5);
    let mut i = f.get_seamless_image(256, 256).unwrap();
    i.convert(image::Format::RGB8);
    let mut d = i.get_data();
    let low = if cloth { 0.74 } else { 0.78 };
    for p in d.as_mut_slice().chunks_mut(3) {
        let k = ((p[0] as f32 / 255.0 - 0.25) / 0.4).clamp(0.0, 1.0);
        for (x, w) in p.iter_mut().zip([1.0f32, 0.96, 0.9]) {
            *x = ((low + (1.0 - low) * k) * lerp(w, 1.0, k) * 255.0) as u8;
        }
    }
    let mut j = Image::create_from_data(256, 256, false, image::Format::RGB8, &d).unwrap();
    j.generate_mipmaps();
    let t: Gd<Texture2D> = ImageTexture::create_from_image(&j).unwrap().upcast();
    DIRT.with(|d| d.borrow_mut().push((cloth, t.clone())));
    t
}
/// Живе дерево з лісового велетня: кора, гілля з плечей і спини, листя, мох або жар.
pub fn grow(s: &Gd<Node3D>, kind: &str) {
    let mut sk: Gd<Skeleton3D> = find(&s.clone().upcast()).unwrap();
    for mut m in meshes(s) {
        // старий кущ на голові прибираємо, лишаємо тільки тіло
        if m.get_name().to_string().contains("Tree") || m.get_mesh().is_none_or(|x| x.generate_triangle_mesh().is_none_or(|t| t.get_faces().len() < 9000)) {
            m.set_visible(false);
            continue;
        }
        match kind {
            "oak" => barky(&mut m, rgb(1.3, 1.05, 0.82), 0.9, 0.0),
            "birch" => barky(&mut m, rgb(2.3, 2.25, 2.05), 0.35, 0.0),
            "shroom" => barky(&mut m, rgb(1.45, 1.3, 1.15), 0.45, 0.0),
            "swamp" => barky(&mut m, rgb(0.62, 0.6, 0.48), 1.0, 0.0),
            "ember" => barky(&mut m, rgb(0.3, 0.26, 0.24), 0.0, 1.0),
            _ => barky(&mut m, rgb(0.75, 0.68, 0.6), 0.35, 0.0),
        }
    }
    if kind == "rock" {
        return;
    }
    let mut put = |bone: &str, what: &str, at: Vector3, tilt: Vector3, size: f32| {
        let i = sk.find_bone(bone);
        let mut a = BoneAttachment3D::new_alloc();
        sk.add_child(&a);
        a.set_bone_idx(i);
        let mut o = match what {
            "eye" => {
                let c = match kind { "ember" => rgb(1.0, 0.55, 0.12), "swamp" => rgb(0.55, 1.0, 0.45), _ => rgb(1.0, 0.8, 0.35) };
                let mut n = node3();
                n.add_child(&mi(&ball(0.5, &mat(c * 0.7, 0.4, 0.0, 1.3))));
                n
            }
            "moss" => strands(),
            w => inst(&format!("res://assets/nature/{w}.gltf")),
        };
        if what.contains("Tree") {
            for mut m in meshes(&o) {
                for q in 0..m.get_mesh().unwrap().get_surface_count() {
                    let nm = m.get_active_material(q).map_or(String::new(), |x| x.get_name().to_string());
                    let leaf = nm.contains("Leaves") || nm.contains("Leaf");
                    let mut n = mat(if leaf { rgb(0.34, 0.4, 0.22) } else { match kind { "ember" => rgb(0.1, 0.08, 0.075), "swamp" => rgb(0.55, 0.54, 0.46), _ => rgb(0.7, 0.62, 0.52) } }, 1.0, 0.0, 0.0);
                    n.set_specular(0.1);
                    n.set_texture(TextureParam::ALBEDO, &res::<Texture2D>(if leaf { "res://assets/nature/Leaves_NormalTree_C.png" } else { "res://assets/nature/Bark_TwistedTree.jpg" }));
                    if leaf {
                        n.set_transparency(base_material_3d::Transparency::ALPHA_SCISSOR);
                        n.set_cull_mode(base_material_3d::CullMode::DISABLED);
                    }
                    m.set_surface_override_material(q, &n);
                }
            }
        }
        let r = Basis::from_euler(EulerOrder::YXZ, tilt * (PI / 180.0));
        o.set_transform(sk.get_bone_global_rest(i).affine_inverse() * xform(r.scaled(Vector3::ONE * size), at));
        a.add_child(&o);
    };
    // координати моделі: зріст близько 27, обличчя вперед
    for x in [-1.0f32, 1.0] {
        put("Head", "eye", v3(0.95 * x, 20.6, 7.1), Vector3::ZERO, 0.62);
    }
    match kind {
        "oak" => {
            put("Spine3", "DeadTree_1", v3(0.0, 18.5, -4.6), v3(-10.0, 20.0, 0.0), 1.9);
            put("Shoulder_L", "DeadTree_5", v3(6.0, 20.8, -2.6), v3(-4.0, 60.0, -38.0), 1.25);
            put("Shoulder_R", "DeadTree_4", v3(-6.0, 20.8, -2.6), v3(-4.0, 190.0, 38.0), 1.25);
            put("Head", "DeadTree_2", v3(0.0, 21.6, 2.4), v3(6.0, 90.0, 0.0), 0.6);
            for x in [-1.0f32, 1.0] {
                put("Spine3", "Fern_1", v3(4.8 * x, 22.0, -1.6), v3(-10.0, 50.0 * x, -20.0 * x), 3.4);
                put("Spine3", "moss", v3(4.2 * x, 20.8, 2.0), v3(0.0, 20.0 * x, 0.0), 0.9);
            }
            put("Spine2", "Fern_1", v3(0.0, 21.5, -6.5), v3(-50.0, 180.0, 0.0), 3.6);
            put("Head", "moss", v3(0.0, 18.4, 6.2), Vector3::ZERO, 0.75);
            put("Forearm_L", "Fern_1", v3(9.6, 13.4, -2.4), v3(0.0, 0.0, -80.0), 2.4);
            put("Forearm_R", "Mushroom_Laetiporus", v3(-10.4, 13.8, -2.0), v3(0.0, -90.0, 0.0), 4.0);
        }
        "birch" => {
            put("Spine3", "CommonTree_4", v3(0.0, 18.5, -4.6), v3(-10.0, 20.0, 0.0), 1.9);
            put("Shoulder_L", "CommonTree_2", v3(6.0, 20.8, -2.6), v3(-4.0, 60.0, -38.0), 1.25);
            put("Shoulder_R", "CommonTree_4", v3(-6.0, 20.8, -2.6), v3(-4.0, 190.0, 38.0), 1.25);
            put("Head", "CommonTree_2", v3(0.0, 21.6, 2.4), v3(6.0, 90.0, 0.0), 0.6);
            for x in [-1.0f32, 1.0] {
                put("Spine3", "Fern_1", v3(4.8 * x, 22.0, -1.6), v3(-10.0, 50.0 * x, -20.0 * x), 3.4);
                put("Spine3", "moss", v3(4.2 * x, 20.8, 2.0), v3(0.0, 20.0 * x, 0.0), 0.9);
            }
            put("Spine2", "Fern_1", v3(0.0, 21.5, -6.5), v3(-50.0, 180.0, 0.0), 3.6);
            put("Head", "moss", v3(0.0, 18.4, 6.2), Vector3::ZERO, 0.75);
            put("Forearm_L", "Fern_1", v3(9.6, 13.4, -2.4), v3(0.0, 0.0, -80.0), 2.4);
            put("Forearm_R", "Mushroom_Laetiporus", v3(-10.4, 13.8, -2.0), v3(0.0, -90.0, 0.0), 4.0);
        }
        "shroom" => {
            put("Head", "Mushroom_Common", v3(0.0, 21.0, 2.4), v3(8.0, 0.0, 0.0), 17.0);
            put("Shoulder_L", "Mushroom_Common", v3(5.6, 21.0, -2.0), v3(0.0, 80.0, -30.0), 9.0);
            put("Shoulder_R", "Mushroom_Common", v3(-5.6, 21.0, -2.0), v3(0.0, 200.0, 30.0), 9.0);
            put("Spine2", "Mushroom_Laetiporus", v3(0.0, 17.0, -7.5), v3(0.0, 180.0, 0.0), 7.0);
            put("Forearm_L", "Mushroom_Laetiporus", v3(10.4, 13.8, -2.0), v3(0.0, 90.0, 0.0), 4.0);
        }
        "swamp" => {
            put("Spine3", "DeadTree_2", v3(0.0, 18.5, -5.0), v3(-20.0, 10.0, 0.0), 2.2);
            put("Shoulder_L", "DeadTree_4", v3(5.8, 20.4, -2.4), v3(-6.0, 60.0, -42.0), 1.35);
            put("Shoulder_R", "DeadTree_1", v3(-5.8, 20.4, -2.4), v3(-6.0, 190.0, 42.0), 1.35);
            put("Head", "DeadTree_5", v3(0.0, 21.8, 2.6), v3(10.0, 90.0, 0.0), 0.85);
            put("Head", "moss", v3(0.0, 18.4, 6.4), Vector3::ZERO, 1.25);
            for x in [-1.0f32, 1.0] {
                put("Forearm_L", "moss", v3(9.6, 14.0, -1.4), v3(0.0, 40.0 * x, 0.0), 0.8);
                put("Forearm_R", "moss", v3(-9.6, 14.0, -1.4), v3(0.0, 40.0 * x, 0.0), 0.8);
                put("Spine3", "moss", v3(4.6 * x, 20.6, 1.8), v3(0.0, 20.0 * x, 0.0), 1.1);
            }
            put("Shoulder_L", "Mushroom_Common", v3(7.4, 21.6, 0.0), v3(0.0, 0.0, -18.0), 4.5);
            put("Spine2", "Mushroom_Laetiporus", v3(4.4, 16.6, -1.0), v3(0.0, 70.0, 0.0), 5.0);
        }
        _ => {
            put("Spine3", "DeadTree_3", v3(0.0, 18.5, -5.0), v3(-24.0, 0.0, 0.0), 1.5);
            put("Shoulder_L", "DeadTree_5", v3(6.0, 20.6, -2.6), v3(-6.0, 60.0, -40.0), 0.95);
            put("Shoulder_R", "DeadTree_2", v3(-6.0, 20.6, -2.6), v3(-6.0, 190.0, 40.0), 0.95);
        }
    }
}
/// Пасма моху, що звисають донизу.
fn strands() -> Gd<Node3D> {
    let mut st = SurfaceTool::new_gd();
    st.begin(PrimitiveType::TRIANGLES);
    let mut r = seeded(77);
    for i in 0..26 {
        let x = lerp(-2.3, 2.3, i as f32 / 25.0) + r.randf_range(-0.12, 0.12);
        let z = 0.5 - x * x * 0.14 + r.randf_range(-0.3, 0.3);
        let len = r.randf_range(2.6, 7.0) * (1.0 - (x / 3.6).powi(2));
        let w = r.randf_range(0.16, 0.36);
        let (sx, sz) = (r.randf_range(-0.5, 0.5), r.randf_range(-0.2, 0.5));
        let at = |t: f32, s: f32| v3(x + sx * t * t + s * w * (1.0 - t * 0.85), 0.4 - len * t, z + sz * t + (t * 5.0 + x).sin() * 0.14);
        for k in 0..5 {
            let (a, b) = (k as f32 / 5.0, (k + 1) as f32 / 5.0);
            for p in [at(a, -1.0), at(a, 1.0), at(b, -1.0), at(a, 1.0), at(b, 1.0), at(b, -1.0)] {
                st.add_vertex(p);
            }
        }
    }
    st.generate_normals();
    let mut m = mat(rgb(0.2, 0.25, 0.11), 1.0, 0.0, 0.0);
    m.set_cull_mode(base_material_3d::CullMode::DISABLED);
    let mut i = mi(&st.commit().unwrap());
    i.set_material_override(&m);
    let mut n = node3();
    n.add_child(&i);
    n
}
