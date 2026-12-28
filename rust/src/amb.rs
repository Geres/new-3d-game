//! Голос світу: негода, вода, вогонь, птахи й цвіркуни довкола героїні, кроки по різній землі.
use crate::db::Unit;
use crate::g::cfg;
use crate::terrain::{Land, WATER, y};
use crate::util::*;
use crate::{battle, snd, world};
use godot::prelude::*;

/// Гучність кожного довгого звуку просто зараз.
fn wish() -> Vec<(&'static str, f32)> {
    if !world::ready() {
        return vec![];
    }
    let field = battle::on_field();
    let at = if field {
        battle::b().pos
    } else if crate::player::ready() {
        crate::player::p().pos()
    } else {
        return vec![];
    };
    let w = world::w();
    let (dark, bad) = (w.dark(), if cfg().weather { w.sky.now } else { 0.0 });
    let (day, calm) = (1.0 - dark, 1.0 - 0.85 * bad);
    let own = crate::wild::tone(w.land).filter(|t| !t.air.is_empty());
    let mut l = match w.land.base() {
        _ if own.is_some() => own.unwrap().air.iter().map(|q| (crate::db::Id::new(&q.0).s(), q.1)).collect(),
        Land::Home => vec![("loop_birds", 0.34 * day * calm), ("loop_crickets", 0.24 * dark * calm), ("loop_rain", 0.62 * ss(0.15, 0.9, bad)), ("loop_wind", 0.14 + 0.3 * bad)],
        Land::City => vec![("loop_ghost", 0.34), ("loop_wind", 0.16 + 0.15 * bad)],
        Land::Crypt | Land::Wild(_) => vec![("loop_ghost", 0.5)],
        Land::Snow => vec![("loop_wind", 0.4), ("loop_storm", 0.6 * ss(0.15, 0.9, bad))],
        Land::Bog => vec![("loop_frogs", 0.2 + 0.2 * dark), ("loop_crickets", 0.14 * dark * calm), ("loop_rain", 0.55 * ss(0.15, 0.9, bad)), ("loop_wind", 0.1 + 0.2 * bad)],
        Land::Sand => vec![("loop_wind", 0.26), ("loop_crickets", 0.12 * dark * calm), ("loop_storm", 0.6 * ss(0.15, 0.9, bad))],
    };
    if matches!(w.land, Land::Home | Land::Bog) || w.land.wild() && w.t.water.is_some() {
        let k = (1.0 - w.t.river(at.x, at.z).max(0.0) / 26.0).clamp(0.0, 1.0);
        l.push(("loop_river", if w.land == Land::Bog { 0.12 } else { 0.42 } * k * k));
    }
    let fire = w.night.fires.iter().map(|p| p.distance_to(at)).fold(99.0_f32, f32::min);
    let k = (1.0 - fire / 15.0).clamp(0.0, 1.0);
    l.push(("loop_fire", 0.6 * k * k));
    if field {
        // у бою світ тихіший: чути зброю
        for q in &mut l {
            q.1 *= 0.5;
        }
    }
    l
}
/// Щокадру: плавно зводить і гасить довгі звуки.
pub fn frame(dt: f32) {
    snd::beds(dt, &wish());
}

/// Крок по тому, що під ногами: сніг, пісок, камінь, дошки мосту, вода.
pub fn step(p: Vector3, horse: bool) {
    let land = world::w().land.base();
    let k = if horse { 1.25 } else { 1.0 };
    let g = y(p.x, p.z);
    let (n, v) = if p.y > g + 0.3 && (g < WATER + 1.2 || crate::terrain::ground().deck(p).is_some()) {
        ("wood", 0.34)
    } else if g < WATER - 0.05 && land != Land::Snow {
        ("water", 0.36)
    } else {
        match land {
            Land::Snow => ("snow", 0.3),
            Land::Sand => ("sand", 0.26),
            Land::City | Land::Crypt => (if horse { "hoof" } else { "stone" }, 0.3),
            _ => return if horse { snd::play("hoof", 0.35) } else { snd::play("step", 0.28) },
        }
    };
    snd::pitched(&if n == "hoof" { "hoof_stone".to_string() } else { format!("step_{n}") }, v * k, if horse { 0.86 } else { 1.0 });
}

/// Голос істоти й висота: велетні ревуть нижче. У людей голосу немає.
pub fn voice(u: &Unit) -> Option<(&'static str, f32)> {
    let k = u.looks.first()?;
    let has = |s: &str| k.file.is_some_and(|f| f.contains(s)) || k.beast.is_some_and(|f| f.contains(s)) || k.build.is_some_and(|f| f.contains(s)) || k.mount.as_ref().is_some_and(|m| m.file.contains(s)) || k.frame.is_some_and(|f| f.contains(s)) || k.folk.is_some_and(|f| f.contains(s));
    let l: [(&[&str], &'static str, f32); 18] = [
        (&["Fox", "Cat"], "v_growl", 1.5),
        (&["Wolf", "Husky", "sabertooth", "werewolf"], "v_growl", 1.0),
        (&["b_spider", "b_drider"], "v_hiss", 0.9),
        (&["b_wolf", "b_lion"], "v_growl", 0.8),
        (&["b_rat", "b_owl"], "v_screech", 1.5),
        (&["b_mole", "b_fort", "b_beetle", "b_throne", "b_hut", "golem"], "v_stone", 0.9),
        (&["Bull", "stag", "mammoth", "unicorn", "b_ram", "b_elephant", "bull"], "v_beast", 1.0),
        (&["yeti", "horror", "wyvern", "dragon", "hydra"], "v_roar", 1.1),
        (&["phoenix", "griffin"], "v_screech", 1.0),
        (&["Snake", "Spider"], "v_hiss", 1.0),
        (&["Wasp"], "v_buzz", 1.0),
        (&["Frog"], "v_croak", 1.0),
        (&["golem", "clay", "iron", "bronze", "first"], "v_stone", 1.0),
        (&["forest_monster"], "s_leaves", 0.8),
        (&["wind", "light", "dark"], "v_ghost", 1.0),
        (&["fire"], "s_burn", 0.9),
        (&["ogre", "troll", "khan", "orc", "fiend"], "v_growl", 0.7),
        (&["bones", "husk"], "v_moan", 1.0),
    ];
    let big = if u.boss { 0.72 } else if u.big > 0 { 0.84 } else { 1.0 };
    if let Some(q) = l.iter().find(|q| q.0.iter().any(|s| has(s))) {
        return Some((q.1, q.2 * big));
    }
    if has("ice") {
        return Some(("s_ice", 0.8 * big));
    }
    // полеглі, попільні й змерзлі ще стогнуть
    (k.ash || k.fog || k.frost || k.dark).then_some(("v_moan", big))
}
/// Чим б'ють: важке гупає, лезо свистить, звір рве.
pub fn blow(u: &Unit, kind: Option<&str>) -> (&'static str, f32) {
    match kind {
        Some("heavy") => ("heavy", 1.0),
        Some("staff" | "torch" | "sling" | "bow" | "cross") => ("wood", 1.1),
        Some(_) => ("blade", 1.0),
        None if u.big > 0 || u.boss => ("heavy", 0.9),
        None if u.beast => ("hurt", 0.8),
        None => ("blade", 1.0),
    }
}
/// Як звучить влучання: лати дзвенять, камінь тріщить, лід дзенькає.
pub fn taken(u: &Unit) -> (&'static str, f32) {
    let Some(k) = u.looks.first() else { return ("hurt", 1.0) };
    let b = |s: &str| k.build.is_some_and(|f| f.contains(s)) || k.beast.is_some_and(|f| f.contains(s));
    let f = |s: &str| k.frame.is_some_and(|f| f == s);
    if b("ice") || b("crystal") {
        ("magic", 1.3)
    } else if b("iron") || b("bronze") || b("b_mole") || b("b_beetle") || b("b_throne") || (f("golem") || f("husk")) || k.body.is_some_and(|f| f.contains("Knight")) {
        ("clank", 1.0)
    } else if b("golem") || b("clay") || b("first") || b("b_fort") {
        ("fire", 0.7)
    } else {
        ("hurt", 1.0)
    }
}
