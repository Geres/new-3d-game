//! Спільні заготовки: постаті, черепи, крила, вікна, дахи, дерева.
use super::kit::*;

/// Рукав: лікоть і кисть (плече ставиться саме).
pub type Arm = Option<(V, V)>;
/// Кам'яна постать зростом 1,8 м лицем до +Z.
pub struct Fig {
    pub robe: bool,
    /// ширина плечей і стану
    pub wide: f32,
    /// 0 волосся, 1 каптур, 2 шолом, 3 лисий
    pub hood: u8,
    pub ears: f32,
    pub beard: f32,
    pub girl: bool,
    pub cape: bool,
    pub la: Arm,
    pub ra: Arm,
    /// нахил голови вперед і вбік
    pub nod: f32,
    pub tilt: f32,
    pub head: f32,
    pub cell: f32,
    pub skin: S,
    pub cloth: S,
    pub trim: S,
}
impl Fig {
    pub fn new(skin: S, cloth: S, trim: S) -> Fig {
        Fig { robe: true, wide: 1.0, hood: 0, ears: 0.0, beard: 0.0, girl: false, cape: false, la: None, ra: None, nod: 0.0, tilt: 0.0, head: 1.22, cell: 0.055, skin, cloth, trim }
    }
    /// Ліпить постать; `more` дозволяє доліпити або вирізати ще щось.
    pub fn make(&self, k: &mut Kit, more: &dyn Fn(V, Clay) -> Clay) {
        let f = self;
        let w = f.wide;
        let hs = f.head;
        let (sn, cn) = f.nod.to_radians().sin_cos();
        let (st, ct) = f.tilt.to_radians().sin_cos();
        let neck = v(0.0, 1.53, 0.0);
        let sh = v(0.185 * w, 1.42, 0.0);
        let bust = if f.girl { 0.05 } else { 0.0 };
        let body = |p: V, face: bool| -> Clay {
            let mut c = Clay::new(f.cloth);
            if !face {
            let a = p.z.atan2(p.x);
            if f.robe {
                let t = (p.y / 1.0).clamp(0.0, 1.0);
                let fold = ((a * 8.0 + (p.y * 3.0).sin() * 0.6).sin() * 0.026 + (a * 19.0 + p.y * 2.0).sin() * 0.008) * (1.0 - t).powf(0.7);
                let r = lerp(0.37, 0.15, t.powf(0.62)) * (0.75 + 0.25 * w) + fold;
                let d = ((v(p.x, 0.0, p.z * 1.12).len() - r) * 0.8).max(-p.y - 0.02).max(p.y - 1.04);
                c = c.add(d, 0.0, f.cloth);
            } else {
                for sx in [-1.0f32, 1.0] {
                    let (hip, kn, ft) = (v(0.09 * sx * w, 0.92, 0.0), v(0.115 * sx * w, 0.5, 0.03), v(0.13 * sx * w, 0.08, -0.01));
                    c = c.add(cap(p, hip, kn, 0.1 * w, 0.075 * w), 0.05, f.cloth);
                    c = c.add(cap(p, kn, ft, 0.082 * w, 0.06 * w), 0.03, f.trim);
                    c = c.add(cap(p, v(ft.x, 0.045, 0.0), v(ft.x + 0.02 * sx, 0.04, 0.15), 0.065 * w, 0.05 * w), 0.05, f.trim);
                }
                // поли каптана
                let t = ((p.y - 0.58) / 0.45).clamp(0.0, 1.0);
                let r = lerp(0.235, 0.155, t) * w + (a * 9.0).sin() * 0.012 * (1.0 - t);
                c = c.add(((v(p.x, 0.0, p.z * 1.25).len() - r) * 0.8).max(0.58 - p.y).max(p.y - 1.05), 0.02, f.cloth);
            }
            // стан, груди, пояс
            c = c.add(ell(p, v(0.0, 1.24, 0.0), v(0.165 * w, 0.26, 0.115 * (0.6 + 0.4 * w))), 0.08, f.cloth);
            if f.girl {
                for sx in [-1.0, 1.0] {
                    c = c.add((p - v(0.065 * sx, 1.3, 0.075 + bust * 0.4)).len() - 0.066, 0.05, f.cloth);
                }
            }
            c = c.add(cap(p, v(-sh.x * 0.8, 1.42, 0.0), v(sh.x * 0.8, 1.42, 0.0), 0.085, 0.085), 0.06, f.cloth);
            c = c.add((cube(p, v(0.0, 1.03, 0.0), v(0.165 * w, 0.032, 0.125 * w), 0.03)).max(-1.0), 0.015, f.trim);
            for (sx, arm) in [(1.0f32, f.la), (-1.0, f.ra)] {
                let s = v(sh.x * sx, sh.y, sh.z);
                let (e, h) = arm.unwrap_or((v(0.24 * w * sx, 1.14, 0.0), v(0.1 * sx, 1.0, 0.16)));
                c = c.add(cap(p, s, e, 0.068 * w, 0.056 * w), 0.05, f.cloth);
                c = c.add(cap(p, e, e.mix(h, 0.82), 0.054 * w, if f.robe { 0.07 } else { 0.045 * w }), 0.03, f.cloth);
                c = c.add(ell(p, h, v(0.042, 0.048, 0.042) * w.sqrt()), 0.02, f.skin);
                if f.hood == 2 {
                    c = c.add(ell(p, s + v(0.03 * sx, 0.03, 0.0), v(0.1, 0.085, 0.1) * w), 0.015, f.trim);
                }
            }
            if f.cape {
                let t = ((1.45 - p.y) / 1.45).clamp(0.0, 1.0);
                let r = lerp(0.19, 0.46, t) * (0.6 + 0.4 * w) + ((a * 11.0).sin() * 0.03) * t;
                let l = v(p.x, 0.0, p.z * 1.1).len();
                let d = (l - r).max(p.z + 0.03 + p.x.abs() * 0.12).max(p.y - 1.47).max(0.02 - p.y);
                c = c.add(d * 0.8, 0.03, f.trim);
            }
            }
            if !face {
                // під головою лишається тільки шия
                c = c.add(cap(p, v(0.0, 1.42, -0.01), neck + v(0.0, 0.05 * hs, 0.0), 0.06 * hs, 0.05 * hs), 0.05, f.skin);
                return more(p, c);
            }
            // голова у власній системі, ліпиться вдвічі дрібніше
            let q = p - neck;
            let q = v(q.x * ct + q.y * st, -q.x * st + q.y * ct, q.z);
            let q = v(q.x, q.y * cn + q.z * sn, -q.y * sn + q.z * cn) / hs;
            let mut h = Clay::new(f.skin);
            h = h.add(cap(q, v(0.0, -0.1, -0.01), v(0.0, 0.05, 0.0), 0.05, 0.048), 0.0, f.skin);
            h = h.add(ell(q, v(0.0, 0.17, -0.012), v(0.082, 0.105, 0.1)), 0.02, f.skin);
            h = h.add(ell(q, v(0.0, 0.105, 0.03), v(0.055, 0.07, 0.062)), 0.04, f.skin);
            for sx in [-1.0, 1.0] {
                h = h.cut(ell(q, v(0.034 * sx, 0.158, 0.1), v(0.022, 0.013, 0.022)), 0.012);
                if f.ears > 0.0 {
                    h = h.add(cap(q, v(0.078 * sx, 0.15, -0.005), v((0.082 + 0.05 * f.ears) * sx, 0.17 + 0.1 * f.ears, -0.05), 0.022, 0.006), 0.012, f.skin);
                }
            }
            h = h.add(cap(q, v(0.0, 0.17, 0.088), v(0.0, 0.12, 0.112), 0.01, 0.017), 0.016, f.skin);
            h = h.cut(ell(q, v(0.0, 0.082, 0.094), v(0.026, 0.005, 0.012)), 0.006);
            if f.beard > 0.0 {
                let l = f.beard;
                let wv = (q.x * 90.0).sin() * 0.006 + (q.y * 60.0 + q.x * 30.0).sin() * 0.004;
                h = h.add(ell(q, v(0.0, 0.06 - 0.12 * l, 0.075), v(0.07, 0.1 + 0.14 * l, 0.05)) + wv, 0.03, f.trim);
                for sx in [-1.0, 1.0] {
                    h = h.add(cap(q, v(0.008 * sx, 0.1, 0.108), v(0.055 * sx, 0.06, 0.1), 0.014, 0.008), 0.008, f.trim);
                }
            }
            match f.hood {
                0 => {
                    let wv = (q.x * 70.0).sin() * 0.005 + (q.z * 60.0).sin() * 0.003;
                    let cap_ = ell(q, v(0.0, 0.185, -0.022), v(0.096, 0.112, 0.112)).max((q.z - 0.045) - (q.y - 0.19) * 0.6);
                    h = h.add(cap_ + wv, 0.01, f.trim);
                    if f.girl || f.ears > 0.0 {
                        h = h.add(cap(q, v(0.0, 0.16, -0.08), v(0.0, -0.28, -0.13), 0.075, 0.045) + wv, 0.04, f.trim);
                    }
                }
                1 => {
                    let o = ell(q, v(0.0, 0.165, -0.02), v(0.136, 0.172, 0.158));
                    let i = ell(q, v(0.0, 0.14, 0.06), v(0.084, 0.125, 0.14));
                    h = h.add(o.max(-i), 0.02, f.cloth);
                    h = h.add(cap(q, v(0.0, 0.29, -0.04), v(0.0, 0.2, -0.2), 0.05, 0.02), 0.06, f.cloth);
                    h = h.add(ell(q, v(0.0, -0.05, -0.01), v(0.17, 0.08, 0.14)), 0.04, f.cloth);
                }
                2 => {
                    let o = ell(q, v(0.0, 0.18, -0.005), v(0.11, 0.135, 0.125));
                    let o = o.max(-cube(q, v(0.0, 0.1, 0.13), v(0.05, 0.065, 0.06), 0.01));
                    h = h.add(o, 0.0, f.trim);
                    h = h.add(cap(q, v(0.0, 0.21, 0.115), v(0.0, 0.12, 0.128), 0.011, 0.012), 0.004, f.trim);
                    h = h.add(cube(q, v(0.0, 0.31, -0.03), v(0.011, 0.045, 0.12), 0.01), 0.01, f.trim);
                }
                _ => {}
            }
            c = c.add(h.d * hs, 0.0, h.m);
            more(p, c)
        };
        k.sculpt(v(-0.75, -0.05, -0.65), v(0.75, 2.1, 0.8), f.cell, &|p| body(p, false));
        let (lo, hi) = (if f.hood != 1 && (f.girl || f.ears > 0.0) { 0.36 } else { 0.16 + 0.12 * f.beard }, 0.42);
        k.sculpt(neck + v(-0.27, -lo, -0.32) * hs, neck + v(0.27, hi, 0.24) * hs, f.cell * 0.58, &|p| body(p, true));
    }
}
pub fn plain(_: V, c: Clay) -> Clay {
    c
}

/// Череп завширшки ~1,5, заввишки ~1,9 (зі щелепою), лицем до +Z, низ щелепи в нулі.
pub fn skull(k: &mut Kit, cell: f32, jaw: f32, m: S) {
    let dark = m.tone(0.22);
    let f = |p: V| {
        let q = v(p.x.abs(), p.y, p.z);
        let mut c = Clay::new(m);
        c = c.add(ell(q, v(0.0, 1.25, -0.12), v(0.66, 0.6, 0.78)), 0.0, m);
        c = c.add(ell(q, v(0.0, 0.92, 0.42), v(0.4, 0.42, 0.36)), 0.2, m);
        // надбрів'я й вилиці
        c = c.add(cap(q, v(0.06, 1.17, 0.66), v(0.46, 1.22, 0.42), 0.11, 0.09), 0.1, m);
        c = c.add(cap(q, v(0.26, 0.8, 0.6), v(0.56, 0.86, 0.12), 0.1, 0.07), 0.08, m);
        c = c.add(cube(q, v(0.0, 0.6, 0.5), v(0.3, 0.14, 0.24), 0.1), 0.12, m);
        c = c.cutm(ell(q, v(0.3, 1.0, 0.7), v(0.155, 0.145, 0.24)), 0.04, dark);
        c = c.cutm(ell(q, v(0.05 + (0.86 - p.y).max(0.0) * 0.12, 0.76, 0.8), v(0.05, 0.12, 0.15)), 0.02, dark);
        // зуби
        let t = 0.03 * (q.x * 34.0).cos();
        c = c.add(cube(q, v(0.0, 0.46, 0.6), v(0.25, 0.09, 0.1), 0.04) - t, 0.02, m.tone(1.12));
        if jaw >= 0.0 {
            let o = v(q.x, q.y + jaw * (0.4 + 0.5 * (q.z + 0.1).max(0.0)), q.z);
            c = c.add(cap(o, v(0.0, 0.14, 0.64), v(0.3, 0.18, 0.5), 0.11, 0.1), 0.06, m);
            c = c.add(cap(o, v(0.3, 0.18, 0.5), v(0.5, 0.35, -0.05), 0.1, 0.09), 0.06, m);
            c = c.add(cap(o, v(0.5, 0.35, -0.05), v(0.52, 0.8, -0.1), 0.09, 0.07), 0.06, m);
            c = c.add(cube(o, v(0.0, 0.29, 0.62), v(0.22, 0.07, 0.07), 0.03) - t * 0.8, 0.02, m.tone(1.12));
        }
        c
    };
    k.sculpt(v(-0.85, -0.35 - jaw.max(0.0) * 0.5, -1.0), v(0.85, 1.95, 1.05), cell, &f);
}
/// Довга кістка з головками.
pub fn bone(k: &mut Kit, a: V, b: V, r: f32, m: S) {
    let d = b - a;
    let l = d.len();
    let u = d / l;
    k.tube(&[(a - u * r * 0.6, r * 0.7), (a, r * 1.55), (a + u * (r * 1.6), r * 1.15), (a + u * (l * 0.5), r * 0.78), (b - u * (r * 1.6), r * 1.1), (b, r * 1.6), (b + u * r * 0.6, r * 0.8)], 7, m);
}
/// Ребро або бивень: крива, що звужується.
pub fn horn(k: &mut Kit, p: &[V], r: f32, n: usize, m: S) {
    let l = p.len() - 1;
    let q: Vec<(V, f32)> = p.iter().enumerate().map(|(i, p)| (*p, r * (1.0 - i as f32 / l as f32 * 0.93))).collect();
    k.bend(&q, 4, n, m);
}
/// Крило: кістка вгорі й три ряди пір'я. Росте від нуля в бік +X, пір'я вниз. `open` 0..1 розкриття.
pub fn wing(k: &mut Kit, len: f32, open: f32, m: S, tip: S) {
    let sh = v(0.0, 0.0, 0.0);
    let el = v(len * 0.3, len * lerp(0.12, 0.34, open), -len * 0.06);
    let ha = v(len * lerp(0.42, 0.74, open), len * lerp(0.25, 0.5, open), -len * 0.03);
    let en = v(len * lerp(0.5, 0.98, open), len * lerp(0.2, 0.46, open), 0.0);
    k.bend(&[(sh, len * 0.045), (el, len * 0.04), (ha, len * 0.034), (en, len * 0.012)], 4, 7, m);
    let arm = Kit::curve(&[(sh, 0.0), (el, 0.0), (ha, 0.0), (en, 0.0)], 8);
    for (row, (cnt, l0, l1, z)) in [(13usize, 0.5f32, 0.82f32, 0.0f32), (11, 0.32, 0.45, 0.02), (9, 0.16, 0.2, 0.042)].into_iter().enumerate() {
        for i in 0..cnt {
            let t = (i as f32 + 0.5) / cnt as f32;
            let p = arm[((t * (arm.len() - 1) as f32) as usize).min(arm.len() - 1)].0;
            let l = len * lerp(l0, l1, t.powf(1.4)) * k.d.r(0.94, 1.05);
            // пера віялом: біля плеча вниз, на кінці вбік
            let a = lerp(-98.0, lerp(-80.0, -28.0, open), t.powf(1.3)) + k.d.j(2.0);
            let wd = len * lerp(0.062, 0.05, t);
            let c = m.mix(tip, (row == 0) as u8 as f32 * 0.6 + k.d.f() * 0.15);
            let zz = len * (z + 0.004 * (i % 2) as f32);
            k.on(at(p.x, p.y, p.z + zz).rz(a), |k| {
                k.slab(&[(0.0, -wd * 0.6), (l * 0.55, -wd * 0.85), (l * 0.9, -wd * 0.5), (l, wd * 0.15), (l * 0.8, wd * 0.8), (l * 0.3, wd * 0.8)], -len * 0.007, len * 0.007, 0.0, c);
            });
        }
    }
}
/// Дзвін: вухо в нулі, звисає вниз; висота h.
pub fn bell(k: &mut Kit, h: f32, m: S, tongue: bool) {
    let r = h * 0.52;
    k.lathe(v(0.0, -h * 1.12, 0.0), &[(r * 0.9, h * 0.02), (r * 1.04, 0.0), (r * 1.08, h * 0.07), (r * 0.92, h * 0.17), (r * 0.72, h * 0.4), (r * 0.62, h * 0.7), (r * 0.56, h * 0.86), (r * 0.36, h * 0.97), (r * 0.1, h)], 20, m);
    k.lathe(v(0.0, -h * 1.12, 0.0), &[(r * 0.74, h * 0.7), (r * 0.8, h * 0.72), (r * 0.72, h * 0.75)], 20, m.tone(1.2));
    k.lathe(v(0.0, -h * 1.12, 0.0), &[(r * 1.0, h * 0.2), (r * 1.03, h * 0.225), (r * 0.94, h * 0.25)], 20, m.tone(1.2));
    // темне нутро
    k.on(at(0.0, -h * 1.12, 0.0).s3(1.0, -1.0, 1.0), |k| k.lathe(O, &[(r * 0.94, -h * 0.015), (r * 0.6, -h * 0.4), (0.0, -h * 0.75)], 16, m.tone(0.25)));
    k.torus(v(0.0, -h * 0.07, 0.0), h * 0.1, h * 0.03, 10, 5, m);
    if tongue {
        k.rod(v(0.0, -h * 0.4, 0.0), v(0.0, -h * 1.15, 0.0), h * 0.025, 6, m.tone(0.5));
        k.lathe(v(0.0, -h * 1.28, 0.0), &[(0.0, 0.0), (h * 0.08, h * 0.06), (h * 0.07, h * 0.14), (0.0, h * 0.2)], 8, m.tone(0.5));
    }
}
/// Вікно на стіні (площина XY, лицем до +Z): `gothic` < 0 прямокутне. Лиштва, шибки, світло.
pub fn window(k: &mut Kit, w: f32, h: f32, gothic: f32, frame: S, pane: S) {
    let th = (w * 0.14).clamp(0.05, 0.16);
    let line = |off: f32| -> Vec<(f32, f32)> {
        if gothic < 0.0 {
            let a = w * 0.5 + off;
            vec![(a, -off), (a, h + off), (-a, h + off), (-a, -off)]
        } else {
            let mut p = arch_line(w, h - w * 0.5, 8, gothic, off);
            p.insert(0, (w * 0.5 + off, -off));
            p.push((-w * 0.5 - off, -off));
            p
        }
    };
    k.strip(&line(th), &line(0.0), -0.08, 0.1, true, frame);
    let p: Vec<V> = line(0.0).iter().map(|q| v(q.0, q.1, 0.025)).collect();
    let mid = v(0.0, h * 0.5, 0.025);
    for i in 0..p.len() {
        k.tri(mid, p[i], p[(i + 1) % p.len()], pane);
    }
    let b = th * 0.35;
    k.bx(v(0.0, h * 0.5, 0.05), v(b, h, 0.05), 0.0, frame.tone(0.8));
    for i in 1..(h / w * 1.6).round().max(2.0) as usize {
        let y = h * i as f32 / (h / w * 1.6).round().max(2.0);
        if y < h - w * 0.3 || gothic < 0.0 {
            k.bx(v(0.0, y, 0.045), v(w, b, 0.04), 0.0, frame.tone(0.8));
        }
    }
    k.stand(0.0, -th * 2.0, 0.07, w + th * 3.2, th, 0.3, 0.02, frame);
}
/// Двері з дощок і кутих смуг.
pub fn door(k: &mut Kit, w: f32, h: f32, gothic: f32, frame: S, wood: S, iron: S) {
    let th = 0.16;
    let ln = |off: f32| -> Vec<(f32, f32)> {
        if gothic < 0.0 {
            let a = w * 0.5 + off;
            vec![(a, 0.0), (a, h + off), (-a, h + off), (-a, 0.0)]
        } else {
            let mut p = arch_line(w, h - w * 0.5, 8, gothic, off);
            p.insert(0, (w * 0.5 + off, 0.0));
            p.push((-w * 0.5 - off, 0.0));
            p
        }
    };
    k.strip(&ln(th), &ln(0.0), -0.1, 0.16, false, frame);
    let n = (w / 0.24).round().max(3.0) as usize;
    let l = ln(0.0);
    let top = |x: f32| {
        // висота обрису над x
        for i in 1..l.len() - 1 {
            let (a, b) = (l[i], l[i + 1]);
            if (a.0 >= x) && (b.0 <= x) {
                return lerp(a.1, b.1, (a.0 - x) / (a.0 - b.0).max(1e-4));
            }
        }
        h
    };
    for i in 0..n {
        let (a, b) = (-w * 0.5 + w * i as f32 / n as f32, -w * 0.5 + w * (i + 1) as f32 / n as f32);
        let g = 0.012;
        let z = 0.03 + k.d.r(0.0, 0.015);
        let c = k.hue(wood);
        k.quad(v(a + g, 0.0, z), v(b - g, 0.0, z), v(b - g, top(b - g), z), v(a + g, top(a + g), z), c);
    }
    k.quad(v(-w * 0.5, 0.0, 0.0), v(w * 0.5, 0.0, 0.0), v(w * 0.5, h - w * 0.4, 0.0), v(-w * 0.5, h - w * 0.4, 0.0), wood.tone(0.2));
    for y in [h * 0.2, h * 0.62] {
        k.bx(v(0.0, y, 0.06), v(w * 0.94, 0.09, 0.03), 0.01, iron);
    }
    k.on(at(w * 0.32, h * 0.43, 0.09), |k| k.torus(O, 0.08, 0.016, 10, 5, iron.tone(1.3)));
}
/// Двосхилий дах рядами гонту: гребінь уздовж X; `w` довжина, `d` проліт, `h` висота, `over` звис.
pub fn gable(k: &mut Kit, w: f32, d: f32, h: f32, over: f32, rows: usize, m: S, sag: f32) {
    let hw = w * 0.5 + over;
    let hd = d * 0.5;
    let sl = v(0.0, h, -hd);
    let e0 = v(0.0, 0.0, hd) - sl.unit() * over;
    let n = v(0.0, hd, h).unit();
    for side in [1.0f32, -1.0] {
        k.on(if side > 0.0 { ID } else { ID.ry(180.0) }, |k| {
            for r in 0..rows {
                let (a, b) = (r as f32 / rows as f32, (r as f32 + 1.18) / rows as f32);
                let top = v(0.0, h, 0.0);
                let nx = (w / 0.9).clamp(4.0, 11.0) as usize;
                let th = 0.09 + 0.02 * k.d.f();
                let mm = k.hue(m);
                let mut x = -hw;
                for i in 0..nx {
                    let x1 = if i + 1 == nx { hw } else { -hw + 2.0 * hw * (i as f32 + 1.0 + k.d.j(0.25)) / nx as f32 };
                    let dip = |x: f32| UP * (-sag * (1.0 - (x / hw).powi(2)));
                    let lo = e0.mix(top, a) - sl.unit() * k.d.r(0.0, 0.07);
                    let hi = e0.mix(top, b.min(1.0));
                    let c = k.hue(S { var: m.var, ..mm });
                    let p = |x: f32, q: V, t: f32| v(x, q.y, q.z) + n * t + dip(x);
                    k.quad(p(x, lo, th), p(x1, lo, th), p(x1, hi, 0.02), p(x, hi, 0.02), c);
                    k.quad(p(x, lo, -0.02), p(x1, lo, -0.02), p(x1, lo, th), p(x, lo, th), c.tone(0.7));
                    x = x1;
                }
            }
            // спід звису й торці
            let (a, b) = (e0, v(0.0, h, 0.0));
            k.quad(v(hw, a.y, a.z), v(-hw, a.y, a.z), v(-hw, b.y, b.z), v(hw, b.y, b.z), m.tone(0.35));
        });
    }
    for x in [-hw, hw] {
        for z in [1.0f32, -1.0] {
            k.beam(v(x, e0.y, e0.z * z) + UP * 0.02, v(x, h + 0.06, 0.0), 0.2, 0.09, 0.0, s(WOOD, 0.28, 0.2, 0.14));
        }
    }
    k.beam(v(-hw - 0.05, h + 0.06, 0.0), v(hw + 0.05, h + 0.06, 0.0), 0.24, 0.16, 0.03, m.tone(0.8));
}
/// Гостроверхий дах башти: ряди гонту сходинками, `n` граней.
pub fn spire(k: &mut Kit, c: V, r: f32, h: f32, n: usize, rows: usize, pow: f32, m: S) {
    let mut p = vec![(r * 0.9, -0.02)];
    for i in 0..rows {
        let (a, b) = (i as f32 / rows as f32, (i + 1) as f32 / rows as f32);
        let q = |t: f32| r * (1.0 - t).powf(pow);
        p.push((q(a) + r * 0.035, h * a));
        p.push((q(b) + r * 0.012, h * b - h * 0.002));
    }
    k.lathe2(c, &p, n, false, &|_, _| 1.0, m);
}
/// Стовбур із кореневими лапами й гілками. Повертає кінці гілок (місце, товщина).
pub fn trunk(k: &mut Kit, h: f32, r: f32, lean: f32, limbs: usize, m: S) -> Vec<(V, f32)> {
    let mut l = vec![];
    let ph = k.d.r(0.0, TAU);
    let axis = |t: f32| v((t * 3.0 + ph).sin() * lean * t, h * t, (t * 2.3 + ph).cos() * lean * t);
    let p: Vec<(V, f32)> = (0..=10).map(|i| {
        let t = i as f32 / 10.0;
        (axis(t), r * (1.0 - t * 0.62) * (1.0 + 0.75 * (1.0 - t * 5.0).max(0.0).powi(2)))
    }).collect();
    k.tube(&p, 14, m);
    let roots = 7;
    for i in 0..roots {
        let a = ph + TAU * i as f32 / roots as f32 + k.d.j(0.25);
        let d = v(a.cos(), 0.0, a.sin());
        let q = k.d.r(1.9, 3.1) * r;
        let w = v(-d.z, 0.0, d.x) * (k.d.j(0.5) * r);
        k.bend(&[(d * (r * 0.45) + UP * (r * 1.9), r * 0.36), (d * (r * 1.15) + UP * (r * 0.62), r * 0.36), (d * (q * 0.75) + UP * (r * 0.14) + w, r * 0.25), (d * q - UP * (r * 0.25) + w * 1.6, r * 0.1)], 3, 6, m);
    }
    for i in 0..limbs {
        let t = lerp(0.5, 0.97, (i as f32 + 0.3) / limbs as f32);
        let a = ph + i as f32 * 2.4;
        let b = axis(t);
        let d = v(a.cos(), 0.0, a.sin());
        let len = h * k.d.r(0.3, 0.42) * (1.25 - t * 0.55);
        let rise = k.d.r(0.35, 0.65);
        let r0 = r * (1.0 - t * 0.62) * 0.55;
        let end = b + d * len + UP * (len * rise);
        let mid = b + d * (len * 0.5) + UP * (len * rise * 0.25);
        k.bend(&[(b - d * (r0 * 0.4), r0), (mid, r0 * 0.72), (end, r0 * 0.28)], 4, 7, m);
        for j in 0..2 {
            let q = mid.mix(end, 0.25 + 0.4 * j as f32);
            let a2 = a + if j == 0 { 0.8 } else { -0.8 } + k.d.j(0.2);
            let e = q + v(a2.cos(), k.d.r(0.4, 0.9), a2.sin()) * (len * 0.42);
            k.bend(&[(q, r0 * 0.45), (q.mix(e, 0.5) - UP * (len * 0.04), r0 * 0.3), (e, r0 * 0.12)], 2, 5, m);
            l.push((e, r0 * 0.12));
        }
        l.push((end, r0 * 0.28));
    }
    l.push((axis(1.0), r * 0.38));
    l
}
/// Уламки каміння довкола.
pub fn rubble(k: &mut Kit, r0: f32, r1: f32, n: usize, size: f32, m: S) {
    for _ in 0..n {
        let a = k.d.r(0.0, TAU);
        let r = k.d.r(r0, r1);
        let q = size * k.d.r(0.35, 1.0);
        let z = v(q * k.d.r(0.8, 1.4), q * k.d.r(0.55, 0.9), q);
        let c = v(a.cos() * r, z.y * 0.22, a.sin() * r);
        k.rock2(c, z, 1, 9, 0.0, m);
    }
}
/// Сходи: підіймаються в бік -Z від (0,0,0); ширина, сходинок, підйом і крок.
pub fn steps(k: &mut Kit, w: f32, n: usize, rise: f32, run: f32, bev: f32, m: S) {
    for i in 0..n {
        let y = rise * i as f32;
        k.bx(v(0.0, y + rise * 0.5 - 0.1, -run * (i as f32 + 0.5) - 0.06), v(w + k.d.j(0.04), rise + 0.2, run + 0.12), bev, m);
    }
}
impl Kit {
    /// Кільце, що лежить: радіус, висота, товщина.
    pub fn torus2(&mut self, big: f32, y: f32, r: f32, n: usize, m: S) {
        let p: Vec<(V, f32)> = (0..n).map(|i| {
            let a = TAU * i as f32 / n as f32;
            (v(a.sin() * big, y, a.cos() * big), r)
        }).collect();
        self.ringtube(&p, 5, m);
    }
}
