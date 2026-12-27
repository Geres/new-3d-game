//! Дрібні помічники для вузлів, кольорів і перетворень.
use crate::rt;
use godot::classes::base_material_3d::{BillboardMode, BlendMode, Feature, ShadingMode, Transparency};
use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::*;
use godot::global::lerp_angle;
use godot::obj::{Inherits, bounds};
use godot::prelude::*;
use std::rc::Rc;

pub use std::f32::consts::{PI, TAU};

pub fn v3(x: f32, y: f32, z: f32) -> Vector3 {
    Vector3::new(x, y, z)
}
pub fn v2(x: f32, y: f32) -> Vector2 {
    Vector2::new(x, y)
}
pub fn rgb(r: f32, g: f32, b: f32) -> Color {
    Color::from_rgb(r, g, b)
}
pub fn rgba(r: f32, g: f32, b: f32, a: f32) -> Color {
    Color::from_rgba(r, g, b, a)
}
/// Колір, помножений на число (для світіння).
pub fn times(c: Color, k: f32) -> Color {
    rgba(c.r * k, c.g * k, c.b * k, c.a)
}
pub fn rad(d: f32) -> f32 {
    d.to_radians()
}
/// Поворот навколо вертикалі, у градусах.
pub fn turn(deg: f32) -> Basis {
    Basis::from_axis_angle(Vector3::UP, rad(deg))
}
pub fn xform(b: Basis, o: Vector3) -> Transform3D {
    Transform3D::new(b, o)
}
/// Місце, поворот у градусах і розмір.
pub fn xf(x: f32, y: f32, z: f32, ry: f32, sc: f32) -> Transform3D {
    xform(turn(ry).scaled(Vector3::ONE * sc), v3(x, y, z))
}
/// Лише місце.
pub fn mv(x: f32, y: f32, z: f32) -> Transform3D {
    xform(Basis::IDENTITY, v3(x, y, z))
}
/// Плавний поріг, що працює в обидва боки.
pub fn ss(a: f32, b: f32, x: f32) -> f32 {
    let f = |a: f32, b: f32| {
        let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    if a < b { f(a, b) } else { 1.0 - f(b, a) }
}
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
pub fn angle_to(a: f32, b: f32, t: f32) -> f32 {
    lerp_angle(a as f64, b as f64, t as f64) as f32
}
pub fn wrap_pi(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}
pub fn flat(v: Vector3) -> Vector2 {
    v2(v.x, v.z)
}
pub fn dist2(ax: f32, az: f32, bx: f32, bz: f32) -> f32 {
    v2(ax - bx, az - bz).length()
}

/// Випадкове від 0 до 1.
pub fn rnd() -> f32 {
    godot::global::randf() as f32
}
pub fn rr(a: f32, b: f32) -> f32 {
    a + (b - a) * rnd()
}
pub fn pick<T: Copy>(l: &[T]) -> T {
    l[(rnd() * l.len() as f32) as usize % l.len()]
}
/// Генератор із сталим зерном: світ щоразу однаковий.
pub fn seeded(s: u64) -> Gd<RandomNumberGenerator> {
    let mut r = RandomNumberGenerator::new_gd();
    r.set_seed(s);
    r
}

pub fn node3() -> Gd<Node3D> {
    Node3D::new_alloc()
}
pub fn res<T: GodotClass + Inherits<Resource>>(p: &str) -> Gd<T> {
    try_load::<T>(p).unwrap_or_else(|_| panic!("немає ресурсу {p}"))
}
pub fn root() -> Gd<Window> {
    tree().get_root().unwrap()
}
pub fn tree() -> Gd<SceneTree> {
    Engine::singleton().get_main_loop().unwrap().cast()
}
pub fn headless() -> bool {
    DisplayServer::singleton().get_name() == "headless"
}

/// Модель із сітки.
pub fn mi<T: Inherits<Mesh> + GodotClass>(m: &Gd<T>) -> Gd<MeshInstance3D> {
    let mut i = MeshInstance3D::new_alloc();
    i.set_mesh(&m.clone().upcast::<Mesh>());
    i
}
pub fn mi_at<T: Inherits<Mesh> + GodotClass>(m: &Gd<T>, p: Vector3) -> Gd<MeshInstance3D> {
    let mut i = mi(m);
    i.set_position(p);
    i
}
pub fn no_shadow(g: &mut Gd<impl Inherits<GeometryInstance3D> + GodotClass>) {
    g.clone().upcast::<GeometryInstance3D>().set_cast_shadows_setting(ShadowCastingSetting::OFF);
}

pub fn mat(c: Color, rough: f32, metal: f32, emit: f32) -> Gd<StandardMaterial3D> {
    let mut m = StandardMaterial3D::new_gd();
    m.set_albedo(c);
    m.set_roughness(rough);
    m.set_metallic(metal);
    if emit > 0.0 {
        m.set_feature(Feature::EMISSION, true);
        m.set_emission(c);
        m.set_emission_energy_multiplier(emit);
    }
    m
}
/// Матова фарба.
pub fn paint(c: Color) -> Gd<StandardMaterial3D> {
    mat(c, 0.8, 0.0, 0.0)
}
/// Матеріал, що світиться сам і не реагує на світло: сяйва, іскри, дим.
pub fn sprite_mat(tex: Option<&Gd<Texture2D>>, c: Color, additive: bool, bill: BillboardMode) -> Gd<StandardMaterial3D> {
    let mut m = StandardMaterial3D::new_gd();
    m.set_shading_mode(ShadingMode::UNSHADED);
    m.set_transparency(Transparency::ALPHA);
    m.set_billboard_mode(bill);
    m.set_albedo(c);
    if additive {
        m.set_blend_mode(BlendMode::ADD);
    }
    if let Some(t) = tex {
        m.set_texture(base_material_3d::TextureParam::ALBEDO, t);
    }
    m
}
pub fn see_through(m: &mut Gd<StandardMaterial3D>) {
    m.set_transparency(Transparency::ALPHA);
}
pub fn boxed(size: Vector3, m: &Gd<StandardMaterial3D>) -> Gd<BoxMesh> {
    let mut b = BoxMesh::new_gd();
    b.set_size(size);
    b.set_material(m);
    b
}
pub fn prism(size: Vector3, m: &Gd<StandardMaterial3D>) -> Gd<PrismMesh> {
    let mut b = PrismMesh::new_gd();
    b.set_size(size);
    b.set_material(m);
    b
}
pub fn ball(r: f32, m: &Gd<StandardMaterial3D>) -> Gd<SphereMesh> {
    let mut b = SphereMesh::new_gd();
    b.set_radius(r);
    b.set_height(r * 2.0);
    // дрібній кульці не треба чотирьох тисяч трикутників
    let (s, k) = if r < 0.05 { (10, 5) } else if r < 0.3 { (20, 10) } else { (36, 18) };
    b.set_radial_segments(s);
    b.set_rings(k);
    b.set_material(m);
    b
}
/// Циліндр на висоті `y`.
pub fn cyl(p: &mut Gd<Node3D>, bottom: f32, top: f32, h: f32, y: f32, m: &Gd<StandardMaterial3D>) -> Gd<MeshInstance3D> {
    let mut c = CylinderMesh::new_gd();
    c.set_bottom_radius(bottom);
    c.set_top_radius(top);
    c.set_height(h);
    c.set_radial_segments(8);
    c.set_material(m);
    let i = mi_at(&c, v3(0.0, y, 0.0));
    p.add_child(&i);
    i
}
pub fn lamp(c: Color, energy: f32, range: f32, p: Vector3) -> Gd<OmniLight3D> {
    let mut l = OmniLight3D::new_alloc();
    l.set_color(c);
    l.set_param(light_3d::Param::ENERGY, energy);
    l.set_param(light_3d::Param::RANGE, range);
    l.set_position(p);
    l
}
pub fn shader(p: &str) -> Gd<ShaderMaterial> {
    let mut m = ShaderMaterial::new_gd();
    m.set_shader(&res::<Shader>(&format!("res://shaders/{p}.gdshader")));
    m
}

/// Обробник сигналу. Спрацьовує на початку наступного кадру, тож безпечно змінює гру.
pub fn on<T: Inherits<Object> + GodotClass>(o: &Gd<T>, sig: &str, f: impl Fn() + 'static) {
    let f: Rc<dyn Fn()> = Rc::new(f);
    now_on(o, sig, move || {
        let f = f.clone();
        rt::defer(move || f());
    });
}
/// Обробник, що спрацьовує одразу (малювання, фокус під мишею).
pub fn now_on<T: Inherits<Object> + GodotClass>(o: &Gd<T>, sig: &str, mut f: impl FnMut() + 'static) {
    let c = Callable::from_fn("on", move |_: &[&Variant]| f());
    o.clone().upcast::<Object>().connect(sig, &c);
}

pub fn clear_kids<T: Inherits<Node> + GodotClass>(n: &Gd<T>) {
    let mut n = n.clone().upcast::<Node>();
    for mut c in n.get_children().iter_shared() {
        n.remove_child(&c);
        c.queue_free();
    }
}
pub fn kill<T: Inherits<Node> + GodotClass>(n: Option<Gd<T>>) {
    if let Some(n) = n.filter(|n| n.is_instance_valid()) {
        n.upcast::<Node>().queue_free();
    }
}
/// Плавна зміна властивості.
pub fn slide<T: Inherits<Node> + GodotClass>(n: &Gd<T>, prop: &str, to: impl ToGodot, sec: f32) -> Gd<Tween> {
    let mut n = n.clone().upcast::<Node>();
    let mut t = n.create_tween();
    t.tween_property(&n, prop, &to.to_variant(), sec as f64);
    t
}
#[allow(dead_code)]
pub type AnyNode = bounds::DeclEngine;
