//! Заглушка пам'ятників: прості коробки, доки не злито гілку з моделями рас. Угода лишається тією самою.
use crate::art::{Part, part};
use crate::util::*;
use godot::prelude::*;

pub struct Made {
    pub parts: Vec<Part>,
    pub lights: Vec<(Vector3, Color, f32)>,
    /// Радіус, крізь який не пройти.
    pub solid: f32,
    pub tall: f32,
}
/// `kind`: раса й річ, як-от `el_house`; `seed` міняє дрібниці.
pub fn build(kind: &str, seed: u64) -> Made {
    let what = kind.split_once('_').map_or(kind, |q| q.1);
    let (w, h) = match what {
        "house" | "house2" => (6.0, 6.0),
        "big" => (7.0, 18.0),
        "statue" => (2.0, 6.0),
        "ruin" => (5.0, 4.0),
        "rock" => (6.0, 9.0),
        "ship" | "boat" => (4.0, 3.0),
        "arch" => (0.0, 9.0),
        "tree" => (2.0, 14.0),
        "lamp" | "banner" => (0.4, 4.0),
        "well" => (1.8, 1.4),
        _ => (1.0, 1.1),
    };
    let box_ = |x: f32, y: f32, a: f32, b: f32| part("village/Prop_Crate", xform(Basis::from_axis_angle(Vector3::UP, seed as f32).scaled(v3(a, b, a)), v3(x, y, 0.0)));
    let parts = if what == "arch" { vec![box_(-5.0, 0.0, 1.6, h), box_(5.0, 0.0, 1.6, h), box_(0.0, h, 1.6, 1.4)] } else { vec![box_(0.0, 0.0, w, h)] };
    let lights = if what == "lamp" { vec![(v3(0.0, h, 0.0), rgb(1.0, 0.8, 0.5), 8.0)] } else { vec![] };
    Made { parts, lights, solid: w * 0.5, tall: h }
}
