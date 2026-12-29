//! Навчання: підказки в потрібну мить. Кожну показуємо один раз, усі разом вони складають порадник.
use crate::battle::{self, Intent};
use crate::db::{self, Id, Kind, db};
use crate::g::{self, cfg, g, gm};
use crate::player::p;
use crate::ui::*;
use crate::util::*;
use crate::world::{Act, w};
use crate::{game, inp, screens, snd};
use godot::classes::*;
use godot::prelude::*;
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;

struct Shown {
    id: Id,
    node: Gd<PanelContainer>,
    body: Gd<Label>,
    left: f32,
    pad: bool,
    field: bool,
}
thread_local! {
    static NOW: RefCell<Option<Shown>> = const { RefCell::new(None) };
    static QUEUE: RefCell<VecDeque<Id>> = const { RefCell::new(VecDeque::new()) };
    static REST: Cell<f32> = const { Cell::new(3.0) };
    static TEST: Cell<bool> = const { Cell::new(false) };
}
/// Перевірка вмикає підказки, хоча грає машина.
pub fn test(on: bool) {
    TEST.set(on);
}
pub fn drop_all() {
    if let Some(s) = NOW.with(|n| n.borrow_mut().take()) {
        kill(Some(s.node));
    }
    QUEUE.with(|q| q.borrow_mut().clear());
    REST.set(3.0);
}
fn on() -> bool {
    cfg().tips && (game::auto().is_none() || TEST.get())
}
fn fresh(id: &str) -> bool {
    !g().tips.iter().any(|t| *t == *id)
}
fn tip(id: &str) -> &'static db::Tip {
    db().guide.iter().find_map(|c| c.tips.get(id)).unwrap_or_else(|| panic!("немає поради {id}"))
}
/// Підставляє назви кнопок для того пристрою, яким грають.
pub fn words(t: &str) -> String {
    let mut o = String::new();
    let mut rest = t;
    while let Some(a) = rest.find('{') {
        let Some(n) = rest[a..].find('}') else { break };
        o += &rest[..a];
        let k = &rest[a + 1..a + n];
        let pad = inp::pad();
        o += &match k {
            "fwd" => if pad { "лівий стік" } else { "W, A, S, D" }.to_string(),
            "cam" => if pad { "правий стік" } else { "миша" }.to_string(),
            "b_pick" => if pad { "лівий стік або хрестовина" } else { "наведи мишею" }.to_string(),
            k => format!("[{}]", inp::key(k)),
        };
        rest = &rest[a + n + 1..];
    }
    o + rest
}

/// Порада, що з'являється збоку й нікого не зупиняє.
pub fn tell(id: &str) {
    if !on() || !fresh(id) {
        return;
    }
    let id = Id::new(id);
    QUEUE.with(|q| {
        let mut q = q.borrow_mut();
        if !q.contains(&id) {
            q.push_back(id);
        }
    });
}
/// Порада перед вікном, яке відкривають уперше.
pub async fn first(id: &'static str) {
    if !on() || !fresh(id) {
        return;
    }
    gm().tips.push(id.into());
    let t = tip(id);
    screens::say(&format!("Порада: {}", t.name), &words(&t.text)).await;
}
fn show(id: Id) {
    let t = tip(&id);
    gm().tips.push(id);
    let mut n = panel(&card_box(GOLD, 14.0));
    // підказка висить довго, тож дочитану можна сховати натиском
    n.signals().gui_input().connect(|e| {
        if e.try_cast::<InputEventMouseButton>().is_ok_and(|m| m.is_pressed()) {
            shut();
        }
    });
    let mut v = vb(4);
    pass(&v);
    n.add_child(&v);
    let mut h = hb(8);
    pass(&h);
    v.add_child(&h);
    h.add_child(&icon("book_open", 26.0, GOLD));
    h.add_child(&title(&t.name, 23, GOLD));
    let body = wrap(&words(&t.text), 320.0, 20, TEXT);
    v.add_child(&body);
    if battle::on_field() {
        v.add_child(&label("Натисни на підказку, щоб сховати", 15, DIM));
    }
    game::ui_root().add_child(&n);
    n.set_position(v2(16.0, 132.0));
    n.set_modulate(rgba(1.0, 1.0, 1.0, 0.0));
    slide(&n, "modulate:a", 1.0f32, 0.3);
    snd::play("page", 0.35);
    let left = 3.0 * (5.0 + t.text.chars().count() as f32 / 15.0);
    NOW.with(|x| *x.borrow_mut() = Some(Shown { id, node: n, body, left, pad: inp::pad(), field: battle::on_field() }));
}
/// Ховає поточну підказку в наступному кадрі.
pub fn shut() {
    NOW.with(|x| {
        if let Some(s) = x.borrow_mut().as_mut() {
            s.left = 0.0;
        }
    });
}
/// Щокадру: час показу, черга, зміна пристрою.
pub fn tick(dt: f32) {
    let done = NOW.with(|n| {
        let mut n = n.borrow_mut();
        let Some(s) = n.as_mut() else { return None };
        if s.field != battle::on_field() {
            return Some(true);
        }
        s.node.set_visible(!screens::busy());
        if screens::busy() {
            return Some(false);
        }
        if s.pad != inp::pad() {
            s.pad = inp::pad();
            s.body.set_text(&g::call(&words(&tip(&s.id).text)));
        }
        s.left -= dt;
        Some(s.left <= 0.0)
    });
    match done {
        Some(false) => {}
        Some(true) => {
            if let Some(s) = NOW.with(|n| n.borrow_mut().take()) {
                kill(Some(s.node));
            }
            REST.set(if battle::on_field() { 0.5 } else { 9.0 });
        }
        None => {
            REST.set(REST.get() - dt);
            if REST.get() > 0.0 || screens::busy() || !on() {
                return;
            }
            if let Some(id) = QUEUE.with(|q| q.borrow_mut().pop_front()) {
                if fresh(&id) && id.starts_with("b_") == battle::on_field() {
                    show(id);
                }
            } else if !battle::on_field() {
                REST.set(0.4);
                roam();
            }
        }
    }
}
/// Перша з умов, що справдилася.
fn pick(l: Vec<(&'static str, bool)>) {
    if let Some(q) = l.into_iter().find(|q| q.1 && fresh(q.0)) {
        tell(q.0);
    }
}
/// Що підказати в мандрівці.
fn roam() {
    if !game::free() {
        return;
    }
    let l = {
        let (s, p, w) = (g(), p(), w());
        let me = p.pos();
        let near = |r: f32, f: fn(&Act) -> bool| w.uses.iter().any(|u| f(&u.act) && dist2(u.pos.x, u.pos.z, me.x, me.z) < r);
        let wins = crate::deeds::count("wins");
        let sets = s.items.iter().filter(|i| db::item(i).set.is_some()).count();
        vec![
            ("move", true),
            ("compass", true),
            ("use", near(9.0, |_| true)),
            ("horse", p.riding && !p.mounted && dist2(p.horse.get_position().x, p.horse.get_position().z, me.x, me.z) < 12.0),
            ("chest", near(24.0, |a| matches!(a, Act::Box { .. } | Act::Chest))),
            ("danger", wins > 0),
            ("school", s.gems > 0 && wins > 1),
            ("altar", near(45.0, |a| matches!(a, Act::Altar(_)))),
            ("camp", near(9.0, |a| matches!(a, Act::Camp))),
            ("map", near(6.0, |a| matches!(a, Act::Stone(_)))),
            ("army", wins > 0),
            ("lands", p.riding && w.def.wild.is_some() && wins > 1),
            ("kin", crate::views::kin_most() > 1),
            ("beasts", wins > 0),
            ("back", !s.fallen.is_empty()),
            ("save", wins > 0),
            ("skills", crate::g::free_points() > 0 && wins > 0),
            ("rank", s.army.iter().any(|q| q.rank() > 0)),
            ("gear", s.items.len() > s.eq.len()),
            ("feats", !s.feats.is_empty()),
            ("medals", !s.medals.is_empty()),
            ("night", g::night() && w.def.cycle),
            ("again", s.won.iter().any(|b| db().battles.get(b).is_some_and(|b| b.again))),
            ("smith", wins > 3),
            ("sets", sets > 1),
            ("store", s.keep.contains_key("store")),
            ("mates2", !s.mates.is_empty()),
            ("sky", w.sky.now > 0.35),
            ("cine", wins > 4),
            ("hard", wins > 6),
        ]
    };
    pick(l);
}
/// Що підказати на початку свого ходу в бою.
pub fn turn() {
    if !on() || NOW.with(|n| n.borrow().is_some()) {
        return;
    }
    let l = {
        let x = battle::b();
        let me = x.me();
        let s = &x.stacks[me];
        let foes = x.alive(1);
        let sick = x.stacks.iter().any(|s| s.n > 0 && (s.poison.1 > 0 || s.frozen || s.curse.0 > 0 || s.fury.0 > 0));
        vec![
            ("b_turn", true),
            ("b_goal", x.def.goal.is_some()),
            ("b_move", !x.hero_turn()),
            ("b_touch", crate::inp::deck()),
            ("b_shoot", x.can_shoot(me)),
            ("b_hero", x.hero_turn()),
            ("b_abil", !x.hero_turn() && x.abil_ready(me) && s.abil().is_some_and(|a| a.kind != Kind::Passive)),
            ("b_boss", foes.iter().any(|i| x.stacks[*i].u.boss)),
            ("b_flee", !x.hero_turn() && !x.around(s.cell, 1).is_empty()),
            ("b_state", sick),
            ("b_melee", x.intent() == Intent::Melee || x.round > 1),
            ("b_answer", x.round > 1),
            ("b_wait", true),
            ("b_magic", x.casts_left() && x.stacks[x.hs].n > 0),
            ("b_pet", !crate::pet::acts().is_empty()),
            ("b_mana", x.round > 1),
            ("b_cover", x.can_shoot(me)),
            ("b_high", x.hilly()),
            ("b_info", true),
            ("b_auto", true),
        ]
    };
    pick(l);
}
