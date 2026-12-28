//! Майстерня пам'ятників: власна проста математика й цеглинки форм (бруси, труби, тіла обертання, витягнуті обриси, скелі, ліплення).
//! Тут немає нічого від рушія, тож форми легко міряти й перевіряти окремо від гри.
use std::ops::{Add, Div, Mul, Neg, Sub};
pub const PI: f32 = std::f32::consts::PI;
pub const TAU: f32 = std::f32::consts::TAU;

// ---------- вектор і перетворення ----------
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct V {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
pub const fn v(x: f32, y: f32, z: f32) -> V {
    V { x, y, z }
}
pub const O: V = v(0.0, 0.0, 0.0);
pub const UP: V = v(0.0, 1.0, 0.0);
impl Add for V {
    type Output = V;
    fn add(self, o: V) -> V {
        v(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}
impl Sub for V {
    type Output = V;
    fn sub(self, o: V) -> V {
        v(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}
impl Mul<f32> for V {
    type Output = V;
    fn mul(self, k: f32) -> V {
        v(self.x * k, self.y * k, self.z * k)
    }
}
impl Div<f32> for V {
    type Output = V;
    fn div(self, k: f32) -> V {
        self * (1.0 / k)
    }
}
impl Mul for V {
    type Output = V;
    fn mul(self, o: V) -> V {
        v(self.x * o.x, self.y * o.y, self.z * o.z)
    }
}
impl Neg for V {
    type Output = V;
    fn neg(self) -> V {
        self * -1.0
    }
}
impl V {
    pub fn dot(self, o: V) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    pub fn cross(self, o: V) -> V {
        v(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x)
    }
    pub fn len(self) -> f32 {
        self.dot(self).sqrt()
    }
    pub fn unit(self) -> V {
        let l = self.len();
        if l < 1e-9 { UP } else { self / l }
    }
    pub fn mix(self, o: V, t: f32) -> V {
        self + (o - self) * t
    }
    pub fn abs(self) -> V {
        v(self.x.abs(), self.y.abs(), self.z.abs())
    }
    pub fn at(self, i: usize) -> f32 {
        [self.x, self.y, self.z][i]
    }
    /// Довільний перпендикуляр.
    pub fn side(self) -> V {
        let a = if self.y.abs() > 0.9 { v(1.0, 0.0, 0.0) } else { UP };
        a.cross(self).unit()
    }
}
/// Перетворення: три осі й місце.
#[derive(Clone, Copy, Debug)]
pub struct T {
    pub x: V,
    pub y: V,
    pub z: V,
    pub o: V,
}
pub const ID: T = T { x: v(1.0, 0.0, 0.0), y: v(0.0, 1.0, 0.0), z: v(0.0, 0.0, 1.0), o: O };
pub fn at(x: f32, y: f32, z: f32) -> T {
    T { o: v(x, y, z), ..ID }
}
fn sc(d: f32) -> (f32, f32) {
    d.to_radians().sin_cos()
}
impl T {
    pub fn dir(&self, p: V) -> V {
        self.x * p.x + self.y * p.y + self.z * p.z
    }
    pub fn p(&self, p: V) -> V {
        self.dir(p) + self.o
    }
    pub fn then(&self, b: T) -> T {
        T { x: self.dir(b.x), y: self.dir(b.y), z: self.dir(b.z), o: self.p(b.o) }
    }
    /// Повороти в градусах довкола власних осей.
    pub fn ry(&self, d: f32) -> T {
        let (s, c) = sc(d);
        self.then(T { x: v(c, 0.0, -s), y: UP, z: v(s, 0.0, c), o: O })
    }
    pub fn rx(&self, d: f32) -> T {
        let (s, c) = sc(d);
        self.then(T { x: ID.x, y: v(0.0, c, s), z: v(0.0, -s, c), o: O })
    }
    pub fn rz(&self, d: f32) -> T {
        let (s, c) = sc(d);
        self.then(T { x: v(c, s, 0.0), y: v(-s, c, 0.0), z: ID.z, o: O })
    }
    pub fn s(&self, k: f32) -> T {
        self.s3(k, k, k)
    }
    pub fn s3(&self, a: f32, b: f32, c: f32) -> T {
        T { x: self.x * a, y: self.y * b, z: self.z * c, o: self.o }
    }
    pub fn go(&self, x: f32, y: f32, z: f32) -> T {
        T { o: self.p(v(x, y, z)), ..*self }
    }
    /// Вісь Y уздовж `d`, вісь Z якомога ближче до `f`.
    pub fn aim(o: V, d: V, f: V) -> T {
        let y = d.unit();
        let x = y.cross(f);
        let x = if x.len() < 1e-4 { y.side() } else { x.unit() };
        T { x, y, z: x.cross(y), o }
    }
    fn det(&self) -> f32 {
        self.x.dot(self.y.cross(self.z))
    }
    /// Нормаль із урахуванням нерівного масштабу.
    fn n(&self, n: V) -> V {
        (self.y.cross(self.z) * n.x + self.z.cross(self.x) * n.y + self.x.cross(self.y) * n.z).unit() * self.det().signum()
    }
}

// ---------- випадок і шум ----------
pub struct Dice(std::cell::Cell<u64>);
impl Dice {
    pub fn new(s: u64) -> Self {
        let d = Dice(std::cell::Cell::new(s.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x51_7CC1_B727_220A));
        (0..4).for_each(|_| {
            d.f();
        });
        d
    }
    pub fn f(&self) -> f32 {
        let mut q = self.0.get();
        q ^= q << 13;
        q ^= q >> 7;
        q ^= q << 17;
        self.0.set(q);
        (q >> 40) as f32 / 16777216.0
    }
    pub fn r(&self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
    /// Навколо нуля: від -a до a.
    pub fn j(&self, a: f32) -> f32 {
        self.r(-a, a)
    }
    pub fn n(&self, k: usize) -> usize {
        (self.f() * k as f32) as usize % k.max(1)
    }
    pub fn pick<X: Copy>(&self, l: &[X]) -> X {
        l[self.n(l.len())]
    }
    pub fn dir(&self) -> V {
        let (y, a) = (self.j(1.0), self.r(0.0, TAU));
        let r = (1.0 - y * y).sqrt();
        v(r * a.cos(), y, r * a.sin())
    }
}
fn h3(x: i32, y: i32, z: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x8da6_b343) ^ (y as u32).wrapping_mul(0xd816_3841) ^ (z as u32).wrapping_mul(0xcb1a_b31f);
    h = (h ^ (h >> 13)).wrapping_mul(0x5bd1_e995);
    (h ^ (h >> 15)) as f32 / u32::MAX as f32
}
/// Плавний шум 0..1.
pub fn noise(p: V) -> f32 {
    let i = [p.x.floor(), p.y.floor(), p.z.floor()];
    let f = [p.x - i[0], p.y - i[1], p.z - i[2]].map(|t| t * t * (3.0 - 2.0 * t));
    let i = i.map(|q| q as i32);
    let mut s = 0.0;
    for k in 0..8 {
        let o = [k & 1, k >> 1 & 1, k >> 2 & 1];
        let w: f32 = (0..3).map(|a| if o[a] == 1 { f[a] } else { 1.0 - f[a] }).product();
        s += w * h3(i[0] + o[0], i[1] + o[1], i[2] + o[2]);
    }
    s
}
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
pub fn step(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

// ---------- речовина ----------
/// Породи поверхні (їх знає шейдер `mon`).
pub const ROCK: u8 = 0; // дика скеля
pub const STONE: u8 = 1; // тесаний камінь
pub const BRICK: u8 = 2; // мур
pub const WOOD: u8 = 3; // дерево, волокно вздовж V
pub const METAL: u8 = 4; // метал
pub const BONE: u8 = 5; // кістка
pub const CLOTH: u8 = 6; // тканина, шкіра
pub const LAVA: u8 = 7; // лава з темною кіркою
pub const WATER: u8 = 8; // вода, дзеркало
pub const GLASS: u8 = 9; // обсидіан, кристал
pub const TILE: u8 = 10; // черепиця, гонт
pub const GLOW: u8 = 11; // рівне світіння
/// Чим береться від часу: мох, іржа, сніг, сіль, попіл, патина, павутина.
pub const MOSS: u8 = 0;
pub const RUST: u8 = 1;
pub const SNOW: u8 = 2;
pub const SALT: u8 = 3;
pub const ASH: u8 = 4;
pub const PATINA: u8 = 5;
pub const WEB: u8 = 6;

/// Поверхня: колір, порода, світіння 0..1, наліт часу й розкид відтінку між шматками.
#[derive(Clone, Copy, Debug)]
pub struct S {
    pub c: [f32; 3],
    pub k: u8,
    pub g: f32,
    pub old: u8,
    pub a: f32,
    pub var: f32,
}
pub const fn s(k: u8, r: f32, g: f32, b: f32) -> S {
    S { c: [r, g, b], k, g: 0.0, old: MOSS, a: 0.0, var: 0.08 }
}
impl S {
    pub const fn glow(self, g: f32) -> S {
        S { g, ..self }
    }
    pub const fn old(self, old: u8, a: f32) -> S {
        S { old, a, ..self }
    }
    pub const fn var(self, var: f32) -> S {
        S { var, ..self }
    }
    pub fn tone(self, k: f32) -> S {
        S { c: self.c.map(|q| q * k), ..self }
    }
    pub fn mix(self, o: S, t: f32) -> S {
        S { c: [0, 1, 2].map(|i| lerp(self.c[i], o.c[i], t)), ..self }
    }
    pub const fn kind(self, k: u8) -> S {
        S { k, ..self }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Vert {
    pub p: V,
    pub n: V,
    pub uv: [f32; 2],
    pub c: [f32; 4],
    /// порода
    pub k: f32,
    /// наліт: ціле — який, дріб — скільки
    pub a: f32,
}
pub type Tri = [Vert; 3];

// ---------- верстат ----------
pub struct Kit {
    pub tris: Vec<Tri>,
    /// листя: окрема поверхня з вирізом
    pub leaf: Vec<Tri>,
    pub t: T,
    pub d: Dice,
    /// різнобій кутів у брусах, частка розміру
    pub jit: f32,
    /// світліші ребра: потертість
    pub wear: f32,
    pub lights: Vec<(V, [f32; 3], f32)>,
    /// опори для зіткнень: x, z, радіус (у воріт і арок їх кілька)
    pub posts: Vec<(f32, f32, f32)>,
    pub solid: Option<f32>,
}
type P2 = (f32, f32);
impl Kit {
    pub fn new(seed: u64) -> Self {
        Kit { tris: vec![], leaf: vec![], t: ID, d: Dice::new(seed), jit: 0.0, wear: 1.16, lights: vec![], posts: vec![], solid: None }
    }
    /// Виконує `f` у зміщеній системі координат.
    pub fn on(&mut self, t: T, f: impl FnOnce(&mut Kit)) {
        let old = self.t;
        self.t = old.then(t);
        f(self);
        self.t = old;
    }
    /// Те саме `n` разів по колу.
    pub fn round(&mut self, n: usize, r: f32, off: f32, mut f: impl FnMut(&mut Kit, usize)) {
        for i in 0..n {
            let a = off + 360.0 * i as f32 / n as f32;
            self.on(ID.ry(a).go(0.0, 0.0, r), |k| f(k, i));
        }
    }
    /// Відбиває зроблене `f` ліворуч і праворуч.
    pub fn both(&mut self, mut f: impl FnMut(&mut Kit, f32)) {
        f(self, 1.0);
        self.on(ID.s3(-1.0, 1.0, 1.0), |k| f(k, -1.0));
    }
    pub fn light(&mut self, p: V, c: [f32; 3], r: f32) {
        let p = self.t.p(p);
        self.lights.push((p, c, r));
    }
    pub fn post(&mut self, x: f32, z: f32, r: f32) {
        let p = self.t.p(v(x, 0.0, z));
        self.posts.push((p.x, p.z, r));
    }
    /// Відтінок одного шматка.
    pub fn hue(&mut self, m: S) -> S {
        let q = 1.0 + self.d.j(m.var);
        let w = self.d.j(m.var * 0.35);
        S { c: [m.c[0] * q * (1.0 + w), m.c[1] * q, m.c[2] * q * (1.0 - w)], var: 0.0, ..m }
    }
    pub fn raw(&mut self, p: [V; 3], n: [V; 3], uv: [[f32; 2]; 3], m: [S; 3]) {
        let t = self.t;
        // нормаль, що не порахувалась (полюс, складка), замінює нормаль самої грані
        let face = (p[1] - p[0]).cross(p[2] - p[0]).unit();
        let n = n.map(|q| if q.dot(q).is_finite() && q.dot(q) > 1e-6 { q } else { face });
        let mk = |i: usize| Vert { p: t.p(p[i]), n: t.n(n[i]), uv: uv[i], c: [m[i].c[0].min(1.0), m[i].c[1].min(1.0), m[i].c[2].min(1.0), m[i].g], k: m[0].k as f32, a: m[0].old as f32 + m[i].a.clamp(0.0, 0.98) };
        let q = [mk(0), mk(1), mk(2)];
        let area = (q[1].p - q[0].p).cross(q[2].p - q[0].p).len();
        if !(area > 1e-7) {
            return;
        }
        self.tris.push(if t.det() < 0.0 { [q[0], q[2], q[1]] } else { q });
    }
    pub fn tri(&mut self, a: V, b: V, c: V, m: S) {
        let n = (b - a).cross(c - a).unit();
        let w = n.abs();
        let uv = [a, b, c].map(|p| if w.y > w.x && w.y > w.z { [p.x, p.z] } else if w.x > w.z { [p.z, p.y] } else { [p.x, p.y] });
        self.raw([a, b, c], [n; 3], uv, [m; 3]);
    }
    /// Чотирикутник проти годинникової стрілки, якщо дивитися ззовні; V текстури йде від `a` до `d`.
    pub fn quad(&mut self, a: V, b: V, c: V, d: V, m: S) {
        self.quad4(a, b, c, d, [m; 4]);
    }
    pub fn quad4(&mut self, a: V, b: V, c: V, d: V, m: [S; 4]) {
        let n = (c - a).cross(d - b).unit();
        let (w, h) = (((b - a).len() + (c - d).len()) * 0.5, ((d - a).len() + (c - b).len()) * 0.5);
        let o = (a.x + a.y * 0.7 + a.z * 1.3) * 0.37;
        let uv = [[o, o], [o + w, o], [o + w, o + h], [o, o + h]];
        self.raw([a, b, c], [n; 3], [uv[0], uv[1], uv[2]], [m[0], m[1], m[2]]);
        self.raw([a, c, d], [n; 3], [uv[0], uv[2], uv[3]], [m[0], m[2], m[3]]);
    }
    /// Опуклий плаский многокутник.
    pub fn poly(&mut self, p: &[V], m: S) {
        for i in 1..p.len() - 1 {
            self.tri(p[0], p[i], p[i + 1], m);
        }
    }
    /// Тонке з обох боків.
    pub fn sheet(&mut self, a: V, b: V, c: V, d: V, m: S) {
        self.quad(a, b, c, d, m);
        self.quad(b, a, d, c, m.tone(0.8));
    }

    // ---------- бруси ----------
    /// Шестигранник із фаскою: 0-3 низ, 4-7 верх, проти годинникової стрілки згори, починаючи з (-x, +z).
    pub fn hexa(&mut self, p: [V; 8], bev: f32, m: S) {
        const F: [[usize; 4]; 6] = [[0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7], [4, 5, 6, 7], [3, 2, 1, 0]];
        let m = self.hue(m);
        // найдовший напрям: туди йде волокно
        let l = [(p[1] - p[0]).len(), (p[2] - p[1]).len(), (p[4] - p[0]).len()];
        if bev <= 0.0 {
            for (fi, f) in F.iter().enumerate() {
                let q = f.map(|i| p[i]);
                self.face(q, fi, l, m);
            }
            return;
        }
        // точки граней відступають від ребер
        let mut q = [[O; 4]; 6];
        for (fi, f) in F.iter().enumerate() {
            for i in 0..4 {
                let (c, a, b) = (p[f[i]], p[f[(i + 1) % 4]], p[f[(i + 3) % 4]]);
                let e = |to: V| {
                    let d = to - c;
                    let n = d.len();
                    d.unit() * bev.min(n * 0.4)
                };
                q[fi][i] = c + e(a) + e(b);
            }
            self.face(q[fi], fi, l, m);
        }
        let w = S { a: m.a * 0.5, ..m.tone(self.wear) };
        let corner = |f: usize, c: usize| q[f][F[f].iter().position(|i| *i == c).unwrap()];
        // ребра
        for (fi, f) in F.iter().enumerate() {
            for i in 0..4 {
                let (a, b) = (f[i], f[(i + 1) % 4]);
                let Some(fj) = (fi + 1..6).find(|j| F[*j].contains(&a) && F[*j].contains(&b)) else { continue };
                let (u, x, y, z) = (corner(fi, a), corner(fi, b), corner(fj, b), corner(fj, a));
                self.quad(x, u, z, y, w);
            }
        }
        for c in 0..8 {
            let fs: Vec<usize> = (0..6).filter(|f| F[*f].contains(&c)).collect();
            let (a, b, d) = (corner(fs[0], c), corner(fs[1], c), corner(fs[2], c));
            let mid = p.iter().fold(O, |s, q| s + *q) / 8.0;
            if (b - a).cross(d - a).dot(p[c] - mid) > 0.0 {
                self.tri(a, b, d, w);
            } else {
                self.tri(a, d, b, w);
            }
        }
    }
    fn face(&mut self, q: [V; 4], fi: usize, l: [f32; 3], m: S) {
        // щоб волокно лягало вздовж довшого боку
        let (w, h) = match fi {
            0 | 2 => (l[0], l[2]),
            1 | 3 => (l[1], l[2]),
            _ => (l[0], l[1]),
        };
        if w > h { self.quad(q[1], q[2], q[3], q[0], m) } else { self.quad(q[0], q[1], q[2], q[3], m) }
    }
    /// Брус: середина, розмір, фаска.
    pub fn bx(&mut self, c: V, z: V, bev: f32, m: S) {
        let h = z * 0.5;
        let j = self.jit;
        let mut p = [v(-h.x, -h.y, h.z), v(h.x, -h.y, h.z), v(h.x, -h.y, -h.z), v(-h.x, -h.y, -h.z), v(-h.x, h.y, h.z), v(h.x, h.y, h.z), v(h.x, h.y, -h.z), v(-h.x, h.y, -h.z)];
        for q in &mut p {
            *q = *q + c;
            if j > 0.0 {
                let r = z.x.min(z.y).min(z.z) * j;
                *q = *q + v(self.d.j(r), self.d.j(r), self.d.j(r));
            }
        }
        self.hexa(p, bev, m);
    }
    /// Брус, що стоїть на висоті `y`: ширина, висота, глибина.
    pub fn stand(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, bev: f32, m: S) {
        self.bx(v(x, y + h * 0.5, z), v(w, h, d), bev, m);
    }
    /// Звужений догори брус.
    pub fn taper(&mut self, c: V, bot: P2, top: P2, h: f32, bev: f32, m: S) {
        let (a, b, d, e) = (bot.0 * 0.5, bot.1 * 0.5, top.0 * 0.5, top.1 * 0.5);
        let p = [v(-a, 0.0, b), v(a, 0.0, b), v(a, 0.0, -b), v(-a, 0.0, -b), v(-d, h, e), v(d, h, e), v(d, h, -e), v(-d, h, -e)].map(|q| q + c);
        self.hexa(p, bev, m);
    }
    /// Брус від точки до точки: ширина й товщина.
    pub fn beam(&mut self, a: V, b: V, w: f32, th: f32, bev: f32, m: S) {
        let d = b - a;
        let t = T::aim(a, d, if d.unit().z.abs() > 0.9 { UP } else { v(0.0, 0.0, 1.0) });
        let l = d.len();
        self.on(t, |k| k.stand(0.0, 0.0, 0.0, w, l, th, bev, m));
    }
    /// Кладка: від (0,0) уздовж X. `hole(x, y)`: де камені немає; `top(x)`: висота стіни. Повертається обабіч товщини.
    pub fn wall(&mut self, w: f32, h: f32, th: f32, course: f32, m: S, hole: &dyn Fn(f32, f32) -> bool, top: &dyn Fn(f32) -> f32) {
        let n = (h / course).ceil() as usize;
        let ch = h / n as f32;
        let bev = (course * 0.12).min(0.07);
        // спершу розкладка всіх рядів, щоб кожен камінь знав, які його боки видно
        let mut rows: Vec<Vec<(f32, f32, bool)>> = vec![];
        for r in 0..n {
            let mut x = 0.0;
            let mut first = r % 2 == 1;
            let mut row = vec![];
            while x < w - 0.01 {
                let mut l = course * self.d.r(1.3, 2.4);
                if first {
                    l *= 0.55;
                    first = false;
                }
                if w - x - l < course * 0.7 {
                    l = w - x;
                }
                let (cx, cy) = (x + l * 0.5, (r as f32 + 0.5) * ch);
                row.push((x, x + l, !hole(cx, cy) && cy < top(cx)));
                x += l;
            }
            rows.push(row);
        }
        let covered = |r: usize, a: f32, b: f32| rows.get(r).is_some_and(|q| q.iter().filter(|e| e.2).map(|e| (e.1.min(b) - e.0.max(a)).max(0.0)).sum::<f32>() > b - a - 0.03);
        for (r, row) in rows.iter().enumerate() {
            for (i, (a, b, on)) in row.iter().copied().enumerate() {
                if !on {
                    continue;
                }
                let q = self.d.r(-0.02, 0.05) * course.min(0.6);
                let g = 0.012;
                let open = [i == 0 || !row[i - 1].2, i + 1 == row.len() || !row[i + 1].2, r == 0 || !covered(r - 1, a, b), !covered(r + 1, a, b)];
                self.brick(v((a + b) * 0.5, (r as f32 + 0.5) * ch, 0.0), v(b - a - g, ch - g, th + q * 2.0), bev, open, m);
            }
        }
    }
    /// Камінь муру: лице й спина з фасками, боки лише там, де їх видно.
    fn brick(&mut self, c: V, z: V, bev: f32, open: [bool; 4], m: S) {
        let m = self.hue(m);
        let h = z * 0.5;
        let w = S { a: m.a * 0.5, ..m.tone(self.wear) };
        for sg in [1.0f32, -1.0] {
            let f = |x: f32, y: f32, z: f32| c + v(x * sg, y, z * sg);
            let (a, b, i) = (h.x, h.y, bev);
            let o = [f(-a, -b, h.z - i), f(a, -b, h.z - i), f(a, b, h.z - i), f(-a, b, h.z - i)];
            let n = [f(-a + i, -b + i, h.z), f(a - i, -b + i, h.z), f(a - i, b - i, h.z), f(-a + i, b - i, h.z)];
            self.quad(n[0], n[1], n[2], n[3], m);
            for k in 0..4 {
                let q = (k + 1) % 4;
                self.quad(o[k], o[q], n[q], n[k], if k == 0 { m.tone(0.75) } else { w });
            }
        }
        let zi = h.z - bev;
        let (a, b) = (h.x, h.y);
        let p = |x: f32, y: f32, z: f32| c + v(x, y, z);
        let side = m.tone(0.92);
        if open[0] {
            self.quad(p(-a, -b, -zi), p(-a, -b, zi), p(-a, b, zi), p(-a, b, -zi), side);
        }
        if open[1] {
            self.quad(p(a, -b, zi), p(a, -b, -zi), p(a, b, -zi), p(a, b, zi), side);
        }
        if open[2] {
            self.quad(p(-a, -b, -zi), p(a, -b, -zi), p(a, -b, zi), p(-a, -b, zi), side);
        }
        if open[3] {
            self.quad(p(-a, b, zi), p(a, b, zi), p(a, b, -zi), p(-a, b, -zi), side);
        }
    }

    // ---------- труби й тіла обертання ----------
    /// Труба вздовж ламаної: точка й радіус; `n` граней. До п'яти граней кутаста, далі гладка. `fl` сплющує переріз.
    pub fn tube(&mut self, p: &[(V, f32)], n: usize, m: S) {
        self.tube2(p, n, 1.0, n > 5, m)
    }
    pub fn tube2(&mut self, p: &[(V, f32)], n: usize, fl: f32, smooth: bool, m: S) {
        if p.len() < 2 {
            return;
        }
        let m = self.hue(m);
        let mut rings: Vec<Vec<(V, V)>> = vec![];
        let mut along = vec![0.0];
        let mut x = (p[1].0 - p[0].0).unit().side();
        for i in 0..p.len() {
            let d = (p[(i + 1).min(p.len() - 1)].0 - p[i.max(1) - 1].0).unit();
            x = (x - d * x.dot(d)).unit();
            let y = d.cross(x);
            let slope = {
                let (a, b) = (p[i.max(1) - 1], p[(i + 1).min(p.len() - 1)]);
                (a.1 - b.1) / (b.0 - a.0).len().max(1e-4)
            };
            rings.push(
                (0..n)
                    .map(|k| {
                        let a = TAU * k as f32 / n as f32;
                        let q = x * a.cos() + y * (a.sin() * fl);
                        let nn = x * (a.cos() * fl) + y * a.sin();
                        (p[i].0 + q * p[i].1, (nn.unit() + d * slope).unit())
                    })
                    .collect(),
            );
            if i > 0 {
                along.push(along[i - 1] + (p[i].0 - p[i - 1].0).len());
            }
        }
        let u = |i: usize, k: usize| [k as f32 / n as f32 * (TAU * p[0].1.max(0.12)).max(0.3), along[i]];
        for i in 0..p.len() - 1 {
            for k in 0..n {
                let q = (k + 1) % n;
                let (a, b, c, d) = (rings[i][k], rings[i][q], rings[i + 1][q], rings[i + 1][k]);
                if smooth {
                    let uv = [u(i, k), u(i, k + 1), u(i + 1, k + 1), u(i + 1, k)];
                    self.raw([a.0, b.0, c.0], [a.1, b.1, c.1], [uv[0], uv[1], uv[2]], [m; 3]);
                    self.raw([a.0, c.0, d.0], [a.1, c.1, d.1], [uv[0], uv[2], uv[3]], [m; 3]);
                } else {
                    self.quad(a.0, b.0, c.0, d.0, m);
                }
            }
        }
        for (r, i, flip) in [(&rings[0], 0, true), (&rings[p.len() - 1], p.len() - 1, false)] {
            if p[i].1 < 0.012 {
                continue;
            }
            let mut q: Vec<V> = r.iter().map(|e| e.0).collect();
            if flip {
                q.reverse();
            }
            self.poly(&q, m.tone(0.95));
        }
    }
    /// Плавна крива через точки (Катмулл–Ром), по `sub` кроків між сусідніми.
    pub fn curve(p: &[(V, f32)], sub: usize) -> Vec<(V, f32)> {
        let g = |i: isize| p[i.clamp(0, p.len() as isize - 1) as usize];
        let mut out = vec![];
        for i in 0..p.len() as isize - 1 {
            let (a, b, c, d) = (g(i - 1), g(i), g(i + 1), g(i + 2));
            for s in 0..sub {
                let t = s as f32 / sub as f32;
                let q = (b.0 * 2.0 + (c.0 - a.0) * t + (a.0 * 2.0 - b.0 * 5.0 + c.0 * 4.0 - d.0) * (t * t) + (b.0 * 3.0 - a.0 - c.0 * 3.0 + d.0) * (t * t * t)) * 0.5;
                out.push((q, lerp(b.1, c.1, t)));
            }
        }
        out.push(*p.last().unwrap());
        out
    }
    /// Плавна труба через кілька точок.
    pub fn bend(&mut self, p: &[(V, f32)], sub: usize, n: usize, m: S) {
        let c = Self::curve(p, sub);
        self.tube(&c, n, m);
    }
    pub fn rod(&mut self, a: V, b: V, r: f32, n: usize, m: S) {
        self.tube(&[(a, r), (b, r)], n, m);
    }
    /// Мотузка, що провисла.
    pub fn rope(&mut self, a: V, b: V, sag: f32, r: f32, m: S) {
        let n = ((b - a).len() / 0.6).clamp(3.0, 14.0) as usize;
        let p: Vec<(V, f32)> = (0..=n).map(|i| {
            let t = i as f32 / n as f32;
            (a.mix(b, t) - UP * (sag * 4.0 * t * (1.0 - t)), r)
        }).collect();
        self.tube2(&p, 4, 1.0, true, m);
    }
    /// Ланцюг із витягнутих ланок, повернутих навхрест.
    pub fn chain(&mut self, a: V, b: V, sag: f32, r: f32, m: S) {
        let l = (b - a).len() + sag * 1.2;
        let step = r * 5.4;
        let n = (l / step).max(1.0).round() as usize;
        let q = |t: f32| a.mix(b, t) - UP * (sag * 4.0 * t * (1.0 - t));
        for i in 0..n {
            let (s0, s1) = (q(i as f32 / n as f32), q((i + 1) as f32 / n as f32));
            let d = s1 - s0;
            let t = T::aim((s0 + s1) * 0.5, d, if d.unit().z.abs() > 0.9 { UP } else { v(0.0, 0.0, 1.0) }).ry(if i % 2 == 0 { 0.0 } else { 90.0 });
            let half = d.len() * 0.5 + r * 0.9;
            self.on(t, |k| {
                let w = r * 2.0;
                let p: Vec<(V, f32)> = (0..=8).map(|j| {
                    let e = TAU * j as f32 / 8.0;
                    let y = e.sin();
                    (v(e.cos() * w, y.signum() * y.abs().powf(0.7) * half, 0.0), r)
                }).collect();
                k.ringtube(&p[..8], 5, m);
            });
        }
    }
    /// Замкнена труба (кільце довільної форми).
    pub fn ringtube(&mut self, p: &[(V, f32)], n: usize, m: S) {
        let m = self.hue(m);
        let l = p.len();
        let nrm = (0..l).fold(O, |s, i| s + p[i].0.cross(p[(i + 1) % l].0)).unit();
        let rings: Vec<Vec<(V, V)>> = (0..l).map(|i| {
            let d = (p[(i + 1) % l].0 - p[(i + l - 1) % l].0).unit();
            let x = nrm.cross(d).unit();
            (0..n).map(|k| {
                let a = TAU * k as f32 / n as f32;
                let q = x * a.cos() + nrm * a.sin();
                (p[i].0 + q * p[i].1, q)
            }).collect()
        }).collect();
        let mut len = 0.0;
        for i in 0..l {
            let j = (i + 1) % l;
            let e = (p[j].0 - p[i].0).len();
            for k in 0..n {
                let q = (k + 1) % n;
                let (a, b, c, d) = (rings[i][k], rings[j][k], rings[j][q], rings[i][q]);
                let (u0, u1) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
                let uv = [[u0, len], [u0, len + e], [u1, len + e], [u1, len]];
                self.raw([a.0, c.0, b.0], [a.1, c.1, b.1], [uv[0], uv[2], uv[1]], [m; 3]);
                self.raw([a.0, d.0, c.0], [a.1, d.1, c.1], [uv[0], uv[3], uv[2]], [m; 3]);
            }
            len += e;
        }
    }
    /// Кільце в площині XY.
    pub fn torus(&mut self, c: V, big: f32, r: f32, n: usize, k: usize, m: S) {
        let p: Vec<(V, f32)> = (0..n).map(|i| {
            let a = TAU * i as f32 / n as f32;
            (c + v(a.cos() * big, a.sin() * big, 0.0), r)
        }).collect();
        self.ringtube(&p, k, m);
    }
    /// Тіло обертання: (радіус, висота) знизу вгору; різкі злами лишаються різкими. `n` ≤ 8 дає гранчасту форму.
    pub fn lathe(&mut self, c: V, prof: &[P2], n: usize, m: S) {
        self.lathe2(c, prof, n, n > 8, &|_, _| 1.0, m);
    }
    /// `f(кут 0..1, частка висоти)` множить радіус: канелюри, скрути, вм'ятини.
    pub fn lathe2(&mut self, c: V, prof: &[P2], n: usize, smooth: bool, f: &dyn Fn(f32, f32) -> f32, m: S) {
        let m = self.hue(m);
        let l = prof.len();
        let (y0, y1) = (prof[0].1, prof[l - 1].1);
        let pt = |i: usize, k: usize| {
            let a = TAU * k as f32 / n as f32;
            let r = prof[i].0 * f(k as f32 / n as f32, (prof[i].1 - y0) / (y1 - y0).abs().max(1e-3));
            c + v(a.sin() * r, prof[i].1, a.cos() * r)
        };
        let seg = |i: usize| {
            let (dr, dy) = (prof[i + 1].0 - prof[i].0, prof[i + 1].1 - prof[i].1);
            let q = (dr * dr + dy * dy).sqrt().max(1e-6);
            (dy / q, -dr / q)
        };
        let nn = |i: usize, e: usize| {
            // нормаль на вершині кола e з боку відрізка i
            let a = seg(i);
            let o = if e == i { i.checked_sub(1) } else { (i + 1 < l - 1).then_some(i + 1) };
            match o.map(seg) {
                Some(b) if a.0 * b.0 + a.1 * b.1 > 0.72 => (a.0 + b.0, a.1 + b.1),
                _ => a,
            }
        };
        let mut len = 0.0;
        for i in 0..l - 1 {
            let e = ((prof[i + 1].0 - prof[i].0).powi(2) + (prof[i + 1].1 - prof[i].1).powi(2)).sqrt();
            let (na, nb) = (nn(i, i), nn(i, i + 1));
            let big = prof[i].0.max(prof[i + 1].0) * TAU / n as f32;
            for k in 0..n {
                let (a, b, cc, d) = (pt(i, k), pt(i, k + 1), pt(i + 1, k + 1), pt(i + 1, k));
                if smooth {
                    let q = |k: usize, w: (f32, f32)| {
                        // поправка на канелюри: нахил стінки вбік
                        let (p, h) = (pt(i, k + n - 1), pt(i, k + 1));
                        let tg = h - p;
                        let a = TAU * k as f32 / n as f32;
                        let o = if tg.len() > 1e-4 && prof[i].0 > 0.01 { v(tg.z, 0.0, -tg.x).unit() * -1.0 } else { v(a.sin(), 0.0, a.cos()) };
                        let o = if o.dot(v(a.sin(), 0.0, a.cos())) < 0.0 { -o } else { o };
                        (o * w.0 + UP * w.1).unit()
                    };
                    let u = |k: usize, y: f32| [k as f32 * big, y];
                    let uv = [u(k, len), u(k + 1, len), u(k + 1, len + e), u(k, len + e)];
                    let ns = [q(k, na), q(k + 1, na), q(k + 1, nb), q(k, nb)];
                    self.raw([a, b, cc], [ns[0], ns[1], ns[2]], [uv[0], uv[1], uv[2]], [m; 3]);
                    self.raw([a, cc, d], [ns[0], ns[2], ns[3]], [uv[0], uv[2], uv[3]], [m; 3]);
                } else {
                    self.quad(a, b, cc, d, m);
                }
            }
            len += e;
        }
        for (i, flip) in [(0, true), (l - 1, false)] {
            if prof[i].0 > 0.012 {
                let mut q: Vec<V> = (0..n).map(|k| pt(i, k)).collect();
                if flip {
                    q.reverse();
                }
                self.poly(&q, m);
            }
        }
    }

    // ---------- витягнуті обриси ----------
    /// Простий многокутник XY (проти годинникової стрілки), витягнутий від z0 до z1, з фаскою спереду й ззаду.
    pub fn slab(&mut self, p: &[P2], z0: f32, z1: f32, bev: f32, m: S) {
        let m = self.hue(m);
        let mut p = p.to_vec();
        let area: f32 = (0..p.len()).map(|i| {
            let q = p[(i + 1) % p.len()];
            p[i].0 * q.1 - q.0 * p[i].1
        }).sum();
        if area < 0.0 {
            p.reverse();
        }
        let n = p.len();
        let inner: Vec<P2> = if bev > 0.0 { inset(&p, bev) } else { p.clone() };
        let ix = ears(&inner);
        for (z, front) in [(z1, true), (z0, false)] {
            for t in &ix {
                let q = t.map(|i| v(inner[i].0, inner[i].1, z));
                if front { self.tri(q[0], q[1], q[2], m) } else { self.tri(q[0], q[2], q[1], m) }
            }
        }
        let w = S { a: m.a * 0.5, ..m.tone(self.wear) };
        let side = m.tone(0.94);
        for i in 0..n {
            let j = (i + 1) % n;
            let at = |q: P2, z: f32| v(q.0, q.1, z);
            self.quad(at(p[i], z0 + bev), at(p[j], z0 + bev), at(p[j], z1 - bev), at(p[i], z1 - bev), side);
            if bev > 0.0 {
                self.quad(at(p[i], z1 - bev), at(p[j], z1 - bev), at(inner[j], z1), at(inner[i], z1), w);
                self.quad(at(p[j], z0 + bev), at(p[i], z0 + bev), at(inner[i], z0), at(inner[j], z0), w);
            }
        }
    }
    /// Смуга між двома обрисами з однаковим числом точок: шестерні, обручі, лиштви, арки. `shut`: чи замкнена.
    pub fn strip(&mut self, out: &[P2], inn: &[P2], z0: f32, z1: f32, shut: bool, m: S) {
        let m = self.hue(m);
        let n = out.len();
        let at = |q: P2, z: f32| v(q.0, q.1, z);
        let e = if shut { n } else { n - 1 };
        for i in 0..e {
            let j = (i + 1) % n;
            self.quad(at(inn[i], z1), at(out[i], z1), at(out[j], z1), at(inn[j], z1), m);
            self.quad(at(out[i], z0), at(inn[i], z0), at(inn[j], z0), at(out[j], z0), m);
            self.quad(at(out[i], z1), at(out[i], z0), at(out[j], z0), at(out[j], z1), m.tone(0.95));
            self.quad(at(inn[i], z0), at(inn[i], z1), at(inn[j], z1), at(inn[j], z0), m.tone(0.8));
        }
        if !shut {
            for (i, f) in [(0, false), (n - 1, true)] {
                let q = [at(inn[i], z0), at(out[i], z0), at(out[i], z1), at(inn[i], z1)];
                if f { self.quad(q[3], q[2], q[1], q[0], m) } else { self.quad(q[0], q[1], q[2], q[3], m) }
            }
        }
    }
    /// Шестерня в площині XY з шпицями.
    pub fn gear(&mut self, r: f32, teeth: usize, th: f32, spokes: usize, m: S) {
        let (mut o, mut i) = (vec![], vec![]);
        let tooth = TAU * r / teeth as f32 * 0.42;
        for t in 0..teeth {
            for (da, rr) in [(0.0, r), (0.12, r + tooth), (0.40, r + tooth), (0.52, r)] {
                let a = TAU * (t as f32 + da) / teeth as f32;
                o.push((a.cos() * rr, a.sin() * rr));
                i.push((a.cos() * r * 0.76, a.sin() * r * 0.76));
            }
        }
        self.strip(&o, &i, -th * 0.5, th * 0.5, true, m);
        for q in 0..spokes {
            let a = TAU * q as f32 / spokes as f32;
            let d = v(a.cos(), a.sin(), 0.0);
            self.beam(d * (r * 0.1), d * (r * 0.8), r * 0.13, th * 0.6, 0.0, m);
        }
        let t = ID.rx(90.0);
        self.on(t, |k| k.lathe(O, &[(r * 0.2, -th * 0.75), (r * 0.24, -th * 0.6), (r * 0.24, th * 0.6), (r * 0.2, th * 0.75), (r * 0.1, th * 0.75), (r * 0.09, th * 0.95)], 10, m));
    }
    /// Склепіння з клинчастих каменів: ширина прорізу, висота п'ят, товщина й глибина. `gothic` загострює.
    pub fn arch(&mut self, w: f32, h: f32, th: f32, dep: f32, n: usize, gothic: f32, bev: f32, m: S) {
        let c = arch_line(w, h, n, gothic, 0.0);
        let o = arch_line(w, h, n, gothic, th);
        for i in 0..n {
            let q = |p: P2, z: f32| v(p.0, p.1, z);
            let (a, b, d, e) = (c[i], o[i], o[i + 1], c[i + 1]);
            let g = self.d.r(0.0, 0.06) * dep.min(1.0);
            let z = dep * 0.5 + if i * 2 + 1 == n { 0.08 * dep.min(1.0) } else { g };
            // камінь склепіння: «низ» дивиться в проріз
            self.hexa([q(e, z), q(a, z), q(a, -z), q(e, -z), q(d, z), q(b, z), q(b, -z), q(d, -z)], bev, m);
        }
    }

    // ---------- каміння ----------
    /// Скеля з пласкими сколами: куля, зрізана випадковими площинами. `sub` 1..3 — дрібність.
    /// `up` > 0 робить вертикальні грані стрімкішими: стовпи й гребені.
    pub fn rock2(&mut self, c: V, size: V, sub: usize, cuts: usize, up: f32, m: S) {
        let m = self.hue(m);
        let mut pl: Vec<(V, f32)> = (0..cuts).map(|_| {
            let mut d = self.d.dir();
            d.y *= 1.0 - up;
            (d.unit(), self.d.r(0.58, 0.95))
        }).collect();
        pl.push((v(self.d.j(0.3), 1.0, self.d.j(0.3)).unit(), self.d.r(0.72, 0.92)));
        let f = |d: V| {
            let mut r: f32 = 1.12;
            for (n, h) in &pl {
                let q = d.dot(*n);
                if q > 0.05 {
                    r = r.min(h / q);
                }
            }
            r + (noise(d * 5.0 + c) - 0.5) * 0.035
        };
        let half = size * 0.5;
        let (vs, ix) = ico(sub);
        let p: Vec<V> = vs.iter().map(|d| c + *d * f(*d) * half).collect();
        for t in ix {
            let q = t.map(|i| p[i]);
            // кожен скол трохи іншого тону
            let nn = (q[1] - q[0]).cross(q[2] - q[0]).unit();
            let id = pl.iter().enumerate().max_by(|a, b| nn.dot(a.1.0).total_cmp(&nn.dot(b.1.0))).map_or(0, |a| a.0);
            let tn = 0.9 + 0.2 * h3(id as i32 * 7, (c.x * 13.0) as i32, 3);
            self.tri(q[0], q[1], q[2], m.tone(tn));
        }
    }
    /// Кристал: гранчаста призма з гострим кінцем; світиться дужче до вістря.
    pub fn gem(&mut self, a: V, d: V, r: f32, l: f32, n: usize, m: S) {
        let m = self.hue(m);
        let t = T::aim(a, d, v(0.3, 0.1, 0.9));
        let tw = self.d.r(0.0, TAU);
        let tilt = self.d.j(0.25);
        self.on(t, |k| {
            let ring = |y: f32, q: f32| -> Vec<V> { (0..n).map(|i| {
                let a = tw + TAU * i as f32 / n as f32;
                v(a.cos() * r * q, y, a.sin() * r * q)
            }).collect() };
            let (lo, hi) = (ring(0.0, 0.8), ring(l * 0.68, 1.0));
            let hi: Vec<V> = hi.iter().map(|p| *p + UP * (p.x * tilt + p.z * tilt * 0.6)).collect();
            let tip = v(r * tilt, l, r * tilt * 0.5);
            let (dark, mid, br) = (S { g: m.g * 0.35, ..m.tone(0.6) }, m, S { g: m.g * 1.25, ..m.tone(1.2) });
            for i in 0..n {
                let j = (i + 1) % n;
                let f = 0.88 + 0.24 * (i % 2) as f32;
                k.quad4(lo[j], lo[i], hi[i], hi[j], [dark.tone(f), dark.tone(f), mid.tone(f), mid.tone(f)]);
                let nn = (hi[i] - hi[j]).cross(tip - hi[j]).unit();
                k.raw([hi[j], hi[i], tip], [nn; 3], [[0.0, 0.0], [r, 0.0], [0.0, r]], [mid.tone(f), mid.tone(f), br]);
            }
        });
    }
    /// Кущ кристалів.
    pub fn gems(&mut self, c: V, r: f32, h: f32, cnt: usize, m: S) {
        for i in 0..cnt {
            let a = TAU * i as f32 / cnt as f32 + self.d.j(0.5);
            let q = if i == 0 { 0.0 } else { self.d.r(0.4, 1.0) };
            let d = v(a.cos() * q * 0.8, 1.0, a.sin() * q * 0.8);
            let l = h * (1.0 - q * 0.5) * self.d.r(0.75, 1.1);
            let p = c + v(a.cos() * q * r * 0.6, -0.1 * h, a.sin() * q * r * 0.6);
            let n = 5 + i % 2;
            self.gem(p, d, l * self.d.r(0.1, 0.16), l, n, m);
        }
    }

    // ---------- ліплення ----------
    /// Тіло, задане відстанню до поверхні: сітка з кліткою `cell`, гладкі нормалі.
    pub fn sculpt(&mut self, lo: V, hi: V, cell: f32, f: &dyn Fn(V) -> Clay) {
        let n = [0, 1, 2].map(|i| ((hi.at(i) - lo.at(i)) / cell).ceil() as usize + 2);
        let at = |x: usize, y: usize, z: usize| lo + v(x as f32 - 0.5, y as f32 - 0.5, z as f32 - 0.5) * cell;
        let id = |x: usize, y: usize, z: usize| (z * n[1] + y) * n[0] + x;
        let mut g = vec![f32::MAX; n[0] * n[1] * n[2]];
        // рахуємо лише поблизу поверхні
        const B: usize = 6;
        for bz in (0..n[2]).step_by(B) {
            for by in (0..n[1]).step_by(B) {
                for bx in (0..n[0]).step_by(B) {
                    let c = at(bx, by, bz) + v(1.0, 1.0, 1.0) * (cell * (B as f32 - 1.0) * 0.5);
                    let d = f(c).d;
                    let far = d.abs() > cell * B as f32 * 1.6;
                    for z in bz..(bz + B).min(n[2]) {
                        for y in by..(by + B).min(n[1]) {
                            for x in bx..(bx + B).min(n[0]) {
                                g[id(x, y, z)] = if far { d } else { f(at(x, y, z)).d };
                            }
                        }
                    }
                }
            }
        }
        // вершина в кожній клітинці, яку перетинає поверхня
        let mut vid = vec![u32::MAX; g.len()];
        let mut vs: Vec<(V, V)> = vec![];
        for z in 0..n[2] - 1 {
            for y in 0..n[1] - 1 {
                for x in 0..n[0] - 1 {
                    let c = [0usize, 1, 2, 3, 4, 5, 6, 7].map(|k| g[id(x + (k & 1), y + (k >> 1 & 1), z + (k >> 2 & 1))]);
                    let neg = c.iter().filter(|q| **q < 0.0).count();
                    if neg == 0 || neg == 8 {
                        continue;
                    }
                    let (mut s, mut w) = (O, 0.0);
                    for a in 0..8usize {
                        for b in [1usize, 2, 4] {
                            let e = a | b;
                            if e == a || (c[a] < 0.0) == (c[e] < 0.0) {
                                continue;
                            }
                            let t = c[a] / (c[a] - c[e]);
                            let p = |k: usize| at(x + (k & 1), y + (k >> 1 & 1), z + (k >> 2 & 1));
                            s = s + p(a).mix(p(e), t);
                            w += 1.0;
                        }
                    }
                    let p = s / w;
                    let h = cell * 0.35;
                    let q = f(p).d;
                    let nn = (v(f(p + v(h, 0.0, 0.0)).d - f(p - v(h, 0.0, 0.0)).d, f(p + v(0.0, h, 0.0)).d - f(p - v(0.0, h, 0.0)).d, f(p + v(0.0, 0.0, h)).d - f(p - v(0.0, 0.0, h)).d)).unit();
                    // підтягуємо вершину на саму поверхню
                    let p = p - nn * q.clamp(-cell * 0.5, cell * 0.5);
                    vid[id(x, y, z)] = vs.len() as u32;
                    vs.push((p, nn));
                }
            }
        }
        for z in 1..n[2] - 1 {
            for y in 1..n[1] - 1 {
                for x in 1..n[0] - 1 {
                    let a = g[id(x, y, z)] < 0.0;
                    for ax in 0..3 {
                        let e = [(1, 0, 0), (0, 1, 0), (0, 0, 1)][ax];
                        let b = g[id(x + e.0, y + e.1, z + e.2)] < 0.0;
                        if a == b {
                            continue;
                        }
                        let q = match ax {
                            0 => [id(x, y - 1, z - 1), id(x, y, z - 1), id(x, y, z), id(x, y - 1, z)],
                            1 => [id(x - 1, y, z - 1), id(x - 1, y, z), id(x, y, z), id(x, y, z - 1)],
                            _ => [id(x - 1, y - 1, z), id(x, y - 1, z), id(x, y, z), id(x - 1, y, z)],
                        };
                        let mut q = q.map(|i| vid[i]);
                        if q.contains(&u32::MAX) {
                            continue;
                        }
                        if !a {
                            q.reverse();
                        }
                        let q = q.map(|i| vs[i as usize]);
                        let short = (q[0].0 - q[2].0).len() < (q[1].0 - q[3].0).len();
                        for t in if short { [[0, 1, 2], [0, 2, 3]] } else { [[0, 1, 3], [1, 2, 3]] } {
                            let w = t.map(|i: usize| q[i]);
                            let m = f((w[0].0 + w[1].0 + w[2].0) / 3.0).m;
                            let uv = w.map(|p| [p.0.x + p.0.z, p.0.y]);
                            // усередині однієї породи колір переходить плавно, між породами межа чітка
                            let c = w.map(|p| f(p.0).m);
                            let c = if c.iter().all(|q| q.k == m.k && q.old == m.old) { c } else { [m; 3] };
                            self.raw(w.map(|p| p.0), w.map(|p| p.1), uv, c);
                        }
                    }
                }
            }
        }
    }

    // ---------- тканина, листя, знаки ----------
    /// Полотнище, що звисає від `a` до `b` на `h` униз. `cut`: 0 рівний край, 1 ластівчин хвіст, 2 гострий, 3 драний.
    pub fn drape(&mut self, a: V, b: V, h: f32, cut: u8, wave: f32, m: S) {
        let m = self.hue(m);
        let (nx, ny) = (6usize, 5usize);
        let n = (b - a).cross(UP).unit();
        let ph = self.d.r(0.0, TAU);
        let rag: Vec<f32> = (0..=nx).map(|_| self.d.r(0.55, 1.0)).collect();
        let p = |i: usize, j: usize| {
            let (u, w) = (i as f32 / nx as f32, j as f32 / ny as f32);
            let e = (u * 2.0 - 1.0).abs();
            let l = h * match cut {
                1 => 0.72 + 0.28 * e,
                2 => 1.0 - 0.35 * e,
                3 => rag[i],
                _ => 1.0,
            };
            a.mix(b, u) - UP * (l * w) + n * ((u * 9.0 + ph + w * 2.0).sin() * wave * (0.35 + w * 0.65))
        };
        for i in 0..nx {
            for j in 0..ny {
                let q = [p(i, j + 1), p(i + 1, j + 1), p(i + 1, j), p(i, j)];
                self.quad(q[0], q[1], q[2], q[3], m);
                self.quad(q[1], q[0], q[3], q[2], m.tone(0.85));
            }
        }
    }
    /// Одна картка листя: `cell` 0..2 листя, 3 із цвітом.
    pub fn leaf(&mut self, c: V, out: V, size: f32, cell: usize, m: S) {
        let t0 = self.t;
        let o = t0.dir(out).unit();
        let tilt = (o + self.d.dir() * 0.95).unit();
        let x0 = tilt.side();
        let a = self.d.r(0.0, TAU);
        let x = x0 * a.cos() + tilt.cross(x0) * a.sin();
        let y = tilt.cross(x);
        let c = t0.p(c);
        let r = size * 0.5 * t0.y.len();
        let (u, w) = ((cell % 2) as f32 * 0.5, (cell / 2) as f32 * 0.5);
        let m = self.hue(m);
        let q = [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(i, j)| Vert {
            p: c + x * (i * r) + y * (j * r) - o * (if i * j > 0.0 { r * 0.22 } else { 0.0 }),
            n: (o + (x * i + y * j) * 0.35).unit(),
            uv: [u + 0.25 + i * 0.246, w + 0.25 - j * 0.246],
            c: [m.c[0], m.c[1], m.c[2], m.g],
            k: 0.0,
            a: 0.0,
        });
        self.leaf.push([q[0], q[1], q[2]]);
        self.leaf.push([q[0], q[2], q[3]]);
    }
    /// Пухка куля листя.
    pub fn crown(&mut self, c: V, r: V, n: usize, size: f32, m: S) {
        for i in 0..n {
            // рівномірно по кулі
            let y = 1.0 - 2.0 * (i as f32 + 0.5) / n as f32;
            let a = i as f32 * 2.399963;
            let q = (1.0 - y * y).sqrt();
            let d = v(q * a.cos(), y, q * a.sin());
            let k = self.d.r(0.6, 1.08);
            let sh = 0.62 + 0.3 * (d.y * 0.5 + 0.5) + (k - 0.6) * 0.35 + self.d.j(0.06);
            let cell = self.d.n(3);
            let sz = size * self.d.r(0.8, 1.2);
            self.leaf(c + d * r * k, d + UP * 0.2, sz, cell, m.tone(sh));
        }
    }
    /// Плющ: до `n` карток листя на вже зробленій поверхні там, де `f` дозволяє (частка густоти). Починає з трикутника `from`.
    pub fn ivy(&mut self, from: usize, n: usize, size: f32, m: S, f: &dyn Fn(V, V) -> f32) {
        let area: Vec<f32> = self.tris[from..].iter().scan(0.0, |s, t| {
            *s += (t[1].p - t[0].p).cross(t[2].p - t[0].p).len();
            Some(*s)
        }).collect();
        let Some(all) = area.last().copied() else { return };
        let old = self.t;
        self.t = ID;
        for _ in 0..n * 12 {
            let q = self.d.r(0.0, all);
            let i = area.partition_point(|a| *a < q).min(area.len() - 1);
            let t = self.tris[from + i];
            let (a, b) = (self.d.f().sqrt(), self.d.f());
            let p = t[0].p * (1.0 - a) + t[1].p * (a * (1.0 - b)) + t[2].p * (a * b);
            let nn = (t[1].p - t[0].p).cross(t[2].p - t[0].p).unit();
            if self.d.f() * 12.0 < f(p, nn) {
                let sz = size * self.d.r(0.7, 1.3);
                let cell = self.d.n(3);
                self.leaf(p + nn * (sz * 0.12), nn + UP * 0.35, sz, cell, m);
            }
        }
        self.t = old;
    }
    /// Рядок вигаданих знаків на площині XY (лицем до +Z): `w` довжина рядка, `h` висота знака.
    pub fn runes(&mut self, c: V, w: f32, h: f32, n: usize, m: S) {
        const G: [&[[f32; 4]]; 10] = [
            &[[0.0, 0.0, 0.0, 1.0], [0.0, 1.0, 0.6, 0.7], [0.0, 0.6, 0.6, 0.3]],
            &[[0.3, 0.0, 0.3, 1.0], [0.0, 0.7, 0.3, 1.0], [0.3, 1.0, 0.6, 0.7]],
            &[[0.0, 0.0, 0.0, 1.0], [0.6, 0.0, 0.6, 1.0], [0.0, 0.6, 0.6, 0.4]],
            &[[0.0, 0.0, 0.3, 1.0], [0.3, 1.0, 0.6, 0.0], [0.1, 0.4, 0.5, 0.4]],
            &[[0.0, 0.5, 0.3, 1.0], [0.3, 1.0, 0.6, 0.5], [0.6, 0.5, 0.3, 0.0], [0.3, 0.0, 0.0, 0.5]],
            &[[0.0, 0.0, 0.0, 1.0], [0.0, 0.5, 0.6, 1.0], [0.0, 0.5, 0.6, 0.0]],
            &[[0.3, 0.0, 0.3, 1.0], [0.0, 0.25, 0.6, 0.75]],
            &[[0.0, 1.0, 0.6, 1.0], [0.6, 1.0, 0.0, 0.0], [0.0, 0.0, 0.6, 0.0]],
            &[[0.0, 0.0, 0.0, 0.6], [0.0, 0.6, 0.5, 1.0], [0.5, 1.0, 0.5, 0.3]],
            &[[0.1, 0.0, 0.1, 1.0], [0.5, 0.0, 0.5, 1.0], [0.1, 0.85, 0.5, 0.15]],
        ];
        let st = w / n as f32;
        for i in 0..n {
            let q = self.d.n(10);
            let gw = (st * 0.75).min(h * 0.75) / 0.6;
            let x0 = c.x - w * 0.5 + st * (i as f32 + 0.5) - gw * 0.3;
            for l in G[q] {
                let (a, b) = (v(x0 + l[0] * gw, c.y + (l[1] - 0.5) * h, c.z), v(x0 + l[2] * gw, c.y + (l[3] - 0.5) * h, c.z));
                let d = (b - a).unit();
                let o = v(-d.y, d.x, 0.0) * (h * 0.06);
                self.quad(a - o, b - o, b + o, a + o, m);
            }
        }
    }

    /// Найближча до глядача поверхня вже зробленого над точкою (x, y) власної системи: її z.
    pub fn front(&self, x: f32, y: f32) -> Option<f32> {
        let (o, d) = (self.t.p(v(x, y, 60.0)), self.t.dir(v(0.0, 0.0, -1.0)));
        let mut best = f32::MAX;
        for t in &self.tris {
            let (a, e, f) = (t[0].p, t[1].p - t[0].p, t[2].p - t[0].p);
            let h = d.cross(f);
            let q = e.dot(h);
            if q.abs() < 1e-9 {
                continue;
            }
            let s = o - a;
            let u = s.dot(h) / q;
            let w = s.cross(e);
            let r = d.dot(w) / q;
            let l = f.dot(w) / q;
            if u >= 0.0 && r >= 0.0 && u + r <= 1.0 && l > 0.0 && l < best {
                best = l;
            }
        }
        (best < 119.0).then_some(60.0 - best)
    }
    /// Кладе точки ламаної на передню поверхню, піднімаючи на `up`; де поверхні немає, лишає як було.
    pub fn cling(&self, p: &[V], up: f32) -> Vec<V> {
        p.iter().map(|q| v(q.x, q.y, self.front(q.x, q.y).map_or(q.z, |z| z + up))).collect()
    }

    // ---------- доробка ----------
    /// Габарити.
    pub fn bounds(&self) -> (V, V) {
        let mut lo = v(1e9, 1e9, 1e9);
        let mut hi = -lo;
        for t in self.tris.iter().chain(&self.leaf) {
            for q in t {
                lo = v(lo.x.min(q.p.x), lo.y.min(q.p.y), lo.z.min(q.p.z));
                hi = v(hi.x.max(q.p.x), hi.y.max(q.p.y), hi.z.max(q.p.z));
            }
        }
        (lo, hi)
    }
    /// Прибирає те, що під землею, і затемнює кутки: сіточка зайнятих кубиків, промені з кожної вершини.
    pub fn finish(&mut self) {
        // глибше ніж на пів метра під землею нічого не видно навіть на схилі
        self.tris.retain(|t| t.iter().any(|q| q.p.y > -0.6) && !(t.iter().all(|q| q.p.y < 0.03) && t[0].n.y < -0.5));
        if self.tris.is_empty() {
            return;
        }
        let (lo, hi) = self.bounds();
        let size = hi - lo;
        let big = size.x.max(size.y).max(size.z);
        let cell = (big / 72.0).max(0.045);
        let n = [0, 1, 2].map(|i| (size.at(i) / cell) as usize + 3);
        let mut occ = vec![false; n[0] * n[1] * n[2]];
        let ix = |p: V| {
            let q = (p - lo) / cell + v(1.0, 1.0, 1.0);
            if q.x < 0.0 || q.y < 0.0 || q.z < 0.0 {
                return None;
            }
            let (x, y, z) = (q.x as usize, q.y as usize, q.z as usize);
            (x < n[0] && y < n[1] && z < n[2]).then(|| (z * n[1] + y) * n[0] + x)
        };
        for t in &self.tris {
            let (a, b, c) = (t[0].p, t[1].p, t[2].p);
            let e = (b - a).len().max((c - a).len()).max((c - b).len());
            let k = ((e / cell * 1.3).ceil() as usize).clamp(1, 90);
            let nn = (b - a).cross(c - a).unit() * (cell * 0.45);
            for i in 0..=k {
                for j in 0..=k - i {
                    let p = a + (b - a) * (i as f32 / k as f32) + (c - a) * (j as f32 / k as f32) - nn;
                    if let Some(q) = ix(p) {
                        occ[q] = true;
                    }
                }
            }
        }
        let d = Dice::new(77);
        let dirs: Vec<V> = (0..14).map(|i| {
            let y = 1.0 - (i as f32 + 0.5) / 14.0;
            let a = i as f32 * 2.399963 + d.j(0.2);
            let r = (1.0 - y * y).sqrt();
            v(r * a.cos(), y, r * a.sin())
        }).collect();
        let hit = |p: V| p.y < -0.05 || ix(p).is_some_and(|q| occ[q]);
        let steps = [1.6f32, 2.8, 4.6, 7.5, 12.0];
        let shade = |p: V, nn: V| {
            let x = nn.side();
            let z = x.cross(nn);
            let mut open = 0.0;
            for q in &dirs {
                let w = x * q.x + nn * (q.y + 0.12) + z * q.z;
                let mut free = 1.0;
                for (i, l) in steps.iter().enumerate() {
                    if hit(p + nn * (cell * 0.7) + w * (l * cell)) {
                        free = i as f32 / steps.len() as f32 * 0.85;
                        break;
                    }
                }
                open += free;
            }
            open / dirs.len() as f32
        };
        for t in &mut self.tris {
            for q in t.iter_mut() {
                let o = shade(q.p, q.n);
                let k = lerp(0.42, 1.08, o.powf(0.85)) * lerp(0.88, 1.0, step(0.0, 0.9, q.p.y));
                let k = lerp(k, 1.0, (q.c[3] * 1.4).min(1.0));
                (0..3).for_each(|i| q.c[i] = (q.c[i] * k).min(1.0));
                // у кутках більше моху й пилу
                let f = q.a.fract();
                if f > 0.0 {
                    q.a = q.a.floor() + (f * lerp(1.5, 0.8, o)).min(0.98);
                }
            }
        }
        let mut lf = std::mem::take(&mut self.leaf);
        for t in &mut lf {
            for q in t.iter_mut() {
                let o = shade(q.p, q.n);
                (0..3).for_each(|i| q.c[i] *= lerp(0.6, 1.0, o));
            }
        }
        self.leaf = lf;
    }
}

// ---------- глина для ліплення ----------
#[derive(Clone, Copy)]
pub struct Clay {
    pub d: f32,
    pub m: S,
}
/// М'яке злиття.
pub fn smin(a: f32, b: f32, k: f32) -> f32 {
    if k <= 0.0 {
        return a.min(b);
    }
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - h * h * k * 0.25
}
impl Clay {
    pub fn new(m: S) -> Clay {
        Clay { d: 1e6, m }
    }
    /// Додає тіло; `k` — наскільки м'яко зливається.
    pub fn add(self, d: f32, k: f32, m: S) -> Clay {
        Clay { d: smin(self.d, d, k), m: if d < self.d { m } else { self.m } }
    }
    pub fn cut(self, d: f32, k: f32) -> Clay {
        Clay { d: -smin(-self.d, d, k), m: self.m }
    }
    /// Вирізане місце має свій колір.
    pub fn cutm(self, d: f32, k: f32, m: S) -> Clay {
        Clay { d: -smin(-self.d, d, k), m: if d < -self.d + 0.02 { m } else { self.m } }
    }
}
pub fn ell(p: V, c: V, r: V) -> f32 {
    let q = p - c;
    let a = v(q.x / r.x, q.y / r.y, q.z / r.z).len();
    let b = v(q.x / (r.x * r.x), q.y / (r.y * r.y), q.z / (r.z * r.z)).len();
    if b < 1e-6 { -r.x.min(r.y).min(r.z) } else { a * (a - 1.0) / b }
}
pub fn cap(p: V, a: V, b: V, ra: f32, rb: f32) -> f32 {
    let (q, d) = (p - a, b - a);
    let t = (q.dot(d) / d.dot(d).max(1e-9)).clamp(0.0, 1.0);
    (q - d * t).len() - lerp(ra, rb, t)
}
pub fn cube(p: V, c: V, h: V, r: f32) -> f32 {
    let q = (p - c).abs() - h + v(r, r, r);
    let o = v(q.x.max(0.0), q.y.max(0.0), q.z.max(0.0)).len();
    o + q.x.max(q.y).max(q.z).min(0.0) - r
}

// ---------- обриси ----------
/// Лінія склепіння: n+1 точок від правої п'яти до лівої; `off` відступ назовні.
pub fn arch_line(w: f32, h: f32, n: usize, gothic: f32, off: f32) -> Vec<P2> {
    let r = w * 0.5;
    (0..=n).map(|i| {
        let t = i as f32 / n as f32;
        // загострена арка: два кола з рознесеними центрами
        let e = r * gothic;
        let rr = r + e;
        let top = (rr * rr - e * e).sqrt();
        let end = (top / rr).asin();
        let half = |u: f32| {
            let a = end * u;
            let rr = rr + off;
            (a.cos() * rr - e, h + a.sin() * rr)
        };
        let end_o = (((rr + off) * (rr + off) - e * e).sqrt() / (rr + off)).asin();
        let half = |u: f32| if off > 0.0 { let a = end_o * u; (a.cos() * (rr + off) - e, h + a.sin() * (rr + off)) } else { half(u) };
        if t <= 0.5 { half(t * 2.0) } else { let q = half((1.0 - t) * 2.0); (-q.0, q.1) }
    }).collect()
}
/// Обрис відступає всередину.
fn inset(p: &[P2], d: f32) -> Vec<P2> {
    let n = p.len();
    (0..n).map(|i| {
        let (a, b, c) = (p[(i + n - 1) % n], p[i], p[(i + 1) % n]);
        let u = |a: P2, b: P2| {
            let (x, y) = (b.0 - a.0, b.1 - a.1);
            let l = (x * x + y * y).sqrt().max(1e-6);
            (x / l, y / l)
        };
        let (e, f) = (u(a, b), u(b, c));
        let (n1, n2) = ((-e.1, e.0), (-f.1, f.0));
        let k = 1.0 + n1.0 * n2.0 + n1.1 * n2.1;
        let m = ((n1.0 + n2.0) / k.max(0.35), (n1.1 + n2.1) / k.max(0.35));
        (b.0 + m.0 * d, b.1 + m.1 * d)
    }).collect()
}
/// Розбиває простий многокутник на трикутники.
fn ears(p: &[P2]) -> Vec<[usize; 3]> {
    let mut l: Vec<usize> = (0..p.len()).collect();
    let mut out = vec![];
    let cr = |a: P2, b: P2, c: P2| (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
    let mut guard = 0;
    while l.len() > 3 && guard < 4000 {
        guard += 1;
        let n = l.len();
        let mut best = None;
        for i in 0..n {
            let (a, b, c) = (l[(i + n - 1) % n], l[i], l[(i + 1) % n]);
            let q = cr(p[a], p[b], p[c]);
            if q <= 1e-9 {
                continue;
            }
            if l.iter().any(|k| *k != a && *k != b && *k != c && cr(p[a], p[b], p[*k]) >= 0.0 && cr(p[b], p[c], p[*k]) >= 0.0 && cr(p[c], p[a], p[*k]) >= 0.0) {
                continue;
            }
            let e = (p[a].0 - p[c].0).powi(2) + (p[a].1 - p[c].1).powi(2);
            if best.is_none_or(|b: (usize, f32)| e < b.1) {
                best = Some((i, e));
            }
        }
        let i = best.map_or(0, |b| b.0);
        out.push([l[(i + n - 1) % n], l[i], l[(i + 1) % n]]);
        l.remove(i);
    }
    if l.len() == 3 {
        out.push([l[0], l[1], l[2]]);
    }
    out
}
/// Куля з трикутників.
fn ico(sub: usize) -> (Vec<V>, Vec<[usize; 3]>) {
    let g = 1.618034;
    let mut p: Vec<V> = [(-1.0, g, 0.0), (1.0, g, 0.0), (-1.0, -g, 0.0), (1.0, -g, 0.0), (0.0, -1.0, g), (0.0, 1.0, g), (0.0, -1.0, -g), (0.0, 1.0, -g), (g, 0.0, -1.0), (g, 0.0, 1.0), (-g, 0.0, -1.0), (-g, 0.0, 1.0)].iter().map(|q| v(q.0, q.1, q.2).unit()).collect();
    let mut t: Vec<[usize; 3]> = vec![[0, 11, 5], [0, 5, 1], [0, 1, 7], [0, 7, 10], [0, 10, 11], [1, 5, 9], [5, 11, 4], [11, 10, 2], [10, 7, 6], [7, 1, 8], [3, 9, 4], [3, 4, 2], [3, 2, 6], [3, 6, 8], [3, 8, 9], [4, 9, 5], [2, 4, 11], [6, 2, 10], [8, 6, 7], [9, 8, 1]];
    for _ in 0..sub {
        let mut mid = std::collections::HashMap::new();
        let mut o = vec![];
        for q in &t {
            let m = [(0, 1), (1, 2), (2, 0)].map(|(a, b)| {
                let k = (q[a].min(q[b]), q[a].max(q[b]));
                *mid.entry(k).or_insert_with(|| {
                    p.push(((p[k.0] + p[k.1]) * 0.5).unit());
                    p.len() - 1
                })
            });
            o.extend([[q[0], m[0], m[2]], [q[1], m[1], m[0]], [q[2], m[2], m[1]], m]);
        }
        t = o;
    }
    (p, t)
}
