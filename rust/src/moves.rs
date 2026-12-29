//! Бойові рухи людей: постріли, удари, захист, відсахи, смерті й радість перемоги.
//! Кожен рух заданий ключами в кілька поз, а руки й ноги дотягуються до зброї та землі самі (див. `grip`).
//! Рухи будуються раз на хватку й лежать у спільній бібліотеці.
use crate::art::{self, lib, steel};
use crate::db::{Look, Unit};
use crate::grip::{Body, Rig, bake, elbow, hand};
use crate::util::*;
use godot::classes::animation::{TrackType, UpdateMode};
use godot::classes::mesh::{ArrayType, PrimitiveType};
use godot::classes::*;
use godot::prelude::*;
use std::cell::RefCell;
use std::collections::HashMap;

const O: Vector3 = Vector3::ZERO;
const UP: Vector3 = Vector3::new(0.0, 1.0, 0.0);
const FW: Vector3 = Vector3::new(0.0, 0.0, 1.0);

/// На який кут повернути зброю навколо держака, щоб лезо дивилося туди, куди кісточки пальців.
pub fn edge(m: &str) -> f32 {
    match m {
        "@halberd" | "@scythe" => PI,
        "Axe_Bronze" | "@crossbow" => -PI / 2.0,
        "+p_scythe" => PI,
        "+l_quill" => PI / 2.0,
        m if m.starts_with('+') => 0.0,
        m if m.contains("Axe") || m.contains("Hammer") || m.contains("Sword") || m.contains("Dagger") => PI / 2.0,
        _ => 0.0,
    }
}

// ---------- пози ----------
/// Кисть: місце від грудей (в осях постаті: x ліворуч, y вгору, z уперед), напрям зброї, лезо (нуль — як зручно), лікоть (нуль — донизу).
#[derive(Clone, Copy)]
struct H(Vector3, Vector3, Vector3, Vector3);
fn h(p: [f32; 3], d: [f32; 3]) -> H {
    H(v3(p[0], p[1], p[2]), v3(d[0], d[1], d[2]), O, O)
}
impl H {
    fn edge(mut self, x: f32, y: f32, z: f32) -> H {
        self.2 = v3(x, y, z);
        self
    }
    fn elb(mut self, x: f32, y: f32, z: f32) -> H {
        self.3 = v3(x, y, z);
        self
    }
}
/// Як рух доходить до ключа.
#[derive(Clone, Copy)]
enum E {
    /// М'яко, з розгоном, із гальмуванням.
    Soft,
    Fast,
    Slow,
}
/// Ключ руху. Чого не задано, те лишається, як у стійці.
#[derive(Clone, Copy)]
struct K {
    t: f32,
    e: E,
    r: Option<H>,
    l: Option<H>,
    /// Ліва рука тримається за те саме древко на такій відстані від правої.
    haft: Option<f32>,
    /// Права рука тримає тятиву на такій відстані від лука.
    pull: Option<f32>,
    /// Нахил уперед, поворот грудей (плюс — ліворуч), нахил убік, поворот таза.
    lean: f32,
    turn: f32,
    side: f32,
    hip: f32,
    /// Присідання та зсув таза вбік і вперед.
    drop: f32,
    x: f32,
    z: f32,
    /// Падіння: таз хилиться вперед і вбік; `spin` крутить усю постать.
    pitch: f32,
    roll: f32,
    spin: f32,
    /// Голова: кивок і поворот понад погляд на ворога.
    nod: f32,
    look: f32,
    /// Стопи: зсув x, y, z, розворот, кут носка донизу.
    lf: [f32; 5],
    rf: [f32; 5],
}
const Z: K = K { t: 0.0, e: E::Soft, r: None, l: None, haft: None, pull: None, lean: 0.0, turn: 0.0, side: 0.0, hip: 0.0, drop: 0.0, x: 0.0, z: 0.0, pitch: 0.0, roll: 0.0, spin: 0.0, nod: 0.0, look: 0.0, lf: [0.0; 5], rf: [0.0; 5] };

/// Мить пострілу чи удару, секунди від початку руху (за звичайної швидкості).
pub fn beat(nm: &str) -> f32 {
    match nm {
        "Bow_Shot" => 0.86,
        "Crossbow_Shot" => 0.66,
        "Sling_Shot" => 0.86,
        "Axe_Throw" | "Spear_Throw" | "Torch_Throw" => 0.72,
        "Hammer_Smash" => 0.7,
        "Axe_Cleave" | "Halberd_Cleave" | "Scythe_Sweep" => 0.66,
        "Staff_Swing" | "Stock_Bash" => 0.52,
        "Spear_Thrust" => 0.52,
        "Shield_Thrust" | "Axe_Chop" => 0.5,
        "Shield_Bash" => 0.42,
        "Dagger_Stab" | "Twin_Slash" => 0.46,
        _ => 0.48,
    }
}
thread_local!(static OWN: RefCell<HashMap<String, Gd<AnimationLibrary>>> = RefCell::default());
/// Рухи однієї зброї лежать окремою бібліотекою `own`: програвач не шукає в себе чужих тятив і стріл.
pub fn shelf(d: &Look) -> Gd<AnimationLibrary> {
    let m = |h: &Option<crate::db::Held>| h.as_ref().map_or("", |x| x.model.s());
    let key = format!("{}|{}|{}|{}", d.body.is_some_and(|b| b.starts_with("Male")), m(&d.right), m(&d.left), d.folk.map_or("", |f| f.s()));
    OWN.with(|o| o.borrow_mut().entry(key).or_insert_with(AnimationLibrary::new_gd).clone())
}
pub fn drop_all() {
    OWN.with(|o| o.borrow_mut().clear());
}
/// Рух цієї зброї для удару й пострілу. Порожнє — готовий рух із бібліотеки.
fn own(kind: &str, d: &Look, shot: bool) -> &'static str {
    let r = d.right.as_ref().map_or("", |x| x.model.s());
    if shot {
        return match kind {
            "bow" => "Bow_Shot",
            "cross" => "Crossbow_Shot",
            "sling" => "Sling_Shot",
            "spear" | "guard" => "Spear_Throw",
            "torch" => "Torch_Throw",
            "one" | "two" => "Axe_Throw",
            _ => "",
        };
    }
    match kind {
        "spear" => "Spear_Thrust",
        "guard" => "Shield_Thrust",
        "staff" => "Staff_Swing",
        "cross" => "Stock_Bash",
        "torch" => "Axe_Chop",
        "pole" => if r.contains("scythe") { "Scythe_Sweep" } else { "Halberd_Cleave" },
        "heavy" => if r.contains("Hammer") { "Hammer_Smash" } else { "Axe_Cleave" },
        "two" => "Twin_Slash",
        "one" if r.contains("Dagger") => "Dagger_Stab",
        "one" | "" if r.contains("Axe") || r.contains("Hammer") => "Axe_Chop",
        _ => "",
    }
}
const BLOWS: [&str; 11] = ["Hammer_Smash", "Axe_Cleave", "Halberd_Cleave", "Scythe_Sweep", "Staff_Swing", "Stock_Bash", "Spear_Thrust", "Shield_Thrust", "Dagger_Stab", "Twin_Slash", "Axe_Chop"];

/// Назва руху для цієї людини: рух зброї, відсах, захист, смерть. `None` — нехай шукають далі.
pub fn name(kind: &str, sk: &Gd<Skeleton3D>, d: &Look, nm: &str, rest: &str) -> Option<String> {
    let legacy = nm.starts_with("Sword_") && nm != "Sword_Idle" && nm != "Sword_Block" || nm.starts_with("Punch_");
    let shot = nm == "OverhandThrow" || nm.ends_with("_Shot") || nm.ends_with("_Throw");
    let blow = legacy || BLOWS.contains(&nm);
    let shield = d.left.as_ref().is_some_and(|x| crate::grip::shield(x.model.s()));
    let clip = if nm == "RideHit" {
        if matches!(kind, "guard" | "spear") { "Ride_Thrust" } else { "Ride_Chop" }
    } else if shot {
        own(kind, d, true)
    } else if nm == "Shield_Bash" && shield {
        nm
    } else if blow {
        own(kind, d, false)
    } else if nm == "Guard" || nm == "Cheer" || nm.starts_with("Hurt_") || nm.starts_with("Die_") {
        nm
    } else {
        return None;
    };
    // без своєї зброї лишаються звичайні кулаки, мечі й кидок
    if clip.is_empty() {
        return if legacy || nm == "OverhandThrow" { None } else { Some(if shot { "OverhandThrow" } else if shield { "Sword_Regular_A" } else { "Punch_Cross" }.into()) };
    }
    let sex = if d.body.is_some_and(|b| b.starts_with("Male")) { "m" } else { "f" };
    let model = d.right.as_ref().map_or("", |x| x.model.s());
    let from = if clip.starts_with("Ride_") { "RideArms" } else if clip == "Guard" && rest == "Guard" { "Idle" } else { rest };
    let from = if from.contains("Idle") && shield && !from.contains("Zombie") { "Idle_Shield" } else { from };
    let full = format!("{clip}@{kind}{sex}{}{model}{from}", shield as i32);
    let (l, mut own) = (lib(), shelf(d));
    if own.has_animation(&full) {
        return Some(format!("own/{full}"));
    }
    let since = std::time::Instant::now();
    // стійка, з якої рух починається і в яку вертається
    let r0 = if from == "Guard" { name(kind, sk, d, "Guard", "Idle") } else if kind.is_empty() { None } else { crate::grip::name(kind, sk, d, from) }.unwrap_or(from.to_owned());
    let base = match r0.strip_prefix("own/") {
        Some(n) => own.get_animation(n),
        None => l.get_animation(&r0),
    }
    .or_else(|| l.get_animation("Idle"))?;
    let rig = Rig::new(sk);
    let like = rig.at(&l.get_animation("Sword_Idle")?, 0.1);
    let (len, looped, keys) = script(clip, kind, shield, rest == "Guard");
    let frames = solve(&rig, &rig.at(&base, 0.0), &like, len, &keys, &full);
    let mut a = bake(&rig, &frames, len);
    a.set_loop_mode(if looped { animation::LoopMode::LINEAR } else { animation::LoopMode::NONE });
    props(&mut a, &rig, kind, &frames, Some(clip));
    let _ = own.add_animation(&full, &a);
    if std::env::var("MOVES").is_ok() {
        godot_print!("MT {full} {:.1} мс", since.elapsed().as_secs_f32() * 1000.0);
    }
    Some(format!("own/{full}"))
}

/// Самі рухи: тривалість, чи по колу, ключі.
fn script(clip: &str, kind: &str, shield: bool, guarded: bool) -> (f32, bool, Vec<K>) {
    let b = beat(clip);
    // стійка боком: ліва нога попереду, права розвернута
    let (lf, rf) = ([0.0, 0.0, 0.13, -0.25, 0.0], [-0.03, 0.0, -0.16, -1.0, 0.0]);
    let two = matches!(kind, "spear" | "pole" | "staff" | "heavy" | "cross");
    match clip {
        "Bow_Shot" => {
            let bow = |x: f32, y: f32, z: f32, tip: f32| h([x, y, z], [-0.05, 1.0, tip]).edge(0.0, 0.03, 1.0).elb(0.7, -0.5, 0.0);
            let side = K { turn: -1.0, hip: -0.55, lf, rf, drop: 0.02, ..Z };
            let aim = K { l: Some(bow(-0.03, 0.23, 0.6, 0.0)), turn: -1.2, lean: -0.03, nod: 0.06, ..side };
            let loose = K { l: Some(bow(-0.02, 0.22, 0.62, 0.22)), r: Some(h([-0.33, 0.24, -0.1], [-0.1, 0.9, -0.3]).elb(-0.8, 0.0, -0.8)), ..aim };
            (2.0, false, vec![
                Z,
                K { t: 0.2, r: Some(h([-0.2, 0.33, -0.12], [0.1, 0.55, -0.8]).elb(-0.7, 1.0, 0.25)), l: Some(bow(0.16, -0.02, 0.42, 0.2)), turn: -0.45, hip: -0.3, lf: [0.0, 0.03, 0.08, -0.12, 0.0], rf: [-0.02, 0.0, -0.08, -0.5, 0.0], ..Z },
                K { t: 0.42, pull: Some(0.17), l: Some(bow(0.02, 0.05, 0.5, 0.1)), nod: 0.18, ..side },
                K { t: 0.74, pull: Some(0.62), ..aim },
                K { t: b, pull: Some(0.64), ..aim },
                K { t: b + 0.06, e: E::Slow, ..loose },
                K { t: b + 0.42, ..loose },
                K { t: 2.0, ..Z },
            ])
        }
        "Crossbow_Shot" => {
            let hold = |p: [f32; 3], up: f32| h(p, [0.02, up, 1.0]).edge(1.0, 0.0, 0.0).elb(-1.0, -0.3, -0.3);
            let aim = K { r: Some(hold([-0.12, 0.13, 0.27], 0.0)), haft: Some(0.3), turn: -0.5, hip: -0.35, lean: 0.06, nod: 0.12, lf: [0.0, 0.0, 0.14, -0.1, 0.0], rf: [-0.03, 0.0, -0.14, -0.7, 0.0], drop: 0.04, ..Z };
            // набій: ложе донизу, ліва рука тягне тятиву від плечей до зачепа
            let low = K { r: Some(h([-0.17, -0.22, 0.27], [0.3, -0.72, 0.62]).edge(0.94, 0.16, -0.27).elb(-1.0, -0.2, -0.5)), lean: 0.2, nod: 0.3, turn: -0.2, hip: -0.2, drop: 0.07, ..aim };
            (2.0, false, vec![
                Z,
                K { t: 0.34, ..aim },
                K { t: b, ..aim },
                K { t: b + 0.05, e: E::Slow, r: Some(hold([-0.13, 0.16, 0.2], 0.14)), lean: -0.05, ..aim },
                K { t: b + 0.26, ..aim },
                K { t: 1.18, haft: Some(0.36), ..low },
                K { t: 1.5, haft: Some(0.16), lean: 0.1, ..low },
                K { t: 1.68, haft: Some(0.3), ..low },
                K { t: 2.0, ..Z },
            ])
        }
        "Sling_Shot" => {
            // кулак ходить малим колом над головою, праща — великим
            let up = |a: f32| Some(h([-0.2 + 0.07 * a.cos(), 0.5, 0.07 * a.sin()], [0.5, 0.3, -0.5]).edge(-0.1, 1.0, 0.0).elb(-1.0, 0.1, 0.1));
            let side = K { turn: -0.5, hip: -0.3, lf, rf, l: Some(h([0.24, 0.02, 0.42], [-0.3, 1.0, 0.1])), ..Z };
            let mut k = vec![Z];
            for i in 0..5 {
                k.push(K { t: 0.24 + 0.1 * i as f32, e: if i == 0 { E::Soft } else { E::Slow }, r: up(-0.6 - i as f32 * 2.2), ..side });
            }
            let end = K { r: Some(h([0.02, 0.02, 0.5], [0.7, 0.3, 0.2]).edge(0.1, -0.1, 1.0)), l: Some(h([0.3, -0.2, 0.05], [0.0, 0.4, 1.0])), lean: 0.24, turn: 0.45, hip: 0.25, drop: 0.07, z: 0.1, lf: [0.0, 0.0, 0.26, 0.0, 0.0], rf: [-0.03, 0.04, -0.16, -0.5, 0.5], ..Z };
            k.extend([K { t: b, e: E::Fast, r: Some(h([-0.2, 0.42, 0.26], [0.6, 0.3, -0.2]).edge(0.0, 0.8, 0.6).elb(-1.0, 0.0, 0.1)), turn: 0.1, hip: 0.1, lean: 0.12, drop: 0.03, z: 0.05, ..end }, K { t: b + 0.16, e: E::Slow, ..end }, K { t: b + 0.4, ..end }, K { t: 1.8, ..Z }]);
            (1.8, false, k)
        }
        "Axe_Throw" | "Spear_Throw" | "Torch_Throw" => {
            let spear = clip == "Spear_Throw";
            let l = Some(h([0.2, 0.06, 0.46], [-0.4, 1.0, 0.1]));
            let back = if spear { h([-0.33, 0.3, -0.2], [0.12, 0.12, 1.0]).edge(1.0, 0.35, 0.0).elb(-1.0, -0.4, -0.2) } else { h([-0.3, 0.34, -0.16], [0.1, 0.5, -0.8]).edge(0.0, 0.85, 0.5).elb(-1.0, 0.0, 0.2) };
            let let_go = if spear { h([-0.16, 0.34, 0.42], [0.0, 0.0, 1.0]).edge(1.0, 0.5, 0.0).elb(-1.0, -0.3, 0.0) } else { h([-0.14, 0.34, 0.42], [0.0, 0.7, 0.7]).edge(0.0, -0.5, 0.8) };
            let end = K { r: Some(h([0.06, -0.3, 0.42], [0.2, 0.0, 1.0])), l: Some(h([0.32, -0.22, -0.05], [0.0, 0.4, 1.0])), lean: 0.4, turn: 0.5, hip: 0.3, drop: 0.1, z: 0.16, lf: [0.0, 0.0, 0.34, 0.0, 0.0], rf: [-0.03, 0.05, -0.14, -0.4, 0.6], ..Z };
            (1.8, false, vec![
                Z,
                K { t: 0.42, r: Some(back), l, turn: -0.9, hip: -0.55, lean: -0.16, z: -0.06, lf: [0.0, 0.0, 0.22, -0.1, 0.0], rf, ..Z },
                K { t: 0.52, r: Some(back), l, turn: -0.95, hip: -0.4, lean: -0.18, z: -0.04, lf: [0.0, 0.0, 0.34, 0.0, 0.0], rf, ..Z },
                K { t: b, e: E::Fast, r: Some(let_go), turn: 0.15, hip: 0.15, lean: 0.14, drop: 0.05, z: 0.08, ..end },
                K { t: b + 0.18, e: E::Slow, ..end },
                K { t: b + 0.32, ..end },
                // нова зброя з-за пояса
                K { t: 1.4, r: Some(h([-0.22, -0.42, -0.06], [0.1, 0.5, 0.9])), lean: 0.05, ..Z },
                K { t: 1.8, ..Z },
            ])
        }
        "Hammer_Smash" => {
            let g = Some(-0.14);
            let step = [0.0, 0.0, 0.36, 0.0, 0.0];
            let down = K { r: Some(h([-0.03, -0.34, 0.5], [0.02, -0.3, 1.0]).edge(0.0, -1.0, -0.3)), haft: g, lean: 0.55, turn: 0.2, hip: 0.1, drop: 0.2, z: 0.2, nod: 0.1, lf: step, rf: [-0.02, 0.05, -0.12, -0.3, 0.5], ..Z };
            let up = K { r: Some(h([-0.1, 0.5, 0.02], [-0.05, 0.35, -0.95]).edge(0.0, 0.95, 0.35).elb(-1.0, 0.2, 0.3)), haft: g, lean: -0.22, turn: -0.3, hip: -0.2, z: -0.08, drop: -0.01, nod: 0.1, lf: [0.0, 0.08, 0.1, 0.0, -0.2], rf: [-0.04, 0.0, -0.12, -0.5, 0.0], ..Z };
            (1.7, false, vec![
                Z,
                K { t: 0.4, ..up },
                K { t: 0.5, z: 0.0, lf: [0.0, 0.06, 0.3, 0.0, -0.2], ..up },
                K { t: 0.61, e: E::Fast, r: Some(h([-0.06, 0.34, 0.4], [0.0, 0.75, 0.66]).edge(0.0, -0.66, 0.75).elb(-1.0, -0.3, 0.0)), haft: g, lean: 0.12, z: 0.12, drop: 0.08, lf: step, rf: [-0.04, 0.02, -0.12, -0.4, 0.2], ..Z },
                K { t: b, e: E::Slow, ..down },
                K { t: b + 0.05, r: Some(h([-0.03, -0.3, 0.5], [0.02, -0.2, 1.0]).edge(0.0, -1.0, -0.2)), ..down },
                K { t: b + 0.26, ..down },
                K { t: 1.7, ..Z },
            ])
        }
        "Axe_Cleave" | "Halberd_Cleave" => {
            // косий удар: від правого плеча до лівого коліна
            let g = Some(if clip == "Halberd_Cleave" { -0.42 } else { -0.15 });
            let (lf, rf) = ([0.03, 0.0, 0.3, 0.0, 0.0], [-0.05, 0.03, -0.14, -0.5, 0.3]);
            let up = K { r: Some(h([-0.26, 0.32, 0.0], [-0.45, 0.75, -0.5]).edge(-0.3, 0.45, 0.9).elb(-1.0, -0.1, -0.2)), haft: g, lean: -0.1, turn: -0.75, hip: -0.4, z: -0.05, lf: [0.0, 0.05, 0.1, 0.0, -0.1], rf: [-0.05, 0.0, -0.14, -0.7, 0.0], ..Z };
            let low = K { r: Some(h([0.14, -0.28, 0.3], [0.8, -0.4, 0.45]).edge(0.4, -0.5, -0.75).elb(-0.6, -0.8, 0.0)), haft: g, lean: 0.32, turn: 0.75, hip: 0.35, z: 0.16, drop: 0.13, lf, rf, ..Z };
            (1.6, false, vec![
                Z,
                K { t: 0.38, ..up },
                K { t: 0.47, z: 0.0, turn: -0.85, lf: [0.02, 0.04, 0.24, 0.0, -0.1], ..up },
                K { t: 0.58, e: E::Fast, r: Some(h([-0.12, 0.2, 0.38], [-0.45, 0.4, 0.85]).edge(0.65, -0.45, 0.6).elb(-1.0, -0.4, 0.0)), haft: g, lean: 0.12, turn: -0.1, z: 0.1, drop: 0.05, lf, rf, ..Z },
                K { t: b, r: Some(h([0.0, -0.1, 0.46], [0.15, -0.12, 1.0]).edge(0.75, -0.65, -0.1).elb(-0.8, -0.6, 0.0)), haft: g, lean: 0.3, turn: 0.35, hip: 0.2, z: 0.16, drop: 0.12, lf, rf, ..Z },
                K { t: b + 0.14, e: E::Slow, ..low },
                K { t: b + 0.3, ..low },
                K { t: 1.26, r: Some(h([-0.16, -0.16, 0.32], [0.1, 0.95, 0.3])), haft: g, lean: 0.06, turn: 0.1, z: 0.05, drop: 0.04, ..Z },
                K { t: 1.6, ..Z },
            ])
        }
        "Scythe_Sweep" => {
            let g = Some(-0.42);
            let (lf, rf) = ([0.08, 0.0, 0.18, 0.1, 0.0], [-0.08, 0.02, -0.1, -0.5, 0.2]);
            let at = |x: f32, z: f32, dx: f32, dz: f32| Some(h([x, -0.24, z], [dx, -0.42, dz]).edge(dz, 0.0, -dx).elb(-0.8, -0.5, -0.2));
            let end = K { r: at(0.1, 0.3, 0.8, 0.45), haft: g, lean: 0.3, turn: 0.7, hip: 0.4, drop: 0.12, z: 0.1, lf, rf, ..Z };
            (1.6, false, vec![
                Z,
                K { t: 0.4, r: at(-0.34, 0.12, -0.85, 0.25), haft: Some(-0.36), lean: 0.2, turn: -0.75, hip: -0.4, drop: 0.08, lf, rf, ..Z },
                K { t: 0.48, r: at(-0.34, 0.1, -0.88, 0.2), haft: Some(-0.36), lean: 0.2, turn: -0.8, hip: -0.4, drop: 0.09, lf, rf, ..Z },
                K { t: b, e: E::Fast, r: at(-0.06, 0.42, 0.05, 0.95), haft: g, lean: 0.34, turn: 0.1, hip: 0.1, drop: 0.13, z: 0.1, lf, rf, ..Z },
                K { t: b + 0.16, e: E::Slow, ..end },
                K { t: b + 0.32, ..end },
                K { t: 1.6, ..Z },
            ])
        }
        "Staff_Swing" => {
            let (lf, rf) = ([0.0, 0.0, 0.24, 0.0, 0.0], [-0.03, 0.03, -0.12, -0.5, 0.3]);
            (1.3, false, vec![
                Z,
                K { t: 0.32, r: Some(h([-0.24, 0.22, 0.02], [-0.3, 0.8, -0.45]).elb(-1.0, -0.2, 0.0)), haft: Some(-0.4), lean: -0.08, turn: -0.6, hip: -0.3, lf: [0.0, 0.03, 0.1, 0.0, 0.0], rf, ..Z },
                K { t: b, e: E::Fast, r: Some(h([-0.02, 0.06, 0.46], [0.1, 0.1, 1.0])), haft: Some(-0.42), lean: 0.24, turn: 0.3, hip: 0.2, z: 0.12, drop: 0.08, lf, rf, ..Z },
                K { t: b + 0.16, e: E::Slow, r: Some(h([0.0, -0.02, 0.45], [0.2, -0.05, 1.0])), haft: Some(-0.42), lean: 0.26, turn: 0.4, hip: 0.25, z: 0.12, drop: 0.09, lf, rf, ..Z },
                K { t: 1.3, ..Z },
            ])
        }
        "Stock_Bash" => {
            let (lf, rf) = ([0.0, 0.0, 0.24, 0.0, 0.0], [-0.03, 0.03, -0.12, -0.5, 0.3]);
            let hit = K { r: Some(h([-0.02, 0.06, 0.46], [0.35, 0.8, -0.45]).elb(-1.0, -0.1, 0.0)), haft: Some(0.3), turn: 0.45, hip: 0.25, lean: 0.24, z: 0.12, drop: 0.07, lf, rf, ..Z };
            (1.2, false, vec![Z, K { t: 0.3, r: Some(h([-0.26, -0.12, -0.02], [0.45, 0.6, 0.3])), haft: Some(0.32), turn: -0.6, hip: -0.3, lean: -0.05, lf: [0.0, 0.03, 0.1, 0.0, 0.0], rf, ..Z }, K { t: b, e: E::Fast, ..hit }, K { t: b + 0.14, ..hit }, K { t: 1.2, ..Z }])
        }
        "Spear_Thrust" => {
            let (lf, rf) = ([0.0, 0.0, 0.42, 0.0, 0.0], [-0.04, 0.05, -0.2, -0.7, 0.45]);
            let hit = K { r: Some(h([-0.13, -0.16, 0.34], [0.04, 0.02, 1.0]).edge(0.1, -1.0, 0.0).elb(-0.9, -0.1, -0.7)), haft: Some(0.24), lean: 0.3, turn: -0.1, z: 0.24, drop: 0.13, lf, rf, ..Z };
            let back = K { r: Some(h([-0.27, -0.2, -0.17], [0.13, 0.05, 1.0]).edge(0.0, -1.0, 0.0).elb(-0.6, 0.1, -1.0)), haft: Some(0.55), lean: 0.02, turn: -0.75, hip: -0.45, z: -0.08, drop: 0.07, lf: [0.0, 0.0, 0.16, 0.0, 0.0], rf: [-0.04, 0.0, -0.2, -0.9, 0.0], ..Z };
            (1.3, false, vec![Z, K { t: 0.3, ..back }, K { t: 0.38, lf: [0.0, 0.05, 0.28, 0.0, -0.1], ..back }, K { t: b, e: E::Fast, ..hit }, K { t: b + 0.12, ..hit }, K { t: b + 0.3, ..back }, K { t: 1.3, ..Z }])
        }
        "Shield_Thrust" => {
            // щит прикриває, спис б'є з-під руки
            let (lf, rf) = ([0.0, 0.0, 0.36, 0.0, 0.0], [-0.04, 0.05, -0.18, -0.6, 0.45]);
            let back = K { r: Some(h([-0.31, -0.12, -0.16], [0.14, 0.06, 1.0]).edge(0.0, -1.0, 0.0).elb(-0.6, 0.1, -1.0)), l: Some(h([0.14, 0.0, 0.36], [-0.1, 1.0, 0.0]).edge(-0.1, 0.0, 1.0)), turn: -0.65, hip: -0.35, lean: -0.05, z: -0.05, drop: 0.05, lf: [0.0, 0.0, 0.12, 0.0, 0.0], rf: [-0.04, 0.0, -0.18, -0.8, 0.0], ..Z };
            let hit = K { r: Some(h([-0.15, -0.08, 0.46], [0.05, 0.1, 1.0]).edge(0.1, -1.0, 0.1).elb(-0.8, -0.3, -0.5)), l: Some(h([0.27, -0.05, 0.22], [0.0, 1.0, 0.0]).edge(0.4, 0.0, 1.0)), turn: 0.35, hip: 0.15, lean: 0.24, z: 0.2, drop: 0.1, lf, rf, ..Z };
            (1.25, false, vec![Z, K { t: 0.3, ..back }, K { t: 0.36, ..back }, K { t: b, e: E::Fast, ..hit }, K { t: b + 0.12, ..hit }, K { t: 1.25, ..Z }])
        }
        "Dagger_Stab" => {
            // два швидкі випади: перший дразнить, другий у тіло
            let (lf, rf) = ([0.0, 0.0, 0.1, 0.0, 0.0], [0.0, 0.0, 0.3, 0.1, 0.0]);
            let l = Some(h([0.2, 0.02, 0.3], [-0.6, 0.8, 0.2]));
            let near = |x: f32, y: f32| h([x, y, 0.05], [0.2, 0.25, 1.0]).elb(-0.9, -0.5, -0.8);
            let far = |y: f32| h([-0.08, y, 0.58], [0.25, 0.35, 0.9]).edge(0.0, -0.7, 0.7).elb(-0.8, -0.8, 0.0);
            let hit = K { r: Some(far(0.0)), l: Some(h([0.3, -0.1, -0.02], [0.0, 0.7, 0.7])), turn: 0.6, hip: 0.35, lean: 0.24, z: 0.24, drop: 0.13, lf: [0.0, 0.05, -0.08, 0.0, 0.5], rf, ..Z };
            (1.05, false, vec![
                Z,
                K { t: 0.12, r: Some(near(-0.28, -0.1)), l, turn: -0.45, hip: -0.2, drop: 0.06, lean: 0.05, lf, ..Z },
                K { t: 0.23, e: E::Fast, r: Some(far(0.14)), l, turn: 0.35, hip: 0.1, lean: 0.12, z: 0.06, drop: 0.07, lf, ..Z },
                K { t: 0.34, r: Some(near(-0.3, -0.2)), l, turn: -0.5, hip: -0.25, lean: 0.1, z: 0.08, drop: 0.1, lf, rf: [0.0, 0.05, 0.1, 0.0, 0.0], ..Z },
                K { t: b, e: E::Fast, ..hit },
                K { t: b + 0.12, ..hit },
                K { t: 1.05, ..Z },
            ])
        }
        "Twin_Slash" => {
            // правий клинок ріже навскіс, лівий слідом
            let st = [0.0, 0.0, 0.26, 0.0, 0.0];
            let r0 = h([-0.32, 0.26, 0.02], [-0.3, 0.8, -0.4]).edge(-0.2, 0.3, 0.9).elb(-1.0, 0.0, -0.2);
            let r1 = h([0.02, -0.12, 0.42], [0.55, 0.2, 0.8]).edge(0.8, -0.4, -0.3);
            let r2 = h([0.1, -0.26, 0.22], [0.9, -0.1, 0.3]).edge(0.3, -0.4, -0.9);
            let flip = v3(-1.0, 1.0, 1.0);
            let m = |q: H| H(q.0 * flip, q.1 * flip, q.2 * flip, q.3 * flip);
            (1.1, false, vec![
                Z,
                K { t: 0.18, r: Some(r0), l: Some(h([0.24, -0.1, 0.24], [-0.4, 0.8, 0.5])), turn: -0.6, hip: -0.3, lean: -0.04, lf: [0.0, 0.05, 0.1, 0.0, 0.0], ..Z },
                K { t: 0.3, e: E::Fast, r: Some(r1), l: Some(m(r0)), turn: 0.45, hip: 0.25, lean: 0.14, z: 0.1, drop: 0.07, lf: st, ..Z },
                K { t: 0.36, r: Some(r2), l: Some(m(r0)), turn: 0.6, hip: 0.3, lean: 0.14, z: 0.12, drop: 0.08, lf: st, ..Z },
                K { t: b + 0.02, e: E::Fast, r: Some(r2), l: Some(m(r1)), turn: -0.35, lean: 0.2, z: 0.16, drop: 0.1, lf: st, ..Z },
                K { t: b + 0.12, e: E::Slow, r: Some(r2), l: Some(m(r2)), turn: -0.55, hip: -0.1, lean: 0.2, z: 0.16, drop: 0.1, lf: st, ..Z },
                K { t: 1.1, ..Z },
            ])
        }
        "Axe_Chop" => {
            let (lf, rf) = ([0.0, 0.0, 0.1, 0.0, 0.0], [0.0, 0.0, 0.28, 0.1, 0.0]);
            let l = Some(if shield { h([0.16, 0.0, 0.36], [-0.1, 1.0, 0.0]).edge(-0.1, 0.0, 1.0) } else { h([0.26, 0.0, 0.3], [-0.5, 0.8, 0.2]) });
            let l2 = Some(if shield { h([0.3, -0.06, 0.16], [0.0, 1.0, 0.0]).edge(0.5, 0.0, 1.0) } else { h([0.34, -0.2, 0.0], [0.0, 0.6, 0.8]) });
            let up = K { r: Some(h([-0.3, 0.38, -0.06], [-0.1, 0.6, -0.8]).edge(0.0, 0.8, 0.6).elb(-1.0, 0.1, 0.2)), l, turn: -0.6, hip: -0.3, lean: -0.12, z: -0.03, lf, ..Z };
            let hit = K { r: Some(h([-0.04, -0.12, 0.5], [0.1, 0.05, 1.0]).edge(0.1, -1.0, 0.1)), l: l2, turn: 0.5, hip: 0.3, lean: 0.3, z: 0.2, drop: 0.11, lf: [0.0, 0.04, -0.06, 0.0, 0.4], rf, ..Z };
            let low = K { r: Some(h([0.04, -0.3, 0.4], [0.35, -0.35, 0.9]).edge(0.2, -0.9, -0.35)), ..hit };
            (1.2, false, vec![
                Z,
                K { t: 0.28, ..up },
                K { t: 0.36, rf: [0.0, 0.05, 0.12, 0.0, 0.0], ..up },
                K { t: 0.44, e: E::Fast, r: Some(h([-0.16, 0.24, 0.38], [-0.05, 0.75, 0.6]).edge(0.05, -0.6, 0.75).elb(-1.0, -0.3, 0.0)), l, turn: 0.1, lean: 0.12, z: 0.12, drop: 0.06, lf, rf, ..Z },
                K { t: b, ..hit },
                K { t: b + 0.12, e: E::Slow, ..low },
                K { t: b + 0.24, ..low },
                K { t: 1.2, ..Z },
            ])
        }
        "Shield_Bash" => {
            let (lf, rf) = ([0.0, 0.0, 0.4, 0.0, 0.0], [-0.03, 0.05, -0.16, -0.5, 0.45]);
            let hit = K { l: Some(h([0.02, 0.06, 0.52], [-0.1, 1.0, 0.1]).edge(-0.05, 0.0, 1.0)), r: Some(h([-0.36, -0.2, -0.08], [-0.1, 0.6, 0.8])), turn: -0.55, hip: -0.2, lean: 0.3, z: 0.26, drop: 0.13, lf, rf, ..Z };
            (1.05, false, vec![
                Z,
                K { t: 0.24, l: Some(h([0.2, 0.0, 0.16], [0.0, 1.0, 0.0]).edge(-0.2, 0.0, 1.0)), r: Some(h([-0.3, -0.1, 0.0], [-0.1, 0.8, 0.5])), turn: 0.4, hip: 0.25, lean: 0.05, z: -0.05, drop: 0.09, lf: [0.0, 0.02, 0.1, 0.0, 0.0], ..Z },
                K { t: b, e: E::Fast, ..hit },
                K { t: b + 0.15, ..hit },
                K { t: 1.05, ..Z },
            ])
        }
        "Ride_Thrust" | "Ride_Chop" => {
            let r = if clip == "Ride_Thrust" { [h([-0.3, 0.02, -0.12], [0.1, -0.05, 1.0]).elb(-1.0, -0.2, -0.6), h([-0.16, 0.0, 0.46], [0.04, -0.2, 1.0]).elb(-1.0, -0.3, -0.2)] } else { [h([-0.34, 0.4, -0.08], [-0.2, 0.7, -0.6]).edge(0.0, 0.7, 0.7).elb(-1.0, 0.1, 0.1), h([-0.26, -0.24, 0.4], [-0.1, -0.25, 1.0]).edge(0.0, -1.0, 0.0)] };
            (1.1, false, vec![Z, K { t: 0.3, r: Some(r[0]), turn: -0.5, lean: -0.08, ..Z }, K { t: b, e: E::Fast, r: Some(r[1]), turn: 0.3, lean: 0.34, ..Z }, K { t: b + 0.16, r: Some(r[1]), turn: 0.3, lean: 0.34, ..Z }, K { t: 1.1, ..Z }])
        }
        "Guard" => {
            let (lf, rf) = ([0.02, 0.0, 0.16, 0.0, 0.0], [-0.05, 0.0, -0.16, -0.6, 0.0]);
            let s = K { lean: 0.12, drop: 0.12, turn: -0.35, hip: -0.25, lf, rf, ..Z };
            let k = if shield {
                K { l: Some(h([0.05, 0.08, 0.36], [-0.05, 1.0, 0.05]).edge(-0.05, 0.0, 1.0)), r: Some(if kind == "guard" { h([-0.3, -0.14, -0.02], [0.12, 0.12, 1.0]).edge(0.0, -1.0, 0.1).elb(-0.7, 0.0, -1.0) } else { h([-0.3, -0.16, 0.1], [0.12, 0.8, 0.5]) }), ..s }
            } else {
                match kind {
                    "spear" => K { r: Some(h([-0.25, -0.2, -0.05], [0.12, 0.16, 1.0]).edge(0.0, -1.0, 0.0).elb(-0.8, 0.0, -1.0)), haft: Some(0.42), ..s },
                    // древко впоперек перед грудьми
                    "pole" | "staff" => K { r: Some(h([-0.25, -0.02, 0.3], [-0.55, 0.8, 0.1])), haft: Some(-0.5), turn: -0.1, hip: -0.15, ..s },
                    "heavy" => K { r: Some(h([-0.1, 0.0, 0.34], [-0.4, 0.9, -0.05])), haft: Some(-0.16), turn: -0.1, hip: -0.15, ..s },
                    "cross" => K { r: Some(h([-0.2, -0.1, 0.26], [0.7, 0.55, 0.1])), haft: Some(0.32), turn: -0.1, hip: -0.15, ..s },
                    "bow" => K { l: Some(h([0.12, 0.04, 0.4], [0.35, 0.95, 0.0]).edge(0.0, 0.0, 1.0)), r: Some(h([-0.2, 0.05, 0.26], [0.4, 0.8, 0.2])), ..s },
                    "two" => K { r: Some(h([-0.16, 0.02, 0.32], [0.7, 0.7, 0.1])), l: Some(h([0.16, -0.04, 0.38], [-0.7, 0.7, 0.1])), ..s },
                    _ => K { r: Some(h([-0.12, 0.05, 0.36], [0.6, 0.8, 0.1])), l: Some(h([0.22, 0.02, 0.28], [-0.5, 0.8, 0.2])), ..s },
                }
            };
            (2.6, true, vec![k, K { t: 1.3, drop: 0.14, lean: 0.14, ..k }, K { t: 2.6, ..k }])
        }
        "Hurt_Light" => {
            let y = if guarded { 0.6 } else { 1.0 };
            (0.6, false, vec![Z, K { t: 0.1, e: E::Slow, lean: -0.16 * y, turn: 0.28 * y, hip: 0.1 * y, z: -0.05, drop: 0.03, nod: -0.25 * y, look: 0.2 * y, ..Z }, K { t: 0.24, lean: 0.06, turn: 0.12, drop: 0.04, z: -0.03, ..Z }, K { t: 0.6, ..Z }])
        }
        "Hurt_Hard" => {
            let y = if guarded { 0.6 } else { 1.0 };
            let foot = [-0.05, 0.0, -0.34, -0.4, 0.0];
            (1.0, false, vec![
                Z,
                K { t: 0.1, e: E::Slow, lean: -0.36 * y, turn: -0.4 * y, hip: -0.15, side: 0.1, z: -0.12, drop: 0.03, nod: -0.4 * y, look: -0.2, rf: [-0.03, 0.07, -0.18, -0.2, -0.1], ..Z },
                K { t: 0.24, lean: -0.12 * y, turn: -0.35 * y, hip: -0.2, z: -0.22, drop: 0.13, nod: 0.1, rf: foot, ..Z },
                K { t: 0.42, lean: 0.22 * y, turn: -0.15, hip: -0.15, z: -0.2, drop: 0.12, nod: 0.25, rf: foot, ..Z },
                K { t: 0.78, lean: 0.05, z: -0.04, drop: 0.03, rf: [-0.02, 0.05, -0.1, -0.1, 0.1], ..Z },
                K { t: 1.0, ..Z },
            ])
        }
        "Die_Back" => {
            // відкидає на спину
            let r = |y: f32| Some(h([-0.5, y, -0.16], [-0.75, 0.0, -0.6]).elb(-0.6, 0.3, -0.3));
            let l = |y: f32| Some(h([0.5, y, 0.12], [0.5, 0.1, 0.8]).elb(0.6, 0.3, -0.3));
            let down = K { r: r(-0.05), l: l(-0.05), pitch: -1.5, lean: 0.06, drop: 0.79, z: -0.62, lf: [0.07, 0.02, 0.12, 0.35, -1.0], rf: [-0.06, 0.02, 0.05, -0.4, -1.1], nod: -0.05, look: 0.35, ..Z };
            (1.35, false, vec![
                Z,
                K { t: 0.12, e: E::Slow, r: Some(h([-0.44, 0.06, 0.24], [-0.4, 0.9, 0.2])), l: Some(h([0.42, 0.06, 0.26], [0.4, 0.9, 0.2])), lean: -0.34, z: -0.1, nod: -0.35, drop: 0.02, ..Z },
                K { t: 0.32, r: Some(h([-0.5, 0.14, 0.1], [-0.6, 0.7, 0.1])), l: Some(h([0.5, 0.18, 0.16], [0.6, 0.7, 0.1])), lean: -0.3, pitch: -0.25, z: -0.28, drop: 0.1, nod: 0.1, lf: [0.0, 0.03, 0.06, 0.0, -0.3], rf: [-0.04, 0.0, -0.22, -0.2, 0.0], ..Z },
                K { t: 0.66, e: E::Fast, pitch: -1.35, lean: -0.05, drop: 0.76, z: -0.6, nod: 0.2, r: r(0.12), l: l(0.14), lf: [0.05, 0.12, 0.14, 0.2, -0.8], rf: [-0.05, 0.05, 0.0, -0.3, -0.7], ..down },
                K { t: 0.76, e: E::Slow, drop: 0.765, r: r(0.0), l: l(0.0), ..down },
                K { t: 0.92, ..down },
                K { t: 1.35, ..down },
            ])
        }
        "Die_Knees" => {
            // коліна, тоді долілиць
            let kn = |l: f32, r: f32| ([0.03, 0.12, l, 0.1, 1.4], [-0.03, 0.12, r, -0.1, 1.4]);
            let (lf, rf) = kn(-0.45, -0.3);
            let knees = K { drop: 0.47, z: 0.05, lean: 0.12, nod: 0.45, r: Some(h([-0.3, -0.42, 0.1], [-0.35, -0.5, 0.8])), l: Some(h([0.06, -0.2, 0.2], [-0.4, 0.8, 0.2])), lf, rf, ..Z };
            let (lf, rf) = kn(-0.78, -0.5);
            let down = K { pitch: 1.42, lean: 0.06, drop: 0.79, z: 0.34, nod: -0.25, look: 0.9, r: Some(h([-0.42, -0.06, 0.26], [-0.4, 0.0, 0.9]).elb(-1.0, 0.4, 0.0)), l: Some(h([0.36, -0.06, 0.12], [0.2, 0.0, 1.0]).elb(1.0, 0.5, 0.0)), lf, rf, ..Z };
            (1.7, false, vec![
                Z,
                K { t: 0.14, e: E::Slow, lean: 0.35, drop: 0.08, z: -0.08, nod: 0.3, l: Some(h([0.06, -0.16, 0.2], [-0.4, 0.8, 0.2])), ..Z },
                K { t: 0.46, e: E::Fast, ..knees },
                K { t: 0.58, drop: 0.45, lean: 0.02, nod: 0.2, ..knees },
                K { t: 0.84, lean: 0.18, side: 0.06, ..knees },
                K { t: 1.16, e: E::Fast, drop: 0.77, ..down },
                K { t: 1.24, e: E::Slow, drop: 0.775, ..down },
                K { t: 1.4, ..down },
                K { t: 1.7, ..down },
            ])
        }
        "Die_Spin" => {
            // удар розвертає, і людина падає на бік
            let down = K { spin: 1.7, roll: -1.42, lean: 0.25, drop: 0.73, x: 0.44, nod: 0.25, look: 0.1, r: Some(h([0.12, -0.02, 0.38], [0.3, 0.05, 0.9]).elb(-0.2, 1.0, 0.2)), l: Some(h([0.3, -0.12, 0.3], [0.9, 0.0, 0.4]).elb(0.4, 0.0, 0.8)), lf: [-0.42, 0.02, -0.06, 0.2, 0.7], rf: [-0.24, 0.13, -0.1, 0.2, 0.7], ..Z };
            (1.35, false, vec![
                Z,
                K { t: 0.12, e: E::Slow, turn: 0.6, hip: 0.2, lean: -0.1, side: -0.1, nod: -0.2, look: 0.4, l: Some(h([0.45, 0.02, 0.0], [0.3, 0.8, 0.3])), ..Z },
                K { t: 0.36, spin: 0.9, turn: 0.35, hip: 0.1, lean: 0.12, drop: 0.12, x: 0.08, r: Some(h([-0.36, 0.0, 0.26], [-0.3, 0.6, 0.6])), l: Some(h([0.44, 0.1, 0.1], [0.4, 0.8, 0.2])), lf: [0.05, 0.0, 0.1, 0.2, 0.0], rf: [0.06, 0.05, -0.05, 0.3, 0.3], ..Z },
                K { t: 0.72, e: E::Fast, drop: 0.7, roll: -1.3, ..down },
                K { t: 0.84, e: E::Slow, ..down },
                K { t: 1.35, ..down },
            ])
        }
        _ => {
            // радість перемоги: зброя вгору двічі
            let up = |y: f32| match kind {
                "bow" => (Some(h([-0.26, y * 0.8, 0.12], [0.1, 0.4, 0.9]).elb(-1.0, 0.0, 0.1)), Some(h([0.24, y, 0.08], [0.15, 1.0, 0.0]).edge(0.3, 0.0, 1.0).elb(1.0, 0.0, 0.1))),
                _ => (Some(h([-0.26, y, 0.08], if two { [0.35, 1.0, 0.0] } else { [-0.1, 1.0, 0.1] }).elb(-1.0, 0.0, 0.1)), Some(if shield { h([0.32, 0.0, 0.24], [0.1, 1.0, 0.0]).edge(0.4, 0.0, 1.0) } else { h([0.3, y * 0.55, 0.16], [0.2, 0.8, 0.4]).elb(1.0, -0.2, 0.0) })),
            };
            let (hi, lo) = (up(0.6), up(0.32));
            let a = K { r: hi.0, l: hi.1, lean: -0.12, nod: -0.22, drop: -0.01, lf: [0.05, 0.0, 0.03, 0.15, 0.0], rf: [-0.05, 0.0, 0.0, -0.15, 0.0], ..Z };
            let b = K { r: lo.0, l: lo.1, lean: 0.04, nod: -0.05, drop: 0.07, ..a };
            (2.2, false, vec![Z, K { t: 0.28, ..b }, K { t: 0.46, e: E::Slow, ..a }, K { t: 0.72, ..b }, K { t: 0.9, e: E::Slow, ..a }, K { t: 1.16, ..b }, K { t: 1.34, e: E::Slow, ..a }, K { t: 1.7, ..a }, K { t: 2.2, ..Z }])
        }
    }
}

// ---------- розв'язання ----------
fn slerp(a: Basis, b: Basis, k: f32) -> Basis {
    let (p, mut q) = (a.get_quaternion(), b.get_quaternion());
    if p.dot(q) < 0.0 {
        q = Quaternion::new(-q.x, -q.y, -q.z, -q.w);
    }
    Basis::from_quaternion(p.slerp(q, k).normalized())
}
/// Кисть у світі постаті: місце, поворот, лікоть.
type Fix = (Vector3, Basis, Vector3);
fn solve(rig: &Rig, b0: &Body, like: &Body, len: f32, keys: &[K], tag: &str) -> Vec<(f64, Body)> {
    let g0 = rig.globals(b0);
    let chest = rig.b("spine_03");
    let foot = |s: &str| rig.b(&format!("foot_{s}"));
    // де кисті у стійці
    let still = |s: &str| -> Fix {
        let m = g0[rig.b(&format!("hand_{s}"))];
        let q = m.basis.orthonormalized();
        let (sh, el) = (g0[rig.b(&format!("upperarm_{s}"))].origin, g0[rig.b(&format!("lowerarm_{s}"))].origin);
        (m.origin + q * crate::grip::PALM - g0[chest].origin, q, el - (sh + m.origin) * 0.5)
    };
    let rest = [still("r"), still("l")];
    let debug = std::env::var("MOVES").is_ok();
    let n = (len * 30.0).round().max(1.0) as i32;
    // випади тримають древко прямо, у рубальних ударах зап'ясток гнеться не далі, ніж у живої людини
    let limit = if tag.contains("Thrust") || tag.contains("Spear_Throw") || tag.contains("_Shot") { 96.0f32 } else if tag.starts_with("Dagger") { 86.0 } else { 68.0 }.to_radians();
    let bend = |g: &[Transform3D], s: &str| {
        let hd = g[rig.b(&format!("hand_{s}"))];
        ((hd.origin - g[rig.b(&format!("lowerarm_{s}"))].origin).normalized_or_zero(), hd.basis.orthonormalized().col_b())
    };
    let soft = |b: &Body, s: &str, x: Fix| -> Fix {
        let mut c = b.clone();
        rig.grab(&mut c, s, x.0, x.1, x.2);
        let (fore, y) = bend(&rig.globals(&c), s);
        let (a, ax) = (fore.dot(y).clamp(-1.0, 1.0).acos(), y.cross(fore));
        if a <= limit || ax.length() < 1e-3 { x } else { (x.0, Basis::from_axis_angle(ax.normalized_or_zero(), a - limit) * x.1, x.2) }
    };
    let mut out = vec![];
    for f in 0..=n {
        let t = len * f as f32 / n as f32;
        let i = keys.iter().rposition(|q| q.t <= t).unwrap_or(0).min(keys.len() - 2);
        let (p, q) = (&keys[i], &keys[i + 1]);
        let u = ((t - p.t) / (q.t - p.t)).clamp(0.0, 1.0);
        let e = match q.e {
            E::Soft => u * u * (3.0 - 2.0 * u),
            E::Fast => u.powf(1.8),
            E::Slow => 1.0 - (1.0 - u).powi(2),
        };
        let v = |f: fn(&K) -> f32| lerp(f(p), f(q), e);
        let mut b = b0.clone();
        rig.shift(&mut b, v3(v(|k| k.x), -v(|k| k.drop), v(|k| k.z)));
        let (hip, turn, lean, side) = (v(|k| k.hip), v(|k| k.turn), v(|k| k.lean), v(|k| k.side));
        rig.spin(&mut b, "pelvis", UP, hip);
        rig.spin(&mut b, "pelvis", Vector3::RIGHT, v(|k| k.pitch));
        rig.spin(&mut b, "pelvis", FW, v(|k| k.roll));
        // хребет гнеться в осях тулуба, хоч як лежить тіло
        let m = rig.globals(&b)[rig.hip].basis.orthonormalized() * g0[rig.hip].basis.orthonormalized().inverse();
        for (s, w) in [("spine_01", 0.3), ("spine_02", 0.35), ("spine_03", 0.35)] {
            rig.spin(&mut b, s, m * UP, (turn - hip) * w);
            rig.spin(&mut b, s, m * Vector3::RIGHT, lean * w);
            rig.spin(&mut b, s, m * FW, side * w);
        }
        for (s, w) in [("neck_01", 0.45), ("Head", 0.55)] {
            rig.spin(&mut b, s, m * UP, (v(|k| k.look) - turn) * w);
            rig.spin(&mut b, s, m * Vector3::RIGHT, (v(|k| k.nod) - lean * 0.85) * w);
        }
        for (s, a, z) in [("l", p.lf, q.lf), ("r", p.rf, q.rf)] {
            let d: Vec<f32> = (0..5).map(|j| lerp(a[j], z[j], e)).collect();
            let o = g0[foot(s)];
            let way = if s == "l" { 0.12 } else { -0.12 };
            let yaw = Basis::from_axis_angle(UP, d[3]);
            let knee = Basis::from_axis_angle(UP, d[3] * 0.7) * v3(way, 0.1, 1.0) + v3(0.0, v(|k| -k.pitch).max(0.0) * 1.2, 0.0);
            let turn = yaw * Basis::from_axis_angle(Vector3::RIGHT, d[4]);
            // п'ята відривається від землі, а пальці лишаються на місці
            let toe = v3(0.0, -0.06, if d[4] > 0.0 && d[4] < 1.0 { 0.13 } else { 0.0 });
            let at = o.origin + v3(d[0], d[1], d[2]) + yaw * toe - turn * toe;
            rig.reach(&mut b, rig.b(&format!("thigh_{s}")), rig.b(&format!("calf_{s}")), foot(s), at, knee);
            rig.turn(&mut b, foot(s), turn * o.basis.orthonormalized());
        }
        let c = rig.globals(&b)[chest].origin;
        // кисть ключа `k`: своя, на спільному древку чи на тятиві, інакше як у стійці
        let want = |b: &Body, k: &K, s: &str, mate: Option<Fix>| -> Fix {
            let (own, w) = if s == "r" { (k.r, 0) } else { (k.l, 1) };
            if let Some(m) = mate {
                let (z, y) = (m.1.col_c(), m.1.col_b());
                if let (Some(d), "l") = (k.haft, s) {
                    let (at, el) = (m.0 + z * d * rig.arm, elbow(s));
                    return (at, rig.ease(b, s, at, z, el), el);
                }
                if let (Some(d), "r") = (k.pull, s) {
                    let (at, el) = (m.0 - y * d, v3(-0.75, 0.12, -0.8));
                    return (at, rig.ease(b, s, at, z, el), el);
                }
            }
            match own {
                Some(H(o, d, y, el)) => {
                    let el = if el == O { elbow(s) } else { el };
                    (c + o * rig.arm, if y == O { rig.ease(b, s, c + o * rig.arm, d, el) } else { hand(d, y) }, el)
                }
                None => (c + rest[w].0, rest[w].1, rest[w].2),
            }
        };
        let blend = |b: &Body, s: &str, m: Option<Fix>| -> Fix {
            let (x, y) = (want(b, p, s, m), want(b, q, s, m));
            (x.0.lerp(y.0, e), slerp(x.1, y.1, e), x.2.normalized_or_zero().lerp(y.2.normalized_or_zero(), e))
        };
        let (r, l);
        if p.pull.is_some() || q.pull.is_some() {
            l = blend(&b, "l", None);
            r = blend(&b, "r", Some(l));
        } else {
            r = soft(&b, "r", blend(&b, "r", None));
            let x = blend(&b, "l", Some(r));
            l = if p.haft.is_some() && q.haft.is_some() { x } else { soft(&b, "l", x) };
        }
        for (s, x) in [("r", r), ("l", l)] {
            rig.grab(&mut b, s, x.0, x.1, x.2);
            rig.fist(&mut b, s, like);
        }
        if debug && (f % 3 == 0 || keys.iter().any(|k| (k.t - t).abs() < 0.017)) {
            let g = rig.globals(&b);
            let mut line = format!("MV {tag} {t:.2}");
            for (s, x) in [("r", r), ("l", l)] {
                let hd = g[rig.b(&format!("hand_{s}"))];
                let miss = (hd.origin + hd.basis.orthonormalized() * crate::grip::PALM - x.0).length();
                let (fore, y) = bend(&g, s);
                let w = fore.dot(y).clamp(-1.0, 1.0).acos().to_degrees();
                line += &format!(" {s}{}{miss:.2} w{w:.0}", if miss > 0.03 || w > 70.0 { "!" } else { " " });
            }
            godot_print!("{line}");
        }
        let spin = v(|k| k.spin);
        if spin != 0.0 {
            let y = Basis::from_axis_angle(UP, spin);
            let w = rig.base * b.pelvis;
            let o = rig.globals(&b)[rig.hip].basis.orthonormalized();
            b.pelvis = rig.base.inverse() * (y * w);
            rig.turn(&mut b, rig.hip, y * o);
        }
        out.push((t as f64, b));
    }
    out
}

// ---------- тятива, стріла, праща, кинута зброя ----------
/// Зброя в руках ворушиться сама: доріжки тятиви, стріли на ній, пращі й кинутої сокири. Без `clip` усе в спокої.
pub fn props(a: &mut Gd<Animation>, rig: &Rig, kind: &str, frames: &[(f64, Body)], clip: Option<&str>) {
    let clip = clip.unwrap_or("");
    let t0 = beat(clip) as f64;
    let show = |a: &mut Gd<Animation>, path: &str, l: &[(f64, bool)]| {
        let i = a.add_track(TrackType::VALUE);
        a.track_set_path(i, &format!("Skeleton3D/{path}:visible"));
        a.value_track_set_update_mode(i, UpdateMode::DISCRETE);
        for (t, on) in l {
            a.track_insert_key(i, *t, &on.to_variant());
        }
    };
    match kind {
        "bow" => {
            let shot = clip == "Bow_Shot";
            show(a, "Hold_l/W/Arrow", &if shot { vec![(0.0, false), (0.2, true), (t0, false)] } else { vec![(0.0, false)] });
            let s = a.add_track(TrackType::BLEND_SHAPE);
            a.track_set_path(s, "Skeleton3D/Hold_l/W/B:draw");
            if !shot {
                a.blend_shape_track_insert_key(s, 0.0, 0.0);
                return;
            }
            let (p, r) = (a.add_track(TrackType::POSITION_3D), a.add_track(TrackType::ROTATION_3D));
            for i in [p, r] {
                a.track_set_path(i, "Skeleton3D/Hold_l/W/Arrow");
            }
            let (hl, hr) = (rig.b("hand_l"), rig.b("hand_r"));
            let grip = Transform3D::new(Basis::from_euler(EulerOrder::YXZ, v3(-PI / 2.0, PI, 0.0)), v3(0.0, 0.08, 0.02));
            for (i, (t, b)) in frames.iter().enumerate() {
                let g = rig.globals(b);
                let w = Transform3D::new(g[hl].basis.orthonormalized(), g[hl].origin) * grip;
                let at = w.affine_inverse() * (g[hr].origin + g[hr].basis.orthonormalized() * v3(0.0, 0.1, 0.02));
                let on = *t >= 0.41 && *t <= t0 + 0.001;
                let after = (*t - t0) as f32;
                let k = if on { (-at.z - 0.15) / 0.55 } else if after > 0.0 && after < 0.4 { 0.14 * (-after * 11.0).exp() * if i % 2 == 0 { 1.0 } else { -1.0 } } else { 0.0 };
                a.blend_shape_track_insert_key(s, *t, k.clamp(-0.2, 1.1));
                if *t >= 0.16 && *t <= t0 + 0.04 {
                    // у пальцях стріла йде оперенням угору з сагайдака, далі лягає на лук
                    let u = ((*t as f32 - 0.2) / 0.2).clamp(0.0, 1.0);
                    let far = w.basis.inverse() * v3(0.25, -0.85, -0.3).normalized();
                    let way = far.lerp(v3(0.0, 0.035, 1.0), u * u * (3.0 - 2.0 * u)).normalized_or_zero();
                    a.position_track_insert_key(p, *t, if on { v3(0.012, 0.0, at.z.min(-0.15)) } else { at });
                    a.rotation_track_insert_key(r, *t, along(way).get_quaternion());
                }
            }
        }
        "cross" => {
            let shot = clip == "Crossbow_Shot";
            show(a, "Hold_r/W/Arrow", &if shot { vec![(0.0, true), (t0, false), (1.62, true)] } else { vec![(0.0, true)] });
            let s = a.add_track(TrackType::BLEND_SHAPE);
            a.track_set_path(s, "Skeleton3D/Hold_r/W/B:loose");
            for (t, k) in &if shot { vec![(0.0, 0.0f32), (t0, 0.0), (t0 + 0.03, 1.1), (t0 + 0.07, 0.94), (t0 + 0.11, 1.0), (1.18, 1.0), (1.5, 0.0)] } else { vec![(0.0, 0.0)] } {
                a.blend_shape_track_insert_key(s, *t, *k);
            }
        }
        "sling" => {
            let shot = clip == "Sling_Shot";
            show(a, "Hold_r/W/Arrow", &if shot { vec![(0.0, true), (t0, false), (1.5, true)] } else { vec![(0.0, true)] });
            let r = a.add_track(TrackType::ROTATION_3D);
            a.track_set_path(r, "Skeleton3D/Hold_r/W");
            let hd = rig.b("hand_r");
            let down = v3(0.0, -1.0, 0.0);
            let mut last = Quaternion::default();
            for (t, b) in frames {
                let g = rig.globals(b);
                let (t1, t0) = (*t as f32, t0 as f32);
                // оберти над головою розганяються; у мить кидка камінь летить уперед, шнури — слідом
                let left = (t0 - t1).max(0.0);
                let a0 = left * 15.0 + left * left * 4.0;
                let round = v3(-a0.cos(), 0.12, -a0.sin());
                let dir = if !shot {
                    down
                } else if t1 < t0 {
                    down.lerp(round, ((t1 - 0.08) / 0.16).clamp(0.0, 1.0))
                } else {
                    let fling = round.lerp(v3(0.1, -0.05, 1.0), ((t1 - t0) / 0.12).min(1.0));
                    fling.lerp(down, ((t1 - t0 - 0.12) / 0.3).clamp(0.0, 1.0))
                };
                let y = dir.normalized_or_zero();
                let side = if y.x.abs() < 0.9 { Vector3::RIGHT } else { FW };
                let z = side.cross(y).normalized_or_zero();
                let mut q = (g[hd].basis.orthonormalized().inverse() * Basis::from_cols(y.cross(z), y, z)).orthonormalized().get_quaternion();
                if q.dot(last) < 0.0 {
                    q = Quaternion::new(-q.x, -q.y, -q.z, -q.w);
                }
                last = q;
                a.rotation_track_insert_key(r, *t, q);
            }
        }
        "one" | "spear" | "two" => show(a, "Hold_r/W", &if matches!(clip, "Axe_Throw" | "Spear_Throw") { vec![(0.0, true), (t0, false), (1.36, true)] } else { vec![(0.0, true)] }),
        _ => {}
    }
}
/// Поворот, за якого +Z дивиться вздовж `z`.
fn along(z: Vector3) -> Basis {
    let up = if z.y.abs() < 0.95 { UP } else { FW };
    let x = up.cross(z).normalized_or_zero();
    Basis::from_cols(x, z.cross(x), z)
}

// ---------- гнучкі моделі ----------
/// Трубка в двох станах: спокій і натяг.
#[derive(Default)]
struct Tube {
    v: [Vec<Vector3>; 2],
    n: [Vec<Vector3>; 2],
}
impl Tube {
    fn add(&mut self, p: [&[Vector3]; 2], r: impl Fn(usize) -> f32) {
        const S: usize = 6;
        for i in 0..p[0].len() - 1 {
            for k in 0..S {
                for (j, c) in [(0, 0), (1, 1), (0, 1), (0, 0), (1, 0), (1, 1)] {
                    for w in 0..2 {
                        let (l, m) = (p[w], i + j);
                        let way = (l[(m + 1).min(l.len() - 1)] - l[m.saturating_sub(1)]).normalized_or_zero();
                        let x = if way.y.abs() < 0.9 { UP.cross(way) } else { way.cross(FW) }.normalized_or_zero();
                        let y = way.cross(x);
                        let a = TAU * ((k + c) % S) as f32 / S as f32;
                        let o = x * a.cos() + y * a.sin();
                        self.v[w].push(l[m] + o * r(m));
                        self.n[w].push(o);
                    }
                }
            }
        }
    }
    fn arrays(&self, w: usize) -> VarArray {
        let mut a = VarArray::new();
        a.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
        a.set(ArrayType::VERTEX.ord() as usize, &self.v[w].iter().copied().collect::<PackedVector3Array>().to_variant());
        a.set(ArrayType::NORMAL.ord() as usize, &self.n[w].iter().copied().collect::<PackedVector3Array>().to_variant());
        a
    }
}
/// Модель із трубок, що гнеться за величиною `shape` від 0 до 1.
fn flex(shape: &str, l: &[(Tube, Gd<StandardMaterial3D>)]) -> Gd<MeshInstance3D> {
    let mut m = ArrayMesh::new_gd();
    m.add_blend_shape(shape);
    m.set_blend_shape_mode(mesh::BlendShapeMode::NORMALIZED);
    for (i, (t, c)) in l.iter().enumerate() {
        let to: Array<AnyArray> = [t.arrays(1).upcast_any_array()].into_iter().collect();
        m.add_surface_from_arrays_ex(PrimitiveType::TRIANGLES, &t.arrays(0)).blend_shapes(&to).done();
        let mut c = c.clone();
        c.set_cull_mode(base_material_3d::CullMode::DISABLED);
        m.surface_set_material(i as i32, &c);
    }
    let mut n = mi(&m);
    n.set_name("B");
    n
}
/// Плечі лука й тятива; `draw` = 1 — тятиву відтягнуто на 0.55.
pub fn bow_mesh() -> Gd<MeshInstance3D> {
    let pts = |d: f32| -> Vec<Vector3> {
        (0..13)
            .map(|i| {
                let t = lerp(-1.0, 1.0, i as f32 / 12.0);
                // руків'я точно в долоні, тятива позаду
                v3(0.0, t * 0.66 * (1.0 - 0.15 * d * t * t), -(0.2 + 0.2 * d) * t * t + 0.05 * t.abs().powi(6))
            })
            .collect()
    };
    let (a, b) = (pts(0.0), pts(1.0));
    let cord = |l: &[Vector3], z: f32| vec![l[0], v3(0.0, 0.0, z), l[12]];
    let (mut wood, mut string) = (Tube::default(), Tube::default());
    wood.add([&a, &b], |i| 0.02 * (1.15 - (i as f32 - 6.0).abs() / 8.0));
    string.add([&cord(&a, -0.15), &cord(&b, -0.7)], |_| 0.004);
    flex("draw", &[(wood, paint(rgb(0.42, 0.25, 0.12))), (string, paint(rgb(0.9, 0.88, 0.8)))])
}
/// Плечі самостріла з тятивою; `loose` = 1 — тятиву спущено.
pub fn prod_mesh() -> Gd<MeshInstance3D> {
    let arc = |d: f32| -> Vec<Vector3> { (0..=12).map(|i| i as f32 / 6.0 - 1.0).map(|t| v3((0.36 + 0.03 * d) * t, 0.52 - (0.15 - 0.09 * d) * t * t, 0.055)).collect() };
    let (a, b) = (arc(0.0), arc(1.0));
    let cord = |l: &[Vector3], y: f32| vec![l[0], v3(-0.02, y, 0.082), v3(0.02, y, 0.082), l[12]];
    let (mut arms, mut string) = (Tube::default(), Tube::default());
    arms.add([&a, &b], |i| 0.016 - 0.006 * ((i as f32 - 6.0) / 6.0).abs());
    string.add([&cord(&a, 0.2), &cord(&b, 0.45)], |_| 0.004);
    flex("loose", &[(arms, steel()), (string, paint(rgb(0.88, 0.85, 0.76)))])
}
/// Стріла: вушко в нулі, вістря вздовж +Z; болт лежить на ложі самостріла.
pub fn arrow(len: f32, bolt: bool) -> Gd<Node3D> {
    let mut n = node3();
    n.set_name("Arrow");
    let at = |z: f32| if bolt { v3(0.0, 0.2 + z, 0.087) } else { v3(0.0, 0.0, z) };
    n.add_child(&art::rod(at(0.0), at(len), if bolt { 0.007 } else { 0.0055 }, &paint(rgb(0.62, 0.46, 0.28))));
    let mut c = CylinderMesh::new_gd();
    c.set_bottom_radius(0.013);
    c.set_top_radius(0.0);
    c.set_height(0.055);
    c.set_radial_segments(6);
    c.set_material(&steel());
    let mut tip = mi_at(&c, at(len + 0.02));
    if !bolt {
        tip.set_rotation(v3(PI / 2.0, 0.0, 0.0));
    }
    n.add_child(&tip);
    let mut vane = mat(rgb(0.85, 0.82, 0.74), 0.9, 0.0, 0.0);
    vane.set_cull_mode(base_material_3d::CullMode::DISABLED);
    for k in 0..2 {
        let mut q = QuadMesh::new_gd();
        q.set_size(v2(0.045, 0.1));
        q.set_material(&vane);
        let mut o = mi_at(&q, at(0.08));
        let r = Basis::from_axis_angle(if bolt { UP } else { FW }, PI / 4.0 + k as f32 * PI / 2.0);
        o.set_basis(if bolt { r } else { r * Basis::from_axis_angle(Vector3::RIGHT, PI / 2.0) });
        n.add_child(&o);
    }
    n.set_visible(bolt);
    n
}

// ---------- бій ----------
/// Удар і мить, коли він влучає (секунди за швидкості `sp`). На удар у відповідь щитоносці б'ють і щитом.
pub fn blow(f: Option<&Gd<Node3D>>, hit: &str, back: bool, sp: f32) -> (String, f32) {
    let Some(d) = f.and_then(art::armed) else { return (hit.to_owned(), 0.42) };
    if back && d.left.as_ref().is_some_and(|x| crate::grip::shield(x.model.s())) && rnd() < 0.5 {
        return ("Shield_Bash".into(), beat("Shield_Bash") / sp);
    }
    (hit.to_owned(), beat(own(crate::grip::kind(&d).unwrap_or(""), &d, false)) / sp)
}
/// Мить пострілу за швидкості `sp`.
pub fn release(f: Option<&Gd<Node3D>>, sp: f32) -> f32 {
    match f.and_then(art::armed).map(|d| own(crate::grip::kind(&d).unwrap_or(""), &d, true)) {
        None | Some("") => 0.5,
        Some(k) => beat(k) / sp,
    }
}
/// Звідки летить стріла чи закляття: лук, самостріл, верхівка посоха, а в звірів — паща.
pub fn muzzle(f: &Gd<Node3D>) -> Vector3 {
    let at = |n: &str, p: Vector3| f.get_node_or_null(n).and_then(|x| x.try_cast::<Node3D>().ok()).map(|w| w.get_global_transform() * p);
    let d = art::armed(f);
    match d.as_ref().and_then(crate::grip::kind) {
        Some("bow") => at("Skeleton3D/Hold_l/W", O),
        Some("cross") => at("Skeleton3D/Hold_r/W", v3(0.0, 0.5, 0.08)),
        Some("staff") => at("Skeleton3D/Hold_r/W", v3(0.0, 0.8, 0.0)),
        Some(_) => at("Skeleton3D/Hold_r/W", O),
        None if d.is_some() => Some(f.get_global_transform() * v3(0.0, 1.35, 0.25)),
        None => None,
    }
    .unwrap_or_else(|| {
        let b = art::bounds(f);
        f.get_global_transform() * v3(0.0, b.position.y + b.size.y * 0.72, (b.position.z + b.size.z) * 0.6)
    })
}
fn mounted(f: &Gd<Node3D>) -> bool {
    f.get_name().to_string().starts_with("Mount")
}
/// Відсах: що сильніший удар, то далі відкидає. `part` — яку частку здоров'я загону знято.
pub fn hurt(f: &Gd<Node3D>, react: &str, part: f32, fast: f32) {
    let human = art::armed(f).is_some() || mounted(f);
    art::play(f, if !human { react } else if part > 0.28 { "Hurt_Hard" } else { "Hurt_Light" }, 0.05, fast.min(5.0));
    if fast > 5.0 {
        return;
    }
    let guard = f.has_meta("rest") && f.get_meta("rest").to_string() == "Guard";
    let k = (0.1 + 0.75 * part.clamp(0.0, 1.0).sqrt()) * if guard { 0.5 } else { 1.0 };
    let t = f.clone().create_tween();
    sway(&t, f, "position:z", -k, 0.1 / fast, 0.0, true);
    sway(&t, f, "position:z", 0.0, 0.45 / fast, 0.12 / fast, false);
}
fn sway(t: &Gd<Tween>, f: &Gd<Node3D>, prop: &str, to: f32, sec: f32, pause: f32, out: bool) {
    let mut q = t.clone().tween_property(f, prop, &to.to_variant(), sec as f64);
    q.set_delay(pause as f64);
    q.set_trans(tween::TransitionType::QUAD);
    q.set_ease(if out { tween::EaseType::OUT } else { tween::EaseType::IN });
}
/// Смерть: люди падають по-різному, а хто не має свого руху — просто валиться на бік.
pub fn die(f: &Gd<Node3D>, fast: f32) {
    let sp = rr(0.95, 1.12) * fast.min(5.0);
    if art::armed(f).is_some() {
        art::play(f, ["Death01", "Die_Back", "Die_Knees", "Die_Spin"][(rnd() * 4.0) as usize % 4], 0.08, sp);
        return;
    }
    let ap = art::player_of(f);
    if ap.as_ref().is_some_and(|a| a.get_animation_list().as_slice().iter().map(|n| n.to_string()).any(|n| n.ends_with("Death") || n.ends_with("Dying"))) {
        art::play(f, "~Death", 0.1, sp);
        return;
    }
    if let Some(mut a) = ap {
        a.pause();
    }
    sway(&f.clone().create_tween(), f, "rotation:z", if rnd() < 0.5 { 1.45 } else { -1.45 }, 0.6 / fast, 0.0, false);
}
/// Переможці радіють: люди здіймають зброю, звірі підстрибують.
pub fn cheer(f: &Gd<Node3D>, fast: f32) {
    if fast > 5.0 {
        return;
    }
    if art::armed(f).is_some() || mounted(f) {
        art::play(f, "Cheer", 0.15, rr(0.9, 1.1) * fast);
        return;
    }
    let (y, up) = (f.get_position().y, art::bounds(f).size.y * f.get_scale().y * 0.12);
    let t = f.clone().create_tween();
    for _ in 0..2 {
        sway(&t, f, "position:y", y + up, 0.2 / fast, 0.0, true);
        sway(&t, f, "position:y", y, 0.2 / fast, 0.0, false);
    }
}
/// Готує рухи загону наперед, щоб перший удар не смикав картинку.
pub fn warm(f: &Gd<Node3D>, u: &Unit) {
    let (Some(d), Some(sk)) = (art::armed(f), crate::grip::bones(f)) else { return };
    let kind = crate::grip::kind(&d).unwrap_or("");
    let shield = d.left.as_ref().is_some_and(|x| crate::grip::shield(x.model.s()));
    for nm in [u.hit.s(), u.shoot.as_ref().map_or("", |x| x.s()), if shield { "Shield_Bash" } else { "" }, "Hurt_Light", "Hurt_Hard", "Guard", "Die_Back", "Die_Knees", "Die_Spin", "Cheer"].into_iter().filter(|n| !n.is_empty()) {
        name(kind, &sk, &d, nm, u.idle.s());
    }
}
