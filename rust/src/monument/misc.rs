//! Людські землі: Соляний Берег (salt_), Затоплена Столиця (drown_), Попільне Море (ash_).
use super::kit::*;
use super::parts::*;

pub const KINDS: &[&str] = &[
    "salt_house", "salt_house2", "salt_big", "salt_lamp", "salt_boat", "salt_ship", "salt_pier", "salt_fence", "salt_well", "salt_prop1", "salt_prop2", "salt_prop3", "salt_ruin", "salt_rock", "salt_heap",
    "drown_house", "drown_house2", "drown_big", "drown_arch", "drown_statue", "drown_lamp", "drown_boat", "drown_prop1", "drown_prop2", "drown_prop3", "drown_ruin", "drown_rock", "drown_bridge", "drown_throne",
    "ash_house", "ash_big", "ash_lamp", "ash_ship", "ash_boat", "ash_prop1", "ash_prop2", "ash_prop3", "ash_ruin", "ash_rock", "ash_tower", "ash_bones",
];

const PLANK: S = s(WOOD, 0.6, 0.54, 0.46).old(SALT, 0.25).var(0.14);
const BEAM: S = s(WOOD, 0.4, 0.33, 0.27).old(SALT, 0.2).var(0.1);
const LIME: S = s(STONE, 0.88, 0.86, 0.8).old(SALT, 0.1).var(0.03);
const COAST: S = s(ROCK, 0.66, 0.64, 0.6).old(SALT, 0.5).var(0.08);
const STONEW: S = s(STONE, 0.6, 0.58, 0.54).old(SALT, 0.35).var(0.08);
const THATCH: S = s(TILE, 0.62, 0.52, 0.36).var(0.16);
const REDT: S = s(TILE, 0.62, 0.3, 0.22).old(SALT, 0.2).var(0.14);
const BLUE: S = s(WOOD, 0.3, 0.46, 0.58).old(SALT, 0.3).var(0.1);
const SAIL: S = s(CLOTH, 0.84, 0.78, 0.66).var(0.05);
const ROPE: S = s(CLOTH, 0.64, 0.54, 0.38).var(0.05);
const NET: S = s(CLOTH, 0.42, 0.46, 0.42).var(0.05);
const IRON: S = s(METAL, 0.36, 0.36, 0.38).old(RUST, 0.5).var(0.05);
const SALTW: S = s(ROCK, 0.95, 0.94, 0.92).var(0.03);
const WARM: S = s(GLOW, 1.0, 0.8, 0.46).glow(0.5);
const FC: [f32; 3] = [1.0, 0.78, 0.44];

const WET: S = s(STONE, 0.5, 0.58, 0.56).old(MOSS, 0.5).var(0.07);
const WETD: S = s(STONE, 0.34, 0.42, 0.42).old(MOSS, 0.5).var(0.08);
const MARBLE: S = s(STONE, 0.74, 0.78, 0.74).old(MOSS, 0.4).var(0.05);
const VERD: S = s(METAL, 0.36, 0.56, 0.48).old(PATINA, 0.7).var(0.06);
const GOLDW: S = s(METAL, 0.78, 0.62, 0.32).old(PATINA, 0.4).var(0.05);
const TILEB: S = s(TILE, 0.3, 0.42, 0.46).old(MOSS, 0.45).var(0.12);
const CORAL: S = s(BONE, 0.82, 0.46, 0.42).var(0.12);
const WEED: S = s(CLOTH, 0.3, 0.46, 0.26).var(0.2);
const DEEP: S = s(GLOW, 0.4, 0.9, 0.86).glow(0.42);
const DC: [f32; 3] = [0.42, 0.9, 0.86];

const CHAR: S = s(WOOD, 0.17, 0.15, 0.14).old(ASH, 0.45).var(0.12);
const ASHST: S = s(STONE, 0.44, 0.41, 0.39).old(ASH, 0.6).var(0.08);
const ASHR: S = s(ROCK, 0.36, 0.33, 0.32).old(ASH, 0.6).var(0.1);
const DUNE: S = s(ROCK, 0.42, 0.39, 0.38).var(0.03);
const EMB: S = s(LAVA, 1.0, 0.42, 0.14).glow(0.5);
const AC: [f32; 3] = [1.0, 0.5, 0.22];

pub fn make(k: &mut Kit, w: &str) -> bool {
    match w {
        "salt_house" => s_house(k),
        "salt_house2" => s_house2(k),
        "salt_big" => s_big(k),
        "salt_lamp" => s_lamp(k),
        "salt_boat" => s_boat(k),
        "salt_ship" => s_ship(k),
        "salt_pier" => s_pier(k),
        "salt_fence" => s_fence(k),
        "salt_well" => s_well(k),
        "salt_prop1" => s_prop1(k),
        "salt_prop2" => s_prop2(k),
        "salt_prop3" => s_prop3(k),
        "salt_ruin" => s_ruin(k),
        "salt_rock" => s_rock(k),
        "salt_heap" => s_heap(k),
        "drown_house" => d_house(k),
        "drown_house2" => d_house2(k),
        "drown_big" => d_big(k),
        "drown_arch" => d_arch(k),
        "drown_statue" => d_statue(k),
        "drown_lamp" => d_lamp(k),
        "drown_boat" => d_boat(k),
        "drown_prop1" => d_prop1(k),
        "drown_prop2" => d_prop2(k),
        "drown_prop3" => d_prop3(k),
        "drown_ruin" => d_ruin(k),
        "drown_rock" => d_rock(k),
        "drown_bridge" => d_bridge(k),
        "drown_throne" => d_throne(k),
        "ash_house" => a_house(k),
        "ash_big" => a_big(k),
        "ash_lamp" => a_lamp(k),
        "ash_ship" => a_ship(k),
        "ash_boat" => a_boat(k),
        "ash_prop1" => a_prop1(k),
        "ash_prop2" => a_prop2(k),
        "ash_prop3" => a_prop3(k),
        "ash_ruin" => a_ruin(k),
        "ash_rock" => a_rock(k),
        "ash_tower" => a_tower(k),
        "ash_bones" => a_bones(k),
        _ => return false,
    }
    true
}

// ---------- спільне ----------
/// Обшитий дошками корпус уздовж Z: ніс до +Z; борт на висоті 0, кіль на -d. `open`: чи видно нутро.
fn hull(k: &mut Kit, l: f32, w: f32, d: f32, n: usize, rows: usize, m: S, rim: S) -> Vec<Vec<V>> {
    let sec = |t: f32| -> Vec<V> {
        let z = (t - 0.5) * l;
        let u = 2.0 * t - 1.0;
        let q = if u > 0.0 { (1.0 - u.powf(2.3)).max(0.0).sqrt() } else { (1.0 - 0.45 * (-u).powf(2.5)).max(0.0) }.max(0.02);
        let sheer = u * u * d * 0.42;
        (0..=rows).map(|i| {
            let a = PI * i as f32 / rows as f32;
            let y = -a.sin().powf(0.72) * d * (0.45 + 0.55 * q.sqrt());
            v(-a.cos().signum() * a.cos().abs().powf(0.8) * w * 0.5 * q, y + sheer * (1.0 - 0.6 * a.sin()), z + if u > 0.0 { u * u * (1.0 - a.sin()) * d * 0.35 } else { 0.0 })
        }).collect()
    };
    let s_: Vec<Vec<V>> = (0..=n).map(|i| sec(i as f32 / n as f32)).collect();
    let row: Vec<S> = (0..rows).map(|_| k.hue(m)).collect();
    for i in 0..n {
        for j in 0..rows {
            let c = k.hue(S { var: m.var * 0.4, ..row[j] });
            let (a, b) = (&s_[i], &s_[i + 1]);
            // дошки внапуск
            let o = |p: V, e: f32| p + v((p.x).signum() * e, -e * 0.4, 0.0);
            let e = 0.02 * d;
            let (lo, hi) = if j < rows / 2 { (j + 1, j) } else { (j, j + 1) };
            let q = [o(a[lo], e), o(b[lo], e), o(b[hi], 0.0), o(a[hi], 0.0)];
            if j < rows / 2 { k.sheet(q[0], q[1], q[2], q[3], c) } else { k.sheet(q[1], q[0], q[3], q[2], c) }
        }
    }
    // транець
    for i in 0..rows / 2 {
        let e = &s_[0];
        k.sheet(e[i + 1], e[rows - i - 1], e[rows - i], e[i], m.tone(0.8));
    }
    for j in [0, rows] {
        let p: Vec<(V, f32)> = s_.iter().map(|e| (e[j], d * 0.045)).collect();
        k.tube2(&p, 4, 1.0, false, rim);
    }
    let p: Vec<(V, f32)> = s_.iter().map(|e| (e[rows / 2] - UP * (d * 0.02), d * 0.06)).collect();
    k.tube2(&p, 4, 1.0, false, rim);
    s_
}
/// Поле-щогла з вітрилом.
fn mast(k: &mut Kit, p: V, h: f32, w: f32, m: S, sail: S, torn: u8) {
    k.tube(&[(p, h * 0.022), (p + UP * h, h * 0.011)], 8, m);
    for (y, q, hh) in [(0.9f32, 0.72f32, 0.34f32), (0.52, 1.0, 0.36)] {
        let c = p + UP * (h * y);
        k.rod(c + v(-w * 0.5 * q, 0.0, h * 0.025), c + v(w * 0.5 * q, 0.0, h * 0.025), h * 0.01, 6, m);
        // надуте вітрило
        let (nx, ny) = (8usize, 5usize);
        let rag: Vec<f32> = (0..=nx).map(|_| if torn > 0 { k.d.r(0.35, 1.0) } else { 1.0 }).collect();
        let f = |i: usize, j: usize| {
            let (u, t) = (i as f32 / nx as f32, j as f32 / ny as f32);
            let b = (u * PI).sin() * (t * PI * 0.8).sin();
            c + v(lerp(-0.46, 0.46, u) * w * q * (1.0 + 0.08 * t), -h * hh * t * rag[i], h * 0.03 + b * w * 0.16)
        };
        let c0 = k.hue(sail);
        for i in 0..nx {
            for j in 0..ny {
                k.sheet(f(i, j + 1), f(i + 1, j + 1), f(i + 1, j), f(i, j), c0.tone(if i % 2 == 0 { 1.0 } else { 0.95 }));
            }
        }
    }
}
/// Бочка на висоті y.
fn barrel(k: &mut Kit, x: f32, y: f32, z: f32, q: f32, m: S) {
    k.lathe(v(x, y, z), &[(0.3 * q, 0.0), (0.37 * q, 0.28 * q), (0.38 * q, 0.45 * q), (0.37 * q, 0.62 * q), (0.3 * q, 0.9 * q), (0.26 * q, 0.88 * q)], 11, m);
    for h in [0.14, 0.72] {
        k.torus2_at(v(x, y + h * q, z), 0.35 * q, 0.022 * q, 11, IRON);
    }
}
impl Kit {
    fn torus2_at(&mut self, c: V, big: f32, r: f32, n: usize, m: S) {
        self.on(at(c.x, c.y, c.z), |k| k.torus2(big, 0.0, r, n, m));
    }
}
/// Рибальська сітка: ромби з мотузок між двома верхніми точками.
fn net(k: &mut Kit, a: V, b: V, h: f32, n: usize) {
    let rows = (h / (b - a).len() * n as f32).round().max(2.0) as usize;
    let nn = (b - a).cross(UP).unit();
    let p = |i: f32, j: f32| {
        let t = i / n as f32;
        let u = j / rows as f32;
        a.mix(b, t) - UP * (h * u + (t * PI).sin() * h * 0.16) + nn * ((t * 7.0 + u * 3.0).sin() * 0.07 * u)
    };
    for i in 0..n {
        for j in 0..rows {
            let (c, d, e, f) = (p(i as f32, j as f32), p(i as f32 + 1.0, j as f32 + 1.0), p(i as f32 + 1.0, j as f32), p(i as f32, j as f32 + 1.0));
            for (x, y) in [(c, d), (e, f)] {
                let w = (y - x).cross(nn).unit() * 0.012;
                k.sheet(x - w, y - w, y + w, x + w, NET);
            }
        }
    }
    let r: Vec<(V, f32)> = (0..=n).map(|i| (p(i as f32, 0.0), 0.025)).collect();
    k.tube2(&r, 4, 1.0, true, ROPE);
    for i in (0..=n).step_by(2) {
        let q = p(i as f32, rows as f32);
        k.lathe(q - UP * 0.07, &[(0.0, 0.0), (0.06, 0.05), (0.06, 0.1), (0.0, 0.14)], 6, s(WOOD, 0.75, 0.42, 0.25));
    }
}
/// Рибина, що сушиться хвостом догори.
fn fish(k: &mut Kit, p: V, l: f32) {
    k.tube2(&[(p, l * 0.02), (p - UP * (l * 0.2), l * 0.05), (p - UP * (l * 0.55), l * 0.12), (p - UP * (l * 0.85), l * 0.08), (p - UP * l, l * 0.015)], 6, 0.4, true, s(METAL, 0.6, 0.62, 0.6).var(0.12));
    k.sheet(p + v(-l * 0.1, l * 0.12, 0.0), p - UP * (l * 0.06), p + v(l * 0.1, l * 0.12, 0.0), p + UP * (l * 0.05), s(CLOTH, 0.5, 0.52, 0.5));
}
/// Хатина: зруб із вертикальних дощок або мазанка, дах.
fn hut(k: &mut Kit, w: f32, d: f32, h: f32, roof: f32, wall: S, frame: S, tile: S, sag: f32) {
    k.bx(v(0.0, h * 0.5, 0.0), v(w, h, d), 0.0, wall);
    for sd in 0..4 {
        let (l, o) = if sd % 2 == 0 { (w, d * 0.5) } else { (d, w * 0.5) };
        k.on(ID.ry(90.0 * sd as f32).go(0.0, 0.0, o), |k| {
            for x in [-l * 0.5, l * 0.5] {
                k.beam(v(x, -0.1, 0.0), v(x, h, 0.0), 0.2, 0.2, 0.02, frame);
            }
            k.bx(v(0.0, h - 0.08, 0.03), v(l, 0.18, 0.12), 0.02, frame);
            if wall.k == WOOD {
                let n = (l / 0.3).round() as usize;
                for i in 0..n {
                    let x = -l * 0.5 + l * (i as f32 + 0.5) / n as f32;
                    k.bx(v(x, h * 0.5, 0.03), v(l / n as f32 - 0.02, h, 0.05 + k.d.r(0.0, 0.03)), 0.0, wall);
                }
            }
        });
    }
    // щипці
    k.both(|k, _| {
        let c = k.hue(wall).tone(0.96);
        let e = w * 0.5 - 0.01;
        k.quad(v(e, h - 0.02, d * 0.5), v(e, h - 0.02, -d * 0.5), v(e, h + roof - 0.02, -0.01), v(e, h + roof - 0.02, 0.01), c);
    });
    k.on(at(0.0, h, 0.0), |k| gable(k, w, d + 0.1, roof, 0.35, 6, tile, sag));
}

// ---------- Соляний Берег ----------
fn s_house(k: &mut Kit) {
    for (x, z) in [(-1.9, 1.5), (1.9, 1.5), (-1.9, -1.5), (1.9, -1.5), (0.0, 1.5), (0.0, -1.5)] {
        k.tube(&[(v(x * 1.05, -0.6, z * 1.05), 0.16), (v(x, 1.0, z), 0.14)], 7, BEAM);
    }
    k.bx(v(0.0, 0.95, 0.35), v(4.9, 0.18, 4.6), 0.03, PLANK);
    let col = [BLUE, PLANK, s(WOOD, 0.72, 0.42, 0.3).old(SALT, 0.35).var(0.1), LIME.kind(WOOD)][k.d.n(4)];
    k.on(at(0.0, 1.02, -0.2), |k| {
        hut(k, 4.0, 3.0, 2.2, 1.7, col, LIME.kind(WOOD), if col.k == WOOD { THATCH } else { REDT }, 0.12);
        k.on(at(-0.8, 0.0, 1.56), |k| door(k, 0.95, 1.8, -1.0, LIME.kind(WOOD), PLANK, IRON));
        k.on(at(0.95, 0.75, 1.58), |k| {
            window(k, 0.8, 0.85, -1.0, LIME.kind(WOOD), WARM.glow(0.3));
            k.both(|k, _| k.bx(v(0.68, 0.42, 0.06), v(0.4, 0.95, 0.05), 0.01, BEAM));
        });
        k.on(at(2.05, 0.8, 0.0).ry(90.0), |k| window(k, 0.7, 0.8, -1.0, LIME.kind(WOOD), WARM.glow(0.3)));
        k.stand(-1.3, 2.2, -0.7, 0.55, 2.1, 0.55, 0.04, STONEW.kind(BRICK));
    });
    for i in 0..4 {
        k.bx(v(-0.8, 0.86 - 0.24 * i as f32, 2.75 + 0.28 * i as f32), v(1.1, 0.08, 0.32), 0.015, PLANK);
    }
    k.rod(v(2.35, 1.0, 2.5), v(2.35, 2.7, 2.5), 0.06, 6, BEAM);
    k.rod(v(0.3, 1.0, 2.5), v(0.3, 2.6, 2.5), 0.06, 6, BEAM);
    net(k, v(0.3, 2.55, 2.5), v(2.35, 2.65, 2.5), 1.2, 8);
    barrel(k, 2.0, 1.04, 1.9, 0.8, PLANK);
    k.light(v(0.0, 2.4, 2.6), FC, 6.0);
    k.solid = Some(2.6);
}
/// Мазанка солевара з кам'яним низом і навісом.
fn s_house2(k: &mut Kit) {
    k.on(at(-2.5, -0.1, 1.85), |k| k.wall(5.0, 1.1, 0.4, 0.46, STONEW, &|x, _| (x - 1.4).abs() < 0.6, &|_| 9.0));
    for (sd, l, o) in [(90.0f32, 3.7f32, 2.5f32), (-90.0, 3.7, 2.5), (180.0, 5.0, 1.85)] {
        k.on(ID.ry(sd).go(-l * 0.5, -0.1, o), |k| k.wall(l, 1.1, 0.4, 0.46, STONEW, &|_, _| false, &|_| 9.0));
    }
    k.on(at(0.0, 0.0, 0.0), |k| hut(k, 4.8, 3.6, 2.8, 2.1, LIME, BEAM, REDT, 0.14));
    k.on(at(-1.1, 0.0, 1.98), |k| door(k, 1.05, 2.0, 0.0, STONEW, BLUE, IRON));
    k.on(at(0.95, 1.2, 1.86), |k| window(k, 0.85, 0.95, 0.0, STONEW, WARM.glow(0.3)));
    k.on(at(-2.46, 1.2, 0.2).ry(-90.0), |k| window(k, 0.7, 0.9, 0.0, STONEW, WARM.glow(0.3)));
    // навіс праворуч із чанами
    for (x, z) in [(4.5, 1.5), (4.5, -1.4)] {
        k.tube(&[(v(x, -0.3, z), 0.1), (v(x, 2.0, z), 0.09)], 6, BEAM);
    }
    k.sheet(v(2.3, 2.6, 1.8), v(4.8, 1.95, 1.8), v(4.8, 1.95, -1.7), v(2.3, 2.6, -1.7), PLANK);
    for i in 0..7 {
        let z = -1.7 + 0.5 * i as f32;
        k.beam(v(2.3, 2.66, z + 0.25), v(4.85, 2.0, z + 0.25), 0.47, 0.05, 0.01, PLANK);
    }
    k.lathe(v(3.6, 0.0, 0.0), &[(0.75, 0.0), (0.8, 0.5), (0.72, 0.5), (0.7, 0.4)], 12, IRON);
    k.lathe(v(3.6, 0.36, 0.0), &[(0.7, 0.0), (0.3, 0.12), (0.0, 0.16)], 11, SALTW);
    k.on(at(3.7, 0.0, 1.5), |k| k.lathe2(O, &[(0.55, 0.0), (0.3, 0.35), (0.0, 0.62)], 9, false, &|_, _| 1.0, SALTW));
    k.stand(1.5, 2.8, -0.7, 0.65, 2.4, 0.65, 0.04, STONEW.kind(BRICK));
    k.light(v(-0.2, 1.8, 2.9), FC, 6.0);
    k.solid = Some(3.0);
}
/// Маяк Соляного Берега: біла вежа з червоними поясами на скелі, прибудова, чаша світла.
fn s_big(k: &mut Kit) {
    for (x, z, w, h, d) in [(0.0f32, 0.0f32, 13.0f32, 4.4f32, 12.0f32), (-5.2, 2.6, 6.0, 3.4, 5.0), (5.0, 3.4, 5.6, 2.6, 5.0), (4.6, -4.0, 6.4, 3.8, 5.6), (-3.8, -4.6, 6.0, 3.2, 5.0)] {
        k.rock2(v(x, h * 0.1, z), v(w, h, d), 3, 18, 0.1, COAST);
    }
    k.on(at(0.0, 1.9, -0.4), |k| {
        k.lathe(O, &[(3.9, -1.0), (3.9, 0.3), (3.6, 0.4)], 20, STONEW);
        let r = |t: f32| 2.9 - 1.15 * t.powf(0.8);
        let h = 14.0;
        for i in 0..7 {
            let (a, b) = (i as f32 / 7.0, (i + 1) as f32 / 7.0);
            k.lathe(v(0.0, 0.3, 0.0), &[(r(a), h * a), (r(b), h * b)], 24, if i % 2 == 0 { LIME.old(SALT, 0.0).old(RUST, 0.12) } else { s(STONE, 0.68, 0.24, 0.18).old(SALT, 0.35).var(0.03) });
            if i > 0 {
                k.torus2(r(a) + 0.01, 0.3 + h * a, 0.07, 24, STONEW);
            }
        }
        for (a, y) in [(0.0f32, 4.4f32), (110.0, 6.6), (220.0, 8.8), (20.0, 11.0)] {
            let t: f32 = (y - 0.3) / h;
            k.on(ID.ry(a).go(0.0, y, r(t) - 0.03).rx(-4.0), |k| window(k, 0.55, 1.1, 0.0, STONEW, WARM.glow(0.35)));
        }
        k.on(at(0.0, 0.35, 2.85).rx(-4.0), |k| door(k, 1.3, 2.5, 0.0, STONEW, BLUE, IRON));
        // галерея
        k.on(at(0.0, h + 0.3, 0.0), |k| {
            k.lathe(O, &[(1.75, -0.9), (2.0, -0.3), (2.75, -0.05), (2.8, 0.15), (2.6, 0.18)], 24, STONEW);
            k.round(16, 0.0, 0.0, |k, _| k.rod(v(0.0, 0.15, 2.65), v(0.0, 1.15, 2.65), 0.035, 5, IRON));
            for y in [0.65, 1.15] {
                k.torus2(2.65, y, 0.04, 24, IRON);
            }
            // ліхтарня
            k.lathe(O, &[(1.5, 0.15), (1.5, 0.75), (1.6, 0.8)], 12, LIME);
            k.lathe(v(0.0, 0.8, 0.0), &[(0.55, 0.0), (0.85, 0.5), (0.9, 1.1), (0.7, 1.7), (0.4, 1.9)], 12, WARM.glow(0.95));
            k.round(8, 0.0, 0.0, |k, _| k.beam(v(0.0, 0.75, 1.45), v(0.0, 2.95, 1.45), 0.1, 0.1, 0.01, IRON));
            for y in [1.5, 2.2] {
                k.torus2(1.45, y, 0.035, 16, IRON);
            }
            k.lathe(v(0.0, 2.9, 0.0), &[(1.95, 0.0), (1.85, 0.15), (1.2, 0.8), (0.4, 1.3), (0.25, 1.4), (0.3, 1.6), (0.0, 1.9)], 16, s(METAL, 0.62, 0.24, 0.18).old(PATINA, 0.35));
            k.rod(v(0.0, 4.7, 0.0), v(0.0, 6.1, 0.0), 0.04, 5, IRON);
            // флюгер-рибина
            k.on(at(0.0, 5.7, 0.0).ry(30.0), |k| k.slab(&[(0.9, 0.0), (0.4, 0.22), (-0.3, 0.14), (-0.75, 0.32), (-0.6, 0.0), (-0.75, -0.3), (-0.3, -0.12), (0.4, -0.2)], -0.03, 0.03, 0.0, s(METAL, 0.8, 0.6, 0.3).old(PATINA, 0.4)));
            k.light(v(0.0, 1.8, 0.0), [1.0, 0.86, 0.56], 24.0);
        });
        // прибудова сторожа
        k.on(at(-4.0, -0.3, 1.2).ry(24.0), |k| {
            hut(k, 3.8, 3.0, 2.5, 1.7, LIME, BEAM, REDT, 0.08);
            k.on(at(0.0, 0.7, 1.52), |k| window(k, 0.8, 0.95, -1.0, BLUE, WARM.glow(0.4)));
            k.stand(-1.2, 2.5, 0.4, 0.55, 1.8, 0.55, 0.03, STONEW.kind(BRICK));
        });
    });
    // сходи вирубані в скелі
    for i in 0..10 {
        k.bx(v(0.2 + 0.12 * i as f32, 2.0 - 0.21 * i as f32, 3.3 + 0.46 * i as f32), v(1.8, 0.35, 0.6), 0.05, STONEW);
    }
    k.rope(v(1.6, 2.9, 3.4), v(2.7, 1.0, 7.6), 0.25, 0.04, ROPE);
    for (x, y, z) in [(1.6, 2.0, 3.4), (2.7, 0.0, 7.6)] {
        k.tube(&[(v(x, y - 0.4, z), 0.1), (v(x, y + 1.0, z), 0.08)], 6, BEAM);
    }
    k.light(v(0.0, 4.2, 4.4), FC, 8.0);
    k.solid = Some(6.0);
}
fn s_lamp(k: &mut Kit) {
    k.tube(&[(v(0.0, -0.4, 0.0), 0.14), (v(0.05, 2.9, 0.0), 0.1)], 7, BEAM);
    k.torus2_at(v(0.01, 0.9, 0.0), 0.14, 0.04, 9, ROPE);
    k.torus2_at(v(0.01, 1.0, 0.0), 0.14, 0.04, 9, ROPE);
    k.beam(v(-0.1, 2.7, 0.0), v(0.75, 2.8, 0.0), 0.09, 0.09, 0.01, BEAM);
    k.beam(v(0.05, 2.2, 0.0), v(0.5, 2.75, 0.0), 0.07, 0.06, 0.0, BEAM);
    k.on(at(0.65, 2.75, 0.0), |k| {
        k.rod(O, v(0.0, -0.18, 0.0), 0.012, 4, IRON);
        k.lathe(v(0.0, -0.3, 0.0), &[(0.15, 0.0), (0.13, 0.05), (0.03, 0.14)], 8, IRON);
        k.lathe(v(0.0, -0.56, 0.0), &[(0.09, 0.0), (0.12, 0.13), (0.09, 0.26)], 8, WARM.glow(0.7));
        k.lathe(v(0.0, -0.62, 0.0), &[(0.12, 0.0), (0.14, 0.03), (0.1, 0.08)], 8, IRON);
        k.round(4, 0.0, 0.0, |k, _| k.rod(v(0.0, -0.55, 0.13), v(0.0, -0.28, 0.13), 0.01, 3, IRON));
    });
    k.light(v(0.65, 2.2, 0.0), FC, 7.0);
    k.solid = Some(0.3);
}
/// Рибальський човен, витягнутий на берег.
fn s_boat(k: &mut Kit) {
    let col = [BLUE, s(WOOD, 0.66, 0.3, 0.22).old(SALT, 0.3).var(0.08), PLANK][k.d.n(3)];
    k.on(at(0.0, 0.92, 0.0).rz(12.0), |k| {
        hull(k, 4.8, 1.7, 0.85, 9, 8, col, BEAM);
        for z in [-1.2, 0.2, 1.3] {
            k.bx(v(0.0, -0.22, z), v(1.42 - 0.18 * (z.abs() - 0.2), 0.06, 0.3), 0.01, PLANK);
        }
        for i in 0..7 {
            k.bx(v(0.0, -0.66, -1.8 + 0.55 * i as f32), v(0.7, 0.04, 0.4), 0.0, PLANK.tone(0.8));
        }
        k.both(|k, _| {
            k.rod(v(0.5, -0.05, -1.9), v(0.28, 0.02, 1.7), 0.035, 5, PLANK);
            k.slab_flat(v(0.54, -0.04, -2.3), 0.16, 0.7, PLANK);
        });
        k.crumple(v(0.1, -0.5, 1.75), 0.4, NET);
    });
    k.both(|k, _| k.bx(v(0.75, 0.1, 0.5), v(0.3, 0.35, 0.25), 0.04, COAST));
    k.solid = Some(1.5);
}
impl Kit {
    /// Плаский брусок на місці (лопать весла).
    fn slab_flat(&mut self, c: V, w: f32, l: f32, m: S) {
        self.bx(c, v(w, 0.035, l), 0.01, m);
    }
    /// Зім'ята купа сітки чи полотна.
    fn crumple(&mut self, c: V, r: f32, m: S) {
        let s0 = c.x * 7.0 + r * 13.0;
        self.lathe2(c, &[(r * 1.1, 0.0), (r, r * 0.25), (r * 0.6, r * 0.5), (0.0, r * 0.6)], 11, false, &|a, t| 0.7 + 0.6 * noise(v((a * TAU).cos() * 2.5 + s0, (a * TAU).sin() * 2.5, t * 3.0)), m);
    }
}
/// Двощогловий корабель на воді (ватерлінія в нулі), 18 м.
fn s_ship(k: &mut Kit) {
    ship(k, PLANK, BEAM, SAIL, 0);
    k.solid = Some(6.0);
}
fn ship(k: &mut Kit, m: S, rim: S, sail: S, torn: u8) {
    k.on(at(0.0, 2.3, 0.0), |k| {
        let sc = hull(k, 17.0, 5.0, 3.5, 14, 10, m, rim);
        // палуба, бак і ют
        for i in 0..13 {
            let (a, b) = (&sc[i], &sc[i + 1]);
            let q = |p: V, dy: f32| v(p.x * 0.97, p.y + dy, p.z);
            let dy = if i < 4 { 0.55 } else if i > 10 { 0.1 } else { -0.7 };
            let c = k.hue(m).tone(1.05);
            k.sheet(q(a[0], dy), q(a[10], dy), q(b[10], dy), q(b[0], dy), c);
            if i == 4 || i == 11 {
                let o = if i == 4 { 0.55 } else { 0.1 };
                let p = &sc[i];
                k.sheet(q(p[0], -0.7), q(p[10], -0.7), q(p[10], o), q(p[0], o), m.tone(0.8));
            }
        }
        k.both(|k, _| {
            // поруччя юта
            for i in 0..5 {
                let p = sc[i][10];
                k.rod(v(p.x * 0.95, p.y, p.z), v(p.x * 0.95, p.y + 1.45, p.z), 0.05, 5, rim);
            }
            let r: Vec<(V, f32)> = (0..5).map(|i| (sc[i][10] * 1.0 + v(-sc[i][10].x * 0.05, 1.45, 0.0), 0.06)).collect();
            k.tube(&r, 5, rim);
            for i in 0..5 {
                let z = -3.2 + 1.7 * i as f32;
                k.on(at(2.42 - 0.02 * (z * z).abs() * 0.35, -0.72, z).ry(90.0), |k| k.strip(&[(0.3, -0.3), (0.3, 0.3), (-0.3, 0.3), (-0.3, -0.3)], &[(0.2, -0.2), (0.2, 0.2), (-0.2, 0.2), (-0.2, -0.2)], -0.1, 0.1, true, rim));
            }
        });
        // корма: вікна каюти
        k.on(ID.ry(180.0).go(0.0, 0.2, 8.45), |k| for x in [-0.95f32, 0.0, 0.95] {
            k.on(at(x, 0.0, 0.0), |k| window(k, 0.55, 0.8, 0.0, rim, if torn > 0 { EMB.kind(GLOW).glow(0.3) } else { WARM.glow(0.45) }));
        });
        mast(k, v(0.0, -1.0, -1.6), 13.0, 7.0, rim, sail, torn);
        mast(k, v(0.0, -1.0, 4.0), 10.6, 5.6, rim, sail, torn);
        k.tube(&[(v(0.0, 1.6, 7.6), 0.18), (v(0.0, 3.4, 12.0), 0.07)], 7, rim);
        if torn == 0 {
            k.sheet(v(0.0, 3.1, 11.4), v(0.0, 1.8, 8.4), v(0.0, 8.4, 4.4), v(0.0, 8.5, 4.3), sail);
        }
        k.both(|k, _| {
            for (z, h) in [(-1.6f32, 11.4f32), (4.0, 9.2)] {
                for o in [-0.9, 0.0, 0.9] {
                    k.rope(v(0.05, h, z), v(2.3 - (z * 0.03).abs(), 0.15, z + o), 0.02, 0.03, ROPE);
                }
            }
        });
        k.rope(v(0.0, 11.9, -1.6), v(0.0, 9.4, 4.0), 0.4, 0.03, ROPE);
        k.rope(v(0.0, 9.4, 4.0), v(0.0, 3.3, 11.8), 0.4, 0.03, ROPE);
        k.rope(v(0.0, 11.9, -1.6), v(0.0, 2.6, -8.2), 0.4, 0.03, ROPE);
        k.drape(v(0.0, 13.0, -1.6), v(1.6, 12.7, -1.9), 0.7, 1, 0.1, s(CLOTH, 0.62, 0.2, 0.16));
        // стерно й кормовий ліхтар
        k.on(at(0.0, 1.9, -5.6), |k| {
            k.torus(v(0.0, 0.9, 0.0), 0.5, 0.05, 12, 5, rim);
            for i in 0..4 {
                k.on(at(0.0, 0.9, 0.0).rz(45.0 * i as f32), |k| k.rod(v(-0.68, 0.0, 0.0), v(0.68, 0.0, 0.0), 0.03, 4, rim));
            }
            k.stand(0.0, 0.0, -0.15, 0.3, 0.9, 0.2, 0.02, rim);
        });
        k.lathe(v(0.0, 3.4, -8.4), &[(0.12, 0.0), (0.24, 0.1), (0.22, 0.5), (0.05, 0.75)], 6, if torn > 0 { EMB.kind(GLOW).glow(0.6) } else { WARM.glow(0.7) });
        k.light(v(0.0, 3.8, -8.6), if torn > 0 { AC } else { FC }, 8.0);
        for (x, z) in [(1.2f32, 1.2f32), (-1.3, 1.8), (1.3, 0.4)] {
            barrel(k, x, -0.75, z, 0.9, m);
        }
    });
}
/// Причал на палях: 10 м уздовж Z, помост на висоті 0,9.
fn s_pier(k: &mut Kit) {
    for i in 0..20 {
        k.on(at(k.d.j(0.06), 0.9 + k.d.j(0.015), -4.75 + 0.5 * i as f32).ry(k.d.j(1.6)), |k| k.bx(O, v(2.6 + k.d.j(0.12), 0.09, 0.46), 0.015, PLANK));
    }
    k.both(|k, _| {
        k.bx(v(1.0, 0.76, 0.0), v(0.18, 0.2, 10.0), 0.02, BEAM);
        for i in 0..4 {
            let z = -4.5 + 3.0 * i as f32;
            k.tube(&[(v(1.25 + k.d.j(0.06), -2.6, z), 0.17), (v(1.2, 1.6 + k.d.j(0.15), z), 0.14)], 7, BEAM);
            k.torus2_at(v(1.2, 1.25, z), 0.17, 0.045, 9, ROPE);
        }
        for i in 0..3 {
            let z = -4.5 + 3.0 * i as f32;
            k.rope(v(1.2, 1.42, z), v(1.2, 1.42, z + 3.0), 0.22, 0.035, ROPE);
        }
    });
    k.on(at(-0.8, 0.95, 3.9), |k| s_crate(k, 0.7));
    barrel(k, 0.75, 0.95, 4.2, 0.85, PLANK);
    k.solid = Some(0.0);
}
fn s_crate(k: &mut Kit, w: f32) {
    k.bx(v(0.0, w * 0.45, 0.0), v(w * 0.92, w * 0.86, w * 0.92), 0.0, PLANK.tone(0.6));
    for sd in 0..4 {
        k.on(ID.ry(90.0 * sd as f32), |k| {
            for i in 0..3 {
                k.bx(v(0.0, w * (0.16 + 0.29 * i as f32), w * 0.47), v(w, w * 0.25, w * 0.06), 0.01, PLANK);
            }
            k.bx(v(w * 0.48, w * 0.45, w * 0.48), v(w * 0.1, w * 0.94, w * 0.1), 0.01, BEAM);
        });
    }
}
fn s_fence(k: &mut Kit) {
    for x in [-1.5f32, 0.0, 1.5] {
        k.tube(&[(v(x, -0.3, 0.0), 0.09), (v(x + k.d.j(0.08), 1.25, 0.0), 0.07)], 6, BEAM);
    }
    k.rod(v(-1.6, 1.1, 0.0), v(1.6, 1.14, 0.0), 0.05, 5, PLANK);
    net(k, v(-1.5, 1.08, 0.08), v(1.5, 1.1, 0.08), 0.85, 11);
    k.solid = Some(0.0);
}
fn s_well(k: &mut Kit) {
    k.round(10, 0.0, 0.0, |k, _| for r in 0..2 {
        k.on(ID.ry(18.0 * r as f32).go(0.0, -0.1 + 0.42 * r as f32, 0.95), |k| k.stand(0.0, 0.0, 0.0, 0.6, 0.42, 0.34, 0.05, STONEW));
    });
    let p: Vec<V> = (0..12).map(|i| v((TAU * i as f32 / 12.0).sin() * 0.82, 0.45, (TAU * i as f32 / 12.0).cos() * 0.82)).collect();
    k.poly(&p, s(WATER, 0.14, 0.32, 0.36));
    k.both(|k, _| k.beam(v(1.05, -0.2, 0.0), v(1.0, 2.2, 0.0), 0.16, 0.16, 0.02, BEAM));
    k.rod(v(-1.15, 1.7, 0.0), v(1.3, 1.7, 0.0), 0.08, 7, PLANK);
    k.rod(v(1.3, 1.7, 0.0), v(1.3, 1.35, 0.0), 0.03, 4, IRON);
    k.rope(v(0.0, 1.65, 0.08), v(0.0, 1.05, 0.08), 0.0, 0.025, ROPE);
    k.lathe(v(0.0, 0.78, 0.08), &[(0.13, 0.0), (0.18, 0.28), (0.15, 0.28)], 9, PLANK);
    k.on(at(0.0, 2.15, 0.0), |k| gable(k, 2.2, 1.6, 0.8, 0.12, 4, THATCH, 0.06));
    k.solid = Some(1.2);
}
/// Сушарка з рибою.
fn s_prop1(k: &mut Kit) {
    k.both(|k, _| {
        k.tube(&[(v(1.2, -0.2, 0.45), 0.06), (v(1.15, 1.9, 0.0), 0.045)], 5, BEAM);
        k.tube(&[(v(1.2, -0.2, -0.45), 0.06), (v(1.15, 1.9, 0.0), 0.045)], 5, BEAM);
    });
    k.rod(v(-1.4, 1.8, 0.0), v(1.4, 1.82, 0.0), 0.045, 5, PLANK);
    k.rod(v(-1.3, 1.15, 0.2), v(1.3, 1.15, 0.2), 0.035, 5, PLANK);
    for i in 0..8 {
        fish(k, v(-1.05 + 0.3 * i as f32, 1.68, 0.03), k.d.r(0.4, 0.55));
    }
    k.solid = Some(1.1);
}
/// Ящики, бочка, бухта линви, якір.
fn s_prop2(k: &mut Kit) {
    k.on(ID.ry(14.0), |k| s_crate(k, 0.8));
    k.on(at(0.1, 0.73, -0.05).ry(-20.0), |k| s_crate(k, 0.55));
    barrel(k, 0.95, 0.0, -0.1, 1.0, PLANK);
    for i in 0..3 {
        k.torus2_at(v(0.75, 0.06 + 0.1 * i as f32, 0.75), 0.3 - 0.02 * i as f32, 0.055, 12, ROPE);
    }
    k.on(at(-0.75, 0.62, 0.35).ry(-35.0).rx(-24.0), |k| {
        k.rod(v(0.0, -0.55, 0.0), v(0.0, 0.6, 0.0), 0.05, 6, IRON);
        k.torus(v(0.0, 0.72, 0.0), 0.12, 0.03, 9, 4, IRON);
        k.rod(v(-0.32, 0.45, 0.0), v(0.32, 0.45, 0.0), 0.035, 5, IRON);
        k.bend(&[(v(-0.5, -0.12, 0.0), 0.02), (v(-0.34, -0.45, 0.0), 0.05), (v(0.0, -0.58, 0.0), 0.06), (v(0.34, -0.45, 0.0), 0.05), (v(0.5, -0.12, 0.0), 0.02)], 3, 6, IRON);
        k.both(|k, _| k.slab(&[(0.38, -0.2), (0.62, -0.16), (0.5, 0.06)], -0.03, 0.03, 0.0, IRON));
    });
    k.solid = Some(1.0);
}
/// Лійка солі, лопата й тачка.
fn s_prop3(k: &mut Kit) {
    k.lathe2(O, &[(0.85, -0.05), (0.6, 0.35), (0.25, 0.75), (0.0, 0.92)], 11, false, &|a, t| 0.9 + 0.2 * noise(v(a * 8.0, t * 3.0, 0.0)), SALTW);
    k.on(at(0.35, 0.45, 0.35).rx(-24.0).rz(-14.0), |k| {
        k.rod(O, UP * 1.35, 0.03, 5, PLANK);
        k.bx(v(0.0, -0.15, 0.0), v(0.28, 0.38, 0.03), 0.01, IRON);
    });
    k.on(at(1.35, 0.0, 0.1).ry(70.0), |k| {
        k.taper(v(0.0, 0.35, 0.0), (0.45, 0.65), (0.75, 1.0), 0.35, 0.02, PLANK);
        k.lathe2(v(0.0, 0.62, 0.0), &[(0.42, 0.0), (0.22, 0.2), (0.0, 0.3)], 8, false, &|_, _| 1.0, SALTW);
        k.on(at(0.0, 0.24, 0.65).ry(90.0), |k| k.gear(0.2, 9, 0.07, 3, PLANK));
        k.both(|k, _| k.rod(v(0.28, 0.4, 0.5), v(0.32, 0.55, -1.1), 0.035, 5, BEAM));
        k.both(|k, _| k.rod(v(0.25, 0.4, -0.35), v(0.28, 0.0, -0.4), 0.035, 5, BEAM));
    });
    k.solid = Some(0.9);
}
fn s_ruin(k: &mut Kit) {
    // розбитий корпус: ребра без обшивки
    k.on(at(0.0, 1.5, 0.0).rz(16.0).rx(-3.0), |k| {
        for i in 0..9 {
            let z = -3.8 + 0.95 * i as f32;
            let q = (1.0 - (z / 5.2).powi(2)).max(0.1).sqrt();
            for sd in [1.0f32, -1.0] {
                let h = k.d.r(0.35, 1.1) * if sd > 0.0 { 1.0 } else { 0.55 };
                k.bend(&[(v(0.0, -1.6, z), 0.13), (v(1.1 * q * sd, -1.3, z), 0.12), (v(1.8 * q * sd, -0.3, z), 0.1), (v(1.95 * q * sd, h, z), 0.07)], 3, 5, BEAM);
            }
        }
        k.tube(&[(v(0.0, -1.65, -4.6), 0.2), (v(0.0, -1.7, 0.0), 0.22), (v(0.0, -1.5, 4.0), 0.2), (v(0.0, 0.8, 5.4), 0.16)], 6, BEAM);
        for (j, a) in [(0usize, 0.9f32), (1, 0.55), (2, 0.2)] {
            let x = [1.35, 1.75, 1.92][j];
            let y = [-1.1, -0.45, 0.1][j];
            k.beam(v(x * 0.75, y, -3.6 + a), v(x * 0.95, y, 1.8 - a), 0.4, 0.06, 0.01, PLANK);
        }
    });
    k.tube(&[(v(1.6, 0.0, -1.0), 0.16), (v(3.6, 1.0, 2.8), 0.1)], 7, BEAM);
    k.crumple(v(-1.8, 0.0, 1.4), 0.7, NET);
    rubble(k, 1.6, 3.6, 6, 0.6, COAST);
    k.solid = Some(2.6);
}
/// Берегова скеля: шари, сіль, чайні гнізда.
fn s_rock(k: &mut Kit) {
    for (x, z, w, h, d) in [(0.0f32, -0.3f32, 5.2f32, 8.6f32, 4.4f32), (-3.0, 0.3, 4.0, 5.8, 3.6), (3.0, 0.2, 4.2, 6.8, 3.8), (0.9, 2.0, 3.0, 2.6, 2.4)] {
        let q = k.d.r(0.88, 1.12);
        k.rock2(v(x + k.d.j(0.3), h * 0.28 * q, z), v(w, h * q, d) * 1.05, 2, 18, 0.45, COAST);
    }
    k.gems(v(-2.2, 0.0, 2.6), 0.7, 1.1, 5, SALTW.kind(GLASS));
    k.gems(v(2.6, 0.0, 2.6), 0.6, 0.8, 4, SALTW.kind(GLASS));
    k.solid = Some(3.6);
}
/// Соляні піраміди на випарному майданчику.
fn s_heap(k: &mut Kit) {
    k.bx(v(0.0, -0.05, 0.0), v(7.0, 0.3, 5.0), 0.05, STONEW);
    k.bx(v(0.0, 0.08, 0.0), v(6.4, 0.08, 4.4), 0.0, s(WATER, 0.78, 0.82, 0.84));
    for (x, z, h) in [(-1.9f32, 0.3f32, 1.8f32), (0.4, -0.4, 2.3), (2.1, 0.7, 1.4)] {
        k.lathe2(v(x, 0.05, z), &[(h * 0.75, 0.0), (h * 0.5, h * 0.4), (h * 0.18, h * 0.85), (0.0, h)], 12, false, &|a, t| 0.92 + 0.16 * noise(v(a * 8.0 + x, t * 4.0, 0.0)), SALTW);
    }
    k.on(at(-0.7, 0.1, 1.6), |k| k.on(ID.rz(-60.0), |k| k.rod(O, UP * 1.6, 0.03, 5, PLANK)));
    k.solid = Some(2.8);
}

// ---------- Затоплена Столиця ----------
/// Водорості, що звисають.
fn weeds(k: &mut Kit, a: V, b: V, l: f32, n: usize) {
    for i in 0..n {
        let mut p = a.mix(b, (i as f32 + k.d.f()) / n as f32);
        // чіпляються лише за камінь, а не за порожнечу
        match k.front(p.x, p.y) {
            Some(z) if (z - p.z).abs() < 0.9 => p.z = z + 0.04,
            _ if n > 3 => continue,
            _ => {}
        }
        let q = l * k.d.r(0.4, 1.0);
        let m = k.hue(WEED);
        let w = 0.06 + 0.05 * k.d.f();
        let d = v(k.d.j(0.2), 0.0, k.d.j(0.1));
        let mid = p - UP * (q * 0.5) + d;
        k.sheet(mid - v(w, 0.0, 0.0), mid + v(w, 0.0, 0.0), p + v(w, 0.0, 0.0), p - v(w, 0.0, 0.0), m);
        k.sheet(p - UP * q, p - UP * q + v(0.02, 0.0, 0.0), mid + v(w, 0.0, 0.0), mid - v(w, 0.0, 0.0), m.tone(0.85));
    }
}
fn coral(k: &mut Kit, c: V, h: f32, m: S) {
    for i in 0..5 {
        let a = i as f32 * 1.35;
        let d = v(a.cos() * 0.5, 1.0, a.sin() * 0.5);
        let e = c + d * (h * k.d.r(0.6, 1.0));
        let mid = c.mix(e, 0.5) + v(k.d.j(0.1), 0.0, k.d.j(0.1)) * h;
        k.tube(&[(c, h * 0.09), (mid, h * 0.07), (e, h * 0.045)], 5, m);
        let f = mid + v(a.sin() * 0.3, 0.35, -a.cos() * 0.3) * h;
        k.tube(&[(mid, h * 0.055), (f, h * 0.035)], 5, m);
    }
}
fn shells(k: &mut Kit, c: V, r: f32, n: usize) {
    for i in 0..n {
        let a = i as f32 * 2.4;
        let q = r * ((i as f32 + 0.5) / n as f32).sqrt();
        let z = k.d.r(0.05, 0.1);
        k.lathe(c + v(a.cos() * q, 0.0, a.sin() * q), &[(z, 0.0), (z * 0.7, z * 0.7), (0.0, z)], 6, s(BONE, 0.82, 0.78, 0.7).var(0.15));
    }
}
/// Міський дім у воді по другий поверх: стоїть на -2,5 м, фасад із аркадами.
fn d_house(k: &mut Kit) {
    k.on(ID.rz(k.d.j(2.0)).rx(k.d.j(1.5)), |k| {
        k.bx(v(0.0, 1.2, 0.0), v(5.4, 6.6, 4.4), 0.0, WETD.tone(0.8));
        for (sd, l, o) in [(0.0f32, 5.8f32, 2.3f32), (180.0, 5.8, 2.3), (90.0, 4.8, 2.8), (-90.0, 4.8, 2.8)] {
            k.on(ID.ry(sd).go(-l * 0.5, -0.6, o), |k| k.wall(l, 5.1, 0.45, 0.62, WET, &|x, y| sd == 0.0 && ((x - 1.5).abs() < 0.6 || (x - 4.3).abs() < 0.6) && y > 2.2 && y < 4.1, &|_| 9.0));
        }
        for x in [-1.4f32, 1.4] {
            k.on(at(x, 1.7, 2.42), |k| window(k, 1.15, 1.8, 0.0, MARBLE, DEEP.glow(0.2)));
        }
        for sd in [90.0f32, -90.0] {
            k.on(ID.ry(sd).go(0.0, 1.8, 3.02), |k| window(k, 0.9, 1.6, 0.0, MARBLE, WETD.tone(0.25)));
        }
        k.bx(v(0.0, 4.5, 0.0), v(6.6, 0.35, 5.6), 0.06, MARBLE);
        k.on(at(0.0, 4.65, 0.0), |k| gable(k, 5.8, 5.0, 2.0, 0.45, 6, TILEB, 0.18));
        k.both(|k, _| k.slab_x2(2.9, 4.6, 2.0, 4.8, WET));
        // лінія води: пояс черепашок і водорості
        for sd in 0..2 {
            k.on(ID.ry(180.0 * sd as f32), |k| weeds(k, v(-2.8, 1.1, 2.62), v(2.8, 1.1, 2.62), 1.1, 14));
        }
        k.on(at(0.0, 1.62, 2.75), |k| {
            k.bx(v(0.0, 0.0, 0.1), v(5.2, 0.18, 0.7), 0.04, MARBLE);
            for i in 0..9 {
                k.lathe(v(-2.4 + 0.6 * i as f32, 0.08, 0.35), &[(0.06, 0.0), (0.09, 0.2), (0.05, 0.45), (0.07, 0.55)], 7, MARBLE);
            }
            k.bx(v(0.0, 0.68, 0.35), v(5.2, 0.1, 0.18), 0.02, MARBLE);
        });
        k.stand(1.7, 5.3, -1.0, 0.7, 2.0, 0.7, 0.05, WET);
    });
    k.solid = Some(3.4);
}
impl Kit {
    fn slab_x2(&mut self, x: f32, y: f32, h: f32, d: f32, m: S) {
        let c = self.hue(m);
        self.quad(v(x, y - 0.1, d * 0.5), v(x, y - 0.1, -d * 0.5), v(x, y + h, -0.01), v(x, y + h, 0.01), c);
    }
}
/// Вежка з банею, похилена, з пробоїною.
fn d_house2(k: &mut Kit) {
    k.on(ID.rz(6.0).rx(-2.0), |k| {
        k.lathe(O, &[(2.3, -1.2), (2.2, 0.6), (2.0, 0.7), (1.95, 5.4)], 16, WET);
        for y in [0.6f32, 3.0, 5.3] {
            k.torus2(if y < 1.0 { 2.2 } else { 2.0 }, y, 0.13, 20, MARBLE);
        }
        for (a, y) in [(0.0f32, 1.0f32), (90.0, 3.4), (200.0, 1.2), (290.0, 3.4), (20.0, 3.5)] {
            k.on(ID.ry(a).go(0.0, y, 1.97), |k| window(k, 0.8, 1.5, 0.0, MARBLE, if a < 40.0 { DEEP.glow(0.25) } else { WETD.tone(0.25) }));
        }
        k.on(at(0.0, 5.4, 0.0), |k| {
            k.round(8, 0.0, 0.0, |k, _| k.lathe(v(0.0, 0.1, 1.65), &[(0.2, 0.0), (0.14, 0.15), (0.13, 1.3), (0.22, 1.45)], 8, MARBLE));
            k.lathe(v(0.0, 1.5, 0.0), &[(1.95, 0.0), (2.1, 0.1), (2.1, 0.35), (1.8, 0.4)], 20, MARBLE);
            let p: Vec<(f32, f32)> = (0..=8).map(|i| { let a = PI * 0.5 * i as f32 / 8.0; (1.85 * a.cos().max(0.0), 1.9 + 1.7 * a.sin()) }).collect();
            k.lathe(O, &p, 16, VERD);
            k.lathe(v(0.0, 3.55, 0.0), &[(0.25, 0.0), (0.3, 0.1), (0.1, 0.25), (0.08, 0.8), (0.0, 1.1)], 8, GOLDW);
            k.round(8, 0.0, 22.5, |k, _| k.tube(&p.iter().map(|q| (v(0.0, q.1, q.0 * 1.01), 0.05)).collect::<Vec<_>>(), 4, GOLDW));
        });
        weeds(k, v(-1.6, 3.0, 1.3), v(1.6, 3.0, 1.3), 1.4, 10);
        weeds(k, v(-1.7, 0.7, 1.5), v(1.7, 0.7, 1.5), 0.8, 10);
    });
    rubble(k, 2.0, 3.2, 7, 0.8, WET.kind(ROCK));
    coral(k, v(2.4, 0.0, 1.6), 0.9, CORAL);
    k.solid = Some(2.4);
}
/// Корона затопленого палацу: велетенська баня з пробоїною, колонада по капітелі у воді, статуї королів, із пролому світло.
fn d_big(k: &mut Kit) {
    k.lathe(O, &[(11.4, -0.8), (11.4, 0.1), (10.8, 0.25), (10.8, 0.6), (10.2, 0.7), (10.2, 1.1), (7.0, 1.2)], 36, WETD);
    k.lathe(O, &[(6.6, 1.1), (6.6, 7.2), (6.9, 7.3)], 28, WET);
    k.round(12, 0.0, 15.0, |k, i| {
        k.on(at(0.0, 1.1, 8.7), |k| {
            let broken = i == 7 || i == 10;
            let h = if broken { 2.6 } else { 5.6 };
            k.lathe(O, &[(0.85, 0.0), (0.85, 0.25), (0.65, 0.45)], 12, MARBLE);
            k.lathe2(v(0.0, 0.4, 0.0), &[(0.58, 0.0), (0.52, h - 0.4)], 24, true, &|a, _| 1.0 - 0.09 * (0.5 + 0.5 * (a * TAU * 8.0).cos()).powi(3), MARBLE);
            if !broken {
                k.lathe(v(0.0, h, 0.0), &[(0.55, 0.0), (0.65, 0.1), (0.55, 0.2), (0.95, 0.65)], 12, GOLDW);
            }
            weeds(k, v(-0.5, 2.0, 0.6), v(0.5, 2.0, 0.6), 1.2, 4);
        });
        k.on(ID.ry(15.0).go(0.0, 2.0, 6.55), |k| if i % 3 != 2 { window(k, 1.5, 3.6, 0.0, MARBLE, DEEP.glow(0.24)) });
    });
    k.lathe(O, &[(6.4, 7.2), (9.7, 7.2), (9.7, 7.9), (10.0, 8.05), (10.0, 8.5), (9.3, 8.7), (6.4, 8.7), (6.3, 7.25)], 36, MARBLE);
    k.on(at(0.0, 7.6, 0.0), |k| k.round(14, 0.0, 0.0, |k, _| k.on(at(0.0, 0.0, 9.62), |k| k.runes(O, 2.6, 0.45, 4, GOLDW))));
    // баня з проломом: ребра лишились, частина плит випала
    let (rr, hh, y0) = (6.6f32, 7.4f32, 8.7f32);
    let (na, nh) = (24usize, 8usize);
    let p = |i: usize, j: usize, q: f32| {
        let (a, b) = (TAU * i as f32 / na as f32, PI * 0.5 * j as f32 / nh as f32);
        v(a.sin() * b.cos() * (rr + q), y0 + b.sin() * (hh + q), a.cos() * b.cos() * (rr + q))
    };
    for i in 0..na {
        for j in 0..nh {
            let c = p(i, j, 0.0).mix(p(i + 1, j + 1, 0.0), 0.5);
            let hole = (c - v(2.6, 13.4, 4.2)).len() + noise(c * 1.2) * 1.4 < 3.7;
            if hole {
                continue;
            }
            let o = k.d.r(0.0, 0.05);
            let m = k.hue(if (i / 3) % 2 == 0 { VERD } else { TILEB.kind(METAL) });
            k.quad(p(i, j, o), p(i + 1, j, o), p(i + 1, j + 1, o), p(i, j + 1, o), m);
            k.quad(p(i + 1, j, -0.25), p(i, j, -0.25), p(i, j + 1, -0.25), p(i + 1, j + 1, -0.25), WETD.tone(0.5));
        }
        if i % 3 == 0 {
            let l: Vec<(V, f32)> = (0..=nh).map(|j| (p(i, j, 0.02), 0.17 - 0.012 * j as f32)).collect();
            k.tube(&l, 6, GOLDW);
        }
    }
    k.torus2(rr + 0.1, y0 + 0.05, 0.24, 30, GOLDW);
    // ліхтарня-корона
    k.on(at(0.0, y0 + hh - 0.1, 0.0).rz(4.0), |k| {
        k.lathe(O, &[(1.5, -0.2), (1.6, 0.1), (1.3, 0.3), (1.3, 1.5), (1.7, 1.7), (1.5, 1.9)], 12, MARBLE);
        k.round(8, 0.0, 0.0, |k, i| {
            k.taper(v(0.0, 1.8, 1.45), (0.6, 0.2), (0.12, 0.1), if i % 2 == 0 { 2.0 } else { 1.2 }, 0.04, GOLDW);
            k.lathe(v(0.0, if i % 2 == 0 { 3.8 } else { 3.0 }, 1.45), &[(0.0, 0.0), (0.16, 0.15), (0.0, 0.32)], 7, GOLDW);
        });
    });
    // світло з пролому
    k.lathe(v(0.6, 9.6, 1.0), &[(0.0, -1.0), (0.9, -0.2), (1.1, 0.5), (0.0, 1.6)], 10, DEEP.glow(0.5));
    k.light(v(2.0, 12.0, 4.0), DC, 20.0);
    // парадний вхід і королі
    k.on(at(0.0, 1.1, 6.5), |k| {
        k.strip(&{ let mut p = arch_line(3.4, 3.2, 12, 0.0, 0.6); p.insert(0, (2.3, 0.0)); p.push((-2.3, 0.0)); p }, &{ let mut p = arch_line(3.4, 3.2, 12, 0.0, 0.0); p.insert(0, (1.7, 0.0)); p.push((-1.7, 0.0)); p }, -0.3, 0.7, false, MARBLE);
        let q: Vec<V> = { let mut p = arch_line(3.4, 3.2, 12, 0.0, 0.0); p.insert(0, (1.7, 0.0)); p.push((-1.7, 0.0)); p }.iter().map(|q| v(q.0, q.1, 0.2)).collect();
        k.poly(&q, WETD.tone(0.2));
        k.on(at(0.55, 0.0, 0.5).ry(28.0), |k| k.bx(v(0.7, 1.9, 0.0), v(1.5, 3.8, 0.2), 0.05, VERD));
    });
    for i in 0..5 {
        k.stand(0.0, -0.4, 10.6 + 0.5 * i as f32, 6.4, 1.4 - 0.24 * i as f32, 0.55, 0.05, WET);
    }
    k.both(|k, sd| {
        k.on(at(4.6, 0.9, 11.2).ry(-10.0).rz(if sd > 0.0 { 3.0 } else { -7.0 }), |k| {
            k.stand(0.0, -0.6, 0.0, 2.1, 1.7, 2.1, 0.1, WETD);
            k.on(at(0.0, 1.1, 0.0).s(2.5), |k| king(k, 0.07));
        });
        coral(k, v(7.4, 0.4, 9.6), 1.8, CORAL);
        coral(k, v(9.6, 0.2, 6.6), 1.3, s(BONE, 0.85, 0.7, 0.4).var(0.1));
    });
    rubble(k, 10.4, 12.8, 12, 1.5, WET.kind(ROCK));
    k.on(at(4.6, 0.9, 7.8).ry(40.0).rz(78.0), |k| k.lathe2(O, &[(0.55, 0.0), (0.52, 3.2)], 24, true, &|a, _| 1.0 - 0.09 * (0.5 + 0.5 * (a * TAU * 8.0).cos()).powi(3), MARBLE));
    k.light(v(0.0, 3.0, 9.0), DC, 12.0);
    k.solid = Some(9.6);
}
/// Кам'яний король із мечем: 1,8 м.
fn king(k: &mut Kit, cell: f32) {
    let st = MARBLE.var(0.0).tone(0.95);
    let mut f = Fig::new(st, st.tone(0.93), st.tone(0.84));
    (f.beard, f.cape, f.wide, f.cell, f.hood) = (0.7, true, 1.15, cell, 0);
    f.la = Some((v(0.31, 1.14, 0.12), v(0.04, 1.02, 0.32)));
    f.ra = Some((v(-0.31, 1.14, 0.12), v(-0.04, 1.0, 0.32)));
    f.make(k, &plain);
    k.on(at(0.0, 0.0, 0.33), |k| {
        k.slab(&[(0.0, 0.02), (0.045, 0.12), (0.055, 0.9), (-0.055, 0.9), (-0.045, 0.12)], -0.02, 0.02, 0.008, st.tone(0.8));
        k.bx(v(0.0, 0.92, 0.0), v(0.36, 0.055, 0.06), 0.012, GOLDW);
    });
    k.round(6, 0.0, 0.0, |k, _| k.taper(v(0.0, 1.8, 0.105), (0.07, 0.03), (0.015, 0.015), 0.14, 0.0, GOLDW));
    k.torus2(0.11, 1.8, 0.02, 12, GOLDW);
}
fn d_arch(k: &mut Kit) {
    k.both(|k, _| {
        for i in 0..5 {
            k.stand(2.4 + k.d.j(0.04), -1.0 + 0.95 * i as f32, k.d.j(0.04), 1.5, 0.95, 1.7, 0.08, if i % 2 == 0 { WET } else { WETD });
        }
        k.stand(2.4, 3.75, 0.0, 1.8, 0.35, 2.0, 0.06, MARBLE);
        k.lathe(v(3.5, -0.2, 0.9), &[(0.3, 0.0), (0.24, 0.3), (0.22, 3.6), (0.36, 3.95)], 10, MARBLE);
        weeds(k, v(1.7, 2.2, 0.9), v(3.1, 2.2, 0.9), 1.3, 6);
        k.post(2.5, 0.0, 1.0);
    });
    k.on(at(0.0, 0.0, 0.0), |k| k.arch(3.3, 4.0, 0.7, 1.7, 11, 0.0, 0.06, WET));
    // аттик над склепінням: тримається з правого боку, лівий кут обвалився
    k.on(at(-3.3, 4.1, 0.0), |k| k.wall(6.6, 3.4, 1.3, 0.6, WET, &|x, y| ((x - 3.3).powi(2) + y * y).sqrt() < 2.45, &|x| 3.3 - 1.9 * (1.0 - x / 2.6).max(0.0) + 0.3 * noise(v(x * 2.0, 0.0, 0.0))));
    k.on(at(0.5, 7.5, 0.0), |k| k.bx(v(0.7, 0.05, 0.0), v(5.2, 0.35, 1.8), 0.06, MARBLE));
    k.on(at(0.0, 6.75, 0.72), |k| {
        k.torus(O, 0.55, 0.1, 16, 6, GOLDW);
        for i in 0..5 {
            k.taper(v(-0.4 + 0.2 * i as f32, 0.0, 0.0), (0.16, 0.08), (0.04, 0.04), [0.4, 0.55, 0.75, 0.55, 0.4][i], 0.0, GOLDW);
        }
    });
    weeds(k, v(-1.2, 5.4, 0.95), v(1.3, 5.6, 0.95), 1.0, 8);
    rubble(k, 2.6, 4.0, 5, 0.9, WET.kind(ROCK));
    k.solid = Some(0.0);
}
fn d_statue(k: &mut Kit) {
    k.on(ID.rz(5.0).rx(-3.0), |k| {
        k.stand(0.0, -0.5, 0.0, 2.0, 0.8, 2.0, 0.08, WETD);
        k.taper(v(0.0, 0.3, 0.0), (1.5, 1.5), (1.35, 1.35), 0.9, 0.07, WET);
        k.stand(0.0, 1.2, 0.0, 1.7, 0.22, 1.7, 0.05, MARBLE);
        k.on(at(0.0, 1.4, 0.0).s(1.75), |k| king(k, 0.06));
    });
    weeds(k, v(-0.75, 1.35, 0.9), v(0.75, 1.35, 0.9), 0.8, 6);
    coral(k, v(1.1, 0.0, 0.8), 0.7, CORAL);
    shells(k, v(-0.9, 0.0, 1.0), 0.5, 7);
    k.solid = Some(1.2);
}
fn d_lamp(k: &mut Kit) {
    k.on(ID.rz(k.d.j(5.0)), |k| {
        k.lathe(O, &[(0.36, -0.5), (0.36, 0.1), (0.2, 0.25), (0.1, 0.4), (0.08, 2.4), (0.15, 2.5), (0.08, 2.6)], 9, VERD);
        k.lathe(v(0.0, 2.6, 0.0), &[(0.12, 0.0), (0.24, 0.12), (0.26, 0.42), (0.2, 0.44)], 6, DEEP.glow(0.55));
        k.round(6, 0.0, 0.0, |k, _| k.rod(v(0.0, 2.65, 0.2), v(0.0, 3.05, 0.26), 0.02, 4, GOLDW));
        k.lathe(v(0.0, 3.03, 0.0), &[(0.33, 0.0), (0.26, 0.1), (0.08, 0.26), (0.0, 0.45)], 6, VERD);
        weeds(k, v(-0.1, 1.5, 0.09), v(0.1, 1.5, 0.09), 0.7, 3);
    });
    k.light(v(0.0, 2.8, 0.0), DC, 8.0);
    k.solid = Some(0.4);
}
/// Човен-гондола столиці: високий ніс, ліхтар.
fn d_boat(k: &mut Kit) {
    k.on(at(0.0, 0.45, 0.0), |k| {
        hull(k, 5.4, 1.35, 0.6, 10, 6, s(WOOD, 0.24, 0.27, 0.28).var(0.08), GOLDW);
        for z in [-1.3, 0.1] {
            k.bx(v(0.0, -0.1, z), v(1.1, 0.07, 0.4), 0.01, s(CLOTH, 0.42, 0.2, 0.24));
        }
        k.both_z2(|k| k.bend(&[(v(0.0, 0.2, 2.5), 0.09), (v(0.0, 0.7, 3.0), 0.08), (v(0.0, 1.35, 3.0), 0.06), (v(0.0, 1.55, 2.7), 0.03)], 4, 6, GOLDW));
        k.lathe(v(0.0, 1.05, -2.62), &[(0.06, 0.0), (0.12, 0.08), (0.1, 0.26), (0.0, 0.36)], 6, DEEP.glow(0.55));
        k.rod(v(0.4, 0.15, -1.9), v(0.55, 1.6, 1.0), 0.03, 5, PLANK);
    });
    k.light(v(0.0, 1.7, -2.6), DC, 5.0);
    k.solid = Some(1.6);
}
/// Скриня в черепашках і розсип монет.
fn d_prop1(k: &mut Kit) {
    k.on(ID.rz(7.0).ry(15.0), |k| {
        k.stand(0.0, -0.1, 0.0, 1.15, 0.65, 0.75, 0.05, s(WOOD, 0.36, 0.34, 0.28).old(MOSS, 0.5));
        k.on(at(0.0, 0.55, -0.35).rx(-52.0), |k| k.taper(v(0.0, 0.0, 0.36), (1.15, 0.75), (1.0, 0.45), 0.28, 0.05, s(WOOD, 0.36, 0.34, 0.28).old(MOSS, 0.5)));
        for x in [-0.42, 0.42] {
            k.bx(v(x, 0.24, 0.39), v(0.1, 0.62, 0.04), 0.01, VERD);
        }
        k.lathe(v(0.0, 0.5, 0.02), &[(0.45, 0.0), (0.2, 0.12), (0.0, 0.15)], 8, GOLDW);
    });
    for i in 0..9 {
        let a = 0.4 + i as f32 * 0.25;
        let r = k.d.r(0.6, 1.1);
        k.lathe(v(a.cos() * r, 0.0, a.sin() * r), &[(0.06, 0.0), (0.06, 0.025)], 7, GOLDW);
    }
    shells(k, v(-0.75, 0.0, 0.5), 0.35, 5);
    coral(k, v(-0.75, 0.0, -0.3), 0.6, CORAL);
    k.solid = Some(0.8);
}
/// Повалена капітель і амфори.
fn d_prop2(k: &mut Kit) {
    k.on(at(0.0, 0.42, 0.0).rz(68.0).ry(20.0), |k| {
        k.lathe(O, &[(0.36, -0.6), (0.36, -0.1), (0.42, 0.0), (0.36, 0.1), (0.62, 0.5)], 12, MARBLE);
        k.stand(0.0, 0.5, 0.0, 1.25, 0.16, 1.25, 0.03, MARBLE);
    });
    for (x, z, t, q) in [(1.0f32, 0.4f32, 0.0f32, 1.0f32), (1.35, -0.1, 0.0, 0.8), (0.6, 0.95, 82.0, 0.9)] {
        k.on(at(x, if t > 1.0 { 0.2 } else { 0.0 }, z).ry(30.0).rx(t).s(q), |k| {
            k.lathe(O, &[(0.06, 0.0), (0.2, 0.22), (0.23, 0.45), (0.1, 0.68), (0.08, 0.82), (0.13, 0.88)], 10, s(STONE, 0.66, 0.42, 0.3).old(MOSS, 0.4));
            k.both(|k, _| k.bend(&[(v(0.08, 0.8, 0.0), 0.025), (v(0.24, 0.74, 0.0), 0.025), (v(0.2, 0.55, 0.0), 0.025)], 3, 4, s(STONE, 0.6, 0.38, 0.28)));
        });
    }
    shells(k, v(0.2, 0.0, -0.8), 0.4, 6);
    k.solid = Some(1.0);
}
/// Коралова клумба на плитах.
fn d_prop3(k: &mut Kit) {
    k.on(ID.ry(20.0), |k| k.stand(0.0, -0.1, 0.0, 1.2, 0.25, 0.9, 0.04, WET));
    coral(k, v(0.1, 0.12, 0.0), 1.0, CORAL);
    coral(k, v(-0.45, 0.1, 0.25), 0.65, s(BONE, 0.88, 0.72, 0.42).var(0.1));
    coral(k, v(0.5, 0.0, 0.45), 0.5, s(BONE, 0.55, 0.45, 0.72).var(0.1));
    for i in 0..5 {
        let a = i as f32 * 1.3;
        let p = v(a.cos() * 0.75, 0.0, a.sin() * 0.7);
        weeds(k, p + UP * 0.7, p + UP * 0.7 + v(0.15, 0.0, 0.0), 0.75, 2);
    }
    shells(k, v(0.0, 0.14, 0.3), 0.4, 6);
    k.solid = Some(0.7);
}
fn d_ruin(k: &mut Kit) {
    k.stand(0.0, -0.8, 0.0, 7.0, 1.1, 5.6, 0.08, WETD);
    k.on(at(-3.2, 0.3, -2.2), |k| k.wall(6.4, 4.6, 0.6, 0.66, WET, &|x, y| ((x - 1.8).abs() < 0.65 || (x - 4.6).abs() < 0.65) && y > 1.0 && y < 3.0, &|x| 4.6 - 0.45 * x + 0.9 * noise(v(x * 1.5, 5.0, 0.0))));
    for (x, h) in [(-2.4f32, 3.4f32), (0.0, 1.3), (2.4, 2.4)] {
        k.on(at(x, 0.3, 1.8), |k| {
            k.lathe(O, &[(0.5, 0.0), (0.5, 0.16), (0.38, 0.3)], 12, MARBLE);
            k.lathe2(v(0.0, 0.25, 0.0), &[(0.34, 0.0), (0.31, h)], 24, true, &|a, _| 1.0 - 0.09 * (0.5 + 0.5 * (a * TAU * 8.0).cos()).powi(3), MARBLE);
            if h > 3.0 {
                k.lathe(v(0.0, h + 0.2, 0.0), &[(0.3, 0.0), (0.55, 0.35)], 12, GOLDW);
            }
        });
    }
    k.on(at(0.9, 0.62, 0.2).ry(20.0).rz(88.0), |k| k.lathe2(O, &[(0.34, -1.5), (0.32, 1.3)], 24, true, &|a, _| 1.0 - 0.09 * (0.5 + 0.5 * (a * TAU * 8.0).cos()).powi(3), MARBLE));
    weeds(k, v(-3.0, 3.0, -1.85), v(2.6, 2.4, -1.85), 1.6, 14);
    coral(k, v(-1.5, 0.3, 0.2), 1.0, CORAL);
    rubble(k, 1.5, 3.8, 9, 0.8, WET.kind(ROCK));
    k.solid = Some(3.2);
}
/// Стіна коридору: осілий міський мур із баштовим виступом.
fn d_rock(k: &mut Kit) {
    k.bx(v(0.0, 1.6, -0.6), v(9.6, 6.2, 2.0), 0.08, WET.kind(BRICK));
    k.on(at(-4.9, -0.8, 0.5), |k| k.wall(9.8, 6.4, 0.7, 0.86, WET, &|_, _| false, &|x| 5.6 + 1.1 * noise(v(x * 0.7, 3.0, 0.0))));
    k.lathe2(v(2.6, -0.8, 0.6), &[(1.9, 0.0), (1.7, 0.6), (1.6, 6.0), (1.95, 6.6), (1.95, 7.3)], 10, false, &|_, _| 1.0, WET.kind(BRICK));
    for i in 0..7 {
        let a = TAU * i as f32 / 7.0;
        k.on(at(2.6, 6.5, 0.6).ry(a.to_degrees()).go(0.0, 0.0, 1.7), |k| if i != 2 { k.stand(0.0, 0.0, 0.0, 0.75, 0.8, 0.45, 0.05, WET) });
    }
    for (x, z, w, h) in [(-3.6f32, 1.4f32, 3.6f32, 2.6f32), (-0.6, 1.6, 2.6, 1.8), (5.0, 1.4, 2.6, 2.4)] {
        k.rock2(v(x, h * 0.2, z), v(w, h, w * 0.8), 2, 13, 0.0, WET.kind(ROCK));
    }
    weeds(k, v(-4.6, 4.0, 0.95), v(1.0, 3.6, 0.95), 2.2, 16);
    coral(k, v(-2.2, 1.4, 1.9), 0.9, CORAL);
    k.solid = Some(3.6);
}
/// Кам'яний місток столиці, 12 м уздовж Z, посередині проламаний край.
fn d_bridge(k: &mut Kit) {
    let y = |z: f32| 1.5 - (z / 6.0).powi(2) * 1.1;
    for i in 0..15 {
        let z = -5.6 + 0.8 * i as f32;
        let cut = if (6..9).contains(&i) { 0.9 } else { 0.0 };
        k.on(at(cut * 0.5, y(z), z).rx(z * 1.9), |k| k.bx(v(0.0, -0.2, 0.0), v(3.2 - cut, 0.45, 0.82), 0.05, if i % 2 == 0 { WET } else { WETD }));
        k.on(at(1.45, y(z), z).rx(z * 1.9), |k| k.stand(0.0, 0.0, 0.0, 0.36, 0.75, 0.8, 0.05, WET));
        if !(5..10).contains(&i) {
            k.on(at(-1.45, y(z), z).rx(z * 1.9), |k| k.stand(0.0, 0.0, 0.0, 0.36, 0.75, 0.8, 0.05, WET));
        }
    }
    for z in [-2.6f32, 2.6] {
        k.stand(0.0, -2.5, z, 2.9, 3.4, 1.0, 0.08, WETD);
    }
    weeds(k, v(1.66, 1.6, -4.0), v(1.66, 1.6, 4.0), 1.5, 1);
    k.on(ID.ry(90.0), |k| weeds(k, v(-3.6, 1.0, 1.66), v(3.6, 1.0, 1.66), 1.4, 12));
    k.solid = Some(0.0);
}
/// Трон останнього короля.
fn d_throne(k: &mut Kit) {
    for i in 0..3 {
        k.stand(0.0, -0.2, 0.0, 5.4 - 1.1 * i as f32, 0.45 + 0.25 * i as f32, 4.6 - 1.0 * i as f32, 0.06, if i % 2 == 0 { WET } else { MARBLE });
    }
    k.on(at(0.0, 0.75, -0.3), |k| {
        k.stand(0.0, 0.0, 0.1, 1.7, 0.75, 1.3, 0.06, MARBLE);
        k.stand(0.0, 0.75, 0.15, 1.35, 0.12, 1.1, 0.03, s(CLOTH, 0.42, 0.16, 0.2).old(MOSS, 0.4));
        k.both(|k, _| {
            k.stand(0.88, 0.0, 0.1, 0.28, 1.25, 1.35, 0.05, MARBLE);
            k.lathe(v(0.88, 1.25, 0.65), &[(0.12, 0.0), (0.18, 0.12), (0.0, 0.32)], 8, GOLDW);
            k.lathe(v(0.88, 0.0, -0.6), &[(0.2, 0.0), (0.15, 0.2), (0.14, 3.0), (0.24, 3.2), (0.0, 3.7)], 10, GOLDW);
        });
        k.slab(&[(0.9, 0.0), (0.9, 2.6), (0.55, 3.2), (0.0, 3.7), (-0.55, 3.2), (-0.9, 2.6), (-0.9, 0.0)], -0.75, -0.5, 0.06, MARBLE);
        k.on(at(0.0, 2.7, -0.48), |k| {
            k.torus(O, 0.36, 0.05, 16, 5, GOLDW);
            for i in 0..5 {
                k.taper(v(-0.26 + 0.13 * i as f32, 0.02, 0.0), (0.1, 0.06), (0.02, 0.02), [0.26, 0.36, 0.5, 0.36, 0.26][i], 0.0, GOLDW);
            }
        });
        // королівське слово: світна сторінка на сидінні
        k.on(at(0.1, 0.89, 0.25).ry(16.0).rx(-86.0), |k| {
            k.sheet(v(-0.2, -0.28, 0.0), v(0.2, -0.28, 0.0), v(0.2, 0.28, 0.0), v(-0.2, 0.28, 0.0), s(CLOTH, 0.94, 0.86, 0.62).glow(0.16));
            for i in 0..4 {
                k.runes(v(0.0, 0.18 - 0.12 * i as f32, 0.006), 0.32, 0.07, 6, s(GLOW, 1.0, 0.66, 0.26).glow(0.5));
            }
        });
    });
    weeds(k, v(-0.9, 3.2, 0.0) + v(0.0, 0.0, -0.75), v(0.9, 3.4, -0.75), 1.2, 7);
    coral(k, v(1.9, 0.2, 1.2), 0.9, CORAL);
    k.light(v(0.0, 2.2, 0.9), [1.0, 0.76, 0.4], 6.0);
    k.solid = Some(2.4);
}

// ---------- Попільне Море ----------
/// Замет попелу, що підпирає річ.
fn drift(k: &mut Kit, x: f32, z: f32, w: f32, d: f32, h: f32, a: f32) {
    let s0 = x * 3.0 + z;
    k.on(at(x, 0.0, z).ry(a).s3(w * 0.5, 1.0, d * 0.5), |k| k.lathe2(O, &[(1.0, -0.25), (0.86, h * 0.12), (0.6, h * 0.5), (0.3, h * 0.88), (0.0, h)], 16, true, &|a, _| 0.86 + 0.24 * noise(v((a * TAU).cos() * 1.6 + s0, (a * TAU).sin() * 1.6, 0.0)), DUNE));
}
/// Дім із Вільшанки, що згорів і потонув у попелі: стіни до пояса, обвуглені крокви, піч.
fn a_house(k: &mut Kit) {
    k.on(ID.rz(3.0).rx(-2.0), |k| {
        for (sd, l, o) in [(0.0f32, 5.0f32, 1.9f32), (180.0, 5.0, 1.9), (90.0, 3.8, 2.5), (-90.0, 3.8, 2.5)] {
            k.on(ID.ry(sd).go(-l * 0.5, -0.3, o), |k| k.wall(l, 2.9, 0.4, 0.5, ASHST, &|x, y| sd == 0.0 && ((x - 1.4).abs() < 0.55 && y < 2.2 || (x - 3.7).abs() < 0.45 && y > 1.1 && y < 2.1), &|x| 1.7 + 1.5 * noise(v(x * 0.9 + sd, 1.0, 0.0))));
        }
        for i in 0..5 {
            let x = -2.2 + 1.1 * i as f32;
            let q = k.d.r(0.55, 1.0);
            k.tube(&[(v(x, 1.9, 1.9), 0.1), (v(x, 1.9, 1.9).mix(v(x, 4.1, 0.0), q), 0.07)], 5, CHAR);
            if i != 2 {
                k.tube(&[(v(x, 1.9, -1.9), 0.1), (v(x, 4.1, 0.0), 0.08)], 5, CHAR);
            }
        }
        k.tube(&[(v(-2.5, 4.1, 0.0), 0.12), (v(1.3, 4.15, 0.0), 0.1)], 6, CHAR);
        k.stand(-1.3, -0.2, -0.9, 1.3, 1.8, 1.2, 0.07, ASHST);
        k.taper(v(-1.3, 1.6, -0.9), (0.95, 0.9), (0.65, 0.65), 3.6, 0.06, ASHST);
        k.bx(v(-1.3, 0.55, -0.28), v(0.55, 0.5, 0.06), 0.0, EMB);
    });
    drift(k, 2.6, 0.6, 3.6, 5.0, 1.5, 10.0);
    drift(k, -1.4, 2.6, 4.4, 2.6, 0.9, 0.0);
    drift(k, -2.9, -1.4, 2.6, 4.0, 1.2, 0.0);
    k.light(v(-1.3, 1.0, 0.4), AC, 5.0);
    k.solid = Some(2.9);
}
/// Дзвіниця потонулого міста: з попелу стирчать дах і вежа, у прорізах жеврілі дзвони; довкола верхівки сусідніх дахів.
fn a_big(k: &mut Kit) {
    k.on(ID.rz(-7.0).rx(4.0), |k| {
        for i in 0..5 {
            let q = 5.4 - 0.16 * i as f32;
            k.stand(k.d.j(0.05), -2.0 + 2.2 * i as f32, 0.0, q, 2.2, q, 0.14, ASHST.kind(BRICK).tone(if i % 2 == 0 { 1.0 } else { 0.92 }));
        }
        for (x, z) in [(1.0f32, 1.0f32), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
            k.taper(v(x * 2.6, -2.0, z * 2.6), (1.5, 1.5), (0.9, 0.9), 12.0, 0.1, ASHST);
            k.stand(x * 2.15, 9.4, z * 2.15, 1.1, 4.0, 1.1, 0.1, ASHST);
        }
        k.stand(0.0, 9.0, 0.0, 6.2, 0.5, 6.2, 0.1, ASHST.tone(1.15));
        for sd in 0..4 {
            k.on(ID.ry(90.0 * sd as f32).go(0.0, 9.5, 2.2), |k| k.arch(3.2, 2.2, 0.6, 1.0, 9, 0.35, 0.06, ASHST));
            k.on(ID.ry(90.0 * sd as f32).go(0.0, 4.6, 2.66), |k| window(k, 1.1, 2.4, 0.5, ASHST.tone(1.15), EMB.glow(0.4)));
        }
        k.on(at(0.0, 13.0, 0.0).rz(8.0), |k| bell(k, 2.4, s(METAL, 0.4, 0.3, 0.22).old(ASH, 0.5).var(0.03), true));
        k.beam(v(-2.4, 13.1, 0.0), v(2.4, 13.1, 0.0), 0.4, 0.4, 0.04, CHAR);
        k.stand(0.0, 13.3, 0.0, 6.4, 0.5, 6.4, 0.1, ASHST.tone(1.15));
        // обгорілий шпиль: крокви й латки даху
        k.round(8, 0.0, 22.5, |k, i| {
            let q = [1.0, 0.7, 1.0, 1.0, 0.45, 1.0, 0.85, 1.0][i];
            let (a, b) = (v(0.0, 13.7, 3.3), v(0.0, 21.0, 0.0));
            k.tube(&[(a, 0.2), (a.mix(b, q), 0.1)], 5, CHAR);
        });
        for (i, a) in [0.0f32, 45.0, 135.0, 180.0, 225.0, 315.0].into_iter().enumerate() {
            let h = [0.75, 0.5, 0.62, 0.85, 0.4, 0.55][i];
            k.on(ID.ry(a), |k| for r in 0..6 {
                let (t0, t1) = (h * r as f32 / 6.0, h * (r as f32 + 1.15) / 6.0);
                let p = |t: f32, sx: f32, o: f32| v(3.3 * (1.0 - t) * 0.4142 * sx, 13.8 + 7.2 * t + o, 3.3 * 0.924 * (1.0 - t) + o + 0.08);
                let m = k.hue(s(TILE, 0.32, 0.27, 0.26).old(ASH, 0.5).var(0.2));
                k.sheet(p(t0, -1.0, 0.09), p(t0, 1.0, 0.09), p(t1, 1.0, 0.0), p(t1, -1.0, 0.0), m);
            });
        }
        k.rod(v(0.0, 20.6, 0.0), v(0.1, 22.6, 0.0), 0.06, 5, IRON);
        k.on(at(0.1, 22.0, 0.0), |k| k.torus(O, 0.45, 0.05, 12, 5, IRON));
        k.light(v(0.0, 10.6, 0.0), AC, 14.0);
    });
    // сусідні дахи
    for (x, z, a, t) in [(-7.6f32, 1.6f32, 24.0f32, 8.0f32), (7.4, -1.4, -30.0, -12.0), (5.4, 5.6, 70.0, 6.0)] {
        k.on(at(x, 0.2, z).ry(a).rz(t), |k| {
            gable(k, 5.0, 4.4, 2.4, 0.4, 6, s(TILE, 0.36, 0.29, 0.27).old(ASH, 0.6).var(0.16), 0.2);
            k.both(|k, _| k.slab_x2(2.45, 0.0, 2.3, 4.2, ASHST));
            k.stand(1.0, 1.0, -0.7, 0.7, 2.4, 0.7, 0.05, ASHST);
        });
    }
    drift(k, 0.6, 3.6, 13.0, 7.0, 2.2, 8.0);
    drift(k, -4.4, -2.0, 9.0, 10.0, 2.7, 20.0);
    drift(k, 5.0, -3.0, 10.0, 8.0, 2.1, -15.0);
    drift(k, 7.0, 4.0, 8.0, 5.0, 1.1, 40.0);
    k.light(v(0.0, 3.4, 6.2), AC, 10.0);
    k.solid = Some(6.6);
}
fn a_lamp(k: &mut Kit) {
    k.on(ID.rz(8.0), |k| {
        k.tube(&[(v(0.0, -0.4, 0.0), 0.09), (v(0.0, 2.6, 0.0), 0.06)], 7, IRON);
        k.lathe(v(0.0, 2.55, 0.0), &[(0.1, 0.0), (0.3, 0.12), (0.34, 0.3), (0.26, 0.3)], 8, IRON);
        k.rock2(v(0.0, 2.86, 0.0), v(0.5, 0.3, 0.5), 1, 9, 0.0, EMB.glow(0.7));
        k.round(3, 0.0, 0.0, |k, _| k.bend(&[(v(0.0, 2.7, 0.3), 0.025), (v(0.0, 3.1, 0.34), 0.02), (v(0.0, 3.5, 0.08), 0.02)], 3, 4, IRON));
        super::gn::fire(k, v(0.0, 2.9, 0.0), 0.4);
    });
    drift(k, 0.0, 0.1, 1.5, 1.3, 0.35, 0.0);
    k.light(v(-0.3, 3.0, 0.0), AC, 8.0);
    k.solid = Some(0.4);
}
/// Попільний корабель: темний корпус, драні червоні вітрила, іде по попелу.
fn a_ship(k: &mut Kit) {
    ship(k, s(WOOD, 0.27, 0.22, 0.2).old(ASH, 0.35).var(0.14), CHAR, s(CLOTH, 0.46, 0.14, 0.11).var(0.08), 1);
    // хвиля попелу біля носа й боків
    k.both(|k, _| {
        drift(k, 2.6, 5.4, 2.4, 7.0, 1.2, -18.0);
        drift(k, 3.0, -1.6, 2.2, 9.0, 0.9, 0.0);
    });
    k.solid = Some(6.0);
}
fn a_boat(k: &mut Kit) {
    k.on(at(0.0, 0.75, 0.0).rz(-14.0).rx(5.0), |k| {
        hull(k, 4.4, 1.6, 0.8, 9, 8, s(WOOD, 0.3, 0.25, 0.22).old(ASH, 0.4).var(0.14), CHAR);
        // полози, щоб ковзати попелом
        k.both(|k, _| k.bend(&[(v(0.7, -0.95, -1.9), 0.05), (v(0.7, -0.98, 0.0), 0.05), (v(0.7, -0.9, 1.9), 0.05), (v(0.7, -0.4, 2.5), 0.04)], 3, 5, IRON));
        for z in [-1.0, 0.6] {
            k.bx(v(0.0, -0.2, z), v(1.4, 0.06, 0.3), 0.01, CHAR.tone(1.5));
        }
        k.tube(&[(v(0.0, -0.7, 0.5), 0.07), (v(0.1, 3.2, 0.3), 0.04)], 6, CHAR);
        k.drape(v(-0.9, 3.0, 0.42), v(0.9, 3.05, 0.42), 2.0, 3, 0.16, s(CLOTH, 0.46, 0.14, 0.11));
    });
    drift(k, 0.7, 0.3, 2.0, 4.0, 0.6, 10.0);
    k.solid = Some(1.5);
}
/// Обгорілий віз, наполовину в попелі.
fn a_prop1(k: &mut Kit) {
    k.on(at(0.0, 0.55, 0.0).rz(-16.0).rx(6.0), |k| {
        for i in 0..5 {
            if i != 3 {
                k.bx(v(-0.48 + 0.24 * i as f32, 0.0, 0.0), v(0.22, 0.06, 2.3), 0.01, CHAR);
            }
        }
        k.both(|k, _| {
            k.bx(v(0.62, 0.28, 0.0), v(0.06, 0.4, 2.3), 0.01, CHAR);
            for i in 0..3 {
                k.bx(v(0.66, 0.2, -0.9 + 0.9 * i as f32), v(0.07, 0.75, 0.09), 0.0, CHAR);
            }
        });
        k.on(at(-0.78, -0.02, -0.65).ry(90.0), |k| {
            k.torus(O, 0.55, 0.06, 14, 5, CHAR);
            for i in 0..4 {
                k.on(ID.rz(45.0 * i as f32), |k| k.rod(v(-0.52, 0.0, 0.0), v(0.52, 0.0, 0.0), 0.03, 4, CHAR));
            }
        });
        k.rod(v(0.0, 0.0, 1.1), v(0.1, -0.35, 2.4), 0.045, 5, CHAR);
    });
    drift(k, 0.5, 0.0, 1.9, 2.6, 0.55, 0.0);
    drift(k, -0.3, -0.9, 2.2, 1.4, 0.45, 30.0);
    k.solid = Some(1.2);
}
/// Глек, лялька й люстро: речі, що лишилися на дні.
fn a_prop2(k: &mut Kit) {
    drift(k, 0.0, 0.0, 2.2, 1.8, 0.32, 0.0);
    k.on(at(-0.4, 0.32, 0.1).rz(38.0).rx(12.0), |k| k.lathe(O, &[(0.1, -0.1), (0.24, 0.12), (0.22, 0.34), (0.09, 0.5), (0.13, 0.58)], 10, s(STONE, 0.5, 0.34, 0.26).old(ASH, 0.4)));
    k.on(at(0.42, 0.52, 0.0).ry(-18.0).rx(-14.0).rz(7.0), |k| {
        let e = |q: f32| -> Vec<(f32, f32)> { (0..16).map(|i| { let a = TAU * i as f32 / 16.0; (a.cos() * q * 0.75, a.sin() * q) }).collect() };
        k.strip(&e(0.52), &e(0.42), -0.05, 0.05, true, s(METAL, 0.66, 0.5, 0.28).old(ASH, 0.4));
        let p: Vec<V> = e(0.42).iter().map(|q| v(q.0, q.1, 0.0)).collect();
        k.poly(&p, s(WATER, 0.5, 0.52, 0.55).glow(0.03));
        k.on(at(0.0, 0.0, -0.03).ry(180.0), |k| k.poly(&p, CHAR.tone(1.6)));
    });
    k.on(at(0.05, 0.36, 0.45).rx(-70.0).rz(20.0), |k| {
        k.lathe(v(0.0, 0.2, 0.0), &[(0.0, -0.08), (0.08, 0.0), (0.0, 0.09)], 8, s(CLOTH, 0.74, 0.62, 0.5));
        k.lathe(v(0.0, -0.15, 0.0), &[(0.14, 0.0), (0.05, 0.28)], 8, s(CLOTH, 0.55, 0.2, 0.18));
        k.both(|k, _| k.rod(v(0.04, 0.08, 0.0), v(0.18, 0.0, 0.03), 0.02, 4, s(CLOTH, 0.74, 0.62, 0.5)));
    });
    k.solid = Some(0.7);
}
/// Обвуглене дерево з жаром у тріщинах.
fn a_prop3(k: &mut Kit) {
    let h = k.d.r(3.6, 5.2);
    let tips = trunk(k, h, 0.3, 0.7, 5, CHAR.old(ASH, 0.25));
    for (p, _) in tips.iter().step_by(2) {
        let d = v(p.x, 0.5, p.z).unit();
        k.tube(&[(*p, 0.03), (*p + d * 0.5, 0.0)], 4, CHAR);
    }
    k.tube2(&[(v(0.0, 0.5, 0.3), 0.02), (v(0.05, 0.9, 0.29), 0.06), (v(-0.03, 1.4, 0.27), 0.05), (v(0.04, 1.8, 0.25), 0.01)], 4, 0.6, false, EMB);
    drift(k, 0.0, 0.2, 2.6, 2.2, 0.4, 0.0);
    k.light(v(0.0, 1.2, 0.6), AC, 3.0);
    k.solid = Some(0.5);
}
fn a_ruin(k: &mut Kit) {
    k.on(ID.rz(-4.0), |k| {
        k.on(at(-3.0, -0.4, -1.6), |k| k.wall(6.0, 5.0, 0.6, 0.62, ASHST, &|x, y| (x - 3.0).abs() < 1.0 && y < 2.9 + (1.0 - (x - 3.0).powi(2)).max(0.0).sqrt() - 0.6, &|x| 5.2 - 0.8 * (x - 2.4).abs() + 0.8 * noise(v(x * 1.6, 7.0, 0.0))));
        k.on(at(0.0, 0.0, -1.6), |k| k.arch(2.0, 1.9, 0.4, 0.8, 9, 0.0, 0.04, ASHST.tone(1.2)));
        k.on(at(2.8, -0.4, -1.4).ry(-90.0), |k| k.wall(3.0, 2.8, 0.55, 0.62, ASHST, &|_, _| false, &|x| 2.8 - 0.8 * x + 0.5 * noise(v(x * 1.9, 2.0, 0.0))));
    });
    k.tube(&[(v(-2.0, 0.3, 0.8), 0.13), (v(1.0, 1.6, -0.8), 0.1)], 6, CHAR);
    k.tube(&[(v(-0.6, 0.2, 1.5), 0.12), (v(2.0, 0.5, 0.4), 0.09)], 6, CHAR);
    drift(k, -2.0, -0.4, 3.6, 3.6, 1.2, 0.0);
    drift(k, 1.8, 0.4, 3.4, 2.8, 0.8, 0.0);
    rubble(k, 0.8, 2.8, 7, 0.5, ASHST.kind(ROCK));
    k.solid = Some(2.8);
}
/// Гребінь спеченого попелу з жаром усередині.
fn a_rock(k: &mut Kit) {
    for (x, z, w, h, d) in [(0.0f32, -0.3f32, 5.4f32, 8.4f32, 4.4f32), (-3.0, 0.3, 4.2, 5.6, 3.8), (3.1, 0.2, 4.2, 6.6, 3.8), (-0.8, 2.0, 3.4, 2.8, 2.4)] {
        let q = k.d.r(0.88, 1.12);
        k.rock2(v(x + k.d.j(0.3), h * 0.28 * q, z), v(w, h * q, d) * 1.05, 2, 16, 0.4, ASHR);
    }
    for (x, l) in [(-1.6f32, 3.2f32), (2.0, 3.8)] {
        let c = k.cling(&(0..9).map(|i| v(x + 0.24 * (i as f32 * 2.1).sin(), 0.15 + l * i as f32 / 8.0, 1.8)).collect::<Vec<_>>(), 0.0);
        let c: Vec<(V, f32)> = c.into_iter().enumerate().map(|(i, p)| (p, 0.16 * (1.0 - 0.85 * (i as f32 / 4.0 - 1.0).abs()))).collect();
        k.tube2(&c, 4, 0.5, false, EMB);
    }
    drift(k, -2.4, 2.4, 5.0, 2.8, 1.0, 0.0);
    drift(k, 2.8, 2.3, 4.6, 2.6, 0.8, 0.0);
    k.light(v(0.0, 1.4, 3.2), AC, 5.0);
    k.solid = Some(3.7);
}
/// Верхівка потонулої вежі: зубці, прапор, у бійницях жар.
fn a_tower(k: &mut Kit) {
    k.on(ID.rz(9.0).rx(-4.0), |k| {
        k.lathe(O, &[(2.3, -1.2), (2.15, 2.6), (2.6, 3.2), (2.6, 3.7), (2.2, 3.72)], 14, ASHST.kind(BRICK));
        k.round(9, 0.0, 0.0, |k, i| if i % 5 != 3 { k.stand(0.0, 3.65, 2.35, 0.95, 0.9, 0.5, 0.06, ASHST) });
        for a in [10.0, 130.0, 250.0] {
            k.on(ID.ry(a).go(0.0, 0.9, 2.18), |k| window(k, 0.4, 1.2, 0.0, ASHST.tone(1.15), EMB.glow(0.4)));
        }
        k.tube(&[(v(0.0, 3.2, 0.0), 0.08), (v(0.1, 7.2, 0.0), 0.05)], 6, CHAR);
        k.drape(v(0.12, 7.0, 0.0), v(1.9, 6.8, 0.2), 1.1, 3, 0.15, s(CLOTH, 0.4, 0.13, 0.11));
    });
    drift(k, 1.4, 1.2, 5.0, 4.6, 1.3, 0.0);
    drift(k, -1.8, -0.8, 4.4, 4.4, 1.0, 0.0);
    k.light(v(0.0, 1.8, 3.2), AC, 6.0);
    k.solid = Some(2.6);
}
/// Кістяк морського звіра в попелі.
fn a_bones(k: &mut Kit) {
    let m = s(BONE, 0.62, 0.57, 0.52).old(ASH, 0.45).var(0.06);
    let sp: Vec<(V, f32)> = (0..=10).map(|i| {
        let t = i as f32 / 10.0;
        (v((t * 3.0).sin() * 1.2, 0.5 + 1.3 * (t * PI).sin(), lerp(-5.5, 3.6, t)), 0.16 + 0.12 * (t * PI).sin())
    }).collect();
    k.tube(&sp, 7, m);
    for (i, (p, _)) in sp.iter().enumerate().skip(2).take(7) {
        let q = 1.9 * (PI * i as f32 / 11.0).sin();
        for sd in [1.0f32, -1.0] {
            horn(k, &[*p, *p + v(q * 0.75 * sd, 0.35, 0.1), *p + v(q * 1.05 * sd, -0.5, 0.2), *p + v(q * 0.8 * sd, -1.9, 0.2)], 0.15, 6, m);
        }
    }
    k.on(at(0.35, 0.1, 4.6).ry(10.0).rx(12.0).s3(1.1, 1.0, 1.7), |k| skull(k, 0.13, -1.0, m));
    drift(k, 0.6, -1.0, 4.0, 7.0, 0.7, 8.0);
    drift(k, -0.6, 4.0, 3.6, 2.6, 0.6, 0.0);
    k.solid = Some(2.6);
}
