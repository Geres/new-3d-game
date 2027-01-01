//! Вікна: діалоги, вербування, військо, порівняння армій, підсумки, налаштування.
use crate::db::{self, Id, db, item, unit};
use crate::g::{self, RES, SLOTS, Squad, cfg, cfg_mut, changed, g, gm, toast};
use crate::rt::Chan;
use crate::ui::*;
use crate::util::*;
use crate::views::{HeroView, HireCard, UnitView};
use crate::{game, player, snd, tree, views, world};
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
    static LORE: Cell<bool> = const { Cell::new(false) };
    static STACK: RefCell<Vec<Gd<ColorRect>>> = const { RefCell::new(Vec::new()) };
    /// Дія на X / Tab у відкритому вікні.
    static ALT: RefCell<Option<Rc<dyn Fn()>>> = const { RefCell::new(None) };
    /// Решта кнопок вікна: дія керування та що вона робить.
    static KEYS: RefCell<Vec<(&'static str, Rc<dyn Fn()>)>> = const { RefCell::new(Vec::new()) };
}
pub fn busy() -> bool {
    STACK.with(|s| !s.borrow().is_empty())
}
pub fn drop_all() {
    LORE.set(false);
    STACK.with(|s| s.borrow_mut().drain(..).for_each(|w| kill(Some(w))));
    ALT.with(|a| *a.borrow_mut() = None);
    KEYS.with(|a| a.borrow_mut().clear());
}

type Keys = Vec<(&'static str, Rc<dyn Fn()>)>;
pub(crate) struct Win {
    pub root: Gd<ColorRect>,
    /// Кнопки вікна, що лишилося під цим: вернуться, коли це закриється.
    under: (Option<Rc<dyn Fn()>>, Keys),
}
impl Win {
    pub(crate) fn open(dim: f32) -> Win {
        let mut r = ColorRect::new_alloc();
        r.set_color(rgba(0.02, 0.015, 0.02, dim));
        game::ui_root().add_child(&r);
        fill(&r);
        STACK.with(|s| s.borrow_mut().push(r.clone()));
        Input::singleton().set_mouse_mode(input::MouseMode::VISIBLE);
        let q = r.clone();
        crate::rt::spawn(snug(q));
        let under = (ALT.with(|a| a.borrow_mut().take()), KEYS.with(|a| std::mem::take(&mut *a.borrow_mut())));
        Win { root: r, under }
    }
    pub(crate) fn center(&mut self, w: f32) -> Gd<VBoxContainer> {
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
    pub(crate) fn key(&self, k: &'static str, f: impl Fn() + 'static) {
        KEYS.with(|a| a.borrow_mut().push((k, Rc::new(f))));
    }
    pub(crate) fn close(self) {
        STACK.with(|s| s.borrow_mut().retain(|x| *x != self.root));
        ALT.with(|a| *a.borrow_mut() = self.under.0);
        KEYS.with(|a| *a.borrow_mut() = self.under.1);
        kill(Some(self.root));
    }
}

/// Стежить, щоб вікно вміщалося на екрані: завелике стискається цілим, нічого не обрізаючи.
async fn snug(r: Gd<ColorRect>) {
    while r.is_instance_valid() && !r.is_queued_for_deletion() {
        let room = r.get_size();
        for mut c in r.get_children().iter_shared().filter_map(|c| c.try_cast::<Control>().ok()) {
            let ask = c.get_combined_minimum_size();
            if ask.x < 2.0 || ask.y < 2.0 || room.x < 2.0 {
                continue;
            }
            let k = ((room.x - 6.0) / ask.x).min((room.y - 6.0) / ask.y).min(1.0);
            if (c.get_scale().x - k).abs() < 0.002 {
                continue;
            }
            // росте й стискається довкола того місця, до якого прикріплене
            let at = v2((c.get_anchor(Side::LEFT) + c.get_anchor(Side::RIGHT)) * 0.5, (c.get_anchor(Side::TOP) + c.get_anchor(Side::BOTTOM)) * 0.5);
            if c.get_anchor(Side::LEFT) == 0.0 && c.get_anchor(Side::RIGHT) == 1.0 {
                c.set_h_grow_direction(GrowDirection::BOTH);
                c.set_v_grow_direction(GrowDirection::BOTH);
            }
            let size = c.get_size().coord_max(ask);
            c.set_pivot_offset(v2(size.x * at.x, size.y * at.y));
            c.set_scale(v2(k, k));
        }
        crate::rt::next_frame().await;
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
    let key = KEYS.with(|k| k.borrow().iter().find(|q| e.is_action_pressed(q.0)).map(|q| q.1.clone()));
    if let Some(f) = key {
        f();
        return true;
    }
    if e.is_action_pressed("ui_cancel") {
        // B/Esc натискає останню кнопку вікна («закрити»), крім вибору шляху
        let mut l = vec![];
        buttons(&top.upcast(), &mut l);
        let text = |b: &Gd<Button>| b.get_text().to_string();
        if let Some(b) = l.last_mut().filter(|b| ["Готово", "Ще подумаю", "Закрити", "Далі", "Відступити", "Вийти", "Бувай", "Назад", "Мандрувати далі", "Відійти", "Лишитися тут", "Ще побуду тут"].contains(&text(b).as_str())) {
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
    talk_pics(who, text, opts, &[]).await
}
/// Те саме, але біля відповідей стоять картинки з assets/skills.
pub(crate) async fn talk_pics(who: &str, text: &str, opts: &[&str], pics: &[String]) -> usize {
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
        let mut b = button(o, 0.0, move || c.send(i));
        if let Some(p) = pics.get(i) {
            b.set_button_icon(&res::<Texture2D>(&format!("res://assets/skills/{p}.png")));
            b.add_theme_constant_override("icon_max_width", 34);
            b.add_theme_constant_override("h_separation", 12);
        }
        row.add_child(&b);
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

/// Слова на темному тлі: повороти історії й титри.
pub async fn dark(text: &str) {
    let mut w = Win::open(0.96);
    w.root.set_modulate(rgba(1.0, 1.0, 1.0, 0.0));
    slide(&w.root, "modulate:a", 1.0, 0.5);
    let ch: Chan<()> = Chan::new();
    let mut cc = CenterContainer::new_alloc();
    w.root.add_child(&cc);
    fill(&cc);
    let mut v = vb(34);
    cc.add_child(&v);
    let mut t = wrap(text, 820.0, 34, GOLD);
    t.add_theme_font_override("font", &head());
    center(&mut t);
    v.add_child(&t);
    let c = ch.clone();
    let b = button("Далі", 0.0, move || c.send(()));
    shrink(&b, true);
    v.add_child(&b);
    focus(&v);
    ch.recv().await;
    w.close();
}
/// Вступні ролики один за одним. Кожен можна пропустити, а можна й усі разом.
pub async fn reels() {
    let l = (1..=3).map(|i| format!("res://assets/film/intro{i}.ogv")).filter(|p| ResourceLoader::singleton().exists(p)).collect::<Vec<_>>();
    if l.is_empty() {
        return;
    }
    let mut w = Win::open(1.0);
    snd::music("");
    for p in l {
        let mut v = VideoStreamPlayer::new_alloc();
        v.set_stream(&res::<VideoStream>(&p));
        v.set_expand(true);
        v.set_volume_db(godot::global::linear_to_db(cfg().voice.max(cfg().sfx).max(0.0001) as f64) as f32);
        // картинка 16:9 посередині, решта екрана чорна
        let mut a = AspectRatioContainer::new_alloc();
        a.set_ratio(16.0 / 9.0);
        w.root.add_child(&a);
        fill(&a);
        a.add_child(&v);
        let ch: Chan<bool> = Chan::new();
        let mut low = hb(14);
        w.root.add_child(&low);
        for (t, all) in [("Далі", false), ("Пропустити вступ", true)] {
            let c = ch.clone();
            low.add_child(&button(t, 0.0, move || c.send(all)));
        }
        dock(&low, LayoutPreset::BOTTOM_RIGHT, 22);
        low.set_h_grow_direction(GrowDirection::BEGIN);
        low.set_v_grow_direction(GrowDirection::BEGIN);
        low.set_modulate(rgba(1.0, 1.0, 1.0, 0.45));
        focus(&low);
        let c = ch.clone();
        on(&v, "finished", move || c.send(false));
        v.play();
        let all = ch.recv().await;
        v.stop();
        a.queue_free();
        low.queue_free();
        if all {
            break;
        }
    }
    w.close();
}
/// «Новий загін!»: модель, показники й історія того, хто тепер піде за тобою.
pub async fn new_unit(id: Id) {
    let mut w = Win::open(0.7);
    let mut v = w.center(700.0);
    let ch: Chan<()> = Chan::new();
    let mut t = title("Новий загін!", 38, GOLD);
    center(&mut t);
    v.add_child(&t);
    let mut h = hb(18);
    v.add_child(&h);
    let mut c = HireCard::new(GOLD);
    c.show((id, 0, 0), "тепер можна найняти", None);
    h.add_child(&c.node);
    let mut q = vb(12);
    h.add_child(&q);
    let (lore, tip) = db::about(&id).unwrap_or(("", ""));
    for (t, s, k) in [(lore, 21, TEXT), (unit(&id).trait_text.as_str(), 19, rgb(0.75, 0.9, 1.0)), (tip, 19, DIM)] {
        if !t.is_empty() {
            q.add_child(&wrap(t, 330.0, s, k));
        }
    }
    q.add_child(&wrap("Наймають у таборах і осередках земель, які ти вже {пройшла~пройшов}.", 330.0, 17, DIM));
    let c = ch.clone();
    v.add_child(&button("Далі", 0.0, move || c.send(())));
    focus(&v);
    ch.recv().await;
    w.close();
}

// ---------- спільні частини ----------
fn have(id: &str) -> i32 {
    g().army.iter().filter(|a| a.0 == *id).map(|a| a.1).sum()
}
/// Кнопка-рядок із власним умістом.
pub(crate) fn row_button(w: f32, h: f32, margin: i32) -> (Gd<Button>, Gd<HBoxContainer>) {
    let r = still_button(w, h, margin);
    lively(&r.0);
    r
}
/// Те саме, але миша лише проходить повз: обирає тільки натиск.
fn still_button(w: f32, h: f32, margin: i32) -> (Gd<Button>, Gd<HBoxContainer>) {
    let mut b = Button::new_alloc();
    min_size(&b, w, h);
    let q = hb(10);
    b.add_child(&q);
    dock(&q, LayoutPreset::FULL_RECT, margin);
    pass(&q);
    (b, q)
}
pub(crate) fn spacer() -> Gd<Control> {
    let c = gap(0.0, 0.0);
    expand(&c);
    c
}
pub(crate) fn space_down() -> Gd<Control> {
    let mut c = gap(0.0, 0.0);
    c.set_v_size_flags(SizeFlags::EXPAND_FILL);
    c
}
pub(crate) fn right(t: &str, s: i32, c: Color) -> Gd<Label> {
    let mut l = strong(t, s, c);
    expand(&l);
    l.set_horizontal_alignment(HorizontalAlignment::RIGHT);
    l
}
pub(crate) fn heading(v: &mut Gd<VBoxContainer>, t: &str) -> Gd<HBoxContainer> {
    let mut h = hb(14);
    v.add_child(&h);
    let l = title(t, 34, GOLD);
    expand(&l);
    h.add_child(&l);
    h
}
/// Комірка загону: портрет із кількістю; порожня комірка неактивна.
fn slot(a: Option<Squad>, marked: bool, size: f32) -> Gd<Button> {
    let mut b = Button::new_alloc();
    min_size(&b, size, size);
    let Some(q) = a else {
        b.set_disabled(true);
        return b;
    };
    lively(&b);
    if marked {
        picked(&mut b, true, 4.0);
    }
    let mut c = card_r(&q.0, q.1, q.rank(), size - 22.0, false);
    b.add_child(&c);
    c.set_anchors_and_offsets_preset(LayoutPreset::CENTER);
    c.set_h_grow_direction(GrowDirection::BOTH);
    c.set_v_grow_direction(GrowDirection::BOTH);
    b
}
pub(crate) fn scroll(host: &mut Gd<impl Inherits<Node> + GodotClass>, w: f32, h: f32) -> Gd<ScrollContainer> {
    let mut s = ScrollContainer::new_alloc();
    min_size(&s, w, h);
    s.set_horizontal_scroll_mode(ScrollMode::DISABLED);
    s.set_follow_focus(true);
    host.clone().upcast::<Node>().add_child(&s);
    s
}
pub(crate) fn list_box(host: &mut Gd<VBoxContainer>, h: f32) -> Gd<VBoxContainer> {
    let mut s = scroll(host, 446.0, h);
    let v = vb(5);
    expand(&v);
    s.add_child(&v);
    v
}
pub(crate) fn send<T: Copy + 'static>(b: &Gd<Button>, sig: &str, ch: &Chan<T>, v: T) {
    let c = ch.clone();
    on(b, sig, move || c.send(v));
}

// ---------- вербування ----------
#[derive(Clone, Copy)]
enum Hire {
    /// Загін, якого наймають.
    Look(Id),
    /// Свій загін для порівняння.
    Mine(usize),
    /// Свій загін у резерв, щоб звільнити місце.
    Send(usize),
    Take(Option<Id>, i32),
    Done,
}
/// Вікно найму: ліворуч своє військо, праворуч новобранці, посередині дві картки поруч.
pub async fn recruit(who: &str, ids: &'static [Id]) {
    let mut l = crate::far::mine(ids);
    // історія ще не всіх привела під твій стяг
    l.retain(|i| crate::tale::hired(i));
    if l.is_empty() {
        say(who, "Поки що нікого. Люди прийдуть, коли побачать, що ти {зробила~зробив}.").await;
        return;
    }
    l.sort_by_key(|i| (unit(i).tier, unit(i).cost));
    let ids: &'static [Id] = Box::leak(l.into_boxed_slice());
    crate::teach::first("hire").await;
    crate::teach::first("lead").await;
    let mut w = Win::open(0.55);
    let mut v = w.center(1236.0);
    v.add_theme_constant_override("separation", 10);
    let ch: Chan<Hire> = Chan::new();
    let mut top = hb(10);
    v.add_child(&top);
    top.add_child(&title(who, 32, GOLD));
    let mut info = right("", 21, GOLD);
    top.add_child(&info);
    let mut h = hb(12);
    v.add_child(&h);
    // своє військо
    let mut mine = vb(6);
    h.add_child(&mine);
    mine.add_child(&strong("Військо", 20, GOLD));
    let mut slots = grid(2, 5, 5);
    mine.add_child(&slots);
    let mut res = label("", 17, DIM);
    mine.add_child(&res);
    // дві картки
    let mut old = HireCard::new(EDGE);
    let mut new = HireCard::new(GOLD);
    for (t, c) in [("Твій загін", &old), ("Новобранці", &new)] {
        let mut q = vb(6);
        h.add_child(&q);
        q.add_child(&strong(t, 20, GOLD));
        q.add_child(&c.node);
    }
    // кого наймають
    let mut shop = vb(6);
    h.add_child(&shop);
    shop.add_child(&strong("Наймають", 20, GOLD));
    let mut goods = grid(4, 5, 5);
    let ahead = crate::tale::next_unit();
    scroll(&mut shop, 322.0, if ahead.is_some() { 424.0 } else { 530.0 }).add_child(&goods);
    // кого ще немає і що для нього зробити
    if let Some((id, how)) = ahead {
        shop.add_child(&strong("Наступний загін", 18, GOLD));
        let mut q = hb(8);
        min_size(&q, 322.0, 74.0);
        shop.add_child(&q);
        let mut p = pic(&id, 66.0);
        p.set_modulate(rgba(0.34, 0.33, 0.38, 1.0));
        q.add_child(&p);
        let mut t = vb(0);
        q.add_child(&t);
        t.add_child(&strong(&unit(&id).name, 18, tier_col(unit(&id).tier)));
        t.add_child(&wrap(&how, 244.0, 15, DIM));
    }
    // клацання мишею по іншому загону лише обирає його, по обраному наймає
    let fresh: Rc<Cell<bool>> = Rc::default();
    let mut upd = vec![];
    for id in ids {
        let mut b = Button::new_alloc();
        min_size(&b, 75.0, 98.0);
        let mut q = vb(0);
        b.add_child(&q);
        dock(&q, LayoutPreset::FULL_RECT, 4);
        pass(&q);
        let mut p = pic(id, 62.0);
        shrink(&p, true);
        q.add_child(&p);
        let mut n = strong("", 17, Color::WHITE);
        outline(&mut n, 6);
        p.add_child(&n);
        n.set_anchors_and_offsets_preset(LayoutPreset::BOTTOM_RIGHT);
        n.set_h_grow_direction(GrowDirection::BEGIN);
        n.set_v_grow_direction(GrowDirection::BEGIN);
        let mut c = label("", 16, GOLD);
        center(&mut c);
        q.add_child(&c);
        let (cc, f, i) = (ch.clone(), fresh.clone(), *id);
        now_on(&b, "focus_entered", move || {
            f.set(Input::singleton().is_mouse_button_pressed(godot::global::MouseButton::LEFT));
            snd::play("move", 0.25);
            cc.send(Hire::Look(i));
        });
        let (cc, f) = (ch.clone(), fresh.clone());
        on(&b, "pressed", move || {
            if !f.replace(false) {
                cc.send(Hire::Take(Some(i), 1));
            }
        });
        goods.add_child(&b);
        upd.push((*id, b, p, n, c));
    }
    let mut f = hb(12);
    v.add_child(&f);
    let mut price = wrap("", 320.0, 19, TEXT);
    f.add_child(&price);
    f.add_child(&spacer());
    let mut take: Vec<(Gd<Button>, i32)> = vec![];
    for (k, t, n, wd) in [("ui_accept", "Найняти 1", 1, 140.0), ("b_wait", "Найняти 5", 5, 150.0), ("army", "Повний загін", 99, 170.0)] {
        f.add_child(&hint(k, "", 19).0);
        let c = ch.clone();
        let mut b = button(t, wd, move || c.send(Hire::Take(None, n)));
        b.set_focus_mode(FocusMode::NONE);
        f.add_child(&b);
        take.push((b, n));
    }
    let c = ch.clone();
    let mut done = button("Готово", 130.0, move || c.send(Hire::Done));
    done.set_focus_mode(FocusMode::NONE);
    f.add_child(&done);
    let c = ch.clone();
    w.alt(move || c.send(Hire::Take(None, 99)));
    let c = ch.clone();
    w.key("b_wait", move || c.send(Hire::Take(None, 5)));
    lore_key(&w);
    let mut sel = ids[0];
    let mut mate: Option<usize> = None;
    let mut rebuild = true;
    loop {
        if std::mem::take(&mut rebuild) {
            clear_kids(&slots);
            let l = g().army.clone();
            for i in 0..SLOTS {
                let mut b = slot(l.get(i).copied(), false, 72.0);
                if i < l.len() {
                    send(&b, "focus_entered", &ch, Hire::Mine(i));
                    send(&b, "pressed", &ch, Hire::Send(i));
                } else {
                    b.set_focus_mode(FocusMode::NONE);
                }
                slots.add_child(&b);
            }
            upd.iter_mut().find(|q| q.0 == sel).unwrap().1.grab_focus();
            res.set_text(&format!("Резерв {}/{RES}", g().reserve.len()));
        }
        // свій загін для порівняння: обраний, інакше такий самий вид, інакше перший
        let army = g().army.clone();
        let own = mate.filter(|i| *i < army.len()).or_else(|| army.iter().position(|a| a.0 == sel)).or(if army.is_empty() { None } else { Some(0) });
        info.set_text(&format!("Золото {}     Лідерство: зайнято {} із {}     Загонів {}/{SLOTS}", g().gold, g::used(), g::stat("lead"), army.len()));
        for (id, b, p, n, c) in &mut upd {
            let ok = g::can_hire(id) > 0;
            n.set_text(&g().stock.get(id).copied().unwrap_or(0).to_string());
            c.set_text(&format!("{} зол.", g::cost(id)));
            p.set_modulate(if ok { Color::WHITE } else { rgba(0.55, 0.5, 0.5, 0.8) });
            c.set_modulate(if ok { Color::WHITE } else { rgb(1.0, 0.45, 0.4) });
            picked(b, *id == sel, 4.0);
        }
        let stock = g().stock.get(&sel).copied().unwrap_or(0);
        let with = own.map(|i| (army[i].0, army[i].2, army[i].3));
        new.show((sel, 0, 0), &format!("у тебе {}", have(&sel)), with);
        // «Докладно» розповідає про того, на кому стоїть вибір
        let ask = match mate {
            Some(i) if i < army.len() => views::Shown { id: army[i].0, n: army[i].1, xp: army[i].2, way: army[i].3, foe: false },
            _ => views::Shown { id: sel, n: have(&sel), xp: 0, way: 0, foe: false },
        };
        views::ASKED.set(Some(ask));
        match with {
            Some(q) => old.show(q, &format!("воїнів {} із {}", army[own.unwrap()].1, g::cap(&q.0)), None),
            None => old.empty("У тебе ще немає жодного загону. Найми перший."),
        }
        let can = g::can_hire(&sel);
        price.set_text(&if g::cap(&sel) < 1 {
            format!("Замало лідерства: треба {}, вільно {}", g::need(&sel), (g::stat("lead") - g::used()).max(0))
        } else if stock < 1 {
            "Тут їх більше немає. Нові прийдуть згодом".into()
        } else if g().gold < g::cost(&sel) {
            format!("Бракує золота: один коштує {}", g::cost(&sel))
        } else if can < 1 {
            "Немає місця ні у війську, ні в резерві".into()
        } else {
            let n = full(&sel);
            format!("Один: {} зол.    Повний загін, ще {n}: {} зол.", g::cost(&sel), g::cost(&sel) * n)
        });
        for (b, n) in &mut take {
            b.set_disabled(can < if *n == 99 { 1 } else { *n });
        }
        match ch.recv().await {
            Hire::Look(id) => {
                sel = id;
                mate = mate.filter(|_| !army.iter().any(|a| a.0 == id));
            }
            Hire::Mine(i) => mate = Some(i),
            Hire::Send(i) => {
                let ok = army.len() > 1 && g::to_reserve(i as i32);
                snd::play(if ok { "cloth" } else { "error" }, 0.6);
                if ok {
                    toast("Загін пішов у резерв");
                    mate = None;
                    rebuild = true;
                }
            }
            Hire::Take(id, n) => {
                sel = id.unwrap_or(sel);
                let can = g::can_hire(&sel);
                let n = if n == 99 { full(&sel) } else { n };
                if n < 1 || can < n {
                    snd::play("error", 0.5);
                    continue;
                }
                hire(sel, n);
                mate = None;
                rebuild = true;
            }
            Hire::Done => break,
        }
    }
    w.close();
}
/// Скільки бракує загонові до повного; коли він повний, решту можна брати в резерв.
fn full(id: &str) -> i32 {
    let (can, room) = (g::can_hire(id), g::room(id, g::List::Army));
    if room > 0 { can.min(room) } else { can.min(db::most(id)) }
}
/// Наймає воїнів і рухає перше завдання.
pub fn hire(id: Id, n: i32) {
    g::hire(id, n);
    snd::play("coins", 0.7);
    if g().stage == 1 {
        let done = ["farm", "bridge", "fort"].iter().all(|w| g::won(w));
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
    Way,
}
pub async fn army() {
    crate::teach::first("army").await;
    let mut w = Win::open(0.45);
    let mut v = w.center(1200.0);
    let ch: Chan<Army> = Chan::new();
    let mut top = heading(&mut v, &format!("{}, рівень {}", g::hero_name(), g().level));
    let pts = g::free_points();
    let tal = if pts > 0 { format!("Вміння ({pts})") } else { "Вміння".into() };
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
        let me = db::unit("hero");
        c.add_child(&label(&format!("У бою окрема одиниця: здоров'я {}, шкода {}-{}", me.hp, me.dmg[0], me.dmg[1]), 20, rgb(0.75, 0.9, 1.0)));
        c.add_child(&label(&format!("Лідерство: зайнято {} із {}", g::used(), st("lead")), 21, GOLD));
        c.add_child(&xp_bar(400.0));
        c.add_child(&label(&format!("Золото {}", s.gold), 20, DIM));
        let sp: Vec<String> = db().m.spells.iter().filter(|(k, _)| s.spells.contains_key(*k)).map(|(k, d)| format!("{} {}", d.name, "I".repeat(s.spells[k] as usize))).collect();
        c.add_child(&wrap(&sp.join(", "), 440.0, 18, DIM));
        c.add_child(&label(&format!("Трави {} (+{} мани в наступному бою)    Рунні кристали {}", s.herbs, (s.herbs * 3).min(12), s.gems), 19, DIM));
    }
    let mut body = vb(8);
    left.add_child(&body);
    let mut view = UnitView::new(500.0, 480.0);
    h.add_child(&view.node);
    let mut f = hb(24);
    v.add_child(&f);
    f.add_child(&hint("ui_accept", "Взяти й поміняти місцями", 19).0);
    f.add_child(&hint("army", "У резерв або назад", 19).0);
    f.add_child(&hint("b_wait", "Обрати рису або гілку", 19).0);
    f.add_child(&spacer());
    let c = ch.clone();
    f.add_child(&button("Закрити", 160.0, move || c.send(Army::Go(0))));
    let c = ch.clone();
    w.alt(move || c.send(Army::Alt));
    let c = ch.clone();
    w.key("b_wait", move || c.send(Army::Way));
    lore_key(&w);
    let mut hold: Option<i32> = None;
    let mut at = (0usize, -1i32);
    let mut rebuild = true;
    let next = loop {
        if std::mem::take(&mut rebuild) {
            clear_kids(&body);
            let lists = [g().army.clone(), g().reserve.clone()];
            let kin = crate::views::kin_row();
            let mut focus_to: Option<Gd<Button>> = None;
            for k in 0..2 {
                let l = &lists[k];
                body.add_child(&strong(&if k == 0 { format!("Військо: {} із {SLOTS} загонів, порядок як у бою", l.len()) } else { format!("Резерв: {} із {RES}", l.len()) }, 21, GOLD));
                let mut row = if k == 0 {
                    let r = grid(5, 6, 6);
                    body.add_child(&r);
                    r
                } else {
                    // резерв на 40 загонів прокручується за виділенням
                    let r = grid(8, 5, 5);
                    scroll(&mut body, 0.0, if kin.is_some() { 110.0 } else { 144.0 }).add_child(&r);
                    r
                };
                let first = 0;
                for i in first..if k == 0 { SLOTS } else { RES } as i32 {
                    let a = if i < 0 { Some(Squad("hero".into(), 1, 0, 0)) } else { l.get(i as usize).copied() };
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
                if k == 0
                    && let Some(r) = &kin
                {
                    body.add_child(r);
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
                    view.show_as(a.0, a.1, a.2, a.3, false);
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
            Army::Way => {
                let q = if at.0 == 0 { g().army.get(at.1.max(0) as usize).copied().filter(|_| at.1 >= 0) } else { g().reserve.get(at.1.max(0) as usize).copied() };
                if q.is_some_and(|q| q.ripe()) {
                    break 4;
                }
                snd::play("error", 0.5);
                toast(if q.is_some_and(|q| db::branch(q.3) > 0) { "Цей загін уже обрав свій шлях" } else { "Гілку обирає лише гвардія: три зірки" });
            }
            Army::Go(n) => break n,
        }
    };
    w.close();
    match next {
        1 => skills().await,
        2 => map().await,
        3 => gear().await,
        4 => {
            let l = if at.0 == 0 { g::List::Army } else { g::List::Reserve };
            while choose_trait(l, at.1 as usize).await {}
            choose_way(l, at.1 as usize).await;
            Box::pin(army()).await;
        }
        _ => {}
    }
}
/// Гвардія обирає одну з двох гілок. `false` — відкладено.
async fn choose_way(l: g::List, i: usize) -> bool {
    let q = if l == g::List::Army { g().army.get(i).copied() } else { g().reserve.get(i).copied() };
    let Some(q) = q else { return false };
    let u = unit(&q.0);
    let o: Vec<String> = u.ways.iter().map(|w| format!("{}: {}", w.name, w.tell())).chain(["Вирішу пізніше".into()]).collect();
    let o: Vec<&str> = o.iter().map(|s| s.as_str()).collect();
    let k = talk(&format!("{}: гвардія", u.name), "Ці воїни пройшли з тобою все. Тепер вони просять сказати, ким їм стати. Обрати можна лише раз.", &o).await;
    if k >= u.ways.len() {
        return false;
    }
    g::set_way(l, i, k as i32 + 1);
    snd::play("magic", 0.9);
    toast(format!("{} стали: {}", u.name, u.ways[k].name));
    true
}
/// Загін обирає рису за нове звання. `false` — відкладено.
async fn choose_trait(l: g::List, i: usize) -> bool {
    let q = if l == g::List::Army { g().army.get(i).copied() } else { g().reserve.get(i).copied() };
    let Some((q, tier)) = q.and_then(|q| q.eager().map(|t| (q, t))) else { return false };
    crate::teach::first("traits").await;
    let of = q.offers(tier);
    let d = &db().gr.traits;
    let o: Vec<String> = of.iter().map(|k| format!("{}: {}", d[k].name, d[k].text)).chain(["Вирішу пізніше".into()]).collect();
    let o: Vec<&str> = o.iter().map(|s| s.as_str()).collect();
    let k = talk(&format!("{}: {}", q.unit().name, db::RANKS[tier as usize].0.to_lowercase()), "Загін набрався досвіду. Чому їх навчити? Рису не можна змінити.", &o).await;
    if k >= of.len() {
        return false;
    }
    g::set_trait(l, i, tier, of[k]);
    snd::play("magic", 0.8);
    toast(format!("{}: {}", q.unit().name, d[&of[k]].name));
    true
}
/// Після бою: риси за нові звання та гілки гвардії.
pub async fn ways() {
    let mut i = 0;
    while i < g().army.len() {
        while g().army[i].eager().is_some() && choose_trait(g::List::Army, i).await {}
        let ripe = g().army[i].ripe();
        if ripe {
            choose_way(g::List::Army, i).await;
        }
        i += 1;
    }
}

/// Огляд одного загону просто в бою.
pub async fn inspect(id: Id, n: i32, foe: bool) {
    views::ASKED.set(Some(views::Shown { id, n, xp: 0, way: 0, foe }));
    lore().await;
}
/// «Докладно»: повна картка загону поверх будь-якого вікна. Після закриття все під нею працює, як і працювало.
pub async fn lore() {
    let Some(now) = views::ASKED.get() else { return };
    if LORE.replace(true) {
        return;
    }
    let keys = KEYS.with(|k| std::mem::take(&mut *k.borrow_mut()));
    let alt = ALT.with(|a| a.borrow_mut().take());
    let was = game::ui_root().get_viewport().and_then(|v| v.gui_get_focus_owner());
    let mut w = Win::open(0.55);
    let mut v = w.center(1130.0);
    let ch: Chan<()> = Chan::new();
    let mut h = hb(18);
    v.add_child(&h);
    let mut card = UnitView::new(470.0, 570.0);
    h.add_child(&card.node);
    card.show_as(now.id, now.n, now.xp, now.way, now.foe);
    card.bare();
    h.add_child(&views::lore_page(now, 596.0, 570.0));
    let c = ch.clone();
    let mut b = button("Закрити", 170.0, move || c.send(()));
    b.set_h_size_flags(SizeFlags::SHRINK_END);
    v.add_child(&b);
    b.grab_focus();
    let c = ch.clone();
    w.key("b_info", move || c.send(()));
    ch.recv().await;
    w.close();
    KEYS.with(|k| *k.borrow_mut() = keys);
    ALT.with(|a| *a.borrow_mut() = alt);
    if let Some(mut f) = was.filter(|f| f.is_instance_valid() && f.is_inside_tree()) {
        f.grab_focus();
    }
    LORE.set(false);
}
fn lore_key(w: &Win) {
    w.key("b_info", || {
        crate::rt::spawn(lore());
    });
}

// ---------- перед боєм ----------
#[derive(Clone, Copy)]
enum Cmp {
    Look(Id, i32, i32, i32, bool),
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
    if let Some(q) = &b.goal {
        let mut t = strong(&g::call(&q.text), 22, rgb(1.0, 0.8, 0.45));
        center(&mut t);
        v.add_child(&t);
    }
    let sky = if b.drill { "" } else { crate::battle::goal::sky_text(crate::battle::goal::weather(crate::world::w().land)) };
    if !sky.is_empty() {
        let mut t = label(sky, 18, rgb(0.6, 0.8, 1.0));
        center(&mut t);
        v.add_child(&t);
    }
    let sum = |l: &[(Id, i32)]| l.iter().map(|e| db::power(&e.0, e.1)).sum::<f32>();
    let theirs = b.might(g().diff);
    let mine = if b.drill { db::power("hero", 1) + sum(&b.army) } else { g::power() };
    let mut h = hb(14);
    h.set_alignment(AlignmentMode::CENTER);
    v.add_child(&h);
    let mut view = UnitView::new(560.0, 430.0);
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
        let s = slot(Some(Squad(e.0, e.1, 0, 0)), false, 82.0);
        send(&s, "focus_entered", &ch, Cmp::Look(e.0, e.1, 0, 0, true));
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
    lore_key(&w);
    let mut hold: Option<usize> = None;
    let mut to: Option<usize> = None;
    let mut rebuild = true;
    let r = loop {
        if std::mem::take(&mut rebuild) {
            clear_kids(&cols[0]);
            let l = if b.drill { g::squads(&b.army) } else { g().army.clone() };
            let s = slot(Some(Squad("hero".into(), 1, 0, 0)), false, 82.0);
            send(&s, "focus_entered", &ch, Cmp::Look("hero".into(), 1, 0, 0, false));
            cols[0].add_child(&s);
            for (k, a) in l.iter().enumerate() {
                let mut s = slot(Some(*a), hold == Some(k), 82.0);
                send(&s, "focus_entered", &ch, Cmp::Look(a.0, a.1, a.2, a.3, false));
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
            Cmp::Look(i, n, x, y, foe) => view.show_as(i, n, x, y, foe),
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
fn stats_or(id: &str, lv: i32, none: &str) -> String {
    let l = g::item_stats(id, lv);
    if l.is_empty() { none.into() } else { db::stat_text(l.iter().map(|q| (&q.0, &q.1))) }
}
/// Рядок речі для крамниці.
fn item_row(id: &str, note: &str) -> Gd<Button> {
    let it = item(id);
    let c = db().i.rarity[it.rar].col;
    let (b, mut h) = row_button(430.0, 52.0, 7);
    h.add_child(&item_pic(id, 40.0));
    let n = title(&it.name, 21, c);
    expand(&n);
    h.add_child(&n);
    h.add_child(&label(note, 18, DIM));
    b
}
/// Річ приймає руну: вибір з трьох.
async fn choose_rune(id: Id) {
    crate::teach::first("runes").await;
    let of = g::rune_offers(&id, g::item_level(&id));
    let d = &db().gr.runes;
    let o: Vec<String> = of.iter().map(|k| format!("{}: {}", d[k].name, d[k].text)).collect();
    let o: Vec<&str> = o.iter().map(|s| s.as_str()).collect();
    let pics: Vec<String> = of.iter().map(|k| format!("ru_{k}")).collect();
    let k = talk_pics(&format!("{}: місце для руни", item(&id).name), "Метал ще гарячий. Яку руну вибити? Вона діє, поки річ на тобі.", &o, &pics).await;
    if let Some(r) = of.get(k) {
        g::set_rune(id, *r);
        snd::play("magic", 0.8);
    }
}
/// Рядок руни: камінь зі знаком і що вона дає.
fn rune_line(k: &str, w: f32, size: i32) -> Gd<HBoxContainer> {
    let q = &db().gr.runes[k];
    let mut h = hb(6);
    h.add_child(&painted(&format!("ru_{k}"), &q.icon, 30.0, GOLD));
    h.add_child(&wrap(&format!("{}: {}", q.name, q.text), w - 36.0, size, rgb(0.65, 0.9, 1.0)));
    h
}
/// Опис речі: показники, порівняння з вдягненою, комплект.
fn item_info(v: &mut Gd<VBoxContainer>, id: Id, w: f32) {
    clear_kids(v);
    let it = item(&id);
    let r = db::rarity(&id);
    let lv = g::item_level(&id);
    v.add_child(&title(&if lv > 0 { format!("{} +{lv}", it.name) } else { it.name.clone() }, 25, r.col));
    v.add_child(&label(&format!("{}, {}", db().i.slots[&it.slot], r.name), 17, DIM));
    v.add_child(&wrap(&stats_or(&id, lv, "Без бонусів"), w, 20, TEXT));
    if !it.perk.is_empty() {
        v.add_child(&wrap(&it.perk, w, 18, rgb(0.75, 1.0, 0.7)));
    }
    if it.slot == "regalia" {
        let n = g().items.iter().filter(|i| item(i).slot == "regalia").count();
        v.add_child(&wrap(&format!("Регалій знайдено: {n} із 5. Кожна інша знайдена дає вдягненій ще 1 ману й 1% лікування за раунд"), w, 16, GOLD));
    }
    for k in g().runes.get(&id).into_iter().flatten() {
        if db().gr.runes.contains_key(k) {
            v.add_child(&rune_line(k, w, 18));
        }
    }
    if !it.stats.is_empty()
        && let Some(n) = g::RUNE_AT.iter().find(|q| **q > lv)
    {
        v.add_child(&wrap(&format!("Наступна руна на +{n}"), w, 16, DIM));
    }
    if !g().items.contains(&id) {
        v.add_child(&wrap("Ще не знайдено: артефакти дають лише за завдання.", w, 17, rgb(1.0, 0.7, 0.45)));
    }
    let cur = db().i.equip.iter().filter(|q| q.kind == it.slot).find_map(|q| g().eq.get(&q.key).copied());
    if let Some(c) = cur.filter(|c| *c != id && g::slot_of(&id).is_none()) {
        v.add_child(&wrap(&format!("Зараз: {} ({})", item(&c).name, stats_or(&c, g::item_level(&c), "без бонусів")), w, 17, DIM));
    }
    if let Some(t) = &it.text {
        v.add_child(&wrap(t, w, 17, DIM));
    }
    if let Some(s) = it.set {
        let st = &db().i.sets[&s];
        let n = g::set_count(&s);
        v.add_child(&strong(&format!("Комплект «{}»: {n}", st.name), 18, GOLD));
        for (lv, b) in &st.bonus {
            v.add_child(&wrap(&format!("{lv} речі: {}", db::stat_text(b)), w, 17, if n >= lv.parse().unwrap_or(99) { TEXT } else { DIM }));
        }
    }
}
/// Клітинка з піктограмою речі; рамка — рідкісність.
fn cell(id: Option<Id>, empty: &str, size: f32) -> Gd<Button> {
    let mut b = Button::new_alloc();
    min_size(&b, size, size);
    let c = id.map_or(rgb(0.3, 0.26, 0.22), |i| db::rarity(&i).col);
    for (k, a) in [("normal", 0.14), ("hover", 0.3), ("pressed", 0.42)] {
        b.add_theme_stylebox_override(k, &if id.is_some() { board(c, c.darkened(0.45).with_alpha(a), 2.0) } else { card_box(c, 2.0) });
    }
    let i = match id {
        Some(i) => item_pic(&i, 0.0),
        None => icon(empty, 0.0, rgba(1.0, 1.0, 1.0, 0.16)),
    };
    b.add_child(&i);
    dock(&i, LayoutPreset::FULL_RECT, if id.is_some() { 4 } else { (size * 0.2) as i32 });
    let lv = id.map_or(0, |i| g::item_level(&i));
    if lv > 0 {
        let mut l = strong(&format!("+{lv}"), 17, GOLD);
        outline(&mut l, 6);
        b.add_child(&l);
        dock(&l, LayoutPreset::BOTTOM_RIGHT, 4);
        l.set_h_grow_direction(GrowDirection::BEGIN);
        l.set_v_grow_direction(GrowDirection::BEGIN);
    }
    now_on(&b, "focus_entered", || snd::play("move", 0.25));
    b
}
/// Знак показника речі.
fn sign(k: &str) -> &'static str {
    match k {
        "atk" => "sword",
        "def" => "shield",
        "magic" => "star",
        "mana_max" => "drop",
        "lead" => "crown_a",
        "hp" => "suit_hearts",
        "dmg" => "swords",
        "spd" => "boot",
        "init" => "hourglass",
        "regen" => "heartplus",
        "ride" => "horseshoe",
        _ => "coins",
    }
}
/// «Усі загони: а. Усі загони: б» → «Усі загони: а; б», щоб довгий опис читався.
fn squash(t: &str) -> Vec<(String, String)> {
    let mut l: Vec<(String, String)> = vec![];
    for q in t.split(". ") {
        let (who, what) = q.split_once(": ").unwrap_or(("", q));
        match l.iter_mut().find(|x| x.0 == who) {
            Some(x) => x.1 += &format!("; {}", if who.is_empty() { what.to_lowercase() } else { what.into() }),
            None => l.push((who.into(), what.into())),
        }
    }
    l
}
/// Картка речі для порівняння: картинка, показники, властивості. `with` — річ, із якою порівнюємо.
fn gear_card(host: &mut Gd<VBoxContainer>, head: &str, id: Option<Id>, with: Option<Option<Id>>, empty: &str) {
    clear_kids(host);
    host.add_child(&strong(head, 18, GOLD));
    let col = id.map_or(EDGE, |i| db::rarity(&i).col);
    let mut p = panel(&card_box(col, 8.0));
    host.add_child(&p);
    let mut sc = scroll(&mut p, 308.0, 266.0);
    sc.set_follow_focus(false);
    let mut v = vb(3);
    expand(&v);
    sc.add_child(&v);
    const W: f32 = 294.0;
    let Some(id) = id else {
        v.add_child(&wrap(empty, W, 18, DIM));
        return;
    };
    let it = item(&id);
    let lv = g::item_level(&id);
    let mut h = hb(8);
    v.add_child(&h);
    h.add_child(&item_pic(&id, 62.0));
    let mut t = vb(0);
    h.add_child(&t);
    t.add_child(&{
        let mut l = wrap(&if lv > 0 { format!("{} +{lv}", it.name) } else { it.name.clone() }, W - 72.0, 19, col);
        l.add_theme_font_override("font", &crate::ui::head());
        l
    });
    t.add_child(&label(&format!("{}, {}", db().i.slots[&it.slot], db::rarity(&id).name), 15, DIM));
    let mine = g::item_stats(&id, lv);
    let other: Vec<(Id, i32)> = with.flatten().map_or(vec![], |o| g::item_stats(&o, g::item_level(&o)));
    let val = |l: &[(Id, i32)], k: &Id| l.iter().find(|q| q.0 == *k).map_or(0, |q| q.1);
    let (good, bad) = (rgb(0.55, 0.95, 0.5), rgb(1.0, 0.55, 0.45));
    let mut gr = grid(2, 8, 1);
    v.add_child(&gr);
    for (k, n) in &mine {
        let mut q = hb(5);
        min_size(&q, 143.0, 0.0);
        gr.add_child(&q);
        q.add_child(&icon(sign(k), 17.0, rgb(0.85, 0.72, 0.5)));
        let name = match k.s() { "hp" => "Здоров'я", "dmg" => "Удар", "spd" => "Хід", "init" => "Черга", "regen" => "Загоєння", "ride" => "Кінь", "spoils" => "Золото", k => &db().i.stat_names[k] };
        let l = label(name, 16, DIM);
        expand(&l);
        q.add_child(&l);
        let d = n - val(&other, k);
        q.add_child(&strong(&format!("+{n}"), 17, if with.is_none() || d == 0 { TEXT } else if d > 0 { good } else { bad }));
    }
    let lost: Vec<String> = other.iter().filter(|(k, n)| *n > 0 && val(&mine, k) == 0).map(|(k, n)| format!("{} -{n}", db().i.stat_names[k])).collect();
    if !lost.is_empty() {
        v.add_child(&wrap(&format!("Втратиш: {}", lost.join(", ").to_lowercase()), W, 16, bad));
    }
    if !it.perk.is_empty() {
        for (who, what) in squash(&it.perk) {
            v.add_child(&wrap(&if who.is_empty() { what } else { format!("{who}: {what}") }, W, 16, rgb(0.75, 1.0, 0.7)));
        }
    }
    for k in g().runes.get(&id).into_iter().flatten() {
        if db().gr.runes.contains_key(k) {
            v.add_child(&rune_line(k, W, 16));
        }
    }
    if !g().items.contains(&id) {
        v.add_child(&wrap("Ще не знайдено: артефакти дають лише за завдання.", W, 16, rgb(1.0, 0.7, 0.45)));
    }
    if it.slot == "regalia" {
        let n = g().items.iter().filter(|i| item(i).slot == "regalia").count();
        v.add_child(&wrap(&format!("Регалій знайдено: {n} із 5. Кожна інша дає вдягненій ще 1 ману й 1% лікування за раунд"), W, 15, GOLD));
    }
    if let Some(s) = it.set {
        let st = &db().i.sets[&s];
        let n = g::set_count(&s);
        v.add_child(&strong(&format!("Набір «{}»: {n}", st.name), 16, GOLD));
        for (lv, b) in &st.bonus {
            v.add_child(&wrap(&format!("{lv} речі: {}", db::stat_text(b)), W, 15, if n >= lv.parse().unwrap_or(99) { TEXT } else { DIM }));
        }
    }
    if let Some(n) = g::RUNE_AT.iter().find(|q| **q > lv).filter(|_| !it.stats.is_empty()) {
        v.add_child(&wrap(&format!("Наступна руна на +{n}"), W, 15, DIM));
    }
    if let Some(t) = &it.text {
        v.add_child(&wrap(t, W, 15, DIM));
    }
}
#[derive(Clone, Copy)]
enum Gear {
    /// Слот під виділенням: лише показати, що в ньому.
    Slot(usize),
    /// Слот обрано: у торбі лишається те, що сюди пасує. Річ зі слота не знімається.
    Pick(usize),
    /// Знову вся торба.
    Whole,
    /// Знайти за словом і змінити порядок.
    Find,
    Sort,
    /// Вдягнути або зняти показану річ.
    Toggle,
    Look(Id),
    Wear(Id),
    Tab(i32),
    Up,
    Sell,
    Horse,
    Done,
}
const TABS: [(&str, &str, &[&str]); 8] = [
    ("Усе", "pouch", &[]),
    ("Зброя", "sword2", &["weapon"]),
    ("Обладунки", "armor", &["head", "body", "hands", "feet", "belt"]),
    ("Прикраси", "ring", &["ring", "amulet", "regalia"]),
    ("Артефакти", "relic", &["relic"]),
    ("Для коня", "saddle", &["h_saddle", "h_bridle", "h_shoes", "h_cloth", "h_relic"]),
    ("Сувої", "scroll", &["#"]),
    ("Набори", "star", &["#"]),
];
/// Порядок речей у торбі.
const ORDER: [&str; 5] = ["Спершу кращі", "Спершу рідкісні", "Спершу дорожчі", "За абеткою", "Спершу нові"];
thread_local!(static SORT: Cell<usize> = const { Cell::new(0) });
/// Українська абетка: і, ї, є, ґ стоять на своїх місцях.
fn abc(s: &str) -> Vec<u32> {
    const ABC: &str = "абвгґдеєжзиіїйклмнопрстуфхцчшщьюя";
    s.to_lowercase().chars().filter(|c| c.is_alphanumeric() || *c == ' ').map(|c| ABC.chars().position(|a| a == c).map_or(c as u32, |i| i as u32 + 5000)).collect()
}
/// Чи пасує річ до пошуку: кожне слово шукаємо в назві, властивостях, наборі, виді й рідкості.
pub fn found_by(id: &Id, q: &str) -> bool {
    let d = item(id);
    let mut t = format!("{} {} {} {}", g::call(&d.name), d.perk, db().i.slots[&d.slot], db().i.rarity[d.rar].name);
    for (k, _) in &g::item_stats(id, g::item_level(id)) {
        t += " ";
        t += db().i.stat_names.get(k).map_or("", |s| s.as_str());
    }
    if let Some(s) = &d.set {
        t += &format!(" набір {}", db().i.sets[s].name);
    }
    let flat = |s: &str| s.to_lowercase().replace(['\'', '’', 'ʼ'], "");
    let t = flat(&t);
    flat(q).split_whitespace().all(|w| t.contains(w))
}
/// Впорядковує речі торби.
pub fn arrange(l: &mut [Id], by: usize) {
    let new = |q: &Id| g().items.iter().rposition(|x| x == q).unwrap_or(0) as i32;
    match by {
        1 => l.sort_by_key(|q| (-(item(q).rar as i32), -g::item_gain(q))),
        2 => l.sort_by_key(|q| -g::sell_price(q)),
        3 => l.sort_by_key(|q| abc(&g::call(&item(q).name))),
        4 => l.sort_by_key(|q| -new(q)),
        _ => l.sort_by_key(|q| (-g::item_gain(q), item(q).price)),
    }
}
/// Пошук у торбі: з клавіатури або літерами на екрані, якщо в руках геймпад.
pub async fn find_in_bag(now: &str) -> String {
    let mut w = Win::open(0.45);
    let mut v = w.center(860.0);
    let ch: Chan<Option<String>> = Chan::new();
    v.add_child(&title("Пошук у торбі", 30, GOLD));
    let mut e = LineEdit::new_alloc();
    e.set_text(now);
    e.set_placeholder("Назва, властивість, набір або рідкість");
    font_size(&e, 24);
    e.set_caret_blink_enabled(true);
    e.add_theme_stylebox_override("normal", &board(GOLD, rgba(0.08, 0.05, 0.035, 0.95), 10.0));
    e.add_theme_stylebox_override("focus", &board(GOLD, rgba(0.08, 0.05, 0.035, 0.95), 10.0));
    min_size(&e, 0.0, 50.0);
    v.add_child(&e);
    let mut n = label("", 19, DIM);
    v.add_child(&n);
    let pad = crate::inp::pad();
    let own = |b: &mut Gd<Button>| {
        // з мишею виділення лишається в полі, щоб можна було писати далі
        if !pad {
            b.set_focus_mode(FocusMode::NONE);
        }
    };
    let mut chips = HFlowContainer::new_alloc();
    chips.add_theme_constant_override("h_separation", 8);
    chips.add_theme_constant_override("v_separation", 8);
    v.add_child(&chips);
    let mut first: Option<Gd<Button>> = None;
    for t in ["Атака", "Захист", "Магія", "Мана", "Лідерство", "Здоров'я", "Загоєння", "Набір", "Легендарне", "Рідкісне", "Регалія"] {
        let c = ch.clone();
        let mut b = button(t, 0.0, move || c.send(Some(format!("={t}"))));
        own(&mut b);
        chips.add_child(&b);
        first.get_or_insert(b);
    }
    let mut keys = grid(12, 6, 6);
    v.add_child(&keys);
    for k in "абвгґдеєжзиіїйклмнопрстуфхцчшщьюя".chars().map(|c| c.to_string()).chain(["пропуск", "←", "стерти"].map(String::from)) {
        let c = ch.clone();
        let s = k.clone();
        let mut b = button(&k, 0.0, move || c.send(Some(s.clone())));
        min_size(&b, 62.0, 44.0);
        own(&mut b);
        keys.add_child(&b);
    }
    let mut f = hb(10);
    v.add_child(&f);
    f.add_child(&spacer());
    let c = ch.clone();
    f.add_child(&button("Готово", 170.0, move || c.send(None)));
    let c = ch.clone();
    let mut l = e.clone();
    e.signals().text_submitted().connect(move |_| c.send(None));
    let c = ch.clone();
    e.signals().text_changed().connect(move |_| c.send(Some(String::new())));
    if pad { first.unwrap().grab_focus() } else { l.grab_focus() }
    l.set_caret_column(now.chars().count() as i32);
    loop {
        let q = l.get_text().to_string();
        let k = g().items.iter().filter(|i| g::slot_of(i).is_none() && found_by(i, &q)).count();
        n.set_text(&if q.trim().is_empty() { format!("Речей у торбі: {k}") } else if k == 0 { "Нічого не знайдено".into() } else { format!("Знайдено речей: {k}") });
        let Some(s) = ch.recv().await else { break };
        let new = match s.as_str() {
            "" => continue,
            "пропуск" => q + " ",
            "←" => q.chars().take(q.chars().count().saturating_sub(1)).collect(),
            "стерти" => String::new(),
            s if s.starts_with('=') => s[1..].to_lowercase(),
            s => q + s,
        };
        l.set_text(&new);
        l.set_caret_column(new.chars().count() as i32);
    }
    let q = l.get_text().to_string().trim().to_string();
    w.close();
    q
}
/// Перепитує, перш ніж витратити очко вмінь.
pub async fn sure_learn(t: Id) -> bool {
    let d = &db().m.skills[&t];
    let r = g::rank_of(&t);
    let left = g::points_in(d.b) - 1;
    let text = format!("Вивчити ранг {} з {}? {}\nЦе забере 1 очко, у цій гілці лишиться {left}.", r + 1, d.vals.len(), d.tell(r + 1));
    talk(&g::call(&d.name), &text, &["Вивчити", "Ще подумаю"]).await == 0
}
/// Спорядження: слоти довкола героїні ліворуч; праворуч торба й дві картки, вдягнена річ і обрана.
pub async fn gear() {
    crate::teach::first("gear").await;
    let mut w = Win::open(0.5);
    let mut v = w.center(1232.0);
    v.add_theme_constant_override("separation", 8);
    let ch: Chan<Gear> = Chan::new();
    let mut top = hb(10);
    v.add_child(&top);
    let tt = title(&g::hero_name(), 30, GOLD);
    expand(&tt);
    top.add_child(&tt);
    let mut st = strong("", 19, GOLD);
    top.add_child(&st);
    let mut h = hb(18);
    v.add_child(&h);
    // ліва частина: стовпчик, модель, стовпчик, а під ними ряд
    let mut lt = vb(8);
    h.add_child(&lt);
    let mut body = hb(8);
    lt.add_child(&body);
    let mut left = vb(6);
    let mut right_c = vb(6);
    let mut view = HeroView::new(270.0, 446.0);
    body.add_child(&left);
    body.add_child(&view.node);
    body.add_child(&right_c);
    let mut low = hb(6);
    low.set_alignment(AlignmentMode::CENTER);
    lt.add_child(&low);
    let mut keys = hb(14);
    lt.add_child(&keys);
    keys.add_child(&hint("map", "Героїня або кінь", 17).0);
    keys.add_child(&hint("b_def", "", 17).0);
    keys.add_child(&hint("b_abil", "Вкладки", 17).0);
    // права частина: вкладки, торба, дві картки
    let mut rt = vb(6);
    h.add_child(&rt);
    let mut tabs = hb(4);
    rt.add_child(&tabs);
    let mut tabb: Vec<Gd<Button>> = vec![];
    for (i, t) in TABS.iter().enumerate() {
        let c = ch.clone();
        let mut b = button("", 0.0, move || c.send(Gear::Tab(i as i32)));
        b.set_focus_mode(FocusMode::NONE);
        min_size(&b, 79.0, 42.0);
        let mut q = hb(5);
        q.set_alignment(AlignmentMode::CENTER);
        pass(&q);
        b.add_child(&q);
        dock(&q, LayoutPreset::FULL_RECT, 4);
        q.add_child(&icon(t.1, 26.0, TEXT));
        q.add_child(&strong("", 18, DIM));
        tabs.add_child(&b);
        tabb.push(b);
    }
    let mut line = hb(10);
    min_size(&line, 0.0, 46.0);
    rt.add_child(&line);
    let mut what = strong("", 19, GOLD);
    expand(&what);
    line.add_child(&what);
    let c = ch.clone();
    let mut find = button("Пошук", 0.0, move || c.send(Gear::Find));
    let c = ch.clone();
    let mut sort = button("", 0.0, move || c.send(Gear::Sort));
    for (b, w) in [(&mut find, 92.0), (&mut sort, 158.0)] {
        min_size(b, w, 34.0);
        b.set_focus_mode(FocusMode::NONE);
        font_size(&b, 17);
    }
    line.add_child(&hint("b_auto", "", 16).0);
    line.add_child(&find);
    line.add_child(&hint("b_speed", "", 16).0);
    line.add_child(&sort);
    let c = ch.clone();
    let mut whole = button("Показати все", 150.0, move || c.send(Gear::Whole));
    min_size(&whole, 150.0, 34.0);
    whole.set_focus_mode(FocusMode::NONE);
    line.add_child(&whole);
    let mut sc = scroll(&mut rt, 662.0, 162.0);
    let mut bag = grid(8, 6, 6);
    sc.add_child(&bag);
    let mut two = hb(10);
    rt.add_child(&two);
    let mut cards = [vb(4), vb(4)];
    for c in &cards {
        min_size(c, 326.0, 312.0);
        two.add_child(c);
    }
    let mut f = hb(10);
    v.add_child(&f);
    let mk = |t: &str, wd: f32, e: Gear| {
        let c = ch.clone();
        let mut b = button(t, wd, move || c.send(e));
        b.set_focus_mode(FocusMode::NONE);
        b
    };
    let mut wear = mk("", 170.0, Gear::Toggle);
    let mut up = mk("", 230.0, Gear::Up);
    let mut sell = mk("", 200.0, Gear::Sell);
    f.add_child(&spacer());
    for (k, b) in [("b_side", &wear), ("b_wait", &up), ("army", &sell)] {
        f.add_child(&hint(k, "", 18).0);
        f.add_child(b);
    }
    f.add_child(&mk("Закрити", 130.0, Gear::Done));
    for (k, e) in [("b_def", Gear::Tab(-1)), ("b_abil", Gear::Tab(-2)), ("b_wait", Gear::Up), ("map", Gear::Horse), ("b_side", Gear::Toggle), ("b_auto", Gear::Find), ("b_speed", Gear::Sort)] {
        let c = ch.clone();
        w.key(k, move || c.send(e));
    }
    let c = ch.clone();
    w.alt(move || c.send(Gear::Sell));
    let eq = &db().i.equip;
    let mut tab = 0usize;
    let mut horse = false;
    // обраний слот: торба показує лише те, що сюди пасує
    let mut pick: Option<usize> = None;
    let mut query = String::new();
    let mut look: Option<Id> = None;
    // куди повернути виділення після перебудови: річ у торбі або слот
    let mut at_item: Option<Id> = None;
    let mut at_slot: Option<usize> = eq.iter().position(|q| q.key == "weapon");
    let mut sure: Option<Id> = None;
    let (mut slots_new, mut bag_new) = (true, true);
    // перше клацання мишею обирає річ, друге вдягає
    let fresh: Rc<Cell<bool>> = Rc::default();
    let touch = |b: &Gd<Button>, id: Id, act: bool| {
        let (c, f) = (ch.clone(), fresh.clone());
        now_on(b, "focus_entered", move || {
            f.set(Input::singleton().is_mouse_button_pressed(godot::global::MouseButton::LEFT));
            c.send(Gear::Look(id));
        });
        let (c, f) = (ch.clone(), fresh.clone());
        if act {
            on(b, "pressed", move || {
                if !f.replace(false) {
                    c.send(Gear::Wear(id));
                }
            });
        }
    };
    view.redress(false);
    loop {
        if std::mem::take(&mut slots_new) {
            let s = |k| g::stat(k);
            let u = unit("hero");
            st.set_text(&format!("Золото {}    Удар {}-{}   Здоров'я {}   Атака {}   Захист {}   Магія {}   Мана {}   Лідерство {}", g().gold, u.dmg[0], u.dmg[1], u.hp, s("atk"), s("def"), s("magic"), s("mana_max"), s("lead")));
            clear_kids(&left);
            clear_kids(&right_c);
            clear_kids(&low);
            let mut n = 0;
            for (i, q) in eq.iter().enumerate() {
                let on = g().eq.get(&q.key).copied();
                let mut b = cell(on, &q.icon, 69.0);
                if pick == Some(i) {
                    b.add_theme_stylebox_override("normal", &board(GOLD, rgba(0.62, 0.4, 0.13, 0.85), 2.0));
                }
                b.set_tooltip_text(&q.name);
                send(&b, "focus_entered", &ch, Gear::Slot(i));
                send(&b, "pressed", &ch, Gear::Pick(i));
                if q.horse || q.kind == "regalia" {
                    low.add_child(&b);
                } else {
                    if n < 6 { left.add_child(&b) } else { right_c.add_child(&b) }
                    n += 1;
                }
                if at_slot == Some(i) {
                    b.grab_focus();
                }
            }
        }
        if std::mem::take(&mut bag_new) {
            clear_kids(&bag);
            let hold = |t: usize, id: &Id| match t {
                0 => true,
                6 | 7 => false,
                _ => TABS[t].2.contains(&item(id).slot.s()),
            };
            let all: Vec<Id> = g().items.iter().copied().filter(|i| g::slot_of(i).is_none() && found_by(i, &query)).collect();
            let known: Vec<Id> = db().m.spells.keys().copied().filter(|k| g::knows(k)).collect();
            for (i, b) in tabb.iter_mut().enumerate() {
                let n = if i == 6 {
                    known.len()
                } else if i == 7 {
                    db().i.sets.keys().filter(|k| g::set_count(k) >= 2).count()
                } else { all.iter().filter(|q| hold(i, q)).count() };
                let mut l: Gd<Label> = b.get_child(0).unwrap().get_child(1).unwrap().cast();
                l.set_text(&n.to_string());
                picked(b, i == tab && pick.is_none(), 4.0);
            }
            let mut mine: Vec<Id> = all.iter().copied().filter(|q| hold(tab, q) && pick.is_none_or(|k| item(q).slot == eq[k].kind)).collect();
            arrange(&mut mine, SORT.get());
            sort.set_text(ORDER[SORT.get()]);
            let fits = mine.len();
            // вдягнена річ стоїть першою, щоб її теж можна було оглянути або зняти
            let on = pick.and_then(|k| g().eq.get(&eq[k].key).copied());
            mine.splice(0..0, on);
            whole.set_visible(pick.is_some() || !query.is_empty());
            what.set_text(&match pick {
                _ if !query.is_empty() => format!("«{query}»: {fits}"),
                Some(k) => format!("{}: {fits}", eq[k].name),
                None => TABS[tab].0.to_string(),
            });
            let mut foc: Option<Gd<Button>> = None;
            for id in &mine {
                let mut b = cell(Some(*id), "", 76.0);
                let k = g::item_gain(id);
                let (t, c) = if on == Some(*id) {
                    ("на тобі", GOLD)
                } else if k > 0 { ("▲", rgb(0.45, 1.0, 0.4)) } else if k < 0 { ("▼", rgb(1.0, 0.4, 0.3)) } else { ("", TEXT) };
                if !t.is_empty() {
                    let mut l = strong(t, if on == Some(*id) { 15 } else { 18 }, c);
                    outline(&mut l, 5);
                    b.add_child(&l);
                    dock(&l, LayoutPreset::TOP_RIGHT, 3);
                    l.set_h_grow_direction(GrowDirection::BEGIN);
                }
                touch(&b, *id, true);
                bag.add_child(&b);
                // спершу пропонуємо нове, а не те, що вже на ній
                if at_item == Some(*id) || foc.is_none() && on != Some(*id) && at_item.is_none() {
                    foc = Some(b);
                }
            }
            if tab == 6 && pick.is_none() {
                for id in &known {
                    let mut b = cell(None, "book", 76.0);
                    clear_kids(&b);
                    let i = spell_pic(id, 0.0);
                    b.add_child(&i);
                    dock(&i, LayoutPreset::FULL_RECT, 4);
                    touch(&b, *id, false);
                    bag.add_child(&b);
                    foc.get_or_insert(b);
                }
            } else if tab == 7 && pick.is_none() {
                // набори: рядок на кожен, чого бракує — тьмяне
                bag.set_columns(1);
                for (k, s) in &db().i.sets {
                    let mut row = hb(6);
                    bag.add_child(&row);
                    let mut t = vb(0);
                    min_size(&t, 190.0, 0.0);
                    t.set_alignment(AlignmentMode::CENTER);
                    row.add_child(&t);
                    let n = g::set_count(k);
                    t.add_child(&strong(&s.name, 19, if n >= 2 { GOLD } else { TEXT }));
                    t.add_child(&label(&format!("Вдягнено {n}"), 16, DIM));
                    for (id, _) in db().i.items.iter().filter(|(_, it)| it.set == Some(*k)) {
                        let have = g().items.contains(id);
                        let mut b = cell(Some(*id), "", 62.0);
                        if !have {
                            b.set_modulate(rgba(1.0, 1.0, 1.0, 0.32));
                        } else if g::slot_of(id).is_some() {
                            b.add_theme_stylebox_override("normal", &board(GOLD, rgba(0.5, 0.31, 0.1, 0.75), 2.0));
                        }
                        touch(&b, *id, have);
                        row.add_child(&b);
                        if foc.is_none() || at_item == Some(*id) {
                            foc = Some(b);
                        }
                    }
                }
            } else if mine.is_empty() {
                bag.set_columns(1);
                bag.add_child(&wrap(if !query.is_empty() { "Нічого не знайдено. Зміни пошук або натисни «Показати все»." } else if pick.is_some() { "Для цього слота в торбі нічого немає. Артефакти дають лише за завдання." } else { "У цій вкладці порожньо." }, 600.0, 19, DIM));
            }
            if pick.is_some() && !mine.is_empty() || pick.is_none() && tab != 7 && (tab == 6 || !mine.is_empty()) {
                bag.set_columns(8);
            }
            if at_slot.is_none() {
                match foc {
                    Some(mut b) => b.grab_focus(),
                    None if focus(&bag) => {}
                    None => {
                        at_slot = pick.or(Some(0));
                        slots_new = true;
                        continue;
                    }
                }
            }
        }
        // дві картки: що вдягнено в цей слот і що обрано
        let spell = look.filter(|i| db().m.spells.contains_key(i));
        if let Some(id) = spell {
            let d = db::spell(&id);
            for c in &cards {
                clear_kids(c);
            }
            let c = &mut cards[0];
            c.add_child(&title(&format!("{} {}", d.name, "I".repeat(crate::battle::spell_level(&id) as usize)), 25, d.col.lightened(0.2)));
            c.add_child(&label(&format!("Школа: {}, мана {}", d.school, crate::battle::spell_cost(&id)), 18, DIM));
            c.add_child(&wrap(&d.text.replace("%d", &crate::battle::spell_power(&id).to_string()).replace("%%", "%"), 320.0, 19, TEXT));
        } else {
            let kind = look.map(|i| item(&i).slot).or(at_slot.or(pick).map(|i| eq[i].kind));
            let worn_look = look.filter(|i| g::slot_of(i).is_some());
            // із чим порівнюємо: обраний слот, інакше перший зайнятий такого виду
            let on = worn_look.or_else(|| pick.filter(|i| Some(eq[*i].kind) == kind).map_or_else(|| eq.iter().filter(|q| Some(q.kind) == kind).find_map(|q| g().eq.get(&q.key).copied()), |i| g().eq.get(&eq[i].key).copied()));
            let on = if look.is_none() { at_slot.and_then(|i| g().eq.get(&eq[i].key).copied()) } else { on };
            let new = look.filter(|_| worn_look.is_none());
            let name = at_slot.filter(|_| look.is_none()).or(pick).map_or("Вдягнено".to_string(), |i| format!("Вдягнено: {}", eq[i].name.to_lowercase()));
            let [a, b] = &mut cards;
            gear_card(a, &name, on, None, "Слот порожній. Натисни на нього, і в торбі лишиться тільки те, що сюди пасує.");
            gear_card(b, "Обрано", new, Some(on), "Обери річ у торбі, і тут буде видно, що стане кращим, а що гіршим.");
        }
        // кнопки під показану річ
        let cur = look.filter(|i| spell.is_none() && g().items.contains(i)).or(at_slot.filter(|_| look.is_none()).and_then(|i| g().eq.get(&eq[i].key).copied()));
        for b in [&mut wear, &mut up, &mut sell] {
            b.set_disabled(cur.is_none());
        }
        wear.set_text(if cur.is_some_and(|i| g::slot_of(&i).is_some()) { "Зняти" } else { "Вдягнути" });
        up.set_text("Покращити");
        sell.set_text("Продати");
        if let Some(id) = cur {
            up.set_disabled(!g::can_upgrade(&id));
            up.set_text(&if g::can_upgrade(&id) { format!("Покращити · {}", g::upgrade_cost(&id)) } else { "Найвищий рівень".into() });
            sell.set_text(&if sure == Some(id) { "Точно продати?".into() } else { format!("Продати · {}", g::sell_price(&id)) });
        }
        let e = ch.recv().await;
        if !matches!(e, Gear::Sell) {
            sure = None;
        }
        match e {
            Gear::Slot(i) => {
                (at_slot, at_item, look) = (Some(i), None, None);
                if eq[i].horse != horse {
                    horse = eq[i].horse;
                    view.redress(horse);
                }
            }
            Gear::Pick(i) => {
                snd::play("click", 0.5);
                pick = Some(i);
                tab = 0;
                query.clear();
                (at_slot, at_item) = (None, None);
                (slots_new, bag_new) = (true, true);
            }
            Gear::Find => {
                snd::play("page", 0.5);
                query = find_in_bag(&query).await;
                if tab > 5 {
                    tab = 0;
                }
                (at_slot, at_item) = (None, None);
                (slots_new, bag_new) = (true, true);
            }
            Gear::Sort => {
                snd::play("click", 0.5);
                SORT.set((SORT.get() + 1) % ORDER.len());
                (at_slot, at_item) = (None, None);
                bag_new = true;
            }
            Gear::Whole => {
                query.clear();
                (pick, at_item, at_slot) = (None, None, None);
                snd::play("page", 0.6);
                (slots_new, bag_new) = (true, true);
            }
            Gear::Look(id) => {
                (at_slot, at_item, look) = (None, Some(id), Some(id));
                if !db().m.spells.contains_key(&id) {
                    let hr = item(&id).slot.starts_with("h_");
                    if hr != horse {
                        horse = hr;
                        view.redress(horse);
                    }
                }
            }
            Gear::Wear(_) | Gear::Toggle => {
                let id = if let Gear::Wear(i) = e { Some(i) } else { cur };
                let Some(id) = id else {
                    snd::play("error", 0.4);
                    continue;
                };
                snd::play("cloth", 0.7);
                match (g::slot_of(&id), pick.filter(|i| eq[*i].kind == item(&id).slot)) {
                    (Some(k), _) => g::put(k, None),
                    (None, Some(i)) => g::put(eq[i].key, Some(id)),
                    _ => g::equip(id),
                }
                // виділення лишається там, де було
                if at_slot.is_none() {
                    at_item = Some(id);
                }
                horse = item(&id).slot.starts_with("h_");
                view.redress(horse);
                (slots_new, bag_new) = (true, true);
            }
            Gear::Tab(k) => {
                let n = TABS.len() as i32;
                tab = match k {
                    -1 => (tab as i32 + n - 1) % n,
                    -2 => (tab as i32 + 1) % n,
                    k => k,
                } as usize;
                (pick, at_slot, at_item) = (None, None, None);
                snd::play("page", 0.6);
                (slots_new, bag_new) = (true, true);
            }
            Gear::Up => match cur {
                Some(id) if g::upgrade(id) => {
                    snd::pitched("wood", 0.9, 1.6);
                    snd::play("coins", 0.6);
                    toast(format!("{}: тепер +{}", item(&id).name, g::item_level(&id)));
                    if g::rune_free(&id) {
                        choose_rune(id).await;
                    }
                    (slots_new, bag_new) = (true, true);
                }
                Some(id) => {
                    snd::play("error", 0.6);
                    toast(if g::can_upgrade(&id) { "Замало золота" } else { "Цю річ далі не покращити" });
                }
                None => snd::play("error", 0.4),
            },
            Gear::Sell => match cur {
                Some(id) if sure == Some(id) => {
                    g::sell(id);
                    snd::play("coins", 0.8);
                    sure = None;
                    look = None;
                    view.redress(horse);
                    at_item = None;
                    (slots_new, bag_new) = (true, true);
                }
                Some(id) => {
                    snd::play("click", 0.5);
                    sure = Some(id);
                }
                None => snd::play("error", 0.4),
            },
            Gear::Horse => {
                horse = !horse;
                (at_item, look) = (None, None);
                at_slot = eq.iter().position(|q| q.key == if horse { "h_saddle" } else { "weapon" });
                snd::play("page", 0.6);
                view.redress(horse);
                slots_new = true;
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
    Magic(Id),
    Buy(usize, Id),
    Learn(usize, Id),
    Sell(usize, Id),
    Take(usize, usize),
    Alt,
    Done,
}
const GOODS: [(&str, i32, &str); 1] = [("Цілющі трави", 18, "+3 мани в наступному бою")];
/// Які сувої продає крамниця.
fn scrolls(key: &str) -> &'static [&'static str] {
    match key {
        "olana" => &["wind", "bolt", "fury"],
        "pylyp" => &["curse", "hop", "bolt"],
        "snow" => &["frost", "icewall"],
        "bog" => &["wolfcall", "hop", "curse", "frost"],
        "sand" => &["fire", "wind", "bolt", "fury"],
        "keep" => match g::keep("tower") {
            0 => &[],
            1 => &["stone", "wind", "fury", "heal"],
            2 => &["stone", "wind", "fury", "heal", "fire", "bolt", "curse", "hop"],
            _ => &["stone", "wind", "fury", "heal", "fire", "bolt", "curse", "hop", "frost", "icewall", "wolfcall"],
        },
        k if k.starts_with("ham_home") => &["stone", "wind", "fury"],
        k if k.starts_with("ham_city") => &["bolt", "curse", "hop"],
        k if k.starts_with("ham_snow") => &["frost", "icewall", "fury"],
        k if k.starts_with("ham_sand") => &["fire", "heal", "bolt", "hop"],
        k if k.starts_with("ham_") => &["wolfcall", "frost", "bolt"],
        _ => &[],
    }
}
pub async fn shop(who: &str, key: &'static str) {
    crate::teach::first("spell").await;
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
    loop {
        if std::mem::take(&mut rebuild) {
            clear_kids(&list);
            let gold = g().gold;
            gd.set_text(&format!("Золото {gold}"));
            other.1.set_text(if sell { "Купувати" } else { "Продавати" });
            let mut rows: Vec<Gd<Button>> = vec![];
            let goods: Vec<Id> = if sell { g().items.iter().copied().filter(|i| g::slot_of(i).is_none()).collect() } else { g().shops.get(key).cloned().unwrap_or_default() };
            for (k, id) in goods.iter().enumerate() {
                let pr = g::cheap(item(id).price);
                let mut b = item_row(id, &if sell { format!("+{} зол.", g::sell_price(id)) } else { format!("{pr} зол.") });
                send(&b, "focus_entered", &ch, Shop::Look(*id));
                send(&b, "pressed", &ch, if sell { Shop::Sell(k, *id) } else { Shop::Buy(k, *id) });
                if !sell && gold < pr {
                    b.set_modulate(rgba(1.0, 1.0, 1.0, 0.6));
                }
                rows.push(b);
            }
            if !sell {
                for id in scrolls(key).iter().map(|s| Id::new(s)).filter(|s| !g::knows(s)) {
                    let d = db::spell(&id);
                    let pr = g::cheap(d.price);
                    let (mut b, mut q) = row_button(430.0, 52.0, 7);
                    q.add_child(&spell_pic(&id, 42.0));
                    let n = title(&format!("Сувій: {}", d.name), 21, d.col.lightened(0.25));
                    expand(&n);
                    q.add_child(&n);
                    q.add_child(&label(&format!("{pr} зол."), 18, DIM));
                    send(&b, "focus_entered", &ch, Shop::Magic(id));
                    send(&b, "pressed", &ch, Shop::Learn(rows.len(), id));
                    if gold < pr {
                        b.set_modulate(rgba(1.0, 1.0, 1.0, 0.6));
                    }
                    rows.push(b);
                }
                for (k, q) in GOODS.iter().enumerate() {
                    let n = rows.len();
                    let c = ch.clone();
                    let b = button(&format!("{}      {} зол.", q.0, g::cheap(q.1)), 430.0, move || c.send(Shop::Take(n, k)));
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
            Shop::Look(id) => item_info(&mut info, id, 330.0),
            Shop::Good(k) => {
                clear_kids(&info);
                info.add_child(&title(GOODS[k].0, 26, TEXT));
                info.add_child(&wrap(GOODS[k].2, 330.0, 20, DIM));
            }
            Shop::Magic(id) => {
                clear_kids(&info);
                let d = db::spell(&id);
                info.add_child(&title(&d.name, 26, d.col.lightened(0.2)));
                info.add_child(&label(&format!("Школа: {}, мана {}", d.school, d.cost[0]), 18, DIM));
                info.add_child(&wrap(&d.text.replace("%d", &d.power[0].to_string()).replace("%%", "%"), 330.0, 20, TEXT));
            }
            Shop::Buy(k, id) => {
                let pr = g::cheap(item(&id).price);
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
            Shop::Learn(k, id) => {
                let pr = g::cheap(db::spell(&id).price);
                if g().gold < pr {
                    snd::play("error", 0.6);
                    toast("Замало золота");
                    continue;
                }
                gm().gold -= pr;
                g::teach(id);
                snd::play("magic", 0.9);
                toast(format!("Нове закляття: {}", db::spell(&id).name));
                at = k;
                rebuild = true;
            }
            Shop::Sell(k, id) => {
                g::sell(id);
                snd::play("coins", 0.8);
                at = k;
                rebuild = true;
            }
            Shop::Take(row, k) => {
                let q = GOODS[k];
                let pr = g::cheap(q.1);
                if g().gold < pr {
                    snd::play("error", 0.6);
                    continue;
                }
                let n = {
                    let mut s = gm();
                    s.gold -= pr;
                    s.herbs += 1;
                    s.herbs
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

// ---------- вміння ----------
#[derive(Clone, Copy)]
enum Skl {
    Look(Id),
    Pick(Id),
    Learn,
    /// Номер гілки; -1 і -2 — попередня й наступна.
    Tab(i32),
    Reset,
    Done,
    Class,
}
thread_local!(static BRANCH: Cell<usize> = const { Cell::new(5) });
pub async fn skills() {
    crate::teach::first("skills").await;
    crate::teach::first("class").await;
    // відкриваємо гілку, де є що вивчити
    if g::points_in(BRANCH.get()) == 0
        && let Some(n) = [5, 4, 0, 1, 2, 3].into_iter().find(|n| g::points_in(*n) > 0)
    {
        BRANCH.set(n);
    }
    let mut w = Win::open(0.65);
    let mut v = w.center(1220.0);
    let ch: Chan<Skl> = Chan::new();
    let mut tabs = hb(8);
    v.add_child(&tabs);
    let mut tb: Vec<(Gd<Button>, Gd<Label>)> = vec![];
    for i in 0..db().m.branches.len() {
        let c = ch.clone();
        let mut x = button("", 0.0, move || c.send(Skl::Tab(i as i32)));
        x.set_focus_mode(FocusMode::NONE);
        min_size(&x, 190.0, 60.0);
        let mut q = hb(8);
        pass(&q);
        x.add_child(&q);
        dock(&q, LayoutPreset::FULL_RECT, 8);
        q.add_child(&branch_pic(i, 46.0));
        let mut t = vb(-4);
        t.set_alignment(AlignmentMode::CENTER);
        pass(&t);
        q.add_child(&t);
        t.add_child(&title(&tree::branch_name(i), 21, TEXT));
        let l = label("", 16, DIM);
        t.add_child(&l);
        tabs.add_child(&x);
        tb.push((x, l));
    }
    let mut h = hb(18);
    v.add_child(&h);
    let host = vb(0);
    min_size(&host, 800.0, 410.0);
    h.add_child(&host);
    let mut s = vb(9);
    min_size(&s, 356.0, 410.0);
    h.add_child(&s);
    let mut nm = title("", 27, Color::WHITE);
    let mut r0 = wrap("", 356.0, 20, TEXT);
    let mut r1 = wrap("", 356.0, 20, rgb(0.7, 1.0, 0.6));
    let mut rq = wrap("", 356.0, 19, rgb(1.0, 0.72, 0.5));
    // опис має сталу висоту, щоб кнопка під ним не стрибала
    let (cell, mut tell) = fixed(356.0, 350.0);
    tell.add_theme_constant_override("separation", 8);
    let mut big = icon("star", 104.0, Color::WHITE);
    tell.add_child(&big);
    s.add_child(&cell);
    for l in [&nm, &r0, &r1, &rq] {
        tell.add_child(l);
    }
    let c = ch.clone();
    let mut go = button("Вивчити", 0.0, move || c.send(Skl::Learn));
    go.set_focus_mode(FocusMode::NONE);
    s.add_child(&go);
    let mut f = hb(20);
    v.add_child(&f);
    f.add_child(&hint("ui_accept", "Вивчити", 19).0);
    f.add_child(&hint("b_def", "", 19).0);
    f.add_child(&hint("b_abil", "Гілки", 19).0);
    f.add_child(&spacer());
    let c = ch.clone();
    f.add_child(&button("Змінити клас", 170.0, move || c.send(Skl::Class)));
    let c = ch.clone();
    f.add_child(&button(&format!("Забути все · {} зол.", g::reset_cost()), 250.0, move || c.send(Skl::Reset)));
    let c = ch.clone();
    f.add_child(&button("Готово", 150.0, move || c.send(Skl::Done)));
    for (k, e) in [("b_def", Skl::Tab(-1)), ("b_abil", Skl::Tab(-2))] {
        let c = ch.clone();
        w.key(k, move || c.send(e));
    }
    let mut field: Option<tree::Field> = None;
    let mut sel: Option<Id> = None;
    let mut sure = false;
    let mut fresh = true;
    loop {
        let b = BRANCH.get();
        if std::mem::take(&mut fresh) {
            clear_kids(&host);
            let (p, q) = (ch.clone(), ch.clone());
            let x = tree::Field::new(b, move |t| p.send(Skl::Pick(t)), move |t| q.send(Skl::Look(t)));
            host.clone().add_child(&x.node);
            let mut one = x.first();
            field = Some(x);
            sel = None;
            one.grab_focus();
        }
        for (i, (x, l)) in tb.iter_mut().enumerate() {
            let br = &db().m.branches[i];
            let n = g::points_in(i);
            l.set_text(&format!("очок: {n}"));
            l.set_modulate(if n > 0 { rgb(1.3, 1.15, 0.6) } else { Color::WHITE });
            picked(x, i == b, 6.0);
            if i == b {
                x.add_theme_stylebox_override("normal", &board(br.col, br.col.darkened(0.65).with_alpha(0.85), 6.0));
            }
        }
        if let Some(t) = sel {
            let d = &db().m.skills[&t];
            let r = g::rank_of(&t);
            big.set_texture(&skill_pic(&t, 0.0).get_texture().unwrap());
            nm.set_text(&g::call(&d.name));
            nm.set_modulate(db().m.branches[d.b].col.lightened(0.2));
            r0.set_text(&if r > 0 { format!("Зараз ({r} з {}): {}", d.vals.len(), d.tell(r)) } else { format!("Ще не вивчено. Рангів: {}", d.vals.len()) });
            r1.set_text(&if r < d.vals.len() { format!("Наступний ранг: {}", d.tell(r + 1)) } else { "Найвищий ранг".into() });
            let need: Vec<String> = d.req.iter().filter(|q| g::rank_of(&q.0) < q.1).map(|q| format!("{} {}", db().m.skills[&q.0].name, q.1)).collect();
            rq.set_text(&if r >= d.vals.len() { String::new() } else if !need.is_empty() { format!("Потрібно: {}", need.join(", ")) } else if g::points_in(d.b) == 0 { "Немає вільних очок для цієї гілки".into() } else { String::new() });
            go.set_disabled(!g::can_learn(&t));
        }
        let e = ch.recv().await;
        if !matches!(e, Skl::Reset) {
            sure = false;
        }
        match e {
            Skl::Done => break,
            Skl::Look(t) => sel = Some(t),
            Skl::Tab(k) => {
                let n = db().m.branches.len() as i32;
                BRANCH.set(match k {
                    -1 => (b as i32 + n - 1) % n,
                    -2 => (b as i32 + 1) % n,
                    k => k,
                } as usize);
                snd::play("page", 0.6);
                fresh = true;
            }
            Skl::Pick(_) | Skl::Learn => {
                if let Skl::Pick(t) = e {
                    sel = Some(t);
                }
                let had = root().gui_get_focus_owner();
                let ready = sel.filter(|t| g::can_learn(t));
                let yes = match ready {
                    Some(t) => sure_learn(t).await,
                    None => false,
                };
                if let Some(mut f) = had.filter(|f| f.is_instance_valid()) {
                    f.grab_focus();
                }
                if ready.is_some() && !yes {
                    snd::play("click", 0.5);
                } else if sel.is_some_and(g::learn) {
                    snd::play("magic", 1.0);
                    if let Some(x) = &mut field {
                        x.refresh();
                    }
                } else {
                    snd::play("error", 0.5);
                }
            }
            Skl::Class => {
                let l: Vec<Id> = db().m.classes.keys().copied().filter(|k| *k != g().class).collect();
                let o: Vec<String> = l.iter().map(|k| db().m.classes[k].name.clone()).chain(["Лишити як є".into()]).collect();
                let o: Vec<&str> = o.iter().map(|s| s.as_str()).collect();
                let pics: Vec<String> = l.iter().map(|k| format!("cl_{k}")).collect();
                let k = talk_pics("Змінити клас", &format!("Зараз: {}. Перехід коштує {} золота, очки класу повернуться.", db().m.classes[&g().class].name, g::class_cost()), &o, &pics).await;
                if let Some(c) = l.get(k) {
                    if g::change_class(*c) {
                        snd::play("magic", 0.9);
                        BRANCH.set(5);
                    } else {
                        snd::play("error", 0.6);
                        toast("Замало золота");
                    }
                }
                fresh = true;
            }
            Skl::Reset if !sure => {
                sure = true;
                toast("Натисни ще раз, щоб забути всі вміння й повернути очки");
                snd::play("click", 0.5);
            }
            Skl::Reset => {
                sure = false;
                if g::reset_skills() {
                    snd::play("magic", 0.8);
                    fresh = true;
                } else {
                    snd::play("error", 0.6);
                    toast(if g().skills.is_empty() { "Забувати ще нічого" } else { "Замало золота" });
                }
            }
        }
    }
    w.close();
}

// ---------- вибір героїні ----------
#[derive(Clone, Copy)]
enum Pick {
    Hero(Id),
    Class(Id),
    Go,
    Back,
    Diff(i32),
}
/// Нова гра: героїня, клас, складність, а потім три стартові загони. `false` — передумали.
pub async fn choose() -> bool {
    let mut again = false;
    while choose_hero(again).await {
        again = true;
        let q = {
            let s = g();
            format!("{}. Клас: {}. Складність: {}. Далі обираєш три перші загони.", g::hero_name(), db().m.classes[&s.class].name.to_lowercase(), db::HARD[s.diff as usize].0.to_lowercase())
        };
        if talk("Усе вирішено?", &q, &["Так, до війська", "Назад"]).await == 0 && first_army().await {
            return true;
        }
    }
    false
}
#[derive(Clone, Copy)]
enum First {
    Look(usize),
    Flip(usize),
    Go,
    Back,
}
/// Три загони, з якими починається гра.
pub async fn first_army() -> bool {
    let mut w = Win::open(0.8);
    let mut v = w.center(1200.0);
    let ch: Chan<First> = Chan::new();
    let mut top = hb(10);
    v.add_child(&top);
    let t = title("Перше військо: обери три загони", 34, GOLD);
    expand(&t);
    top.add_child(&t);
    let mut cnt = strong("", 24, GOLD);
    top.add_child(&cnt);
    let mut h = hb(20);
    v.add_child(&h);
    let mut l = vb(10);
    min_size(&l, 560.0, 0.0);
    h.add_child(&l);
    let mut gr = grid(6, 6, 10);
    l.add_child(&gr);
    let mut view = UnitView::new(560.0, 440.0);
    h.add_child(&view.node);
    let (hero, class, diff) = {
        let s = g();
        (s.hero, s.class, s.diff)
    };
    // свої люди героя стоять попереду спільних
    let list: Vec<(Id, i32)> = db().m.own_start.iter().filter(|q| unit(&q.0).only == Some(hero)).chain(&db().m.start).copied().collect();
    let d = &db().m.heroes[&hero];
    // спершу позначено ті, що пасують героїні
    let mut on: Vec<usize> = d.army.iter().filter_map(|a| list.iter().position(|q| q.0 == a.0)).collect();
    let mut bs: Vec<Gd<Button>> = vec![];
    for (i, q) in list.iter().enumerate() {
        let mut c = vb(2);
        gr.add_child(&c);
        let b = slot(Some(Squad(q.0, q.1, 0, 0)), false, 88.0);
        send(&b, "focus_entered", &ch, First::Look(i));
        send(&b, "pressed", &ch, First::Flip(i));
        c.add_child(&b);
        let mut n = wrap(&unit(&q.0).name, 90.0, 16, TEXT);
        center(&mut n);
        c.add_child(&n);
        bs.push(b);
    }
    if let Some(q) = d.extra {
        let mut r = hb(12);
        l.add_child(&r);
        r.add_child(&card(&q.0, q.1, 60.0, false));
        r.add_child(&wrap(&format!("{}, {}: завжди йдуть із нею, понад три обрані загони.", unit(&q.0).name, q.1), 460.0, 20, rgb(0.7, 1.0, 0.6)));
    }
    if let Some(q) = db().m.classes[&class].army {
        l.add_child(&wrap(&format!("Клас додає ще воїнів: {}, {}.", unit(&q.0).name.to_lowercase(), q.1), 540.0, 20, rgb(0.7, 0.85, 1.0)));
    }
    let mut f = hb(20);
    v.add_child(&f);
    f.add_child(&hint("ui_accept", "Взяти загін або лишити", 19).0);
    f.add_child(&hint("army", "Рушати", 19).0);
    f.add_child(&spacer());
    let c = ch.clone();
    let mut go = button("Рушати", 190.0, move || c.send(First::Go));
    f.add_child(&go);
    let c = ch.clone();
    f.add_child(&button("Назад", 150.0, move || c.send(First::Back)));
    let c = ch.clone();
    w.alt(move || c.send(First::Go));
    lore_key(&w);
    bs[on.first().copied().unwrap_or(0)].grab_focus();
    let ok = loop {
        cnt.set_text(&format!("Обрано {} із 3", on.len()));
        go.set_disabled(on.len() != 3);
        for (i, b) in bs.iter_mut().enumerate() {
            picked(b, on.contains(&i), 4.0);
            b.set_modulate(if on.contains(&i) { Color::WHITE } else { rgba(1.0, 1.0, 1.0, 0.62) });
        }
        match ch.recv().await {
            First::Look(i) => view.show(list[i].0, list[i].1, false),
            First::Flip(i) => {
                if let Some(k) = on.iter().position(|q| *q == i) {
                    on.remove(k);
                } else {
                    if on.len() >= 3 {
                        on.remove(0);
                    }
                    on.push(i);
                }
                snd::play("cloth", 0.5);
            }
            First::Go if on.len() == 3 => break true,
            First::Go => {
                snd::play("error", 0.5);
                toast("Обери рівно три загони");
            }
            First::Back => break false,
        }
    };
    w.close();
    if ok {
        let l: Vec<(Id, i32)> = on.iter().map(|i| list[*i]).collect();
        g::start_with(&hero, &class, &l);
        gm().diff = diff;
    }
    ok
}
async fn choose_hero(again: bool) -> bool {
    let mut w = Win::open(0.8);
    let mut v = w.center(1200.0);
    let ch: Chan<Pick> = Chan::new();
    v.add_child(&title("Хто поведе Сьому заставу?", 34, GOLD));
    let mut h = hb(18);
    v.add_child(&h);
    let mut l = vb(8);
    h.add_child(&l);
    let mut hb_: Vec<(Id, Gd<Button>)> = vec![];
    for (id, d) in &db().m.heroes {
        let (b, mut q) = still_button(300.0, 84.0, 10);
        q.add_child(&painted(&format!("hr_{id}"), &db().m.acts[&d.act].icon, 64.0, d.hair_col.lightened(0.35)));
        let mut t = vb(-2);
        t.set_alignment(AlignmentMode::CENTER);
        pass(&t);
        q.add_child(&t);
        // ім'я кожної, а не вже обраної
        let mut n = title("", 24, TEXT);
        n.set_text(&format!("{} {}", d.name, d.last));
        t.add_child(&n);
        t.add_child(&label(&d.title, 17, DIM));
        send(&b, "focus_entered", &ch, Pick::Hero(*id));
        now_on(&b, "focus_entered", || snd::play("move", 0.25));
        l.add_child(&b);
        hb_.push((*id, b));
    }
    l.add_child(&strong("Клас", 21, GOLD));
    let mut cb: Vec<(Id, Gd<Button>)> = vec![];
    let mut cr = hb(8);
    l.add_child(&cr);
    for id in db().m.classes.keys() {
        let mut b = Button::new_alloc();
        min_size(&b, 54.0, 60.0);
        let i = class_pic(id, 0.0);
        b.add_child(&i);
        dock(&i, LayoutPreset::FULL_RECT, 5);
        now_on(&b, "focus_entered", || snd::play("move", 0.25));
        send(&b, "focus_entered", &ch, Pick::Class(*id));
        cr.add_child(&b);
        b.set_name(id.s());
        cb.push((*id, b));
    }
    l.add_child(&strong("Складність", 21, GOLD));
    let mut db_: Vec<Gd<Button>> = vec![];
    let mut dr = hb(8);
    l.add_child(&dr);
    for (i, q) in db::HARD.iter().enumerate() {
        let c = ch.clone();
        let b = button(q.0, 94.0, move || c.send(Pick::Diff(i as i32)));
        dr.add_child(&b);
        db_.push(b);
    }
    let mut diff = if again { g().diff } else { 1 };
    let mut view = HeroView::new(330.0, 560.0);
    h.add_child(&view.node);
    let mut info = vb(8);
    min_size(&info, 490.0, 560.0);
    h.add_child(&info);
    let mut f = hb(20);
    v.add_child(&f);
    f.add_child(&hint("army", "Далі", 19).0);
    f.add_child(&hint("b_def", "", 19).0);
    f.add_child(&hint("b_abil", "Змінити клас", 19).0);
    f.add_child(&spacer());
    let c = ch.clone();
    f.add_child(&button("Далі: військо", 220.0, move || c.send(Pick::Go)));
    let c = ch.clone();
    f.add_child(&button("Назад", 150.0, move || c.send(Pick::Back)));
    let c = ch.clone();
    w.alt(move || c.send(Pick::Go));
    let turn: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let ids: Vec<Id> = db().m.classes.keys().copied().collect();
    for (k, d) in [("b_def", db().m.classes.len() - 1), ("b_abil", 1)] {
        let (c, t, ids) = (ch.clone(), turn.clone(), ids.clone());
        w.key(k, move || {
            t.set((t.get() + d) % ids.len());
            c.send(Pick::Class(ids[t.get()]));
        });
    }
    let (mut hero, mut class): (Id, Id) = if again { (g().hero, g().class) } else { ("yaryna".into(), "warrior".into()) };
    let mut shown: Option<Id> = None;
    hb_.iter_mut().find(|q| q.0 == hero).unwrap().1.grab_focus();
    turn.set(ids.iter().position(|q| *q == class).unwrap_or(0));
    let ok = loop {
        g::start_as(&hero, &class);
        gm().diff = diff;
        for (i, b) in db_.iter_mut().enumerate() {
            picked(b, i as i32 == diff, 6.0);
        }
        if shown != Some(hero) {
            shown = Some(hero);
            view.redress(false);
        }
        for (id, b) in &mut hb_ {
            picked(b, *id == hero, 6.0);
        }
        for (id, b) in &mut cb {
            picked(b, *id == class, 6.0);
        }
        clear_kids(&info);
        let (d, c) = (&db().m.heroes[&hero], &db().m.classes[&class]);
        let a = &db().m.acts[&d.act];
        info.add_child(&title(&g::hero_name(), 32, GOLD));
        info.add_child(&strong(&d.title, 20, DIM));
        info.add_child(&wrap(&d.bio, 490.0, 21, TEXT));
        info.add_child(&wrap(&format!("Перевага: {}", d.perk), 490.0, 20, TEXT));
        let mut q = hb(10);
        info.add_child(&q);
        q.add_child(&act_pic(&d.act, 56.0, GOLD));
        let mut t = vb(0);
        q.add_child(&t);
        t.add_child(&strong(&format!("Бойова навичка: {}", a.name), 20, GOLD));
        t.add_child(&wrap(&a.text, 430.0, 18, DIM));
        let mut q = hb(10);
        info.add_child(&q);
        q.add_child(&class_pic(&class, 56.0));
        let mut t = vb(0);
        q.add_child(&t);
        t.add_child(&strong(&format!("Клас: {}", c.name), 20, rgb(0.7, 0.85, 1.0)));
        t.add_child(&wrap(&c.text, 430.0, 18, DIM));
        info.add_child(&strong("Перше військо", 20, TEXT));
        let mut r = hb(8);
        info.add_child(&r);
        for s in &g().army {
            let mut p = vb(0);
            p.add_child(&card(&s.0, s.1, 60.0, false));
            let mut n = wrap(&unit(&s.0).name, 91.0, 16, DIM);
            center(&mut n);
            p.add_child(&n);
            r.add_child(&p);
        }
        match ch.recv().await {
            Pick::Hero(i) => hero = i,
            Pick::Class(i) => {
                class = i;
                turn.set(ids.iter().position(|q| *q == i).unwrap());
            }
            Pick::Diff(i) => diff = i,
            Pick::Go => break true,
            Pick::Back => break false,
        }
    };
    w.close();
    ok
}

// ---------- карта ----------
/// Скільки метрів видно на карті околиць.
const NEARBY: f32 = 330.0;
fn paint_map(o: &mut Gd<Control>, sel: Option<usize>, near: bool, tex: &Gd<Texture2D>) {
    let w = world::w();
    let pl = player::p();
    let half = crate::terrain::half();
    let span = if near { NEARBY } else { half * 2.0 };
    let lim = half - span * 0.5;
    let mid = if near { v2(pl.pos().x.clamp(-lim, lim), pl.pos().z.clamp(-lim, lim)) } else { Vector2::ZERO };
    let k = 640.0 / span;
    let pt = |x: f32, z: f32| (v2(x, z) - mid) * k + v2(320.0, 320.0);
    let inside = |p: Vector2| p.x > 6.0 && p.y > 6.0 && p.x < 634.0 && p.y < 634.0;
    let from = v2(mid.x - span * 0.5 + half, mid.y - span * 0.5 + half) * (512.0 / half);
    o.draw_texture_rect_region(tex, Rect2::new(Vector2::ZERO, v2(640.0, 640.0)), Rect2::new(from, v2(span, span) * (512.0 / half)));
    let (fh, fb) = (head(), bold());
    let tag = |o: &mut Gd<Control>, p: Vector2, t: &str, c: Color, s: i32| {
        if !inside(p) {
            return;
        }
        let p = p + v2(-110.0, 0.0);
        o.draw_string_outline_ex(&fh, p, t).alignment(HorizontalAlignment::CENTER).width(220.0).font_size(s).size(7).modulate(rgba(0.08, 0.05, 0.03, 0.9)).done();
        o.draw_string_ex(&fh, p, t).alignment(HorizontalAlignment::CENTER).width(220.0).font_size(s).modulate(c).done();
    };
    let badge = |o: &mut Gd<Control>, p: Vector2, r: f32, t: &str, c: Color| {
        if !inside(p) {
            return;
        }
        o.draw_circle(p, r, rgba(0.08, 0.05, 0.04, 0.95));
        o.draw_arc_ex(p, r, 0.0, TAU, 24, c).width(2.2).antialiased(true).done();
        o.draw_string_ex(&fb, p + v2(-12.0, r * 0.52), t).alignment(HorizontalAlignment::CENTER).width(24.0).font_size((r * 1.6) as i32).modulate(c).done();
    };
    let t = &w.def.town;
    tag(o, pt(t.x, t.z), &t.name, TEXT, if near { 24 } else { 20 });
    let seen = |id: &str| g().seen.iter().any(|q| *q == *id);
    for (i, p) in w.def.pois.iter().enumerate() {
        if !seen(&crate::far::poi_key(w.land, i)) {
            continue;
        }
        let q = pt(p.x, p.z);
        let r = if near { 10.0 } else { 7.0 };
        match p.kind.s() {
            "hamlet" => {
                badge(o, q, r, "Х", rgb(1.0, 0.85, 0.6));
                tag(o, q + v2(0.0, r + 15.0), &p.name, TEXT, if near { 18 } else { 15 });
            }
            "shrine" => badge(o, q, r, if g::found(&crate::far::poi_key(w.land, i)) { "·" } else { "+" }, rgb(1.0, 0.9, 0.55)),
            "altar" => {
                let left = !g::found(&crate::far::poi_key(w.land, i));
                badge(o, q, r + 2.0, if left { "В" } else { "·" }, if left { rgb(0.85, 0.65, 1.0) } else { DIM });
                if near {
                    tag(o, q + v2(0.0, r + 18.0), &p.name, rgb(0.9, 0.78, 1.0), 16);
                }
            }
            "school" => {
                badge(o, q, r + 1.0, "Ш", rgb(0.6, 0.75, 1.0));
                tag(o, q + v2(0.0, r + 16.0), &p.name, rgb(0.75, 0.85, 1.0), if near { 18 } else { 15 });
            }
            "well" if near => badge(o, q, 8.0, "о", rgb(0.55, 0.8, 1.0)),
            _ => {}
        }
    }
    let mine = g::power();
    for (id, s) in w.sites.iter().filter(|(id, _)| **id != "drill") {
        let b = db::battle(id);
        if (b.again || id.starts_with("a_")) && !seen(id) || id.starts_with("q_") && !s.live {
            continue;
        }
        let p = pt(s.pos.x, s.pos.z);
        let c = if s.live { db::rating(mine, b.might(g().diff)).1 } else { rgb(0.55, 0.8, 0.45) };
        let r = if near { 12.0 } else if b.again { 6.0 } else { 9.0 };
        badge(o, p, r, if s.live { "×" } else { "+" }, c);
        if near || !b.again && !b.night {
            tag(o, p + v2(0.0, r + 16.0), &b.name, c, if near { 18 } else { 14 });
        }
    }
    for (k, d) in w.def.stones.iter().enumerate() {
        let p = pt(d.x, d.z);
        if !inside(p) {
            continue;
        }
        let lit = g().stones.contains(&(k as i32 + w.def.stone_base));
        let c = if lit { rgb(0.45, 0.85, 1.0) } else { rgb(0.55, 0.55, 0.55) };
        let r = if near { 1.0 } else { 0.65 };
        o.draw_colored_polygon(&PackedVector2Array::from([p + v2(0.0, -12.0) * r, p + v2(8.0, 0.0) * r, p + v2(0.0, 12.0) * r, p + v2(-8.0, 0.0) * r]), c);
        if sel == Some(k) {
            o.draw_arc_ex(p, 17.0, 0.0, TAU, 32, Color::WHITE).width(3.0).antialiased(true).done();
        }
    }
    // скрині, які бачила, але не відкрила
    for u in &w.uses {
        if near && matches!(u.act, world::Act::Dice) && inside(pt(u.pos.x, u.pos.z)) {
            badge(o, pt(u.pos.x, u.pos.z), 10.0, "Ж", rgb(0.95, 0.88, 0.7));
        }
        if let world::Act::Box { key, .. } = &u.act {
            let p = pt(u.pos.x, u.pos.z);
            if !g::found(key) && inside(p) && seen(&crate::far::box_seen(key)) {
                let r = if near { 6.0 } else { 4.0 };
                o.draw_rect(Rect2::new(p - v2(r, r), v2(r * 2.0, r * 2.0)), rgba(0.08, 0.05, 0.04, 0.95));
                o.draw_rect(Rect2::new(p - v2(r - 1.5, r - 1.5), v2(r * 2.0 - 3.0, r * 2.0 - 3.0)), rgb(1.0, 0.75, 0.3));
            }
        }
    }
    let goals = w.goals();
    for q in w.side_marks().into_iter().filter(|q| !goals.iter().any(|g| dist2(g.pos.x, g.pos.z, q.x, q.z) < 2.0)) {
        badge(o, pt(q.x, q.z), if near { 11.0 } else { 8.0 }, "?", rgb(0.6, 0.85, 1.0));
    }
    let mut goals = goals;
    goals.sort_by_key(|q| (q.main, q.aim == world::Aim::Give, q.aim != world::Aim::Later));
    for q in &goals {
        crate::hud::sign(o, pt(q.pos.x, q.pos.z), if q.aim == world::Aim::Later { 8.0 } else if near { 14.0 } else { 11.0 }, q.aim, q.main);
    }
    let p = pt(pl.pos().x, pl.pos().z);
    let f = v2(-pl.yaw.sin(), -pl.yaw.cos());
    let s = v2(f.y, -f.x);
    o.draw_colored_polygon(&PackedVector2Array::from([p + f * 17.0, p - f * 9.0 + s * 10.0, p - f * 4.0, p - f * 9.0 - s * 10.0]), Color::WHITE);
}
pub async fn map() {
    crate::teach::first("map").await;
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
    let tex = world::wm().map();
    let o = gap(0.0, 0.0);
    m.add_child(&o);
    fill(&o);
    m.set_clip_contents(true);
    let sel: Rc<Cell<Option<usize>>> = Rc::default();
    let near: Rc<Cell<bool>> = Rc::new(Cell::new(true));
    let (mut oc, sc, nc) = (o.clone(), sel.clone(), near.clone());
    now_on(&o, "draw", move || paint_map(&mut oc, sc.get(), nc.get(), &tex));
    let mut s = vb(8);
    min_size(&s, 390.0, 0.0);
    h.add_child(&s);
    let def = world::w().def;
    s.add_child(&title(&def.title, 28, GOLD));
    let flip = {
        let (n, mut o) = (near.clone(), o.clone());
        move || {
            n.set(!n.get());
            snd::play("page", 0.5);
            o.queue_redraw();
        }
    };
    let flip = Rc::new(RefCell::new(flip));
    for k in ["b_abil", "b_def", "army"] {
        let f = flip.clone();
        w.key(k, move || (f.borrow_mut())());
    }
    s.add_child(&hint("b_abil", "Околиці або вся земля", 19).0);
    s.add_child(&wrap("Камені мандрів: доторкнися до каменя в дорозі, і сюди можна буде повертатися за мить.", 390.0, 18, DIM));
    let mut list = vb(5);
    expand(&list);
    // найближчий із побачених хуторів: кого там наймають
    let ham = {
        let (w, me) = (world::w(), crate::player::p().pos());
        def.pois.iter().enumerate().filter(|(i, q)| q.kind == "hamlet" && g().seen.contains(&crate::far::poi_key(w.land, *i))).map(|(_, q)| q).min_by(|a, b| dist2(a.x, a.z, me.x, me.z).total_cmp(&dist2(b.x, b.z, me.x, me.z)))
    };
    let less = if ham.is_some() { 150.0 } else { 0.0 };
    scroll(&mut s, 390.0, if g::side_list().is_empty() { 390.0 } else { 240.0 } - less).add_child(&list);
    for (k, d) in def.stones.iter().enumerate() {
        let lit = g().stones.contains(&(k as i32 + def.stone_base));
        if !lit {
            continue;
        }
        let c = ch.clone();
        let b = button(&d.name, 370.0, move || c.send(Some(k)));
        let (sc, mut oc) = (sel.clone(), o.clone());
        now_on(&b, "focus_entered", move || {
            sc.set(Some(k));
            oc.queue_redraw();
        });
        list.add_child(&b);
    }
    let lit = def.stones.iter().enumerate().filter(|(k, _)| g().stones.contains(&(*k as i32 + def.stone_base))).count();
    if let Some(q) = ham {
        s.add_child(&strong(&format!("Наймають: {}", q.name), 19, rgb(1.0, 0.85, 0.6)));
        let mut gr = grid(9, 4, 4);
        s.add_child(&gr);
        for id in &crate::far::mine(crate::far::recruits(q.key.split('|').nth(1).unwrap_or(""))) {
            gr.add_child(&pic(id, 38.0));
        }
    }
    for (d, t) in g::side_list().into_iter().take(3) {
        s.add_child(&strong(&d.name, 19, rgb(0.75, 0.9, 1.0)));
        let back = if g::side_ready(d) || d.by.is_some() { String::new() } else { format!("\nЗдати: {}", g::giver(d)) };
        s.add_child(&wrap(&format!("{t}{back}"), 390.0, 17, DIM));
    }
    let n = (0..def.finds.len()).filter(|i| g::found(&format!("{}{i}", def.pref)) && !world::loot(&def.finds[*i].kind)).count();
    s.add_child(&wrap("! взяти завдання, зелена галочка здати, тьмяна галочка здати потім. Колір × каже, чи ворог по силі: зелений легкий, червоний смертельний. Х хутір, Ж гра в кості, Ш школа чарів, В вівтар, + святилище, о криниця, квадрат скриня", 390.0, 16, DIM));
    s.add_child(&label(&format!("Каменів знайдено: {lit} із {}    Записок: {n} із {}", def.stones.len(), def.finds.iter().filter(|f| !world::loot(&f.kind)).count()), 18, GOLD));
    s.add_child(&space_down());
    let c = ch.clone();
    s.add_child(&button("Закрити", 390.0, move || c.send(None)));
    focus(&s);
    let r = ch.recv().await;
    w.close();
    if let Some(k) = r {
        game::travel(k);
    }
}

// ---------- підсумок бою ----------
/// Повертає `true`, якщо гравець хоче спробувати ще раз.
#[allow(clippy::too_many_arguments)]
pub async fn result(win: bool, id: Id, lost: &[Squad], back: &[(Id, i32)], hurt: &[(Id, i32)], up: &[(Id, i32)], gold: i32, xp: i32, first: bool) -> bool {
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
        add(label(&format!("Золото +{gold}        Досвід +{xp}"), 27, TEXT));
    } else {
        add(title("Стрій розбито", 46, rgb(1.0, 0.45, 0.35)));
        add(wrap("Ярина сурмить відступ. Військо повертається таким, яким було перед боєм. Поразка теж учить: досвід +40. Громада зібрала 100 золота. Можна спробувати ще раз або найняти більше воїнів у Вільшанці.", 700.0, 23, TEXT));
    }
    if win {
        if first && b.gems > 0 {
            let mut l = strong(&format!("Рунні кристали: +{}", b.gems), 21, rgb(0.6, 0.85, 1.0));
            center(&mut l);
            v.add_child(&l);
        }
        if let Some(l) = b.loot.as_ref().filter(|_| first) {
            let mut h = hb(10);
            h.set_alignment(AlignmentMode::CENTER);
            v.add_child(&h);
            let c = db::rarity(l).col;
            h.add_child(&item_pic(l, 44.0));
            h.add_child(&title(&format!("{} ({})", item(l).name, db::stat_text(&item(l).stats)), 24, c));
            let mut t = wrap(&item(l).perk, 700.0, 19, rgb(0.75, 1.0, 0.7));
            center(&mut t);
            v.add_child(&t);
        }
        let mut hd = label(if lost.is_empty() { "Без втрат" } else { "Втрати" }, 23, DIM);
        center(&mut hd);
        v.add_child(&hd);
        let mut r = hb(12);
        r.set_alignment(AlignmentMode::CENTER);
        v.add_child(&r);
        lost.iter().for_each(|a| r.add_child(&card(&a.0, a.1, 80.0, true)));
        if !back.is_empty() {
            let l: Vec<String> = back.iter().map(|q| format!("{} {}", unit(&q.0).name.to_lowercase(), q.1)).collect();
            let mut t = wrap(&format!("Перша допомога повернула: {}", l.join(", ")), 700.0, 20, rgb(0.7, 1.0, 0.6));
            center(&mut t);
            v.add_child(&t);
        }
        if !hurt.is_empty() {
            let l: Vec<String> = hurt.iter().map(|q| format!("{} {}", unit(&q.0).name.to_lowercase(), q.1)).collect();
            let mut t = wrap(&format!("Лише поранені: {}. Повернуться самі за пів дня або одразу після ночівлі в таборі", l.join(", ")), 700.0, 20, rgb(1.0, 0.85, 0.5));
            center(&mut t);
            v.add_child(&t);
        }
        for q in up {
            let mut h = starred(q.1, &format!("{}: тепер {}", unit(&q.0).name, db::RANKS[q.1 as usize].0.to_lowercase()), 21, GOLD);
            h.set_alignment(AlignmentMode::CENTER);
            v.add_child(&h);
        }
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
    say(&t, &format!("Лідерство +60, здоров'я +24, удар сильніший, і є нові очки вмінь. Вільних очок для війська й магії: {}, для героїні: {}, для класу: {}. Розподіли їх у дереві вмінь.", g().points, g().hpoints, g().kpoints)).await;
    while g::gift_due().is_some() {
        gift().await;
    }
    skills().await;
}
/// Дар присяги: один із трьох, і змінити його вже не можна.
async fn gift() {
    let Some(q) = g::gift_due() else { return };
    let row = g::gift_row(q);
    let mut w = Win::open(0.7);
    let mut v = w.center(1130.0);
    let ch: Chan<usize> = Chan::new();
    let mut t = title(&format!("Дар присяги: рівень {}", q.level), 34, GOLD);
    center(&mut t);
    v.add_child(&t);
    let mut s = wrap("Обери один із трьох. Він лишиться назавжди, решту вже не візьмеш. Третій дар має лише твій герой.", 1000.0, 20, DIM);
    center(&mut s);
    v.add_child(&s);
    let mut h = hb(18);
    h.set_alignment(AlignmentMode::CENTER);
    v.add_child(&h);
    for (k, x) in row.iter().enumerate() {
        let c = ch.clone();
        let mut b = button("", 0.0, move || c.send(k));
        min_size(&b, 350.0, 330.0);
        let mut q = vb(12);
        q.set_alignment(AlignmentMode::CENTER);
        pass(&q);
        b.add_child(&q);
        dock(&q, LayoutPreset::FULL_RECT, 18);
        let col = if k == 2 { rgb(1.0, 0.72, 0.35) } else { rgb(0.75, 0.88, 1.0) };
        let mut i = icon(&x.icon, 92.0, col);
        i.set_h_size_flags(SizeFlags::SHRINK_CENTER);
        q.add_child(&i);
        let mut n = wrap(&x.name, 310.0, 25, col);
        n.add_theme_font_override("font", &bold());
        center(&mut n);
        q.add_child(&n);
        let mut t = wrap(&g::call(&x.text), 310.0, 20, TEXT);
        center(&mut t);
        q.add_child(&t);
        if k == 2 {
            let mut o = label(&format!("Лише {}", g::hero_name()), 17, DIM);
            center(&mut o);
            q.add_child(&o);
        }
        h.add_child(&b);
    }
    focus(&h);
    let k = ch.recv().await;
    w.close();
    gm().gifts.insert(Id::new(&q.level.to_string()), k as i32);
    g::sync();
    changed();
    snd::play("magic", 1.0);
    toast(format!("Дар присяги: {}", row[k].name));
}
/// Справжній артефакт: не початкове спорядження, не річ зі старих версій і не тестова броня.
fn treasure(i: &db::Item) -> bool {
    !i.old && i.rar >= 2 && i.price > 0
}

// ---------- школа чарів ----------
#[derive(Clone, Copy)]
enum Sch {
    Look(Id),
    Buy(Id),
    Done,
}
pub async fn school(who: &str) {
    let mut w = Win::open(0.45);
    let mut v = w.center(940.0);
    let ch: Chan<Sch> = Chan::new();
    let mut top = heading(&mut v, &format!("Школа чарів: {who}"));
    let mut gd = strong("", 23, GOLD);
    top.add_child(&gd);
    let mut h = hb(18);
    v.add_child(&h);
    let mut lh = vb(0);
    h.add_child(&lh);
    let mut list = list_box(&mut lh, 480.0);
    let mut info = vb(8);
    min_size(&info, 430.0, 480.0);
    h.add_child(&info);
    let mut f = hb(24);
    v.add_child(&f);
    f.add_child(&hint("ui_accept", "Поліпшити", 19).0);
    f.add_child(&spacer());
    let c = ch.clone();
    f.add_child(&button("Готово", 160.0, move || c.send(Sch::Done)));
    let (mut at, mut rebuild) = (None::<Id>, true);
    loop {
        if std::mem::take(&mut rebuild) {
            clear_kids(&list);
            gd.set_text(&format!("Золото {}    Кристали {}", g().gold, g().gems));
            let l: Vec<Id> = g().spells.keys().copied().collect();
            let mut foc: Option<Gd<Button>> = None;
            for id in l {
                let d = db::spell(&id);
                let lv = g().spells[&id].clamp(1, 3);
                let price = g::school_price(&id);
                let (mut b, mut q) = row_button(440.0, 56.0, 7);
                q.add_child(&spell_pic(&id, 44.0));
                let n = title(&format!("{} {}", d.name, "I".repeat(lv as usize)), 21, d.col.lightened(0.25));
                expand(&n);
                q.add_child(&n);
                q.add_child(&label(&price.map_or("найвищий".into(), |p| format!("{} зол., {} кр.", p.0, p.1)), 17, DIM));
                send(&b, "focus_entered", &ch, Sch::Look(id));
                send(&b, "pressed", &ch, Sch::Buy(id));
                if price.is_none_or(|p| g().gold < p.0 || g().gems < p.1) {
                    b.set_modulate(rgba(1.0, 1.0, 1.0, 0.6));
                }
                list.add_child(&b);
                if foc.is_none() || at == Some(id) {
                    foc = Some(b);
                }
            }
            if let Some(mut b) = foc {
                b.grab_focus();
            }
        }
        match ch.recv().await {
            Sch::Done => break,
            Sch::Look(id) => {
                clear_kids(&info);
                let d = db::spell(&id);
                let lv = g().spells[&id].clamp(1, 3) as usize;
                let mut i = spell_pic(&id, 84.0);
                i.set_h_size_flags(SizeFlags::SHRINK_BEGIN);
                info.add_child(&i);
                info.add_child(&title(&d.name, 26, d.col.lightened(0.2)));
                info.add_child(&label(&format!("Стихія: {}", d.school), 18, DIM));
                for k in 1..=3 {
                    let t = d.text.replace("%d", &d.power[k - 1].to_string()).replace("%%", "%");
                    let c = if k == lv { TEXT } else if k == lv + 1 { rgb(0.7, 1.0, 0.6) } else { DIM };
                    info.add_child(&strong(&format!("Рівень {}{}, мана {}", "I".repeat(k), if k == lv { " (зараз)" } else { "" }, d.cost[k - 1]), 18, c));
                    info.add_child(&wrap(&t, 420.0, 17, c));
                }
                info.add_child(&wrap("Кристали лежать у скринях і на землі, їх дають за перші перемоги над сильними ворогами. Рунна вежа на заставі здешевлює навчання.", 420.0, 16, DIM));
            }
            Sch::Buy(id) => {
                let Some((gold, gems)) = g::school_price(&id) else {
                    snd::play("error", 0.6);
                    toast("Вищого рівня вже немає");
                    continue;
                };
                if g::school(id) {
                    snd::play("magic", 1.0);
                    toast(format!("{}: рівень {}", db::spell(&id).name, "I".repeat(g().spells[&id] as usize)));
                    at = Some(id);
                    rebuild = true;
                } else {
                    snd::play("error", 0.6);
                    toast(if g().gems < gems { format!("Бракує кристалів: треба {gems}") } else { format!("Бракує золота: треба {gold}") });
                }
            }
        }
    }
    w.close();
}

// ---------- налаштування й довідка ----------
pub async fn settings() {
    settings_free().await;
}
/// Налаштування. Відповідь `true`: гравець натиснув «Я застряг» і його вже повернуто на стежку.
pub async fn settings_free() -> bool {
    let mut w = Win::open(0.6);
    let mut v = w.center(1150.0);
    let ch: Chan<bool> = Chan::new();
    v.add_child(&title("Налаштування", 34, GOLD));
    let mut gr = grid(4, 20, 8);
    v.add_child(&gr);
    type Get = fn(&mut g::Cfg) -> &mut f32;
    let sl: [(&str, Get, f32, f32); 4] = [("Музика", |c| &mut c.music, 0.0, 1.0), ("Звуки", |c| &mut c.sfx, 0.0, 1.0), ("Голоси", |c| &mut c.voice, 0.0, 1.0), ("Чутливість камери", |c| &mut c.sens, 0.4, 2.0)];
    for (t, f, a, b) in sl {
        gr.add_child(&label(t, 22, TEXT));
        let mut s = HSlider::new_alloc();
        s.set_min(a as f64);
        s.set_max(b as f64);
        s.set_step(0.05);
        s.set_value(*f(&mut cfg_mut()) as f64);
        min_size(&s, 300.0, 32.0);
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
    let read = move |k: usize| -> String {
        match k {
            0 => names[cfg().quality.clamp(0, 2) as usize].into(),
            1 => yes(cfg().full).into(),
            2 => match cfg().fps {
                0 => format!("Як екран: {}, зараз {}", game::hertz(), game::real_fps()),
                n => format!("{n}, зараз {}", game::real_fps()),
            },
            3 => yes(cfg().invert).into(),
            4 => yes(cfg().tips).into(),
            5 => ["Вимкнено", "Прості", "Повні"][cfg().shadows.clamp(0, 2) as usize].into(),
            8 => yes(cfg().weather).into(),
            6 => ["Легкі", "Звичайні", "Чіткі"][cfg().tex.clamp(0, 2) as usize].into(),
            9 => yes(cfg().cine).into(),
            10 => yes(cfg().auto).into(),
            11 => yes(cfg().meter).into(),
            12 => ["Звичайний", "Більший", "Великий"][cfg().text.clamp(0, 2) as usize].into(),
            13 => ["Звичайні", "Червоно-зелені 1", "Червоно-зелені 2", "Синьо-жовті"][cfg().hues.clamp(0, 3) as usize].into(),
            14 => yes(cfg().rumble).into(),
            15 => yes(cfg().helm).into(),
            _ => db::HARD[g().diff.clamp(0, 2) as usize].0.into(),
        }
    };
    // складність змінюється лише в самій грі
    let play = crate::player::ready();
    // графіка стоїть поруч: загальна, тіні, текстури
    for (k, t) in [(0, "Графіка"), (5, "Тіні"), (6, "Текстури"), (8, "Погода"), (1, "На весь екран"), (2, "Частота кадрів"), (3, "Інвертувати камеру"), (4, "Підказки"), (9, "Кіно в бою"), (10, "Автографіка"), (11, "Показник кадрів"), (12, "Розмір тексту"), (13, "Кольори для зору"), (14, "Вібрація геймпада"), (15, "Показувати шолом"), (7, "Складність боїв")].into_iter().filter(|q| q.0 != 7 || play) {
        gr.add_child(&label(t, 22, TEXT));
        let me: Rc<RefCell<Option<Gd<Button>>>> = Rc::default();
        let m = me.clone();
        let b = button(&read(k), 300.0, move || {
            if k == 7 {
                let mut s = gm();
                s.diff = (s.diff + 1) % 3;
            } else {
                let mut c = cfg_mut();
                match k {
                    0 => c.quality = (c.quality + 1) % 3,
                    1 => c.full = !c.full,
                    2 => {
                        c.fps = match c.fps {
                            0 => 30,
                            30 => 40,
                            40 => 60,
                            _ => 0,
                        }
                    }
                    3 => c.invert = !c.invert,
                    5 => c.shadows = (c.shadows + 1) % 3,
                    6 => c.tex = (c.tex + 1) % 3,
                    8 => c.weather = !c.weather,
                    9 => c.cine = !c.cine,
                    10 => c.auto = !c.auto,
                    11 => c.meter = !c.meter,
                    12 => c.text = (c.text + 1) % 3,
                    13 => c.hues = (c.hues + 1) % 4,
                    14 => c.rumble = !c.rumble,
                    15 => c.helm = !c.helm,
                    _ => c.tips = !c.tips,
                }
            }
            // власний вибір важить більше: автографіка починає спочатку
            if [0, 5, 10].contains(&k) {
                g::set_ease(0);
            }
            if [0, 5, 6, 10].contains(&k) && world::ready() {
                world::wm().quality();
            }
            match k {
                12 => resize_all(),
                13 => game::apply_hues(),
                14 => crate::inp::rumble(0.6, 0.8, 0.35),
                15 => g::dressed(),
                _ => {}
            }
            if k == 1 {
                game::apply_window();
            }
            if k == 2 {
                game::apply_fps();
            }
            if let Some(b) = m.borrow_mut().as_mut() {
                b.set_text(&read(k));
            }
        });
        *me.borrow_mut() = Some(b.clone());
        gr.add_child(&b);
        if k == 2 {
            // справжня кількість кадрів оновлюється на очах
            let mut b = b.clone();
            crate::rt::spawn(async move {
                loop {
                    crate::rt::sleep(0.5).await;
                    if !b.is_instance_valid() {
                        return;
                    }
                    b.set_text(&read(k));
                }
            });
        }
    }
    let mut n = wrap("Автографіка сама спрощує картинку, коли кадрів замало. На Steam Deck межа в меню «…» самої консолі головніша: якщо там стоїть 30, гра не дасть 60.", 650.0, 18, DIM);
    center(&mut n);
    v.add_child(&n);
    let mut low = hb(20);
    v.add_child(&low);
    // у меню й посеред бою повертатися нікуди
    if play && !crate::battle::on_field() {
        let c = ch.clone();
        let mut b = button("Я застряг: повернути на стежку", 0.0, move || c.send(true));
        b.set_h_size_flags(SizeFlags::EXPAND_FILL);
        low.add_child(&b);
    }
    let c = ch.clone();
    let mut b = button("Готово", 0.0, move || c.send(false));
    b.set_h_size_flags(SizeFlags::EXPAND_FILL);
    low.add_child(&b);
    focus(&gr);
    let stuck = ch.recv().await;
    g::save_cfg();
    w.close();
    if stuck {
        crate::player::pm().unstick();
        snd::play("magic", 0.6);
        toast("Тебе повернуто на стежку. Якщо й тут не вибратися, натисни ще раз.");
    }
    stuck
}
#[derive(Clone, Copy, PartialEq)]
pub enum Pause {
    Back,
    Save,
    Settings,
    Help,
    Mates,
    Pet,
    /// Вигляд коня і вбрання звірів.
    Dress,
    Deeds,
    Menu,
}
pub async fn pause(can_save: bool) -> Pause {
    let mut w = Win::open(0.6);
    let mut v = w.center(420.0);
    let ch: Chan<Pause> = Chan::new();
    let mut t = title("Пауза", 34, GOLD);
    center(&mut t);
    v.add_child(&t);
    for (t, p) in [("Продовжити", Pause::Back), ("Зберегти гру", Pause::Save), ("Супутники", Pause::Mates), ("Помічник", Pause::Pet), ("Кінь і вбрання", Pause::Dress), ("Літопис", Pause::Deeds), ("Налаштування", Pause::Settings), ("Керування", Pause::Help), ("Вийти в меню", Pause::Menu)] {
        if !matches!(p, Pause::Save | Pause::Mates | Pause::Pet | Pause::Dress | Pause::Deeds) || can_save {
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
    let mut gr = grid(3, 34, 4);
    v.add_child(&gr);
    for (i, q) in [
        ["Дія", "Steam Deck / геймпад", "Клавіатура й миша"],
        ["Рух, камера", "Лівий і правий стіки", "WASD, миша"],
        ["Швидше", "RT", "Shift"],
        ["Сісти на коня, спішитися", "Y", "F"],
        ["Взаємодія", "A", "E"],
        ["Військо", "X", "Tab"],
        ["Карта, вміння, спорядження", "Select, хрестовина вгору, вниз", "M, K, U"],
        ["Літопис: вороги, медалі, поради", "Хрестовина ліворуч", "J"],
        ["Вкладки у вікнах", "LB, RB", "F, V"],
        ["Меню", "Start", "Esc"],
        ["Бій: вибір гекса", "Лівий стік або хрестовина", "Миша"],
        ["Бій: хід, атака", "A", "Ліва кнопка"],
        ["Бій: уміння загону", "RB", "V"],
        ["Бій: книга заклять", "X", "C"],
        ["Бій: чекати, захист", "Y, LB", "Пробіл, F"],
        ["Бій: огляд загону", "Select", "T"],
        ["Бій: з якого боку бити", "LT", "R або положення миші"],
        ["Бій: автобій, швидкість", "Натиснути правий стік, RT", "B, X"],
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
// ---------- застава й супутники ----------
#[derive(Clone, Copy)]
enum Keep {
    Look(usize),
    Build,
    Go(i32),
}
/// Вікно застави: що збудовано, що дасть наступний рівень. Повертає, куди далі.
pub async fn outpost() -> i32 {
    crate::teach::first("keep").await;
    let mut w = Win::open(0.45);
    let mut v = w.center(1080.0);
    let ch: Chan<Keep> = Chan::new();
    let mut top = heading(&mut v, "Сьома застава");
    let mut gd = strong("", 23, GOLD);
    top.add_child(&gd);
    let mut h = hb(18);
    v.add_child(&h);
    let mut l = vb(6);
    h.add_child(&l);
    let mut info = vb(8);
    min_size(&info, 540.0, 470.0);
    h.add_child(&info);
    let mut f = hb(12);
    v.add_child(&f);
    let c = ch.clone();
    let mut hire = button("Найняти військо", 0.0, move || c.send(Keep::Go(1)));
    f.add_child(&hire);
    for (t, n) in [("Крам і сувої", 2), ("Супутники", 3)] {
        let c = ch.clone();
        f.add_child(&button(t, 0.0, move || c.send(Keep::Go(n))));
    }
    let c = ch.clone();
    let mut till = button("", 0.0, move || c.send(Keep::Go(9)));
    f.add_child(&till);
    f.add_child(&spacer());
    let c = ch.clone();
    f.add_child(&button("Закрити", 150.0, move || c.send(Keep::Go(0))));
    let ids: Vec<Id> = db().c.keep.keys().copied().collect();
    let mut at = 0usize;
    let mut rebuild = true;
    let r = loop {
        if std::mem::take(&mut rebuild) {
            gd.set_text(&format!("Золото {}", g().gold));
            hire.set_disabled(g::keep_hire().is_empty());
            till.set_visible(g::keep("store") > 0);
            till.set_text(&format!("Забрати з комори · {}", g::till()));
            clear_kids(&l);
            for (i, id) in ids.iter().enumerate() {
                let d = &db().c.keep[id];
                let n = g::keep(id);
                let (mut b, mut q) = row_button(440.0, 60.0, 8);
                q.add_child(&won_pic(&format!("kp_{id}"), &d.icon, n > 0, 46.0));
                let t = title(&d.name, 22, if n > 0 { TEXT } else { DIM });
                expand(&t);
                q.add_child(&t);
                q.add_child(&strong(&if n == 0 { "не збудовано".into() } else { format!("рівень {n} із 3") }, 18, if n > 0 { GOLD } else { DIM }));
                send(&b, "focus_entered", &ch, Keep::Look(i));
                send(&b, "pressed", &ch, Keep::Build);
                l.add_child(&b);
                if i == at {
                    b.grab_focus();
                }
            }
        }
        match ch.recv().await {
            Keep::Look(i) => {
                at = i;
                clear_kids(&info);
                let d = &db().c.keep[&ids[i]];
                let n = g::keep(&ids[i]) as usize;
                let mut hd = hb(14);
                info.add_child(&hd);
                hd.add_child(&painted(&format!("kp_{}", ids[i]), &d.icon, 72.0, GOLD));
                hd.add_child(&title(&d.name, 30, GOLD));
                for (k, q) in d.levels.iter().enumerate() {
                    let c = if k < n { TEXT } else { DIM };
                    info.add_child(&strong(&format!("Рівень {}{}", k + 1, if k < n { ": збудовано".into() } else { format!(": {} золота", q.cost) }), 20, if k < n { rgb(0.6, 1.0, 0.55) } else if k == n { GOLD } else { DIM }));
                    info.add_child(&wrap(&q.text, 530.0, 20, c));
                }
                if let Some(q) = d.levels.get(n) {
                    let c = ch.clone();
                    let mut b = button(&format!("{} · {}", if n == 0 { "Збудувати" } else { "Поліпшити" }, q.cost), 300.0, move || c.send(Keep::Build));
                    b.set_focus_mode(FocusMode::NONE);
                    b.set_disabled(g().gold < q.cost);
                    shrink(&b, false);
                    info.add_child(&b);
                } else {
                    info.add_child(&strong("Краще вже не буває", 20, GOLD));
                }
            }
            Keep::Build => {
                let id = ids[at];
                if g::build(id) {
                    crate::world::wm().raise(id);
                    snd::pitched("wood", 1.0, 0.8);
                    snd::play("ok", 0.8);
                    toast(format!("{}: рівень {}", db().c.keep[&id].name, g::keep(&id)));
                    let n = g::keep(&id);
                    let new: Vec<&str> = db().c.hire.iter().filter(|q| q.0 == id && q.1 == n).flat_map(|q| q.2.iter().map(|u| unit(u).name.as_str())).collect();
                    if !new.is_empty() {
                        toast(format!("Тепер наймаються тут: {}", new.join(", ")));
                    }
                    rebuild = true;
                } else {
                    snd::play("error", 0.6);
                    toast(if g::keep(&id) >= 3 { "Будівлю вже не поліпшити" } else { "Замало золота" });
                }
            }
            Keep::Go(9) => {
                let n = g::take_till();
                snd::play(if n > 0 { "coins" } else { "error" }, 0.8);
                toast(if n > 0 { format!("З комори: {n} золота") } else { "У коморі поки порожньо. Приходь завтра".into() });
                g::changed();
                rebuild = true;
            }
            Keep::Go(n) => break n,
        }
    };
    w.close();
    r
}
#[derive(Clone, Copy)]
enum Mate {
    Look(Id),
    Take,
    Talk,
    Done,
}
/// Вікно супутників. Повертає того, з ким хочуть поговорити.
pub async fn mates() -> Option<Id> {
    crate::teach::first("mates").await;
    let mut w = Win::open(0.45);
    let mut v = w.center(1080.0);
    let ch: Chan<Mate> = Chan::new();
    heading(&mut v, "Супутники");
    let mut h = hb(18);
    v.add_child(&h);
    let mut l = vb(6);
    h.add_child(&l);
    let mut info = vb(8);
    min_size(&info, 560.0, 440.0);
    h.add_child(&info);
    let mut f = hb(20);
    v.add_child(&f);
    f.add_child(&hint("ui_accept", "Взяти із собою або відпустити", 19).0);
    f.add_child(&hint("army", "Поговорити", 19).0);
    f.add_child(&spacer());
    let c = ch.clone();
    let mut done = button("Закрити", 160.0, move || c.send(Mate::Done));
    f.add_child(&done);
    let c = ch.clone();
    w.alt(move || c.send(Mate::Talk));
    let known: Vec<Id> = g().mates.clone();
    let mut at: Option<Id> = g().mate.or(known.first().copied());
    let mut rebuild = true;
    if known.is_empty() {
        info.add_child(&wrap("Поруч поки нікого. У кожній землі є хтось, хто піде за тобою, якщо допомогти. Їх позначено на компасі знаком питання.", 540.0, 22, TEXT));
    }
    let r = loop {
        if std::mem::take(&mut rebuild) {
            clear_kids(&l);
            for (id, d) in &db().c.mates {
                let have = known.contains(id);
                let (mut b, mut q) = row_button(440.0, 74.0, 6);
                if have {
                    q.add_child(&pic(&format!("m_{id}"), 58.0));
                } else {
                    q.add_child(&icon("hood", 58.0, rgba(1.0, 1.0, 1.0, 0.2)));
                }
                let mut t = vb(-2);
                t.set_alignment(AlignmentMode::CENTER);
                expand(&t);
                pass(&t);
                q.add_child(&t);
                let land = &db().side.iter().find(|s| s.id == d.quests[0]).unwrap().land;
                t.add_child(&title(if have { &d.name } else { "Ще не зустріли" }, 22, if have { TEXT } else { DIM }));
                t.add_child(&label(&if have { d.title.clone() } else { format!("Земля: {}", db().lands[land].title) }, 17, DIM));
                if g().mate == Some(*id) {
                    q.add_child(&strong("поруч", 18, GOLD));
                }
                if have {
                    send(&b, "focus_entered", &ch, Mate::Look(*id));
                    send(&b, "pressed", &ch, Mate::Take);
                } else {
                    b.set_disabled(true);
                }
                l.add_child(&b);
                if have && at == Some(*id) {
                    b.grab_focus();
                }
            }
            if known.is_empty() {
                done.grab_focus();
            }
        }
        match ch.recv().await {
            Mate::Look(id) => {
                at = Some(id);
                clear_kids(&info);
                let d = &db().c.mates[&id];
                let full = g::mate_full(&id);
                info.add_child(&title(&d.name, 30, GOLD));
                info.add_child(&strong(&d.title, 20, DIM));
                info.add_child(&wrap(&d.bio, 550.0, 21, TEXT));
                let a = &db().m.acts[&d.act];
                // опис сили рахується для того, хто поруч; для решти на мить ставимо їх
                let was = g().mate;
                gm().mate = Some(id);
                let text = g::act_text(&d.act);
                gm().mate = was;
                let mut q = hb(10);
                info.add_child(&q);
                q.add_child(&act_pic(&d.act, 56.0, GOLD));
                let mut t = vb(0);
                q.add_child(&t);
                t.add_child(&strong(&format!("{} (раз на {} раунди)", a.name, a.cd), 20, GOLD));
                t.add_child(&wrap(&text, 480.0, 19, DIM));
                let st: Vec<(Id, i32)> = d.stats.iter().map(|(k, v)| (*k, v * if full { 2 } else { 1 })).collect();
                info.add_child(&strong(&format!("Поруч дає: {}", db::stat_text(st.iter().map(|q| (&q.0, &q.1)))), 20, rgb(0.7, 0.9, 1.0)));
                let s = db().side.iter().find(|s| s.id == d.quests[1]).unwrap();
                let t = match g::side_state(&s.id) {
                    2 => "Повна сила: особисту історію завершено.".into(),
                    1 => {
                        let (a, b) = g::side_count(s);
                        if a >= b { "Є про що поговорити!".into() } else { format!("Особиста справа: {} ({a}/{b})", s.goal) }
                    }
                    _ => "Поговори, щоб дізнатися про особисту справу. Вона подвоїть силу супутника.".to_string(),
                };
                info.add_child(&wrap(&t, 550.0, 19, if full { rgb(0.6, 1.0, 0.55) } else { DIM }));
                let mut r = hb(12);
                info.add_child(&r);
                for (t, e) in [(if g().mate == Some(id) { "Відпустити на заставу" } else { "Взяти із собою" }, Mate::Take), ("Поговорити", Mate::Talk)] {
                    let c = ch.clone();
                    let mut b = button(t, 0.0, move || c.send(e));
                    b.set_focus_mode(FocusMode::NONE);
                    r.add_child(&b);
                }
            }
            Mate::Take => {
                if let Some(id) = at {
                    let on = g().mate != Some(id);
                    crate::keep::take(on.then_some(id));
                    snd::play("cloth", 0.7);
                    toast(format!("{}: {}", db().c.mates[&id].name, if on { "іде поруч" } else { "чекатиме на заставі" }));
                    rebuild = true;
                }
            }
            Mate::Talk => {
                if at.is_some() {
                    break at;
                }
            }
            Mate::Done => break None,
        }
    };
    w.close();
    r
}
#[derive(Clone, Copy)]
enum PetEv {
    Look(Id),
    Take,
    Dress,
    Done,
}
/// Вікно помічника: рівень, вміння, вдача й заміна. Повертає true, якщо час обрати вдачу.
pub async fn pets() -> bool {
    use crate::pet;
    let mut w = Win::open(0.45);
    let mut v = w.center(1220.0);
    let ch: Chan<PetEv> = Chan::new();
    heading(&mut v, "Помічник");
    let mut h = hb(18);
    v.add_child(&h);
    let mut l = vb(6);
    h.add_child(&l);
    let mut info = vb(8);
    min_size(&info, 870.0, 615.0);
    h.add_child(&info);
    let mut f = hb(20);
    v.add_child(&f);
    f.add_child(&hint("ui_accept", "Покликати із собою", 19).0);
    f.add_child(&spacer());
    let c = ch.clone();
    f.add_child(&button("Гардероб", 170.0, move || c.send(PetEv::Dress)));
    let c = ch.clone();
    let done = button("Закрити", 160.0, move || c.send(PetEv::Done));
    f.add_child(&done);
    if g().pet.is_none() {
        info.add_child(&wrap("Поки що ти {сама~сам}. Десь край дороги стоїть перекинутий кошик із чотирма малятами: його позначено на компасі знаком питання. Обереш одного, і він ростиме разом із тобою.", 580.0, 22, TEXT));
        focus(&f);
        ch.recv().await;
        w.close();
        return false;
    }
    let mut at = g().pet.unwrap();
    let mut rebuild = true;
    let r = loop {
        if std::mem::take(&mut rebuild) {
            clear_kids(&l);
            for (id, d) in &db().c.pets {
                let (mut b, mut q) = row_button(310.0, 78.0, 6);
                q.add_child(&pic(&pet::unit_id(id), 62.0));
                let mut t = vb(-2);
                t.set_alignment(AlignmentMode::CENTER);
                expand(&t);
                pass(&t);
                q.add_child(&t);
                t.add_child(&title(&d.name, 22, TEXT));
                t.add_child(&label(&format!("{}, рівень {}", d.kind, pet::level(id)), 17, DIM));
                if g().pet == Some(*id) {
                    q.add_child(&strong("поруч", 18, GOLD));
                }
                send(&b, "focus_entered", &ch, PetEv::Look(*id));
                send(&b, "pressed", &ch, PetEv::Take);
                l.add_child(&b);
                if at == *id {
                    b.grab_focus();
                }
            }
        }
        match ch.recv().await {
            PetEv::Look(id) => {
                at = id;
                clear_kids(&info);
                let d = pet::def(&id);
                let (lv, xp) = pet::level_of(g().pets.get(&id).copied().unwrap_or(0));
                let way = g().petways.get(&id).copied();
                info.add_child(&title(&format!("{}: {}, рівень {lv}", d.name, pet::age(lv)), 28, GOLD));
                if lv < pet::TOP {
                    let mut q = hb(12);
                    info.add_child(&q);
                    q.add_child(&bar(xp as f32, pet::need(lv) as f32, GOLD, 320.0, 14.0));
                    q.add_child(&label(&format!("досвід {xp}/{}", pet::need(lv)), 18, DIM));
                }
                info.add_child(&wrap(&d.bio, 860.0, 18, DIM));
                let mut two = hb(20);
                info.add_child(&two);
                let (mut act, mut pas) = (vb(5), vb(5));
                two.add_child(&act);
                two.add_child(&pas);
                act.add_child(&strong("Бойові вміння", 20, GOLD));
                pas.add_child(&strong("Пасивні вміння", 20, GOLD));
                for (a, n) in d.acts.iter().zip(pet::OPEN) {
                    let e = &db().m.acts[a];
                    let have = lv >= n;
                    let mut q = hb(9);
                    act.add_child(&q);
                    q.add_child(&won_pic(&format!("ac_{a}"), &e.icon, have, 42.0));
                    let mut t = vb(-1);
                    q.add_child(&t);
                    let cd = if g().pet == Some(id) { pet::wait(a, e.cd) } else { e.cd };
                    let (r, used, need) = pet::rank_of(a);
                    t.add_child(&strong(&if have { format!("{}, ранг {r} (раз на {cd} р.)", e.name) } else { format!("{}: з {n} рівня", e.name) }, 17, if have { GOLD } else { DIM }));
                    let wild = way.is_some_and(|q| q == "wild");
                    let k = pet::power_at(a, lv.max(n), wild);
                    t.add_child(&wrap(&e.text.replace('%', &k.to_string()), 375.0, 15, DIM));
                    // скільки разів ще застосувати і що це дасть
                    if have {
                        let mut z = hb(8);
                        t.add_child(&z);
                        if need > 0 {
                            z.add_child(&bar(used as f32, need as f32, rgb(0.5, 0.85, 0.45), 70.0, 8.0));
                        }
                        z.add_child(&label(&pet::next_text(a, lv, wild), 14, rgb(0.65, 0.95, 0.6)));
                    }
                }
                for q in &pet::gifts(&id) {
                    let have = lv >= q.0;
                    let name = q.2;
                    let mut t = vb(-1);
                    pas.add_child(&t);
                    t.add_child(&strong(&if have { name.to_string() } else { format!("{name}: з {} рівня", q.0) }, 17, if have { GOLD } else { DIM }));
                    t.add_child(&wrap(&q.3.replace('%', &pet::gift_power(q.1, &id, lv.max(q.0)).to_string()), 415.0, 15, DIM));
                }
                let st: Vec<(Id, i32)> = {
                    let mut s = g().clone();
                    s.pet = Some(id);
                    d.stats.keys().map(|k| (*k, pet::stat(k, &s))).collect()
                };
                info.add_child(&strong(&format!("Поруч дає: {}", db::stat_text(st.iter().map(|q| (&q.0, &q.1)))), 19, rgb(0.7, 0.9, 1.0)));
                let t = match way.map(|q| &db().c.pet_ways[&q]) {
                    Some(q) => format!("Вдача: {}. {}.", q.name.to_lowercase(), q.text),
                    None => format!("Вдача проявиться на {} рівні.", pet::WAY),
                };
                let t = match g().petpath.get(&id) {
                    Some(k) => t + &pet::paths(&id).iter().find(|q| *k == *q.0).map_or(String::new(), |q| format!(" {}: {}.", q.1, q.2)),
                    None => format!("{t} Ким він виросте, вирішиш на {} рівні.", pet::PATH),
                };
                info.add_child(&wrap(&t, 860.0, 17, DIM));
            }
            PetEv::Take => {
                if g().pet == Some(at) {
                    if pet::level(&at) >= pet::WAY && !g().petways.contains_key(&at) || pet::level(&at) >= pet::PATH && !g().petpath.contains_key(&at) {
                        break true;
                    }
                    continue;
                }
                pet::take(at);
                snd::play("cloth", 0.7);
                toast(format!("{} іде з тобою", pet::def(&at).name));
                rebuild = true;
            }
            PetEv::Dress => {
                wardrobe(None).await;
                ch.send(PetEv::Look(at));
            }
            PetEv::Done => break false,
        }
    };
    w.close();
    r
}
/// Гардероб: ліворуч речі всіх звірів і коні, праворуч жива постать, що крутиться у вибраному.
pub async fn wardrobe(start: Option<&'static str>) {
    use crate::kit;
    let mut w = Win::open(0.55);
    let mut v = w.center(1180.0);
    let ch: Chan<Option<usize>> = Chan::new();
    let go: Chan<()> = Chan::new();
    heading(&mut v, "Кінь і вбрання");
    let mut tabs = hb(8);
    v.add_child(&tabs);
    let mut h = hb(20);
    v.add_child(&h);
    let mut sc = ScrollContainer::new_alloc();
    min_size(&sc, 440.0, 500.0);
    sc.set_follow_focus(true);
    sc.set_horizontal_scroll_mode(scroll_container::ScrollMode::DISABLED);
    h.add_child(&sc);
    let mut l = vb(5);
    expand(&l);
    sc.add_child(&l);
    let mut side = vb(8);
    h.add_child(&side);
    let mut booth = views::HeroView::new(680.0, 400.0);
    side.add_child(&booth.node);
    let mut info = vb(5);
    min_size(&info, 680.0, 120.0);
    side.add_child(&info);
    let mut marks: Vec<Gd<Label>> = vec![];
    let mut first: Option<Gd<Button>> = None;
    let want: Id = start.map(Id::new).or(g().pet).unwrap_or("horse".into());
    let mut last = "";
    // перша річ кожного власника: туди ведуть кнопки вгорі
    let mut heads: Vec<(&str, Gd<Button>)> = vec![];
    let owner = |k: &str| if k == "horse" { "Кінь".to_string() } else { crate::pet::def(k).name.clone() };
    for (i, p) in kit::PIECES.iter().enumerate() {
        if p.1 != last {
            last = p.1;
            l.add_child(&strong(&owner(p.1), 21, GOLD));
        }
        let head = heads.last().is_none_or(|q: &(&str, Gd<Button>)| q.0 != p.1);
        let (b, mut q) = row_button(415.0, 46.0, 6);
        let have = kit::owned(p.0);
        let mut n = label(p.3, 19, if have { TEXT } else { DIM });
        expand(&n);
        n.set_vertical_alignment(godot::global::VerticalAlignment::CENTER);
        q.add_child(&n);
        let m = strong("", 16, GOLD);
        q.add_child(&m);
        marks.push(m);
        send(&b, "focus_entered", &ch, Some(i));
        let c = go.clone();
        let h2 = ch.clone();
        on(&b, "pressed", move || {
            c.send(());
            h2.send(Some(i));
        });
        l.add_child(&b);
        if head {
            heads.push((p.1, b.clone()));
            if want == *p.1 {
                first = Some(b.clone());
            }
        }
    }
    for (k, b) in heads.iter().rev().take(1).chain(heads.iter().take(heads.len() - 1)) {
        let b = b.clone();
        tabs.add_child(&button(&owner(k), 150.0, move || b.clone().grab_focus()));
    }
    let mut f = hb(20);
    v.add_child(&f);
    f.add_child(&hint("ui_accept", "Вдягнути або зняти", 19).0);
    f.add_child(&spacer());
    let c = ch.clone();
    f.add_child(&button("Закрити", 160.0, move || c.send(None)));
    if let Some(mut b) = first {
        b.grab_focus();
        // поки список не розкладено, він не знає, куди прокрутитися: показуємо розділ від заголовка
        crate::rt::frames(3).await;
        if b.has_focus() {
            sc.set_v_scroll(b.get_position().y as i32 - 32);
        }
    }
    let mut shown = String::new();
    while let Some(i) = ch.recv().await {
        let p = &kit::PIECES[i];
        if go.try_recv().is_some() {
            if kit::owned(p.0) {
                kit::toggle(p.0);
                snd::play("cloth", 0.7);
            } else {
                snd::play("error", 0.5);
            }
        }
        for (m, q) in marks.iter_mut().zip(&kit::PIECES) {
            m.set_text(if kit::worn(q.0) { "вдягнено" } else if kit::owned(q.0) { "" } else { "не знайдено" });
        }
        let now = format!("{}{}", p.0, kit::rev());
        if now != shown {
            shown = now;
            booth.try_on(p.1, p.0);
        }
        clear_kids(&info);
        let slot = kit::SLOTS.iter().find(|s| s.0 == p.2).unwrap().1;
        info.add_child(&title(p.3, 26, GOLD));
        info.add_child(&wrap(p.4, 670.0, 19, TEXT));
        info.add_child(&strong(&format!("Місце: {slot}. {}", kit::text(p)), 18, rgb(0.7, 0.9, 1.0)));
    }
    w.close();
}
/// Підсумок історії.
pub async fn finale() {
    let mut w = Win::open(0.75);
    let mut v = w.center(760.0);
    let ch: Chan<()> = Chan::new();
    let mut t = title("Попіл і Присяга", 52, GOLD);
    center(&mut t);
    v.add_child(&t);
    let mut t = label("Кінець історії", 24, TEXT);
    center(&mut t);
    v.add_child(&t);
    let s = g().clone();
    let mut gr = grid(2, 40, 8);
    v.add_child(&gr);
    let min = (s.time / 60.0) as i32;
    let side = s.side.values().filter(|x| **x == 2).count();
    for (k, x) in [
        ("Героїня", format!("{}, рівень {}", g::hero_name(), s.level)),
        ("Складність", db::HARD[s.diff.clamp(0, 2) as usize].0.to_string()),
        ("Час у грі", format!("{} год {} хв, днів {}", min / 60, min % 60, s.day)),
        ("Виграних боїв", s.won.len().to_string()),
        ("Побічних завдань", format!("{side} із {}", db().side.len())),
        ("Супутників", format!("{} із {}", s.mates.len(), db().c.mates.len())),
        ("Рівнів застави", format!("{} із 21", db().c.keep.keys().map(|k| g::keep(k)).sum::<i32>())),
        ("Артефактів", format!("{} із {}", s.items.iter().filter(|i| treasure(item(i))).count(), db().i.items.values().filter(|i| treasure(i)).count())),
    ] {
        gr.add_child(&label(k, 23, DIM));
        gr.add_child(&strong(&x, 23, TEXT));
    }
    let mut t = wrap("Дякую за гру. Усі землі лишаються відкритими.", 700.0, 21, DIM);
    center(&mut t);
    v.add_child(&t);
    let c = ch.clone();
    v.add_child(&button("Мандрувати далі", 0.0, move || c.send(())));
    focus(&v);
    ch.recv().await;
    w.close();
}
/// Верхнє відкрите вікно (для перевірок).
pub fn top() -> Option<Gd<Node>> {
    STACK.with(|s| s.borrow().last().map(|w| w.clone().upcast()))
}
