//! Службова перевірка: проходить гру без людини, знімає кадри. Запуск: `-- --check=quest,pad`.
use crate::battle::{self, Intent, Mode, b, bm};
use crate::db::{self, Id, db};
use crate::game::{self, begin, fight, go_land};
use crate::player::{p, pm};
use crate::terrain::on;
use crate::util::*;
use crate::world::{Act, Use, w, wm};
use crate::{crypt, g as gs, inp, rt, screens, story};
use godot::classes::*;
use godot::global::{JoyAxis, JoyButton};
use godot::prelude::*;
use gs::{g, gm};
use std::cell::Cell;
use std::future::Future;

thread_local!(static FAST: Cell<f32> = const { Cell::new(1.0) });
/// Швидкість боїв: у грі 1, у перевірках бій проходить миттєво й сам.
pub fn fast() -> f32 {
    FAST.get()
}

async fn snap(n: &str) {
    if headless() {
        return;
    }
    rt::frames(4).await;
    if let Some(i) = root().get_texture().and_then(|t| t.get_image()) {
        i.save_jpg_ex(&format!("/tmp/s_{n}.jpg")).quality(0.9).done();
        godot_print!("shot {n}");
    }
}
/// Відкриває вікно, знімає його й закриває останньою кнопкою.
async fn window(f: impl Future<Output = ()> + 'static, n: &str) {
    rt::spawn(f);
    rt::sleep(0.4).await;
    snap(n).await;
    while screens::busy() {
        shut_top();
        rt::frames(3).await;
    }
}
fn shut_top() {
    let mut e = InputEventAction::new_gd();
    e.set_action("ui_cancel");
    e.set_pressed(true);
    screens::input(&e.upcast());
}
fn act(e: Gd<InputEvent>) {
    Input::singleton().parse_input_event(&e);
}

pub async fn run() {
    let what: Vec<&str> = game::auto().unwrap_or("").split(',').collect();
    let has = |k: &str| what.contains(&k);
    if has("menu") {
        game::show_menu();
        rt::sleep(0.5).await;
        snap("menu").await;
        if what.len() == 1 {
            tree().quit();
            return;
        }
    }
    gs::new_game();
    begin().await;
    game::lock(true);
    if has("walk") {
        walk().await;
    }
    if has("ui") {
        uis().await;
    }
    if has("gear") {
        gear().await;
    }
    if has("battle") {
        shots("bridge", &[("militia", 10), ("swords", 6), ("archers", 8), ("wolves", 5), ("runists", 4)], "b").await;
    }
    if has("look") {
        look().await;
    }
    if has("city") {
        city().await;
    }
    if has("snow") {
        snow().await;
    }
    if has("night") {
        night().await;
    }
    if has("pad") {
        pad().await;
    }
    if has("quest") || has("quest2") || has("quest3") || has("boxes") {
        FAST.set(20.0);
        rt::spawn(clicker());
    }
    if has("quest") {
        quest().await;
    }
    if has("quest3") {
        strong();
        quest3().await;
    }
    if has("boxes") {
        boxes().await;
    }
    if has("grid") {
        FAST.set(20.0);
        grid().await;
    }
    godot_print!("CHECK DONE");
    tree().quit();
}

fn army(l: &[(&str, i32)]) {
    gm().army = l.iter().map(|q| (Id::new(q.0), q.1)).collect();
}
/// Готовий стан для пізніх частин гри.
fn strong() {
    {
        let mut s = gm();
        s.stage = 4;
        s.city = 6;
        s.gold = 2500;
        s.level = 6;
        s.lead = 185;
        s.atk = 5;
        s.def = 4;
    }
    gs::sync();
    army(&[("swords", 5), ("archers", 6), ("militia", 9), ("wolves", 6), ("lampers", 5), ("healers", 6)]);
}

// ---------- проходження ----------
fn all_buttons(n: &Gd<Node>, out: &mut Vec<Gd<Button>>) {
    if let Ok(b) = n.clone().try_cast::<Button>() {
        out.push(b);
    }
    n.get_children().iter_shared().for_each(|c| all_buttons(&c, out));
}
/// Натискає розумну кнопку в кожному вікні, що відкрилося.
async fn clicker() {
    loop {
        rt::frames(2).await;
        let Some(t) = screens::top() else { continue };
        let mut l = vec![];
        all_buttons(&t, &mut l);
        let wheel = l.first().is_some_and(|b| b.get_text().is_empty() && b.get_parent().is_some_and(|p| p.get_class() == "Control"));
        l.retain(|b| !b.is_disabled() && !b.get_text().is_empty());
        let texts: Vec<String> = l.iter().map(|b| b.get_text().to_string()).collect();
        let find = |s: &str| texts.iter().position(|t| t == s);
        let k = if let Some(k) = find("До бою!") {
            k
        } else if let Some(k) = find("Готово") {
            if wheel {
                if let Some(t) = ["o1", "p1", "o2", "m1", "p2", "m2"].iter().find(|t| gs::can_learn(t)) {
                    gs::learn((*t).into());
                }
            } else {
                buy();
            }
            k
        } else if find("Спробувати ще раз").is_some() || find("Найняти військо").is_some() {
            l.len() - 1
        } else {
            0
        };
        if let Some(b) = l.get_mut(k) {
            b.emit_signal("pressed", &[]);
        }
    }
}
/// Вербування: по одному воїну кожного виду, доки вистачає золота.
fn buy() {
    let l: &[&str] = match g().land.s() {
        "home" => &["swords", "swords", "archers", "wolves", "militia"],
        "snow" => &["yetis", "bulls", "huskies", "swords", "archers"],
        _ => &["swords", "archers", "lampers", "stags", "wolves", "healers", "militia"],
    };
    let mut any = true;
    while any {
        any = false;
        for id in l {
            if gs::can_hire(id) > 0 {
                screens::hire((*id).into(), 1);
                any = true;
            }
        }
    }
}
async fn go(f: impl Fn(&Act) -> bool) {
    let l: Vec<Use> = w().uses.iter().filter(|u| f(&u.act)).cloned().collect();
    assert!(!l.is_empty(), "немає такого місця");
    for u in l {
        story::interact(u).await;
    }
}
async fn gate(to: &str) {
    go(|a| matches!(a, Act::Gate(t) if *t == to)).await;
    assert!(g().land == to, "портал не привів до {to}");
}
async fn win(id: &str) {
    let mut n = 0;
    while !gs::won(id) && n < 8 {
        n += 1;
        let ids = match g().land.s() {
            "home" => &db().u.recruits,
            "snow" => &db().u.recruits_snow,
            _ => &db().u.recruits_city,
        };
        screens::recruit("Військо", ids).await;
        let at = w().sites[id].pos + v3(0.0, 0.3, 5.0);
        pm().place(at);
        story::enter(id.into()).await;
    }
    let s = g().clone();
    godot_print!("{id} won {} tries {n} lvl {} lead {} gold {} army {:?}", gs::won(id), s.level, gs::stat("lead"), s.gold, s.army);
    assert!(gs::won(id), "бій {id} не пройдено");
    assert!(s.army.iter().chain(&s.reserve).all(|a| a.1 > 0 && a.1 <= db::MAX_STACK) && s.army.len() <= gs::SLOTS && s.reserve.len() <= gs::RES);
}
async fn quest() {
    go(|a| matches!(a, Act::Elder)).await;
    go(|a| matches!(a, Act::Recruiter)).await;
    go(|a| matches!(a, Act::Chest)).await;
    assert!(g().stage == 2 && g().chest && g().spells["fire"] == 2);
    for id in ["farm", "bridge", "fort"] {
        win(id).await;
    }
    assert_eq!(g().stage, 3);
    go(|a| matches!(a, Act::Elder)).await;
    assert_eq!(g().stage, 4);
    godot_print!("part 1 choice {}", g().choice);
    quest2().await;
    quest3().await;
    saves();
}
async fn quest2() {
    gate("city").await;
    go(|a| matches!(a, Act::Pylyp)).await;
    assert_eq!(g().city, 2);
    win("c_gate").await;
    win("c_stairs").await;
    assert_eq!(g().city, 3);
    gate("crypt").await;
    for ic in ["fire", "hand", "fire", "shield", "crown_a", "skull"] {
        let at = w().crypt.as_ref().unwrap().plates.iter().find(|q| q.1 == ic).unwrap().0;
        wm().tick(0.0, at);
        wm().tick(0.0, v3(0.0, 0.0, 3.0));
    }
    assert!(crypt::solved());
    let to = wm().tick(0.0, v3(-8.0, 0.0, -8.5));
    godot_print!("portal -> {to:?}");
    assert!(to.is_some());
    go(|a| matches!(a, Act::Box { .. })).await;
    win("c_crypt").await;
    gate_first("city").await;
    win("c_lady").await;
    go(|a| matches!(a, Act::Pylyp)).await;
    assert_eq!(g().city, 6);
    godot_print!("part 2 items {:?} eq {:?}", g().items, g().eq);
}
async fn gate_first(to: &str) {
    let u = w().uses.iter().find(|u| matches!(u.act, Act::Gate(t) if t == to)).cloned().unwrap();
    story::interact(u).await;
}
async fn quest3() {
    if g().land != "city" {
        go_land("city").await;
    }
    gate("snow").await;
    go(|a| matches!(a, Act::Horytsvita)).await;
    assert_eq!(g().snow, 2);
    win("s_pass").await;
    win("s_lake").await;
    assert_eq!(g().snow, 3);
    godot_print!("fallen {:?} cost {}", g().fallen, gs::heal_cost());
    gs::heal();
    for (k, v) in [2, 0, 6, 4].into_iter().enumerate() {
        while g().lens[k] != v && !gs::found("lens") {
            wm().turn_lens(k);
        }
    }
    assert!(gs::found("lens") && g().snow == 4, "лінзи не склалися");
    let mut n = 0;
    while !gs::won("s_throne") && n < 6 {
        n += 1;
        screens::recruit("Військо", &db().u.recruits_snow).await;
        story::enter("s_wall".into()).await;
    }
    godot_print!("castle tries {n} army {:?} gold {} lvl {}", g().army, g().gold, g().level);
    assert_eq!(g().snow, 5);
    go(|a| matches!(a, Act::Horytsvita)).await;
    assert_eq!(g().snow, 6);
    go_land("home").await;
    gm().clock = 0.86;
    wm().tick(0.0, on(0.0, 60.0));
    assert!(w().sites["n_field"].live, "нічних ворогів немає");
    story::enter("n_field".into()).await;
    wm().tick(0.0, on(0.0, 60.0));
    godot_print!("night fight: still there {} nights {:?}", w().sites["n_field"].live, g().nights);
}
/// Збереження: нове, від версії 1.3 (дроби) та від 1.0.
fn saves() {
    let a = g().clone();
    let t = serde_json::to_string(&a).unwrap();
    gs::new_game();
    assert!(gs::load_text(&t) && g().army == a.army && g().eq == a.eq && g().shops == a.shops);
    // GDScript писав цілі числа з «.0»
    let old13 = r#"{"ver":"1.3.0","gold":812.0,"xp":15.0,"level":3.0,"lead":104.0,"atk":1.0,"def":1.0,"magic":2.0,"mana_max":14.0,"army":[["reapers",8.0],["wolves",3.0]],"reserve":[],"stock":{"militia":5.0},"spells":{"fire":2.0,"heal":1.0,"stone":1.0},"paths":{"order":0.0,"power":0.0,"anarchy":0.0,"mastery":0.0},"talents":["o1"],"stage":2.0,"won":["farm"],"chest":true,"choice":"","pos":[1.5,60.0],"yaw":0.0,"horse":[2.0,60.0],"points":1.0,"time":5.0,"found":["f3"],"stones":[0.0],"herbs":2.0,"pages":1.0,"notes":[],"items":["w_captain","p_saddle"],"eq":{"weapon":"w_captain","h_saddle":"p_saddle"},"shops":{"olana":["w_axe"]},"land":"home","city":0.0,"lit":0.0,"snow":0.0,"clock":0.5,"day":2.0,"fallen":{"militia":2.0},"nights":{},"lens":[5.0,3.0,1.0,0.0]}"#;
    assert!(gs::load_text(old13));
    let s = g().clone();
    assert!(s.gold == 812 && s.army[0].1 == 8 && s.fallen["militia"] == 2 && s.stones == [0] && s.shops["olana"].len() == 1);
    let old10 = r#"{"ver":"1.0.0","gold":500,"xp":20,"level":3,"lead":660,"atk":4,"def":3,"magic":3,"mana_max":16,"army":[["militia",10],["swords",8],["runists",3]],"reserve":[["wolves",10]],"stock":{"militia":5},"spells":{"fire":2,"heal":1,"stone":1},"paths":{"order":1,"power":1,"anarchy":0,"mastery":0},"stage":2,"won":["farm"],"chest":true,"choice":"","pos":[0,60],"yaw":0.0,"horse":[2,60],"points":0,"time":5.0}"#;
    assert!(gs::load_text(old10));
    let s = g().clone();
    godot_print!("old save lead {} points {} army {:?} reserve {:?} gold {}", s.lead, s.points, s.army, s.reserve, s.gold);
    assert!(s.points == 2 && s.lead == 104 && s.gold > 500);
    assert!(!gs::load_text("{\"army\":5}") && !gs::load_text("зіпсовано"));
    assert!(gs::save() && gs::has_save());
    gs::new_game();
    assert!(gs::load_game() && g().gold == s.gold);
    gs::delete_save();
    godot_print!("saves ok");
}
async fn boxes() {
    for l in ["home", "city", "crypt", "snow"] {
        if g().land != l {
            go_land(Id::new(l).s()).await;
        }
        let l: Vec<Use> = w().uses.iter().filter(|u| matches!(&u.act, Act::Box { key, .. } if key.starts_with('b'))).cloned().collect();
        for u in l {
            let near = w().blockers.iter().filter(|q| (0.05..q[2] + 1.0).contains(&dist2(q[0], q[1], u.pos.x, u.pos.z))).count();
            let pos = u.pos;
            story::interact(u).await;
            godot_print!("BOX at {:.0},{:.0} items {} gold {} crowded {near}", pos.x, pos.z, g().items.len(), g().gold);
        }
    }
}
/// У кожному бою має бути повноцінне поле, а кожен загін на своєму гексі.
async fn grid() {
    {
        let mut s = gm();
        s.city = 3;
        s.snow = 2;
        s.stage = 4;
    }
    for (l, ids) in [("home", vec!["drill", "farm", "bridge", "fort", "n_field", "n_wood"]), ("city", vec!["c_gate", "c_stairs", "c_lady"]), ("crypt", vec!["c_crypt"]), ("snow", vec!["s_pass", "s_lake", "s_wall", "s_yard", "s_throne"])] {
        if g().land != l {
            go_land(Id::new(l).s()).await;
        }
        for id in ids {
            army(&[("reapers", 8), ("slingers", 5), ("militia", 4), ("foxes", 5), ("wolves", 3), ("healers", 3), ("archers", 3), ("swords", 2), ("reapers", 4)]);
            battle::start(id.into(), None, 20.0, true);
            {
                let x = b();
                let ok = x.cells.iter().filter(|c| c.ok).count();
                let mut c: Vec<i32> = x.stacks.iter().map(|s| s.cell).collect();
                c.sort();
                c.dedup();
                godot_print!("GRID {id} cells {ok} stacks {} apart {}", x.stacks.len(), c.len() == x.stacks.len());
                assert!(ok > 60 && c.len() == x.stacks.len());
            }
            let r = battle::outcome().await;
            godot_print!("     win {} rounds {}", r.win, r.rounds);
            battle::close();
        }
    }
}

// ---------- геймпад ----------
/// Натискання справжньої кнопки геймпада.
async fn btn(k: JoyButton) {
    for d in [true, false] {
        let mut e = InputEventJoypadButton::new_gd();
        e.set_button_index(k);
        e.set_pressed(d);
        act(e.upcast());
        rt::frames(4).await;
    }
}
async fn stick(x: f32, y: f32, sec: f64) {
    for (a, b, t) in [(x, y, sec), (0.0, 0.0, 0.05)] {
        for (ax, v) in [(JoyAxis::LEFT_X, a), (JoyAxis::LEFT_Y, b)] {
            let mut e = InputEventJoypadMotion::new_gd();
            e.set_axis(ax);
            e.set_axis_value(v);
            act(e.upcast());
        }
        rt::sleep(t).await;
    }
}
fn say(t: &str, ok: bool) {
    godot_print!("pad: {t} {ok}");
    assert!(ok, "геймпад: {t}");
}
async fn my_turn() {
    rt::until(|| !battle::on_field() || (b().player_turn && !b().busy)).await;
}
async fn pad() {
    game::lock(false);
    pm().active = true;
    let a = p().pos();
    stick(0.0, -1.0, 0.8).await;
    say("walk", a.distance_to(p().pos()) > 1.0 && inp::pad());
    btn(JoyButton::Y).await;
    say("mounted", p().mounted);
    btn(JoyButton::Y).await;
    say("dismounted", !p().mounted);
    pm().place(on(-28.0, 28.0) + v3(0.0, 0.1, 0.0));
    rt::sleep(0.3).await;
    btn(JoyButton::A).await;
    say("dialog", screens::busy());
    for _ in 0..6 {
        if screens::busy() {
            btn(JoyButton::A).await;
        }
    }
    say("stage 1", g().stage == 1 && !screens::busy());
    btn(JoyButton::X).await;
    say("army", screens::busy());
    btn(JoyButton::B).await;
    say("army closed", !screens::busy());
    gm().points = 1;
    btn(JoyButton::DPAD_UP).await;
    say("talents", screens::busy());
    btn(JoyButton::DPAD_RIGHT).await;
    btn(JoyButton::A).await;
    say("learned", g().talents.len() == 1 && g().points == 0);
    btn(JoyButton::B).await;
    btn(JoyButton::BACK).await;
    say("map", screens::busy());
    btn(JoyButton::B).await;
    btn(JoyButton::START).await;
    say("pause", screens::busy());
    btn(JoyButton::B).await;
    say("pause closed", !screens::busy());
    btn(JoyButton::DPAD_DOWN).await;
    say("gear", screens::busy());
    btn(JoyButton::X).await;
    btn(JoyButton::A).await;
    btn(JoyButton::A).await;
    say("saddle off", !g().eq.contains_key("h_saddle"));
    btn(JoyButton::B).await;
    say("gear closed", !screens::busy());
    let f = w().sites["farm"].pos;
    pm().place(f + v3(-6.0, 0.3, 0.0));
    rt::sleep(0.3).await;
    say("compare", screens::busy());
    btn(JoyButton::A).await;
    rt::sleep(1.5).await;
    say("battle", battle::on_field());
    my_turn().await;
    while !b().hero_turn() {
        battle::do_guard();
        rt::frames(2).await;
        my_turn().await;
    }
    btn(JoyButton::X).await;
    say("book", b().book_open());
    btn(JoyButton::A).await;
    say("spell mode", matches!(b().mode, Mode::Spell(_)) && b().intent() == Intent::Cast);
    let m = b().mana;
    btn(JoyButton::A).await;
    my_turn().await;
    say("cast", b().mana < m);
    btn(JoyButton::BACK).await;
    say("inspect", screens::busy());
    btn(JoyButton::B).await;
    say("inspect closed", !screens::busy());
    let me = b().me();
    btn(JoyButton::RIGHT_SHOULDER).await;
    my_turn().await;
    say("ability", b().stacks[me].cd > 0 || b().mode == Mode::Abil);
    if b().mode == Mode::Abil {
        btn(JoyButton::B).await;
    }
    let c = b().stacks[b().me()].cell;
    bm().cursor = c;
    stick(0.0, -1.0, 0.3).await;
    say("cursor", b().cursor != c);
    btn(JoyButton::A).await;
    my_turn().await;
    btn(JoyButton::LEFT_SHOULDER).await;
    say("guard", b().stacks.iter().any(|s| s.guard));
    {
        let mut x = bm();
        x.auto = true;
        x.fast = 20.0;
    }
    my_turn().await;
    if battle::on_field() {
        battle::do_guard();
    }
    rt::until(|| screens::busy()).await;
    for _ in 0..40 {
        if !screens::busy() {
            break;
        }
        btn(JoyButton::A).await;
        btn(JoyButton::B).await;
    }
    say("after battle", !screens::busy() && p().active);
    game::lock(true);
}

// ---------- знімки ----------
async fn at(x: f32, z: f32, yaw: f32, n: &str) {
    {
        let mut p = pm();
        p.yaw = yaw;
        p.place(on(x, z) + v3(0.0, 0.15, 0.0));
    }
    rt::sleep(0.3).await;
    snap(n).await;
}
async fn walk() {
    game::lock(false);
    pm().active = true;
    snap("w0").await;
    let hold = |a: &'static str, on: bool| if on { Input::singleton().action_press(a) } else { Input::singleton().action_release(a) };
    let a = p().pos();
    hold("fwd", true);
    rt::sleep(1.2).await;
    godot_print!("foot moved {}", a.distance_to(p().pos()));
    pm().toggle_mount();
    let a = p().pos();
    hold("sprint", true);
    rt::sleep(1.6).await;
    godot_print!("horse moved {}", a.distance_to(p().pos()));
    pm().yaw += 1.1;
    snap("w1").await;
    hold("sprint", false);
    hold("fwd", false);
    pm().toggle_mount();
    at(-27.0, 29.0, 0.5, "w2").await;
    at(18.0, -4.0, 0.0, "w4").await;
    hold("fwd", true);
    rt::sleep(5.0).await;
    hold("fwd", false);
    godot_print!("bridge {:?}", p().pos());
    snap("w3").await;
    game::lock(true);
    pm().active = false;
}
async fn uis() {
    window(async { let _ = screens::talk("Маркіян", "Попільники стоять на Старому хуторі, тримають міст через Вільшу й саму заставу. Якщо їх не спинити, до снігу від Вільшанки лишиться сажа.", &["Я присягала боронити ці землі.", "Спершу скажи, чим заплатите.", "Далі"]).await; }, "u0").await;
    window(screens::recruit("Вербувальник Богдан Кремінь", &db().u.recruits), "u1").await;
    screens::hire("swords".into(), 3);
    window(async { let _ = screens::compare("fort".into()).await; }, "u3").await;
    gm().points = 2;
    window(screens::talents(), "u4").await;
    window(screens::settings(), "u5").await;
    window(screens::shop("Оляна", "olana"), "u6").await;
    window(screens::help(), "u7").await;
    window(screens::map(), "u8").await;
    window(async { let _ = screens::pause(true).await; }, "u9").await;
}
async fn gear() {
    for i in ["w_seven", "h_hood", "g_brac", "x_root", "x_feather", "t_iron", "r_moon", "p_cloth", "p_shoes"] {
        gs::gain(i.into());
        gs::equip(i.into());
    }
    rt::sleep(1.0).await;
    rt::spawn(screens::gear());
    rt::sleep(0.6).await;
    snap("g0").await;
    let mut e = InputEventAction::new_gd();
    e.set_action("army");
    e.set_pressed(true);
    screens::input(&e.upcast());
    rt::sleep(0.5).await;
    snap("g1").await;
    shut_top();
    rt::frames(3).await;
    {
        let mut s = gm();
        s.gold = 9000;
        s.lead = 160;
    }
    for id in ["reapers", "slingers", "militia", "foxes", "swords", "archers", "wolves", "healers", "bulls", "yetis", "huskies"] {
        gm().stock.insert(id.into(), 20);
        gs::hire(id.into(), gs::can_hire(id).min(5));
    }
    window(screens::army(), "g2").await;
}
/// Бій до першого ходу людини, кілька знімків, потім швидкий кінець.
async fn shots(id: &'static str, l: &[(&str, i32)], n: &str) {
    army(l);
    gm().lead = 900;
    rt::spawn(async move {
        let r = fight(id.into()).await;
        godot_print!("fight {r:?}");
    });
    rt::sleep(1.8).await;
    inp::set_pad(true);
    my_turn().await;
    while !b().hero_turn() {
        battle::do_guard();
        rt::frames(2).await;
        my_turn().await;
    }
    {
        let mut x = bm();
        let t = x.alive(1)[0];
        x.cursor = x.stacks[t].cell;
        x.aim();
    }
    snap(&format!("{n}0")).await;
    if n == "b" {
        bm().open_book();
        snap("b1").await;
        bm().close_book();
        {
            let mut x = bm();
            x.mode = Mode::Spell("fire".into());
            x.snap_target();
            x.aim();
        }
        snap("b2").await;
        battle::confirm();
        rt::sleep(0.75).await;
        snap("b3").await;
        my_turn().await;
        {
            let mut x = bm();
            x.auto = true;
            x.view(16.0, -0.6);
        }
        battle::do_guard();
        rt::sleep(5.0).await;
        snap("b4").await;
        rt::sleep(4.0).await;
        snap("b5").await;
    }
    {
        let mut x = bm();
        x.auto = true;
        x.fast = 20.0;
    }
    if b().player_turn {
        battle::do_guard();
    }
    rt::until(|| !battle::on_field()).await;
    rt::frames(3).await;
}
async fn look() {
    let l = [("reapers", 8), ("slingers", 6), ("foxes", 5), ("archers", 3), ("healers", 5)];
    at(-9.0, 52.0, 0.35, "l0").await;
    at(28.0, 74.0, -0.2, "l1").await;
    at(-22.0, -58.0, 0.0, "l2").await;
    shots("farm", &l, "l_farm").await;
    shots("fort", &l, "l_fort").await;
}
async fn city() {
    {
        let mut s = gm();
        s.stage = 4;
        s.city = 3;
        s.stones = vec![0, 100, 101];
    }
    go_land("city").await;
    for (x, z, y, n) in [(1.0, 70.0, 0.0, "c0"), (0.0, 30.0, 0.0, "c1"), (0.0, 4.0, 0.0, "c2"), (22.0, -24.0, -0.6, "c3"), (0.0, -44.0, 0.0, "c4")] {
        at(x, z, y, n).await;
    }
    window(screens::map(), "c5").await;
    shots("c_stairs", &[("reapers", 9), ("archers", 7), ("swords", 6), ("wolves", 6), ("healers", 5)], "c_st").await;
    go_land("crypt").await;
    for (z, n) in [(33.0, "c7"), (20.0, "c8"), (-2.5, "c9"), (-50.0, "c10")] {
        at(0.0, z, 0.0, n).await;
    }
    shots("c_crypt", &[("reapers", 9), ("archers", 7)], "c_cr").await;
}
async fn snow() {
    {
        let mut s = gm();
        s.stage = 4;
        s.city = 6;
        s.snow = 4;
        s.stones = vec![300, 301];
        s.clock = 0.42;
        s.lens = vec![2, 0, 6, 4];
    }
    go_land("snow").await;
    for (x, z, y, n) in [(0.0, 88.0, 0.0, "s0"), (-14.0, 66.0, 0.9, "s1"), (0.0, 47.0, 0.0, "s2"), (-39.0, -4.0, 1.5, "s3"), (50.0, 13.0, -0.4, "s4"), (0.0, -8.0, 0.0, "s5"), (0.0, -50.0, 0.0, "s6")] {
        at(x, z, y, n).await;
    }
    shots("s_lake", &[("yetis", 1), ("bulls", 2), ("huskies", 7), ("swords", 5), ("archers", 7), ("lampers", 6)], "s_lk").await;
}
async fn night() {
    for (i, c) in [0.27, 0.5, 0.72, 0.9].into_iter().enumerate() {
        gm().clock = c;
        wm().daylight();
        wm().tick(0.0, on(0.0, 60.0));
        let l = w().dark();
        pm().lamp(l);
        at([-8.0, -8.0, 24.0, 50.0][i], [48.0, 48.0, 74.0, 30.0][i], [0.9, 0.9, -0.6, 0.0][i], &format!("n{i}")).await;
    }
}
