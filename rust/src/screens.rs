//! Вікна: діалоги, вербування, військо, порівняння армій, підсумки, налаштування.
use crate::db::{self, Id, Item, db, item, unit};
use crate::g::{self, RES, SLOTS, cfg, cfg_mut, changed, g, gm, toast};
use crate::rt::Chan;
use crate::ui::*;
use crate::util::*;
use crate::views::{HeroView, UnitView};
use crate::wheel::Wheel;
use crate::{game, player, snd, world};
use godot::builtin::Side;
use godot::classes::box_container::AlignmentMode;
use godot::classes::control::{FocusMode, GrowDirection, LayoutPreset, LayoutPresetMode, SizeFlags};
use godot::classes::scroll_container::ScrollMode;
use godot::classes::*;
use godot::global::HorizontalAlignment;
use godot::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

thread_local! {
    static STACK: RefCell<Vec<Gd<ColorRect>>> = const { RefCell::new(Vec::new()) };
    /// Дія на X / Tab у відкритому вікні.
    static ALT: RefCell<Option<Rc<dyn Fn()>>> = const { RefCell::new(None) };
}
pub fn busy() -> bool {
    STACK.with(|s| !s.borrow().is_empty())
}
pub fn drop_all() {
    STACK.with(|s| s.borrow_mut().drain(..).for_each(|w| kill(Some(w))));
    ALT.with(|a| *a.borrow_mut() = None);
}

struct Win {
    root: Gd<ColorRect>,
}
impl Win {
    fn open(dim: f32) -> Win {
        let mut r = ColorRect::new_alloc();
        r.set_color(rgba(0.02, 0.015, 0.02, dim));
        game::ui_root().add_child(&r);
        fill(&r);
        STACK.with(|s| s.borrow_mut().push(r.clone()));
        Input::singleton().set_mouse_mode(input::MouseMode::VISIBLE);
        Win { root: r }
    }
    fn center(&mut self, w: f32) -> Gd<VBoxContainer> {
        let mut cc = CenterContainer::new_alloc();
        self.root.add_child(&cc);
        fill(&cc);
        let mut p = PanelContainer::new_alloc();
        min_size(&p, w, 0.0);
        cc.add_child(&p);
        let v = vb(14);
        p.add_child(&v);
        v
    }
    fn alt(&self, f: impl Fn() + 'static) {
        ALT.with(|a| *a.borrow_mut() = Some(Rc::new(f)));
    }
    fn close(self) {
        STACK.with(|s| s.borrow_mut().retain(|x| *x != self.root));
        ALT.with(|a| *a.borrow_mut() = None);
        kill(Some(self.root));
    }
}

fn buttons(n: &Gd<Node>, out: &mut Vec<Gd<Button>>) {
    if let Ok(b) = n.clone().try_cast::<Button>() {
        out.push(b);
    }
    n.get_children().iter_shared().for_each(|c| buttons(&c, out));
}
/// Клавіші вікна. Повертає `true`, якщо подію використано.
pub fn input(e: &Gd<InputEvent>) -> bool {
    let Some(top) = STACK.with(|s| s.borrow().last().cloned()) else { return false };
    if e.is_action_pressed("army")
        && let Some(f) = ALT.with(|a| a.borrow().clone())
    {
        f();
        return true;
    }
    if e.is_action_pressed("ui_cancel") {
        // B/Esc натискає останню кнопку вікна («закрити»), крім вибору шляху
        let mut l = vec![];
        buttons(&top.upcast(), &mut l);
        let text = |b: &Gd<Button>| b.get_text().to_string();
        if let Some(b) = l.last_mut().filter(|b| ["Готово", "Закрити", "Далі", "Відступити", "Вийти", "Бувай"].contains(&text(b).as_str())) {
            b.emit_signal("pressed", &[]);
        } else if let Some(b) = l.first_mut().filter(|b| text(b) == "Продовжити") {
            b.emit_signal("pressed", &[]);
        }
        return true;
    }
    false
}

/// Розмова внизу екрана; повертає номер відповіді.
pub async fn talk(who: &str, text: &str, opts: &[&str]) -> usize {
    let mut w = Win::open(0.12);
    let ch: Chan<usize> = Chan::new();
    let mut p = PanelContainer::new_alloc();
    w.root.add_child(&p);
    let mut v = vb(12);
    p.add_child(&v);
    v.add_child(&title(who, 30, GOLD));
    v.add_child(&wrap(text, 860.0, 24, TEXT));
    let wide = opts.len() > 2 || opts.iter().map(|o| o.chars().count()).sum::<usize>() >= 62 && opts.len() > 1;
    let mut row: Gd<BoxContainer> = if wide { vb(8).upcast() } else { hb(12).upcast() };
    v.add_child(&row);
    for (i, o) in opts.iter().enumerate() {
        let c = ch.clone();
        row.add_child(&button(o, 0.0, move || c.send(i)));
    }
    p.set_anchors_and_offsets_preset_ex(LayoutPreset::CENTER_BOTTOM).resize_mode(LayoutPresetMode::MINSIZE).done();
    p.set_h_grow_direction(GrowDirection::BOTH);
    p.set_v_grow_direction(GrowDirection::BEGIN);
    p.set_offset(Side::BOTTOM, -36.0);
    p.set_offset(Side::TOP, -36.0);
    focus(&row);
    let r = ch.recv().await;
    w.close();
    r
}
pub async fn say(who: &str, text: &str) {
    talk(who, text, &["Далі"]).await;
}

// ---------- спільні частини ----------
fn have(id: &str) -> i32 {
    g().army.iter().filter(|a| a.0 == *id).map(|a| a.1).sum()
}
/// Кнопка-рядок із власним умістом.
fn row_button(w: f32, h: f32, margin: i32) -> (Gd<Button>, Gd<HBoxContainer>) {
    let mut b = Button::new_alloc();
    min_size(&b, w, h);
    lively(&b);
    let q = hb(10);
    b.add_child(&q);
    dock(&q, LayoutPreset::FULL_RECT, margin);
    pass(&q);
    (b, q)
}
fn spacer() -> Gd<Control> {
    let c = gap(0.0, 0.0);
    expand(&c);
    c
}
fn space_down() -> Gd<Control> {
    let mut c = gap(0.0, 0.0);
    c.set_v_size_flags(SizeFlags::EXPAND_FILL);
    c
}
fn right(t: &str, s: i32, c: Color) -> Gd<Label> {
    let mut l = strong(t, s, c);
    expand(&l);
    l.set_horizontal_alignment(HorizontalAlignment::RIGHT);
    l
}
fn heading(v: &mut Gd<VBoxContainer>, t: &str) -> Gd<HBoxContainer> {
    let mut h = hb(14);
    v.add_child(&h);
    let l = title(t, 34, GOLD);
    expand(&l);
    h.add_child(&l);
    h
}
/// Комірка загону: портрет із кількістю; порожня комірка неактивна.
fn slot(a: Option<(Id, i32)>, marked: bool, size: f32) -> Gd<Button> {
    let mut b = Button::new_alloc();
    min_size(&b, size, size);
    let Some((id, n)) = a else {
        b.set_disabled(true);
        return b;
    };
    lively(&b);
    if marked {
        b.add_theme_stylebox_override("normal", &style(rgb(0.35, 0.25, 0.1), GOLD, 3, 5, 4.0));
    }
    let mut c = card(&id, n, size - 22.0, false);
    b.add_child(&c);
    c.set_anchors_and_offsets_preset(LayoutPreset::CENTER);
    c.set_h_grow_direction(GrowDirection::BOTH);
    c.set_v_grow_direction(GrowDirection::BOTH);
    b
}
fn scroll(host: &mut Gd<impl Inherits<Node> + GodotClass>, w: f32, h: f32) -> Gd<ScrollContainer> {
    let mut s = ScrollContainer::new_alloc();
    min_size(&s, w, h);
    s.set_horizontal_scroll_mode(ScrollMode::DISABLED);
    s.set_follow_focus(true);
    host.clone().upcast::<Node>().add_child(&s);
    s
}
fn list_box(host: &mut Gd<VBoxContainer>, h: f32) -> Gd<VBoxContainer> {
    let mut s = scroll(host, 446.0, h);
    let v = vb(5);
    expand(&v);
    s.add_child(&v);
    v
}
fn send<T: Copy + 'static>(b: &Gd<Button>, sig: &str, ch: &Chan<T>, v: T) {
    let c = ch.clone();
    on(b, sig, move || c.send(v));
}

// ---------- вербування ----------
#[derive(Clone, Copy)]
enum Hire {
    Look(Id),
    One(Option<Id>),
    All,
    Done,
}
pub async fn recruit(who: &str, ids: &'static [Id]) {
    let mut w = Win::open(0.45);
    let mut v = w.center(1200.0);
    let ch: Chan<Hire> = Chan::new();
    let mut top = hb(10);
    v.add_child(&top);
    top.add_child(&title(who, 34, GOLD));
    let mut info = right("", 21, GOLD);
    top.add_child(&info);
    let mut h = hb(16);
    v.add_child(&h);
    let mut rows = vb(5);
    expand(&rows);
    h.add_child(&rows);
    let mut side = vb(10);
    h.add_child(&side);
    let mut view = UnitView::new(430.0);
    side.add_child(&view.node);
    let mut upd = vec![];
    for id in ids {
        let (b, mut q) = row_button(540.0, 56.0, 6);
        rows.add_child(&b);
        q.add_child(&pic(id, 44.0));
        let nm = title(&unit(id).name, 22, TEXT);
        expand(&nm);
        q.add_child(&nm);
        let pr = label("", 18, DIM);
        q.add_child(&pr);
        send(&b, "focus_entered", &ch, Hire::Look(*id));
        send(&b, "pressed", &ch, Hire::One(Some(*id)));
        upd.push((*id, nm, pr));
    }
    let mut bb = hb(10);
    side.add_child(&bb);
    for (t, e, wd) in [("Найняти 1", Hire::One(None), 170.0), ("Найняти всіх", Hire::All, 190.0)] {
        let c = ch.clone();
        let mut b = button(t, wd, move || c.send(e));
        b.set_focus_mode(FocusMode::NONE);
        bb.add_child(&b);
    }
    let mut f = hb(24);
    v.add_child(&f);
    f.add_child(&hint("ui_accept", "Найняти одного", 19).0);
    f.add_child(&hint("army", "Найняти всіх", 19).0);
    f.add_child(&spacer());
    let c = ch.clone();
    f.add_child(&button("Готово", 180.0, move || c.send(Hire::Done)));
    let c = ch.clone();
    w.alt(move || c.send(Hire::All));
    let mut sel = ids[0];
    focus(&rows);
    loop {
        {
            let s = g();
            info.set_text(&format!("Золото {}     Лідерство {} на кожен загін     Загонів {}/{SLOTS}     Резерв {}/{RES}", s.gold, g::stat("lead"), s.army.len(), s.reserve.len()));
        }
        for (id, nm, pr) in &mut upd {
            let c = g::cap(id);
            let u = unit(id);
            let stock = g().stock.get(id).copied().unwrap_or(0);
            pr.set_text(&if c < 1 { format!("замало лідерства (треба {})", u.lead) } else { format!("{} зол.   є {stock}   у тебе {}   до {c} в загоні", u.cost, have(id)) });
            nm.set_modulate(rgba(1.0, 1.0, 1.0, if g::can_hire(id) > 0 { 1.0 } else { 0.5 }));
        }
        view.show(sel, have(&sel), false);
        let n = match ch.recv().await {
            Hire::Look(id) => {
                sel = id;
                continue;
            }
            Hire::One(id) => {
                sel = id.unwrap_or(sel);
                1
            }
            Hire::All => g::can_hire(&sel),
            Hire::Done => break,
        };
        if n < 1 || g::can_hire(&sel) < n {
            snd::play("error", 0.5);
            continue;
        }
        hire(sel, n);
    }
    w.close();
}
/// Наймає воїнів і рухає перше завдання.
pub fn hire(id: Id, n: i32) {
    g::hire(id, n);
    snd::play("coins", 0.7);
    if g().stage == 1 {
        let done = g().won.len() >= 3;
        gm().stage = if done { 3 } else { 2 };
        toast("Завдання: прожени попільників. Їхні табори позначено на компасі");
        changed();
    }
}

// ---------- військо ----------
#[derive(Clone, Copy)]
enum Army {
    /// 0 — військо, 1 — резерв; -1 — сама Ярина.
    Look(usize, i32),
    Press(usize, i32),
    Alt,
    Go(i32),
}
pub async fn army() {
    let mut w = Win::open(0.45);
    let mut v = w.center(1200.0);
    let ch: Chan<Army> = Chan::new();
    let mut top = heading(&mut v, &format!("{}, рівень {}", db::HERO, g().level));
    let pts = g().points;
    let tal = if pts > 0 { format!("Таланти ({pts})") } else { "Таланти".into() };
    for (t, n, wd) in [("Спорядження", 3, 180.0), (tal.as_str(), 1, 160.0), ("Карта", 2, 120.0)] {
        let c = ch.clone();
        top.add_child(&button(t, wd, move || c.send(Army::Go(n))));
    }
    let mut h = hb(20);
    v.add_child(&h);
    let mut left = vb(8);
    expand(&left);
    h.add_child(&left);
    let mut hr = hb(16);
    left.add_child(&hr);
    hr.add_child(&pic("hero", 96.0));
    let mut c = vb(3);
    hr.add_child(&c);
    {
        let s = g().clone();
        let st = |k| g::stat(k);
        c.add_child(&label(&format!("Атака {}    Захист {}    Магія {}    Мана {}", st("atk"), st("def"), st("magic"), st("mana_max")), 21, TEXT));
        c.add_child(&label(&format!("Лідерство {} на кожен загін", st("lead")), 21, GOLD));
        c.add_child(&label(&format!("Досвід {} із {}    Золото {}", s.xp, g::xp_need(), s.gold), 20, DIM));
        let sp: Vec<String> = db().m.spells.iter().map(|(k, d)| format!("{} {}", d.name, "I".repeat(s.spells[k] as usize))).collect();
        c.add_child(&wrap(&sp.join(", "), 440.0, 19, DIM));
        c.add_child(&label(&format!("Трави {} (+{} мани в наступному бою)    Сторінки {}/3", s.herbs, (s.herbs * 3).min(12), s.pages), 19, DIM));
    }
    let mut body = vb(8);
    left.add_child(&body);
    let mut view = UnitView::new(400.0);
    h.add_child(&view.node);
    let mut f = hb(24);
    v.add_child(&f);
    f.add_child(&hint("ui_accept", "Взяти й поміняти місцями", 19).0);
    f.add_child(&hint("army", "У резерв або назад", 19).0);
    f.add_child(&spacer());
    let c = ch.clone();
    f.add_child(&button("Закрити", 160.0, move || c.send(Army::Go(0))));
    let c = ch.clone();
    w.alt(move || c.send(Army::Alt));
    let mut hold: Option<i32> = None;
    let mut at = (0usize, -1i32);
    let mut rebuild = true;
    let next = loop {
        if std::mem::take(&mut rebuild) {
            clear_kids(&body);
            let lists = [g().army.clone(), g().reserve.clone()];
            let mut focus_to: Option<Gd<Button>> = None;
            for k in 0..2 {
                let l = &lists[k];
                body.add_child(&strong(&if k == 0 { format!("Військо: Ярина та {} із {SLOTS} загонів, порядок як у бою", l.len()) } else { format!("Резерв: {} із {RES}", l.len()) }, 21, GOLD));
                let mut row = if k == 0 {
                    let r = grid(5, 6, 6);
                    body.add_child(&r);
                    r
                } else {
                    // резерв на 40 загонів прокручується за виділенням
                    let r = grid(8, 5, 5);
                    scroll(&mut body, 0.0, 144.0).add_child(&r);
                    r
                };
                let first = if k == 0 { -1 } else { 0 };
                for i in first..if k == 0 { SLOTS } else { RES } as i32 {
                    let a = if i < 0 { Some(("hero".into(), 1)) } else { l.get(i as usize).copied() };
                    let b = slot(a, k == 0 && hold == Some(i), if k == 0 { 88.0 } else { 67.0 });
                    if a.is_some() {
                        send(&b, "focus_entered", &ch, Army::Look(k, i));
                        send(&b, "pressed", &ch, Army::Press(k, i));
                        if at.0 == k && i <= at.1.max(first) {
                            focus_to = Some(b.clone());
                        }
                    }
                    row.add_child(&b);
                }
            }
            match focus_to {
                Some(mut b) => b.grab_focus(),
                None => {
                    focus(&body);
                }
            }
        }
        match ch.recv().await {
            Army::Look(k, i) => {
                at = (k, i);
                let l = if k == 0 { g().army.clone() } else { g().reserve.clone() };
                if i < 0 {
                    view.show("hero".into(), 1, false);
                } else if let Some(a) = l.get(i as usize) {
                    view.show(a.0, a.1, false);
                }
            }
            Army::Press(0, -1) => break 3,
            Army::Press(0, i) => {
                match hold.take() {
                    None => hold = Some(i),
                    Some(o) if o != i => g::swap(o as usize, i as usize),
                    _ => {}
                }
                snd::play("cloth", 0.5);
                at = (0, i);
                rebuild = true;
            }
            Army::Press(..) => {}
            Army::Alt => {
                let ok = if at.0 == 0 { g::to_reserve(at.1) } else { g::from_reserve(at.1) };
                hold = None;
                snd::play(if ok { "cloth" } else { "error" }, 0.6);
                rebuild = true;
            }
            Army::Go(n) => break n,
        }
    };
    w.close();
    match next {
        1 => talents().await,
        2 => map().await,
        3 => gear().await,
        _ => {}
    }
}
/// Огляд одного загону просто в бою.
pub async fn inspect(id: Id, n: i32, foe: bool) {
    let mut w = Win::open(0.5);
    let mut v = w.center(0.0);
    let ch: Chan<()> = Chan::new();
    let mut u = UnitView::new(460.0);
    v.add_child(&u.node);
    u.show(id, n, foe);
    let c = ch.clone();
    let mut b = button("Закрити", 160.0, move || c.send(()));
    v.add_child(&b);
    b.grab_focus();
    ch.recv().await;
    w.close();
}

// ---------- перед боєм ----------
#[derive(Clone, Copy)]
enum Cmp {
    Look(Id, i32, bool),
    Press(usize),
    Go(bool),
}
/// Обидві армії, жива модель загону, порядок свого війська. `true` — до бою.
pub async fn compare(id: Id) -> bool {
    let b = db::battle(&id);
    let mut w = Win::open(0.6);
    let mut v = w.center(1200.0);
    let ch: Chan<Cmp> = Chan::new();
    let mut t = title(&b.name, 36, GOLD);
    center(&mut t);
    v.add_child(&t);
    let mut i = wrap(&b.intro, 1100.0, 20, DIM);
    center(&mut i);
    v.add_child(&i);
    let sum = |l: &[(Id, i32)]| l.iter().map(|e| db::power(&e.0, e.1)).sum::<f32>();
    let theirs = sum(&b.enemies);
    let mine = if b.drill { db::power("hero", 1) + sum(&b.army) } else { g::power() };
    let mut h = hb(14);
    h.set_alignment(AlignmentMode::CENTER);
    v.add_child(&h);
    let mut view = UnitView::new(370.0);
    let mut cols = [grid(3, 6, 6), grid(3, 6, 6)];
    for k in 0..2 {
        let mut c = vb(6);
        min_size(&c, 258.0, 0.0);
        c.add_child(&title(["Твоє військо", "Вороги"][k], 24, [GOLD, rgb(1.0, 0.5, 0.3)][k]));
        c.add_child(&cols[k]);
        h.add_child(&c);
        if k == 0 {
            h.add_child(&view.node);
        }
    }
    for e in &b.enemies {
        let s = slot(Some(*e), false, 82.0);
        send(&s, "focus_entered", &ch, Cmp::Look(e.0, e.1, true));
        cols[1].add_child(&s);
    }
    let mut br = hb(0);
    min_size(&br, 0.0, 14.0);
    v.add_child(&br);
    for (n, c) in [(mine, rgb(0.85, 0.65, 0.3)), (theirs, rgb(0.75, 0.22, 0.12))] {
        let mut r = ColorRect::new_alloc();
        r.set_color(c);
        expand(&r);
        r.set_stretch_ratio(n / (mine + theirs));
        br.add_child(&r);
    }
    let mut f = hb(20);
    f.set_alignment(AlignmentMode::CENTER);
    v.add_child(&f);
    let rt = db::rating(mine, theirs);
    let rl = title(rt.0, 27, rt.1);
    min_size(&rl, 300.0, 0.0);
    f.add_child(&rl);
    let c = ch.clone();
    let mut go = button("До бою!", 200.0, move || c.send(Cmp::Go(true)));
    f.add_child(&go);
    let c = ch.clone();
    f.add_child(&button("Відступити", 200.0, move || c.send(Cmp::Go(false))));
    if !b.drill {
        f.add_child(&hint("ui_accept", "На загоні: поміняти місцями", 18).0);
    }
    snd::play("horn", 0.5);
    view.show("hero".into(), 1, false);
    let mut hold: Option<usize> = None;
    let mut to: Option<usize> = None;
    let mut rebuild = true;
    let r = loop {
        if std::mem::take(&mut rebuild) {
            clear_kids(&cols[0]);
            let l = if b.drill { b.army.clone() } else { g().army.clone() };
            let s = slot(Some(("hero".into(), 1)), false, 82.0);
            send(&s, "focus_entered", &ch, Cmp::Look("hero".into(), 1, false));
            cols[0].add_child(&s);
            for (k, a) in l.iter().enumerate() {
                let mut s = slot(Some(*a), hold == Some(k), 82.0);
                send(&s, "focus_entered", &ch, Cmp::Look(a.0, a.1, false));
                send(&s, "pressed", &ch, Cmp::Press(k));
                cols[0].add_child(&s);
                if to == Some(k) {
                    s.grab_focus();
                }
            }
            if to.is_none() {
                go.grab_focus();
            }
        }
        match ch.recv().await {
            Cmp::Look(i, n, foe) => view.show(i, n, foe),
            Cmp::Press(k) if !b.drill => {
                match hold.take() {
                    None => hold = Some(k),
                    Some(o) if o != k => g::swap(o, k),
                    _ => {}
                }
                snd::play("cloth", 0.5);
                to = Some(k);
                rebuild = true;
            }
            Cmp::Press(_) => {}
            Cmp::Go(y) => break y,
        }
    };
    w.close();
    r
}

// ---------- речі ----------
fn item_row(it: &'static Item, note: &str) -> Gd<Button> {
    let c = db().i.rarity[it.rar].col;
    let (b, mut h) = row_button(430.0, 52.0, 7);
    h.add_child(&icon(&it.icon, 36.0, c));
    let n = title(&it.name, 21, c);
    expand(&n);
    h.add_child(&n);
    h.add_child(&label(note, 18, DIM));
    b
}
fn stats_or(i: &Item, none: &str) -> String {
    if i.stats.is_empty() { none.into() } else { db::stat_text(&i.stats) }
}
fn item_info(v: &mut Gd<VBoxContainer>, id: Id) {
    clear_kids(v);
    let it = item(&id);
    let r = db::rarity(&id);
    v.add_child(&title(&it.name, 26, r.col));
    v.add_child(&label(&format!("{}, {}", db().i.slots[&it.slot], r.name), 18, DIM));
    v.add_child(&wrap(&stats_or(it, "Без бонусів"), 330.0, 21, TEXT));
    let cur = db().i.equip.iter().filter(|q| q.kind == it.slot).find_map(|q| g().eq.get(&q.key).copied());
    if let Some(c) = cur.filter(|c| *c != id) {
        v.add_child(&wrap(&format!("Зараз: {} ({})", item(&c).name, stats_or(item(&c), "без бонусів")), 330.0, 18, DIM));
    }
    if let Some(t) = &it.text {
        v.add_child(&wrap(t, 330.0, 18, DIM));
    }
    if let Some(s) = it.set {
        let st = &db().i.sets[&s];
        let n = g::set_count(&s);
        v.add_child(&strong(&format!("Комплект «{}»: {n}", st.name), 19, GOLD));
        for (lv, b) in &st.bonus {
            v.add_child(&wrap(&format!("{lv} речі: {}", db::stat_text(b)), 330.0, 18, if n >= lv.parse().unwrap_or(99) { TEXT } else { DIM }));
        }
    }
}
#[derive(Clone, Copy)]
enum Gear {
    Slot(usize),
    Enter,
    Look(Id),
    Put(Option<Id>),
    Alt,
    Done,
}
/// Спорядження: ліворуч слоти Ярини або коня, посередині вигляд, праворуч речі для вибраного слота.
pub async fn gear() {
    let mut w = Win::open(0.45);
    let mut v = w.center(1200.0);
    let ch: Chan<Gear> = Chan::new();
    let mut top = hb(10);
    v.add_child(&top);
    let mut tt = title("", 34, GOLD);
    expand(&tt);
    top.add_child(&tt);
    let mut st = strong("", 20, GOLD);
    top.add_child(&st);
    let mut h = hb(16);
    v.add_child(&h);
    let mut slots = vb(3);
    min_size(&slots, 330.0, 530.0);
    h.add_child(&slots);
    let mut view = HeroView::new(290.0, 530.0);
    h.add_child(&view.node);
    let mut side = vb(8);
    h.add_child(&side);
    let mut bag = list_box(&mut side, 270.0);
    let mut info = vb(4);
    min_size(&info, 446.0, 250.0);
    side.add_child(&info);
    let mut f = hb(24);
    v.add_child(&f);
    f.add_child(&hint("ui_accept", "Вибрати слот, потім річ", 19).0);
    let mut other = hint("army", "", 19);
    f.add_child(&other.0);
    f.add_child(&spacer());
    let c = ch.clone();
    f.add_child(&button("Закрити", 160.0, move || c.send(Gear::Done)));
    let c = ch.clone();
    w.alt(move || c.send(Gear::Alt));
    let eq = &db().i.equip;
    let mut horse = false;
    let mut sel = eq.iter().position(|q| q.key == "weapon").unwrap();
    let mut rebuild = true;
    loop {
        if std::mem::take(&mut rebuild) {
            clear_kids(&slots);
            tt.set_text(if horse { "Спорядження коня" } else { "Спорядження Ярини" });
            let s = |k| g::stat(k);
            let u = unit("hero");
            st.set_text(&if horse {
                format!("Швидкість коня +{}%  Лідерство {}", s("ride"), s("lead"))
            } else {
                format!("Удар {}-{}  Здоров'я {}  Атака {}  Захист {}  Магія {}  Мана {}  Лідерство {}", u.dmg[0], u.dmg[1], u.hp, s("atk"), s("def"), s("magic"), s("mana_max"), s("lead"))
            });
            other.1.set_text(if horse { "Слоти Ярини" } else { "Слоти коня" });
            view.redress(horse);
            for (i, q) in eq.iter().enumerate().filter(|(_, q)| q.horse == horse) {
                let on = g().eq.get(&q.key).copied();
                let (mut b, mut hx) = row_button(330.0, 41.0, 5);
                match on {
                    Some(id) => {
                        hx.add_child(&icon(&item(&id).icon, 28.0, db::rarity(&id).col));
                        hx.add_child(&title(&item(&id).name, 19, db::rarity(&id).col));
                    }
                    None => {
                        hx.add_child(&icon(&q.icon, 28.0, rgba(1.0, 1.0, 1.0, 0.22)));
                        hx.add_child(&title(&q.name, 19, DIM));
                    }
                }
                send(&b, "focus_entered", &ch, Gear::Slot(i));
                send(&b, "pressed", &ch, Gear::Enter);
                slots.add_child(&b);
                if i == sel {
                    b.grab_focus();
                }
            }
        }
        match ch.recv().await {
            Gear::Slot(i) => {
                sel = i;
                let q = &eq[i];
                clear_kids(&bag);
                clear_kids(&info);
                let on = g().eq.get(&q.key).copied();
                if let Some(id) = on {
                    item_info(&mut info, id);
                    let c = ch.clone();
                    bag.add_child(&button(&format!("Зняти: {}", item(&id).name), 430.0, move || c.send(Gear::Put(None))));
                }
                let own: Vec<Id> = g().items.iter().copied().filter(|id| item(id).slot == q.kind && Some(*id) != on).collect();
                for id in &own {
                    let b = item_row(item(id), if g::slot_of(id).is_some() { "в іншому слоті" } else { "" });
                    send(&b, "focus_entered", &ch, Gear::Look(*id));
                    send(&b, "pressed", &ch, Gear::Put(Some(*id)));
                    bag.add_child(&b);
                }
                if on.is_none() && own.is_empty() {
                    bag.add_child(&wrap("Для цього слота речей ще немає. Шукай у крамницях, скринях і після боїв.", 420.0, 19, DIM));
                }
            }
            Gear::Enter => {
                if !focus(&bag) {
                    snd::play("error", 0.4);
                }
            }
            Gear::Look(id) => item_info(&mut info, id),
            Gear::Put(id) => {
                snd::play("cloth", 0.7);
                g::put(eq[sel].key, id);
                rebuild = true;
            }
            Gear::Alt => {
                horse = !horse;
                sel = eq.iter().position(|q| q.key == if horse { "h_saddle" } else { "weapon" }).unwrap();
                snd::play("page", 0.6);
                rebuild = true;
            }
            Gear::Done => break,
        }
    }
    w.close();
}

// ---------- крамниця ----------
#[derive(Clone, Copy)]
enum Shop {
    Look(Id),
    Good(usize),
    Buy(usize, Id),
    Sell(usize, Id),
    Take(usize, usize),
    Alt,
    Done,
}
const GOODS: [(&str, i32, &str); 2] = [("Цілющі трави", 18, "+3 мани в наступному бою"), ("Сторінка закляття", 70, "Три сторінки посилюють закляття")];
pub async fn shop(who: &str, key: &'static str) {
    let mut w = Win::open(0.45);
    let mut v = w.center(860.0);
    let ch: Chan<Shop> = Chan::new();
    let mut top = heading(&mut v, &format!("Крамниця: {who}"));
    let mut gd = strong("", 23, GOLD);
    top.add_child(&gd);
    let mut h = hb(16);
    v.add_child(&h);
    let mut lh = vb(0);
    h.add_child(&lh);
    let mut list = list_box(&mut lh, 480.0);
    let mut info = vb(6);
    min_size(&info, 350.0, 480.0);
    h.add_child(&info);
    let mut f = hb(24);
    v.add_child(&f);
    f.add_child(&hint("ui_accept", "Вибрати", 19).0);
    let mut other = hint("army", "", 19);
    f.add_child(&other.0);
    f.add_child(&spacer());
    let c = ch.clone();
    f.add_child(&button("Готово", 160.0, move || c.send(Shop::Done)));
    let c = ch.clone();
    w.alt(move || c.send(Shop::Alt));
    let (mut sell, mut at, mut rebuild) = (false, 0, true);
    let half = |id: &Id| (item(id).price as f32 * 0.4) as i32;
    loop {
        if std::mem::take(&mut rebuild) {
            clear_kids(&list);
            let gold = g().gold;
            gd.set_text(&format!("Золото {gold}"));
            other.1.set_text(if sell { "Купувати" } else { "Продавати" });
            let mut rows: Vec<Gd<Button>> = vec![];
            let goods: Vec<Id> = if sell { g().items.iter().copied().filter(|i| g::slot_of(i).is_none()).collect() } else { g().shops.get(key).cloned().unwrap_or_default() };
            for (k, id) in goods.iter().enumerate() {
                let pr = item(id).price;
                let mut b = item_row(item(id), &if sell { format!("+{} зол.", half(id)) } else { format!("{pr} зол.") });
                send(&b, "focus_entered", &ch, Shop::Look(*id));
                send(&b, "pressed", &ch, if sell { Shop::Sell(k, *id) } else { Shop::Buy(k, *id) });
                if !sell && gold < pr {
                    b.set_modulate(rgba(1.0, 1.0, 1.0, 0.6));
                }
                rows.push(b);
            }
            if !sell {
                for (k, q) in GOODS.iter().enumerate() {
                    let n = rows.len();
                    let c = ch.clone();
                    let b = button(&format!("{}      {} зол.", q.0, q.1), 430.0, move || c.send(Shop::Take(n, k)));
                    send(&b, "focus_entered", &ch, Shop::Good(k));
                    rows.push(b);
                }
            }
            rows.iter().for_each(|b| list.add_child(b));
            if rows.is_empty() {
                list.add_child(&wrap("Продавати поки нічого: вдягнене не продається.", 420.0, 20, DIM));
                focus(&f);
            } else {
                let n = at.min(rows.len() - 1);
                rows[n].grab_focus();
            }
        }
        match ch.recv().await {
            Shop::Look(id) => item_info(&mut info, id),
            Shop::Good(k) => {
                clear_kids(&info);
                info.add_child(&title(GOODS[k].0, 26, TEXT));
                info.add_child(&wrap(GOODS[k].2, 330.0, 20, DIM));
            }
            Shop::Buy(k, id) => {
                let pr = item(&id).price;
                if g().gold < pr {
                    snd::play("error", 0.6);
                    toast("Замало золота");
                    continue;
                }
                {
                    let mut s = gm();
                    s.gold -= pr;
                    s.items.push(id);
                    if let Some(l) = s.shops.get_mut(key) {
                        l.retain(|x| *x != id);
                    }
                }
                snd::play("coins", 0.8);
                toast(format!("Куплено: {}. Вдягни у вікні спорядження", item(&id).name));
                at = k;
                rebuild = true;
            }
            Shop::Sell(k, id) => {
                {
                    let mut s = gm();
                    s.items.retain(|x| *x != id);
                    s.gold += half(&id);
                }
                snd::play("coins", 0.8);
                at = k;
                rebuild = true;
            }
            Shop::Take(row, k) => {
                let q = GOODS[k];
                if g().gold < q.1 {
                    snd::play("error", 0.6);
                    continue;
                }
                let n = {
                    let mut s = gm();
                    s.gold -= q.1;
                    let c = if k == 0 { &mut s.herbs } else { &mut s.pages };
                    *c += 1;
                    *c
                };
                snd::play("coins", 0.8);
                toast(format!("{}: тепер {n}", q.0));
                at = row;
                rebuild = true;
            }
            Shop::Alt => {
                sell = !sell;
                at = 0;
                snd::play("page", 0.6);
                rebuild = true;
            }
            Shop::Done => break,
        }
        if rebuild {
            changed();
        }
    }
    w.close();
}

// ---------- таланти ----------
#[derive(Clone, Copy)]
enum Tal {
    Look(Id),
    Pick(Id),
    Done,
}
pub async fn talents() {
    let mut w = Win::open(0.65);
    let mut v = w.center(1160.0);
    let ch: Chan<Tal> = Chan::new();
    let mut h = hb(24);
    v.add_child(&h);
    let (a, b) = (ch.clone(), ch.clone());
    let mut wh = Wheel::new(move |t| a.send(Tal::Pick(t)), move |t| b.send(Tal::Look(t)));
    h.add_child(&wh.node);
    let mut s = vb(12);
    min_size(&s, 440.0, 0.0);
    h.add_child(&s);
    s.add_child(&title("Таланти", 34, GOLD));
    s.add_child(&wrap("Новий рівень дає 1 очко (число в центрі). Рішення в завданнях теж рухають шляхами.", 440.0, 19, DIM));
    let mut nm = title("", 28, Color::WHITE);
    let mut tx = wrap("", 440.0, 22, TEXT);
    let mut rq = wrap("", 440.0, 20, DIM);
    for l in [&nm, &tx, &rq] {
        s.add_child(l);
    }
    s.add_child(&space_down());
    s.add_child(&hint("ui_accept", "Вивчити", 19).0);
    s.add_child(&hint("ui_cancel", "Закрити", 19).0);
    let c = ch.clone();
    s.add_child(&button("Готово", 0.0, move || c.send(Tal::Done)));
    wh.first().grab_focus();
    loop {
        let t = match ch.recv().await {
            Tal::Done => break,
            Tal::Look(t) => t,
            Tal::Pick(t) => {
                if g::can_learn(&t) {
                    g::learn(t);
                    snd::play("magic", 1.0);
                    wh.refresh();
                } else {
                    snd::play("error", 0.5);
                }
                t
            }
        };
        let d = &db().m.talents[&t];
        let p = &db().m.paths[&d.path];
        nm.set_text(&d.name);
        nm.set_modulate(p.col.lightened(0.2));
        tx.set_text(&d.text);
        let need = [0, 0, 1, 3][d.ring as usize];
        let steps = g::path_steps(&d.path);
        rq.set_text(&if g::has(&t) {
            "Уже вивчено".into()
        } else if steps < need {
            format!("Потрібно кроків на шляху «{}»: {need}, є {steps}", p.name)
        } else if g().points > 0 {
            "Можна вивчити".into()
        } else {
            "Немає вільних очок".to_string()
        });
    }
    w.close();
}

// ---------- карта ----------
fn paint_map(o: &mut Gd<Control>, sel: Option<usize>) {
    let w = world::w();
    let pt = |x: f32, z: f32| v2((x + 118.0) / 236.0, (z + 118.0) / 236.0) * 640.0;
    let (fh, fb) = (head(), bold());
    let tag = |o: &mut Gd<Control>, p: Vector2, t: &str, c: Color, s: i32| {
        let p = p + v2(-110.0, 0.0);
        o.draw_string_outline_ex(&fh, p, t).alignment(HorizontalAlignment::CENTER).width(220.0).font_size(s).size(7).modulate(rgba(0.08, 0.05, 0.03, 0.9)).done();
        o.draw_string_ex(&fh, p, t).alignment(HorizontalAlignment::CENTER).width(220.0).font_size(s).modulate(c).done();
    };
    let badge = |o: &mut Gd<Control>, p: Vector2, r: f32, t: &str, c: Color| {
        o.draw_circle(p, r, rgba(0.08, 0.05, 0.04, 0.95));
        o.draw_arc_ex(p, r, 0.0, TAU, 24, c).width(2.5).antialiased(true).done();
        o.draw_string_ex(&fb, p + v2(-12.0, 7.0), t).alignment(HorizontalAlignment::CENTER).width(24.0).font_size(21).modulate(c).done();
    };
    let t = &w.def.town;
    tag(o, pt(t.x, t.z), &t.name, TEXT, 24);
    for (id, s) in w.sites.iter().filter(|(id, _)| **id != "drill") {
        let p = pt(s.pos.x, s.pos.z);
        let c = if s.live { rgb(1.0, 0.36, 0.16) } else { rgb(0.55, 0.8, 0.45) };
        badge(o, p, 13.0, if s.live { "×" } else { "+" }, c);
        tag(o, p + v2(0.0, 34.0), &db::battle(id).name, c, 18);
    }
    for (k, d) in w.def.stones.iter().enumerate() {
        let p = pt(d.x, d.z);
        let c = if g().stones.contains(&(k as i32 + w.def.stone_base)) { rgb(0.45, 0.85, 1.0) } else { rgb(0.55, 0.55, 0.55) };
        o.draw_colored_polygon(&PackedVector2Array::from([p + v2(0.0, -12.0), p + v2(8.0, 0.0), p + v2(0.0, 12.0), p + v2(-8.0, 0.0)]), c);
        if sel == Some(k) {
            o.draw_arc_ex(p, 19.0, 0.0, TAU, 32, Color::WHITE).width(3.0).antialiased(true).done();
        }
    }
    for q in w.marks() {
        badge(o, pt(q.x, q.z), 12.0, "!", GOLD);
    }
    let pl = player::p();
    let p = pt(pl.pos().x, pl.pos().z);
    let f = v2(-pl.yaw.sin(), -pl.yaw.cos());
    let s = v2(f.y, -f.x);
    o.draw_colored_polygon(&PackedVector2Array::from([p + f * 17.0, p - f * 9.0 + s * 10.0, p - f * 4.0, p - f * 9.0 - s * 10.0]), Color::WHITE);
}
pub async fn map() {
    if !world::ready() {
        return;
    }
    let mut w = Win::open(0.7);
    let mut v = w.center(1100.0);
    let ch: Chan<Option<usize>> = Chan::new();
    let mut h = hb(20);
    v.add_child(&h);
    let mut m = gap(640.0, 640.0);
    h.add_child(&m);
    let mut im = TextureRect::new_alloc();
    im.set_texture(&world::wm().map());
    im.set_expand_mode(texture_rect::ExpandMode::IGNORE_SIZE);
    m.add_child(&im);
    fill(&im);
    pass(&im);
    let o = gap(0.0, 0.0);
    m.add_child(&o);
    fill(&o);
    let sel: Rc<Cell<Option<usize>>> = Rc::default();
    let (mut oc, sc) = (o.clone(), sel.clone());
    now_on(&o, "draw", move || paint_map(&mut oc, sc.get()));
    let mut s = vb(10);
    min_size(&s, 380.0, 0.0);
    h.add_child(&s);
    let def = world::w().def;
    s.add_child(&title(&def.title, 28, GOLD));
    s.add_child(&wrap("Камені мандрів: доторкнися до каменя в дорозі, і сюди можна буде повертатися за мить.", 380.0, 19, DIM));
    for (k, d) in def.stones.iter().enumerate() {
        let lit = g().stones.contains(&(k as i32 + def.stone_base));
        let c = ch.clone();
        let mut b = button(if lit { &d.name } else { "Невідомий камінь" }, 380.0, move || c.send(Some(k)));
        b.set_disabled(!lit);
        let (sc, mut oc) = (sel.clone(), o.clone());
        now_on(&b, "focus_entered", move || {
            sc.set(Some(k));
            oc.queue_redraw();
        });
        s.add_child(&b);
    }
    let n = (0..def.finds.len()).filter(|i| g::found(&format!("{}{i}", def.pref))).count();
    s.add_child(&label(&format!("Знахідок зібрано: {n} із {}", def.finds.len()), 20, GOLD));
    s.add_child(&space_down());
    let c = ch.clone();
    s.add_child(&button("Закрити", 380.0, move || c.send(None)));
    focus(&s);
    let r = ch.recv().await;
    w.close();
    if let Some(k) = r {
        game::travel(k);
    }
}

// ---------- підсумок бою ----------
/// Повертає `true`, якщо гравець хоче спробувати ще раз.
pub async fn result(win: bool, id: Id, lost: &[(Id, i32)], gold: i32) -> bool {
    let b = db::battle(&id);
    let mut w = Win::open(0.55);
    let mut v = w.center(760.0);
    let ch: Chan<bool> = Chan::new();
    let mut add = |mut l: Gd<Label>| {
        center(&mut l);
        v.add_child(&l);
    };
    if win {
        add(title("Перемога!", 46, GOLD));
        add(label(&format!("Золото +{gold}        Досвід +{}", b.xp), 27, TEXT));
    } else {
        add(title("Стрій розбито", 46, rgb(1.0, 0.45, 0.35)));
        add(wrap("Ярина сурмить відступ. Військо повертається таким, яким було перед боєм. Поразка теж учить: досвід +40. Громада зібрала 100 золота. Можна спробувати ще раз або найняти більше воїнів у Вільшанці.", 700.0, 23, TEXT));
    }
    if win {
        if let Some(l) = &b.loot {
            let mut h = hb(10);
            h.set_alignment(AlignmentMode::CENTER);
            v.add_child(&h);
            let c = db::rarity(l).col;
            h.add_child(&icon(&item(l).icon, 38.0, c));
            h.add_child(&title(&format!("{} ({})", item(l).name, db::stat_text(&item(l).stats)), 24, c));
        }
        let mut hd = label(if lost.is_empty() { "Без втрат" } else { "Втрати" }, 23, DIM);
        center(&mut hd);
        v.add_child(&hd);
        let mut r = hb(12);
        r.set_alignment(AlignmentMode::CENTER);
        v.add_child(&r);
        lost.iter().for_each(|a| r.add_child(&card(&a.0, a.1, 80.0, true)));
    }
    let mut f = hb(16);
    f.set_alignment(AlignmentMode::CENTER);
    v.add_child(&f);
    if !win {
        let c = ch.clone();
        f.add_child(&button("Спробувати ще раз", 240.0, move || c.send(true)));
    }
    let c = ch.clone();
    f.add_child(&button(if win { "Далі" } else { "Відступити" }, 200.0, move || c.send(false)));
    focus(&f);
    let r = ch.recv().await;
    w.close();
    r
}
pub async fn level_up() {
    snd::play("magic", 1.0);
    let t = format!("Новий рівень: {}", g().level);
    say(&t, "Лідерство +12: у загони вміщається більше воїнів. І є очко талантів, обери, чому навчиться Ярина.").await;
    talents().await;
}

// ---------- налаштування й довідка ----------
pub async fn settings() {
    let mut w = Win::open(0.6);
    let mut v = w.center(700.0);
    let ch: Chan<()> = Chan::new();
    v.add_child(&title("Налаштування", 34, GOLD));
    let mut gr = grid(2, 24, 14);
    v.add_child(&gr);
    type Get = fn(&mut g::Cfg) -> &mut f32;
    let sl: [(&str, Get, f32, f32); 3] = [("Музика", |c| &mut c.music, 0.0, 1.0), ("Звуки", |c| &mut c.sfx, 0.0, 1.0), ("Чутливість камери", |c| &mut c.sens, 0.4, 2.0)];
    for (t, f, a, b) in sl {
        gr.add_child(&label(t, 22, TEXT));
        let mut s = HSlider::new_alloc();
        s.set_min(a as f64);
        s.set_max(b as f64);
        s.set_step(0.05);
        s.set_value(*f(&mut cfg_mut()) as f64);
        min_size(&s, 360.0, 32.0);
        let c = s.clone();
        now_on(&s, "value_changed", move || {
            *f(&mut cfg_mut()) = c.get_value() as f32;
            snd::apply();
        });
        let mut c = s.clone();
        now_on(&s, "mouse_entered", move || c.grab_focus());
        gr.add_child(&s);
    }
    let yes = |b: bool| if b { "Так" } else { "Ні" };
    let names = ["Швидка", "Збалансована", "Висока"];
    let read = move |k: usize| match k {
        0 => names[cfg().quality.clamp(0, 2) as usize],
        1 => yes(cfg().full),
        _ => yes(cfg().invert),
    };
    for (k, t) in ["Графіка", "На весь екран", "Інвертувати камеру"].into_iter().enumerate() {
        gr.add_child(&label(t, 22, TEXT));
        let me: Rc<RefCell<Option<Gd<Button>>>> = Rc::default();
        let m = me.clone();
        let b = button(read(k), 360.0, move || {
            {
                let mut c = cfg_mut();
                match k {
                    0 => c.quality = (c.quality + 1) % 3,
                    1 => c.full = !c.full,
                    _ => c.invert = !c.invert,
                }
            }
            if k == 1 {
                game::apply_window();
            }
            if let Some(b) = m.borrow_mut().as_mut() {
                b.set_text(read(k));
            }
        });
        *me.borrow_mut() = Some(b.clone());
        gr.add_child(&b);
    }
    let c = ch.clone();
    v.add_child(&button("Готово", 0.0, move || c.send(())));
    focus(&gr);
    ch.recv().await;
    g::save_cfg();
    w.close();
}
#[derive(Clone, Copy, PartialEq)]
pub enum Pause {
    Back,
    Save,
    Settings,
    Help,
    Menu,
}
pub async fn pause(can_save: bool) -> Pause {
    let mut w = Win::open(0.6);
    let mut v = w.center(420.0);
    let ch: Chan<Pause> = Chan::new();
    let mut t = title("Пауза", 34, GOLD);
    center(&mut t);
    v.add_child(&t);
    for (t, p) in [("Продовжити", Pause::Back), ("Зберегти гру", Pause::Save), ("Налаштування", Pause::Settings), ("Керування", Pause::Help), ("Вийти в меню", Pause::Menu)] {
        if p != Pause::Save || can_save {
            let c = ch.clone();
            v.add_child(&button(t, 0.0, move || c.send(p)));
        }
    }
    focus(&v);
    let r = ch.recv().await;
    w.close();
    r
}
pub async fn help() {
    let mut w = Win::open(0.6);
    let mut v = w.center(900.0);
    let ch: Chan<()> = Chan::new();
    v.add_child(&title("Керування", 34, GOLD));
    let mut gr = grid(3, 34, 7);
    v.add_child(&gr);
    for (i, q) in [
        ["Дія", "Steam Deck / геймпад", "Клавіатура й миша"],
        ["Рух, камера", "Лівий і правий стіки", "WASD, миша"],
        ["Швидше", "RT", "Shift"],
        ["Сісти на коня, спішитися", "Y", "F"],
        ["Взаємодія", "A", "E"],
        ["Військо", "X", "Tab"],
        ["Карта, таланти, спорядження", "Select, хрестовина вгору, вниз", "M, K, U"],
        ["Меню", "Start", "Esc"],
        ["Бій: вибір гекса", "Лівий стік або хрестовина", "Миша"],
        ["Бій: хід, атака", "A", "Ліва кнопка"],
        ["Бій: уміння загону", "RB", "V"],
        ["Бій: книга заклять", "X", "C"],
        ["Бій: чекати, захист", "Y, LB", "Пробіл, F"],
        ["Бій: огляд загону", "Select", "T"],
        ["Бій: з якого боку бити", "LT", "R або положення миші"],
        ["Бій: камера", "Правий стік", "WASD, Q, E, коліщатко"],
    ]
    .iter()
    .enumerate()
    {
        for (k, t) in q.iter().enumerate() {
            gr.add_child(&label(t, 21, if i == 0 { GOLD } else if k == 0 { TEXT } else { DIM }));
        }
    }
    let c = ch.clone();
    v.add_child(&button("Готово", 0.0, move || c.send(())));
    focus(&v);
    ch.recv().await;
    w.close();
}
/// Верхнє відкрите вікно (для перевірок).
pub fn top() -> Option<Gd<Node>> {
    STACK.with(|s| s.borrow().last().map(|w| w.clone().upcast()))
}
