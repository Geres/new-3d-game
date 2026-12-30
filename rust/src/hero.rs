//! Ярина та її кінь: вигляд складається з того, що вдягнено.
use crate::art;
use crate::db::{Held, Id, Look, Weapon, Wear, item};
use crate::g::g;
use crate::util::*;
use crate::{beast, tack};
use godot::classes::*;
use godot::prelude::*;

/// Місце зброї в долоні.
const HAND: Vector3 = Vector3::new(0.0, 0.09, 0.02);

/// Рухи вершників: сидять рівно, коліна зігнуті, руки тримають повід або зброю.
fn ride_moves() {
    let mut lib = art::lib();
    if lib.has_animation("Ride") {
        return;
    }
    let src = art::human(&Look { body: Some("Male_Peasant".into()), ..Look::default() });
    let sk = src.get_node_as::<Skeleton3D>("Skeleton3D");
    // `lean` — нахил уперед, `arm` — права рука: 0 повід, 1 зброя напоготові, 2 замах, 3 удар
    let p = |lean: f32, bob: f32, arm: i32| {
        let mut l: Vec<beast::Aim> = vec![];
        for (s, t, c, f, b) in [(1.0f32, "thigh_l", "calf_l", "foot_l", "ball_l"), (-1.0, "thigh_r", "calf_r", "foot_r", "ball_r")] {
            l.push((t, c, v3(0.66 * s, -0.5 - bob * 0.3, 0.62)));
            l.push((c, f, v3(0.06 * s, -1.0, -0.3)));
            l.push((f, b, v3(0.18 * s, -0.12, 1.0)));
        }
        l.push(("upperarm_l", "lowerarm_l", v3(0.22, -1.0, 0.28 + bob)));
        l.push(("lowerarm_l", "hand_l", v3(-0.32, 0.02, 1.0)));
        let (u, d) = match arm {
            0 => (v3(-0.22, -1.0, 0.28 + bob), v3(0.32, 0.02, 1.0)),
            1 => (v3(-0.42, -1.0, -0.05), v3(-0.18, 0.25, 1.0)),
            2 => (v3(-0.8, 0.55, -0.4), v3(-0.2, 1.0, -0.3)),
            _ => (v3(-0.5, -0.2, 0.9), v3(-0.1, -0.65, 0.9)),
        };
        l.push(("upperarm_r", "lowerarm_r", u));
        l.push(("lowerarm_r", "hand_r", d));
        let turn = match arm { 2 => 0.35, 3 => -0.4, _ => 0.0 };
        beast::pose(&sk, &l, &[("spine_01", Vector3::RIGHT, lean), ("spine_02", Vector3::UP, turn), ("neck_01", Vector3::RIGHT, -lean * 0.8)])
    };
    for (n, len, lp, k) in [
        ("Ride", 3.0, true, vec![(0.0, p(0.05, 0.0, 0)), (1.5, p(0.08, 0.05, 0)), (3.0, p(0.05, 0.0, 0))]),
        ("RideFast", 0.5, true, vec![(0.0, p(0.34, 0.0, 0)), (0.25, p(0.42, 0.25, 0)), (0.5, p(0.34, 0.0, 0))]),
        ("RideArms", 3.0, true, vec![(0.0, p(0.05, 0.0, 1)), (1.5, p(0.08, 0.05, 1)), (3.0, p(0.05, 0.0, 1))]),
        ("RideHit", 0.9, false, vec![(0.0, p(0.05, 0.0, 1)), (0.3, p(-0.1, 0.0, 2)), (0.45, p(0.35, 0.0, 3)), (0.6, p(0.3, 0.0, 3)), (0.9, p(0.05, 0.0, 1))]),
    ] {
        let _ = lib.add_animation(n, &beast::motion(&sk, "Skeleton3D", len, lp, &k));
    }
    src.free();
}
/// Садить людину на коня; `move` — її рух.
pub fn mount(horse: &Gd<Node3D>, rider: &mut Gd<Node3D>, how: &str) {
    ride_moves();
    let mut seat = tack::seat(horse);
    match rider.get_parent() {
        Some(_) => rider.reparent_ex(&seat).keep_global_transform(false).done(),
        None => seat.add_child(&*rider),
    }
    sit(rider, [tack::SEAT, 0.06], how);
}
/// Ставить вершника так, щоб таз був на висоті `at[0]`.
pub fn sit(rider: &mut Gd<Node3D>, at: [f32; 2], how: &str) {
    ride_moves();
    let sk = rider.get_node_as::<Skeleton3D>("Skeleton3D");
    let y = sk.get_bone_global_rest(sk.find_bone("pelvis")).origin.y * rider.get_scale().y;
    let k = rider.get_scale();
    rider.set_transform(mv(0.0, at[0] - y, at[1]));
    rider.set_scale(k);
    art::play(rider, how, 0.0, 1.0);
}

fn eq(k: &str) -> Option<Id> {
    g().eq.get(k).copied()
}
/// Власне вбрання героя: крій спільний, тканина й шиття лише його.
fn own(p: &[&str]) -> Wear {
    Wear { outfit: "@".into(), parts: p.iter().map(|x| Id::new(x)).collect(), tint: Color::WHITE, metal: false, trim: vec![] }
}
fn build(right: Option<Held>) -> Gd<Node3D> {
    let me = crate::g::hero();
    let (mut l, mut trim): (Vec<Wear>, Vec<String>) = (vec![], vec![]);
    for (k, first, plain) in [("body", "b_leather", &["_Body", "_Legs", "Pauldrons"][..]), ("hands", "", &["_Arms"]), ("feet", "f_boots", &["_Feet"]), ("head", "", &[])] {
        // перше вбрання в кожного своє; чого немає, те замінює воно ж
        match eq(k).filter(|i| *i != first && (k != "head" || crate::g::cfg().helm)) {
            Some(i) => {
                if let Some(w) = &item(&i).wear {
                    trim.extend(w.trim.iter().cloned());
                    l.push(w.clone());
                }
            }
            None if !plain.is_empty() => l.push(own(plain)),
            None => {}
        }
    }
    let covered = l.iter().any(|w| w.parts.iter().any(|p| p.contains("Hood") || p.contains("Head")) && !w.parts.iter().any(|p| p.contains("Crown")));
    // свої прикраси поступаються місцем тим, що прийшли з річчю
    let kind = |t: &String| match t.split('|').next().unwrap() {
        "furcape" | "cape" | "rags" => "cape".to_owned(),
        x => x.to_owned(),
    };
    let crown = eq("head").is_some() && crate::g::cfg().helm;
    let mut taken: Vec<String> = trim.iter().map(kind).collect();
    if eq("regalia").is_some_and(|q| q == "q_mant") {
        trim.retain(|t| kind(t) != "cape" && kind(t) != "furcollar");
        taken.extend(["cape".to_owned(), "furcollar".to_owned()]);
    }
    trim.extend(me.trim.iter().filter(|t| !taken.contains(&kind(t)) && !(crown && t.starts_with("circlet"))).cloned());
    let mut n = art::dressed((if me.man { "Male_Peasant" } else { "Female_Ranger" }).into(), g().hero, me.garb, &l, covered, right, &trim);
    crate::jewel::adorn(&n);
    n.set_scale(Vector3::ONE * me.size.unwrap_or(1.0));
    n
}
fn stain(n: &Gd<Node3D>, w: &Weapon) {
    if w.tint != Color::WHITE {
        art::meshes(n).iter_mut().for_each(|m| art::tint(m, w.tint, false, false));
    }
}
/// Ярина в поточному спорядженні, зброя за спиною.
pub fn make_hero() -> Gd<Node3D> {
    let n = build(None);
    if let Some(w) = eq("weapon").and_then(|i| item(&i).weapon.as_ref()) {
        let (at, rot) = match w.model.s() {
            "@spear" | "@staff" => (v3(-0.1, 0.05, -0.27), -28.0),
            m if m.starts_with("!Axe") || m.starts_with("!Hammer") => (v3(-0.12, 0.1, -0.27), -35.0),
            m if m.contains("Axe") => (v3(0.0, 0.05, -0.27), 58.0),
            _ => (v3(0.16, 0.22, -0.27), 148.0),
        };
        let mut b = BoneAttachment3D::new_alloc();
        n.get_node_as::<Node>("Skeleton3D").add_child(&b);
        b.set_bone_name("spine_03");
        let mut o = art::weapon(&w.model);
        b.add_child(&o);
        o.set_position(at);
        o.set_rotation_degrees(v3(0.0, 0.0, rot));
        o.set_scale(Vector3::ONE * w.scale);
        stain(&o, w);
    }
    n
}
/// Ярина в бою: зброя в руці.
pub fn battle_hero() -> Gd<Node3D> {
    let held = |m: Id, s: f32| Held { model: m, pos: HAND, rot: v3(90.0, 0.0, 0.0), scale: s };
    let Some(w) = eq("weapon").and_then(|i| item(&i).weapon.as_ref()) else {
        return build(Some(held("Sword_Bronze".into(), 0.7)));
    };
    let n = build(Some(held(w.model, w.scale)));
    for b in n.get_node_as::<Node>("Skeleton3D").get_children().iter_shared() {
        // плащ, наплічники й обідок зброєю не фарбуємо
        if let Ok(b) = b.try_cast::<BoneAttachment3D>()
            && b.get_bone_name().to_string().starts_with("hand")
        {
            stain(&b.upcast(), w);
        }
    }
    n
}

pub fn make_horse() -> Gd<Node3D> {
    let h = art::animal(&Look { file: Some("horse.glb".into()), ..Look::default() });
    tack(&h);
    h
}
/// Кінь із мастю: колір множиться на текстуру шерсті.
fn coat(c: [f32; 3], hair: Color) -> Gd<Node3D> {
    let h = art::animal(&Look { file: Some("horse.glb".into()), ..Look::default() });
    dye(&h, c, hair, None);
    h
}
fn dye(h: &Gd<Node3D>, c: [f32; 3], hair: Color, skin: Option<Id>) {
    for mut m in art::meshes(h).into_iter().take(1) {
        for i in 0..m.get_mesh().unwrap().get_surface_count() {
            let Some(mt) = m.get_mesh().unwrap().surface_get_material(i) else { continue };
            let mut n: Gd<BaseMaterial3D> = mt.duplicate_resource().cast();
            match mt.get_name().to_string().as_str() {
                "horse_coat" => {
                    n.set_texture(base_material_3d::TextureParam::ALBEDO, &dyed(c));
                    n.set_albedo(Color::WHITE);
                    // шерсть, а не пластик
                    n.set_roughness(0.86);
                    n.set_specular(0.18);
                }
                "horse_hair" => {
                    n.set_albedo(hair);
                    n.set_roughness(0.95);
                    n.set_specular(0.1);
                }
                _ => {}
            }
            crate::kit::glow(skin, &mt.get_name().to_string(), &mut n);
            m.set_surface_override_material(i, &n);
        }
    }
}
/// Масть: світлотінь шерсті лишається, колір новий.
fn dyed(c: [f32; 3]) -> Gd<Texture2D> {
    let key = c.map(|x| (x * 1000.0) as i32);
    if let Some(t) = COATS.with(|m| m.borrow().get(&key).cloned()) {
        return t;
    }
    let mut i = res::<Texture2D>("res://assets/animals/horse_coat.jpg").get_image().unwrap();
    if i.is_compressed() {
        i.decompress();
    }
    i.clear_mipmaps();
    i.resize(512, 512);
    i.convert(image::Format::RGB8);
    let mut d = i.get_data();
    let mean = d.as_slice().iter().map(|x| *x as f64).sum::<f64>() / d.len().max(1) as f64 / 255.0;
    for p in d.as_mut_slice().chunks_mut(3) {
        let l = (p[0] as f32 * 0.3 + p[1] as f32 * 0.59 + p[2] as f32 * 0.11) / 255.0 / mean as f32;
        let k = 0.55 + 0.45 * l;
        for (x, q) in p.iter_mut().zip(c) {
            *x = (q * k * 255.0).clamp(0.0, 255.0) as u8;
        }
    }
    let mut j = Image::create_from_data(512, 512, false, image::Format::RGB8, &d).unwrap();
    j.generate_mipmaps();
    let t: Gd<Texture2D> = ImageTexture::create_from_image(&j).unwrap().upcast();
    COATS.with(|m| m.borrow_mut().insert(key, t.clone()));
    t
}
thread_local!(static COATS: std::cell::RefCell<std::collections::HashMap<[i32; 3], Gd<Texture2D>>> = Default::default());
pub fn drop_all() {
    COATS.with(|m| m.borrow_mut().clear());
}
/// Кінь загону: своя масть і збруя. `paint` — масть, грива, тканина; тканина з прозорістю 0 означає просте сідло.
pub fn plain_horse(p: &[[f32; 4]]) -> Gd<Node3D> {
    let c = |i: usize| p.get(i).copied().unwrap_or([0.5, 0.3, 0.2, 1.0]);
    let (a, b, d) = (c(0), c(1), c(2));
    let h = coat([a[0], a[1], a[2]], rgb(b[0], b[1], b[2]));
    let dress = if d[3] > 0.9 { tack::Dress::War } else if d[3] > 0.1 { tack::Dress::Cloth } else { tack::Dress::Plain };
    tack::put_on(&h, dress, rgb(d[0], d[1], d[2]), rgb(0.24, 0.14, 0.08));
    h
}
/// Сідло й попона: видно те, що вдягнено на коня.
pub fn tack(h: &Gd<Node3D>) {
    let skin = crate::kit::skin();
    let (c, hair) = crate::kit::coat_of(skin);
    dye(h, c, hair, skin);
    crate::kit::adorn_horse(h, skin);
    let cloth = eq("h_cloth").and_then(|i| item(&i).col);
    let leather = eq("h_saddle").and_then(|i| item(&i).col).unwrap_or(rgb(0.3, 0.17, 0.09));
    tack::put_on(h, if cloth.is_some() { tack::Dress::Cloth } else { tack::Dress::Plain }, cloth.unwrap_or(rgb(0.3, 0.1, 0.08)).darkened(0.2), leather.darkened(0.15));
}
