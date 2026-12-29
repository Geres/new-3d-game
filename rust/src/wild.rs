//! Нові землі з даних: коридор із залів і кишень, стіни, мости, склепіння, рідини й оздоба.
//! Самі землі описано в `rust/data/lands/*.json`; ті файли складає `dev/lands.py`.
use crate::art::{self, merged};
use crate::db::{LandDef, Lawn, Look, Poi, Scatter, Turn, WildDef, WildTone, db};
use crate::flora::Dice;
use crate::forge::{self, aim};
use crate::g;
use crate::growth;
use crate::terrain::{Land, Terrain, WATER, near, noise, on};
use crate::util::*;
use crate::world::{Act, Loader, World, folk};
use crate::monument;
use godot::classes::environment::AmbientSource;
use godot::classes::light_3d::Param;
use godot::classes::mesh::PrimitiveType;
use godot::classes::*;
use godot::prelude::*;
use std::collections::HashMap;
use std::rc::Rc;

/// Землі, що живуть у файлах даних.
pub const NEW: [&str; 11] = ["salt", "pale", "deep", "drown", "silver", "under", "steppe", "dump", "ashsea", "cloud", "rift"];
/// Порядок кампанії. Єдине місце, де його записано.
pub const ORDER: [&str; 16] = ["home", "salt", "city", "pale", "snow", "deep", "drown", "bog", "silver", "under", "steppe", "dump", "sand", "ashsea", "cloud", "rift"];

fn def(k: u8) -> &'static WildDef {
    db().lands[NEW[k as usize]].wild.as_ref().expect("у файлі землі немає розділу wild")
}
pub fn base(k: u8) -> Land {
    match Land::of(&def(k).base) {
        Land::Wild(_) => Land::Home,
        l => l,
    }
}
pub fn tone(l: Land) -> Option<&'static WildTone> {
    match l {
        Land::Wild(k) => turn_of(l).and_then(|t| t.tone.as_ref()).or(Some(&def(k).tone)),
        _ => None,
    }
}
thread_local!(static DAWN: std::cell::Cell<i32> = const { std::cell::Cell::new(0) });
/// Запам'ятовує, яке обличчя має світ, доки земля стоїть.
pub fn face(dawn: i32) {
    DAWN.set(dawn);
}
/// Змінене обличчя землі у фіналі, якщо воно зараз є.
pub fn turn_of(l: Land) -> Option<&'static Turn> {
    let k = DAWN.get();
    if k < 1 { None } else { db().faces.get(l.id())?.get(k as usize - 1) }
}
/// Що росте на місці цієї породи, коли земля змінила обличчя.
pub fn breed(l: Land, name: &'static str) -> &'static str {
    turn_of(l).and_then(|t| t.swap.get(&crate::db::Id::new(&format!("nature/{name}")))).map_or(name, |n| n.s().trim_start_matches("nature/"))
}
/// Частки, що завжди в повітрі.
pub fn fall(l: Land) -> Option<&'static crate::db::Fall> {
    if l.wild() { tone(l)?.fall.as_ref() } else { turn_of(l)?.fall.as_ref() }
}
/// Чи пройдено сторожа зрізу. Те, що чекало на «dawn», відчиняється разом із правдою.
fn past(need: &str) -> bool {
    DAWN.get() > 0 || g::won(need)
}
/// Набір трав землі.
pub fn lawn(l: Land) -> Option<&'static str> {
    tone(l)?.grass.as_ref().map(|q| q.set.s())
}
/// Далі туман однаково ховає все.
pub fn sight(l: Land) -> f32 {
    tone(l).map_or(420.0, |t| (3.4 / t.fog.max(0.004)).clamp(300.0, 620.0))
}
fn col(c: [f32; 3]) -> Color {
    rgb(c[0], c[1], c[2])
}
fn v(c: [f32; 3]) -> Vector3 {
    v3(c[0], c[1], c[2])
}
/// Барви трави.
pub fn blades(m: &mut Gd<ShaderMaterial>, l: Land) {
    let Some(t) = tone(l) else { return };
    m.set_shader_parameter("wild", &1.0.to_variant());
    m.set_shader_parameter("low", &v(t.low).to_variant());
    m.set_shader_parameter("high", &v(t.high).to_variant());
    if let Some(Lawn { tip, .. }) = &t.grass {
        m.set_shader_parameter("tip", &Vector4::new(tip[0], tip[1], tip[2], tip[3]).to_variant());
    }
}
/// Місце землі в кампанії.
pub fn place(land: &str) -> usize {
    ORDER.iter().position(|q| *q == land).unwrap_or(0)
}
pub fn next(land: &str) -> Option<&'static str> {
    ORDER.get(place(land) + 1).copied()
}
pub fn prev(land: &str) -> Option<&'static str> {
    place(land).checked_sub(1).map(|k| ORDER[k])
}
/// Чи відкрито землю: коли пройдено історію попередньої.
/// Поки стан сюжету (`g().tale`) у сусідній гілці, відкрито все: так перевірки бачать кожну землю.
pub fn open(land: &str) -> bool {
    crate::tale::open(land)
}
/// Щедрість знахідок: росте вздовж кампанії.
pub fn bounty(l: Land) -> (f32, i32) {
    let k = place(l.id()) as f32 / 15.0;
    (lerp(0.8, 3.8, k), if k < 0.4 { 1 } else { 2 })
}
/// Де стати, прийшовши з іншої землі: x, z, погляд.
pub fn arrive(to: &str, from: &str) -> Option<(f32, f32, f32)> {
    let q = db().lands[to].wild.as_ref()?;
    let back = place(from) > place(to);
    let p = &q.path;
    // з наступної землі приходять до дальньої брами, з решти до входу
    let (a, b) = if back { (q.gate_out, p[p.len() - 2]) } else { (q.gate_in, p[1]) };
    let d = v2(b[0] - a[0], b[1] - a[1]).normalized_or_zero();
    Some((a[0] + d.x * 5.0, a[1] + d.y * 5.0, (-d.x).atan2(-d.y)))
}

// ---------- рельєф ----------
/// Поміст чи міст: пряма смуга над землею.
#[derive(Clone, Debug)]
pub struct Deck {
    pub a: Vector3,
    pub b: Vector3,
    pub w: f32,
    pub arc: f32,
    pub lap: f32,
    pub kind: &'static str,
    pub need: Option<crate::db::Id>,
    /// Чи міст уже є.
    pub open: std::cell::Cell<bool>,
}
impl Deck {
    fn len(&self) -> f32 {
        v2(self.b.x - self.a.x, self.b.z - self.a.z).length().max(0.1)
    }
    /// Уздовж 0..1 і вбік у метрах.
    pub fn local(&self, x: f32, z: f32) -> (f32, f32) {
        let l = self.len();
        let d = v2(self.b.x - self.a.x, self.b.z - self.a.z) / l;
        let q = v2(x - self.a.x, z - self.a.z);
        (q.dot(d) / l, q.x * d.y - q.y * d.x)
    }
    pub fn at(&self, t: f32) -> f32 {
        let l = self.len();
        let e = self.lap.min(l * 0.3);
        let u = ((t * l - e) / (l - e * 2.0)).clamp(0.0, 1.0);
        lerp(self.a.y, self.b.y, u) + self.arc * 4.0 * u * (1.0 - u)
    }
    /// Висота помосту над точкою, якщо він над нею є.
    pub fn over(&self, x: f32, z: f32, pad: f32) -> Option<f32> {
        let (t, s) = self.local(x, z);
        let e = pad / self.len();
        (t > -e && t < 1.0 + e && s.abs() < self.w * 0.5 + pad).then(|| self.at(t.clamp(0.0, 1.0)))
    }
}
/// Згладжена ламана: x, z, висота, півширина через кожні ~4 м.
fn bend(l: &[[f32; 4]]) -> Vec<[f32; 4]> {
    let mut out = vec![];
    let at = |i: i32| l[i.clamp(0, l.len() as i32 - 1) as usize];
    for i in 0..l.len() as i32 - 1 {
        let (p0, p1, p2, p3) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        let n = (dist2(p1[0], p1[1], p2[0], p2[1]) / 4.0).ceil().max(1.0) as i32;
        for k in 0..n {
            let t = k as f32 / n as f32;
            out.push(std::array::from_fn(|e| {
                if e > 1 {
                    return lerp(p1[e], p2[e], t);
                }
                let (a, b, c, d) = (p0[e], p1[e], p2[e], p3[e]);
                // та сама крива, що й у доріг: дотичні в третину
                let (m1, m2) = ((c - a) * 0.5, (d - b) * 0.5);
                let (t2, t3) = (t * t, t * t * t);
                (2.0 * t3 - 3.0 * t2 + 1.0) * b + (t3 - 2.0 * t2 + t) * m1 + (3.0 * t2 - 2.0 * t3) * c + (t3 - t2) * m2
            }));
        }
    }
    out.extend(l.last());
    out
}
/// Поле висот дороги, розмите й продовжене далеко за межі коридору.
struct Broad {
    n: usize,
    step: f32,
    h: Vec<f32>,
}
impl Broad {
    const STEP: usize = 8;
    fn new(n0: usize, known: &[f32], sum: &[f32]) -> Broad {
        let n = (n0 - 1) / Self::STEP + 1;
        let (mut h, mut w) = (vec![0.0f32; n * n], vec![0.0f32; n * n]);
        for z in 0..n0 {
            for x in 0..n0 {
                let i = z * n0 + x;
                if sum[i] > 0.002 {
                    let j = ((z + 4) / Self::STEP).min(n - 1) * n + ((x + 4) / Self::STEP).min(n - 1);
                    h[j] += known[i];
                    w[j] += 1.0;
                }
            }
        }
        for (a, b) in h.iter_mut().zip(&mut w) {
            if *b > 0.0 {
                *a /= *b;
                *b = 1.0;
            }
        }
        // невідоме заростає від сусідів, далі кілька проходів розмиття
        for pass in 0..n + 3 {
            let (old, ow) = (h.clone(), w.clone());
            let soft = pass >= n;
            for z in 0..n {
                for x in 0..n {
                    let i = z * n + x;
                    if ow[i] > 0.0 && !soft {
                        continue;
                    }
                    let (mut s, mut k) = (0.0, 0.0);
                    for (dx, dz) in [(-1i32, 0i32), (1, 0), (0, -1), (0, 1), (0, 0), (1, 1), (-1, -1), (1, -1), (-1, 1)] {
                        let (a, b) = (x as i32 + dx, z as i32 + dz);
                        if a >= 0 && b >= 0 && (a as usize) < n && (b as usize) < n && ow[b as usize * n + a as usize] > 0.0 {
                            s += old[b as usize * n + a as usize];
                            k += 1.0;
                        }
                    }
                    if k > 0.0 {
                        h[i] = s / k;
                        w[i] = 1.0;
                    }
                }
            }
            if !soft && w.iter().all(|q| *q > 0.0) && pass > 0 && pass < n - 1 {
                // усе вже відоме: лишилося розмити
                return Broad { n, step: Self::STEP as f32, h }.blur(3);
            }
        }
        Broad { n, step: Self::STEP as f32, h }
    }
    fn blur(mut self, times: usize) -> Broad {
        let n = self.n;
        for _ in 0..times {
            let old = self.h.clone();
            for z in 0..n {
                for x in 0..n {
                    let (mut s, mut k) = (0.0, 0.0);
                    for dz in -1i32..=1 {
                        for dx in -1i32..=1 {
                            let (a, b) = (x as i32 + dx, z as i32 + dz);
                            if a >= 0 && b >= 0 && (a as usize) < n && (b as usize) < n {
                                s += old[b as usize * n + a as usize];
                                k += 1.0;
                            }
                        }
                    }
                    self.h[z * n + x] = s / k;
                }
            }
        }
        self
    }
    fn at(&self, i: usize, j: usize) -> f32 {
        let (fx, fz) = (i as f32 / self.step, j as f32 / self.step);
        let (a, b) = ((fx as usize).min(self.n - 2), (fz as usize).min(self.n - 2));
        let (u, w) = (fx - a as f32, fz - b as f32);
        let q = |x: usize, z: usize| self.h[z * self.n + x];
        lerp(lerp(q(a, b), q(a + 1, b), u), lerp(q(a, b + 1), q(a + 1, b + 1), u), w)
    }
}

/// Склепіння: висота над кожною точкою, якщо воно там є.
pub struct Vault {
    n1: Box<dyn Fn(f32, f32) -> f32>,
    n2: Box<dyn Fn(f32, f32) -> f32>,
    broad: Vec<f32>,
    side: usize,
    h: f32,
    q: &'static crate::db::Roof,
}
impl Vault {
    /// Частка склепіння: 0 просто неба, 1 під каменем.
    pub fn mask(&self, x: f32, z: f32) -> f32 {
        mask(self.q, x, z)
    }
    fn at(&self, x: f32, z: f32, gap: f32) -> f32 {
        let c = |v: f32| (((v + self.h) / 8.0).round().max(0.0) as usize).min(self.side - 1);
        let b = self.broad[c(z) * self.side + c(x)];
        let n = (self.n1)(x, z);
        // біля стін склепіння спускається до них аркою
        b + self.q.y + n * self.q.rough + ((self.n2)(x, z) - 0.2).max(0.0) * self.q.rough * -0.9 - ss(-6.0, 26.0, gap) * self.q.y * 0.72
    }
}
fn mask(q: &crate::db::Roof, x: f32, z: f32) -> f32 {
    if q.areas.is_empty() {
        return 1.0;
    }
    q.areas.iter().map(|a| ss(a[2], a[2] - 22.0, dist2(x, z, a[0], a[1]))).fold(0.0, f32::max)
}
thread_local!(static VAULT: std::cell::RefCell<Option<Rc<Vault>>> = const { std::cell::RefCell::new(None) });
pub fn drop_all() {
    VAULT.with(|v| v.borrow_mut().take());
    growth::drop_all();
    forge::drop_all();
}

impl Terrain {
    /// Рахує висоти, край коридору, дороги, відтінки й помости землі з даних.
    pub fn shape_wild(&mut self, def: &'static LandDef, q: &'static WildDef, core: Option<&[f32]>) {
        let (h0, n) = (self.h, self.n);
        let nn = n * n;
        let world = |i: usize| (i as i32 - h0) as f32;
        const REACH: f32 = 62.0;
        let mut gap = vec![90.0f32; nn];
        let (mut sum, mut wy) = (vec![0.0f32; nn], vec![0.0f32; nn]);
        let range = |a: f32, b: f32| {
            let c = |v: f32| (v as i32 + h0).clamp(0, n as i32 - 1) as usize;
            c(a)..=c(b)
        };
        let pull = |g: f32| 1.0 / (g + 3.2).max(0.3).powi(3);
        for lane in &q.lanes {
            let p = bend(lane);
            let (mut bd, mut by) = (vec![f32::MAX; nn], vec![0.0f32; nn]);
            for s in p.windows(2) {
                let (a, b) = (s[0], s[1]);
                let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
                let l2 = (dx * dx + dz * dz).max(0.001);
                let r = REACH + a[3].max(b[3]);
                for j in range(a[1].min(b[1]) - r, a[1].max(b[1]) + r) {
                    for i in range(a[0].min(b[0]) - r, a[0].max(b[0]) + r) {
                        let (x, z) = (world(i), world(j));
                        let t = (((x - a[0]) * dx + (z - a[1]) * dz) / l2).clamp(0.0, 1.0);
                        let (ex, ez) = (x - a[0] - dx * t, z - a[1] - dz * t);
                        let g = (ex * ex + ez * ez).sqrt() - lerp(a[3], b[3], t);
                        let k = j * n + i;
                        if g < bd[k] {
                            bd[k] = g;
                            by[k] = lerp(a[2], b[2], t);
                        }
                    }
                }
            }
            for k in 0..nn {
                if bd[k] < REACH {
                    let w = pull(bd[k]);
                    sum[k] += w;
                    wy[k] += w * by[k];
                    gap[k] = gap[k].min(bd[k]);
                }
            }
        }
        for [cx, cz, rx, rz, yaw, hy, rect] in &q.halls {
            let r = rx.max(*rz) * 1.45 + REACH;
            let b = turn(-yaw);
            for j in range(cz - r, cz + r) {
                for i in range(cx - r, cx + r) {
                    let p = b * v3(world(i) - cx, 0.0, world(j) - cz);
                    let g = if *rect > 0.5 {
                        let (dx, dz) = (p.x.abs() - rx, p.z.abs() - rz);
                        v2(dx.max(0.0), dz.max(0.0)).length() + dx.max(dz).min(0.0)
                    } else {
                        (v2(p.x / rx, p.z / rz).length() - 1.0) * rx.min(*rz)
                    };
                    if g < REACH {
                        let k = j * n + i;
                        // середина зали рівна: її вага переважає дороги
                        let w = pull(g) * if g < -4.0 { 6.0 } else { 1.0 + 5.0 * ss(0.0, -4.0, g) };
                        sum[k] += w;
                        wy[k] += w * hy;
                        gap[k] = gap[k].min(g);
                    }
                }
            }
        }
        for k in 0..nn {
            if sum[k] > 0.0 {
                wy[k] /= sum[k];
            }
            // у серці старої землі підлогу вже пораховано
            if let Some(c) = core.map(|c| c[k]).filter(|c| *c > 0.0) {
                wy[k] = if sum[k] > 0.0 { lerp(wy[k], self.hm[k], c) } else { self.hm[k] };
                sum[k] = sum[k].max(0.01);
            }
        }
        let broad = Broad::new(n, &wy, &sum);
        if core.is_none() {
            let roads: Vec<&[[f32; 2]]> = def.roads.iter().map(|l| l.as_slice()).collect();
            self.road = near(&roads, 12, h0);
        }
        let core = |k: usize| core.map_or(0.0, |c| c[k]);
        let seed = def.stone_base;
        let (n1, n2, warp, ridge) = (noise(seed + 7, 0.014, 4), noise(seed + 21, 0.07, 3), noise(seed + 77, 0.045, 3), noise(seed + 5, 0.0065, 4));
        for j in 0..n {
            for i in 0..n {
                let k = j * n + i;
                let (x, z) = (world(i), world(j));
                // чия це сторона
                let (px, pz) = (x + warp(z * 0.3, x * 0.3) * 60.0, z + warp(x * 0.3 + 900.0, z * 0.3) * 60.0);
                let (mut s, mut best) = (0.0f32, (0.0f32, 0usize));
                let (mut up, mut to, mut tk, mut soft, mut rough, mut peak, mut step, mut floor) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
                let mut c = [0.0f32; 4];
                for (e, o) in q.outs.iter().enumerate() {
                    let d = ((px - o.x).powi(2) + (pz - o.z).powi(2)) / (o.r * o.r) + 0.02;
                    let w = 1.0 / (d * d * d);
                    s += w;
                    if w > best.0 {
                        best = (w, e);
                    }
                    if let Some(t) = o.to {
                        to += t * w;
                        tk += w;
                    } else {
                        up += o.up * w;
                    }
                    soft += o.soft * w;
                    rough += o.rough * w;
                    peak += o.peak * w;
                    step += o.step * w;
                    floor += o.floor * w;
                    for m in 0..3 {
                        c[m] += o.tint[m] * o.tint[3] * w;
                    }
                    c[3] += o.tint[3] * w;
                }
                let uk = s - tk;
                let (soft, rough, peak, step, floor) = (soft / s, rough / s, peak / s, step / s, floor / s);
                let a = c[3].max(0.0001);
                self.tint[k] = [c[0] / a, c[1] / a, c[2] / a, c[3] / s * (1.0 - core(k) * ss(4.0, 0.0, gap[k]))];
                self.zone[k] = best.1 as u8;
                // край коридору звивистий, але завжди лише ширший за задуманий
                let mut g = gap[k];
                if g > -2.0 && g < 60.0 && soft > 1.4 {
                    // у старих землях хвилі дрібніші, щоб стіна ніде не ставала пологою
                    g -= (warp(x, z) * 0.5 + 0.5).clamp(0.0, 1.0) * soft.min(if q.heart.is_some() { 3.4 } else { 7.0 }) * 0.8;
                }
                gap[k] = g;
                let fine = n2(x, z);
                let big = n1(x, z);
                let f = if sum[k] > 0.0 { wy[k] } else { broad.at(i, j) };
                let flat = f + (fine * (0.10 + floor * 0.25) + big * floor * 2.2) * (1.0 - core(k));
                let b = lerp(f, broad.at(i, j), ss(1.0, 14.0, g));
                // стіна: круто вгору, далі пологіше, а вдалині гори
                let climb = ss(0.0, soft * 0.62, g) * 0.72 + ss(soft * 0.8, soft + 26.0, g) * 0.28;
                let mut hi = b + up / uk.max(0.0001) * climb * (1.0 + big * 0.42) + rough * fine * ss(0.0, 7.0, g) + peak * (0.35 + ridge(x, z) * 1.1).max(0.0) * ss(14.0, 88.0, g);
                if step > 0.3 && g > 0.0 {
                    let t = (hi - b) / step + big * 0.8;
                    let q = t.floor() + ss(0.12, 0.62, t.fract());
                    hi = lerp(hi, b + (q - big * 0.8) * step, 0.85 * ss(0.5, 3.0, g));
                }
                // підніжжя старих стін завжди круте: на них не вилізти
                if q.heart.is_some() && g > 0.0 {
                    hi = hi.max(b + lerp(2.7, 4.6, core(k)) * ss(0.0, lerp(1.5, 1.9, core(k)), g));
                }
                let lo = to / tk.max(0.0001) + rough * fine * ss(2.0, 10.0, g) + big * rough * ss(4.0, 30.0, g);
                let kd = tk / s;
                // між «угору» й «униз» різкий перелом, щоб не було пласкої середини, куди можна вийти
                let kd = if q.heart.is_some() { ss(0.49, 0.51, kd) } else { ss(0.42, 0.58, kd) };
                let up_h = lerp(flat, hi, ss(0.0, 0.8, g));
                let dn_h = lerp(flat, lo, ss(0.0, soft, g));
                self.hm[k] = lerp(up_h, dn_h, kd);
            }
        }
        // розколини
        for c in &q.cuts {
            let r = c.w + c.soft + 3.0;
            for s in c.p.windows(2) {
                let (dx, dz) = (s[1][0] - s[0][0], s[1][1] - s[0][1]);
                let l2 = (dx * dx + dz * dz).max(0.001);
                for j in range(s[0][1].min(s[1][1]) - r, s[0][1].max(s[1][1]) + r) {
                    for i in range(s[0][0].min(s[1][0]) - r, s[0][0].max(s[1][0]) + r) {
                        let (x, z) = (world(i), world(j));
                        let t = (((x - s[0][0]) * dx + (z - s[0][1]) * dz) / l2).clamp(0.0, 1.0);
                        let d = dist2(x, z, s[0][0] + dx * t, s[0][1] + dz * t) + warp(x, z) * 1.6;
                        let k = j * n + i;
                        let to = c.to + n2(x, z) * 0.6;
                        // у серці річку вже прокопано, там різати треба лише стіни
                        let own = 1.0 - core(k) * ss(3.0, 0.0, gap[k]);
                        // між стінами вода лежить від кручі до кручі, без берега, яким можна піти
                        let soft = if q.heart.is_some() { lerp(c.soft, 1.6, ss(1.0, 5.0, gap[k])) } else { c.soft };
                        self.hm[k] = lerp(self.hm[k], self.hm[k].min(to), ss(c.w + soft, c.w, d) * own);
                    }
                }
            }
        }
        for m in &q.mounds {
            let r = m[2];
            for j in range(m[1] - r, m[1] + r) {
                for i in range(m[0] - r, m[0] + r) {
                    let (x, z) = (world(i), world(j));
                    let k = j * n + i;
                    let d = dist2(x, z, m[0], m[1]) * (1.0 + warp(x * 1.7, z * 1.7) * 0.35);
                    self.hm[k] += m[3] * ss(r, r * (1.0 - 0.2 - 0.75 * (1.0 - m[4])), d) * ss(0.5, 6.0, gap[k]);
                }
            }
        }
        // рівні майданчики: висота -999 означає «як дорога в середині»
        for f in &def.flats {
            let c = self.cell(f[0], f[1]);
            let to = if f[4] < -900.0 { if sum[c] > 0.0 { wy[c] } else { self.hm[c] } } else { f[4] };
            let r = f[2] + f[3];
            for j in range(f[1] - r, f[1] + r) {
                for i in range(f[0] - r, f[0] + r) {
                    let (x, z) = (world(i), world(j));
                    let k = j * n + i;
                    let w = ss(r, f[2] * 0.85, dist2(x, z, f[0], f[1])) * ss(1.5, -1.0, gap[k]);
                    self.hm[k] = lerp(self.hm[k], to + n2(x, z) * 0.12, w);
                }
            }
        }
        // вузькі щілини між залами й дорогою засипано: у них нога застрягала б
        for _ in 0..if self.land.wild() { 2 } else { 0 } {
            let was = self.hm.clone();
            for j in 3..n - 3 {
                for i in 3..n - 3 {
                    let k = j * n + i;
                    if gap[k] > 3.0 {
                        continue;
                    }
                    let top = [2, 2 * n, 2 * n + 2, 2 * n - 2].into_iter().map(|d| was[k - d].min(was[k + d])).fold(f32::MIN, f32::max);
                    if top > was[k] + 0.35 {
                        self.hm[k] = top - 0.1;
                    }
                }
            }
        }
        // крутуваті переходи між залами різної висоти стають пологішими; самі кручі лишаються
        for _ in 0..if self.land.wild() { 4 } else { 0 } {
            let was = self.hm.clone();
            for j in 1..n - 1 {
                for i in 1..n - 1 {
                    let k = j * n + i;
                    if gap[k] > -0.5 {
                        continue;
                    }
                    let near = [k - 1, k + 1, k - n, k + n];
                    let top = near.iter().map(|q| (was[*q] - was[k]).abs()).fold(0.0, f32::max);
                    if (0.55..1.3).contains(&top) {
                        self.hm[k] = was[k] * 0.4 + near.iter().map(|q| was[*q]).sum::<f32>() * 0.15;
                    }
                }
            }
        }
        // помости лягають кінцями на землю
        let turned = turn_of(self.land);
        // вода відступила: дно підіймається, і ним можна йти
        if let Some([top, left]) = turned.and_then(|t| t.drain) {
            for h in &mut self.hm {
                if *h < top {
                    *h = top + (*h - top) * left;
                }
            }
        }
        for d in q.decks.iter().chain(turned.iter().flat_map(|t| &t.decks)) {
            let dir = v2(d.b[0] - d.a[0], d.b[2] - d.a[2]).normalized_or_zero();
            let end = |p: [f32; 3], s: f32| {
                let c = self.cell(p[0] + dir.x * s * 2.2, p[2] + dir.y * s * 2.2);
                v3(p[0], if p[1] < -900.0 { self.hm[c] + 0.06 } else { p[1] }, p[2])
            };
            let deck = Deck { a: end(d.a, -1.0), b: end(d.b, 1.0), w: d.w, arc: d.arc, lap: d.lap, kind: d.kind.s(), need: d.need, open: std::cell::Cell::new(d.need.is_none_or(|b| past(&b))) };
            for (p, s) in [(deck.a, -1.0), (deck.b, 1.0)] {
                // перед мостом широкий рівний майданчик: повз поручні не зсунешся
                let r = d.w * 0.5 + if self.land.wild() { 5.2 } else { 3.5 };
                for j in range(p.z - r, p.z + r) {
                    for i in range(p.x - r, p.x + r) {
                        let (x, z) = (world(i), world(j));
                        let along = ((x - p.x) * dir.x + (z - p.z) * dir.y) * s;
                        if along < -0.9 {
                            continue;
                        }
                        let k = j * n + i;
                        self.hm[k] = lerp(self.hm[k], p.y - 0.05, ss(r, r - 2.6, dist2(x, z, p.x, p.z)) * ss(2.0, 0.0, gap[k]));
                    }
                }
            }
            // горби ґрунту не стирчать крізь настил, що лежить на землі
            let r = d.w * 0.5 + 2.0;
            for j in range(deck.a.z.min(deck.b.z) - r, deck.a.z.max(deck.b.z) + r) {
                for i in range(deck.a.x.min(deck.b.x) - r, deck.a.x.max(deck.b.x) + r) {
                    let k = j * n + i;
                    if gap[k] < 1.0 && let Some(h) = deck.over(world(i), world(j), 1.6) {
                        self.hm[k] = self.hm[k].min(h - 0.06);
                    }
                    // і не западають під ним: на настил сходять звідусіль без приступки
                    if gap[k] < 0.5 && let Some(h) = deck.over(world(i), world(j), 2.0) {
                        let (_, side) = deck.local(world(i), world(j));
                        let miss = h - 0.06 - self.hm[k];
                        if miss > 0.0 {
                            self.hm[k] += miss * ss(1.7, 0.8, miss) * ss(d.w * 0.5 + 2.0, d.w * 0.5 + 0.4, side.abs()) * ss(0.5, -1.2, gap[k]);
                        }
                    }
                }
            }
            self.decks.push(deck);
        }
        if let Some(t) = turned {
            let spring = [0.2, 0.27, 0.12, 0.92];
            for k in 0..nn {
                if t.soil[3] > 0.0 {
                    let c = &mut self.tint[k];
                    let a = t.soil[3];
                    *c = [lerp(c[0], t.soil[0], a), lerp(c[1], t.soil[1], a), lerp(c[2], t.soil[2], a), c[3].max(a)];
                }
                let (x, z) = (world(k % n), world(k / n));
                let w = t.melt.iter().map(|m| ss(m[2], m[2] * 0.7, dist2(x, z, m[0], m[1]) + warp(x, z) * 9.0)).fold(0.0, f32::max);
                if w > 0.0 {
                    let c = self.tint[k];
                    self.tint[k] = std::array::from_fn(|e| lerp(c[e], spring[e], w));
                }
            }
        }
        for k in 0..nn {
            let own = match self.land {
                Land::Home | Land::Bog => (6.0 + self.hm[k] * 5.0).max(0.0),
                Land::Wild(_) => ((self.hm[k] - WATER) * 5.0 + 3.0).max(0.0),
                _ => 99.0,
            };
            // розтале озеро вже не крига
            let own = if turned.is_some() && self.land == Land::Snow { 99.0 } else { own };
            self.riv[k] = if turned.is_some() { own } else { lerp(own, self.riv[k].min(99.0), core(k)) };
        }
        if let Some(r) = &q.roof {
            let v = Vault { n1: Box::new(noise(seed + 31, 0.021, 4)), n2: Box::new(noise(seed + 32, 0.06, 2)), broad: broad.h.clone(), side: broad.n, h: h0 as f32, q: r };
            VAULT.with(|c| *c.borrow_mut() = Some(Rc::new(v)));
        } else {
            VAULT.with(|c| c.borrow_mut().take());
        }
        self.gap = gap;
        if self.land.wild() {
            self.paint_wild(q);
        }
    }
    fn paint_wild(&mut self, q: &'static WildDef) {
        let t = &q.tone;
        let m = &mut self.ground;
        for (k, c) in [("low", t.low), ("high", t.high), ("path_a", t.path), ("path_b", t.path2), ("rock_a", t.rock), ("rock_b", t.rock2), ("shore", t.shore)] {
            m.set_shader_parameter(k, &v(c).to_variant());
        }
        for (k, x) in [("face", t.face), ("road", t.road), ("gloss", t.gloss), ("strata", t.strata), ("wet", if q.liquid == "water" { 1.0 } else { 0.0 }), ("shore_y", if matches!(q.liquid.as_str(), "water" | "lava" | "glow") { 0.75 } else { -90.0 })] {
            m.set_shader_parameter(k, &x.to_variant());
        }
        let four = |c: [f32; 4]| Vector4::new(c[0], c[1], c[2], c[3]).to_variant();
        m.set_shader_parameter("vein", &four(t.vein));
        m.set_shader_parameter("cap", &four(t.cap));
        if matches!(q.liquid.as_str(), "lava" | "glow") {
            m.set_shader_parameter("under", &four([t.liq[0], t.liq[1], t.liq[2], 1.0]));
        }
        if q.liquid.is_empty() || turn_of(self.land).is_some_and(|t| t.drain.is_some()) {
            return;
        }
        let bed = self.sea();
        let mut w = match q.liquid.as_str() {
            "lava" | "glow" => shader("molten"),
            "ash" | "cloud" => shader("drift"),
            _ => {
                self.water = Some(bed);
                return;
            }
        };
        for k in ["bed_tex", "noise", "half_"] {
            w.set_shader_parameter(k, &bed.get_shader_parameter(k));
        }
        match q.liquid.as_str() {
            "lava" | "glow" => {
                w.set_shader_parameter("hot", &v(t.liq).to_variant());
                w.set_shader_parameter("deep", &v(t.liq2).to_variant());
                w.set_shader_parameter("crust", &(if q.liquid == "lava" { 1.0 } else { 0.0 }).to_variant());
            }
            k => {
                w.set_shader_parameter("lit", &v(t.liq).to_variant());
                w.set_shader_parameter("deep", &v(t.liq2).to_variant());
                w.set_shader_parameter("airy", &(if k == "cloud" { 1.0 } else { 0.0 }).to_variant());
                w.set_shader_parameter("tall", &(if k == "cloud" { 9.0 } else { 2.6 }).to_variant());
                w.set_shader_parameter("speed", &(if k == "cloud" { 1.0 } else { 0.55 }).to_variant());
            }
        }
        self.water = Some(w);
    }
    /// Барва землі на карті.
    pub fn map_wild(&self, x: f32, z: f32, h: f32) -> Color {
        let Some(t) = tone(self.land) else { return Color::WHITE };
        let lift = |c: [f32; 3], k: f32| {
            // темні землі на карті світліші, ніж насправді
            let c = col(c);
            let m = c.r.max(c.g).max(c.b).max(0.05);
            times(c, (0.62 / m).clamp(1.0, 2.6) * k).with_alpha(1.0)
        };
        let g = self.open(x, z);
        let low = h < WATER;
        if low && self.water.is_some() {
            return times(lift(t.liq, 1.0).lerp(lift(t.liq2, 1.0), ss(0.0, -4.0, h) as f64), 0.8).with_alpha(1.0);
        }
        let floor = lift([(t.low[0] + t.high[0]) * 0.5, (t.low[1] + t.high[1]) * 0.5, (t.low[2] + t.high[2]) * 0.5], 1.05);
        floor.lerp(times(lift(t.rock2, 0.62), 1.0).with_alpha(1.0), ss(0.0, 5.0, g) as f64)
    }
}

// ---------- світло ----------
impl World {
    fn wild_light(&mut self) {
        let Some(t) = tone(self.land) else { return };
        self.env.set_adjustment_saturation(t.sat);
        if self.def.cycle {
            self.daylight();
        } else {
            self.still_light();
        }
    }
    /// Незмінне світло землі, де доба не минає.
    fn still_light(&mut self) {
        let Some(t) = tone(self.land) else { return };
        self.sky.paint(&crate::sky::Tone::day(self.land));
        let e = &mut self.env;
        e.set_ambient_source(if t.amb_col.is_some() { AmbientSource::COLOR } else { AmbientSource::SKY });
        if let Some(c) = t.amb_col {
            e.set_ambient_light_color(col(c));
        }
        e.set_ambient_light_energy(t.amb);
        e.set_fog_density(t.fog);
        e.set_fog_light_color(col(t.sky.haze));
        e.set_fog_sun_scatter(0.12);
        e.set_fog_aerial_perspective(0.25);
        self.sun.set_color(rgb(t.sun[0], t.sun[1], t.sun[2]));
        self.sun.set_param(Param::ENERGY, t.sun[3]);
        let (p, a) = (t.sun_at[0], t.sun_at[1]);
        self.sun.set_rotation_degrees(v3(p, a, 0.0));
        self.sky.sun = crate::sky::v4(p, a, if t.sky.night > 0.5 { 0.0 } else { 1.0 });
        self.sky.moon = crate::sky::v4(p, a, if t.sky.night > 0.5 { 1.0 } else { 0.0 });
        self.sky.fog = t.fog;
        self.shelter();
    }
    /// Накладає світло склепіння поверх світла доби.
    pub(crate) fn shelter(&mut self) {
        let Some(c) = tone(self.land).and_then(|t| t.cave.as_ref()) else { return };
        let k = self.wild.as_ref().map_or(0.0, |w| w.cave);
        let e = &mut self.env;
        if k <= 0.001 {
            return;
        }
        let mix = |a: f32, b: f32| lerp(a, b, k);
        let was = e.get_fog_density();
        e.set_fog_density(mix(was, c.fog * if self.sky.in_field() { 0.5 } else { 1.0 }));
        let haze = e.get_fog_light_color().lerp(col(c.haze), k as f64);
        e.set_fog_light_color(haze);
        e.set_fog_sun_scatter(0.0);
        e.set_fog_aerial_perspective(mix(0.35, 0.0));
        if k > 0.35 {
            e.set_ambient_source(AmbientSource::COLOR);
            e.set_ambient_light_color(col(c.amb_col));
        }
        let was = e.get_ambient_light_energy();
        e.set_ambient_light_energy(mix(was, c.amb));
        let s = self.sun.get_color().lerp(rgb(c.sun[0], c.sun[1], c.sun[2]), k as f64);
        self.sun.set_color(s);
        let p = mix(self.sun.get_param(Param::ENERGY), c.sun[3]);
        self.sun.set_param(Param::ENERGY, p);
    }
    /// Щокадру: чи героїня під склепінням, і чи не заважає воно камері бою.
    pub(crate) fn under_roof(&mut self, dt: f32, at: Vector3, field: bool, jump: bool) {
        let Some(q) = self.def.wild.as_ref().and_then(|q| q.roof.as_ref()) else { return };
        let Some(w) = self.wild.as_mut() else { return };
        for r in &mut w.roof {
            if r.is_visible() == field {
                r.set_visible(!field);
            }
        }
        let want = mask(q, at.x, at.z);
        let was = w.cave;
        w.cave = if jump || dt == 0.0 { want } else { was + (want - was).clamp(-dt / 1.6, dt / 1.6) };
        if (w.cave - was).abs() > 0.0001 {
            if self.def.cycle { self.daylight() } else { self.still_light() }
        }
    }
}

// ---------- наповнення ----------
/// Те, що земля з даних тримає для себе.
#[derive(Default)]
pub struct Wild {
    pub cave: f32,
    roof: Vec<Gd<MeshInstance3D>>,
    /// Зрізи: хто їх тримає, що сховати чи показати, тіла; `true` для мосту, що з'являється.
    locks: Vec<Lock>,
}
struct Lock {
    need: crate::db::Id,
    nodes: Vec<Gd<Node3D>>,
    cols: Vec<Gd<CollisionShape3D>>,
    /// Номер помосту, якщо це міст.
    deck: Option<usize>,
    done: bool,
}
/// Модель, світло й міра однієї речі.
#[derive(Clone)]
pub struct Thing {
    pub mesh: Gd<ArrayMesh>,
    pub lights: Vec<(Vector3, Color, f32)>,
    pub solid: f32,
    /// Опори прохідних речей: x, z, радіус.
    pub posts: Vec<(f32, f32, f32)>,
}
/// Річ за назвою: `@…` росте тут, решта береться з пам'ятників рас.
fn thing(kind: &str, seed: u64) -> Thing {
    if kind.starts_with('@') {
        return growth::grow(kind, seed);
    }
    if kind.contains('/') {
        let m = merged(&[art::part(kind, Transform3D::IDENTITY)], Color::WHITE);
        let mesh = m.get_mesh().unwrap().cast::<ArrayMesh>();
        m.free();
        return Thing { mesh, lights: vec![], solid: 0.6, posts: vec![] };
    }
    // чого раса не має, замінює найближче: людські землі обходяться без стягів і других хат
    let has = |k: &str| monument::KINDS.contains(&k);
    let near = if has(kind) {
        kind.to_string()
    } else {
        let (kin, what) = kind.split_once('_').unwrap_or((kind, ""));
        let k = format!("{kin}_{}", if what.starts_with("house") { "house" } else if what == "banner" || what == "fence" { "lamp" } else { "prop1" });
        if has(&k) { k } else { "salt_prop1".into() }
    };
    let kind = near.as_str();
    let m = monument::build(kind, seed);
    Thing { mesh: monument::mesh(kind, seed), lights: m.lights, solid: m.solid, posts: m.posts }
}
/// Чи зникло це зі зміною землі.
fn gone(t: Option<&Turn>, kind: &str) -> bool {
    t.is_some_and(|t| t.hide.iter().any(|h| kind.starts_with(h.s())))
}
/// Зайняті місця: x, z, радіус.
struct Taken(HashMap<(i32, i32), Vec<[f32; 3]>>);
impl Taken {
    const CELL: f32 = 24.0;
    fn add(&mut self, x: f32, z: f32, r: f32) {
        self.0.entry(((x / Self::CELL).floor() as i32, (z / Self::CELL).floor() as i32)).or_default().push([x, z, r]);
    }
    fn free(&self, x: f32, z: f32, r: f32) -> bool {
        let (a, b) = ((x / Self::CELL).floor() as i32, (z / Self::CELL).floor() as i32);
        (-1..=1).all(|j| (-1..=1).all(|i| self.0.get(&(a + i, b + j)).is_none_or(|l| l.iter().all(|q| dist2(q[0], q[1], x, z) > q[2] + r))))
    }
}

impl World {
    /// Будує землю з даних.
    pub async fn build_wild(&mut self, ld: &Loader) {
        let q = self.def.wild.as_ref().expect("земля без даних");
        self.wild = Some(Wild::default());
        ld.step(0.3, "Креслю дорогу").await;
        self.light();
        self.raise_roof(q);
        self.wild_light();
        ld.step(0.42, "Зводжу мости").await;
        self.lay_decks();
        self.seal_up(q);
        if q.walls == "ruin" && q.liquid == "water" {
            self.roofs(q);
        }
        ld.step(0.5, "Ставлю пам'ятники").await;
        self.adorn(q);
        ld.step(0.65, "Саджу все, що росте").await;
        self.strew(q);
        for l in &q.lamps {
            self.far_lamp(rgb(l[3], l[4], l[5]), l[6], l[7], v3(l[0], self.t.footing(v3(l[0], 900.0, l[2])).max(WATER) + l[1], l[2]), 70.0);
        }
        self.quality();
        ld.step(0.8, "Кличу людей").await;
        self.stones();
        self.finds();
        self.gates(q);
        if let Some(w) = self.wild.as_mut() {
            w.cave = 0.0;
        }
        self.wild_light();
    }
    /// Дві брами: назад і далі за порядком кампанії.
    fn gates(&mut self, q: &'static WildDef) {
        let id = self.land.id();
        for (at, to, word) in [(q.gate_in, prev(id), "Повернутися"), (q.gate_out, next(id), "Далі")] {
            let Some(to) = to else { continue };
            let c = if word == "Далі" { rgb(1.0, 0.78, 0.35) } else { rgb(0.4, 0.75, 1.0) };
            self.portal(on(at[0], at[1]), c, 1.35, open(to) || word != "Далі");
            self.spot(Act::Gate(to), at[0], at[1], 3.2, &format!("{word}: {}", db().lands[to].title));
        }
    }
    /// Брама, через яку приходять із попередньої землі.
    pub(crate) fn way_in(&mut self, to: &'static str, c: Color, label: &str) {
        let q = self.def.wild.as_ref().unwrap().gate_in;
        self.portal(on(q[0], q[1]), c, 1.3, true);
        self.spot(Act::Gate(to), q[0], q[1], 3.2, label);
    }
    /// Брама далі: відкривається, коли історію землі пройдено.
    pub(crate) fn way_out(&mut self, to: &'static str, c: Color, open: bool, label: &str) {
        let q = self.def.wild.as_ref().unwrap().gate_out;
        self.portal(on(q[0], q[1]), c, 1.3, open);
        self.spot(Act::Gate(to), q[0], q[1], 3.2, label);
    }
    /// Коридори довкола рукотворної середини перших земель: мости, пам'ятники, усе, що росте на стінах.
    pub(crate) fn outskirts(&mut self) {
        let q = self.def.wild.as_ref().unwrap();
        self.wild = Some(Wild::default());
        self.lay_decks();
        self.seal_up(q);
        let from = self.root.get_child_count();
        self.adorn(q);
        if self.land == Land::Snow {
            self.snow_since(from);
        }
        for l in &q.lamps {
            self.far_lamp(rgb(l[3], l[4], l[5]), l[6], l[7], on(l[0], l[2]) + v3(0.0, l[1], 0.0), 70.0);
        }
    }
    /// Ліс і скелі по стінах: останніми, бо обходять усе, що вже стоїть.
    pub(crate) fn wake(&mut self) {
        if let Some(q) = &self.def.wild {
            self.strew(q);
        }
    }
    /// Безпечне місце, якщо збережене опинилося в стіні чи воді: найближчий камінь мандрів.
    pub fn shelter_from(&self, at: [f32; 2]) -> Option<[f32; 2]> {
        let q = self.def.wild.as_ref()?;
        let bad = |x: f32, z: f32, r: f32| {
            let t = &self.t;
            let deck = t.decks.iter().any(|d| d.open.get() && d.over(x, z, 0.0).is_some());
            x.abs().max(z.abs()) > t.edge() || !deck && (t.open(x, z) > -r || t.normal(x, z).y < 0.7 || t.height(x, z) < WATER) || self.blockers.iter().any(|b| dist2(b[0], b[1], x, z) < b[2])
        };
        // рукотворний міст Вільшанки стоїть над водою
        let bridge = self.land == Land::Home && (at[0] - 18.0).abs() < 3.0 && (-33.0..-8.0).contains(&at[1]);
        if bridge || !bad(at[0], at[1], 0.0) {
            return None;
        }
        let mut l: Vec<[f32; 2]> = self.def.stones.iter().map(|s| [s.x, s.z]).chain([q.gate_in]).collect();
        l.sort_by(|a, b| dist2(a[0], a[1], at[0], at[1]).total_cmp(&dist2(b[0], b[1], at[0], at[1])));
        l.iter().flat_map(|s| (3..200).map(move |k| (k as f32 * 2.4, 0.4 * (k as f32).sqrt() + 1.6)).map(move |(a, r)| [s[0] + r * a.cos(), s[1] + r * a.sin()])).find(|p| !bad(p[0], p[1], 1.2))
    }

    // ---------- склепіння ----------
    fn raise_roof(&mut self, q: &'static WildDef) {
        let Some(vault) = VAULT.with(|c| c.borrow().clone()) else { return };
        const S: f32 = 6.0;
        const K: i32 = 16;
        let h = self.t.h as f32;
        let n = (h * 2.0 / S) as i32;
        let mut m = shader("wild_ground");
        for k in ["noise", "det", "bmp", "low", "high", "path_a", "path_b", "rock_a", "rock_b", "strata", "vein"] {
            m.set_shader_parameter(k, &self.t.ground.get_shader_parameter(k));
        }
        for (k, c) in [("low", q.tone.rock), ("high", q.tone.rock2)] {
            m.set_shader_parameter(k, &v(c).to_variant());
        }
        m.set_shader_parameter("face", &2.0.to_variant());
        let t = self.t.clone();
        let at = |i: i32, j: i32| {
            let (x, z) = (i as f32 * S - h, j as f32 * S - h);
            v3(x, vault.at(x, z, t.open(x, z)), z)
        };
        let bury = |p: Vector3| p.y < t.height(p.x, p.z) - 5.0 || vault.mask(p.x, p.z) < 0.02;
        for cj in 0..=n / K {
            for ci in 0..=n / K {
                let mut st = SurfaceTool::new_gd();
                st.begin(PrimitiveType::TRIANGLES);
                let mut some = false;
                for j in cj * K..((cj + 1) * K).min(n) {
                    for i in ci * K..((ci + 1) * K).min(n) {
                        let p = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
                        if p.iter().all(|p| bury(*p)) {
                            continue;
                        }
                        some = true;
                        for e in [0usize, 2, 1, 0, 3, 2] {
                            let (a, b) = ([i, i + 1, i + 1, i][e], [j, j, j + 1, j + 1][e]);
                            let nn = -v3(at(a - 1, b).y - at(a + 1, b).y, S * 2.0, at(a, b - 1).y - at(a, b + 1).y).normalized();
                            st.set_color(rgba(0.0, 0.0, 0.0, 0.0));
                            st.set_normal(nn);
                            st.set_uv2(Vector2::ZERO);
                            st.add_vertex(p[e]);
                        }
                    }
                }
                if some {
                    st.index();
                    st.set_material(&m);
                    let mut o = mi(&st.commit().unwrap());
                    no_shadow(&mut o);
                    self.add(&o);
                    self.wild.as_mut().unwrap().roof.push(o);
                }
            }
        }
    }
    /// Висота склепіння над точкою.
    fn vault(&self, x: f32, z: f32) -> Option<f32> {
        let v = VAULT.with(|c| c.borrow().clone())?;
        (v.mask(x, z) > 0.9).then(|| v.at(x, z, self.t.open(x, z)))
    }

    // ---------- мости ----------
    fn lay_decks(&mut self) {
        let t = self.t.clone();
        for (k, d) in t.decks.iter().enumerate() {
            let n = growth::deck(d, k as u64);
            let mut nodes: Vec<Gd<Node3D>> = vec![];
            let mut cols = vec![];
            for m in n {
                self.add(&m);
                nodes.push(m.upcast());
            }
            // тіло мосту: короткі плити вздовж дуги й поручні, щоб не впасти
            let len = d.len();
            let cut = (len / 2.0).ceil() as i32;
            let dir = v3(d.b.x - d.a.x, 0.0, d.b.z - d.a.z) / len;
            let side = v3(-dir.z, 0.0, dir.x);
            let at = |t: f32| d.a + dir * (len * t) + v3(0.0, d.at(t) - d.a.y, 0.0);
            for i in 0..cut {
                let (a, b) = (at(i as f32 / cut as f32), at((i + 1) as f32 / cut as f32));
                let turn = aim(b - a);
                let mut put = |o: Vector3, size: Vector3| {
                    let mut s = BoxShape3D::new_gd();
                    s.set_size(size);
                    let mut c = CollisionShape3D::new_alloc();
                    c.set_shape(&s);
                    c.set_transform(xform(turn, (a + b) * 0.5 + o));
                    self.body.add_child(&c);
                    cols.push(c);
                };
                let l = (b - a).length() + 0.08;
                put(v3(0.0, -0.25, 0.0), v3(d.w, 0.5, l));
                // там, де настил лежить на землі, на нього заходять і збоку
                let m = (a + b) * 0.5;
                if m.y - t.height(m.x, m.z) < 0.16 {
                    continue;
                }
                for s in [-1.0, 1.0] {
                    put(side * (s * (d.w * 0.5 + 0.05)) + v3(0.0, 0.6, 0.0), v3(0.2, 1.5, l));
                }
            }
            if let Some(need) = d.need {
                self.wild.as_mut().unwrap().locks.push(Lock { need, nodes, cols, deck: Some(k), done: false });
            }
        }
    }

    /// Завали на зрізах.
    fn seal_up(&mut self, q: &'static WildDef) {
        for (i, s) in q.seals.iter().enumerate() {
            let side = turn(s.yaw) * v3(1.0, 0.0, 0.0);
            let n = (s.w / 2.2).ceil() as i32 + 1;
            let mut nodes = vec![];
            for k in -n..=n {
                let p = v3(s.x, 0.0, s.z) + side * (k as f32 * 2.1);
                let o = thing(&s.kind, (i as i32 + k + 9) as u64 % 4 + 1);
                let mut m = mi(&o.mesh);
                m.set_transform(xform(turn(s.yaw + k as f32 * 70.0), on(p.x, p.z) - v3(0.0, 0.6, 0.0)));
                self.add(&m);
                nodes.push(m.upcast());
            }
            let mut b = BoxShape3D::new_gd();
            b.set_size(v3(s.w * 2.0 + 13.0, 9.0, 3.4));
            let c = self.shape(&b.upcast(), on(s.x, s.z) + v3(0.0, 3.0, 0.0), s.yaw);
            self.wild.as_mut().unwrap().locks.push(Lock { need: s.need, nodes, cols: vec![c], deck: None, done: false });
        }
        self.unlock(true);
    }
    /// Показує мости й прибирає завали, чиїх сторожів уже здолано.
    pub(crate) fn unlock(&mut self, first: bool) {
        let Some(w) = self.wild.as_mut() else { return };
        for l in &mut w.locks {
            let on = past(&l.need);
            if l.done || (!on && !first) {
                continue;
            }
            // міст є, коли здолано; завал навпаки
            let shown = on == l.deck.is_some();
            l.nodes.iter_mut().for_each(|n| n.set_visible(shown));
            l.cols.iter_mut().for_each(|c| c.set_disabled(!shown));
            if let Some(k) = l.deck {
                self.t.decks[k].open.set(on);
            }
            l.done = on;
            if on && !first {
                g::toast("Відкрився коротший шлях");
            }
        }
    }

    /// Доми, чиї дахи стали вулицями: мури з вікнами йдуть у воду, по краю парапет із проходами до мостів.
    fn roofs(&mut self, q: &'static WildDef) {
        let t = self.t.clone();
        for (i, h) in q.halls.iter().enumerate().filter(|q| q.1[6] > 0.5) {
            let mut f = forge::Forge::new(i as u64 + 70);
            let (x0, z0, rx, rz, y0) = (h[0], h[1], h[2], h[3], h[5]);
            let mid = v3(x0, 0.0, z0);
            let tone = [rgb(0.80, 0.86, 0.84), rgb(0.95, 0.88, 0.78), rgb(0.72, 0.74, 0.80), rgb(0.86, 0.80, 0.80)][i % 4];
            let skin = ["stone", "plaster", "cobble"][i % 3];
            for side in 0..4 {
                let r = turn(90.0 * side as f32);
                let (half, off) = if side % 2 == 0 { (rx, rz) } else { (rz, rx) };
                let n = (half * 2.0 / 3.0).round() as i32;
                for k in 0..n {
                    let a = (k as f32 + 0.5) / n as f32 * half * 2.0 - half;
                    let w = half * 2.0 / n as f32;
                    let p = r * v3(a, 0.0, off + 0.75);
                    f.block(skin, xform(r, p + v3(0.0, y0 * 0.5 - 2.4, 0.0)), v3(w + 0.02, y0 + 4.2, 0.7), tone);
                    // карниз і пілястри
                    f.block("stone", xform(r, r * v3(a, 0.0, off + 0.95) + v3(0.0, y0 - 0.42, 0.0)), v3(w + 0.02, 0.35, 0.8), tone * 1.1);
                    if k % 2 == 0 {
                        f.block("stone", xform(r, r * v3(a - w * 0.5, 0.0, off + 1.15) + v3(0.0, y0 * 0.5 - 2.0, 0.0)), v3(0.55, y0 + 3.6, 0.4), tone * 0.85);
                    } else if y0 > 2.4 {
                        let h = (y0 - 1.6).min(2.2);
                        f.block("plain", xform(r, r * v3(a, 0.0, off + 1.08) + v3(0.0, y0 - 0.9 - h * 0.5, 0.0)), v3(1.1, h, 0.12), rgb(0.05, 0.09, 0.11));
                        f.block("wood", xform(r, r * v3(a, 0.0, off + 1.16) + v3(0.0, y0 - 0.9 - h * 0.5, 0.0)), v3(0.1, h, 0.08), rgb(0.5, 0.45, 0.4));
                    }
                    // парапет: пропускаємо кінці мостів, подекуди він обвалився
                    let g = mid + r * v3(a, 0.0, off - 0.1);
                    let door = t.decks.iter().any(|d| d.over(g.x, g.z, 2.6).is_some());
                    if !door && f.d.next() > 0.14 {
                        f.block("stone", xform(r, r * v3(a, 0.0, off + 0.35) + v3(0.0, y0 + 0.35, 0.0)), v3(w + 0.02, 0.9, 0.5), tone);
                        f.block("stone", xform(r, r * v3(a, 0.0, off + 0.35) + v3(0.0, y0 + 0.86, 0.0)), v3(w + 0.02, 0.16, 0.72), tone * 0.8);
                    }
                }
            }
            let m = mi_at(&f.mesh(), mid);
            self.add(&m);
        }
    }

    // ---------- пам'ятники й розсип ----------
    fn adorn(&mut self, q: &'static WildDef) {
        let mut made: HashMap<(String, u64), Thing> = HashMap::new();
        let turned = turn_of(self.land);
        let dry = self.t.water.is_none();
        for (i, d) in q.decor.iter().filter(|d| !gone(turned, &d.kind)).chain(turned.iter().flat_map(|t| &t.decor)).enumerate() {
            let seed = (i % 4) as u64 + 1;
            let o = made.entry((d.kind.to_string(), seed)).or_insert_with(|| thing(&d.kind, seed)).clone();
            // судна й доми на дюні стоять на дюні, а те, що плавало, без води лягає на дно
            let ground = if d.hang { self.vault(d.x, d.z).unwrap_or(30.0) + 1.0 } else if d.float && !dry { WATER.max(self.t.height(d.x, d.z) - 0.4) } else { self.t.height(d.x, d.z) };
            let p = v3(d.x, ground + if d.float && dry { (d.dy * 0.3).max(-1.2) } else { d.dy }, d.z);
            let b = turn(d.yaw) * Basis::from_axis_angle(v3(0.0, 0.0, 1.0), rad(d.lean));
            let t = xform(b.scaled(Vector3::ONE * d.s), p);
            let mut m = mi(&o.mesh);
            m.set_transform(t);
            self.add(&m);
            let r = if d.hang { 0.0 } else { o.solid * d.s };
            if r > 0.05 {
                // великий радіус, ніж довкола проходу, тримають самі стіни
                if self.t.open(d.x, d.z) < r + 1.0 {
                    self.solid(d.x, d.z, r, 5.0);
                } else {
                    self.blockers.push([d.x, d.z, r]);
                }
            }
            if !d.hang && !d.float && o.solid < 0.05 {
                for (x, z, r) in &o.posts {
                    let q = t * v3(*x, 0.0, *z);
                    if self.t.open(q.x, q.z) < 3.0 {
                        self.solid(q.x, q.z, (r * d.s).max(0.2), 6.0);
                    }
                }
            }
            // великі речі світяться самі, справжніх ламп вистачить двох
            for (o, c, r) in o.lights.iter().take(if d.kind.ends_with("_big") { 2 } else { 1 }) {
                self.far_lamp(*c, 2.2, r * d.s.clamp(0.7, 1.6), t * *o, 62.0);
            }
        }
    }
    /// Що вже зайнято речами землі.
    fn busy(&self, q: &'static WildDef) -> Taken {
        let mut t = Taken(HashMap::new());
        let d = self.def;
        for s in &d.sites {
            // бойове коло велике: сітка зайнятого шукає лише в сусідніх клітинках
            t.add(s.x, s.z, 16.5);
        }
        d.boxes.iter().for_each(|b| t.add(b.x, b.z, 3.0));
        d.finds.iter().for_each(|b| t.add(b.x, b.z, 2.1));
        d.stones.iter().for_each(|b| t.add(b.x, b.z, 3.4));
        d.camps.iter().for_each(|b| t.add(b.x, b.z, 8.0));
        d.pois.iter().for_each(|p| t.add(p.x, p.z, match p.kind.s() { "hamlet" => 17.0, "altar" | "school" => 8.0, "shrine" => 6.5, _ => 4.0 }));
        q.spots.values().for_each(|p| t.add(p[0], p[1], 2.4));
        [q.gate_in, q.gate_out].iter().for_each(|p| t.add(p[0], p[1], 6.0));
        for k in &q.decks {
            let (a, b) = (v2(k.a[0], k.a[2]), v2(k.b[0], k.b[2]));
            let n = (a.distance_to(b) / 3.0).ceil() as i32;
            for i in -1..=n + 1 {
                let p = a.lerp(b, i as f32 / n as f32);
                t.add(p.x, p.y, k.w * 0.5 + 0.8);
            }
        }
        for s in &q.seals {
            t.add(s.x, s.z, s.w + 3.0);
        }
        for p in q.decor.iter().filter(|p| !p.hang) {
            t.add(p.x, p.z, 2.2 * p.s);
        }
        for b in &self.blockers {
            t.add(b[0], b[1], b[2].min(12.0));
        }
        t
    }
    fn strew(&mut self, q: &'static WildDef) {
        let mut taken = self.busy(q);
        let turned = turn_of(self.land);
        for (i, s) in q.scatter.iter().filter(|s| !gone(turned, &s.kind)).chain(turned.iter().flat_map(|t| &t.scatter)).enumerate() {
            self.strew_one(i, s, &mut taken);
        }
    }
    fn strew_one(&mut self, i: usize, s: &'static Scatter, taken: &mut Taken) {
        let mut d = Dice(0xA076_1D64_78BD_642F ^ ((i as u64 + 1) * 0x9E37_79B9) ^ (self.land.num() as u64) << 40);
        (0..4).for_each(|_| {
            d.next();
        });
        let turned = turn_of(self.land);
        let kind = turned.and_then(|t| t.swap.get(&s.kind)).unwrap_or(&s.kind).s();
        let dry = self.t.water.is_none();
        let nature = kind.starts_with("nature/");
        let grown = kind.strip_prefix("own/");
        let own = !nature && !kind.contains('/');
        // у старих землях середина вже дорога, тож різновидів там менше, а клаптики більші
        let old = self.def.wild.as_ref().is_some_and(|q| q.heart.is_some());
        let many = if own { if s.n < 12 || old { 2 } else { 3 } } else { 1 };
        let leaf = turned.and_then(|t| t.leaf).filter(|_| nature && !kind.contains("Rock"));
        let tint = leaf.map_or(s.tint.map_or(Color::WHITE, col), col);
        let shapes: Vec<(crate::world::MeshPart, Thing)> = (0..many)
            .map(|k| {
                if nature {
                    let path = &kind[7..];
                    let tall = if path.contains("Tree") || path.contains("Pine") { 7.0 } else { 1.5 };
                    let m = self.mesh_of(path, tall, if tall > 2.0 { 0.08 } else { 0.1 }, tint, 0.35);
                    self.season(&m, path);
                    let w = if path.contains("Rock") { 1.3 } else if path.starts_with("Tw") { 0.7 } else if tall > 2.0 { 0.38 } else { 0.0 };
                    (m.clone(), Thing { mesh: Default::default(), lights: vec![], solid: w, posts: vec![] })
                } else if let Some(n) = grown {
                    (self.own_mesh(n), Thing { mesh: Default::default(), lights: vec![], solid: if n == "@Glass" { 0.5 } else { 0.32 }, posts: vec![] })
                } else {
                    let t = thing(kind, k as u64 + 11 + i as u64 * 7);
                    let mut mesh = t.mesh.clone();
                    if s.tint.is_some() {
                        mesh = tinted(&mesh, tint);
                    }
                    ((mesh.upcast(), Transform3D::IDENTITY), t)
                }
            })
            .collect();
        let lim = self.t.h as f32 - 3.0;
        let settle = ["_rock", "@stal", "@crag", "@rubble", "@salt", "@shard", "Rock_"].iter().any(|q| kind.contains(q));
        let heart = self.def.wild.as_ref().and_then(|q| q.heart);
        let mut sets: Vec<Vec<Transform3D>> = vec![vec![]; many];
        let mut made = 0;
        let mut lamps = 0;
        for _ in 0..s.n * 60 {
            if made >= s.n {
                break;
            }
            let (x, z) = (d.range(-lim, lim), d.range(-lim, lim));
            let (turn_, size, sink, a, lean, dy) = (d.next() * TAU, d.range(s.s[0], s.s[1]) * if kind.contains("/Flower_") { 0.36 } else { 1.0 }, d.next(), d.next() * TAU, d.next(), d.range(s.dy[0], s.dy[1].max(s.dy[0] + 0.0001)));
            let g = self.t.open(x, z);
            if g < s.band[0] || g > s.band[1] {
                continue;
            }
            // дно, що стало сушею, теж чиясь дорога: речі там стоять рідше
            // у серці старої землі все стоїть за рукотворним планом
            if g < 0.6 && heart.is_some_and(|b| x > b[0] && x < b[2] && z > b[1] && z < b[3]) {
                continue;
            }
            let h = self.t.height(x, z);
            if s.alt.is_some_and(|q| h < q[0] || h > q[1]) || (s.flat > 0.0 && self.t.normal(x, z).y < s.flat) || (!s.zones.is_empty() && !s.zones.iter().any(|q| *q == self.t.zone(x, z))) {
                continue;
            }
            let k = (d.next() * many as f32) as usize % many;
            let solid = shapes[k].1.solid * size;
            // у коридорі речі не стають на дорогу й лишають прохід
            if g < 1.0 && !s.hang && (self.t.road(x, z) < 3.4 + solid.min(5.0) || !taken.free(x, z, solid + 0.7)) {
                continue;
            }
            // брила під стіною не затуляє прохід
            if g >= 1.0 && !s.hang && !s.float && solid > g + 1.6 && self.t.road(x, z) < solid + 5.0 {
                continue;
            }
            if s.gap > 0.0 && !taken.free(x, z, s.gap) {
                continue;
            }
            let y0 = if s.hang {
                let Some(v) = self.vault(x, z) else { continue };
                if v - h < 14.0 {
                    continue;
                }
                v + 1.2
            } else if s.float && !dry {
                WATER.max(h - 0.4)
            } else if settle && !s.float && g > -3.0 && g < 8.0 {
                // камінь біля урвища лягає до його підніжжя, а не висить на схилі
                let r = (shapes[k].1.solid * size * 0.8).max(1.4);
                (0..8).map(|k| k as f32 * TAU / 8.0).map(|a| self.t.height(x + a.cos() * r, z + a.sin() * r)).fold(h, f32::min)
            } else {
                h
            };
            if s.gap > 0.0 {
                taken.add(x, z, s.gap);
            } else if solid > 0.0 {
                taken.add(x, z, solid);
            }
            let turn_ = if s.face {
                let o = |a: f32, b: f32| self.t.open(x + a, z + b);
                (o(-3.0, 0.0) - o(3.0, 0.0)).atan2(o(0.0, -3.0) - o(0.0, 3.0)) + (turn_ - PI) * 0.05
            } else {
                turn_
            };
            let ax = v3(a.cos(), 0.0, a.sin());
            let b = Basis::from_axis_angle(ax, rad(lean * s.lean)) * Basis::from_axis_angle(Vector3::UP, turn_);
            let dy = if s.float && dry { (dy * 0.3).max(-1.2) } else { dy };
            let t = xform(b.scaled(Vector3::ONE * size), v3(x, y0 + dy - s.sink * size * (0.6 + 0.4 * sink), z));
            sets[k].push(t);
            made += 1;
            if !s.hang && (!s.float || dry) && solid > 0.05 && g < solid + 2.0 {
                self.lazy(x, z, solid.min(11.0), 5.0);
            }
            // світні речі зрідка дають справжнє світло, лише біля дороги
            if let Some((o, c, r)) = shapes[k].1.lights.first()
                && g < 9.0
                && lamps < 26
                && made % 2 == 0
            {
                lamps += 1;
                self.far_lamp(*c, 1.5, r * size.clamp(0.6, 1.8), t * *o, 46.0);
            }
        }
        let far = if s.far > 0.0 { s.far } else { 0.0 };
        for (k, l) in sets.into_iter().enumerate() {
            if !l.is_empty() {
                let small = s.far > 0.0 && s.far < 60.0;
                self.scatter(&shapes[k].0, &l, if small { 24.0 } else if old { 128.0 } else { 96.0 }, far, !small && !s.hang && !(old && s.far > 0.0 && s.far <= 150.0), false);
            }
        }
    }

    /// Перші землі вдягають ліс і каміння по-своєму: Кряж у сніг, Піски в тепле.
    fn season(&self, m: &crate::world::MeshPart, path: &str) {
        match self.land {
            Land::Snow => {
                for i in 0..m.0.get_surface_count() {
                    if let Some(mut s) = m.0.surface_get_material(i).and_then(|x| x.try_cast::<ShaderMaterial>().ok()) {
                        s.set_shader_parameter("snow", &(if turn_of(self.land).is_some() { 0.0 } else { 0.85 }).to_variant());
                    }
                }
                if turn_of(self.land).is_some() {
                    return;
                }
                if path.contains("Rock") || path.contains("Dead") {
                    crate::snow::cap(&m.0);
                }
            }
            Land::Sand if path.contains("Rock") => crate::sand::warm(m),
            _ => {}
        }
    }

    // ---------- місця ----------
    /// Хутір народу цієї землі: хати його кшталту колом довкола вогнища.
    pub(crate) fn wild_hamlet(&mut self, i: usize, p: &'static Poi) {
        let kin = self.def.wild.as_ref().unwrap().kin;
        let q: Vec<&str> = p.key.split('|').collect();
        let b = turn(p.yaw);
        let at = |a: f32, c: f32| {
            let v = v3(p.x, 0.0, p.z) + b * v3(a, 0.0, c);
            (v.x, v.z)
        };
        let mut l: Vec<(&str, f32, f32, f32, f32)> = vec![("house", -11.5, -5.0, 65.0, 1.0), ("house2", 0.0, -12.5, 0.0, 1.0), ("house", 11.5, -5.0, -65.0, 0.95)];
        l.extend([("prop1", -5.0, -7.5, 30.0, 1.0), ("prop2", 5.5, -7.0, 200.0, 1.0), ("prop3", 7.4, 3.0, 80.0, 1.0), ("lamp", -5.4, 4.6, 0.0, 1.0), ("lamp", 5.2, 5.6, 0.0, 1.0), ("banner", -3.2, -8.8, 0.0, 1.0)]);
        for (k, (what, a, c, r, s)) in l.into_iter().enumerate() {
            let (x, z) = at(a, c);
            if self.t.open(x, z) > 3.0 {
                continue;
            }
            let o = thing(&format!("{kin}_{what}"), k as u64 + i as u64 * 3);
            let mut m = mi(&o.mesh);
            m.set_transform(xform(turn(p.yaw + r).scaled(Vector3::ONE * s), on(x, z)));
            self.add(&m);
            if o.solid > 0.05 {
                self.solid(x, z, o.solid * s, 5.0);
            }
            for (o, c, r) in o.lights.iter().take(1) {
                self.far_lamp(*c, 2.0, *r, m.get_transform() * *o, 55.0);
            }
        }
        self.fire(on(p.x, p.z), 0.85, false);
        self.solid(p.x, p.z, 0.5, 0.8);
        let hue = |t: &str| {
            let c: Vec<f32> = t.split(',').map(|x| x.parse().unwrap()).collect();
            rgb(c[0], c[1], c[2])
        };
        let l = Look { tint: Some(hue(q[5])), ..folk(q[2], q[3], hue(q[4])) };
        let (x, z) = at(-2.4, 4.0);
        self.npc(&l, x, z, p.yaw, "Idle_Talking");
        self.spot(Act::Hamlet(i), x, z, 3.2, &format!("{}: {}", p.name, p.text.split('|').next().unwrap()));
        self.crowd(on(p.x, p.z), 8.0, 2, hue(q[5]).lerp(Color::WHITE, 0.4));
    }
    /// Криниця й краєвид: річ раси та напис до неї.
    pub(crate) fn wild_poi(&mut self, i: usize, p: &'static Poi) {
        let kin = self.def.wild.as_ref().unwrap().kin;
        if p.kind == "well" {
            let o = thing(&format!("{kin}_well"), i as u64);
            let mut m = mi(&o.mesh);
            m.set_transform(xform(turn(p.yaw), on(p.x, p.z)));
            self.add(&m);
            self.solid(p.x, p.z, o.solid.clamp(0.6, 1.8), 1.6);
            self.spot(Act::Well(i), p.x, p.z, 3.4, &format!("{}: набрати трав і води", p.name));
            return;
        }
        // сам пам'ятник стоїть у списку оздоби, тут лише слова
        self.spot(Act::Sign(p.name.as_str(), p.text.as_str()), p.x, p.z, 4.0, &format!("Оглянути: {}", p.name));
        self.glow(on(p.x, p.z) + v3(0.0, 1.0, 0.0), rgb(0.7, 0.85, 1.0), 1.0);
    }
    /// Хто наймається в цій землі.
    pub fn hands(&self) -> &'static [crate::db::Id] {
        db().u.recruits_far.get(self.land.id()).map_or(&db().u.recruits_camp, |l| l)
    }
}
/// Копія моделі іншої барви.
fn tinted(m: &Gd<ArrayMesh>, c: Color) -> Gd<ArrayMesh> {
    let mut m: Gd<ArrayMesh> = m.duplicate_resource().cast();
    for i in 0..m.get_surface_count() {
        if let Some(b) = m.surface_get_material(i).and_then(|x| x.try_cast::<BaseMaterial3D>().ok()) {
            let mut b: Gd<BaseMaterial3D> = b.duplicate_resource().cast();
            let a = b.get_albedo();
            b.set_albedo(rgba(a.r * c.r, a.g * c.g, a.b * c.b, a.a));
            m.surface_set_material(i, &b);
        }
    }
    m
}

// ---------- перевірка прохідності ----------
/// Куди можна дійти пішки від входу: поверхи сітки (земля, а над нею помости) кроком 1 м.
pub struct Walk {
    m: i32,
    /// Для кожної клітинки: чи досягнуто землю; далі по шару на кожен поміст.
    pub seen: Vec<Vec<bool>>,
    from: Vec<Vec<i32>>,
}
impl Walk {
    /// Обходить усе, починаючи з `at`. `shut` прибирає місця, які відкриються пізніше.
    pub fn new(w: &World, at: [f32; 2]) -> Walk {
        let t = &w.t;
        let h = t.h;
        let m = h * 2 + 1;
        let layers = 1 + t.decks.len();
        // EDGE=1: шлях тиснеться до країв, як гравець, що зрізає кути
        let shy = std::env::var("EDGE").is_err();
        let steep = if w.def.wild.as_ref().is_some_and(|q| q.heart.is_some()) { 0.8 } else { 0.74 };
        let mut free = vec![vec![false; (m * m) as usize]; layers];
        let mut alt = vec![vec![0.0f32; (m * m) as usize]; layers];
        for j in 1..m - 1 {
            for i in 1..m - 1 {
                let (x, z) = ((i - h) as f32, (j - h) as f32);
                if x.abs().max(z.abs()) > t.edge() {
                    continue;
                }
                let k = (j * m + i) as usize;
                let g = t.height(x, z);
                alt[0][k] = g;
                let mut ok = t.normal(x, z).y > steep && g > WATER + 0.1;
                // міст Вільшанки складено руками
                if t.land == Land::Home && (x - 18.0).abs() < 3.5 && (-33.0..=-8.0).contains(&z) {
                    (ok, alt[0][k]) = ((x - 18.0).abs() < 1.2, 1.5_f32.max(g));
                }
                if ok && shy && t.land.wild() {
                    // понад самим краєм кручі ніхто не ходить: там збоку сповзають
                    ok = [(2.0, 0.0), (-2.0, 0.0), (0.0, 2.0), (0.0, -2.0)].iter().all(|q| (t.height(x + q.0, z + q.1) - g).abs() < 1.9);
                }
                for (e, d) in t.decks.iter().enumerate().filter(|q| q.1.open.get()) {
                    // уздовж поручнів, де настил уже вищий за землю, не протиснутися
                    let (u, side) = d.local(x, z);
                    if shy && (0.0..=1.0).contains(&u) && (d.w * 0.5 - 0.75..d.w * 0.5 + 1.8).contains(&side.abs()) && (0.14..2.3).contains(&(d.at(u) - g)) {
                        ok = false;
                    }
                    if let Some(y) = d.over(x, z, 0.4).filter(|_| d.local(x, z).1.abs() < d.w * 0.5 - 0.75) {
                        alt[e + 1][k] = y;
                        free[e + 1][k] = y > g - 0.25;
                        // під помостом треба випростатися
                        if y - g > 0.35 && y - g < 2.3 {
                            ok = false;
                        }
                    }
                }
                free[0][k] = ok;
            }
        }
        for s in &w.def.wild.as_ref().unwrap().seals {
            for j in -14i32..=14 {
                for i in -14i32..=14 {
                    let k = ((s.z.round() as i32 + j + h) * m + s.x.round() as i32 + i + h) as usize;
                    if ((i * i + j * j) as f32) < (s.w + 5.5).powi(2) && !past(&s.need) {
                        free[0][k] = false;
                    }
                }
            }
        }
        for q in &w.blockers {
            // колони й стіни однаково займають землю, а поміст лише коли стоять поруч за висотою
            let r = q[2].min(14.0) + if t.land.wild() { 0.62 } else { 0.5 };
            for j in (q[1] - r).ceil() as i32..=(q[1] + r).floor() as i32 {
                for i in (q[0] - r).ceil() as i32..=(q[0] + r).floor() as i32 {
                    if dist2(i as f32, j as f32, q[0], q[1]) < r && i.abs() < h && j.abs() < h {
                        let k = ((j + h) * m + i + h) as usize;
                        let foot = t.height(q[0], q[1]);
                        free[0][k] = false;
                        for l in 1..layers {
                            if (alt[l][k] - foot).abs() < 4.5 {
                                free[l][k] = false;
                            }
                        }
                    }
                }
            }
        }
        let mut s = Walk { m, seen: vec![vec![false; (m * m) as usize]; layers], from: vec![vec![-1; (m * m) as usize]; layers] };
        let mut q = std::collections::VecDeque::new();
        for dz in -3..=3 {
            for dx in -3..=3 {
                let k = ((at[1].round() as i32 + dz + h) * m + at[0].round() as i32 + dx + h) as usize;
                if free[0][k] && !s.seen[0][k] {
                    s.seen[0][k] = true;
                    q.push_back((0usize, k as i32));
                }
            }
        }
        // з помосту на землю сходять лише з кінців: збоку поручні
        let tip = |l: usize, k: i32| {
            let d = &t.decks[l - 1];
            let (u, _) = d.local((k % m - h) as f32, (k / m - h) as f32);
            let e = 1.8 / d.len();
            let (x, z) = ((k % m - h) as f32, (k / m - h) as f32);
            u < e || u > 1.0 - e || d.at(u.clamp(0.0, 1.0)) - t.height(x, z) < 0.14
        };
        while let Some((l, k)) = q.pop_front() {
            for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let n = k + dx + dz * m;
                for e in 0..layers {
                    if n < 0 || n >= m * m || !free[e][n as usize] || s.seen[e][n as usize] {
                        continue;
                    }
                    if e != l && ((l > 0 && !tip(l, k)) || (e > 0 && !tip(e, n))) {
                        continue;
                    }
                    // на поміст і з нього ступають, а не вилазять: збоку він як висока сходинка
                    if (alt[e][n as usize] - alt[l][k as usize]).abs() > if e == l { if !t.land.wild() { 1.15 } else if dx * dz == 0 { 0.8 } else { 1.05 } } else { 0.34 } {
                        continue;
                    }
                    if l > 0 && e == 0 && t.decks[l - 1].over((n % m - h) as f32, (n / m - h) as f32, 0.0).is_some_and(|y| (y - alt[0][n as usize]).abs() > 0.5) {
                        continue;
                    }
                    s.seen[e][n as usize] = true;
                    s.from[e][n as usize] = k * layers as i32 + l as i32;
                    q.push_back((e, n));
                }
            }
        }
        s
    }
    pub fn on_deck(&self, k: usize, x: f32, z: f32) -> bool {
        let h = self.m / 2;
        self.seen[k + 1][((z.round() as i32 + h) * self.m + x.round() as i32 + h) as usize]
    }
    /// Чи досяжне місце з точністю до `r`.
    pub fn hits(&self, x: f32, z: f32, r: f32) -> bool {
        self.near(x, z, r).is_some()
    }
    fn near(&self, x: f32, z: f32, r: f32) -> Option<(usize, i32)> {
        let (h, e) = (self.m / 2, r.ceil() as i32);
        let mut best: Option<(i32, usize, i32)> = None;
        for dz in -e..=e {
            for dx in -e..=e {
                let d = dx * dx + dz * dz;
                let k = (z.round() as i32 + dz + h) * self.m + x.round() as i32 + dx + h;
                if d as f32 <= r * r && k >= 0 && k < self.m * self.m && best.is_none_or(|b| d < b.0) && let Some(l) = (0..self.seen.len()).find(|l| self.seen[*l][k as usize]) {
                    best = Some((d, l, k));
                }
            }
        }
        best.map(|q| (q.1, q.2))
    }
    /// Найкоротший шлях від входу до точки.
    pub fn way(&self, x: f32, z: f32, r: f32) -> Vec<[f32; 2]> {
        let Some((mut l, mut k)) = self.near(x, z, r) else { return vec![] };
        let (h, n) = (self.m / 2, self.seen.len() as i32);
        let mut out = vec![];
        loop {
            out.push([(k % self.m - h) as f32, (k / self.m - h) as f32]);
            let f = self.from[l][k as usize];
            if f < 0 {
                break;
            }
            (l, k) = ((f % n) as usize, f / n);
        }
        out.reverse();
        out
    }
    pub fn area(&self) -> usize {
        self.seen.iter().map(|l| l.iter().filter(|q| **q).count()).sum()
    }
}
/// Усі місця землі, до яких має бути дорога: назва, x, z, допуск.
pub fn wanted(d: &'static LandDef) -> Vec<(String, f32, f32, f32)> {
    let mut l = vec![];
    let q = d.wild.as_ref().unwrap();
    l.push(("вихід".to_string(), q.gate_out[0], q.gate_out[1], 3.0));
    l.extend(q.spots.iter().map(|(k, p)| (format!("місце {k}"), p[0], p[1], 1.5)));
    l.extend(d.sites.iter().map(|s| (format!("бій {}", s.id), s.x, s.z, 3.0)));
    l.extend(d.boxes.iter().map(|s| (format!("скриня {}", s.key), s.x, s.z, 2.6)));
    l.extend(d.finds.iter().enumerate().map(|(i, s)| (format!("{} {i}", s.kind), s.x, s.z, 2.2)));
    l.extend(d.pois.iter().map(|s| (format!("{} «{}»", s.kind, s.name), s.x, s.z, if s.kind == "altar" { 3.4 } else { 3.2 })));
    l.extend(d.stones.iter().map(|s| (format!("камінь «{}»", s.name), s.x, s.z, 2.6)));
    l.extend(d.camps.iter().map(|s| ("табір".to_string(), s.x, s.z, 3.0)));
    for s in db().side.iter().filter(|s| std::ptr::eq(&db().lands[&s.land], d)) {
        if s.by.is_none() {
            l.push((format!("завдання {}", s.id), s.x, s.z, 2.6));
        }
        l.extend(s.spots.iter().enumerate().map(|(k, q)| (format!("завдання {} місце {k}", s.id), q.x, q.z, 2.2)));
    }
    l
}
