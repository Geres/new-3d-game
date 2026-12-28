//! Ельфи Срібної Пущі: плавні білі дуги, живе дерево, листя, срібло.
use super::kit::*;
use super::parts::*;

pub const KINDS: &[&str] = &["el_arch", "el_house", "el_house2", "el_statue", "el_big", "el_lamp", "el_fence", "el_banner", "el_well", "el_ruin", "el_prop1", "el_prop2", "el_prop3", "el_rock", "el_tree", "el_bridge", "el_m1", "el_m2", "el_m3", "el_m4"];

const WHITE: S = s(STONE, 0.86, 0.87, 0.84).old(MOSS, 0.22).var(0.04);
const PALE: S = s(STONE, 0.7, 0.74, 0.72).old(MOSS, 0.35).var(0.06);
const BARK: S = s(WOOD, 0.83, 0.82, 0.77).old(MOSS, 0.12).var(0.03);
const PLANK: S = s(WOOD, 0.62, 0.53, 0.42).var(0.1);
const SILVER: S = s(METAL, 0.8, 0.84, 0.88).var(0.03);
const GOLD: S = s(METAL, 0.86, 0.68, 0.34).var(0.03);
const LEAF: S = s(CLOTH, 0.72, 0.84, 0.74).var(0.16);
const GREEN: S = s(CLOTH, 0.42, 0.58, 0.28).var(0.18);
const ROOF: S = s(TILE, 0.4, 0.56, 0.52).old(MOSS, 0.25).var(0.1);
const LIGHT: S = s(GLOW, 0.8, 1.0, 0.9).glow(0.75);
const WARM: S = s(GLOW, 1.0, 0.84, 0.52).glow(0.6);
const SILK: S = s(CLOTH, 0.35, 0.56, 0.52).var(0.05);
const GLOWC: [f32; 3] = [0.7, 1.0, 0.86];

pub fn make(k: &mut Kit, w: &str) -> bool {
    match w {
        "arch" => arch(k),
        "house" => house(k),
        "house2" => house2(k),
        "statue" => statue(k),
        "big" => big(k),
        "lamp" => lamp(k),
        "fence" => fence(k),
        "banner" => banner(k),
        "well" => well(k),
        "ruin" => ruin(k),
        "prop1" => prop1(k),
        "prop2" => prop2(k),
        "prop3" => prop3(k),
        "rock" => rock(k),
        "tree" => tree(k),
        "bridge" => bridge(k),
        "m1" => m1(k),
        "m2" => m2(k),
        "m3" => m3(k),
        "m4" => m4(k),
        _ => return false,
    }
    true
}
/// Листок: гостре серце з жилкою, лежить у XY, черешок у нулі, вістря вгору.
fn leafblade(k: &mut Kit, l: f32, m: S, rib: S) {
    let w = l * 0.3;
    let q: Vec<(f32, f32)> = [(0.0, 0.0), (0.55, 0.08), (0.95, 0.26), (1.0, 0.42), (0.78, 0.62), (0.4, 0.83)].iter().map(|(a, b)| (a * w, b * l)).collect();
    let mid = |y: f32| v(0.0, y, l * 0.05 * (1.0 - (y / l - 0.5).abs()));
    let mut e: Vec<V> = q.iter().map(|p| v(p.0, p.1, -l * 0.03 * (p.0 / w))).collect();
    e.push(v(0.0, l, 0.0));
    for sd in [1.0f32, -1.0] {
        for i in 0..e.len() - 1 {
            let (a, b) = (e[i], e[i + 1]);
            let (a, b) = (v(a.x * sd, a.y, a.z), v(b.x * sd, b.y, b.z));
            let (c, d) = (mid(a.y), mid(b.y));
            let (c, d) = if i + 2 == e.len() { (c, b) } else { (c, d) };
            let mm = m.tone(if i % 2 == 0 { 1.0 } else { 0.93 });
            if sd > 0.0 {
                k.sheet(c, a, b, d, mm);
            } else {
                k.sheet(a, c, d, b, mm);
            }
        }
    }
    k.tube(&[(v(0.0, -l * 0.18, 0.0), l * 0.014), (mid(l * 0.3), l * 0.016), (mid(l * 0.98), l * 0.004)], 5, rib);
}
/// Той самий листок лускою на даху: лише лицевий бік.
fn scale(k: &mut Kit, l: f32, m: S, rib: S) {
    let n = k.tris.len();
    leafblade(k, l, m, rib);
    let out = k.t.dir(v(0.0, 0.0, 1.0));
    let mut i = 0;
    k.tris.retain(|t| {
        i += 1;
        i <= n || (t[1].p - t[0].p).cross(t[2].p - t[0].p).dot(out) > 0.0
    });
}
/// Двері-листок і круглі вікна для домівок.
fn eye(k: &mut Kit, r: f32) {
    k.torus(O, r, r * 0.17, 12, 4, WHITE);
    let p: Vec<V> = (0..14).map(|i| {
        let a = TAU * i as f32 / 14.0;
        v(a.cos() * r, a.sin() * r, 0.02)
    }).collect();
    k.poly(&p, WARM);
    for a in [0.0f32, 60.0, 120.0] {
        let d = v(a.to_radians().cos(), a.to_radians().sin(), 0.0) * r;
        k.beam(d + v(0.0, 0.0, 0.04), v(0.0, 0.0, 0.04) - d, r * 0.09, 0.03, 0.0, WHITE.tone(0.8));
    }
}
/// Дуга з двох сплетених білих пагонів і листком угорі.
fn arch(k: &mut Kit) {
    k.both(|k, sd| {
        k.lathe(v(1.95, 0.0, 0.0), &[(0.62, -0.1), (0.62, 0.16), (0.5, 0.22), (0.5, 0.4), (0.36, 0.5)], 10, WHITE);
        for q in 0..3 {
            let ph = TAU * q as f32 / 3.0 + if sd > 0.0 { 0.0 } else { 0.4 };
            let p: Vec<(V, f32)> = (0..=9).map(|i| {
                let t = i as f32 / 9.0;
                let a = t * PI * 0.5;
                let c = v(1.95 * a.cos().max(0.0).powf(0.75), 0.4 + 3.7 * a.sin(), 0.0);
                let tw = ph + t * 5.2;
                let r = 0.17 * (1.0 - t * 0.55);
                (c + v(tw.cos() * r * 1.1, tw.sin() * r * 0.4, tw.sin() * r * 1.4), 0.15 * (1.0 - t * 0.5))
            }).collect();
            k.tube(&p, 8, BARK);
        }
        k.post(1.95, 0.0, 0.55);
        for (y, x, r) in [(1.6, 1.98, 60.0), (2.7, 1.72, 30.0), (3.5, 1.2, -10.0)] {
            k.on(at(x, y, 0.1).rz(-r).rx(18.0).s(0.62), |k| leafblade(k, 1.0, SILVER, SILVER));
        }
    });
    k.on(at(0.0, 4.0, 0.0), |k| leafblade(k, 1.35, GOLD, GOLD.tone(1.2)));
    k.torus(v(0.0, 3.72, 0.0), 0.3, 0.05, 14, 6, SILVER);
    k.gem(v(0.0, 3.5, 0.0), UP, 0.1, 0.44, 6, s(GLASS, 0.6, 1.0, 0.85).glow(0.6));
    k.light(v(0.0, 3.4, 0.3), GLOWC, 7.0);
    k.ivy(0, 60, 0.34, GREEN, &|p, _| if p.y < 2.4 { 0.6 } else { 0.25 });
    k.solid = Some(0.0);
}
/// Дім-пуп'янок: стрункі білі ребра, черепиця пелюстками, круглі вікна.
fn house(k: &mut Kit) {
    let n = 8;
    k.lathe2(O, &[(2.95, -0.2), (2.95, 0.3), (2.75, 0.42)], 16, true, &|_, _| 1.0, PALE);
    k.lathe2(O, &[(2.45, 0.42), (2.62, 1.2), (2.6, 2.2), (2.3, 3.1), (2.15, 3.3)], 16, true, &|_, _| 1.0, s(STONE, 0.9, 0.88, 0.8).var(0.02));
    k.round(n, 0.0, 22.5, |k, _| {
        k.bend(&[(v(0.0, -0.1, 3.05), 0.2), (v(0.0, 1.2, 2.72), 0.15), (v(0.0, 2.6, 2.6), 0.13), (v(0.0, 3.4, 2.95), 0.11), (v(0.0, 3.75, 3.35), 0.04)], 3, 6, WHITE);
    });
    // дах: пелюстки в два ряди
    k.lathe2(O, &[(3.0, 3.18), (2.7, 3.5), (1.9, 4.4), (1.15, 5.4), (0.62, 6.5), (0.2, 7.7)], 16, true, &|_, _| 1.0, ROOF.tone(0.8));
    for (y, r, l, c, tl) in [(3.1, 3.12, 2.1, 12, 52.0), (4.35, 2.05, 1.9, 10, 40.0), (5.5, 1.2, 1.7, 8, 27.0)] {
        k.round(c, 0.0, y * 40.0, |k, i| {
            k.on(at(0.0, y, r).rx(-tl), |k| {
                let m = ROOF.tone(0.92 + 0.12 * (i % 2) as f32);
                k.on(ID.s3(1.55, 1.0, 1.0), |k| scale(k, l, m, SILVER.tone(0.8)));
            });
        });
    }
    k.lathe(v(0.0, 7.6, 0.0), &[(0.22, 0.0), (0.26, 0.12), (0.08, 0.3), (0.05, 1.2), (0.0, 1.5)], 8, SILVER);
    k.on(at(0.0, 8.5, 0.0), |k| k.torus(O, 0.26, 0.035, 14, 5, SILVER));
    // вхід
    k.on(at(0.0, 0.3, 2.5), |k| {
        door(k, 1.25, 2.3, 0.7, WHITE, PLANK, SILVER);
        k.on(at(0.0, 2.55, 0.12), |k| leafblade(k, 0.75, GOLD, GOLD));
    });
    steps(k, 1.9, 1, 0.2, 0.5, 0.03, PALE);
    k.bx(v(0.0, 0.12, 3.1), v(2.0, 0.3, 0.8), 0.05, PALE);
    for a in [70.0, 140.0, 220.0, 290.0] {
        k.on(ID.ry(a).go(0.0, 1.85, 2.62), |k| eye(k, 0.42));
    }
    k.ivy(0, 170, 0.42, GREEN, &|p, n| if n.y < 0.4 && p.x < 0.3 { 0.5 * noise(p * 0.7) } else { 0.0 });
    k.light(v(0.0, 2.0, 3.6), [1.0, 0.85, 0.55], 7.0);
    k.solid = Some(3.0);
}
/// Дім на живому дереві: майданчик навколо стовбура, сходи спіраллю.
fn house2(k: &mut Kit) {
    let tips = trunk(k, 9.0, 0.72, 0.5, 5, BARK);
    let y = 3.6;
    k.on(at(0.0, y, 0.0), |k| {
        k.lathe(O, &[(1.6, -0.55), (2.7, -0.12), (2.7, 0.06), (2.55, 0.08)], 14, PLANK.tone(0.8));
        k.round(12, 0.0, 0.0, |k, i| {
            k.bend(&[(v(0.0, -1.7, 0.75), 0.13), (v(0.0, -0.75, 1.5), 0.1), (v(0.0, -0.1, 2.55), 0.08)], 2, 4, BARK);
            if i != 0 {
                k.rod(v(0.0, 0.05, 2.58), v(0.0, 0.85, 2.62), 0.045, 5, WHITE);
            }
        });
        let rail: Vec<(V, f32)> = (0..=22).map(|i| {
            let a = (18.0 + 324.0 * i as f32 / 22.0).to_radians();
            (v(a.sin() * 2.63, 0.88, a.cos() * 2.63), 0.05)
        }).collect();
        k.tube(&rail, 6, WHITE);
        // хатина-краплина
        k.lathe2(O, &[(1.65, 0.08), (1.86, 0.8), (1.86, 1.6), (1.62, 2.15)], 14, true, &|_, _| 1.0, s(STONE, 0.88, 0.85, 0.76).var(0.02));
        k.round(7, 0.0, 25.7, |k, _| k.bend(&[(v(0.0, 0.0, 1.78), 0.09), (v(0.0, 1.2, 1.95), 0.08), (v(0.0, 2.3, 1.85), 0.07), (v(0.0, 2.6, 2.25), 0.03)], 2, 4, WHITE));
        k.lathe(v(0.0, 2.05, 0.0), &[(2.05, 0.0), (1.5, 0.7), (0.95, 1.5), (0.6, 2.5)], 14, ROOF.tone(0.8));
        k.round(11, 0.0, 10.0, |k, i| k.on(at(0.0, 2.0, 2.2).rx(-50.0).s3(1.5, 1.0, 1.0), |k| scale(k, 1.7, ROOF.tone(0.9 + 0.1 * (i % 2) as f32), SILVER.tone(0.8))));
        k.round(9, 0.0, 0.0, |k, i| k.on(at(0.0, 3.0, 1.35).rx(-34.0).s3(1.5, 1.0, 1.0), |k| scale(k, 1.6, ROOF.tone(0.95 + 0.1 * (i % 2) as f32), SILVER.tone(0.8))));
        k.on(at(0.0, 0.06, 1.7), |k| door(k, 0.95, 1.75, 0.6, WHITE, PLANK, SILVER));
        for a in [80.0, 165.0, 250.0] {
            k.on(ID.ry(a).go(0.0, 1.2, 1.86), |k| eye(k, 0.32));
        }
        k.light(v(0.0, 1.6, 2.6), [1.0, 0.85, 0.55], 7.0);
    });
    // сходи довкола стовбура
    for i in 0..17 {
        let a = 20.0 + i as f32 * 20.5;
        let h = y * (i as f32 + 0.6) / 17.0;
        k.on(ID.ry(a).go(0.0, h, 1.55), |k| k.bx(O, v(0.55, 0.09, 1.25), 0.0, PLANK));
        if i % 2 == 0 {
            k.on(ID.ry(a).go(0.0, h, 2.1), |k| k.rod(O, UP * 0.85, 0.03, 4, WHITE));
        }
    }
    for (p, _) in tips {
        let r = k.d.r(1.3, 1.8);
        let out = v(p.x, 0.0, p.z).unit();
        k.crown(p + out * 0.9 + UP * 0.9, v(r, r * 0.66, r), 17, 1.35, LEAF);
    }
    k.solid = Some(1.6);
}
fn plinth(k: &mut Kit, r: f32, h: f32, m: S) {
    k.lathe(O, &[(r * 1.25, -0.2), (r * 1.25, h * 0.16), (r * 1.1, h * 0.26), (r, h * 0.34), (r * 0.94, h * 0.8), (r * 1.06, h * 0.88), (r * 1.06, h)], 12, m);
}
/// Вартова пущі зі списом-листком і чашею світла.
fn statue(k: &mut Kit) {
    plinth(k, 0.85, 1.1, WHITE);
    k.round(8, 0.88, 0.0, |k, _| k.on(at(0.0, 0.35, 0.02).s(0.42), |k| leafblade(k, 1.0, SILVER, SILVER)));
    k.on(at(0.0, 1.08, 0.0).s(1.75), |k| {
        let mut f = Fig::new(WHITE, WHITE.tone(0.96), WHITE.tone(0.9));
        (f.girl, f.ears, f.cape, f.nod, f.cell) = (true, 1.0, true, 10.0, 0.058);
        f.la = Some((v(0.27, 1.18, 0.06), v(0.12, 1.2, 0.3)));
        f.ra = Some((v(-0.3, 1.2, 0.02), v(-0.36, 1.12, 0.22)));
        f.make(k, &plain);
        k.rod(v(-0.36, 0.0, 0.22), v(-0.36, 2.0, 0.22), 0.018, 6, SILVER);
        k.on(at(-0.36, 1.98, 0.22).s(0.42), |k| leafblade(k, 1.0, SILVER, SILVER));
        k.lathe(v(0.1, 1.22, 0.33), &[(0.03, 0.0), (0.1, 0.05), (0.14, 0.12), (0.12, 0.12), (0.0, 0.07)], 12, SILVER);
        k.gem(v(0.1, 1.27, 0.33), UP, 0.05, 0.2, 6, s(GLASS, 0.7, 1.0, 0.88).glow(0.7));
        k.light(v(0.1, 1.45, 0.45), GLOWC, 5.0);
    });
    k.ivy(0, 60, 0.3, GREEN, &|p, _| step(3.2, 0.4, p.y) * step(0.35, 0.65, noise(p * 1.3)));
    k.solid = Some(1.1);
}
/// Прадерево: велетенський білий стовбур, домівки на гілках, висячі містки, ліхтарі.
fn big(k: &mut Kit) {
    let h = 19.0;
    let tips = trunk(k, h, 1.75, 1.0, 7, BARK);
    // брама між коренями
    k.on(at(0.0, 0.0, 2.35), |k| {
        k.arch(1.9, 1.5, 0.35, 1.3, 9, 0.5, 0.04, WHITE);
        k.both(|k, _| k.stand(1.12, 0.0, 0.0, 0.36, 1.5, 1.3, 0.04, WHITE));
        k.on(at(0.0, 0.0, -0.2), |k| door(k, 1.8, 2.45, 0.5, WHITE, PLANK, SILVER));
        k.on(at(0.0, 2.7, 0.55), |k| leafblade(k, 1.3, GOLD, GOLD));
    });
    steps(k, 2.6, 1, 0.2, 0.4, 0.03, PALE);
    // житло колами: три поверхи
    for (i, (y, r)) in [(6.2f32, 3.3f32), (10.4, 2.8), (14.0, 2.2)].into_iter().enumerate() {
        let r0 = 1.75 * (1.0 - y / h * 0.62);
        k.on(at(0.0, y, 0.0), |k| {
            k.lathe(O, &[(r0 * 0.9, -1.0), (r * 0.75, -0.35), (r, -0.1), (r, 0.08), (r - 0.15, 0.1)], 16, PLANK.tone(0.8));
            k.round(10, 0.0, 17.0 * i as f32, |k, _| {
                k.bend(&[(v(0.0, -2.0, r0 * 0.9), 0.17), (v(0.0, -0.9, r * 0.6), 0.13), (v(0.0, -0.05, r * 0.97), 0.09)], 3, 5, BARK);
                k.rod(v(0.0, 0.05, r - 0.07), v(0.0, 0.8, r - 0.03), 0.05, 5, WHITE);
            });
            k.torus2(r - 0.03, 0.82, 0.055, 24, WHITE);
            for j in 0..2 {
                let a = 60.0 + 180.0 * j as f32 + 47.0 * i as f32;
                k.on(ID.ry(a).go(0.0, 0.0, r * 0.62), |k| pod(k, 1.05 + 0.1 * (2 - i) as f32));
            }
        });
    }
    // містки між ярусами
    for (a, b) in [((40.0, 6.3, 3.2), (150.0, 10.4, 2.7)), ((210.0, 6.3, 3.2), (330.0, 10.4, 2.7)), ((100.0, 10.5, 2.7), (230.0, 14.0, 2.1))] {
        let n = 26;
        let p = |t: f32, r: f32| {
            let g = lerp(a.0, b.0, t).to_radians();
            let q = lerp(a.2, b.2, t) + (t * PI).sin() * 0.9 + r;
            v(g.sin() * q, lerp(a.1, b.1, t) - (t * PI).sin() * 0.5, g.cos() * q)
        };
        for i in 0..n {
            let t = (i as f32 + 0.5) / n as f32;
            let (c, d) = (p(t, 0.0), p(t, 0.75));
            k.beam(c, d, 0.24, 0.05, 0.0, PLANK);
        }
        for off in [0.0, 0.75] {
            let l: Vec<(V, f32)> = (0..=12).map(|i| (p(i as f32 / 12.0, off) + UP * 0.7, 0.03)).collect();
            k.tube(&l, 4, WHITE);
        }
    }
    for (i, (p, _)) in tips.iter().enumerate() {
        let r = k.d.r(2.5, 3.7);
        let n = if i == tips.len() - 1 { 90 } else { 54 };
        let out = v(p.x, 0.0, p.z).unit() * if i == tips.len() - 1 { 0.0 } else { 0.8 };
        k.crown(*p + out + UP * 0.6, v(r, r * 0.62, r), n, 2.25, if i % 3 == 1 { LEAF.tone(1.12) } else { LEAF });
        // ліхтарі на ниточках
        let l = k.d.r(1.4, 3.2);
        let q = *p - UP * (l + 0.6);
        k.rod(*p, q, 0.018, 4, SILVER);
        k.gem(q - UP * 0.4, UP, 0.16, 0.5, 6, LIGHT.kind(GLASS));
    }
    k.light(v(0.0, 3.0, 4.6), [1.0, 0.86, 0.6], 10.0);
    k.light(v(0.0, 8.0, 5.0), GLOWC, 14.0);
    k.solid = Some(3.2);
}
/// Малий житловий пуп'янок на гілці.
fn pod(k: &mut Kit, s_: f32) {
    k.on(ID.s(s_), |k| {
        k.lathe(O, &[(0.95, 0.0), (1.12, 0.6), (1.1, 1.2), (0.95, 1.6)], 10, s(STONE, 0.88, 0.85, 0.76).var(0.03));
        k.lathe(v(0.0, 1.5, 0.0), &[(1.35, 0.0), (0.95, 0.55), (0.5, 1.3), (0.12, 2.3), (0.0, 2.5)], 10, ROOF);
        k.round(7, 0.0, 0.0, |k, _| k.on(at(0.0, 1.45, 1.4).rx(-42.0).s3(1.5, 1.0, 1.0), |k| scale(k, 1.35, ROOF, SILVER.tone(0.8))));
        k.on(at(0.0, 0.05, 1.02), |k| window(k, 0.6, 1.25, 0.6, WHITE, WARM));
        for a in [110.0, 250.0] {
            k.on(ID.ry(a).go(0.0, 0.85, 1.12), |k| eye(k, 0.24));
        }
    });
}
fn lamp(k: &mut Kit) {
    k.lathe(O, &[(0.34, -0.1), (0.34, 0.1), (0.2, 0.18), (0.14, 0.3)], 8, WHITE);
    k.bend(&[(v(0.0, 0.1, 0.0), 0.1), (v(0.06, 1.3, 0.0), 0.07), (v(-0.1, 2.5, 0.0), 0.06), (v(0.18, 3.15, 0.0), 0.045), (v(0.62, 3.1, 0.0), 0.03), (v(0.68, 2.86, 0.0), 0.015)], 4, 7, WHITE);
    for (y, a) in [(1.1, 30.0), (1.9, -40.0), (2.6, 20.0)] {
        k.on(at(-0.02, y, 0.0).ry(a * 3.0).rz(a).s(0.42), |k| leafblade(k, 1.0, SILVER, SILVER));
    }
    k.on(at(0.68, 2.84, 0.0), |k| {
        k.lathe(v(0.0, -0.5, 0.0), &[(0.02, 0.0), (0.13, 0.14), (0.15, 0.28), (0.08, 0.42), (0.0, 0.48)], 8, LIGHT);
        k.round(5, 0.0, 0.0, |k, _| k.bend(&[(v(0.0, 0.02, 0.02), 0.014), (v(0.0, -0.18, 0.19), 0.014), (v(0.0, -0.52, 0.04), 0.01)], 3, 4, SILVER));
    });
    k.light(v(0.68, 2.55, 0.0), GLOWC, 8.0);
    k.solid = Some(0.35);
}
fn fence(k: &mut Kit) {
    k.both(|k, _| {
        k.bend(&[(v(1.5, -0.1, 0.0), 0.11), (v(1.46, 0.6, 0.0), 0.08), (v(1.54, 1.2, 0.0), 0.05), (v(1.44, 1.45, 0.0), 0.015)], 3, 6, WHITE);
        k.on(at(1.5, 1.05, 0.05).rz(-24.0).s(0.4), |k| leafblade(k, 1.0, SILVER, SILVER));
    });
    for q in 0..2 {
        let p: Vec<(V, f32)> = (0..=16).map(|i| {
            let t = i as f32 / 16.0;
            (v(lerp(-1.5, 1.5, t), 0.62 + (t * TAU * 1.5 + q as f32 * PI).sin() * 0.3, (t * TAU * 1.5 + q as f32 * PI).cos() * 0.06), 0.045)
        }).collect();
        k.tube(&p, 6, BARK);
    }
    k.tube(&[(v(-1.5, 1.08, 0.0), 0.04), (v(0.0, 1.0, 0.0), 0.045), (v(1.5, 1.08, 0.0), 0.04)], 6, WHITE);
    k.ivy(0, 26, 0.28, GREEN, &|p, _| if p.y < 1.0 { 0.5 } else { 0.2 });
    k.solid = Some(0.0);
}
fn banner(k: &mut Kit) {
    k.lathe(O, &[(0.36, -0.1), (0.36, 0.12), (0.18, 0.24)], 8, WHITE);
    k.tube(&[(v(0.0, 0.1, 0.0), 0.075), (v(0.0, 4.6, 0.0), 0.05)], 7, WHITE);
    k.bend(&[(v(-0.72, 4.05, 0.06), 0.03), (v(-0.3, 4.3, 0.06), 0.045), (v(0.3, 4.3, 0.06), 0.045), (v(0.72, 4.05, 0.06), 0.03)], 4, 6, SILVER);
    k.on(at(0.0, 4.55, 0.0).s(0.75), |k| leafblade(k, 1.0, GOLD, GOLD));
    k.drape(v(-0.55, 4.18, 0.08), v(0.55, 4.18, 0.08), 2.9, 2, 0.07, SILK);
    k.on(at(0.0, 2.75, 0.2).s(0.95), |k| leafblade(k, 1.0, s(CLOTH, 0.86, 0.88, 0.84), s(CLOTH, 0.8, 0.7, 0.4)));
    k.solid = Some(0.3);
}
fn well(k: &mut Kit) {
    k.lathe(O, &[(1.35, -0.1), (1.35, 0.15), (1.05, 0.2), (1.0, 0.75), (1.12, 0.85), (1.12, 0.95), (0.88, 0.95), (0.84, 0.6)], 18, WHITE);
    let p: Vec<V> = (0..18).map(|i| {
        let a = TAU * i as f32 / 18.0;
        v(a.sin() * 0.86, 0.7, a.cos() * 0.86)
    }).collect();
    k.poly(&p, s(WATER, 0.12, 0.34, 0.34).glow(0.05));
    k.round(3, 0.0, 30.0, |k, _| {
        k.bend(&[(v(0.0, 0.0, 1.22), 0.12), (v(0.0, 1.5, 1.2), 0.085), (v(0.0, 2.6, 0.8), 0.07), (v(0.12, 3.2, 0.0), 0.05)], 4, 6, BARK);
        k.on(at(0.0, 2.1, 1.12).rx(24.0).s(0.6), |k| leafblade(k, 1.0, SILVER, SILVER));
    });
    k.gem(v(0.0, 2.35, 0.0), UP, 0.1, 0.55, 6, LIGHT.kind(GLASS));
    k.rod(v(0.0, 2.88, 0.0), v(0.0, 3.2, 0.0), 0.015, 4, SILVER);
    k.on(at(0.0, 3.1, 0.0), |k| leafblade(k, 0.8, GOLD, GOLD));
    k.light(v(0.0, 2.3, 0.0), GLOWC, 6.0);
    k.ivy(0, 45, 0.3, GREEN, &|p, _| if p.x < 0.2 { 0.55 } else { 0.05 });
    k.solid = Some(1.3);
}
/// Залишки альтанки: дуги обірвано, одна колона лежить.
fn ruin(k: &mut Kit) {
    let old = WHITE.old(MOSS, 0.6).tone(0.92);
    k.lathe(O, &[(3.1, -0.3), (3.1, 0.12), (2.8, 0.16), (2.8, 0.34), (2.65, 0.36)], 18, old);
    let col = |k: &mut Kit, h: f32| {
        k.lathe2(O, &[(0.34, 0.0), (0.34, 0.14), (0.24, 0.24), (0.22, h)], 12, true, &|a, _| 1.0 - 0.07 * (a * TAU * 6.0).cos().max(0.0), old);
    };
    for (i, h) in [3.4f32, 1.5, 3.4, 0.7, 2.3].into_iter().enumerate() {
        k.on(ID.ry(72.0 * i as f32 + 15.0).go(0.0, 0.32, 2.25), |k| {
            col(k, h);
            if h > 3.0 {
                k.lathe(v(0.0, h, 0.0), &[(0.22, 0.0), (0.36, 0.2), (0.4, 0.34)], 12, old);
                k.bend(&[(v(0.0, h + 0.3, 0.0), 0.2), (v(0.0, h + 1.1, -0.35), 0.16), (v(0.0, h + 1.55, -1.0), 0.13)], 4, 7, old);
            }
        });
    }
    k.on(at(0.8, 0.55, 0.9).ry(35.0).rz(90.0), |k| col(k, 2.2));
    k.on(at(-0.4, 0.36, 0.2).rx(75.0).ry(20.0), |k| leafblade(k, 1.2, SILVER.old(PATINA, 0.4), SILVER));
    rubble(k, 1.2, 3.4, 7, 0.55, old);
    k.ivy(0, 110, 0.45, GREEN, &|p, _| step(0.35, 0.6, noise(p * 0.8)) * 0.6);
    k.solid = Some(2.6);
}
/// Кошик із місячними яблуками й глечики.
fn prop1(k: &mut Kit) {
    k.lathe2(O, &[(0.3, 0.0), (0.42, 0.12), (0.46, 0.34), (0.5, 0.4), (0.4, 0.4), (0.36, 0.28)], 14, true, &|a, _| 1.0 + 0.03 * (a * TAU * 14.0).cos(), PLANK);
    for i in 0..9 {
        let a = i as f32 * 2.4;
        let r = 0.1 * (i as f32).sqrt();
        k.lathe(v(a.cos() * r, 0.34 + 0.05 * (3.0 - r * 10.0).max(0.0), a.sin() * r), &[(0.02, 0.0), (0.09, 0.04), (0.1, 0.1), (0.05, 0.17), (0.0, 0.15)], 7, s(BONE, 0.86, 0.9, 0.8).glow(0.06));
    }
    for (x, z, q) in [(0.72, 0.1, 1.0), (0.55, -0.45, 0.75)] {
        k.lathe(v(x, 0.0, z), &[(0.12 * q, 0.0), (0.24 * q, 0.2 * q), (0.22 * q, 0.42 * q), (0.09 * q, 0.6 * q), (0.09 * q, 0.7 * q), (0.14 * q, 0.76 * q)], 12, WHITE.tone(0.95));
        k.lathe(v(x, 0.0, z), &[(0.235 * q, 0.3 * q), (0.25 * q, 0.33 * q), (0.23 * q, 0.37 * q)], 12, SILVER);
    }
    k.solid = Some(0.6);
}
/// Лава з корінця.
fn prop2(k: &mut Kit) {
    k.bend(&[(v(-1.15, 0.5, 0.0), 0.05), (v(-0.6, 0.47, 0.03), 0.17), (v(0.4, 0.49, -0.02), 0.18), (v(1.15, 0.52, 0.0), 0.06)], 5, 7, BARK);
    k.bx(v(0.0, 0.62, 0.0), v(1.9, 0.07, 0.5), 0.02, PLANK);
    k.both(|k, _| {
        k.bend(&[(v(0.7, 0.55, 0.0), 0.11), (v(0.9, 0.2, 0.15), 0.08), (v(1.0, -0.08, 0.3), 0.05)], 3, 6, BARK);
        k.bend(&[(v(0.7, 0.55, 0.0), 0.11), (v(0.8, 0.2, -0.15), 0.08), (v(0.9, -0.08, -0.3), 0.05)], 3, 6, BARK);
        k.bend(&[(v(0.95, 0.6, -0.2), 0.06), (v(1.05, 1.0, -0.32), 0.05), (v(0.7, 1.25, -0.36), 0.04), (v(0.0, 1.32, -0.38), 0.035)], 4, 6, BARK);
    });
    k.on(at(0.0, 1.0, -0.36).s(0.45), |k| leafblade(k, 1.0, SILVER, SILVER));
    k.crown(v(1.0, 0.1, 0.25), v(0.25, 0.15, 0.2), 6, 0.35, GREEN);
    k.solid = Some(0.8);
}
/// Арфа, що стоїть у траві.
fn prop3(k: &mut Kit) {
    k.on(at(0.0, 0.0, 0.0).ry(12.0), |k| {
        k.bend(&[(v(-0.35, 0.05, 0.0), 0.09), (v(0.1, 0.12, 0.0), 0.1), (v(0.5, 0.8, 0.0), 0.07), (v(0.62, 1.5, 0.0), 0.05)], 5, 7, BARK);
        k.bend(&[(v(-0.35, 0.05, 0.0), 0.08), (v(-0.5, 0.9, 0.0), 0.06), (v(-0.42, 1.65, 0.0), 0.055), (v(-0.15, 1.85, 0.0), 0.05), (v(0.2, 1.62, 0.0), 0.05), (v(0.62, 1.5, 0.0), 0.05), (v(0.78, 1.7, 0.0), 0.02)], 4, 7, WHITE);
        for i in 0..9 {
            let t = (i as f32 + 0.8) / 10.0;
            let top = v(lerp(-0.36, 0.55, t), lerp(1.72, 1.52, t), 0.0);
            let bot = v(lerp(-0.2, 0.52, t), lerp(0.14, 1.05, t.powf(1.2)), 0.0);
            k.rod(bot, top, 0.007, 3, SILVER.glow(0.12));
        }
        k.on(at(-0.42, 1.7, 0.0).s(0.35), |k| leafblade(k, 1.0, GOLD, GOLD));
        k.lathe(v(-0.1, -0.1, 0.0), &[(0.55, 0.0), (0.5, 0.16), (0.3, 0.2)], 9, PALE);
    });
    k.solid = Some(0.6);
}
/// Скеля коридору: мохові брили, білі корені, що їх обіймають.
fn rock(k: &mut Kit) {
    let m = s(ROCK, 0.56, 0.58, 0.56).old(MOSS, 0.75).var(0.08);
    for (x, z, w, h, d) in [(0.0, 0.0, 5.4, 9.5, 4.6), (-2.6, 0.6, 3.6, 6.0, 3.4), (2.5, 0.4, 3.8, 6.8, 3.6), (0.6, 1.8, 3.2, 3.6, 2.6)] {
        let q = k.d.r(0.88, 1.12);
        k.rock2(v(x + k.d.j(0.4), h * 0.28 * q, z), v(w, h * q, d) * 1.05, 2, 18, 0.45, m);
    }
    for i in 0..5 {
        // корені обіймають скелю згори донизу
        let x = -3.1 + 1.5 * i as f32 + k.d.j(0.4);
        let bend = k.d.r(1.0, 9.0);
        let pts: Vec<V> = (0..9).map(|j| {
            let y = 6.2 - 0.85 * j as f32;
            v(x + (y * 0.9 + bend).sin() * 0.5, y, 0.4)
        }).filter(|p| k.front(p.x, p.y).is_some()).collect();
        if pts.len() < 4 {
            continue;
        }
        let r0 = k.d.r(0.2, 0.32);
        let mut c: Vec<(V, f32)> = k.cling(&pts, 0.05).into_iter().enumerate().map(|(j, p)| (p, r0 * (1.0 - 0.05 * j as f32))).collect();
        let l = c[c.len() - 1].0;
        c.push((v(l.x + 0.3, -0.25, l.z + 1.1), r0 * 0.4));
        k.bend(&c, 2, 7, BARK);
    }
    k.ivy(0, 170, 0.75, GREEN, &|p, n| step(0.45, 0.65, noise(p * 0.45)) * 0.6 * (0.4 + n.y.max(0.0)));
    k.solid = Some(3.6);
}
fn tree(k: &mut Kit) {
    let h = k.d.r(8.0, 10.5);
    let tips = trunk(k, h, 0.5, 0.7, 6, BARK);
    for (p, _) in tips {
        let r = k.d.r(1.4, 2.1);
        k.crown(p, v(r, r * 0.66, r), 17, 1.5, LEAF);
    }
    k.solid = Some(0.8);
}
/// Висячий місток на 12 м уздовж Z між двома білими дугами.
fn bridge(k: &mut Kit) {
    let l = 6.0;
    let y = |z: f32| 0.35 + (z / l).powi(2) * 0.95;
    for sz in [1.0f32, -1.0] {
        k.on(at(0.0, 0.0, l * sz), |k| {
            k.both(|k, _| k.bend(&[(v(1.35, -0.2, 0.0), 0.2), (v(1.25, 1.6, 0.0), 0.14), (v(0.95, 2.9, 0.0), 0.11), (v(0.0, 3.5, 0.0), 0.08)], 4, 7, WHITE));
            k.bx(v(0.0, 0.6, 0.4 * sz), v(2.3, 1.4, 1.0), 0.08, PALE);
            k.on(at(0.0, 3.3, 0.0), |k| leafblade(k, 0.9, SILVER, SILVER));
        });
    }
    for i in 0..34 {
        let z = -l + 0.35 + (2.0 * l - 0.7) * i as f32 / 33.0;
        k.bx(v(k.d.j(0.03), y(z), z), v(1.7, 0.07, 0.29), 0.015, PLANK);
    }
    k.both(|k, _| {
        for (h, r) in [(0.0, 0.05), (1.0, 0.04)] {
            let p: Vec<(V, f32)> = (0..=14).map(|i| {
                let z = -l + 2.0 * l * i as f32 / 14.0;
                (v(0.86 + h * 0.12, y(z) + h * 0.95, z), r)
            }).collect();
            k.tube(&p, 5, BARK);
        }
        for i in 0..12 {
            let z = -l + 2.0 * l * (i as f32 + 0.5) / 12.0;
            k.rod(v(0.86, y(z), z), v(0.98, y(z) + 0.95, z), 0.022, 4, BARK);
        }
    });
    k.ivy(0, 90, 0.34, GREEN, &|p, _| step(0.45, 0.65, noise(p * 0.9)) * 0.5);
    k.solid = Some(0.0);
}
/// Арка Першого Листка: два велетенські стовбури сплітаються, між ними висить золотий листок.
fn m1(k: &mut Kit) {
    k.both(|k, sd| {
        for q in 0..3 {
            let ph = TAU * q as f32 / 3.0 + if sd > 0.0 { 0.0 } else { 1.0 };
            let p: Vec<(V, f32)> = (0..=16).map(|i| {
                let t = i as f32 / 16.0;
                let a = t * PI * 0.56;
                let c = v(6.2 * a.cos().signum() * a.cos().abs().powf(0.8), 14.2 * a.sin().powf(0.9), 0.0);
                let tw = ph + t * 6.0;
                let r = 0.75 * (1.0 - t * 0.6);
                (c + v(tw.cos() * r, tw.sin() * r * 0.4, tw.sin() * r * 1.15), 0.68 * (1.0 - t * 0.72) * (1.0 + 0.5 * (1.0 - t * 7.0).max(0.0)))
            }).collect();
            k.tube(&p, 10, BARK);
        }
        for i in 0..7 {
            let a = TAU * i as f32 / 7.0;
            let d = v(a.cos(), 0.0, a.sin());
            let c = v(6.2, 0.0, 0.0);
            k.bend(&[(c + d * 0.6 + UP * 1.9, 0.38), (c + d * 1.5 + UP * 0.6, 0.36), (c + d * 2.7 + UP * 0.1, 0.24), (c + d * 3.9 - UP * 0.3, 0.08)], 4, 7, BARK);
        }
        // пагони з листям, що тягнуться вгору
        for (t, l, a) in [(0.35f32, 3.2f32, 60.0f32), (0.5, 3.6, 75.0), (0.66, 3.4, 88.0), (0.82, 2.6, 96.0)] {
            let e = t * PI * 0.5;
            let c = v(6.2 * e.cos().max(0.0).powf(0.8), 14.2 * e.sin().powf(0.9), 0.0);
            let r = a.to_radians();
            let z = k.d.j(1.4);
            let tip = c + v(r.cos() * l, r.sin() * l, z);
            k.bend(&[(c, 0.26), (c.mix(tip, 0.5) + v(0.4, -0.2, 0.0), 0.16), (tip, 0.05)], 4, 6, BARK);
            k.crown(tip, v(1.9, 1.3, 1.9), 42, 1.5, LEAF);
            k.crown(c.mix(tip, 0.5), v(1.3, 0.8, 1.3), 18, 1.2, LEAF.tone(0.92));
        }
        k.post(6.2, 0.0, 1.9);
        k.crown(v(6.6, 0.4, 1.5), v(1.6, 0.5, 0.9), 14, 0.8, GREEN);
    });
    // Перший Листок
    k.on(at(0.0, 11.9, 0.0).rz(180.0).ry(16.0), |k| {
        leafblade(k, 6.4, GOLD.glow(0.1), GOLD.tone(1.2).glow(0.35));
        for i in 0..5 {
            let y = 1.2 + i as f32 * 0.95;
            k.both(|k, _| k.tube(&[(v(0.0, y, 0.33), 0.045), (v(1.35 - i as f32 * 0.17, y + 0.95, 0.1), 0.02)], 4, GOLD.tone(1.2).glow(0.35)));
        }
    });
    k.bend(&[(v(0.0, 14.2, 0.0), 0.2), (v(0.15, 13.2, 0.0), 0.12), (v(0.0, 11.9, 0.0), 0.09)], 4, 6, BARK);
    // коло білих плит
    k.round(12, 3.1, 15.0, |k, i| k.bx(v(0.0, 0.06, 0.0), v(1.35, 0.28, 0.9), 0.05, if i % 2 == 0 { WHITE } else { PALE }));
    k.lathe(O, &[(2.2, -0.2), (2.2, 0.18), (2.05, 0.24)], 20, WHITE);
    k.light(v(0.0, 7.0, 1.5), [1.0, 0.9, 0.55], 14.0);
    k.ivy(0, 200, 0.6, GREEN, &|p, _| step(9.0, 1.0, p.y) * step(0.4, 0.62, noise(p * 0.5)) * 0.7);
    k.solid = Some(0.0);
}
/// Кам'яна Лучниця з живим плющем: натягує лук без тятиви, у ногах корені.
fn m2(k: &mut Kit) {
    let st = PALE.tone(1.05).old(MOSS, 0.45);
    k.on(at(0.0, 0.0, 0.0), |k| {
        for i in 0..7 {
            let a = i as f32 * 0.9 + 0.4;
            let z = v(k.d.r(2.6, 3.6), k.d.r(1.6, 2.6), k.d.r(2.4, 3.2));
            k.rock2(v(a.cos() * 1.7, 0.45, a.sin() * 1.5), z, 2, 14, 0.2, s(ROCK, 0.6, 0.62, 0.6).old(MOSS, 0.7));
        }
    });
    k.on(at(0.0, 1.5, 0.0).ry(-38.0).s(6.6), |k| {
        let mut f = Fig::new(st, st.tone(0.94), st.tone(0.86));
        (f.girl, f.ears, f.cape, f.cell, f.hood) = (true, 0.0, true, 0.03, 1);
        // лівою тримає лук перед собою, правою тягне до щоки
        f.la = Some((v(0.24, 1.47, 0.28), v(0.2, 1.52, 0.6)));
        f.ra = Some((v(-0.42, 1.5, -0.05), v(-0.13, 1.56, 0.2)));
        f.make(k, &plain);
        let bow = [(-0.95f32, 0.2f32), (-0.78, 0.45), (-0.4, 0.57), (0.0, 0.6), (0.4, 0.57), (0.78, 0.45), (0.95, 0.2)];
        let p: Vec<(V, f32)> = bow.iter().enumerate().map(|(i, (y, z))| (v(0.2, 1.52 + y, *z), if i == 3 { 0.036 } else { 0.028 - 0.006 * (i as f32 - 3.0).abs() })).collect();
        k.bend(&p, 4, 7, SILVER.old(PATINA, 0.35));
        let h = v(-0.11, 1.56, 0.22);
        for e in [v(0.2, 0.57, 0.2), v(0.2, 2.47, 0.2)] {
            k.rod(e, h, 0.005, 4, LIGHT);
        }
        k.rod(h, v(0.28, 1.53, 0.98), 0.011, 6, LIGHT.glow(0.55));
        k.on(T::aim(v(0.28, 1.53, 0.94), v(0.39, -0.02, 0.76), UP).s(0.26), |k| leafblade(k, 1.0, LIGHT.glow(0.6), LIGHT));
        // сагайдак
        k.on(at(-0.06, 1.0, -0.19).rz(18.0), |k| {
            k.lathe(O, &[(0.045, 0.0), (0.06, 0.45)], 8, st.tone(0.8));
            for q in 0..4 {
                k.rod(v(-0.02 + 0.015 * q as f32, 0.4, 0.0), v(-0.03 + 0.02 * q as f32, 0.62, 0.01), 0.006, 4, SILVER);
            }
        });
        k.light(v(0.4, 1.55, 1.1), GLOWC, 9.0);
    });
    k.ivy(0, 230, 0.62, GREEN, &|p, _| step(11.0, 2.0, p.y) * step(0.42, 0.6, noise(p * 0.55 + v(3.0, 0.0, 0.0))));
    // живі стебла по камені
    for i in 0..5 {
        let a = i as f32 * 1.3;
        let p: Vec<(V, f32)> = (0..=8).map(|j| {
            let t = j as f32 / 8.0;
            let q = a + t * 3.4;
            let r = lerp(3.3, 1.75, t.powf(0.45)) - t * 0.45;
            (v(q.cos() * r, t * 9.4, q.sin() * r * 0.92), 0.12 * (1.0 - t * 0.8))
        }).collect();
        // стебло лежить на камені, листя росте вздовж нього
        k.tube(&p, 5, s(WOOD, 0.4, 0.36, 0.26).old(MOSS, 0.4));
        for (c, _) in Kit::curve(&p, 7) {
            let out = v(c.x, 0.15, c.z).unit();
            for _ in 0..2 {
                let off = v(k.d.j(0.28), k.d.j(0.28), k.d.j(0.28));
                let (sz, cell) = (k.d.r(0.55, 0.95), k.d.n(4));
                k.leaf(c + out * 0.12 + off, out, sz, cell, GREEN.tone(1.15));
            }
        }
    }
    k.solid = Some(3.0);
}
/// Коло сонних оленів: сім кам'яних оленів лежать довкола світляного каменя, з рогів росте листя.
fn m3(k: &mut Kit) {
    let st = WHITE.old(MOSS, 0.5).tone(0.96);
    for i in 0..6 {
        let a = 60.0 * i as f32 + k.d.j(6.0);
        let q = k.d.r(2.1, 2.5);
        let flip = if i % 2 == 0 { 1.0 } else { -1.0 };
        k.on(ID.ry(a).go(0.0, 0.0, 6.9).ry(90.0 + k.d.j(12.0)).s3(q * flip, q, q), |k| deer(k, st));
    }
    k.lathe(O, &[(2.6, -0.3), (2.6, 0.12), (2.35, 0.2), (2.35, 0.42), (2.15, 0.46)], 20, WHITE);
    k.lathe(O, &[(1.0, 0.4), (0.8, 0.7), (1.35, 1.3), (1.45, 1.42), (1.2, 1.4), (0.9, 1.25)], 16, WHITE);
    k.gems(v(0.0, 1.25, 0.0), 0.8, 2.6, 6, s(GLASS, 0.62, 0.95, 0.85).glow(0.42));
    k.light(v(0.0, 2.6, 0.0), GLOWC, 13.0);
    k.round(16, 10.2, 11.0, |k, i| {
        let h = [1.1, 0.7, 1.5, 0.9][i % 4];
        k.rock2(v(0.0, h * 0.35, 0.0), v(0.8, h * 1.3, 0.7), 1, 9, 0.4, PALE.kind(ROCK).old(MOSS, 0.7));
    });
    k.solid = Some(2.5);
}
/// Олень, що спить згорнувшись: тулуб уздовж X, голова на боці.
fn deer(k: &mut Kit, m: S) {
    let f = |p: V| {
        let mut c = Clay::new(m);
        c = c.add(ell(p, v(-0.1, 0.42, 0.0), v(0.86, 0.42, 0.44)), 0.0, m);
        c = c.add(ell(p, v(-0.62, 0.46, 0.0), v(0.42, 0.44, 0.46)), 0.15, m);
        c = c.add(ell(p, v(0.5, 0.52, 0.02), v(0.36, 0.42, 0.38)), 0.15, m);
        // шия дугою назад, голова лежить на передніх ногах
        c = c.add(cap(p, v(0.68, 0.7, 0.05), v(1.05, 1.05, 0.2), 0.25, 0.17), 0.16, m);
        c = c.add(cap(p, v(1.05, 1.05, 0.2), v(1.12, 0.9, 0.52), 0.17, 0.13), 0.1, m);
        c = c.add(cap(p, v(1.12, 0.92, 0.5), v(1.06, 0.62, 0.86), 0.145, 0.07), 0.08, m);
        for sx in [-1.0f32, 1.0] {
            c = c.add(cap(p, v(1.12 + 0.11 * sx, 1.02, 0.46), v(1.12 + 0.33 * sx, 1.1, 0.34), 0.055, 0.02), 0.03, m);
            c = c.cut(cap(p, v(1.09 + 0.13 * sx, 0.84, 0.66), v(1.08 + 0.12 * sx, 0.8, 0.72), 0.018, 0.018), 0.01);
        }
        // підібгані ноги
        c = c.add(cap(p, v(0.55, 0.3, 0.3), v(1.02, 0.13, 0.5), 0.13, 0.08), 0.08, m);
        c = c.add(cap(p, v(1.02, 0.13, 0.5), v(0.5, 0.09, 0.62), 0.075, 0.05), 0.03, m);
        c = c.add(cap(p, v(0.6, 0.28, -0.26), v(1.15, 0.12, -0.2), 0.12, 0.07), 0.08, m);
        c = c.add(cap(p, v(-0.72, 0.36, 0.3), v(-0.1, 0.16, 0.58), 0.22, 0.1), 0.1, m);
        c = c.add(cap(p, v(-0.1, 0.16, 0.58), v(-0.72, 0.08, 0.68), 0.09, 0.05), 0.04, m);
        c = c.add(ell(p, v(-1.02, 0.55, 0.0), v(0.13, 0.17, 0.1)), 0.05, m);
        c
    };
    k.sculpt(v(-1.25, -0.05, -0.6), v(1.6, 1.45, 1.05), 0.082, &f);
    for sx in [-1.0f32, 1.0] {
        let b = v(1.12 + 0.07 * sx, 1.06, 0.42);
        let p = [b, b + v(0.14 * sx, 0.3, -0.2), b + v(0.42 * sx, 0.62, -0.3), b + v(0.4 * sx, 1.05, -0.2)];
        horn(k, &p, 0.045, 5, SILVER.old(PATINA, 0.25));
        for (i, d) in [(1, v(0.05 * sx, 0.3, 0.16)), (2, v(0.26 * sx, 0.24, 0.1)), (2, v(-0.02 * sx, 0.2, -0.24))] {
            k.tube(&[(p[i], 0.028), (p[i] + d, 0.007)], 4, SILVER.old(PATINA, 0.25));
        }
        k.crown(p[3], v(0.22, 0.16, 0.22), 4, 0.32, LEAF);
    }
}
/// Дзеркальне озеро: чаша води, крізь яку спускаються білі сходи; дуги над берегом.
fn m4(k: &mut Kit) {
    let r = 8.6;
    // берег
    k.lathe2(O, &[(r + 1.7, -0.4), (r + 1.6, 0.1), (r + 0.9, 0.62), (r + 0.1, 0.72), (r - 0.05, 0.55)], 40, true, &|a, _| 1.0 + 0.02 * (a * TAU * 5.0).sin(), WHITE);
    // дзеркало: коло води з вирізом-рукавом для сходів
    let n = 48;
    let w = s(WATER, 0.3, 0.44, 0.5).glow(0.02).var(0.0);
    let (hw, zc) = (2.0f32, 0.6f32);
    let rim = |i: usize| {
        let a = TAU * i as f32 / n as f32;
        v(a.sin() * r, 0.62, a.cos() * r)
    };
    let c = v(0.0, 0.62, zc);
    for i in 0..n {
        let (a, b) = (rim(i), rim(i + 1));
        let q = (a + b) * 0.5;
        if q.z > zc {
            if q.x.abs() < hw {
                continue;
            }
            // обабіч сходів вода сягає лише до щік
            let sd = q.x.signum();
            let f = |p: V| v(sd * (p.x * sd).max(hw), p.y, p.z);
            k.tri(v(sd * hw, 0.62, zc), f(a), f(b), w);
        } else {
            k.tri(c, a, b, w);
        }
    }
    // сходи йдуть униз між білими щоками; дно рукава тоне в бірюзовому світлі
    k.quad(v(-hw, -0.02, r), v(hw, -0.02, r), v(hw, -0.02, zc), v(-hw, -0.02, zc), s(GLOW, 0.25, 0.75, 0.78).glow(0.3));
    let st = 12;
    for i in 0..st {
        let t = i as f32 / st as f32;
        let z = r + 1.1 - i as f32 * 0.62;
        let y = 0.6 - 0.6 * t;
        k.bx(v(0.0, y - 0.35, z), v(hw * 2.0, 0.7, 0.64), 0.03, WHITE.mix(s(STONE, 0.3, 0.72, 0.74), t).glow(t * 0.3));
    }
    k.on(at(0.0, 0.0, zc), |k| {
        // арочний отвір, куди веде останній східець
        k.bx(v(0.0, 0.7, -0.35), v(hw * 2.0 + 1.0, 1.4, 0.5), 0.06, WHITE);
        k.on(at(0.0, 0.0, -0.05), |k| k.strip(&{ let mut p = arch_line(2.6, 0.75, 10, 0.3, 0.3); p.insert(0, (1.6, 0.0)); p.push((-1.6, 0.0)); p }, &{ let mut p = arch_line(2.6, 0.75, 10, 0.3, 0.0); p.insert(0, (1.3, 0.0)); p.push((-1.3, 0.0)); p }, -0.6, 0.12, false, WHITE));
        let q: Vec<V> = { let mut p = arch_line(2.6, 0.75, 10, 0.3, 0.0); p.insert(0, (1.3, 0.0)); p.push((-1.3, 0.0)); p }.iter().map(|q| v(q.0, q.1, 0.0)).collect();
        k.poly(&q, s(GLOW, 0.55, 0.98, 0.95).glow(0.55));
        k.on(at(0.0, 2.1, 0.05), |k| leafblade(k, 1.1, SILVER, GOLD));
    });
    k.both(|k, _| {
        k.beam(v(hw + 0.18, 0.55, r + 1.4), v(hw + 0.18, 0.55, zc - 0.3), 0.36, 0.5, 0.05, WHITE);
        for i in 0..4 {
            let z = r + 1.0 - 2.4 * i as f32;
            k.lathe(v(hw + 0.18, 0.78, z), &[(0.24, 0.0), (0.18, 0.3), (0.3, 0.42), (0.1, 0.5)], 8, WHITE);
            k.gem(v(hw + 0.18, 1.2, z), UP, 0.13, 0.6, 6, LIGHT.kind(GLASS));
        }
    });
    k.light(v(0.0, 1.2, 3.0), [0.5, 0.95, 1.0], 9.0);
    // велика дуга, що тоне у воді й «замикається» відбиттям у коло
    k.on(at(0.0, 0.5, -2.2), |k| {
        for (big, rr, m) in [(5.6, 0.42, WHITE), (4.95, 0.1, SILVER)] {
            let p: Vec<(V, f32)> = (0..=26).map(|i| {
                let a = PI * i as f32 / 26.0;
                (v(a.cos() * big, a.sin() * big, 0.0), rr * (0.75 + 0.25 * a.sin()))
            }).collect();
            k.tube(&p, 9, m);
        }
        for i in 1..12 {
            let a = 180.0 * i as f32 / 12.0;
            k.on(ID.rz(a - 90.0).go(0.0, 5.9, 0.0).s(1.0 + 0.5 * a.to_radians().sin()), |k| leafblade(k, 1.0, SILVER, GOLD));
        }
        k.on(at(0.0, 5.0, 0.0).rz(180.0), |k| leafblade(k, 1.5, GOLD.glow(0.15), GOLD.glow(0.3)));
        k.light(v(0.0, 4.0, 0.6), GLOWC, 11.0);
    });
    k.round(9, r + 0.75, 62.0, |k, i| {
        if i % 9 < 7 {
            let q = k.d.r(0.5, 1.0);
            k.rock2(v(0.2, 0.5, 0.0), v(1.4, 1.1, 1.1) * q, 1, 10, 0.0, PALE.kind(ROCK).old(MOSS, 0.7));
            k.crown(v(-0.7, 0.55, 0.1), v(0.7, 0.35, 0.5), 8, 0.6, if i % 2 == 0 { GREEN } else { LEAF });
        }
    });
    k.solid = Some(r + 0.6);
}
