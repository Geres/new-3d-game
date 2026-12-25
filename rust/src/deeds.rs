//! Досягнення, медалі й бестіарій: лічильники та нагороди.
use crate::db::{self, Id, db};
use crate::g::{changed, g, gm, toast};
use crate::snd;
use std::cell::Cell;

thread_local!(static SEEN: Cell<u64> = const { Cell::new(0) });

/// Додає до лічильника.
pub fn add(k: &str, n: i32) {
    *gm().tally.entry(k.into()).or_insert(0) += n;
}
/// Ворога зустріли: він уже є в бестіарії, навіть якщо ще не здоланий.
pub fn meet(id: Id) {
    gm().beasts.entry(id).or_insert(0);
}
pub fn slay(id: Id, n: i32, dead: bool) {
    let boss = dead && db::unit(&id).boss;
    let mut s = gm();
    *s.beasts.entry(id).or_insert(0) += n;
    *s.tally.entry("kills".into()).or_insert(0) += n;
    if boss {
        *s.tally.entry("boss".into()).or_insert(0) += 1;
    }
}
/// Скільки треба здолати, щоб вивчити ворога.
pub fn need(id: &str) -> i32 {
    let u = db::unit(id);
    if u.boss { 1 } else { db().aw.study[match u.lead { ..=30 => 0, 31..=70 => 1, _ => 2 }] }
}
pub fn studied(id: &str) -> bool {
    g().beasts.get(id).is_some_and(|n| *n >= need(id))
}
/// Усі вороги гри в порядку зустрічі земель.
pub fn foes() -> Vec<Id> {
    let mut l: Vec<Id> = vec![];
    for b in db().battles.values().filter(|b| !b.drill) {
        for q in &b.enemies {
            if !l.contains(&q.0) {
                l.push(q.0);
            }
        }
    }
    l.sort_by_key(|i| db().u.units.get_index_of(i));
    l
}

/// Значення лічильника: частину рахуємо, частину видно зі стану гри.
pub fn count(k: &str) -> i32 {
    let s = g();
    match k {
        "level" => s.level,
        "fin" => (s.fin > 0) as i32,
        "spells" => s.spells.len() as i32,
        "quests" => s.side.values().filter(|v| **v == 2).count() as i32,
        "mates" => s.mates.len() as i32,
        "build" => s.keep.values().sum(),
        "guards" => s.army.iter().chain(&s.reserve).filter(|q| q.rank() >= 3).count() as i32,
        "lands" => 1 + [s.city, s.snow, s.bog, s.sand].iter().filter(|v| **v > 0).count() as i32,
        "studied" => s.beasts.keys().filter(|i| studied(i)).count() as i32,
        "sets" => db().i.sets.keys().filter(|k| {
            let n = db().i.items.values().filter(|i| i.set == Some(**k)).count();
            n > 0 && s.items.iter().filter(|i| db::item(i).set == Some(**k)).count() == n
        }).count() as i32,
        _ => s.tally.get(k).copied().unwrap_or(0),
    }
}
/// Ступінь медалі: 0 — ще нема, 3 — золота.
pub fn step(m: &db::Medal) -> usize {
    let n = count(&m.stat);
    m.steps.iter().filter(|s| n >= **s).count()
}
pub const STEPS: [&str; 4] = ["ще не здобуто", "бронза", "срібло", "золото"];

/// Перевіряє нові нагороди. Викликається, коли гравець вільно ходить.
pub fn check() {
    if SEEN.replace(crate::g::rev()) == crate::g::rev() {
        return;
    }
    let mut any = false;
    for (id, f) in &db().aw.feats {
        if g().feats.contains(id) || count(&f.stat) < f.n {
            continue;
        }
        let mut s = gm();
        s.feats.push(*id);
        s.gold += f.gold;
        drop(s);
        toast(format!("Досягнення: {}{}", f.name, if f.gold > 0 { format!(". Золото +{}", f.gold) } else { String::new() }));
        any = true;
    }
    for (id, m) in &db().aw.medals {
        let n = step(m) as i32;
        if n > g().medals.get(id).copied().unwrap_or(0) {
            gm().medals.insert(*id, n);
            toast(format!("Медаль «{}», {}: {} +{}", m.name, STEPS[n as usize], db().i.stat_names[&m.gives].to_lowercase(), m.bonus[n as usize - 1]));
            any = true;
        }
    }
    if any {
        snd::play("ok", 1.0);
        crate::g::sync();
        changed();
    }
}
/// Прибавка всіх медалей до показника.
pub fn gives(k: &str, have: &db::Map<i32>) -> i32 {
    db().aw.medals.iter().filter(|(_, m)| m.gives == *k).map(|(id, m)| match have.get(id).copied().unwrap_or(0) {
        0 => 0,
        n => m.bonus[(n as usize).min(3) - 1],
    }).sum()
}
