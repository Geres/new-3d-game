//! Пам'ятники, будівлі й дрібниці восьми рас та трьох людських земель. Усе будує код.
//!
//! `build("el_arch", зерно)` дає деталі для `art::merged()` разом зі світильниками, радіусом перешкоди й висотою.
//! Усі види користуються двома матеріалами (`mon` і `mon_leaf`), тож скільки їх не злий, буде один-два виклики малювання.
//! Для розсипу (MultiMesh) годиться `mesh(kind, seed)`.
use crate::art::{self, Part};
use crate::util::*;
use godot::classes::mesh::{ArrayType, PrimitiveType};
use godot::classes::*;
use godot::prelude::*;
use std::cell::RefCell;
use std::collections::HashMap;

mod an;
mod dk;
mod dm;
mod el;
mod gb;
mod gn;
mod hu;
mod kit;
mod list;
mod misc;
mod or;
mod parts;
mod un;
pub use list::KINDS;

/// Готовий вид: деталі, світильники (місце, колір, дальність), радіус перешкоди (0 — крізь нього проходять) і висота.
#[derive(Clone)]
pub struct Made {
    pub parts: Vec<Part>,
    pub lights: Vec<(Vector3, Color, f32)>,
    pub solid: f32,
    pub tall: f32,
    /// опори арок і брам: x, z, радіус (коли `solid` нуль, зіткнення ставлять за ними)
    #[allow(dead_code)]
    pub posts: Vec<(f32, f32, f32)>,
}
#[derive(Default)]
struct Store {
    made: HashMap<String, (Gd<ArrayMesh>, Made)>,
    mats: Option<[Gd<ShaderMaterial>; 2]>,
}
thread_local!(static M: RefCell<Store> = RefCell::new(Store::default()));

pub fn drop_cache() {
    M.with(|m| *m.borrow_mut() = Store::default());
}
/// Скільки різновидів має вид: зерна з однаковою остачею дають ту саму модель.
const KINDSEED: u64 = 4;

pub fn build(kind: &str, seed: u64) -> Made {
    ready(&format!("{kind}#{}", seed % KINDSEED)).1
}
/// Хвіст назви людського каміння за землею: сніг, болото, місто, пісок.
pub fn stone_of(land: crate::terrain::Land) -> &'static str {
    use crate::terrain::Land::*;
    match land {
        Snow => "_s",
        Bog => "_b",
        City | Crypt => "_c",
        Sand => "_d",
        Wild(_) => match land.id() {
            "pale" | "deep" => "_s",
            "under" | "rift" | "ashsea" => "_c",
            "steppe" | "dump" => "_d",
            _ => "",
        },
        _ => "",
    }
}
/// Готовий вузол виду.
pub fn node(kind: &str, seed: u64) -> Gd<MeshInstance3D> {
    art::merged(&build(kind, seed).parts, Color::WHITE)
}
/// Готова сітка виду (одна-дві поверхні) для розсипу.
#[allow(dead_code)]
pub fn mesh(kind: &str, seed: u64) -> Gd<ArrayMesh> {
    ready(&format!("{kind}#{}", seed % KINDSEED)).0
}
/// Сітка за ключем деталі `mon/<вид>#<зерно>`; її питає `art::parts_of`.
pub fn part_mesh(key: &str) -> Gd<ArrayMesh> {
    ready(key.trim_start_matches("mon/")).0
}
fn mats() -> [Gd<ShaderMaterial>; 2] {
    if let Some(m) = M.with(|m| m.borrow().mats.clone()) {
        return m;
    }
    let mut a = shader("mon");
    a.set_name("mon");
    for (k, p) in [
        ("rock", "nature/Rocks_Diffuse.jpg"),
        ("rock_n", "nature/Rocks_Normal.jpg"),
        ("brick", "village/T_Brick_BaseColor.jpg"),
        ("brick_n", "village/T_Brick_Normal.jpg"),
        ("plaster", "village/T_Plaster_BaseColor.jpg"),
        ("bark", "nature/Bark_NormalTree.jpg"),
        ("bark_n", "nature/Bark_NormalTree_Normal.jpg"),
        ("tile", "village/T_RoundTiles_BaseColor.jpg"),
        ("tile_n", "village/T_RoundTiles_Normal.jpg"),
        ("canvas", "props/Canvas_BaseColor.jpg"),
    ] {
        a.set_shader_parameter(k, &res::<Texture2D>(&format!("res://assets/{p}")).to_variant());
    }
    let mut b = shader("mon_leaf");
    b.set_name("mon_leaf");
    b.set_shader_parameter("tex", &res::<Texture2D>("res://assets/nature/Crown.png").to_variant());
    let m = [a, b];
    M.with(|s| s.borrow_mut().mats = Some(m.clone()));
    m
}
fn ready(key: &str) -> (Gd<ArrayMesh>, Made) {
    if let Some(m) = M.with(|m| m.borrow().made.get(key).cloned()) {
        return m;
    }
    let (kind, seed) = key.split_once('#').unwrap_or((key, "0"));
    let mut k = list::make(kind, seed.parse().unwrap_or(0)).unwrap_or_else(|| panic!("немає виду пам'ятника {kind}"));
    k.finish();
    let g = |p: kit::V| v3(p.x, p.y, p.z);
    let mut mesh = ArrayMesh::new_gd();
    let m = mats();
    surface(&mut mesh, &k.tris, &m[0]);
    if !k.leaf.is_empty() {
        surface(&mut mesh, &k.leaf, &m[1]);
    }
    let (lo, hi) = k.bounds();
    // якщо майстер не сказав інакше, перешкода — те, що займає вид біля землі
    let wide = (hi.x - lo.x).max(hi.z - lo.z) * 0.45;
    let made = Made {
        parts: vec![art::part(format!("mon/{key}"), Transform3D::IDENTITY)],
        lights: k.lights.iter().map(|(p, c, r)| (g(*p), rgb(c[0], c[1], c[2]), *r)).collect(),
        solid: k.solid.unwrap_or(wide),
        tall: hi.y,
        posts: k.posts.clone(),
    };
    M.with(|s| s.borrow_mut().made.insert(key.to_owned(), (mesh.clone(), made.clone())));
    (mesh, made)
}
/// Складає поверхню, зливаючи однакові вершини.
fn surface(out: &mut Gd<ArrayMesh>, tris: &[kit::Tri], m: &Gd<ShaderMaterial>) {
    let (mut p, mut n, mut uv, mut uv2, mut c, mut ix) = (vec![], vec![], vec![], vec![], vec![], Vec::<i32>::new());
    let mut seen: HashMap<[i32; 12], i32> = HashMap::new();
    let q = |x: f32, k: f32| (x * k).round() as i32;
    for t in tris {
        // рушій вважає лицем обхід за годинниковою стрілкою
        for w in [&t[0], &t[2], &t[1]] {
            let id = [
                q(w.p.x, 2000.0), q(w.p.y, 2000.0), q(w.p.z, 2000.0),
                q(w.n.x, 100.0), q(w.n.y, 100.0), q(w.n.z, 100.0),
                q(w.uv[0], 500.0), q(w.uv[1], 500.0),
                q(w.c[0], 255.0) << 16 | q(w.c[1], 255.0) << 8 | q(w.c[2], 255.0),
                q(w.c[3], 255.0), q(w.k, 1.0), q(w.a, 250.0),
            ];
            let i = *seen.entry(id).or_insert_with(|| {
                p.push(v3(w.p.x, w.p.y, w.p.z));
                n.push(v3(w.n.x, w.n.y, w.n.z));
                uv.push(v2(w.uv[0], w.uv[1]));
                uv2.push(v2(w.k, w.a));
                c.push(rgba(w.c[0], w.c[1], w.c[2], w.c[3]));
                p.len() as i32 - 1
            });
            ix.push(i);
        }
    }
    let mut a = VarArray::new();
    a.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
    a.set(ArrayType::VERTEX.ord() as usize, &PackedVector3Array::from(p).to_variant());
    a.set(ArrayType::NORMAL.ord() as usize, &PackedVector3Array::from(n).to_variant());
    a.set(ArrayType::TEX_UV.ord() as usize, &PackedVector2Array::from(uv).to_variant());
    a.set(ArrayType::TEX_UV2.ord() as usize, &PackedVector2Array::from(uv2).to_variant());
    a.set(ArrayType::COLOR.ord() as usize, &PackedColorArray::from(c).to_variant());
    a.set(ArrayType::INDEX.ord() as usize, &PackedInt32Array::from(ix).to_variant());
    out.add_surface_from_arrays(PrimitiveType::TRIANGLES, &a);
    let n = out.get_surface_count() - 1;
    out.surface_set_material(n, m);
}
/// Найбільше трикутників за бюджетом: дрібне 1,5 тис. (з листям чи ліпленням до 3), будинок 6, головні 25.
pub fn budget(kind: &str) -> usize {
    if kind.starts_with("hu_altar") {
        return 14_000;
    }
    let w = kind.rsplit('_').next().unwrap_or(kind);
    match w {
        "big" | "m1" | "m2" | "m3" | "m4" | "ship" => 25_000,
        "house" | "house2" | "statue" | "tree" | "rock" | "bridge" | "ruin" | "arch" | "skull" | "tower" | "throne" | "stall" | "cable" | "bones" | "pier" | "forge" => 6_000,
        _ => 3_000,
    }
}
/// Трикутників у сітці.
pub fn count(m: &Gd<ArrayMesh>) -> usize {
    (0..m.get_surface_count()).map(|i| m.surface_get_array_index_len(i) as usize / 3).sum()
}
