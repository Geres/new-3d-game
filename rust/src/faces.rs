//! Портрети загонів: знімаються з моделей під час завантаження.
use crate::db::{Id, Look, db};
use crate::util::*;
use crate::{art, hero, rt};
use godot::classes::environment::{AmbientSource, BgMode, ToneMapper};
use godot::classes::*;
use godot::prelude::*;
use std::cell::RefCell;
use std::collections::HashMap;

thread_local!(static T: RefCell<HashMap<Id, Gd<Texture2D>>> = RefCell::new(HashMap::new()));

pub fn get(id: &str) -> Option<Gd<Texture2D>> {
    T.with(|t| t.borrow().get(id).cloned())
}
thread_local! {
    static WANT: RefCell<Vec<(Id, Gd<TextureRect>)>> = const { RefCell::new(Vec::new()) };
    static BUSY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
fn next_want() -> Option<(Id, Gd<TextureRect>)> {
    WANT.with(|w| {
        let mut w = w.borrow_mut();
        if w.is_empty() { None } else { Some(w.remove(0)) }
    })
}
/// Портрета ще немає (наприклад, у меню до початку гри): зняти його й поставити в рамку, щойно буде готовий.
pub fn want(id: &str, at: &Gd<TextureRect>) {
    if headless() || id == "hero" || !(id.starts_with("i:") || db().u.units.contains_key(id)) {
        return;
    }
    WANT.with(|w| w.borrow_mut().push((Id::new(id), at.clone())));
    if BUSY.replace(true) {
        return;
    }
    rt::spawn(async {
        while let Some((id, mut at)) = next_want() {
            if !at.is_instance_valid() {
                continue;
            }
            if get(&id).is_none() {
                match id.strip_prefix("i:") {
                    Some(i) => make_item(crate::game::host().upcast(), i).await,
                    None => make(crate::game::host().upcast(), Some(&id)).await,
                }
            }
            if let Some(t) = get(&id)
                && at.is_instance_valid()
            {
                at.set_texture(&t);
                at.set_material(Gd::null_arg());
            }
        }
        BUSY.set(false);
    });
}
pub fn drop_all() {
    WANT.with(|w| w.borrow_mut().clear());
    T.with(|t| t.borrow_mut().clear());
}

/// Студійне світло для портретів і вікон із моделлю.
pub fn studio(vp: &mut Gd<SubViewport>, bg: Color, rim: bool) -> Gd<Environment> {
    let mut we = WorldEnvironment::new_alloc();
    let mut e = Environment::new_gd();
    e.set_background(BgMode::COLOR);
    e.set_bg_color(bg);
    e.set_ambient_source(AmbientSource::COLOR);
    e.set_ambient_light_color(rgb(0.72, 0.79, 1.0));
    e.set_ambient_light_energy(0.58);
    e.set_tonemapper(ToneMapper::ACES);
    we.set_environment(&e);
    vp.add_child(&we);
    let mut lights = vec![(v3(-30.0, 40.0, 0.0), rgb(1.0, 0.88, 0.7), 1.8)];
    if rim {
        lights.push((v3(-10.0, 200.0, 0.0), rgb(0.5, 0.7, 1.0), 0.9));
    }
    for (r, c, n) in lights {
        let mut l = DirectionalLight3D::new_alloc();
        l.set_rotation_degrees(r);
        l.set_color(c);
        l.set_param(light_3d::Param::ENERGY, n);
        vp.add_child(&l);
    }
    e
}

/// Портрети зберігаються на диску: знімати їх знову треба, лише коли змінився вигляд.
fn shelf(id: &str, d: &Look) -> String {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (crate::db::VERSION, format!("{d:?}")).hash(&mut h);
    let dir = ProjectSettings::singleton().globalize_path("user://faces").to_string();
    let _ = std::fs::create_dir_all(&dir);
    format!("{dir}/{id}-{:x}.png", h.finish())
}
/// Прибирає портрети попередніх версій.
fn sweep(keep: &[String]) {
    let dir = ProjectSettings::singleton().globalize_path("user://faces").to_string();
    for f in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        if !keep.iter().any(|k| k.ends_with(&*f.file_name().to_string_lossy())) {
            let _ = std::fs::remove_file(f.path());
        }
    }
}

/// Знімок речі з її справжньої моделі: зброя навскіс, обладунок, каптур, рукавиця, чоботи.
async fn make_item(mut host: Gd<Node>, id: &str) {
    let it = crate::db::item(id);
    let mut n = node3();
    let (mid, size) = if let Some(w) = &it.weapon {
        let mut o = art::weapon(&w.model);
        if w.tint != Color::WHITE {
            art::meshes(&o).iter_mut().for_each(|m| art::tint(m, w.tint, false, false));
        }
        let b = art::bounds(&o);
        let long = b.size.x.max(b.size.y).max(b.size.z);
        let c = b.position + b.size * 0.5;
        o.set_position(-c);
        let mut t = node3();
        t.add_child(&o);
        // клинок дивиться вгору праворуч, широким боком до нас
        t.set_rotation_degrees(v3(0.0, if b.size.z > b.size.x { 70.0 } else { -20.0 }, 0.0));
        n.add_child(&t);
        n.set_rotation_degrees(v3(0.0, 0.0, -42.0));
        // довге ратище підрізаємо, щоб видно було вістря
        if long > 1.6 { (v3(1.0, 1.0, 0.0) * long * 0.21, long * 0.42) } else { (Vector3::ZERO, long * 0.86) }
    } else if let Some(w) = &it.wear {
        let o = art::inst(&format!("res://assets/chars/{}.gltf", w.outfit));
        for mut m in art::meshes(&o) {
            let nm = m.get_name().to_string();
            if !w.parts.iter().any(|p| nm.contains(p.s())) || nm.contains("_Legs") {
                m.set_visible(false);
                continue;
            }
            art::tint(&mut m, w.tint, w.metal, false);
        }
        if let Some(mut sk) = art::find::<Skeleton3D>(&o.clone().upcast()) {
            // плащ на картинці затулив би саму річ
            w.trim.iter().filter(|t| !t.starts_with("cape")).for_each(|t| crate::trim::put(&mut sk, t));
        }
        n.add_child(&o);
        let yaw = match it.slot.s() { "feet" => 40.0, "hands" => 0.0, _ => 24.0 };
        n.set_rotation_degrees(v3(0.0, yaw, 0.0));
        match it.slot.s() {
            "head" => (v3(0.0, 1.62, 0.0), 0.52),
            "hands" => (v3(0.58, 1.42, 0.0), 0.62),
            "feet" => (v3(0.0, 0.2, 0.02), 0.6),
            _ => (v3(0.0, 1.22, 0.0), 0.86),
        }
    } else {
        return;
    };
    let mut vp = SubViewport::new_alloc();
    vp.set_size(Vector2i::new(160, 160));
    vp.set_use_own_world_3d(true);
    vp.set_msaa_3d(viewport::Msaa::MSAA_4X);
    vp.set_transparent_background(true);
    vp.set_update_mode(sub_viewport::UpdateMode::ALWAYS);
    host.add_child(&vp);
    let mut e = studio(&mut vp, Color::BLACK, true);
    e.set_background(BgMode::CLEAR_COLOR);
    e.set_ambient_light_energy(0.9);
    let mut c = Camera3D::new_alloc();
    c.set_orthogonal(size, 0.05, 20.0);
    vp.add_child(&c);
    vp.add_child(&n);
    c.look_at_from_position(mid + v3(0.0, size * 0.25, 5.0), mid);
    rt::frames(2).await;
    if !vp.is_instance_valid() {
        return;
    }
    if let Some(img) = vp.get_texture().and_then(|t| t.get_image())
        && let Some(t) = ImageTexture::create_from_image(&img)
    {
        T.with(|x| x.borrow_mut().insert(Id::new(&format!("i:{id}")), t.upcast()));
    }
    vp.queue_free();
}
/// Знімає портрети всіх загонів або лише один (`only`).
pub async fn make(mut host: Gd<Node>, only: Option<&str>) {
    if headless() {
        return;
    }
    let mut vp = SubViewport::new_alloc();
    vp.set_size(Vector2i::new(192, 192));
    vp.set_use_own_world_3d(true);
    vp.set_msaa_3d(viewport::Msaa::MSAA_4X);
    vp.set_update_mode(sub_viewport::UpdateMode::ALWAYS);
    host.add_child(&vp);
    let mut e = studio(&mut vp, Color::BLACK, false);
    let mut c = Camera3D::new_alloc();
    c.set_fov(24.0);
    vp.add_child(&c);
    let plain = Look::default();
    let mut kept = vec![];
    let list: Vec<Id> = db().u.units.keys().copied().filter(|k| only.is_none_or(|o| *k == *o)).collect();
    for id in list {
        let hero = id == "hero";
        let d = if hero { &plain } else { &db().u.units[&id].looks[0] };
        let file = shelf(&id, d);
        if !hero {
            kept.push(file.clone());
            if get(&id).is_some() {
                continue;
            }
            let ready = std::path::Path::new(&file).exists().then(|| Image::load_from_file(&file)).flatten().and_then(|i| ImageTexture::create_from_image(&i));
            if let Some(t) = ready {
                T.with(|x| x.borrow_mut().insert(id, t.upcast()));
                continue;
            }
        }
        let mut n = if hero {
            hero::make_hero()
        } else {
            art::shape(d)
        };
        vp.add_child(&n);
        n.set_rotation_degrees(v3(0.0, -28.0, 0.0));
        crate::trim::spread(&n);
        art::play(&n, "Idle", 0.0, 1.0);
        e.set_bg_color(if d.ash {
            rgb(0.2, 0.09, 0.05)
        } else if d.fog || d.frost {
            rgb(0.05, 0.1, 0.14)
        } else {
            rgb(0.13, 0.17, 0.2)
        });
        let s = d.size();
        let (p, t) = match d.file.map(|f| f.s()) {
            Some("Bull.gltf") => (v3(0.0, 2.2, 7.0), v3(-0.6, 1.5, 0.0)),
            Some("forest_monster.glb") => {
                let h = db().u.units[&id].height();
                (v3(0.0, h * 0.95, h * 2.7), v3(0.0, h * 0.68, 0.0))
            }
            Some(f) if !["Fox.gltf", "Wolf.gltf", "Husky.gltf"].contains(&f) => {
                let q = art::bounds(&n);
                let (h, c) = (q.size.y.max(q.size.x * 0.6) * s, (q.position.y + q.size.y * 0.55) * s);
                (v3(0.0, c + h * 0.15, h * 2.6), v3(0.0, c, 0.0))
            }
            Some(_) => (v3(0.0, 1.0, 4.4), v3(-0.3, 0.72, 0.0)),
            None if d.beast.is_some() => {
                let h = db().u.units[&id].height();
                (v3(0.0, h * 0.82, h * 2.1), v3(0.0, h * 0.62, 0.0))
            }
            None if d.mount.as_ref().is_some_and(|m| m.file == "mammoth") => (v3(0.0, 3.2, 9.0), v3(0.0, 2.2, 0.0)),
            None if d.mount.as_ref().is_some_and(|m| m.file != "horse.glb") => {
                let h = db().u.units[&id].height();
                (v3(0.0, h * 0.86, h * 1.75), v3(0.0, h * 0.68, 0.0))
            }
            None if d.mount.is_some() => (v3(0.0, 2.3, 5.6), v3(0.0, 1.75, 0.0)),
            None if d.build.is_some() => (v3(0.0, 1.6, 3.0) * s, v3(0.0, 1.35, 0.0) * s),
            // у кожного народу голова на своїй висоті, а крилаті ще й літають
            None => {
                let y = n.try_get_node_as::<Skeleton3D>("Skeleton3D").map_or(1.6, |k| k.get_bone_global_rest(k.find_bone("Head")).origin.y + k.get_position().y);
                (v3(0.0, y + 0.02, 2.1) * s, v3(0.0, y - 0.1, 0.0) * s)
            }
        };
        c.look_at_from_position(p, t);
        // знімок готовий після двох повних кадрів малювання
        rt::frames(2).await;
        if !vp.is_instance_valid() {
            return;
        }
        if let Some(img) = vp.get_texture().and_then(|t| t.get_image())
            && let Some(t) = ImageTexture::create_from_image(&img)
        {
            if !hero {
                img.save_png(&file);
            }
            T.with(|x| x.borrow_mut().insert(id, t.upcast()));
        }
        n.free();
    }
    vp.queue_free();
    if only.is_none() {
        sweep(&kept);
        // моделі, потрібні лише для портретів, більше не тримаємо в пам'яті
        crate::beast::drop_all();
        art::drop_cache();
    }
}
