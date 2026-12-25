//! Ярина та її кінь: вигляд складається з того, що вдягнено.
use crate::art;
use crate::db::{Held, Id, Look, Weapon, Wear, item};
use crate::g::g;
use crate::util::*;
use godot::classes::*;
use godot::prelude::*;

/// Місце зброї в долоні.
const HAND: Vector3 = Vector3::new(0.0, 0.09, 0.02);

/// Розводить стегна вершниці, щоб вона сиділа в сідлі.
#[derive(GodotClass)]
#[class(base = SkeletonModifier3D, init)]
pub struct RiderPose {
    base: Base<SkeletonModifier3D>,
}
#[godot_api]
impl ISkeletonModifier3D for RiderPose {
    fn process_modification_with_delta(&mut self, _dt: f64) {
        let Some(mut sk) = self.base().get_skeleton() else { return };
        let k = Basis::from_axis_angle(Vector3::RIGHT, rad(28.0));
        let c = Basis::from_axis_angle(Vector3::RIGHT, rad(18.0));
        let side = |s: f32| Basis::from_axis_angle(Vector3::BACK, rad(30.0 * s)) * k;
        for (b, t) in [("thigh_l", side(1.0)), ("thigh_r", side(-1.0)), ("calf_l", c), ("calf_r", c)] {
            let i = sk.find_bone(b);
            let mut g = sk.get_bone_global_pose(i);
            g.basis = t * g.basis;
            sk.set_bone_global_pose(i, g);
        }
    }
}
pub fn add_rider(hero: &Gd<Node3D>, active: bool) {
    let mut r = RiderPose::new_alloc();
    r.set_name("Rider");
    r.set_active(active);
    hero.get_node_as::<Node>("Skeleton3D").add_child(&r);
}
pub fn set_rider(hero: &Gd<Node3D>, active: bool) {
    hero.get_node_as::<SkeletonModifier3D>("Skeleton3D/Rider").set_active(active);
}

fn eq(k: &str) -> Option<Id> {
    g().eq.get(k).copied()
}
fn shirt(p: &[&str], c: Color) -> Wear {
    Wear { outfit: "Female_Peasant".into(), parts: p.iter().map(|x| Id::new(x)).collect(), tint: c, metal: false }
}
fn build(right: Option<Held>) -> Gd<Node3D> {
    let me = crate::g::hero();
    let linen = me.tint;
    let mut l = vec![];
    for (k, plain) in [("body", Some(shirt(&["_Body", "_Legs"], linen))), ("hands", Some(shirt(&["_Arms"], linen))), ("feet", Some(shirt(&["_Feet"], Color::WHITE))), ("head", None)] {
        // чого немає на ній, те замінює проста сорочка
        l.extend(match eq(k) {
            Some(i) => item(&i).wear.clone(),
            None => plain,
        });
    }
    let hair: &[&str] = if eq("head").is_some() { &[] } else { &[me.hair.s()] };
    art::dressed(&l, hair, me.hair_col, right)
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
            "@spear" | "@staff" => (v3(-0.1, 0.05, -0.2), -28.0),
            m if m.starts_with("!Axe") || m.starts_with("!Hammer") => (v3(-0.12, 0.1, -0.2), -35.0),
            m if m.contains("Axe") => (v3(0.0, 0.05, -0.2), 58.0),
            _ => (v3(0.16, 0.22, -0.2), 148.0),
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
    let held = |m: Id, s: f32| Held { model: m, pos: HAND, rot: if m.starts_with('!') { v3(90.0, 0.0, 0.0) } else if m.contains("Axe") { v3(0.0, -90.0, 0.0) } else { v3(90.0, 0.0, 0.0) }, scale: s };
    let Some(w) = eq("weapon").and_then(|i| item(&i).weapon.as_ref()) else {
        return build(Some(held("Sword_Bronze".into(), 0.7)));
    };
    let n = build(Some(held(w.model, w.scale)));
    for b in n.get_node_as::<Node>("Skeleton3D").get_children().iter_shared() {
        if let Ok(b) = b.try_cast::<BoneAttachment3D>() {
            stain(&b.upcast(), w);
        }
    }
    n
}

pub fn make_horse() -> Gd<Node3D> {
    let h = art::animal(&Look { file: Some("horse.glb".into()), ..Look::default() });
    for mut m in art::meshes(&h) {
        for i in 0..m.get_mesh().unwrap().get_surface_count() {
            let Some(mt) = m.get_active_material(i) else { continue };
            if mt.get_name() == "horse_coat" {
                let mut c: Gd<BaseMaterial3D> = mt.duplicate_resource().cast();
                c.set_texture(base_material_3d::TextureParam::ALBEDO, &res::<Texture2D>("res://assets/animals/horse_coat.jpg"));
                m.set_surface_override_material(i, &c);
            }
        }
    }
    tack(&h);
    h
}
/// Кінь загону: своя масть і просте сідло.
pub fn plain_horse(paint_: &[[f32; 4]]) -> Gd<Node3D> {
    let mut h = art::animal(&Look { file: Some("horse.glb".into()), paint: paint_.to_vec(), ..Look::default() });
    h.add_child(&mi_at(&boxed(v3(0.5, 0.08, 0.6), &paint(rgb(0.35, 0.2, 0.12))), v3(0.0, 1.5, 0.16)));
    h.add_child(&mi_at(&boxed(v3(0.62, 0.03, 0.9), &paint(rgb(0.45, 0.13, 0.1))), v3(0.0, 1.47, 0.12)));
    h
}
/// Сідло й попона: видно те, що вдягнено на коня.
pub fn tack(h: &Gd<Node3D>) {
    let mut h = h.clone();
    if let Some(o) = h.get_node_or_null("Tack") {
        h.remove_child(&o);
        o.free();
    }
    let mut root = node3();
    root.set_name("Tack");
    h.add_child(&root);
    let mut add = |s: Vector3, p: Vector3, m: &Gd<StandardMaterial3D>| root.add_child(&mi_at(&boxed(s, m), p));
    if let Some(c) = eq("h_cloth").and_then(|i| item(&i).col) {
        let (m, gold) = (paint(c), mat(rgb(0.85, 0.65, 0.3), 0.4, 0.6, 0.0));
        add(v3(0.66, 0.03, 1.15), v3(0.0, 1.46, 0.1), &m);
        for s in [1.0, -1.0] {
            add(v3(0.03, 0.5, 1.15), v3(0.335 * s, 1.22, 0.1), &m);
            add(v3(0.03, 0.05, 1.17), v3(0.342 * s, 0.99, 0.1), &gold);
        }
    }
    if let Some(c) = eq("h_saddle").and_then(|i| item(&i).col) {
        add(v3(0.56, 0.03, 0.62), v3(0.0, 1.485, 0.16), &paint(rgb(0.5, 0.12, 0.1)));
        add(v3(0.44, 0.07, 0.5), v3(0.0, 1.52, 0.16), &paint(c));
        for z in [-0.08, 0.42] {
            add(v3(0.36, 0.12, 0.06), v3(0.0, 1.58, z), &paint(c.lightened(0.12)));
        }
    }
}
