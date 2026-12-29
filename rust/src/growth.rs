//! Те, що росте й лежить у нових землях: велетенські дерева, світні гриби, бурульки каменю, кістяки, брухт, кораблі й мости.
//! Кожна річ складається один раз на насіння й далі множиться копіями.
use crate::art;
use crate::forge::{Forge, aim};
use crate::util::*;
use crate::wild::{Deck, Thing};
use godot::classes::base_material_3d::{BillboardMode, Flags};
use godot::classes::mesh::{ArrayType, PrimitiveType};
use godot::classes::*;
use godot::prelude::*;
use std::cell::RefCell;
use std::collections::HashMap;

thread_local!(static MADE: RefCell<HashMap<(String, u64), Thing>> = RefCell::new(HashMap::new()));
pub fn drop_all() {
    MADE.with(|m| m.borrow_mut().clear());
}
const UP: Vector3 = Vector3::UP;
fn grey(k: f32) -> Color {
    rgb(k, k, k)
}
/// Полярна точка на землі.
fn pol(a: f32, r: f32, y: f32) -> Vector3 {
    v3(a.cos() * r, y, a.sin() * r)
}
fn at(p: Vector3) -> Transform3D {
    xform(Basis::IDENTITY, p)
}
fn tilt(p: Vector3, axis: Vector3, a: f32) -> Transform3D {
    xform(Basis::from_axis_angle(axis.normalized(), a), p)
}
/// Крони: пухкі купки листя на заданих кулях.
fn leaves(f: &mut Forge, balls: &[(Vector3, f32)], n: usize, tint: Color, height: f32, out: &mut Gd<ArrayMesh>) {
    let mut v = vec![];
    let all: f32 = balls.iter().map(|b| b.1 * b.1).sum();
    for (c, r) in balls {
        let k = ((n as f32 * 2.2) * r * r / all).ceil() as usize;
        for _ in 0..k {
            let (a, h) = (f.d.next() * TAU, f.d.range(-0.75, 1.0));
            let w = (1.0 - h * h).sqrt();
            let p = *c + v3(a.cos() * w, h * 0.72, a.sin() * w) * (*r * f.d.range(0.72, 1.0));
            v.extend([p, p + v3(0.03, 0.0, 0.0), p + v3(0.0, 0.03, 0.0)]);
        }
    }
    let mut a = VarArray::new();
    a.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
    let ix: Vec<i32> = (0..v.len() as i32).collect();
    a.set(ArrayType::VERTEX.ord() as usize, &PackedVector3Array::from(v).to_variant());
    a.set(ArrayType::INDEX.ord() as usize, &PackedInt32Array::from(ix).to_variant());
    let mut m = ArrayMesh::new_gd();
    m.add_surface_from_arrays(PrimitiveType::TRIANGLES, &a);
    let mut s = shader("crown");
    s.set_shader_parameter("tex", &res::<Texture2D>("res://assets/nature/Crown.png").to_variant());
    s.set_shader_parameter("height", &height.to_variant());
    s.set_shader_parameter("sway", &0.05.to_variant());
    s.set_shader_parameter("tint", &tint.to_variant());
    crate::flora::crown(&m.upcast(), 0, n, false, &s, out);
}

/// Річ за назвою `@вид` або `@вид:різновид`.
pub fn grow(kind: &str, seed: u64) -> Thing {
    let key = (kind.to_string(), seed);
    if let Some(t) = MADE.with(|m| m.borrow().get(&key).cloned()) {
        return t;
    }
    let (what, way) = kind[1..].split_once(':').unwrap_or((&kind[1..], ""));
    let mut f = Forge::new(seed * 131 + what.len() as u64 * 7 + what.bytes().map(|b| b as u64).sum::<u64>());
    let mut lights = vec![];
    let mut late: Option<Box<dyn FnOnce(&mut Forge, &mut Gd<ArrayMesh>)>> = None;
    let solid = match what {
        "giant" => {
            // міряно в п'ятиметрових одиницях: копії ставлять із розміром 4-7
            let (bark, leaf) = match way {
                "gold" => (rgb(1.5, 1.42, 1.3), rgb(1.7, 1.35, 0.62)),
                "dark" => (rgb(0.34, 0.3, 0.4), rgb(0.5, 0.36, 0.8)),
                "dead" => (rgb(0.75, 0.72, 0.7), Color::WHITE),
                _ => (rgb(1.98, 2.0, 2.0), rgb(1.05, 1.42, 1.46)),
            };
            let lean = f.d.next() * TAU;
            let s = |t: f32| v3(lean.cos(), 0.0, lean.sin()) * (0.35 * t * t) + v3((t * 5.0).sin() * 0.10, t * 9.4, (t * 4.0 + 1.0).cos() * 0.10);
            let trunk: Vec<_> = (0..=9).map(|i| i as f32 / 9.0).map(|t| (s(t) - v3(0.0, 0.4 * (1.0 - t).powi(6), 0.0), 0.62 * (1.0 - t * 0.78) + 0.42 * (-t * 14.0).exp())).collect();
            f.tube("pale", &trunk, 14, 0.07, bark);
            let n = 6 + (f.d.next() * 3.0) as i32;
            for i in 0..n {
                let a = TAU * i as f32 / n as f32 + f.d.range(-0.25, 0.25);
                let l = f.d.range(1.2, 2.3);
                let bend = f.d.range(-0.5, 0.5);
                f.tube("pale", &[(pol(a, 0.32, 1.0), 0.17), (pol(a + bend * 0.15, 0.75, 0.42), 0.21), (pol(a + bend * 0.3, 1.0 + l * 0.35, 0.1), 0.16), (pol(a + bend * 0.7, 1.0 + l * 0.8, -0.06), 0.09), (pol(a + bend, 1.0 + l, -0.22), 0.03)], 7, 0.1, bark);
            }
            let mut balls = vec![];
            let m = 9;
            for i in 0..m {
                let t = 0.45 + 0.5 * i as f32 / m as f32;
                let a = i as f32 * 2.4 + f.d.next();
                let l = f.d.range(1.7, 3.1) * (1.25 - t * 0.55);
                let b = s(t);
                let e = b + pol(a, l, l * f.d.range(0.18, 0.5));
                f.tube("pale", &[(b, 0.24 * (1.2 - t)), (b + pol(a, l * 0.45, l * 0.10), 0.14 * (1.3 - t)), (e, 0.04)], 6, 0.08, bark);
                balls.push((e, f.d.range(0.95, 1.5)));
                balls.push((b + pol(a + 0.5, l * 0.6, l * 0.36), f.d.range(0.7, 1.1)));
            }
            balls.push((s(1.0) + v3(0.0, 0.3, 0.0), 1.5));
            if way != "dead" {
                late = Some(Box::new(move |f, out| leaves(f, &balls, 330, leaf, 10.0, out)));
            }
            0.86
        }
        "shroom" => {
            let (cap, glow) = match way {
                "blue" => (rgb(0.10, 0.22, 0.62), rgb(0.35, 0.8, 1.0)),
                "rose" => (rgb(0.52, 0.09, 0.36), rgb(1.0, 0.42, 0.85)),
                "teal" => (rgb(0.05, 0.40, 0.34), rgb(0.3, 1.0, 0.75)),
                _ => (rgb(0.32, 0.12, 0.60), rgb(0.72, 0.45, 1.0)),
            };
            let n = 1 + (f.d.next() * 3.0) as usize;
            for i in 0..n {
                let k = if i == 0 { 1.0 } else { f.d.range(0.35, 0.6) };
                let a = f.d.next() * TAU;
                let o = if i == 0 { Vector3::ZERO } else { pol(a, f.d.range(0.7, 1.3), 0.0) };
                let bow = pol(a, 0.32 * k, 0.0);
                let h = f.d.range(3.4, 4.4) * k;
                let w = f.d.range(1.5, 2.1) * k;
                f.tube("plain", &[(o - v3(0.0, 0.3, 0.0), 0.34 * k), (o + bow * 0.3 + v3(0.0, h * 0.35, 0.0), 0.21 * k), (o + bow * 0.7 + v3(0.0, h * 0.75, 0.0), 0.17 * k), (o + bow + v3(0.0, h, 0.0), 0.22 * k)], 9, 0.05, glow.lerp(grey(0.55), 0.72));
                // капелюшок: зверху шкіра, знизу світні пластинки
                let top = o + bow + v3(0.0, h - 0.15 * k, 0.0);
                let dome: Vec<_> = [(0.0, 1.0), (0.18, 0.97), (0.42, 0.82), (0.68, 0.52), (0.86, 0.2), (0.93, 0.0)].iter().map(|q| (top + v3(0.0, (q.0 as f32) * w * 0.62, 0.0), w * (q.1 as f32).max(0.03))).collect();
                f.tube("plain", &dome, 16, 0.03, cap);
                let seg = 18;
                for j in 0..seg {
                    let (a0, a1) = (TAU * j as f32 / seg as f32, TAU * (j + 1) as f32 / seg as f32);
                    let c = times(glow, if j % 2 == 0 { 0.62 } else { 0.34 }).with_alpha(1.0);
                    f.quad("glow", [top + pol(a0, w * 0.98, 0.0), top + pol(a1, w * 0.98, 0.0), top + pol(a1, 0.18 * k, 0.12 * k), top + pol(a0, 0.18 * k, 0.12 * k)], c);
                }
                for _ in 0..7 {
                    let (a, r) = (f.d.next() * TAU, f.d.range(0.25, 0.85));
                    let y = (1.0 - r * r).sqrt() * w * 0.60;
                    f.lump("glow", at(top + pol(a, w * r * 0.97, y)), v3(0.09 * w, 0.03 * w, 0.09 * w), 0.1, 6, times(glow, 0.34).with_alpha(1.0));
                }
                if i == 0 {
                    lights.push((top - v3(0.0, 0.5, 0.0), glow, 9.0));
                }
            }
            0.42
        }
        "stal" | "hang" => {
            let c = tone_of(way);
            let dn = what == "hang";
            for i in 0..4 {
                let k = if i == 0 { 1.0 } else { f.d.range(0.3, 0.65) };
                let o = if i == 0 { Vector3::ZERO } else { pol(f.d.next() * TAU, f.d.range(0.8, 1.5), 0.0) };
                let h = f.d.range(4.2, 6.4) * k * if dn { -1.35 } else { 1.0 };
                let r = f.d.range(0.75, 1.0) * k;
                let j = pol(f.d.next() * TAU, 0.18 * k, 0.0);
                let s = if dn { 0.6 } else { -0.6 };
                let mut l = vec![(o + v3(0.0, s, 0.0), r * 1.25), (o + v3(0.0, h * 0.12, 0.0), r * 0.92), (o + j + v3(0.0, h * 0.4, 0.0), r * 0.55), (o + j * 1.4 + v3(0.0, h * 0.72, 0.0), r * 0.27), (o + j + v3(0.0, h, 0.0), 0.03)];
                if dn {
                    l.reverse();
                }
                f.tube("rock", &l, 9, 0.16, c);
            }
            if dn { 0.0 } else { 1.1 }
        }
        "column" => {
            let c = tone_of(way);
            let h = 46.0;
            let l: Vec<_> = (0..=11).map(|i| {
                let t = i as f32 / 11.0;
                let r = 2.3 + 3.6 * ((t - 0.5).abs() * 2.0).powi(3) + f.d.range(-0.35, 0.35);
                (v3((t * 7.0).sin() * 0.7, t * h - 2.0, (t * 5.0).cos() * 0.7), r)
            }).collect();
            f.tube("rock", &l, 13, 0.13, c);
            3.6
        }
        "spire" => {
            // останець: пласти різної ширини й барви
            let c = tone_of(way);
            let n = 7 + (f.d.next() * 5.0) as i32;
            let (mut y0, mut r) = (-1.2, f.d.range(2.0, 2.9));
            let mut o = Vector3::ZERO;
            for i in 0..n {
                let h = f.d.range(0.9, 2.4);
                let k = f.d.range(0.72, 1.14);
                let hue = c * f.d.range(0.82, 1.16);
                let r1 = (r * k).max(0.7);
                f.tube("rock", &[(o + v3(0.0, y0, 0.0), r1 * 0.9), (o + v3(0.0, y0 + h * 0.25, 0.0), r1 * 1.04), (o + v3(0.0, y0 + h * 0.8, 0.0), r1), (o + v3(0.0, y0 + h, 0.0), r1 * 0.86)], 11, 0.12, hue.with_alpha(1.0));
                y0 += h * 0.96;
                r *= if i + 2 == n { 1.35 } else { 0.93 };
                o += pol(f.d.next() * TAU, 0.16, 0.0);
            }
            2.7
        }
        "crag" => {
            // скупчення гострих брил
            let c = tone_of(way);
            for i in 0..5 {
                let k = if i == 0 { 1.0 } else { f.d.range(0.35, 0.75) };
                let o = if i == 0 { Vector3::ZERO } else { pol(f.d.next() * TAU, f.d.range(1.3, 2.6), 0.0) };
                let b = Basis::from_axis_angle(pol(f.d.next() * TAU, 1.0, 0.0), f.d.range(0.05, 0.4)) * Basis::from_axis_angle(UP, f.d.next() * TAU);
                f.lump("rock", xform(b, o + v3(0.0, 1.5 * k, 0.0)), v3(1.7 * k, f.d.range(2.6, 4.2) * k, 1.4 * k), 0.22, 9, (c * f.d.range(0.85, 1.1)).with_alpha(1.0));
            }
            2.4
        }
        "float" => {
            let c = tone_of(way);
            let r = f.d.range(2.6, 4.2);
            let l: Vec<_> = [(0.5, 0.75), (0.15, 1.02), (-0.9, 0.92), (-2.2, 0.6), (-3.8, 0.34), (-5.6, 0.04)].iter().map(|q| (v3(f.d.range(-0.2, 0.2), q.0 * r * 0.45, f.d.range(-0.2, 0.2)), q.1 * r)).rev().collect();
            f.tube("rock", &l, 12, 0.17, c);
            if way == "isle" || way == "green" {
                f.lump("plain", at(v3(0.0, r * 0.2, 0.0)), v3(r * 0.92, r * 0.16, r * 0.92), 0.12, 14, rgb(0.2, 0.3, 0.12));
                let balls = vec![(v3(0.4, r * 0.95, 0.2), r * 0.42), (v3(-0.5, r * 0.75, -0.4), r * 0.3)];
                f.tube("bark", &[(v3(0.2, 0.0, 0.0), 0.2), (v3(0.35, r * 0.8, 0.15), 0.1)], 6, 0.1, rgb(1.0, 0.9, 0.8));
                late = Some(Box::new(move |f, out| leaves(f, &balls, 70, rgb(1.25, 1.2, 0.7), 4.0, out)));
            }
            0.0
        }
        "shard" => {
            let (body, glow) = match way {
                "blue" => (rgb(0.22, 0.42, 0.62), Some(rgb(0.35, 0.7, 1.0))),
                "rose" => (rgb(0.5, 0.2, 0.55), Some(rgb(0.95, 0.4, 1.0))),
                "gold" => (rgb(0.75, 0.55, 0.22), Some(rgb(1.0, 0.72, 0.3))),
                "salt" => (rgb(0.92, 0.9, 0.9), None),
                "ice" => (rgb(0.55, 0.74, 0.88), None),
                _ => (rgb(0.045, 0.04, 0.055), Some(rgb(1.0, 0.3, 0.05))),
            };
            for i in 0..7 {
                let a = f.d.next() * TAU;
                let k = if i == 0 { 1.0 } else { f.d.range(0.3, 0.75) };
                let o = if i == 0 { Vector3::ZERO } else { pol(a, f.d.range(0.35, 1.15), 0.0) };
                let t = tilt(o - v3(0.0, 0.3, 0.0), pol(a + PI * 0.5, 1.0, 0.0), if i == 0 { 0.08 } else { -f.d.range(0.15, 0.6) });
                let (r, h) = (0.42 * k, f.d.range(3.0, 4.4) * k);
                f.shard("glass", t, r, h, body);
                if let Some(g) = glow {
                    f.lump("glow", at(o), v3(r * 1.25, 0.12, r * 1.25), 0.2, 8, times(g, 0.6).with_alpha(1.0));
                }
            }
            if let Some(g) = glow {
                lights.push((v3(0.0, 1.4, 0.0), g, 6.0));
            }
            0.95
        }
        "salt" => {
            // купи солі, накриті рогожею
            for i in 0..3 {
                let k = if i == 0 { 1.0 } else { f.d.range(0.4, 0.75) };
                let o = if i == 0 { Vector3::ZERO } else { pol(f.d.next() * TAU, 2.0, 0.0) };
                f.tube("plain", &[(o - v3(0.0, 0.2, 0.0), 1.7 * k), (o + v3(0.0, 0.5 * k, 0.0), 1.22 * k), (o + v3(0.0, 1.35 * k, 0.0), 0.42 * k), (o + v3(0.0, 1.6 * k, 0.0), 0.05)], 12, 0.05, rgb(0.86, 0.85, 0.84));
            }
            f.beam("wood", v3(1.4, 0.0, 0.9), v3(0.5, 1.7, 0.2), 0.09, 0.09, rgb(0.8, 0.66, 0.5));
            1.7
        }
        "lantern" => {
            // мертве дерево, обвішане ліхтарями
            let c = rgb(0.42, 0.4, 0.42);
            let bow = pol(f.d.next() * TAU, 0.6, 0.0);
            let h = f.d.range(4.8, 6.6);
            f.tube("pale", &[(v3(0.0, -0.3, 0.0), 0.34), (bow * 0.3 + v3(0.0, h * 0.4, 0.0), 0.2), (bow + v3(0.0, h * 0.8, 0.0), 0.12), (bow * 1.6 + v3(0.0, h, 0.0), 0.03)], 8, 0.12, c);
            for i in 0..5 {
                let a = i as f32 * 1.9 + f.d.next();
                let y0 = h * (0.45 + 0.1 * i as f32);
                let b = bow * (y0 / h) + v3(0.0, y0, 0.0);
                let l = f.d.range(1.1, 2.1);
                let e = b + pol(a, l, l * 0.35);
                f.tube("pale", &[(b, 0.09), (b + pol(a, l * 0.6, l * 0.36), 0.06), (e, 0.025)], 5, 0.1, c);
                let drop = f.d.range(0.35, 1.2);
                lamp_at(&mut f, e, drop, rgb(1.0, 0.76, 0.4));
                if i % 2 == 0 {
                    lights.push((e - v3(0.0, drop + 0.3, 0.0), rgb(1.0, 0.72, 0.38), 8.0));
                }
            }
            0.35
        }
        "belfry" => {
            // дзвіниця: кам'яний низ, відкрита галерея, гострий дах і дзвін
            let c = tone_of(way);
            let dark = (c * 0.55).with_alpha(1.0);
            f.wedge("stone", at(v3(0.0, 4.0, 0.0)), v3(4.6, 9.0, 4.6), 0.9, c);
            f.block("stone", at(v3(0.0, 8.7, 0.0)), v3(4.9, 0.5, 4.9), dark);
            for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                f.block("stone", at(v3(x * 1.75, 10.6, z * 1.75)), v3(0.7, 3.4, 0.7), c);
                f.wedge("stone", at(v3(x * 2.2, 2.2, z * 2.2)), v3(1.1, 6.0, 1.1), 0.5, c);
            }
            f.block("stone", at(v3(0.0, 12.4, 0.0)), v3(4.9, 0.5, 4.9), dark);
            f.wedge("stone", at(v3(0.0, 15.6, 0.0)), v3(5.4, 6.0, 5.4), 0.02, rgb(0.30, 0.34, 0.42));
            f.block("metal", at(v3(0.0, 19.2, 0.0)), v3(0.1, 1.6, 0.1), grey(0.3));
            f.block("metal", at(v3(0.0, 19.4, 0.0)), v3(0.7, 0.1, 0.1), grey(0.3));
            f.beam("wood", v3(-1.8, 11.9, 0.0), v3(1.8, 11.9, 0.0), 0.24, 0.24, grey(0.6));
            bell(&mut f, v3(0.0, 11.7, 0.0), 1.0, rgb(0.62, 0.5, 0.3));
            // вузькі вікна й двері
            for s in 0..4 {
                let r = turn(90.0 * s as f32);
                f.block("plain", xform(r, r * v3(0.0, 5.6, 2.12)), v3(0.6, 1.9, 0.2), grey(0.03));
            }
            f.block("plain", at(v3(0.0, 1.3, 2.28)), v3(1.3, 2.5, 0.12), grey(0.04));
            2.9
        }
        "chapel" => {
            let c = tone_of(way);
            f.block("stone", at(v3(0.0, 2.2, 0.0)), v3(6.0, 5.4, 9.0), c);
            for s in [-1.0f32, 1.0] {
                f.block("stone", tilt(v3(s * 1.75, 6.2, 0.0), v3(0.0, 0.0, 1.0), -s * 0.95), v3(4.6, 0.25, 9.8), rgb(0.30, 0.34, 0.42));
                for z in [-2.6, 0.0, 2.6] {
                    f.block("plain", at(v3(s * 2.98, 2.7, z)), v3(0.12, 2.0, 0.7), grey(0.03));
                    f.wedge("stone", at(v3(s * 3.3, 1.6, z + 1.3)), v3(0.8, 4.4, 0.7), 0.6, c);
                }
            }
            for z in [-4.5, 4.5] {
                f.tri("stone", if z > 0.0 { [v3(0.0, 8.0, z), v3(3.0, 4.8, z), v3(-3.0, 4.8, z)] } else { [v3(0.0, 8.0, z), v3(-3.0, 4.8, z), v3(3.0, 4.8, z)] }, c);
            }
            f.block("plain", at(v3(0.0, 1.4, 4.52)), v3(1.7, 2.9, 0.1), grey(0.03));
            f.block("stone", at(v3(0.0, 8.7, 3.6)), v3(1.4, 2.4, 1.4), c);
            f.wedge("stone", at(v3(0.0, 11.3, 3.6)), v3(1.8, 3.0, 1.8), 0.02, rgb(0.30, 0.34, 0.42));
            4.4
        }
        "graves" => {
            for i in 0..9 {
                let (x, z) = ((i % 3) as f32 * 1.9 - 1.9 + f.d.range(-0.3, 0.3), (i / 3) as f32 * 2.3 - 2.3 + f.d.range(-0.3, 0.3));
                let h = f.d.range(0.9, 1.6);
                let t = tilt(v3(x, h * 0.4, z), v3(f.d.range(-1.0, 1.0), 0.0, 0.6), f.d.range(0.02, 0.24));
                let c = grey(f.d.range(0.7, 1.05));
                if i % 4 == 1 {
                    f.block("stone", t, v3(0.2, h * 1.3, 0.18), c);
                    f.block("stone", t * mv(0.0, h * 0.25, 0.0), v3(0.8, 0.2, 0.17), c);
                } else {
                    f.block("stone", t, v3(0.8, h, 0.2), c);
                    f.drum("stone", (t * mv(0.0, h * 0.5, -0.1)).origin, 0.38, 0.3, 0.16, 8, c);
                }
                f.lump("plain", at(v3(x, -0.05, z + 0.9)), v3(0.5, 0.2, 0.9), 0.1, 8, rgb(0.2, 0.19, 0.18));
            }
            0.0
        }
        "ribs" => {
            // ребра велета: дорога може пройти просто крізь них
            let c = rgb(1.05, 0.98, 0.84);
            for i in 0..6 {
                let z = (i as f32 - 2.5) * 2.5;
                let k = 1.0 - (i as f32 - 2.2).abs() * 0.13;
                for s in [-1.0f32, 1.0] {
                    if i == 4 && s > 0.0 {
                        continue;
                    }
                    let l: Vec<_> = (0..=7).map(|j| {
                        let a = 0.12 + j as f32 / 7.0 * 2.25;
                        (v3(s * a.sin() * 5.4 * k, 6.8 * k * (0.55 + 0.48 * a.cos()) - 0.6 + (1.0 - a.cos()) * 0.0, z + (a - 1.0) * 0.5), 0.4 * k * (1.0 - j as f32 / 7.0 * 0.72))
                    }).collect();
                    f.tube("plaster", &l, 7, 0.09, c);
                }
                f.lump("plaster", at(v3(0.0, 6.6 * k, z)), v3(0.75, 0.7, 0.85), 0.2, 8, c);
            }
            0.0
        }
        "skull" => {
            let c = rgb(1.06, 0.99, 0.86);
            let dark = rgb(0.05, 0.035, 0.03);
            f.lump("plaster", at(v3(0.0, 2.4, -1.4)), v3(2.3, 2.2, 2.5), 0.07, 16, c);
            f.lump("plaster", at(v3(0.0, 1.7, 1.5)), v3(1.45, 1.35, 2.3), 0.06, 14, c);
            f.lump("plaster", at(v3(0.0, 3.4, 0.0)), v3(1.7, 0.6, 1.3), 0.06, 12, c);
            for s in [-1.0f32, 1.0] {
                f.lump("plain", at(v3(s * 1.28, 2.55, 0.42)), v3(0.72, 0.72, 0.72), 0.05, 12, dark);
                f.lump("plain", at(v3(s * 0.42, 2.0, 3.42)), v3(0.3, 0.42, 0.36), 0.05, 8, dark);
                f.lump("plaster", at(v3(s * 1.75, 1.3, -0.1)), v3(0.5, 0.55, 1.4), 0.08, 9, c);
                // роги
                let h: Vec<_> = (0..=6).map(|i| i as f32 / 6.0).map(|t| (v3(s * (1.5 + 3.4 * (t * 1.7).sin()), 3.6 + t * 2.6 - 1.2 * t * t, -1.3 + t * 2.8 * t), 0.52 * (1.0 - t * 0.93))).collect();
                f.tube("bark", &h, 8, 0.08, rgb(0.62, 0.52, 0.42));
                for i in 0..4 {
                    let z = 3.3 - i as f32 * 0.75;
                    f.tube("plaster", &[(v3(s * (0.75 + i as f32 * 0.12), 0.95, z), 0.2), (v3(s * (0.78 + i as f32 * 0.12), -0.1, z + 0.12), 0.03)], 6, 0.0, c);
                }
            }
            2.9
        }
        "bones" => {
            let c = rgb(1.0, 0.94, 0.82);
            for _ in 0..7 {
                let (a, r, b) = (f.d.next() * TAU, f.d.range(0.1, 1.3), f.d.next() * TAU);
                let (p, l) = (pol(a, r, 0.1), f.d.range(0.35, 0.9));
                let (q, e) = (p - pol(b, l, 0.0), p + pol(b, l, f.d.range(0.0, 0.2)));
                f.tube("plaster", &[(q, 0.12), (q.lerp(e, 0.15), 0.06), (q.lerp(e, 0.85), 0.06), (e, 0.12)], 6, 0.0, c);
            }
            0.0
        }
        "heap" => {
            heap(&mut f, 1.0);
            2.6
        }
        "gear" => {
            let c = [rgb(0.52, 0.27, 0.13), rgb(0.4, 0.3, 0.2), rgb(0.25, 0.34, 0.28)][seed as usize % 3];
            let t = tilt(v3(0.0, 1.6, 0.0), v3(1.0, 0.0, 0.0), PI * 0.5 - f.d.range(0.1, 0.5));
            cog(&mut f, t, 2.6, 0.5, 14, c);
            1.4
        }
        "pipe" => {
            let c = rgb(0.6, 0.38, 0.24);
            let h = f.d.range(3.0, 6.0);
            f.tube("metal", &[(v3(0.0, -0.5, 0.0), 0.42), (v3(0.0, h, 0.0), 0.42), (v3(0.5, h + 0.55, 0.0), 0.42), (v3(1.8, h + 0.7, 0.0), 0.42)], 10, 0.0, c);
            for y in [0.8, h * 0.5, h - 0.2] {
                f.drum("metal", v3(0.0, y, 0.0), 0.55, 0.55, 0.22, 10, (c * 0.7).with_alpha(1.0));
            }
            f.drum("metal", v3(1.7, h + 0.22, 0.0), 0.0, 0.0, 0.1, 6, c);
            0.5
        }
        "hull" => {
            hull(&mut f, way);
            3.4
        }
        "mast" => {
            let c = rgb(0.75, 0.62, 0.5);
            f.tube("wood", &[(v3(0.0, -2.0, 0.0), 0.36), (v3(0.0, 11.0, 0.0), 0.2)], 8, 0.0, c);
            f.beam("wood", v3(-3.4, 8.2, 0.0), v3(3.4, 8.7, 0.0), 0.2, 0.2, c);
            f.beam("wood", v3(-2.3, 4.4, 0.0), v3(2.4, 4.0, 0.0), 0.16, 0.16, c);
            sail(&mut f, v3(-3.0, 8.1, 0.05), v3(3.0, 8.5, 0.05), 3.6, rgb(0.72, 0.66, 0.58));
            0.4
        }
        "house" => {
            drowned(&mut f, way);
            5.0
        }
        "root" => {
            // корінь дугою над дорогою
            let c = tone_of(way);
            for i in 0..3 {
                let k = if i == 0 { 1.0 } else { f.d.range(0.35, 0.55) };
                let dz = (i as f32 - 1.0) * 1.1 * if i == 0 { 0.0 } else { 1.0 };
                let l: Vec<_> = (0..=10).map(|j| j as f32 / 10.0).map(|t| (v3((t - 0.5) * 17.0, (t * PI).sin() * (7.4 - i as f32) - 1.2, dz + (t * 6.0 + i as f32).sin() * 0.9), (0.95 - 0.45 * (t * PI).sin()) * k)).collect();
                f.tube("bark", &l, 9, 0.12, c);
            }
            0.0
        }
        "vine" => {
            let c = tone_of(way);
            for _ in 0..6 {
                let o = pol(f.d.next() * TAU, f.d.range(0.0, 2.6), 0.0);
                let l = f.d.range(5.0, 14.0);
                let w = f.d.next() * TAU;
                let p: Vec<_> = (0..=6).map(|i| i as f32 / 6.0).map(|t| (o + v3((t * 4.0 + w).sin() * 0.5 * t, 1.0 - l * t, (t * 3.0 + w).cos() * 0.5 * t), 0.13 * (1.0 - t * 0.75))).collect();
                let e = p.last().unwrap().0;
                f.tube("bark", &p, 5, 0.1, c);
                f.lump("glow", at(e), v3(0.14, 0.24, 0.14), 0.1, 6, rgb(0.55, 0.4, 0.75));
            }
            0.0
        }
        "hive" => {
            // місто в бурульці: ярусами вікна й карнизи
            let c = tone_of(way);
            let len = f.d.range(17.0, 25.0);
            let r0 = f.d.range(4.0, 5.6);
            let p: Vec<_> = (0..=9).map(|i| i as f32 / 9.0).map(|t| (v3(0.0, -len * (1.0 - t) + 2.0, 0.0), 0.15 + r0 * t.powf(0.8))).collect();
            f.tube("rock", &p, 13, 0.1, c);
            for i in 0..7 {
                let t = 0.32 + i as f32 * 0.1;
                let (y0, r) = (-len * (1.0 - t) + 2.0, 0.15 + r0 * t.powf(0.8));
                f.drum("stone", v3(0.0, y0, 0.0), r * 1.13, r * 1.2, 0.35, 13, (c * 0.8).with_alpha(1.0));
                let n = (r * 3.2) as i32;
                for j in 0..n {
                    if f.d.next() < 0.3 {
                        continue;
                    }
                    let a = TAU * j as f32 / n as f32 + i as f32;
                    let o = pol(a, r * 1.07, y0 + 1.1);
                    let w = if f.d.next() < 0.75 { rgb(0.75, 0.46, 0.95) } else { rgb(1.0, 0.7, 0.35) };
                    f.block("glow", xform(aim(pol(a, 1.0, 0.0)), o), v3(0.42, 0.85, 0.3), times(w, 0.8).with_alpha(1.0));
                }
            }
            0.0
        }
        "arch" => {
            // природна кам'яна арка
            let c = tone_of(way);
            let l: Vec<_> = (0..=12).map(|j| j as f32 / 12.0).map(|t| (v3((t - 0.5) * 25.0, (t * PI).sin().max(0.0).powf(0.6) * 14.0 - 2.5, (t * 5.0).sin() * 1.0), 2.5 + 2.2 * ((t - 0.5).abs() * 2.0).powi(2) + f.d.range(-0.3, 0.3))).collect();
            f.tube("rock", &l, 12, 0.15, c);
            0.0
        }
        "mouth" => {
            // чоло печери: брили аркою над входом
            let c = tone_of(way);
            for i in 0..=14 {
                let a = PI * i as f32 / 14.0;
                for k in 0..2 {
                    let r = 1.0 + k as f32 * 0.42;
                    let p = v3(a.cos() * 17.0 * r, a.sin() * 21.0 * r - 2.0, f.d.range(-2.0, 2.0) - k as f32 * 3.0);
                    let s = f.d.range(4.2, 6.4);
                    f.lump("rock", xform(turn(f.d.next() * 360.0), p), v3(s, s * f.d.range(0.8, 1.2), s), 0.2, 11, (c * f.d.range(0.88, 1.1)).with_alpha(1.0));
                }
            }
            0.0
        }
        "rail" => {
            for i in 0..5 {
                f.block("wood", at(v3(0.0, 0.05, -1.6 + i as f32 * 0.8)), v3(1.9, 0.12, 0.26), rgb(0.6, 0.48, 0.38));
            }
            for s in [-0.6, 0.6] {
                f.block("metal", at(v3(s, 0.17, 0.0)), v3(0.09, 0.14, 4.0), grey(0.55));
            }
            0.0
        }
        "cart" => {
            f.wedge("metal", tilt(v3(0.0, 0.95, 0.0), v3(1.0, 0.0, 0.0), PI), v3(1.7, 0.95, 2.4), 0.72, rgb(0.42, 0.36, 0.32));
            for (x, z) in [(-0.6, -0.7), (0.6, -0.7), (-0.6, 0.7), (0.6, 0.7)] {
                f.tube("metal", &[(v3(x - 0.07, 0.36, z), 0.3), (v3(x + 0.07, 0.36, z), 0.3)], 10, 0.0, grey(0.4));
            }
            for _ in 0..7 {
                let p = v3(f.d.range(-0.5, 0.5), 1.4, f.d.range(-0.8, 0.8));
                let c = if f.d.next() < 0.4 { rgb(0.9, 0.62, 0.2) } else { rgb(0.45, 0.42, 0.42) };
                f.lump("rock", at(p), Vector3::ONE * f.d.range(0.22, 0.4), 0.2, 6, c);
            }
            1.1
        }
        "pillar" => {
            // рукотворна колона зали: база, грановий стрижень, капітель
            let c = tone_of(way);
            let dark = (c * 0.7).with_alpha(1.0);
            f.block("stone", at(v3(0.0, 0.7, 0.0)), v3(5.0, 2.4, 5.0), dark);
            f.tube("stone", &[(v3(0.0, 1.8, 0.0), 1.9), (v3(0.0, 22.0, 0.0), 1.6)], 8, 0.0, c);
            for y in [5.0, 12.0, 19.0] {
                f.drum("metal", v3(0.0, y, 0.0), 2.02, 2.02, 0.7, 8, rgb(0.8, 0.58, 0.28));
                for i in 0..8 {
                    let a = TAU * (i as f32 + 0.5) / 8.0;
                    f.block("glow", xform(aim(pol(a, 1.0, 0.0)), pol(a, 1.62, y + 2.6)), v3(0.3, 1.5, 0.12), rgb(0.75, 0.38, 0.1));
                }
            }
            f.tube("stone", &[(v3(0.0, 21.0, 0.0), 1.7), (v3(0.0, 24.0, 0.0), 3.4), (v3(0.0, 25.5, 0.0), 3.8), (v3(0.0, 44.0, 0.0), 4.2)], 8, 0.0, dark);
            2.7
        }
        "post" => {
            let c = tone_of(way);
            f.tube("wood", &[(v3(0.0, -0.4, 0.0), 0.12), (v3(0.0, 3.1, 0.0), 0.09)], 6, 0.0, c);
            f.beam("wood", v3(0.0, 3.0, 0.0), v3(0.0, 3.1, 0.85), 0.09, 0.09, c);
            lamp_at(&mut f, v3(0.0, 3.05, 0.75), 0.25, rgb(1.0, 0.74, 0.38));
            lights.push((v3(0.0, 2.5, 0.75), rgb(1.0, 0.72, 0.38), 9.0));
            0.16
        }
        "brazier" => {
            f.drum("metal", v3(0.0, 0.0, 0.0), 0.5, 0.22, 1.0, 8, grey(0.35));
            f.drum("metal", v3(0.0, 1.0, 0.0), 0.35, 0.8, 0.45, 10, grey(0.4));
            for i in 0..5 {
                f.tube("glow", &[(pol(i as f32 * 1.3, 0.3, 1.3), 0.2), (pol(i as f32 * 1.3 + 0.4, 0.16, 1.9 + (i % 3) as f32 * 0.35), 0.02)], 5, 0.2, rgb(1.0, 0.45, 0.1));
            }
            lights.push((v3(0.0, 2.0, 0.0), rgb(1.0, 0.55, 0.22), 11.0));
            0.7
        }
        "puff" => {
            let mut m = sprite_mat(Some(&art::blob()), match way { "ash" => rgba(0.32, 0.27, 0.25, 0.42), "pink" => rgba(1.0, 0.86, 0.8, 0.4), _ => rgba(0.97, 0.98, 1.0, 0.42) }, false, BillboardMode::ENABLED);
            m.set_flag(Flags::BILLBOARD_KEEP_SCALE, true);
            m.set_flag(Flags::DISABLE_FOG, false);
            m.set_proximity_fade_enabled(true);
            m.set_proximity_fade_distance(3.5);
            m.set_distance_fade(base_material_3d::DistanceFadeMode::PIXEL_ALPHA);
            m.set_distance_fade_min_distance(6.0);
            m.set_distance_fade_max_distance(26.0);
            let mut q = QuadMesh::new_gd();
            q.set_size(v2(1.7, 1.0));
            let mut a = ArrayMesh::new_gd();
            a.add_surface_from_arrays(PrimitiveType::TRIANGLES, &q.surface_get_arrays(0));
            a.surface_set_material(0, &m);
            return keep(key, Thing { mesh: a, lights, solid: 0.0, posts: vec![] });
        }
        "fall" => {
            // стрімчак рідини завширшки 7 і заввишки 30: верх у нулі
            let mut a = ArrayMesh::new_gd();
            let mut p = PlaneMesh::new_gd();
            p.set_size(v2(7.0, 30.0));
            p.set_subdivide_depth(10);
            p.set_subdivide_width(3);
            let mut st = SurfaceTool::new_gd();
            st.append_from(&p, 0, xform(Basis::from_axis_angle(v3(1.0, 0.0, 0.0), PI * 0.5), v3(0.0, -15.0, 0.0)));
            a = st.commit_ex().existing(&a).done().unwrap();
            let mut m = shader("cascade");
            m.set_shader_parameter("noise", &art::noise_tex(256, 0.02, 4, None).to_variant());
            let (c, k, e, v) = match way {
                "lava" => (rgba(1.0, 0.24, 0.02, 1.0), rgb(1.0, 0.72, 0.25), 1.5, 0.35),
                "glow" => (rgba(0.45, 0.2, 0.9, 0.85), rgb(0.85, 0.65, 1.0), 1.0, 0.7),
                _ => (rgba(0.62, 0.76, 0.86, 0.8), rgb(1.0, 1.0, 1.0), 0.16, 1.0),
            };
            m.set_shader_parameter("col", &c.to_variant());
            m.set_shader_parameter("core", &k.to_variant());
            m.set_shader_parameter("emit", &e.to_variant());
            m.set_shader_parameter("speed", &v.to_variant());
            a.surface_set_material(0, &m);
            return keep(key, Thing { mesh: a, lights, solid: 0.0, posts: vec![] });
        }
        "yurt" => {
            let c = [rgb(1.0, 0.72, 0.5), rgb(0.9, 0.8, 0.62), rgb(0.95, 0.55, 0.4)][seed as usize % 3];
            f.tube("cloth", &[(v3(0.0, -0.2, 0.0), 3.4), (v3(0.0, 1.9, 0.0), 3.5), (v3(0.0, 3.3, 0.0), 1.9), (v3(0.0, 3.9, 0.0), 0.55)], 16, 0.015, c);
            f.drum("wood", v3(0.0, 1.75, 0.0), 3.58, 3.58, 0.22, 16, rgb(0.8, 0.42, 0.24));
            f.drum("wood", v3(0.0, 3.8, 0.0), 0.7, 0.5, 0.3, 10, rgb(0.6, 0.45, 0.3));
            f.block("plain", at(v3(0.0, 0.95, 3.45)), v3(1.2, 2.0, 0.2), grey(0.04));
            for s in [-0.75, 0.75] {
                f.block("wood", at(v3(s, 1.05, 3.5)), v3(0.18, 2.3, 0.2), rgb(0.85, 0.5, 0.3));
            }
            3.6
        }
        "totem" => {
            let hues = [rgb(0.95, 0.4, 0.22), rgb(0.9, 0.78, 0.5), rgb(0.35, 0.55, 0.6), rgb(0.7, 0.3, 0.2)];
            for i in 0..5 {
                f.tube("wood", &[(v3(0.0, i as f32 * 1.5 - 0.3, 0.0), 0.62), (v3(0.0, i as f32 * 1.5 + 0.7, 0.0), 0.72), (v3(0.0, i as f32 * 1.5 + 1.2, 0.0), 0.56)], 9, 0.03, hues[(i + seed as usize) % 4]);
                for s in [-0.28, 0.28] {
                    f.block("plain", at(v3(s, i as f32 * 1.5 + 0.55, 0.66)), v3(0.2, 0.14, 0.14), grey(0.03));
                }
                f.block("wood", at(v3(0.0, i as f32 * 1.5 + 0.2, 0.7)), v3(0.6, 0.12, 0.12), grey(0.9));
            }
            f.beam("wood", v3(-2.0, 6.6, 0.0), v3(2.0, 6.6, 0.0), 0.3, 0.5, hues[0]);
            0.75
        }
        "stack" => {
            // комини купкою
            let c = rgb(0.92, 0.84, 0.76);
            f.block("cobble", at(v3(0.0, 0.8, 0.0)), v3(2.6, 2.0, 1.2), c);
            f.block("stone", at(v3(0.0, 1.85, 0.0)), v3(2.9, 0.2, 1.5), c * 0.8);
            for i in 0..3 {
                let h = f.d.range(0.7, 1.6);
                f.tube("tile", &[(v3(i as f32 * 0.8 - 0.8, 1.9, 0.0), 0.28), (v3(i as f32 * 0.8 - 0.8, 1.9 + h, 0.0), 0.22), (v3(i as f32 * 0.8 - 0.8, 2.0 + h, 0.0), 0.32)], 9, 0.0, rgb(0.9, 0.62, 0.5));
            }
            1.5
        }
        "gable" => {
            // ліхтар даху: двосхилий черепичний верх із віконцем
            let c = [rgb(1.0, 0.72, 0.58), rgb(0.66, 0.74, 0.78), rgb(0.62, 0.72, 0.56)][seed as usize % 3];
            let (w, l, h) = (f.d.range(2.0, 2.8), f.d.range(2.6, 4.4), f.d.range(2.0, 2.8));
            for s in [-1.0f32, 1.0] {
                let q = [v3(0.0, h, -l), v3(0.0, h, l), v3(s * w, -0.3, l), v3(s * w, -0.3, -l)];
                f.quad("tile", if s > 0.0 { q } else { [q[1], q[0], q[3], q[2]] }, c);
                let z = s * (l - 0.35);
                let q = [v3(0.0, h - 0.2, z), v3(w * 0.92, -0.3, z), v3(-w * 0.92, -0.3, z)];
                f.tri("plaster", if s > 0.0 { q } else { [q[0], q[2], q[1]] }, rgb(0.9, 0.86, 0.78));
                f.block("plain", at(v3(0.0, h * 0.34, z + s * 0.02)), v3(0.8, 0.95, 0.1), grey(0.05));
                f.block("wood", at(v3(0.0, h * 0.34, z + s * 0.06)), v3(1.0, 0.1, 0.12), rgb(0.7, 0.55, 0.4));
            }
            f.beam("tile", v3(0.0, h + 0.03, -l - 0.1), v3(0.0, h + 0.03, l + 0.1), 0.3, 0.2, c * 0.8);
            2.7
        }
        "garden" => {
            // грядка в дерев'яній рамі
            for s in [-1.0f32, 1.0] {
                f.block("wood", at(v3(0.0, 0.2, s * 0.8)), v3(3.0, 0.5, 0.12), rgb(0.8, 0.62, 0.45));
                f.block("wood", at(v3(s * 1.5, 0.2, 0.0)), v3(0.12, 0.5, 1.7), rgb(0.8, 0.62, 0.45));
            }
            f.block("plain", at(v3(0.0, 0.3, 0.0)), v3(2.9, 0.2, 1.5), rgb(0.12, 0.08, 0.05));
            let balls: Vec<_> = (0..6).map(|i| (v3(i as f32 * 0.5 - 1.25, 0.62, f.d.range(-0.4, 0.4)), f.d.range(0.24, 0.42))).collect();
            late = Some(Box::new(move |f, out| leaves(f, &balls, 40, rgb(0.9, 1.15, 0.6), 2.0, out)));
            1.4
        }
        "goods" => {
            for (n, s) in [("village/Prop_Crate", 1.0), ("props/Barrel", 1.05), ("props/Bag", 1.1), ("village/Prop_Crate", 0.7), ("props/Barrel", 0.9)] {
                if f.d.next() < 0.75 {
                    let p = pol(f.d.next() * TAU, f.d.range(0.5, 1.15), 0.0);
                    let r = f.d.next() * 360.0;
                    f.asset(n, xf(p.x, p.y, p.z, r, s), Color::WHITE);
                }
            }
            f.asset("props/Bucket_Wooden_1", xf(1.3, 0.0, 0.2, 40.0, 1.0), Color::WHITE);
            1.3
        }
        "laundry" => {
            let c = rgb(0.75, 0.6, 0.45);
            for s in [-2.4f32, 2.4] {
                f.tube("wood", &[(v3(s, -0.3, 0.0), 0.09), (v3(s, 2.4, 0.0), 0.06)], 6, 0.0, c);
            }
            f.beam("plain", v3(-2.4, 2.2, 0.0), v3(2.4, 2.2, 0.0), 0.03, 0.03, grey(0.3));
            for i in 0..4 {
                let hue = f.d.pick(&[rgb(0.95, 0.92, 0.85), rgb(0.75, 0.35, 0.3), rgb(0.4, 0.55, 0.7), rgb(0.85, 0.72, 0.45)]);
                let h = f.d.range(0.7, 1.3);
                let x = i as f32 * 1.1 - 1.65;
                sail(&mut f, v3(x - 0.45, 2.18, 0.0), v3(x + 0.45, 2.18, 0.0), h, hue);
            }
            0.0
        }
        "log" => {
            let c = tone_of(way);
            let a = f.d.next() * TAU;
            let l = f.d.range(2.6, 4.4);
            let d = pol(a, l, 0.0);
            f.tube("bark", &[(v3(-d.x, 0.25, -d.z), 0.52), (v3(0.0, 0.32, 0.1), 0.46), (v3(d.x, 0.2, d.z), 0.34)], 9, 0.1, c);
            f.tube("bark", &[(d * 0.3 + v3(0.0, 0.4, 0.0), 0.16), (d * 0.4 + v3(-d.z * 0.25, 1.3, d.x * 0.25), 0.05)], 6, 0.1, c);
            for i in 0..5 {
                let p = d * (i as f32 * 0.35 - 0.7) + v3(0.0, 0.62, 0.0);
                f.lump("plain", at(p), v3(0.5, 0.12, 0.34), 0.15, 8, rgb(0.13, 0.2, 0.07));
            }
            1.0
        }
        "rubble" => {
            let c = tone_of(way);
            for i in 0..9 {
                let k = f.d.range(0.25, 0.75);
                let p = pol(f.d.next() * TAU, f.d.range(0.1, 1.7), k * 0.3);
                let b = Basis::from_axis_angle(pol(f.d.next() * TAU, 1.0, 0.0), f.d.range(0.0, 0.7)) * turn(f.d.next() * 360.0);
                if i % 3 == 0 { f.block("stone", xform(b, p), v3(k * 1.7, k, k * 1.1), c) } else { f.lump("rock", xform(b, p), v3(k, k * 0.7, k * 0.9), 0.18, 7, c) }
            }
            1.3
        }
        "reed" => {
            for _ in 0..16 {
                let o = pol(f.d.next() * TAU, f.d.range(0.0, 1.1), -0.4);
                let l = pol(f.d.next() * TAU, 0.3, f.d.range(1.5, 2.7));
                f.tube("plain", &[(o, 0.025), (o + l * 0.6, 0.02), (o + l, 0.01)], 4, 0.0, rgb(0.3, 0.32, 0.14));
            }
            0.0
        }
        _ => {
            let c = tone_of(way);
            f.lump("rock", at(v3(0.0, 0.5, 0.0)), v3(1.2, 1.0, 1.1), 0.2, 10, c);
            1.1
        }
    };
    let mut rest = Forge::new(seed + 5);
    let mut mesh = f.mesh();
    if let Some(l) = late {
        l(&mut rest, &mut mesh);
    }
    keep(key, Thing { mesh, lights, solid, posts: vec![] })
}
fn keep(key: (String, u64), t: Thing) -> Thing {
    MADE.with(|m| m.borrow_mut().insert(key, t.clone()));
    t
}
/// Барва каменю чи дерева за різновидом.
fn tone_of(way: &str) -> Color {
    match way {
        "red" => rgb(1.5, 0.72, 0.46),
        "sand" => rgb(1.55, 1.2, 0.82),
        "black" => rgb(0.3, 0.28, 0.32),
        "dark" => rgb(0.52, 0.46, 0.6),
        "violet" => rgb(0.66, 0.55, 0.86),
        "white" | "isle" => rgb(1.75, 1.75, 1.8),
        "snow" => rgb(0.98, 1.08, 1.24),
        "ash" => rgb(0.72, 0.68, 0.68),
        "pale" => rgb(1.12, 1.13, 1.16),
        "warm" => rgb(1.3, 1.05, 0.85),
        "silver" => rgb(1.6, 1.64, 1.7),
        "wood" => rgb(0.9, 0.75, 0.6),
        "green" => rgb(0.95, 1.02, 0.82),
        _ => grey(1.0),
    }
}
/// Ліхтар на ланцюжку довжиною `drop`.
fn lamp_at(f: &mut Forge, p: Vector3, drop: f32, c: Color) {
    let q = p - v3(0.0, drop, 0.0);
    f.beam("metal", p, q, 0.025, 0.025, grey(0.2));
    f.wedge("metal", at(q), v3(0.36, 0.14, 0.36), 0.35, grey(0.22));
    f.block("glow", at(q - v3(0.0, 0.24, 0.0)), v3(0.22, 0.32, 0.22), times(c, 0.95).with_alpha(1.0));
    f.block("metal", at(q - v3(0.0, 0.43, 0.0)), v3(0.3, 0.06, 0.3), grey(0.22));
}
fn bell(f: &mut Forge, top: Vector3, s: f32, c: Color) {
    let p: Vec<_> = [(0.0, 0.12), (-0.12, 0.38), (-0.5, 0.5), (-0.95, 0.62), (-1.15, 0.85), (-1.22, 0.86)].iter().map(|q| (top + v3(0.0, q.0 * s, 0.0), q.1 * s)).rev().collect();
    f.tube("metal", &p, 14, 0.0, c);
    f.lump("metal", at(top - v3(0.0, 1.2 * s, 0.0)), Vector3::ONE * (0.18 * s), 0.0, 8, grey(0.3));
}
fn cog(f: &mut Forge, t: Transform3D, r: f32, w: f32, n: i32, c: Color) {
    let p = |a: f32, r: f32, y: f32| t * v3(a.cos() * r, y, a.sin() * r);
    for i in 0..n {
        let (a, b) = (TAU * i as f32 / n as f32, TAU * (i + 1) as f32 / n as f32);
        let k = if i % 2 == 0 { 1.18 } else { 1.0 };
        let (r1, r0) = (r * k, r * 0.62);
        for (y0, s) in [(w * 0.5, false), (-w * 0.5, true)] {
            let q = [p(a, r1, y0), p(b, r1, y0), p(b, r0, y0), p(a, r0, y0)];
            f.quad("metal", if s { [q[3], q[2], q[1], q[0]] } else { q }, c);
        }
        f.quad("metal", [p(b, r1, w * 0.5), p(a, r1, w * 0.5), p(a, r1, -w * 0.5), p(b, r1, -w * 0.5)], c);
        f.quad("metal", [p(a, r0, w * 0.5), p(b, r0, w * 0.5), p(b, r0, -w * 0.5), p(a, r0, -w * 0.5)], c);
        // бічні грані зубців
        for (e, back) in [(a, false), (b, true)] {
            let q = [p(e, r1, w * 0.5), p(e, r, w * 0.5), p(e, r, -w * 0.5), p(e, r1, -w * 0.5)];
            if i % 2 == 0 {
                f.quad("metal", if back { [q[1], q[0], q[3], q[2]] } else { q }, c);
            }
        }
    }
    for i in 0..3 {
        let a = PI * i as f32 / 3.0;
        f.beam("metal", p(a, r * 0.64, 0.0), p(a + PI, r * 0.64, 0.0), r * 0.16, w * 0.7, c);
    }
}
/// Купа брухту: земля, крізь яку стирчать речі.
fn heap(f: &mut Forge, k: f32) {
    let rust = [rgb(0.62, 0.36, 0.2), rgb(0.42, 0.4, 0.42), rgb(0.35, 0.48, 0.46), rgb(0.7, 0.55, 0.25)];
    f.lump("rock", at(v3(0.0, -0.2, 0.0)), v3(2.9 * k, 2.3 * k, 2.7 * k), 0.16, 12, rgb(0.62, 0.47, 0.36));
    let any = |f: &mut Forge| {
        let (a, r) = (f.d.next() * TAU, f.d.next().sqrt());
        let y = (1.0 - r * r).max(0.0).sqrt() * 2.0 * k;
        let b = Basis::from_axis_angle(pol(f.d.next() * TAU, 1.0, 0.0), f.d.range(0.2, 1.4)) * Basis::from_axis_angle(UP, f.d.next() * TAU);
        (b, pol(a, r * 2.7 * k, y - 0.1))
    };
    for _ in 0..11 {
        let (b, p) = any(f);
        let n = f.d.pick(&["props/Barrel", "village/Prop_Crate", "props/Bucket_Wooden_1", "props/Bench", "props/Stool", "props/Shield_Wooden", "props/Cauldron", "props/Crate_Wooden"]);
        let s = f.d.range(0.9, 1.4);
        f.asset(n, xform(b.scaled(Vector3::ONE * s), p), rgb(0.78, 0.66, 0.55));
    }
    if f.d.next() < 0.6 {
        let (b, p) = any(f);
        f.asset("village/Prop_Wagon", xform(b, p), rgb(0.7, 0.58, 0.48));
    }
    for _ in 0..9 {
        let (b, p) = any(f);
        let c = f.d.pick(&rust);
        let s = v3(f.d.range(0.7, 2.2), 0.06, f.d.range(0.6, 1.6));
        f.block("metal", xform(b, p + v3(0.0, 0.2, 0.0)), s, c);
    }
    for _ in 0..6 {
        let (b, p) = any(f);
        let l = f.d.range(1.2, 3.4);
        let c = f.d.pick(&rust);
        let d = b * v3(0.0, l, 0.0);
        let d = v3(d.x, d.y.abs(), d.z);
        if f.d.next() < 0.5 { f.tube("metal", &[(p, 0.14), (p + d, 0.14)], 7, 0.0, c) } else { f.beam("wood", p, p + d, 0.22, 0.1, rgb(0.72, 0.58, 0.45)) }
    }
    let (b, p) = any(f);
    let c = f.d.pick(&rust);
    cog(f, xform(b, p + v3(0.0, 0.5, 0.0)), f.d.range(0.8, 1.3), 0.25, 12, c);
}
/// Полотнище вітрила в дірках: від реї вниз на `h`.
fn sail(f: &mut Forge, a: Vector3, b: Vector3, h: f32, c: Color) {
    let (n, m) = (7, 5);
    let side = (b - a).normalized().cross(UP).normalized();
    let p = |i: i32, j: i32| {
        let (u, w) = (i as f32 / n as f32, j as f32 / m as f32);
        a.lerp(b, 0.5 + (u - 0.5) * (1.0 - 0.12 * w)) - v3(0.0, h * w, 0.0) + side * ((u * PI).sin() * (w * PI).sin() * 0.7 + (u * 9.0).sin() * 0.05)
    };
    for j in 0..m {
        for i in 0..n {
            // низ пошматований
            if f.d.next() < 0.06 + 0.42 * (j as f32 / m as f32).powi(3) {
                continue;
            }
            f.quad("cloth", [p(i, j), p(i + 1, j), p(i + 1, j + 1), p(i, j + 1)], c);
        }
    }
}
/// Корабель: обшитий корпус завдовжки 20 м, палуба, щогли. `wreck` проламаний, `whole` цілий.
fn hull(f: &mut Forge, way: &str) {
    let wreck = way != "whole";
    let c = if way == "ash" { rgb(0.5, 0.42, 0.38) } else { rgb(0.86, 0.68, 0.52) };
    let dark = (c * 0.6).with_alpha(1.0);
    let (n, m) = (14, 6);
    // переріз: 0 кіль, m борт; уздовж від корми до носа
    let p = |i: i32, j: i32, s: f32| {
        let (u, w) = (i as f32 / n as f32, j as f32 / m as f32);
        let wide = 3.1 * (1.0 - (u * 2.0 - 0.85).max(0.0).powf(2.4) * 0.72).max(0.0) * (0.82 + 0.18 * (u * 6.0).min(1.0));
        let tall = 3.4 + 1.9 * (u - 0.45).abs().powf(1.7) * 2.6;
        v3(s * wide * (w * PI * 0.5).sin().powf(0.72), tall * w * w * 0.55 + tall * w * 0.45 + (u - 0.6).max(0.0).powi(2) * 4.0 * (1.0 - w), (u - 0.5) * 20.0)
    };
    for s in [-1.0f32, 1.0] {
        for i in 0..n {
            for j in 0..m {
                let hole = wreck && s > 0.0 && (4..8).contains(&i) && (1..5).contains(&j);
                if hole || wreck && f.d.next() < 0.05 {
                    continue;
                }
                let hue = (c * f.d.range(0.8, 1.12)).with_alpha(1.0);
                let q = [p(i, j + 1, s), p(i + 1, j + 1, s), p(i + 1, j, s), p(i, j, s)];
                f.quad("wood", if s > 0.0 { [q[1], q[0], q[3], q[2]] } else { q }, hue);
                f.quad("wood", if s > 0.0 { q } else { [q[1], q[0], q[3], q[2]] }, dark);
            }
            // планшир
            f.beam("wood", p(i, m, s), p(i + 1, m, s), 0.22, 0.26, dark);
        }
        for i in 1..n {
            for j in 0..m {
                f.beam("wood", p(i, j, s * 0.97), p(i, j + 1, s * 0.97), 0.2, 0.2, dark);
            }
        }
    }
    // корма
    for j in 0..m {
        let q = [p(0, j + 1, -1.0), p(0, j + 1, 1.0), p(0, j, 1.0), p(0, j, -1.0)];
        f.quad("wood", [q[1], q[0], q[3], q[2]], c);
        f.quad("wood", q, dark);
    }
    // палуба
    for i in 0..n {
        if wreck && (5..8).contains(&i) {
            continue;
        }
        let (a, b, d, e) = (p(i, 4, -0.98), p(i, 4, 0.98), p(i + 1, 4, 0.98), p(i + 1, 4, -0.98));
        f.quad("wood", [e, d, b, a], (c * 0.92).with_alpha(1.0));
    }
    f.beam("wood", p(0, 0, 1.0) - v3(0.0, 0.2, 0.3), p(n, 1, 0.0) - v3(0.0, 0.2, 0.0), 0.4, 0.5, dark);
    f.tube("wood", &[(p(n, m, 0.0) - v3(0.0, 0.8, 0.6), 0.22), (p(n, m, 0.0) + v3(0.0, 1.8, 4.2), 0.08)], 7, 0.0, c);
    for (z, h) in [(2.6, 12.0), (-4.2, 10.0)] {
        let h = if wreck && z < 0.0 { 4.0 } else { h };
        f.tube("wood", &[(v3(0.0, 0.6, z), 0.3), (v3(0.0, 2.0 + h, z), 0.14)], 8, 0.0, c);
        if h > 6.0 {
            f.beam("wood", v3(-3.6, h - 0.2, z + 0.25), v3(3.6, h + 0.2, z + 0.25), 0.18, 0.18, c);
            sail(f, v3(-3.2, h - 0.3, z + 0.3), v3(3.2, h, z + 0.3), h * 0.5, if way == "ash" { rgb(0.42, 0.36, 0.34) } else { rgb(0.95, 0.9, 0.8) });
            for s in [-1.0f32, 1.0] {
                f.beam("plain", v3(0.0, h + 1.4, z), p(if z > 0.0 { 10 } else { 3 }, m, s), 0.045, 0.045, rgb(0.14, 0.11, 0.09));
            }
        }
    }
}
/// Дім, що стоїть у воді чи попелі: стіни на два поверхи й дах.
fn drowned(f: &mut Forge, way: &str) {
    let tone = match way {
        "ash" => rgb(0.42, 0.38, 0.38),
        "white" => rgb(1.25, 1.22, 1.15),
        _ => rgb(0.72, 0.8, 0.84),
    };
    let (w, d) = f.d.pick(&[(6, 8), (6, 6), (8, 10), (6, 10), (8, 12)]);
    let (hw, hd) = (w as f32 / 2.0, d as f32 / 2.0);
    let brick = f.d.next() < 0.5;
    for fl in 0..2 {
        let st = if brick { "village/Wall_UnevenBrick_" } else { "village/Wall_Plaster_" };
        for side in 0..4 {
            let (ln, off) = if side % 2 == 0 { (w, hd) } else { (d, hw) };
            let rot = xform(turn(90.0 * side as f32), Vector3::ZERO);
            for i in 0..ln / 2 {
                let t = rot * mv(-ln as f32 / 2.0 + 1.0 + 2.0 * i as f32, fl as f32 * 3.0, off);
                if (i + side + fl) % 2 == 0 {
                    f.asset(&format!("{st}Window_Wide_Flat"), t, tone);
                    f.asset("village/Window_Wide_Flat1", t, tone);
                } else {
                    f.asset(if brick { "village/Wall_UnevenBrick_Straight" } else { "village/Wall_Plaster_WoodGrid" }, t, tone);
                }
            }
            f.asset("village/Corner_Exterior_Wood", rot * mv(-ln as f32 / 2.0, fl as f32 * 3.0, off), tone);
        }
    }
    f.asset(&format!("village/Roof_RoundTiles_{w}x{d}"), mv(0.0, 6.0, 0.0), tone);
    f.asset(&format!("village/Roof_Front_Brick{w}"), mv(0.0, 6.0, hd), tone);
    f.asset(&format!("village/Roof_Front_Brick{w}"), xf(0.0, 6.0, -hd, 180.0, 1.0), tone);
    f.asset("village/Prop_Chimney", mv(w as f32 * 0.25, 6.6, -d as f32 * 0.2), tone);
}

// ---------- мости ----------
/// Вигляд помосту: одна модель на міст, у світових координатах відносно середини.
pub fn deck(d: &Deck, seed: u64) -> Vec<Gd<MeshInstance3D>> {
    let mid = (d.a + d.b) * 0.5;
    let len = v2(d.b.x - d.a.x, d.b.z - d.a.z).length().max(0.1);
    let dir = v3(d.b.x - d.a.x, 0.0, d.b.z - d.a.z) / len;
    let side = v3(-dir.z, 0.0, dir.x);
    let p = |t: f32, s: f32, h: f32| v3(d.a.x, d.at(t), d.a.z) + dir * (len * t) + side * s + v3(0.0, h, 0.0) - mid;
    let hw = d.w * 0.5;
    let mut f = Forge::new(seed * 77 + 3);
    let bed = |t: f32| crate::terrain::ground().height(d.a.x + dir.x * len * t, d.a.z + dir.z * len * t) - mid.y;
    if d.kind == "light" {
        // суцільна світна смуга
        let n = (len / 1.5).ceil() as i32;
        let mut st = SurfaceTool::new_gd();
        st.begin(PrimitiveType::TRIANGLES);
        for i in 0..n {
            let (a, b) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
            let q = [(p(a, -hw, 0.0), v2(0.0, a * len)), (p(a, hw, 0.0), v2(1.0, a * len)), (p(b, hw, 0.0), v2(1.0, b * len)), (p(b, -hw, 0.0), v2(0.0, b * len))];
            for e in [0, 1, 2, 0, 2, 3] {
                st.set_normal(UP);
                st.set_uv(q[e].1);
                st.add_vertex(q[e].0);
            }
        }
        st.set_material(&shader("ray"));
        let mut m = mi_at(&st.commit().unwrap(), mid);
        no_shadow(&mut m);
        // кам'яні чола з обох боків
        for (t, s) in [(0.0, -1.0f32), (1.0, 1.0)] {
            for e in [-1.0f32, 1.0] {
                let o = p(t, e * (hw + 0.5), 0.0) + dir * (s * 0.3);
                f.tube("plaster", &[(o - v3(0.0, 1.5, 0.0), 0.55), (o + v3(0.0, 2.2, 0.0), 0.38), (o + v3(0.0, 2.5, 0.0), 0.6), (o + v3(0.0, 2.8, 0.0), 0.5)], 10, 0.0, rgb(0.72, 0.68, 0.60));
                f.lump("glow", at(o + v3(0.0, 3.3, 0.0)), Vector3::ONE * 0.26, 0.0, 10, rgb(0.62, 0.44, 0.18));
            }
        }
        return vec![m, mi_at(&f.mesh(), mid)];
    }
    match d.kind {
        "stone" | "white" | "black" => {
            let c = match d.kind { "white" => rgb(1.6, 1.58, 1.5), "black" => rgb(0.42, 0.38, 0.44), _ => rgb(0.95, 0.93, 0.92) };
            let dark = (c * 0.72).with_alpha(1.0);
            let n = (len / 2.0).ceil() as i32;
            // прольоти з арками між стовпами
            let bays = (len / 13.0).round().max(1.0);
            for i in 0..n {
                let (a, b) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
                let thick = |t: f32| 0.7 + 3.0 * (1.0 - ((t * bays * PI).sin().abs()).powf(0.55));
                let (ha, hb) = (thick(a), thick(b));
                let q = |t: f32, s: f32, h: f32| p(t, s, h);
                f.quad("cobble", [q(a, -hw, 0.0), q(a, hw, 0.0), q(b, hw, 0.0), q(b, -hw, 0.0)], c);
                for s in [-1.0f32, 1.0] {
                    let l = [q(a, s * hw, 0.0), q(b, s * hw, 0.0), q(b, s * hw, -hb), q(a, s * hw, -ha)];
                    f.quad("stone", if s > 0.0 { [l[1], l[0], l[3], l[2]] } else { l }, c);
                    // парапет
                    f.beam("stone", q(a, s * (hw - 0.12), 0.45), q(b, s * (hw - 0.12), 0.45), 0.36, 0.9, c);
                    f.beam("stone", q(a, s * (hw - 0.12), 0.95), q(b, s * (hw - 0.12), 0.95), 0.5, 0.16, dark);
                }
                f.quad("stone", [q(b, -hw, -hb), q(b, hw, -hb), q(a, hw, -ha), q(a, -hw, -ha)], dark);
            }
            for k in 0..=bays as i32 {
                let t = k as f32 / bays;
                let (top, low) = (p(t, 0.0, -2.0), bed(t.clamp(0.02, 0.98)) - 1.5);
                if top.y - low > 0.5 && k > 0 && (k as f32) < bays {
                    let c0 = v3(top.x, (top.y + low) * 0.5, top.z);
                    f.wedge("stone", xform(aim(dir), c0), v3(d.w + 0.8, top.y - low + 1.0, 2.6), 0.86, dark);
                }
                for s in [-1.0f32, 1.0] {
                    f.block("stone", xform(aim(dir), p(t, s * (hw - 0.1), 0.8)), v3(0.7, 1.9, 0.7), dark);
                }
            }
        }
        "iron" => {
            let c = rgb(0.5, 0.4, 0.34);
            let n = (len / 1.2).ceil() as i32;
            for i in 0..n {
                let t = (i as f32 + 0.5) / n as f32;
                f.block("metal", xform(aim(p(t + 0.01, 0.0, 0.0) - p(t, 0.0, 0.0)), p(t, 0.0, -0.08)), v3(d.w, 0.1, len / n as f32 * 0.86), (c * f.d.range(0.75, 1.1)).with_alpha(1.0));
            }
            let m = (len / 3.0).ceil() as i32;
            for s in [-1.0f32, 1.0] {
                for i in 0..m {
                    let (a, b) = (i as f32 / m as f32, (i + 1) as f32 / m as f32);
                    f.beam("metal", p(a, s * hw, -0.25), p(b, s * hw, -0.25), 0.24, 0.5, c);
                    f.beam("metal", p(a, s * hw, 1.1), p(b, s * hw, 1.1), 0.09, 0.09, c);
                    f.beam("metal", p(a, s * hw, 0.0), p(a, s * hw, 1.2), 0.11, 0.11, c);
                    f.beam("metal", p(a, s * hw, 0.05), p(b, s * hw, 1.1), 0.05, 0.05, c);
                }
                f.beam("metal", p(1.0, s * hw, 0.0), p(1.0, s * hw, 1.2), 0.11, 0.11, c);
            }
        }
        "root" => {
            let c = rgb(1.45, 1.42, 1.34);
            for (s, r) in [(-0.8f32, 0.5), (-0.28, 0.58), (0.28, 0.55), (0.8, 0.5)] {
                let ph = s * 7.0;
                let l: Vec<_> = (0..=12).map(|i| i as f32 / 12.0).map(|t| (p(t, s * hw * 0.9 + (t * 9.0 + ph).sin() * 0.16, -0.42 - r * 0.2), r * d.w * 0.2)).collect();
                f.tube("pale", &l, 8, 0.05, c);
            }
            let n = (len / 0.55).ceil() as i32;
            for i in 0..n {
                let t = (i as f32 + 0.5) / n as f32;
                f.block("wood", xform(aim(p(t + 0.01, 0.0, 0.0) - p(t, 0.0, 0.0)), p(t, 0.0, -0.06)), v3(d.w * f.d.range(0.94, 1.02), 0.1, 0.46), (rgb(1.4, 1.36, 1.25) * f.d.range(0.85, 1.1)).with_alpha(1.0));
            }
            rope(&mut f, &p, hw, len, rgb(1.3, 1.25, 1.1), 4.5);
        }
        _ => {
            // дошки: `wood` на палях, `rope` висить, `scrap` із чого трапилося
            let c = if d.kind == "scrap" { rgb(0.85, 0.72, 0.58) } else { rgb(0.98, 0.8, 0.62) };
            let n = (len / 0.42).ceil() as i32;
            for i in 0..n {
                if d.kind != "wood" && f.d.next() < 0.03 {
                    continue;
                }
                let t = (i as f32 + 0.5) / n as f32;
                let turn_ = Basis::from_axis_angle(UP, f.d.range(-0.05, 0.05));
                let b = aim(p(t + 0.01, 0.0, 0.0) - p(t, 0.0, 0.0)) * turn_;
                let size = v3(d.w * f.d.range(0.95, 1.06), 0.09, 0.37);
                let hue = (c * f.d.range(0.72, 1.12)).with_alpha(1.0);
                if d.kind == "scrap" && f.d.next() < 0.28 { f.block("metal", xform(b, p(t, 0.0, -0.05)), size, rgb(0.6, 0.4, 0.28)) } else { f.block("wood", xform(b, p(t, 0.0, -0.05)), size, hue) }
            }
            if d.kind == "rope" {
                rope(&mut f, &p, hw, len, rgb(0.75, 0.6, 0.42), 2.4);
            } else {
                let m = (len / 3.4).ceil().max(1.0) as i32;
                for s in [-1.0f32, 1.0] {
                    for i in 0..=m {
                        let t = i as f32 / m as f32;
                        let low = (bed(t.clamp(0.03, 0.97)) - 1.2).max(p(t, 0.0, 0.0).y - 26.0);
                        let top = p(t, s * hw, 1.15);
                        f.tube("wood", &[(v3(top.x, low.min(top.y - 1.6), top.z), 0.17), (top, 0.14)], 6, 0.0, (c * 0.7).with_alpha(1.0));
                        if i < m {
                            let b = (i + 1) as f32 / m as f32;
                            f.beam("wood", p(t, s * hw, -0.2), p(b, s * hw, -0.2), 0.16, 0.24, (c * 0.72).with_alpha(1.0));
                            f.beam("wood", p(t, s * hw, 0.95), p(b, s * hw, 0.95), 0.08, 0.12, (c * 0.85).with_alpha(1.0));
                        }
                    }
                }
            }
        }
    }
    vec![mi_at(&f.mesh(), mid)]
}
/// Канати обабіч висячого мосту зі стовпами на кінцях.
fn rope(f: &mut Forge, p: &impl Fn(f32, f32, f32) -> Vector3, hw: f32, len: f32, c: Color, tall: f32) {
    let m = (len / 1.8).ceil().max(2.0) as i32;
    for s in [-1.0f32, 1.0] {
        let h = |t: f32| 1.05 + (tall - 1.05) * (t * 2.0 - 1.0).powi(4);
        for i in 0..m {
            let (a, b) = (i as f32 / m as f32, (i + 1) as f32 / m as f32);
            f.beam("plain", p(a, s * hw, h(a)), p(b, s * hw, h(b)), 0.07, 0.07, times(c, 0.5).with_alpha(1.0));
            f.beam("plain", p(a, s * hw, h(a)), p(a, s * hw, -0.05), 0.04, 0.04, times(c, 0.45).with_alpha(1.0));
        }
        for t in [0.0, 1.0] {
            f.tube("wood", &[(p(t, s * (hw + 0.1), -1.6), 0.24), (p(t, s * (hw + 0.1), tall + 0.3), 0.17)], 7, 0.0, c);
        }
    }
}
