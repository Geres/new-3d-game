//! Що кажуть люди, коли герой проходить повз: згадують його бої, вбрання, поранених, погоду й долю своєї землі.
use crate::db::{self, Map, db};
use crate::g::{self, g};
use crate::util::*;
use godot::classes::*;
use godot::prelude::*;
use serde::Deserialize;
use std::cell::RefCell;
use std::collections::VecDeque;

#[derive(Deserialize, Debug)]
pub struct Gossip {
    pub any: Map<Vec<String>>,
    pub lands: Map<Side>,
}
#[derive(Deserialize, Debug)]
pub struct Side {
    pub before: Vec<String>,
    pub after: Vec<String>,
}
thread_local!(static LATELY: RefCell<VecDeque<String>> = const { RefCell::new(VecDeque::new()) });

/// Останній виграний бій цієї землі, якщо в нього є власна назва.
fn last_win(land: &str) -> Option<String> {
    let w = g().won.clone();
    w.iter().rev().take(6).find(|b| db().battles.contains_key(*b) && db().lands[land].sites.iter().any(|s| s.id == **b)).map(|b| db::battle(b).name.clone())
}
/// Про що зараз можна сказати: розділ і вага.
fn topics(land: &str, rain: f32) -> Vec<(&'static str, f32)> {
    let s = g().clone();
    let eq = |k: &str| s.eq.get(k).copied();
    let count = |k: &str| crate::deeds::count(k);
    let wins = count("wins");
    let mut l: Vec<(&'static str, bool, f32)> = vec![
        ("fear", wins < 3 && land == "home", 3.0),
        ("new", wins < 3, 2.0),
        ("wins", wins > 12, 1.0),
        ("kills", count("kills") > 150, 1.0),
        ("army", s.army.len() >= 4, 0.8),
        ("tier", s.army.iter().any(|q| db::unit(&q.0).tier >= 4), 1.5),
        ("kin", crate::views::kin_most() >= 2, 1.5),
        ("hurt", !s.hurt.is_empty(), 3.0),
        ("horse", crate::player::ready() && crate::player::p().mounted, 3.0),
        ("night", g::night(), 3.0),
        ("rain", rain > 0.35, 3.0),
        ("rich", s.gold > 6000, 1.0),
        ("poor", s.gold < 60, 1.5),
        ("pet", s.pet.is_some(), 1.5),
        ("mate", s.mate.is_some(), 1.0),
        ("regalia", eq("regalia").is_some(), 2.0),
        ("dice", count("dice") > 2, 1.0),
        ("quests", count("quests") > 4, 1.0),
        ("hard", s.diff == 2, 0.6),
        ("dawn", s.dawn == 1, 3.0),
        ("healed", s.dawn >= 2, 4.0),
        ("won", last_win(land).is_some(), 3.5),
    ];
    if g::cfg().helm {
        for k in ["h_goose", "h_jester", "h_kettle"] {
            l.push((k, eq("head").is_some_and(|h| h == k), 5.0));
        }
    }
    l.into_iter().filter(|q| q.1).map(|q| (q.0, q.2)).collect()
}
/// Обирає репліку: нещодавно почуте не повторюється. `f:` і `m:` на початку кажуть, хто це може сказати.
pub fn line(land: &str, man: bool, rain: f32) -> Option<String> {
    let q = &db().gossip;
    let mine = |t: &&String| !t.starts_with(if man { "f:" } else { "m:" }) && !LATELY.with(|l| l.borrow().contains(*t));
    let own = q.lands.get(land).map(|s| if crate::tale::done(land) { &s.after } else { &s.before });
    let mut l: Vec<(f32, &String)> = vec![];
    let mut add = |w: f32, v: &'static [String]| {
        let v: Vec<&String> = v.iter().filter(mine).collect();
        let k = v.len().max(1) as f32;
        l.extend(v.into_iter().map(|t| (w / k, t)));
    };
    if let Some(v) = own {
        add(5.0, v);
    }
    for (k, w) in topics(land, rain) {
        if let Some(v) = q.any.get(k) {
            add(w, v);
        }
    }
    let mut r = rnd() * l.iter().map(|q| q.0).sum::<f32>();
    let t = l.iter().find(|q| {
        r -= q.0;
        r <= 0.0
    })?.1;
    LATELY.with(|l| {
        let mut l = l.borrow_mut();
        l.push_back(t.clone());
        if l.len() > 16 {
            l.pop_front();
        }
    });
    let t = t.trim_start_matches("f:").trim_start_matches("m:");
    let t = if t.contains("{b}") { t.replace("{b}", &last_win(land)?) } else { t.to_string() };
    Some(g::call(&t))
}
/// Подяка землі, яку врятовано: один раз на землю. Повертає репліку.
pub fn thanks(land: &str) -> Option<String> {
    let k = format!("thanks_{land}");
    if g::found(&k) || !g().won.iter().any(|b| db().lands[land].sites.iter().any(|s| s.id == *b)) || !crate::tale::done(land) {
        return None;
    }
    let i = crate::tale::ORDER.iter().position(|l| *l == land)? as i32;
    let gold = 100 + 60 * i;
    {
        let mut s = g::gm();
        s.found.push(crate::db::Id::new(&k));
        s.gold += gold;
        s.herbs += 2;
    }
    g::changed();
    crate::snd::play("coins", 0.8);
    g::toast(format!("{}: люди дякують тобі. Золото +{gold}, трави +2", db().lands[land].title));
    Some(g::call(&pick(&db().gossip.any["thanks"].iter().collect::<Vec<_>>()).clone()))
}
/// Слова над головою: тануть за кілька секунд.
pub fn bubble(n: &Gd<Node3D>, t: &str) {
    let mut l = Label3D::new_alloc();
    l.set_text(t);
    l.set_font(&crate::ui::bold());
    l.set_font_size(crate::ui::sz(22) * 2);
    l.set_outline_size(16);
    l.set_modulate(rgb(1.0, 0.95, 0.84));
    l.set_autowrap_mode(text_server::AutowrapMode::WORD_SMART);
    l.set_width(660.0);
    l.set_vertical_alignment(godot::global::VerticalAlignment::BOTTOM);
    l.set_billboard_mode(base_material_3d::BillboardMode::ENABLED);
    l.set_draw_flag(label_3d::DrawFlags::DISABLE_DEPTH_TEST, true);
    l.set_pixel_size(0.0036);
    l.set_position(v3(0.0, 2.05, 0.0));
    l.set_visibility_range_end(16.0);
    n.clone().add_child(&l);
    let sec = 2.6 + t.chars().count() as f64 * 0.05;
    crate::rt::spawn(async move {
        crate::rt::sleep(sec).await;
        if !l.is_instance_valid() {
            return;
        }
        slide(&l, "modulate:a", 0.0f32, 0.5);
        slide(&l, "outline_modulate:a", 0.0f32, 0.5);
        crate::rt::sleep(0.6).await;
        kill(Some(l));
    });
}
