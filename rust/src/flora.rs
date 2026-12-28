//! Рослини зблизька: пухкі крони з купок листя, трава й квіти, що довантажуються довкола героїні.
use crate::{g, wild};
use crate::terrain::{Land, WATER, edge, y};
use crate::util::*;
use crate::world::World;
use godot::classes::mesh::{ArrayType, PrimitiveType};
use godot::classes::*;
use godot::prelude::*;

/// Клітинка трави збігається з клітинкою довантаження в `far.rs`.
pub const CELL: f32 = 32.0;
const PIECE: f32 = 16.0;

/// Власний лічильник випадку: однаковий для тієї самої клітинки.
pub struct Dice(pub u64);
impl Dice {
    pub fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / 16777216.0
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.next()
    }
    pub fn pick<T: Copy>(&mut self, l: &[T]) -> T {
        l[(self.next() * l.len() as f32) as usize % l.len()]
    }
}

// ---------- сітки ----------
#[derive(Default)]
struct Sheet {
    v: Vec<Vector3>,
    n: Vec<Vector3>,
    uv: Vec<Vector2>,
    uv2: Vec<Vector2>,
    c: Vec<Color>,
    i: Vec<i32>,
}
impl Sheet {
    /// Додає поверхню; `lods` — похибка в метрах і ті самі вершини, взяті рідше.
    fn put(&self, m: &mut Gd<ArrayMesh>, lods: &[(f32, Vec<i32>)], mt: &Gd<ShaderMaterial>) {
        let mut a = VarArray::new();
        a.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
        a.set(ArrayType::VERTEX.ord() as usize, &PackedVector3Array::from(self.v.clone()).to_variant());
        a.set(ArrayType::NORMAL.ord() as usize, &PackedVector3Array::from(self.n.clone()).to_variant());
        a.set(ArrayType::TEX_UV.ord() as usize, &PackedVector2Array::from(self.uv.clone()).to_variant());
        if !self.uv2.is_empty() {
            a.set(ArrayType::TEX_UV2.ord() as usize, &PackedVector2Array::from(self.uv2.clone()).to_variant());
        }
        if !self.c.is_empty() {
            a.set(ArrayType::COLOR.ord() as usize, &PackedColorArray::from(self.c.clone()).to_variant());
        }
        a.set(ArrayType::INDEX.ord() as usize, &PackedInt32Array::from(self.i.clone()).to_variant());
        let mut d = VarDictionary::new();
        for (k, l) in lods {
            d.set(*k, &PackedInt32Array::from(l.clone()));
        }
        m.add_surface_from_arrays_ex(PrimitiveType::TRIANGLES, &a).lods(&d).done();
        let n = m.get_surface_count() - 1;
        m.surface_set_material(n, mt);
    }
}

/// Стоячі картки трави: `cards` штук, `seg` поверхів, розкидані в межах `spread`.
fn blades(cards: usize, seg: usize, spread: f32, far: usize, mt: &Gd<ShaderMaterial>) -> Gd<ArrayMesh> {
    let mut d = Dice(0x51_7C_C1B7 + cards as u64 * 977);
    let mut s = Sheet::default();
    let mut lod = vec![];
    for c in 0..cards {
        let a = c as f32 * PI / cards as f32 + d.range(-0.25, 0.25);
        let (dir, n) = (v3(a.cos(), 0.0, a.sin()), v3(-a.sin(), 0.0, a.cos()));
        let off = n * d.range(-1.0, 1.0) * spread + dir * d.range(-0.6, 0.6) * spread;
        let (h, flip, lean) = (d.range(0.82, 1.05), if c % 2 == 0 { 1.0 } else { -1.0 }, d.range(-0.16, 0.16));
        let o = s.v.len() as i32;
        for k in 0..=seg {
            let t = k as f32 / seg as f32;
            for e in [-0.5f32, 0.5] {
                s.v.push(off + dir * e * (0.9 + 0.2 * t) + n * lean * t * t + v3(0.0, h * t, 0.0));
                s.n.push(Vector3::UP);
                s.uv.push(v2(0.5 + e * flip, 1.0 - t));
            }
        }
        for k in 0..seg as i32 {
            let q = o + k * 2;
            s.i.extend([q, q + 1, q + 2, q + 1, q + 3, q + 2]);
        }
        if c < far {
            let q = o + seg as i32 * 2;
            lod.extend([o, o + 1, q, o + 1, q + 1, q]);
        }
    }
    let mut m = ArrayMesh::new_gd();
    s.put(&mut m, &[(0.026, lod)], mt);
    m
}

/// Перебудовує листя моделі: де були пласкі картки, стають пухкі купки, розвернуті до ока.
/// `n` — скільки купок зблизька; здалеку їх удев'ятеро менше, зате більші.
pub fn crown(m: &Gd<Mesh>, i: i32, n: usize, bloom: bool, mt: &Gd<ShaderMaterial>, out: &mut Gd<ArrayMesh>) {
    let a = m.surface_get_arrays(i);
    let v: PackedVector3Array = a.at(ArrayType::VERTEX.ord() as usize).to();
    let ix: PackedInt32Array = a.at(ArrayType::INDEX.ord() as usize).to();
    let (v, ix) = (v.as_slice(), ix.as_slice());
    let p: Vec<Vector3> = ix.chunks(3).map(|t| (v[t[0] as usize] + v[t[1] as usize] + v[t[2] as usize]) / 3.0).collect();
    let mid = p.iter().fold(Vector3::ZERO, |a, b| a + *b) / p.len() as f32;
    let ext = p.iter().fold(v3(0.1, 0.1, 0.1), |a, b| a.coord_max((*b - mid).abs()));
    // рівномірна вибірка: щоразу найдальша від уже взятих
    let mut near = vec![f32::MAX; p.len()];
    let mut order = vec![0usize];
    let mut gap = vec![];
    while order.len() < n.min(p.len()) {
        let q = p[*order.last().unwrap()];
        let mut best = (0, 0.0);
        for (k, e) in p.iter().enumerate() {
            near[k] = near[k].min(e.distance_squared_to(q));
            if near[k] > best.1 {
                best = (k, near[k]);
            }
        }
        gap.push(best.1.sqrt());
        order.push(best.0);
    }
    let reach = ext.length() * 0.42;
    let mut s = Sheet::default();
    let mut d = Dice(0xA5A5_1234 + n as u64);
    let mut lods: Vec<Vec<i32>> = vec![];
    for cnt in [order.len(), order.len() / 3, order.len() / 9] {
        let r = gap[(cnt - 1).min(gap.len() - 1)];
        let mut idx = vec![];
        for k in order.iter().take(cnt) {
            let c = p[*k];
            // назовні від сусіднього листя, трохи від середини крони, трохи вгору
            let (mut sum, mut w) = (Vector3::ZERO, 0.0);
            for e in p.iter().step_by(3).filter(|e| e.distance_to(c) < reach) {
                sum += *e;
                w += 1.0;
            }
            let own = (c - if w > 0.0 { sum / w } else { mid }) / reach;
            let all = (c - mid) / ext;
            let nn = (own * 1.6 + all * 0.8 + v3(0.0, 0.25, 0.0)).normalized_or_zero();
            let ao = (0.12 + own.length() * 0.95 + all.length() * 0.32 + all.y * 0.18).clamp(0.0, 1.0);
            let size = r * d.range(2.35, 3.1);
            let cell = if bloom && d.next() < 0.45 { 3 } else { (d.next() * 3.0) as i32 % 3 };
            let (cx, cy) = ((cell % 2) as f32 * 0.5, (cell / 2) as f32 * 0.5);
            let (o, rnd, flip) = (s.v.len() as i32, d.next(), if d.next() < 0.5 { 1.0 } else { -1.0 });
            for (x, y) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                s.v.push(c);
                s.n.push(nn);
                s.uv.push(v2(cx + 0.25 + x * flip * 0.248, cy + 0.25 - y * 0.248));
                s.uv2.push(v2(x, y));
                s.c.push(rgba(ao, rnd, (size / 4.0).min(1.0), 1.0));
            }
            idx.extend([o, o + 2, o + 1, o, o + 3, o + 2]);
        }
        lods.push(idx);
    }
    s.i = lods.remove(0);
    let l: Vec<(f32, Vec<i32>)> = [0.05, 0.13].into_iter().zip(lods).collect();
    s.put(out, &l, mt);
}

// ---------- трава ----------
/// Де росте: на сухому, при самій воді чи будь-де.
#[derive(Clone, Copy, PartialEq)]
enum At {
    Dry,
    Wet,
}
/// Вид трави: стовпчики карти, скільки на клітинку, ширина, висота, сухість, краї («core» — середина землі), місце, купчастість.
struct Herb {
    cols: &'static [u8],
    n: usize,
    w: (f32, f32),
    h: (f32, f32),
    dry: (f32, f32),
    zones: &'static [&'static str],
    at: At,
    clump: f32,
}
const fn herb(cols: &'static [u8], n: usize, w: (f32, f32), h: (f32, f32), dry: (f32, f32), zones: &'static [&'static str], at: At, clump: f32) -> Herb {
    Herb { cols, n, w, h, dry, zones, at, clump }
}
use At::*;
/// Усі краї землі.
const ANY: &[&str] = &["*"];
/// Густий низький килим біля ніг: скільки на клітинку й де.
fn carpet(l: Land) -> Option<Herb> {
    Some(match l {
        Land::Home => herb(&[0, 1, 0, 1, 12], 3300, (0.75, 1.15), (0.14, 0.34), (0.0, 0.35), &["core", "base", "meadow", "birch", "lake", "flowers", "autumn", "pine", "stones"], Dry, 0.25),
        Land::Bog => herb(&[0, 1, 12], 2300, (0.7, 1.1), (0.14, 0.36), (0.0, 0.4), &["core", "base", "moss", "flowers", "lake", "shroom", "reeds"], Dry, 0.45),
        Land::City => herb(&[0, 1], 900, (0.6, 0.95), (0.10, 0.24), (0.1, 0.6), &["core", "base", "orchard", "meadow", "pine", "stones", "dead"], Dry, 0.75),
        Land::Snow => herb(&[0, 1, 12], 2900, (0.7, 1.1), (0.14, 0.32), (0.0, 0.3), &["spring"], Dry, 0.3),
        Land::Sand => herb(&[0, 1], 2900, (0.7, 1.1), (0.16, 0.36), (0.0, 0.35), &["oasis"], Dry, 0.35),
        Land::Wild(_) => return wild::lawn(l).and_then(|s| match s {
            "none" | "dry" => None,
            "patch" => Some(herb(&[0, 1, 12], 2200, (0.6, 1.0), (0.1, 0.26), (0.0, 0.3), ANY, Dry, 1.05)),
            "glow" => Some(herb(&[0, 1, 12], 1500, (0.7, 1.1), (0.12, 0.3), (0.0, 0.1), ANY, Dry, 0.6)),
            "steppe" => Some(herb(&[0, 1], 2300, (0.7, 1.15), (0.16, 0.4), (0.5, 0.95), ANY, Dry, 0.5)),
            _ => Some(herb(&[0, 1, 0, 12], 3000, (0.75, 1.15), (0.14, 0.36), (0.0, 0.15), ANY, Dry, 0.3)),
        }),
        Land::Crypt => return None,
    })
}
/// Окремі пучки: вищі стебла, колоски, квіти, очерет.
fn herbs(l: Land) -> &'static [Herb] {
    const GREEN: &[&str] = &["core", "base", "meadow", "birch", "lake", "flowers"];
    const HOME: &[Herb] = &[
        herb(&[2, 3], 900, (0.5, 0.9), (0.34, 0.62), (0.0, 0.5), &["core", "base", "meadow", "birch", "lake", "flowers", "autumn"], Dry, 0.6),
        herb(&[2, 3], 330, (0.45, 0.8), (0.3, 0.5), (0.1, 0.6), &["pine", "stones"], Dry, 0.6),
        herb(&[4, 5], 260, (0.5, 0.8), (0.5, 0.85), (0.1, 0.7), GREEN, Dry, 0.9),
        herb(&[4, 4, 5], 420, (0.5, 0.8), (0.55, 0.95), (0.3, 0.9), &["meadow", "autumn"], Dry, 0.6),
        herb(&[8], 60, (0.45, 0.65), (0.36, 0.55), (0.0, 0.2), GREEN, Dry, 1.0),
        herb(&[10], 45, (0.45, 0.65), (0.4, 0.62), (0.0, 0.2), GREEN, Dry, 1.0),
        herb(&[11], 60, (0.4, 0.6), (0.3, 0.46), (0.0, 0.2), GREEN, Dry, 1.0),
        herb(&[9], 26, (0.45, 0.65), (0.38, 0.58), (0.0, 0.2), GREEN, Dry, 1.05),
        herb(&[8, 9, 10, 11, 15], 520, (0.45, 0.7), (0.36, 0.62), (0.0, 0.2), &["flowers"], Dry, 0.75),
        herb(&[15], 70, (0.5, 0.8), (0.3, 0.45), (0.0, 0.2), &["pine", "stones", "autumn"], Dry, 1.0),
        herb(&[6, 7, 7], 900, (0.6, 1.0), (0.8, 1.45), (0.1, 0.6), &["core", "base", "meadow", "birch", "lake", "flowers", "autumn", "pine", "stones"], Wet, 0.75),
        herb(&[13, 14], 260, (0.4, 0.7), (0.2, 0.42), (0.6, 1.0), &["burnt"], Dry, 0.7),
    ];
    const CITY: &[Herb] = &[
        herb(&[2, 3, 13], 260, (0.4, 0.7), (0.2, 0.46), (0.4, 1.0), &["core", "base", "meadow", "stones", "pine", "dead", "quarter"], Dry, 0.85),
        herb(&[4, 5, 14], 90, (0.4, 0.7), (0.35, 0.6), (0.5, 1.0), &["core", "base", "meadow", "orchard", "dead"], Dry, 0.95),
        herb(&[2, 3], 520, (0.45, 0.8), (0.28, 0.5), (0.1, 0.5), &["orchard", "meadow"], Dry, 0.6),
        herb(&[15, 8], 60, (0.4, 0.6), (0.3, 0.46), (0.0, 0.3), &["orchard", "meadow"], Dry, 1.0),
    ];
    const SNOW: &[Herb] = &[
        herb(&[13, 14, 14], 130, (0.4, 0.8), (0.28, 0.6), (0.6, 1.0), &["core", "base", "taiga", "stones", "dead", "lake"], Dry, 0.85),
        herb(&[2, 3], 620, (0.5, 0.8), (0.3, 0.55), (0.0, 0.4), &["spring"], Dry, 0.6),
        herb(&[8, 11, 10, 15], 260, (0.4, 0.65), (0.3, 0.5), (0.0, 0.2), &["spring"], Dry, 0.85),
    ];
    const SAND: &[Herb] = &[
        herb(&[13, 13, 14], 120, (0.4, 0.8), (0.24, 0.55), (0.6, 1.0), &["core", "base", "dunes", "stones", "burnt", "glass"], Dry, 0.85),
        herb(&[2, 3, 7], 800, (0.5, 0.9), (0.4, 0.75), (0.0, 0.4), &["oasis"], Dry, 0.6),
        herb(&[9, 11, 15], 160, (0.4, 0.65), (0.35, 0.55), (0.0, 0.2), &["oasis"], Dry, 0.95),
        herb(&[6, 7], 900, (0.6, 1.0), (0.9, 1.6), (0.0, 0.5), &["oasis", "base", "dunes"], Wet, 0.6),
    ];
    const BOG: &[Herb] = &[
        herb(&[6, 7, 7], 1500, (0.6, 1.05), (0.85, 1.7), (0.1, 0.8), &["core", "base", "reeds", "lake", "moss", "dead", "shroom", "flowers"], Wet, 0.6),
        herb(&[7, 7, 6], 900, (0.6, 1.05), (0.9, 1.8), (0.2, 0.9), &["reeds"], Dry, 0.55),
        herb(&[2, 3], 620, (0.5, 0.9), (0.36, 0.7), (0.1, 0.6), &["core", "base", "moss", "flowers", "lake", "shroom", "reeds"], Dry, 0.65),
        herb(&[5, 15], 110, (0.5, 0.8), (0.4, 0.7), (0.0, 0.5), &["core", "base", "moss", "dead"], Dry, 1.0),
        herb(&[8, 10, 11], 420, (0.45, 0.7), (0.36, 0.6), (0.0, 0.2), &["flowers"], Dry, 0.8),
        herb(&[13, 14], 200, (0.4, 0.7), (0.3, 0.55), (0.5, 1.0), &["dead"], Dry, 0.7),
    ];
    // нові землі: свої набори, барву кінчикам дає сама земля
    const WHITE: &[Herb] = &[
        herb(&[2, 3], 1100, (0.5, 0.9), (0.4, 0.8), (0.0, 0.2), ANY, Dry, 0.5),
        herb(&[4, 5, 14], 460, (0.5, 0.8), (0.55, 1.0), (0.2, 0.6), ANY, Dry, 0.75),
        herb(&[15, 11], 60, (0.4, 0.6), (0.3, 0.5), (0.0, 0.1), ANY, Dry, 1.0),
    ];
    const SILVER: &[Herb] = &[
        herb(&[2, 3], 800, (0.5, 0.9), (0.34, 0.62), (0.0, 0.1), ANY, Dry, 0.55),
        herb(&[10, 11, 15], 260, (0.45, 0.7), (0.36, 0.6), (0.0, 0.1), ANY, Dry, 0.9),
        herb(&[8, 9], 90, (0.45, 0.65), (0.36, 0.55), (0.0, 0.1), ANY, Dry, 1.0),
        herb(&[6, 7], 600, (0.6, 1.0), (0.7, 1.3), (0.0, 0.3), ANY, Wet, 0.7),
    ];
    const STEPPE: &[Herb] = &[
        herb(&[2, 3, 13], 900, (0.5, 0.9), (0.4, 0.8), (0.5, 1.0), ANY, Dry, 0.6),
        herb(&[4, 4, 5], 620, (0.5, 0.85), (0.6, 1.15), (0.6, 1.0), ANY, Dry, 0.65),
        herb(&[9, 15], 40, (0.4, 0.6), (0.35, 0.55), (0.2, 0.6), ANY, Dry, 1.0),
    ];
    const DRY: &[Herb] = &[herb(&[13, 13, 14], 170, (0.4, 0.8), (0.24, 0.6), (0.7, 1.0), ANY, Dry, 0.85)];
    const PATCH: &[Herb] = &[
        herb(&[2, 3], 520, (0.45, 0.8), (0.24, 0.5), (0.0, 0.4), ANY, Dry, 1.05),
        herb(&[8, 11, 15], 120, (0.4, 0.6), (0.28, 0.44), (0.0, 0.2), ANY, Dry, 1.1),
    ];
    const GLOW: &[Herb] = &[
        herb(&[15, 11, 10], 260, (0.4, 0.7), (0.3, 0.6), (0.0, 0.0), ANY, Dry, 0.85),
        herb(&[2, 3], 420, (0.45, 0.8), (0.24, 0.5), (0.0, 0.1), ANY, Dry, 0.7),
        herb(&[7, 7], 500, (0.6, 1.0), (0.7, 1.3), (0.0, 0.2), ANY, Wet, 0.7),
    ];
    const COAST: &[Herb] = &[
        herb(&[2, 3], 520, (0.5, 0.85), (0.34, 0.65), (0.2, 0.7), ANY, Dry, 0.75),
        herb(&[4, 5], 300, (0.5, 0.8), (0.5, 0.95), (0.3, 0.8), ANY, Dry, 0.85),
        herb(&[15, 8], 50, (0.4, 0.6), (0.3, 0.45), (0.0, 0.2), ANY, Dry, 1.0),
    ];
    const CLOUD: &[Herb] = &[
        herb(&[2, 3], 600, (0.5, 0.85), (0.3, 0.55), (0.0, 0.15), ANY, Dry, 0.6),
        herb(&[8, 9, 10, 11, 15], 420, (0.45, 0.7), (0.34, 0.58), (0.0, 0.1), ANY, Dry, 0.75),
    ];
    match l {
        Land::Home => HOME,
        Land::City => CITY,
        Land::Snow => SNOW,
        Land::Sand => SAND,
        Land::Bog => BOG,
        Land::Wild(_) => match wild::lawn(l).unwrap_or("none") {
            "white" => WHITE,
            "silver" => SILVER,
            "steppe" => STEPPE,
            "dry" => DRY,
            "patch" => PATCH,
            "glow" => GLOW,
            "coast" => COAST,
            "cloud" => CLOUD,
            _ => &[],
        },
        Land::Crypt => &[],
    }
}

/// Скільки копій з насіяних видно й до якої відстані: килим і пучки, за якістю.
const SHARE: [f32; 3] = [0.34, 0.7, 1.0];
const NEAR: [f32; 3] = [16.0, 25.0, 36.0];
const FAR: [f32; 3] = [30.0, 48.0, 70.0];

pub struct Turf {
    carpet: Gd<ArrayMesh>,
    tuft: Gd<ArrayMesh>,
    mats: [Gd<ShaderMaterial>; 2],
    dens: Gd<FastNoiseLite>,
}
/// Одна клітинка насіяного: рядки для MultiMesh.
type Rows = Vec<[f32; 20]>;

impl World {
    /// Матеріали й сітки трави цієї землі.
    pub fn turf(&mut self) -> Turf {
        let mats = [0, 1].map(|_| {
            let mut m = shader("grass");
            m.set_shader_parameter("tex", &res::<Texture2D>("res://assets/nature/Turf.png").to_variant());
            if self.land.wild() {
                wild::blades(&mut m, self.land);
                m.set_shader_parameter("noise", &self.t.ground.get_shader_parameter("noise"));
            } else {
                for k in ["noise", "paved", "snow", "bog", "sand"] {
                    m.set_shader_parameter(k, &self.t.ground.get_shader_parameter(k));
                }
            }
            m
        });
        let mut dens = FastNoiseLite::new_gd();
        dens.set_seed(17);
        dens.set_frequency(0.055);
        dens.set_fractal_octaves(2);
        Turf { carpet: blades(5, 1, 0.42, 2, &mats[0]), tuft: blades(3, 2, 0.12, 2, &mats[1]), mats, dens }
    }
    /// Чи може тут рости трава; повертає множник розміру.
    fn grassy(&self, x: f32, z: f32, near: &[[f32; 3]], at: At) -> Option<f32> {
        let (road, h) = (self.t.road(x, z), y(x, z));
        let mut k = 1.0;
        match at {
            Wet => {
                if !(WATER - 0.45..WATER + 0.75).contains(&h) || self.land == Land::Home && self.t.river(x, z) > 11.0 {
                    return None;
                }
            }
            Dry => {
                let shore = match self.land {
                    // під стінами й на урвищах трава рідшає
                    Land::Wild(_) => (h - 0.35).min(9.0 - self.t.open(x, z)),
                    Land::Bog => h - 0.12,
                    Land::Home | Land::Sand => (h - 0.22).min((self.t.river(x, z) - 5.6) * 0.4),
                    Land::Snow => (self.t.river(x, z) - 8.5) * 0.4,
                    _ => 1.0,
                };
                if shore < 0.0 || self.t.ash(x, z) > 0.5 {
                    return None;
                }
                k *= ss(0.0, 0.7, shore) * 0.6 + 0.4;
                k *= 1.0 - ss(0.1, 0.5, self.t.ash(x, z)) * 0.6;
            }
        }
        // річковий берег крутий, та очерету це не заважає
        if road < 1.9 || self.t.normal(x, z).y < if at == Wet { 0.55 } else { 0.82 } {
            return None;
        }
        // у містечках утоптано
        if x.abs().max(z.abs()) < 101.0 && !self.land.wild() {
            let (cx, cz, r) = match self.land {
                Land::Home => (-30.0, 22.0, 16.0),
                Land::Bog => (-26.0, 56.0, 14.0),
                Land::Sand => (-28.0, 59.0, 9.0),
                _ => (0.0, 0.0, -9.0),
            };
            let d = dist2(x, z, cx, cz) - r;
            if d < 0.0 {
                return None;
            }
            k *= 0.5 + 0.5 * ss(0.0, 5.0, d);
        }
        if near.iter().any(|b| dist2(x, z, b[0], b[1]) < b[2] + if b[2] == 0.7 { 0.45 } else { -0.05 }) {
            return None;
        }
        Some(k * (0.45 + 0.55 * ss(1.9, 3.8, road)))
    }
    /// Сіє одну клітинку. Порядок випадковий, тож менша густота — просто перші копії.
    pub fn sow_turf(&self, c: (i32, i32)) -> Vec<Gd<Node3D>> {
        let Some(t) = &self.stream.turf else { return vec![] };
        let mut out = vec![];
        let (ox, oz) = (c.0 as f32 * CELL, c.1 as f32 * CELL);
        let near: Vec<[f32; 3]> = self.blockers.iter().copied().filter(|b| b[0] > ox - 4.0 && b[0] < ox + CELL + 4.0 && b[1] > oz - 4.0 && b[1] < oz + CELL + 4.0).collect();
        let kinds = carpet(self.land).into_iter().map(|h| (0, h)).collect::<Vec<_>>();
        let mut rows: [HashCells; 2] = Default::default();
        let mut seed = |k: usize, lay: usize, h: &Herb| {
            let mut d = Dice(((c.0 + 4096) as u64) << 32 | ((c.1 + 4096) as u64) << 8 | (k as u64 + 41));
            (0..4).for_each(|_| {
                d.next();
            });
            for _ in 0..h.n {
                let (x, z) = (ox + d.next() * CELL, oz + d.next() * CELL);
                let (turn, wide, tall, rnd, dry, chance) = (d.next() * TAU, d.range(h.w.0, h.w.1), d.range(h.h.0, h.h.1), d.next(), d.range(h.dry.0, h.dry.1), d.next());
                let col = d.pick(h.cols);
                let m = x.abs().max(z.abs());
                if m > edge() + 4.0 {
                    continue;
                }
                // кожен вид тримається своїх плям
                let n = t.dens.get_noise_2d(x + k as f32 * 131.0, z - k as f32 * 77.0) * 1.25 + 0.5;
                if chance > 1.0 - h.clump + h.clump * ss(0.3, 0.7, n) {
                    continue;
                }
                let zone = if self.land.wild() { "*" } else if m < 105.0 { "core" } else { self.t.zone(x, z) };
                if !h.zones.contains(&zone) {
                    // оаза довкола криниць у піщаному селищі
                    if !(self.land == Land::Sand && zone == "core" && h.zones[0] == "oasis" && h.at == Dry && crate::sand::PALMS.iter().any(|q| dist2(x, z, q[0], q[1]) < 5.5 + rnd)) {
                        continue;
                    }
                }
                let Some(k) = self.grassy(x, z, &near, h.at) else { continue };
                let b = Basis::from_axis_angle(Vector3::UP, turn);
                // пучок хилиться за схилом
                let up = (Vector3::UP + self.t.normal(x, z) * 1.2).normalized();
                let (bx, bz) = (b * v3(wide * (0.6 + 0.4 * k), 0.0, 0.0), b * v3(0.0, 0.0, wide * (0.6 + 0.4 * k)));
                let (bx, bz) = (bx - up * bx.dot(up), bz - up * bz.dot(up));
                let by = up * tall * k * (0.8 + 0.4 * ss(0.25, 0.75, n));
                let (px, pz) = ((x / PIECE).floor(), (z / PIECE).floor());
                let o = v3(x - (px + 0.5) * PIECE, y(x, z) - 0.015, z - (pz + 0.5) * PIECE);
                let q = self.t.tint_at(x, z);
                rows[lay].entry((px as i32, pz as i32)).or_default().push([bx.x, by.x, bz.x, o.x, bx.y, by.y, bz.y, o.y, bx.z, by.z, bz.z, o.z, col as f32 * 16.0 / 255.0, rnd, dry, 1.0, q[0], q[1], q[2], q[3]]);
            }
        };
        for (k, h) in &kinds {
            seed(*k, 0, h);
        }
        for (k, h) in herbs(self.land).iter().enumerate() {
            seed(k + 1, 1, h);
        }
        let q = g::cfg().look();
        for (lay, cells) in rows.into_iter().enumerate() {
            for (p, mut l) in cells {
                // види перемішані, щоб рідша трава не втрачала котрогось із них
                let mut d = Dice(0x7777 + ((p.0 + 999) as u64) * 4001 + (p.1 + 999) as u64);
                for i in (1..l.len()).rev() {
                    l.swap(i, (d.next() * (i + 1) as f32) as usize % (i + 1));
                }
                let mut mm = MultiMesh::new_gd();
                mm.set_transform_format(multi_mesh::TransformFormat::TRANSFORM_3D);
                mm.set_use_colors(true);
                mm.set_use_custom_data(true);
                mm.set_mesh(if lay == 0 { &t.carpet } else { &t.tuft });
                mm.set_instance_count(l.len() as i32);
                mm.set_buffer(&PackedFloat32Array::from(l.concat()));
                let mut m = MultiMeshInstance3D::new_alloc();
                m.set_multimesh(&mm);
                m.set_position(v3((p.0 as f32 + 0.5) * PIECE, 0.0, (p.1 as f32 + 0.5) * PIECE));
                m.set_meta("lay", &(lay as i32).to_variant());
                no_shadow(&mut m);
                thin(&mut m, lay, q);
                self.grass.clone().add_child(&m);
                out.push(m.upcast());
            }
        }
        out
    }
    /// Якість для рослин і води: густота, дальність, повна чи легка вода.
    pub fn flora_quality(&mut self, q: usize) {
        if let Some(t) = &mut self.stream.turf {
            t.mats[0].set_shader_parameter("reach", &NEAR[q].to_variant());
            t.mats[1].set_shader_parameter("reach", &FAR[q].to_variant());
        }
        for n in self.grass.get_children().iter_shared() {
            let mut n = n.cast::<GeometryInstance3D>();
            if n.has_meta("lay") {
                let lay: i32 = n.get_meta("lay").to();
                thin(&mut n.cast(), lay as usize, q);
            } else {
                n.set_visibility_range_end(FAR[q]);
            }
        }
        if let Some(mut m) = self.t.water.clone() {
            let own = self.def.wild.as_ref().map_or("water", |d| d.liquid.as_str());
            if own == "water" {
                m.set_shader(&res::<Shader>(&format!("res://shaders/{}.gdshader", if q == 0 { "water_lite" } else { "water" })));
            }
        }
    }
    /// Де героїня: трава розступається, вода розходиться колами.
    pub fn brush(&mut self, p: Vector3) {
        if let Some(t) = &mut self.stream.turf {
            for m in &mut t.mats {
                m.set_shader_parameter("hero", &p.to_variant());
            }
        }
        if let Some(mut m) = self.t.water.clone() {
            let w = ((WATER + 0.05 - p.y) * 3.0).clamp(0.0, 1.0);
            m.set_shader_parameter("hero", &Vector4::new(p.x, p.y, p.z, w).to_variant());
        }
    }
}
type HashCells = std::collections::HashMap<(i32, i32), Rows>;
fn thin(m: &mut Gd<MultiMeshInstance3D>, lay: usize, q: usize) {
    if let Some(mut mm) = m.get_multimesh() {
        let n = mm.get_instance_count();
        mm.set_visible_instance_count((n as f32 * SHARE[q]).ceil() as i32);
    }
    // до середини клітинки ближче, ніж до її дальнього краю
    m.set_visibility_range_end(if lay == 0 { NEAR[q] } else { FAR[q] } + 9.0);
}
