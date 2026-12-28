//! Рельєф земель: висоти, дороги, річка, поверхня. Форму нових земель рахує `wild.rs` із даних.
use crate::util::*;
use godot::classes::mesh::PrimitiveType;
use godot::classes::*;
use godot::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

/// Половина сторони перших земель: 512 м у кожен бік. Нові беруть розмір із даних.
const WIDE: i32 = 512;
/// За стільки метрів до краю ходити вже не можна: там гори.
const RIM: f32 = 24.0;
/// Клаптик поверхні: 64 м.
const C: usize = 64;
pub const WATER: f32 = -0.15;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Land {
    Home,
    City,
    Crypt,
    Snow,
    Bog,
    Sand,
    /// Земля з даних: номер у `wild::NEW`.
    Wild(u8),
}
impl Land {
    /// Чий набір неба, звуків, каміння й живності бере земля.
    pub fn base(self) -> Land {
        match self {
            Land::Wild(k) => crate::wild::base(k),
            l => l,
        }
    }
    pub fn wild(self) -> bool {
        matches!(self, Land::Wild(_))
    }
    /// Стале число землі для лічильників випадку.
    pub fn num(self) -> i32 {
        match self {
            Land::Home => 0,
            Land::City => 1,
            Land::Crypt => 2,
            Land::Snow => 3,
            Land::Bog => 4,
            Land::Sand => 5,
            Land::Wild(k) => 6 + k as i32,
        }
    }
    pub fn id(self) -> &'static str {
        match self {
            Land::Wild(k) => crate::wild::NEW[k as usize],
            Land::Home => "home",
            Land::City => "city",
            Land::Crypt => "crypt",
            Land::Snow => "snow",
            Land::Bog => "bog",
            Land::Sand => "sand",
        }
    }
    pub fn of(id: &str) -> Land {
        match id {
            "city" => Land::City,
            "crypt" => Land::Crypt,
            "snow" => Land::Snow,
            "bog" => Land::Bog,
            "sand" => Land::Sand,
            _ => crate::wild::NEW.iter().position(|q| *q == id).map_or(Land::Home, |k| Land::Wild(k as u8)),
        }
    }
}

/// Рівні майданчики: x, z, радіус, спад, висота.
const FLATS: &[[f32; 5]] = &[[-30.0, 22.0, 25.0, 16.0, 3.4], [0.0, 84.0, 9.0, 12.0, 4.0], [56.0, 46.0, 17.0, 15.0, 4.2], [-22.0, -84.0, 24.0, 24.0, 9.5], [18.0, -43.0, 13.0, 12.0, 2.0], [-86.0, -4.0, 8.0, 12.0, 6.0], [-64.0, 60.0, 17.0, 14.0, 4.4], [50.0, 8.0, 13.0, 11.0, 4.0], [-66.0, -78.0, 13.0, 12.0, 6.5], [30.0, 66.0, 7.0, 8.0, 4.2], [84.0, -62.0, 14.0, 12.0, 4.6]];
pub const SNOW_FLATS: &[[f32; 5]] = &[[0.0, 94.0, 12.0, 12.0, 4.0], [-28.0, 60.0, 21.0, 14.0, 4.5], [36.0, 62.0, 8.0, 9.0, 5.0], [0.0, 28.0, 17.0, 10.0, 5.5], [-60.0, -4.0, 20.0, 12.0, 2.5], [58.0, -4.0, 17.0, 10.0, 8.0], [0.0, -28.0, 18.0, 10.0, 7.0], [0.0, -60.0, 24.0, 12.0, 8.0], [0.0, -92.0, 22.0, 9.0, 10.2], [80.0, 44.0, 14.0, 11.0, 7.0]];
pub const BOG_FLATS: &[[f32; 5]] = &[[0.0, 94.0, 11.0, 10.0, 1.5], [-26.0, 57.0, 19.0, 11.0, 1.3], [36.0, 60.0, 8.0, 8.0, 1.6], [0.0, 24.0, 16.0, 8.0, 0.95], [-60.0, -6.0, 16.0, 9.0, 1.2], [56.0, -6.0, 13.0, 9.0, 1.9], [0.0, -70.0, 21.0, 9.0, 0.9]];
pub const SAND_FLATS: &[[f32; 5]] = &[[0.0, 94.0, 12.0, 12.0, 4.0], [-28.0, 60.0, 22.0, 14.0, 4.2], [36.0, 62.0, 8.0, 9.0, 4.6], [0.0, 26.0, 17.0, 10.0, 4.6], [-60.0, -4.0, 18.0, 12.0, 3.6], [58.0, -4.0, 16.0, 10.0, 5.6], [0.0, -28.0, 18.0, 10.0, 5.6], [0.0, -60.0, 24.0, 12.0, 6.4], [0.0, -94.0, 23.0, 10.0, 7.4], [80.0, 44.0, 14.0, 11.0, 4.8]];
const BOG_ROADS: &[Line] = &[&[[0.0, 96.0], [-4.0, 76.0], [-14.0, 62.0], [-9.0, 46.0], [0.0, 26.0], [2.0, 4.0], [-3.0, -20.0], [0.0, -48.0], [0.0, -68.0]], &[[-14.0, 62.0], [10.0, 66.0], [34.0, 60.0]], &[[2.0, 4.0], [-22.0, 4.0], [-44.0, -4.0], [-58.0, -6.0]], &[[2.0, 4.0], [26.0, 6.0], [44.0, -2.0], [54.0, -4.0]]];
type Line = &'static [[f32; 2]];
const SNOW_ROADS: &[Line] = &[&[[0.0, 96.0], [-4.0, 76.0], [-14.0, 62.0], [-8.0, 46.0], [0.0, 28.0], [0.0, 4.0], [0.0, -14.0], [0.0, -44.0], [0.0, -90.0]], &[[-14.0, 62.0], [10.0, 66.0], [34.0, 62.0]], &[[0.0, 8.0], [-18.0, 2.0], [-42.0, -4.0]], &[[0.0, 8.0], [22.0, 4.0], [44.0, -4.0]]];
const ROADS: &[Line] = &[&[[2.0, 88.0], [-3.0, 66.0], [-8.0, 48.0], [-22.0, 32.0], [-18.0, 14.0], [2.0, -2.0], [18.0, -10.0], [18.0, -31.0], [8.0, -52.0], [-14.0, -64.0], [-22.0, -80.0]], &[[-8.0, 48.0], [16.0, 54.0], [38.0, 48.0], [54.0, 46.0]], &[[-22.0, 32.0], [-36.0, 24.0], [-48.0, 18.0]]];
const RIVER: Line = &[[-540.0, -170.0], [-420.0, -150.0], [-300.0, -116.0], [-200.0, -92.0], [-140.0, -66.0], [-92.0, -44.0], [-46.0, -30.0], [-6.0, -25.0], [18.0, -21.0], [46.0, -14.0], [86.0, -20.0], [140.0, -36.0], [210.0, -60.0], [300.0, -74.0], [420.0, -110.0], [540.0, -95.0]];
/// Уступи міста: z, висота, сходи (x, півширина).
pub const CITY_STEPS: &[(f32, f32, &[[f32; 2]])] = &[(-12.0, 2.1, &[[0.0, 5.0], [12.5, 1.9], [-27.0, 3.0]]), (-38.0, 2.1, &[[0.0, 5.0], [27.0, 3.0]])];

pub struct Terrain {
    pub land: Land,
    /// Половина сторони в метрах і скільки вузлів сітки вздовж сторони.
    pub h: i32,
    pub(crate) n: usize,
    /// Нові землі: відстань до краю прохідного місця, від'ємна всередині.
    pub gap: Vec<f32>,
    /// Помости й мости над землею.
    pub decks: Vec<crate::wild::Deck>,
    pub(crate) hm: Vec<f32>,
    pub(crate) road: Vec<f32>,
    pub(crate) riv: Vec<f32>,
    /// Край кожної клітинки та її відтінок.
    pub(crate) zone: Vec<u8>,
    pub(crate) tint: Vec<[f32; 4]>,
    pub ground: Gd<ShaderMaterial>,
    pub water: Option<Gd<ShaderMaterial>>,
}
/// Краєвид: відтінок ґрунту із силою, розмах горбів, підйом.
fn look(kind: &str) -> ([f32; 4], f32, f32) {
    match kind {
        "autumn" => ([0.34, 0.2, 0.06, 0.62], 1.1, 0.4),
        "pine" | "taiga" => ([0.1, 0.14, 0.06, 0.5], 1.9, 3.0),
        "flowers" => ([0.24, 0.34, 0.1, 0.45], 0.7, 0.0),
        "burnt" => ([0.1, 0.09, 0.09, 0.85], 1.2, 0.3),
        "stones" => ([0.32, 0.3, 0.27, 0.75], 2.1, 1.6),
        "lake" => ([0.16, 0.26, 0.09, 0.4], 0.55, -0.4),
        "birch" => ([0.3, 0.34, 0.1, 0.5], 1.0, 0.6),
        "meadow" => ([0.32, 0.3, 0.12, 0.45], 0.6, 0.0),
        "quarter" => ([0.2, 0.2, 0.22, 0.6], 0.35, 0.0),
        "orchard" => ([0.13, 0.2, 0.09, 0.5], 0.6, 0.2),
        "dead" => ([0.17, 0.15, 0.13, 0.7], 1.3, 0.6),
        "ice" => ([0.36, 0.56, 0.7, 0.55], 0.35, -0.6),
        "spring" => ([0.2, 0.27, 0.12, 0.92], 0.8, 0.0),
        "shroom" => ([0.17, 0.12, 0.2, 0.6], 1.2, 0.5),
        "reeds" => ([0.22, 0.22, 0.07, 0.5], 0.7, -0.25),
        "dunes" => ([0.5, 0.36, 0.17, 0.35], 2.3, 1.5),
        "salt" => ([0.72, 0.7, 0.66, 0.85], 0.2, -0.8),
        "oasis" => ([0.16, 0.25, 0.07, 0.85], 0.45, -0.8),
        "glass" => ([0.13, 0.2, 0.2, 0.75], 0.7, 0.2),
        "moss" => ([0.08, 0.18, 0.05, 0.7], 1.5, 0.8),
        _ => ([0.0, 0.0, 0.0, 0.0], 1.0, 0.0),
    }
}
thread_local!(static CUR: RefCell<Option<Rc<Terrain>>> = const { RefCell::new(None) });
/// Відпустити землю, доки рушій ще працює.
pub fn drop_all() {
    let old = CUR.with(|c| c.borrow_mut().take());
    drop(old);
}
/// Земля, на якій зараз стоїть гра.
pub fn ground() -> Rc<Terrain> {
    CUR.with(|c| c.borrow().clone()).expect("землю ще не створено")
}
/// Далі від середини ходити не можна.
pub fn edge() -> f32 {
    ground().edge()
}
/// Половина сторони поточної землі.
pub fn half() -> f32 {
    ground().h as f32
}
/// Висота, на якій стоїть той, хто зараз на `p`: поміст під ногами або земля.
pub fn footing(p: Vector3) -> f32 {
    ground().footing(p)
}
/// Висота поверхні.
pub fn y(x: f32, z: f32) -> f32 {
    ground().height(x, z)
}
pub fn on(x: f32, z: f32) -> Vector3 {
    v3(x, y(x, z), z)
}

/// Відстань до найближчої з ліній для кожної клітинки (у межах `reach`).
pub(crate) fn near(lines: &[&[[f32; 2]]], reach: i32, h: i32) -> Vec<f32> {
    let n = h as usize * 2 + 1;
    let mut out = vec![99.0; n * n];
    for l in lines {
        let mut c = Curve2D::new_gd();
        for i in 0..l.len() {
            let p = |i: usize| v2(l[i][0], l[i][1]);
            let t = (p((i + 1).min(l.len() - 1)) - p(i.saturating_sub(1))) / 6.0;
            c.add_point_ex(p(i)).in_(-t).out(t).done();
        }
        c.set_bake_interval(1.5);
        for q in c.get_baked_points().as_slice() {
            let (cx, cz) = (q.x.round() as i32 + h, q.y.round() as i32 + h);
            for z in (cz - reach).max(0)..=(cz + reach).min(n as i32 - 1) {
                for x in (cx - reach).max(0)..=(cx + reach).min(n as i32 - 1) {
                    let d = v2((x - h) as f32, (z - h) as f32).distance_to(*q);
                    let i = z as usize * n + x as usize;
                    out[i] = d.min(out[i]);
                }
            }
        }
    }
    out
}
pub(crate) fn noise(seed: i32, freq: f32, oct: i32) -> impl Fn(f32, f32) -> f32 {
    let mut n = FastNoiseLite::new_gd();
    n.set_seed(seed);
    n.set_frequency(freq);
    n.set_fractal_octaves(oct);
    move |x, z| n.get_noise_2d(x, z)
}

impl Terrain {
    /// Рахує висоти, додає поверхню й тіло для зіткнень у `root` і робить цю землю поточною.
    pub fn build(land: Land, root: &mut Gd<Node3D>) -> Rc<Terrain> {
        let def = &crate::db::db().lands[land.id()];
        let nt = crate::art::noise_tex(512, 0.02, 5, None);
        let (h0, n) = def.wild.as_ref().map_or((WIDE, WIDE as usize * 2 + 1), |q| (q.size, q.size as usize * 2 + 1));
        let mut m = shader(if land.wild() { "wild_ground" } else { "ground" });
        m.set_shader_parameter("noise", &nt.to_variant());
        for (k, f) in [("det", "ground_c"), ("bmp", "ground_n")] {
            m.set_shader_parameter(k, &res::<TextureLayered>(&format!("res://assets/ground/{f}.jpg")).to_variant());
        }
        m.set_shader_parameter("paved", &(if matches!(land, Land::City | Land::Crypt) { 1.0 } else { 0.0 }).to_variant());
        m.set_shader_parameter("bog", &(if land == Land::Bog { 1.0 } else { 0.0 }).to_variant());
        m.set_shader_parameter("sand", &(if land == Land::Sand { 1.0 } else { 0.0 }).to_variant());
        m.set_shader_parameter("snow", &(if land == Land::Snow { 1.0 } else { 0.0 }).to_variant());
        let mut t = Terrain { land, h: h0, n, gap: vec![], decks: vec![], hm: vec![0.0; n * n], road: vec![99.0; n * n], riv: vec![99.0; n * n], zone: vec![0; n * n], tint: vec![[0.0; 4]; n * n], ground: m, water: None };
        if let Some(q) = &def.wild {
            t.shape_wild(def, q);
            let t = Rc::new(t);
            CUR.with(|c| *c.borrow_mut() = Some(t.clone()));
            t.solid(root);
            return t;
        }
        let damp = matches!(land, Land::Home | Land::Bog | Land::Sand);
        t.ground.set_shader_parameter("wet", &(if damp { 1.0 } else { 0.0 }).to_variant());
        let (n1, n2) = match land {
            Land::Home => (noise(7, 0.011, 3), noise(21, 0.06, 2)),
            Land::Snow => (noise(19, 0.012, 4), noise(5, 0.07, 5)),
            Land::Bog => (noise(41, 0.02, 3), noise(8, 0.08, 3)),
            Land::Sand => (noise(57, 0.011, 3), noise(12, 0.05, 2)),
            _ => (noise(19, 0.014, 5), noise(5, 0.07, 5)),
        };
        match land {
            Land::Home => {
                t.road = near(ROADS, 12, h0);
                t.riv = near(&[RIVER], 26, h0);
            }
            Land::City => t.road = near(&crate::db::db().lands["city"].roads.iter().map(|l| l.as_slice()).collect::<Vec<_>>(), 12, h0),
            Land::Snow => t.road = near(SNOW_ROADS, 12, h0),
            Land::Bog => t.road = near(BOG_ROADS, 12, h0),
            Land::Sand => t.road = near(SNOW_ROADS, 12, h0),
            _ => {}
        }
        let far: Vec<Vec<[f32; 2]>> = def.roads.clone();
        let far_road = if far.is_empty() { vec![] } else { near(&far.iter().map(|l| l.as_slice()).collect::<Vec<_>>(), 12, h0) };
        if land != Land::City && !far_road.is_empty() {
            for (a, b) in t.road.iter_mut().zip(&far_road) {
                *a = a.min(*b);
            }
        }
        let zones: Vec<_> = def.zones.iter().map(|z| (z.x, z.z, z.r, look(&z.kind))).collect();
        let warp = noise(77, 0.013, 2);
        for z in 0..n {
            for x in 0..n {
                let (wx, wz) = ((x as i32 - h0) as f32, (z as i32 - h0) as f32);
                let i = z * n + x;
                let fine = n2(wx, wz);
                // краї перетікають один в один: вага спадає з відстанню
                let (mut amp, mut lift) = (1.0, 0.0);
                if zones.len() > 1 && wx.abs().max(wz.abs()) > 105.0 {
                    let (px, pz) = (wx + warp(wx, wz) * 55.0, wz + warp(wz + 900.0, wx) * 55.0);
                    let (mut sum, mut best) = (0.0, (0.0, 0));
                    let mut c = [0.0f32; 4];
                    (amp, lift) = (0.0, 0.0);
                    for (k, q) in zones.iter().enumerate() {
                        let d = ((px - q.0).powi(2) + (pz - q.1).powi(2)) / (q.2 * q.2) + 0.02;
                        let w = 1.0 / (d * d * d);
                        sum += w;
                        if w > best.0 {
                            best = (w, k);
                        }
                        amp += q.3.1 * w;
                        lift += q.3.2 * w;
                        for e in 0..3 {
                            c[e] += q.3.0[e] * q.3.0[3] * w;
                        }
                        c[3] += q.3.0[3] * w;
                    }
                    amp /= sum;
                    lift /= sum;
                    let a = c[3].max(0.0001);
                    t.tint[i] = [c[0] / a, c[1] / a, c[2] / a, c[3] / sum];
                    t.zone[i] = best.1 as u8;
                }
                let n1z = |x: f32, z: f32| n1(x, z) * amp;
                let h = match land {
                    Land::Home => t.home(wx, wz, i, fine, &n1z),
                    Land::Snow => t.snow(wx, wz, i, fine, &n1z),
                    Land::Bog => t.bog(wx, wz, i, fine, &n1z),
                    Land::Sand => t.sand(wx, wz, i, fine, &n1z),
                    Land::City => t.city(wx, wz, i, fine, &n1z),
                    Land::Crypt => t.crypt(wx, wz, i),
                    Land::Wild(_) => 0.0,
                };
                t.hm[i] = h + lift * ss(105.0, 150.0, wx.abs().max(wz.abs()));
            }
        }
        // майданчики й озера далеких теренів
        let mut patch = |x: f32, z: f32, r: f32, f: &mut dyn FnMut(&mut Terrain, usize, f32, f32)| {
            let lim = |v: f32| (v as i32 + h0).clamp(0, n as i32 - 1) as usize;
            for j in lim(z - r)..=lim(z + r) {
                for i in lim(x - r)..=lim(x + r) {
                    let (wx, wz) = ((i as i32 - h0) as f32, (j as i32 - h0) as f32);
                    f(&mut t, j * n + i, dist2(wx, wz, x, z), n2(wx, wz));
                }
            }
        };
        for f in &def.flats {
            patch(f[0], f[1], f[2] + f[3], &mut |t, i, d, fine| {
                let k = ss(f[2] + f[3], f[2] * 0.85, d);
                t.hm[i] = lerp(t.hm[i], f[4] + fine * 0.25, k);
            });
        }
        for l in &def.lakes {
            patch(l[0], l[1], l[2] + 14.0, &mut |t, i, d, fine| {
                let e = d + fine * 4.0;
                if land == Land::Snow {
                    // замерзле: рівна крига
                    t.hm[i] = lerp(t.hm[i], 3.0, ss(l[2] + 12.0, l[2] * 0.9, d));
                    t.riv[i] = t.riv[i].min(e - l[2] + 7.0);
                } else {
                    t.hm[i] = lerp(t.hm[i], 0.7, ss(l[2] + 14.0, l[2] + 3.0, d));
                    t.hm[i] = lerp(t.hm[i], -2.4, ss(l[2] + 1.0, l[2] * 0.55, e));
                    t.riv[i] = t.riv[i].min(e - l[2] + 6.0);
                }
            });
        }
        // знахідки, скрині й камені не стоять у воді
        if matches!(land, Land::Home | Land::Bog | Land::Sand) {
            let spots = def.finds.iter().map(|q| (q.x, q.z)).chain(def.boxes.iter().map(|q| (q.x, q.z))).chain(def.stones.iter().map(|q| (q.x, q.z)));
            for (x, z) in spots {
                patch(x, z, 5.0, &mut |t, i, d, fine| {
                    let h = t.hm[i];
                    t.hm[i] = lerp(h, h.max(0.4 + fine * 0.1), ss(5.0, 2.2, d));
                });
            }
        }
        // дороги далеких теренів: згладжені й сухі, через річку — насип
        for (i, d) in far_road.iter().enumerate() {
            if *d < 6.0 && matches!(land, Land::Home | Land::Bog | Land::Sand) {
                let low = if land == Land::Home { 0.55 } else { 0.6 };
                t.hm[i] = lerp(t.hm[i], t.hm[i].max(low), ss(6.0, 2.8, *d));
            }
        }
        if damp {
            t.water = Some(t.sea());
        }
        let t = Rc::new(t);
        CUR.with(|c| *c.borrow_mut() = Some(t.clone()));
        t.solid(root);
        t
    }

    fn home(&self, wx: f32, wz: f32, i: usize, fine: f32, n1: &impl Fn(f32, f32) -> f32) -> f32 {
        let mut h = (4.2 + n1(wx, wz) * 7.0 + fine * 0.9).max(1.0 + fine * 0.3);
        let r = ss(462.0, 508.0, wx.abs().max(wz.abs()) + n1(wx * 2.0, wz * 2.0) * 10.0);
        h += r * 30.0 + r * fine * 14.0;
        for f in FLATS {
            h = lerp(h, f[4] + fine * 0.35, ss(f[2] + f[3], f[2] * 0.8, dist2(wx, wz, f[0], f[1])));
        }
        h -= ss(2.6, 0.8, self.road[i]) * 0.16;
        let rd = self.riv[i] + fine * 1.5;
        h = lerp(h, 0.75 + fine * 0.3, ss(24.0, 8.5, rd));
        h = lerp(h, -2.2, ss(7.0, 3.0, rd));
        // насипи, що ведуть на міст
        let bx = ss(6.5, 2.8, (wx - 18.0).abs());
        let over = if wz > -20.5 { wz + 9.0 } else { -32.0 - wz };
        if bx > 0.0 && over > 0.0 {
            h = lerp(h, h.max(1.42), bx * ss(11.0, 2.0, over));
        }
        h
    }
    fn snow(&mut self, wx: f32, wz: f32, i: usize, fine: f32, n1: &impl Fn(f32, f32) -> f32) -> f32 {
        let mut h = (6.0 + n1(wx, wz) * 13.0 + fine).max(1.8 + fine * 0.4);
        h += ss(462.0, 506.0, wx.abs().max(wz.abs()) + n1(wx * 2.0, wz * 2.0) * 8.0) * 34.0 * (1.0 + fine);
        if wx.abs() > 24.0 && wz < -40.0 {
            h += ss(24.0, 40.0, wx.abs()) * ss(96.0, 62.0, wx.abs()) * ss(-150.0, -118.0, wz) * 9.0;
        }
        for f in SNOW_FLATS {
            h = lerp(h, f[4] + fine * 0.22, ss(f[2] + f[3], f[2] * 0.85, dist2(wx, wz, f[0], f[1])));
        }
        // підйом на тронну терасу
        if wx.abs() < 24.0 && wz < -70.0 && wz > -106.0 {
            h = lerp(8.0, 10.2, ss(-74.0, -80.0, wz)) + fine * 0.1;
        }
        self.riv[i] = dist2(wx, wz, -60.0, -4.0) - 9.0 + fine * 2.0;
        h - 0.12 * ss(2.6, 0.8, self.road[i])
    }
    /// Низовина з калюжами: суходіл ледь вищий за воду, стежки сухі завжди.
    fn bog(&mut self, wx: f32, wz: f32, i: usize, fine: f32, n1: &impl Fn(f32, f32) -> f32) -> f32 {
        let mut h = (0.75 + n1(wx, wz) * 4.6 + fine * 0.5).clamp(-1.6, 3.2);
        h += ss(462.0, 508.0, wx.abs().max(wz.abs()) + n1(wx * 2.0, wz * 2.0) * 9.0) * 24.0 * (1.0 + fine * 0.6);
        for f in BOG_FLATS {
            h = lerp(h, f[4] + fine * 0.2, ss(f[2] + f[3], f[2] * 0.85, dist2(wx, wz, f[0], f[1])));
        }
        h = lerp(h, h.max(0.62 + fine * 0.1), ss(6.0, 2.6, self.road[i]));
        // мул по берегах
        self.riv[i] = 6.0 + h * 5.0;
        h - 0.08 * ss(2.4, 0.8, self.road[i])
    }
    /// Дюни: довгі гребені поперек вітру, між ними рівно.
    fn sand(&mut self, wx: f32, wz: f32, i: usize, fine: f32, n1: &impl Fn(f32, f32) -> f32) -> f32 {
        let bend = n1(wx * 0.6, wz * 0.6) * 26.0;
        let wave = ((wx * 0.55 + wz + bend) * 0.062).sin() * 0.5 + 0.5;
        let mut h = 2.6 + wave * wave * (2.6 + n1(wx + 300.0, wz) * 4.0).max(0.6) + n1(wx, wz) * 3.4 + fine * 0.35;
        h = h.max(0.9);
        h += ss(462.0, 508.0, wx.abs().max(wz.abs()) + n1(wx * 2.0, wz * 2.0) * 9.0) * 30.0 * (1.0 + fine * 0.6);
        for f in SAND_FLATS {
            h = lerp(h, f[4] + fine * 0.18, ss(f[2] + f[3], f[2] * 0.85, dist2(wx, wz, f[0], f[1])));
        }
        self.riv[i] = 40.0;
        h - 0.1 * ss(2.6, 0.8, self.road[i])
    }
    fn city(&mut self, wx: f32, wz: f32, i: usize, fine: f32, n1: &impl Fn(f32, f32) -> f32) -> f32 {
        let mut h = 3.0 + fine * 0.12;
        for (z, up, stairs) in CITY_STEPS {
            let w = stairs.iter().map(|c| ss(c[1] + 0.7, c[1] - 0.3, (wx - c[0]).abs())).fold(0.0, f32::max);
            // за мурами уступ стає пологим схилом
            let hw = lerp(lerp(0.55, 3.8, w), 16.0, ss(60.0, 74.0, wx.abs()));
            h += up * ((z + hw - wz) / (2.0 * hw)).clamp(0.0, 1.0);
        }
        let d = (wx.abs() * 1.25).max(wz.abs()) + n1(wx, wz) * 14.0;
        h += ss(76.0, 120.0, d) * (n1(wx * 0.8, wz * 0.8) * 9.0 + fine * 0.8) + ss(462.0, 508.0, wx.abs().max(wz.abs()) + fine * 6.0) * 30.0;
        let mut st = wx.abs() - 5.0;
        if wz < -46.0 {
            st = st.min(v2(wx, wz + 58.0).length() - 17.0);
        }
        if wx.abs() < 44.0 {
            st = st.min((wz - 28.0).abs() - 3.5).min((wz + 24.0).abs() - 4.0);
        }
        if wz > 82.0 || wz < -100.0 || wx.abs() > 62.0 {
            st = 9.0;
        }
        self.road[i] = (st + 1.6 + fine * 0.8).clamp(0.0, 99.0).min(self.road[i]);
        h
    }
    fn crypt(&mut self, wx: f32, wz: f32, i: usize) -> f32 {
        self.road[i] = 0.0;
        let isle = [[-9.0, -22.0], [9.0, -24.0]].iter().any(|c| dist2(wx, wz, c[0], c[1]) < 3.6);
        if wz < -12.0 && wz > -34.0 && !isle { -7.0 } else { 0.0 }
    }

    pub fn height(&self, x: f32, z: f32) -> f32 {
        let n = self.n;
        let lim = n as f32 - 1.001;
        let (fx, fz) = ((x + self.h as f32).clamp(0.0, lim), (z + self.h as f32).clamp(0.0, lim));
        let i = fz as usize * n + fx as usize;
        let (fx, fz) = (fx.fract(), fz.fract());
        let h = &self.hm;
        // та сама діагональ, що й у сітці
        if fx + fz <= 1.0 {
            return h[i] + (h[i + 1] - h[i]) * fx + (h[i + n] - h[i]) * fz;
        }
        h[i + n + 1] + (h[i + n] - h[i + n + 1]) * (1.0 - fx) + (h[i + 1] - h[i + n + 1]) * (1.0 - fz)
    }
    /// Номер вузла сітки, найближчого до точки.
    pub fn cell(&self, x: f32, z: f32) -> usize {
        let c = |v: f32| (v.round() as i32 + self.h).clamp(0, self.n as i32 - 1) as usize;
        c(z) * self.n + c(x)
    }
    fn at(&self, a: &[f32], x: f32, z: f32) -> f32 {
        a[self.cell(x, z)]
    }
    pub fn edge(&self) -> f32 {
        self.h as f32 - RIM
    }
    pub fn chunks(&self) -> usize {
        (self.n - 1) / C
    }
    /// Нові землі: скільки метрів до краю прохідного місця, від'ємне всередині. У старих завжди всередині.
    pub fn open(&self, x: f32, z: f32) -> f32 {
        if self.gap.is_empty() { -99.0 } else { self.at(&self.gap, x, z) }
    }
    /// Висота помосту під `p`, якщо він там є: найвищий із тих, що не вище колін.
    pub fn deck(&self, p: Vector3) -> Option<f32> {
        self.decks.iter().filter(|d| d.open.get()).filter_map(|d| d.over(p.x, p.z, 0.3)).filter(|h| *h < p.y + 0.7).reduce(f32::max)
    }
    pub fn footing(&self, p: Vector3) -> f32 {
        let g = self.height(p.x, p.z);
        self.deck(p).map_or(g, |d| g.max(d))
    }
    /// Відстань до дороги.
    pub fn road(&self, x: f32, z: f32) -> f32 {
        self.at(&self.road, x, z)
    }
    /// Відстань до річки або озера.
    pub fn river(&self, x: f32, z: f32) -> f32 {
        self.at(&self.riv, x, z)
    }
    pub fn normal(&self, x: f32, z: f32) -> Vector3 {
        v3(self.height(x - 0.7, z) - self.height(x + 0.7, z), 1.4, self.height(x, z - 0.7) - self.height(x, z + 0.7)).normalized()
    }
    /// Наскільки земля випалена, 0–1.
    pub fn ash(&self, x: f32, z: f32) -> f32 {
        if self.land != Land::Home {
            return 0.0;
        }
        if x.abs().max(z.abs()) > 105.0 {
            return if self.zone(x, z) == "burnt" { 0.45 } else { 0.0 };
        }
        // відбудована застава вже не жевріє
        let fort = if crate::g::g().stage >= 4 { 0.42 } else { 1.0 };
        (ss(52.0, 26.0, dist2(x, z, -22.0, -84.0)) * fort).max(ss(17.0, 8.0, dist2(x, z, 56.0, 46.0)) * 0.85).max(ss(14.0, 5.0, dist2(x, z, 18.0, -43.0)) * 0.7)
    }
    /// Чи не можна сюди ступити: глибока вода або прірва.
    pub fn blocked(&self, from: Vector3, to: Vector3) -> bool {
        match self.land {
            Land::Home | Land::Bog | Land::Sand => from.y < 1.2 && self.height(to.x, to.z) < WATER - 0.55,
            Land::Crypt => self.height(to.x, to.z) < -1.5,
            Land::Wild(_) => {
                // прірва, лава чи глибінь: ступити можна лише на поміст
                let g = self.height(to.x, to.z);
                (g < WATER - 0.2 || g < from.y - 1.05) && self.deck(v3(to.x, from.y, to.z)).is_none_or(|d| d < from.y - 1.2)
            }
            _ => false,
        }
    }

    /// Край, у якому лежить точка.
    pub fn zone(&self, x: f32, z: f32) -> &'static str {
        let def = &crate::db::db().lands[self.land.id()];
        def.zones.get(self.zone[self.cell(x, z)] as usize).map_or("base", |q| q.kind.s())
    }
    /// Клаптик поверхні: `step` 1 — докладний, 4 — для далини, зі спідницею по краях.
    pub fn chunk(&self, cx: usize, cz: usize, step: usize) -> Gd<MeshInstance3D> {
        let k = C / step;
        let (n, h) = (self.n, self.h);
        let (mut v, mut nn, mut col, mut uv, mut uv2, mut idx) = (vec![], vec![], vec![], vec![], vec![], vec![]);
        for z in 0..=k {
            for x in 0..=k {
                let i = (cz * C + z * step) * n + cx * C + x * step;
                let (wx, wz) = (((cx * C + x * step) as i32 - h) as f32, ((cz * C + z * step) as i32 - h) as f32);
                let rim = step > 1 && (x == 0 || z == 0 || x == k || z == k);
                v.push(v3(wx, self.hm[i] - if rim { 1.2 } else { 0.0 }, wz));
                nn.push(self.normal(wx, wz));
                let dry = if self.land == Land::Home { ss(30.0, 14.0, dist2(wx, wz, -30.0, 22.0)) * 0.35 } else { 0.45 };
                col.push(if self.land.wild() { let g = self.gap[i]; rgba(ss(3.4, 1.2, self.road[i]), ss(0.5, 4.0, g), 0.0, ss(-3.0, -8.0, g) * 0.42) } else { rgba(ss(3.0, 1.2, self.road[i]), self.ash(wx, wz), ss(9.5, 6.0, self.riv[i]), dry) });
                let t = self.tint[i];
                uv.push(v2(t[0], t[1]));
                uv2.push(v2(t[2], t[3]));
            }
        }
        for z in 0..k {
            for x in 0..k {
                let a = (z * (k + 1) + x) as i32;
                let c = k as i32;
                idx.extend([a, a + 1, a + c + 1, a + 1, a + c + 2, a + c + 1]);
            }
        }
        use mesh::ArrayType as T;
        let mut arr = VarArray::new();
        arr.resize(T::MAX.ord() as usize, &Variant::nil());
        arr.set(T::VERTEX.ord() as usize, &PackedVector3Array::from(v).to_variant());
        arr.set(T::NORMAL.ord() as usize, &PackedVector3Array::from(nn).to_variant());
        arr.set(T::COLOR.ord() as usize, &PackedColorArray::from(col).to_variant());
        arr.set(T::TEX_UV.ord() as usize, &PackedVector2Array::from(uv).to_variant());
        arr.set(T::TEX_UV2.ord() as usize, &PackedVector2Array::from(uv2).to_variant());
        arr.set(T::INDEX.ord() as usize, &PackedInt32Array::from(idx).to_variant());
        let mut am = ArrayMesh::new_gd();
        am.add_surface_from_arrays(PrimitiveType::TRIANGLES, &arr);
        am.surface_set_material(0, &self.ground);
        mi(&am)
    }
    /// Середина клаптика.
    pub fn middle(&self, cx: usize, cz: usize) -> (f32, f32) {
        (((cx * C + C / 2) as i32 - self.h) as f32, ((cz * C + C / 2) as i32 - self.h) as f32)
    }
    /// Матеріал води: знає дно під собою, тож мілина світліша, а піна тримається берега.
    pub fn sea(&self) -> Gd<ShaderMaterial> {
        let bed: Vec<u8> = self.hm.iter().map(|h| ((h - WATER + 2.6) / 3.4 * 255.0).round().clamp(0.0, 255.0) as u8).collect();
        let im = Image::create_from_data(self.n as i32, self.n as i32, false, image::Format::L8, &PackedByteArray::from(bed)).unwrap();
        let mut w = shader("water");
        w.set_shader_parameter("bed_tex", &ImageTexture::create_from_image(&im).unwrap().to_variant());
        w.set_shader_parameter("wave", &res::<Texture2D>("res://assets/ground/water.jpg").to_variant());
        w.set_shader_parameter("noise", &self.ground.get_shader_parameter("noise"));
        w.set_shader_parameter("bog", &(if self.land == Land::Bog { 1.0 } else { 0.0 }).to_variant());
        w.set_shader_parameter("half_", &(self.h as f32).to_variant());
        w
    }
    /// Відтінок краю та його сила.
    pub fn tint_at(&self, x: f32, z: f32) -> [f32; 4] {
        self.tint[self.cell(x, z)]
    }
    /// Тіло для зіткнень і вода.
    fn solid(&self, root: &mut Gd<Node3D>) {
        let mut sh = HeightMapShape3D::new_gd();
        sh.set_map_width(self.n as i32);
        sh.set_map_depth(self.n as i32);
        sh.set_map_data(&PackedFloat32Array::from(self.hm.clone()));
        let mut b = StaticBody3D::new_alloc();
        let mut cs = CollisionShape3D::new_alloc();
        cs.set_shape(&sh);
        b.add_child(&cs);
        root.add_child(&b);
        if let Some(w) = &self.water {
            let mut p = PlaneMesh::new_gd();
            // у нових землях рідина тягнеться до самого обрію
            let side = self.h as f32 * 2.0 + if self.land.wild() { 900.0 } else { 36.0 };
            p.set_size(v2(side, side));
            p.set_subdivide_width(7);
            p.set_subdivide_depth(7);
            p.set_material(w);
            let mut i = mi_at(&p, v3(0.0, WATER, 0.0));
            no_shadow(&mut i);
            root.add_child(&i);
        }
    }

    /// Карта землі, намальована з рельєфу й перешкод.
    pub fn map(&self, blockers: &[[f32; 3]]) -> Gd<Texture2D> {
        const S: i32 = 512;
        // скільки метрів на одну цятку
        let (half, dot_m) = (self.h as f32, self.h as f32 * 2.0 / S as f32);
        let mut im = Image::create(S, S, false, image::Format::RGB8).unwrap();
        for j in 0..S {
            for i in 0..S {
                let (x, z) = ((i as f32 + 0.5) * dot_m - half, (j as f32 + 0.5) * dot_m - half);
                let h = self.height(x, z);
                let hi = ss(12.0, 26.0, h) as f64;
                let mut c = match self.land {
                    Land::Wild(_) => self.map_wild(x, z, h),
                    Land::Snow => rgb(0.8, 0.84, 0.88).lerp(rgb(0.52, 0.58, 0.68), hi),
                    Land::Sand => rgb(0.72, 0.58, 0.36).lerp(rgb(0.52, 0.38, 0.22), ss(4.0, 14.0, h) as f64),
                    Land::Bog => rgb(0.38, 0.42, 0.26).lerp(rgb(0.27, 0.32, 0.2), ss(3.0, 14.0, h) as f64),
                    Land::Home => rgb(0.56, 0.53, 0.34).lerp(rgb(0.42, 0.43, 0.27), (h / 10.0).clamp(0.0, 1.0) as f64).lerp(rgb(0.62, 0.57, 0.48), ss(12.0, 22.0, h) as f64),
                    _ => rgb(0.36, 0.4, 0.45).lerp(rgb(0.24, 0.27, 0.33), ss(12.0, 24.0, h) as f64),
                };
                // відтінок краю
                let k = self.cell(x, z);
                let t = self.tint[k];
                let soft = if self.land == Land::Snow { 0.35 } else if self.land.wild() { 0.0 } else { 0.75 };
                c = c.lerp(rgb(t[0] * 1.5 + 0.08, t[1] * 1.5 + 0.08, t[2] * 1.5 + 0.08), (t[3] * soft) as f64);
                c = c.lerp(rgb(0.32, 0.29, 0.27), (self.ash(x, z) * 0.75) as f64);
                c = times(c, (1.0 + (self.height(x - 1.5, z - 1.5) - self.height(x + 1.5, z + 1.5)) * -0.13).clamp(0.62, 1.35));
                if self.road(x, z) < 2.0 {
                    c = rgb(0.83, 0.72, 0.5);
                }
                if self.land.wild() {
                    if self.decks.iter().any(|d| d.open.get() && d.over(x, z, 0.5).is_some()) {
                        c = rgb(0.72, 0.55, 0.35);
                    }
                } else if h < WATER {
                    c = rgb(0.23, 0.42, 0.47);
                } else if h < WATER + 0.35 {
                    c = rgb(0.16, 0.26, 0.28);
                }
                im.set_pixel(i, j, c.with_alpha(1.0));
            }
        }
        let mut dot = |x: i32, z: i32, c: Color| {
            if x > 0 && z > 0 && x < S - 1 && z < S - 1 {
                im.set_pixel(x, z, c);
            }
        };
        for b in blockers {
            let (px, pz) = (((b[0] + half) / dot_m) as i32, ((b[1] + half) / dot_m) as i32);
            if b[2] == 0.7 {
                (0..2).for_each(|k| dot(px + k, pz, rgb(0.55, 0.24, 0.16)));
            } else if b[2] == 0.38 && (b[0] * 7.0) as i32 % 2 == 0 {
                dot(px, pz, rgb(0.22, 0.29, 0.16));
            }
        }
        im.resize_ex(1024, 1024).interpolation(image::Interpolation::CUBIC).done();
        ImageTexture::create_from_image(&im).unwrap().upcast()
    }
}
