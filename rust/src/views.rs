//! Вікна з живою моделлю: Ярина в повний зріст і огляд загону.
use crate::db::{self, Id, Kind, abil};
use crate::g::{self, g};
use crate::ui::*;
use crate::util::*;
use crate::{art, faces, hero};
use godot::classes::node::PhysicsInterpolationMode;
use godot::classes::*;
use godot::prelude::*;
use std::cell::RefCell;

thread_local!(static SPIN: RefCell<Vec<(Gd<Node3D>, f32)>> = const { RefCell::new(Vec::new()) });
/// Повертає моделі у вікнах; викликається щокадру.
pub fn tick(dt: f32) {
    SPIN.with(|s| {
        let mut s = s.borrow_mut();
        s.retain(|q| q.0.is_instance_valid());
        for (n, v) in s.iter_mut() {
            n.rotate_y(dt * *v);
        }
    });
}
pub fn drop_all() {
    SPIN.with(|s| s.borrow_mut().clear());
}

struct Stage {
    pivot: Gd<Node3D>,
    cam: Gd<Camera3D>,
    env: Gd<Environment>,
}
fn stage(w: f32, h: f32, fov: f32, rim: bool, speed: f32) -> (Gd<SubViewportContainer>, Stage) {
    let mut c = SubViewportContainer::new_alloc();
    c.set_stretch(true);
    c.set_physics_interpolation_mode(PhysicsInterpolationMode::OFF);
    min_size(&c, w, h);
    pass(&c);
    let mut vp = SubViewport::new_alloc();
    vp.set_use_own_world_3d(true);
    vp.set_msaa_3d(viewport::Msaa::MSAA_4X);
    c.add_child(&vp);
    let env = faces::studio(&mut vp, rgb(0.075, 0.07, 0.08), rim);
    let pivot = node3();
    vp.add_child(&pivot);
    let mut cam = Camera3D::new_alloc();
    cam.set_fov(fov);
    vp.add_child(&cam);
    // обідок поверх моделі, щоб вона стояла в рамі, а не в голому прямокутнику
    let mut b = card_box(COPPER, 0.0);
    b.set_draw_center(false);
    let mut rim = Panel::new_alloc();
    rim.add_theme_stylebox_override("panel", &b);
    c.add_child(&rim);
    fill(&rim);
    pass(&rim);
    SPIN.with(|s| s.borrow_mut().push((pivot.clone(), speed)));
    (c, Stage { pivot, cam, env })
}

/// Ярина в повний зріст: видно кожну зміну спорядження.
pub struct HeroView {
    pub node: Gd<SubViewportContainer>,
    st: Stage,
}
impl HeroView {
    pub fn new(w: f32, h: f32) -> Self {
        let (node, mut st) = stage(w, h, 28.0, true, 0.5);
        st.pivot.set_rotation(v3(0.0, 0.4, 0.0));
        HeroView { node, st }
    }
    /// Звір або кінь у цій речі, навіть якщо її ще не знайдено.
    pub fn try_on(&mut self, who: &str, id: &str) {
        clear_kids(&self.st.pivot);
        let k: crate::db::Id = format!("{who}_{}", crate::kit::piece(id).2).as_str().into();
        let old = g::gm().outfit.insert(k, id.into());
        let m = if who == "horse" { hero::make_horse() } else { crate::pet::figure(who) };
        match old {
            Some(o) => g::gm().outfit.insert(k, o),
            None => g::gm().outfit.shift_remove(&k),
        };
        self.st.pivot.add_child(&m);
        art::play(&m, if who == "horse" { "Idle" } else { &db::unit(&crate::pet::unit_id(who)).idle }, 0.0, 1.0);
        // середина й розмах у мірках самої моделі: рамка кісткових моделей надто приблизна
        let k = m.get_scale().x;
        let (h, r) = match who {
            "cat" => (0.25, 0.4),
            "pup" => (1.25, 2.25),
            "horse" => (1.15, if id == "s_sky" { 1.95 } else { 1.5 }),
            _ => {
                let b = art::bounds(&m);
                (b.position.y + b.size.y * 0.5, b.size.length() * 0.5)
            }
        };
        let (c, r) = (v3(0.0, h * k, 0.0), r * k);
        self.st.env.set_bg_color(rgb(0.24, 0.225, 0.2));
        look_from(&mut self.st.cam, c + v3(0.0, r * 0.75, r * 3.3), c);
    }
    pub fn redress(&mut self, horse: bool) {
        clear_kids(&self.st.pivot);
        let h = if horse { hero::make_horse() } else { hero::make_hero() };
        self.st.pivot.add_child(&h);
        art::play(&h, "Idle", 0.0, 1.0);
        let (p, t) = if horse { (v3(0.0, 2.2, 11.5), v3(0.0, 1.15, 0.0)) } else { (v3(0.0, 1.15, 5.0), v3(0.0, 0.95, 0.0)) };
        look_from(&mut self.st.cam, p, t);
    }
}
/// Камера ще може бути поза деревом вузлів, тому поворот рахуємо самі.
pub fn look_from(c: &mut Gd<Camera3D>, p: Vector3, t: Vector3) {
    c.set_transform(xform(Basis::looking_at(t - p), p));
}

/// Огляд загону: модель, що обертається, і всі характеристики.
pub struct UnitView {
    pub node: Gd<PanelContainer>,
    st: Stage,
    col: Gd<VBoxContainer>,
    id: Option<Id>,
}
impl UnitView {
    /// Картка сталого розміру: `w` на `h` разом із рамкою. Довгий опис зменшує шрифт, а не розтягує вікно.
    pub fn new(w: f32, h: f32) -> Self {
        let mut node = panel(&card_box(COPPER, 12.0));
        min_size(&node, w, h);
        let mut row = hb(14);
        node.add_child(&row);
        let face = (w * 0.34).min(220.0).floor();
        let (c, st) = stage(face, h - 24.0, 30.0, false, 0.45);
        row.add_child(&c);
        let (cell, col) = fixed(w - 24.0 - 14.0 - face, h - 24.0);
        row.add_child(&cell);
        UnitView { node, st, col, id: None }
    }
    /// Інший підпис під назвою.
    pub fn count(&self, t: &str) {
        if let Some(mut l) = self.col.get_child(1).and_then(|c| c.try_cast::<Label>().ok()) {
            l.set_text(&crate::g::call(t));
        }
    }
    pub fn show(&mut self, id: Id, n: i32, foe: bool) {
        self.show_as(id, n, 0, 0, foe);
    }
    /// Загін із досвідом: показники з урахуванням звання.
    pub fn show_as(&mut self, id: Id, n: i32, xp: i32, way: i32, foe: bool) {
        let now = Shown { id, n, xp, way, foe };
        ASKED.set(Some(now));
        let own = now.unit();
        let u = &own;
        fit(&self.col, |k| self.write(u, now, k));
        if self.id == Some(id) && id != "hero" {
            return;
        }
        self.id = Some(id);
        clear_kids(&self.st.pivot);
        let m = art::figure(&id, 0);
        self.st.pivot.add_child(&m);
        crate::trim::spread(&m);
        art::play(&m, &u.idle, 0.0, 1.0);
        self.st.pivot.set_rotation(v3(0.0, -0.5, 0.0));
        self.st.env.set_bg_color(if foe { rgb(0.17, 0.085, 0.055) } else { rgb(0.09, 0.115, 0.135) });
        let (p, t) = frame(u, &m);
        look_from(&mut self.st.cam, p, t);
    }
    /// Без кнопки «Докладно»: сусід уже все розповідає.
    pub fn bare(&self) {
        let n = self.col.get_child_count();
        if let Some(mut b) = self.col.get_child(n - 1) {
            self.col.clone().remove_child(&b);
            b.queue_free();
        }
    }
    /// Коротка картка: хто це, скільки їх і головні числа. Пасивки, гілки й історія — у вікні «Докладно».
    fn write(&self, u: &db::Unit, now: Shown, k: i32) {
        clear_kids(&self.col);
        let (id, foe) = (now.id, now.foe);
        let hero = id == "hero";
        let wide = self.col.get_parent().unwrap().cast::<Control>().get_custom_minimum_size().x;
        let v = &mut self.col.clone();
        v.add_child(&wrap_title(&u.name, wide, 28 - k, if foe { rgb(1.0, 0.55, 0.35) } else { GOLD }));
        let sub = if hero {
            format!("Окрема бойова одиниця, рівень {}", g().level)
        } else if foe {
            format!("У загоні {}", now.n)
        } else {
            format!("У загоні {}, найбільше {}", now.n, g::cap(&id))
        };
        v.add_child(&label(&sub, 19 - k, TEXT));
        let mut line = hb(8);
        v.add_child(&line);
        if u.tier > 0 {
            line.add_child(&tier_tag(u.tier, 17 - k));
            line.add_child(&strong(&format!("{} ранг", db::TIERS[u.tier as usize].1), 17 - k, tier_col(u.tier)));
        }
        line.add_child(&kind_tag(u, 17 - k));
        let rank = db::rank(now.xp);
        if !foe && !hero {
            let next = db::RANKS.get(rank as usize + 1).map_or(String::new(), |q| format!(", досвід {}/{}", now.xp, q.1));
            v.add_child(&starred(rank, &format!("{}{next}", db::RANKS[rank as usize].0), 17 - k, if rank > 0 { GOLD } else { DIM }));
        }
        let mut l: Vec<(&str, &str, String)> = table(u, &id).into_iter().map(|q| (q.0, q.1, q.2)).collect();
        l.retain(|q| match q.1 {
            "Постріли" | "Дальність" => u.shots > 0,
            "Лідерство" | "У загоні" => !foe && !hero,
            _ => true,
        });
        if !foe && !hero {
            l.retain(|q| q.1 != "У загоні");
            l.push(("coins", "Ціна", g::cost(&id).to_string()));
        }
        let mut gr = grid(2, 14, 5);
        v.add_child(&gr);
        for (ic, name, text) in l {
            let mut q = hb(6);
            min_size(&q, (wide - 14.0) * 0.5, 0.0);
            gr.add_child(&q);
            q.add_child(&icon(ic, 21.0, rgb(0.85, 0.72, 0.5)));
            let t = label(name, 17 - k, DIM);
            expand(&t);
            q.add_child(&t);
            q.add_child(&strong(&text, 19 - k, TEXT));
        }
        // самі лише назви: що вони роблять, пише вікно «Докладно» і спливна підказка
        for (ic, name, _, col) in skills_of(u, &now).into_iter().take(3) {
            let mut q = hb(8);
            v.add_child(&q);
            q.add_child(&icon(ic.split('=').next().unwrap(), 23.0, col));
            q.add_child(&strong(&name, 17 - k, col));
        }
        v.add_child(&more_button(now));
    }
}

/// Кого саме показує картка.
#[derive(Clone, Copy)]
pub struct Shown {
    pub id: Id,
    pub n: i32,
    pub xp: i32,
    pub way: i32,
    pub foe: bool,
}
impl Shown {
    fn unit(&self) -> db::Unit {
        if self.foe {
            db::foe(self.id, g().diff, 100).clone()
        } else if self.id == "hero" {
            db::unit("hero").clone()
        } else {
            g::troop(db::ranked(self.id, db::rank(self.xp), self.way))
        }
    }
}
thread_local! {
    /// Загін, про якого питає кнопка «Докладно».
    pub static ASKED: std::cell::Cell<Option<Shown>> = const { std::cell::Cell::new(None) };
}
/// Кнопка «Докладно»: під мишею розповідає одразу, від натиску відкриває вікно.
fn more_button(now: Shown) -> Gd<HBoxContainer> {
    let mut b = hint("b_info", "Докладно", 17).0;
    b.set_mouse_filter(godot::classes::control::MouseFilter::STOP);
    b.set_h_size_flags(godot::classes::control::SizeFlags::SHRINK_BEGIN);
    let u = now.unit();
    let tip: Vec<String> = skills_of(&u, &now).into_iter().map(|q| format!("{}: {}", q.1, q.2)).collect();
    b.set_tooltip_text(&folded(&g::call(&tip.join("\n")), 64));
    b.signals().gui_input().connect(move |e| {
        let Ok(m) = e.try_cast::<InputEventMouseButton>() else { return };
        if m.is_pressed() && m.get_button_index() == godot::global::MouseButton::LEFT {
            crate::rt::defer(move || {
                ASKED.set(Some(now));
                crate::rt::spawn(crate::screens::lore());
            });
        }
    });
    b
}
/// Знак і напис: ближній бій чи дальній.
fn kind_tag(u: &db::Unit, size: i32) -> Gd<godot::classes::HBoxContainer> {
    let c = if u.shots > 0 { rgb(0.65, 0.88, 1.0) } else { rgb(1.0, 0.78, 0.5) };
    let mut h = hb(4);
    h.add_child(&icon(if u.shots > 0 { "bow2" } else { "sword" }, size as f32 + 2.0, c));
    h.add_child(&strong(kind_of(u), size, c));
    h
}
/// Як загін б'ється, одним-двома словами.
pub fn kind_of(u: &db::Unit) -> &'static str {
    match u {
        u if u.shots > 0 && u.magic => "дальній бій, чари",
        u if u.shots > 0 => "дальній бій",
        u if u.is("fly") => "ближній бій, літає",
        _ => "ближній бій",
    }
}
/// Усе, що вміє загін: знак (`значок=картинка`, якщо є мальована), назва, пояснення, колір.
/// Скільки загонів того самого народу стоїть у строю.
pub fn kin_count(id: &str) -> usize {
    let r = db::unit(id).race;
    g::g().army.iter().filter(|q| r.is_some() && db::unit(&q.0).race == r).count()
}
/// Найбільше загонів одного народу в строю.
pub fn kin_most() -> usize {
    let l: Vec<String> = g::g().army.iter().map(|q| q.0.to_string()).collect();
    l.iter().map(|q| kin_count(q)).max().unwrap_or(0)
}
/// Народи війська: у кого вже діє риса, а кому ще бракує загонів. Порожньо, коли раси в строю немає.
pub fn kin_row() -> Option<Gd<Control>> {
    let army = g::g().army.clone();
    let mut row = hb(14);
    let mut any = false;
    for (k, r) in &db::db().u.races {
        let n = army.iter().filter(|q| db::unit(&q.0).race == Some(*k)).count();
        if n == 0 {
            continue;
        }
        any = true;
        let on = n >= db::KIN;
        let c = if on { r.col } else { DIM };
        let mut q = hb(6);
        q.add_child(&icon(&r.icon, 24.0, c));
        q.add_child(&label(&if on { format!("{}: «{}» діє", r.name, r.trait_name) } else { format!("{} {n}/{}", r.name, db::KIN) }, 18, c));
        q.set_mouse_filter(control::MouseFilter::PASS);
        q.set_tooltip_text(&g::call(&format!("Риса народу «{}»: {} Діє, коли в строю три загони.", r.trait_name, r.trait_text)));
        row.add_child(&q);
    }
    if any { Some(row.upcast()) } else { row.free(); None }
}
pub fn skills_of(u: &db::Unit, now: &Shown) -> Vec<(String, String, String, Color)> {
    let hero = now.id == "hero";
    let mut l = vec![("star".to_string(), u.trait_name.clone(), u.trait_text.clone(), TEXT)];
    if let Some(a) = if hero { Some(&db::db().m.acts[&g::hero().act]) } else { abil(&now.id) } {
        let cd = if a.kind == Kind::Passive { String::new() } else { format!(" (раз на {} р.)", a.cd) };
        l.push((if hero { a.icon.to_string() } else { format!("{}=ab_{}", a.icon, a.id) }, format!("{}{cd}", a.name), a.text.clone(), GOLD));
    }
    let b = db::branch(now.way);
    if b > 0
        && let Some(w) = u.ways.get(b as usize - 1)
    {
        l.push(("banner".into(), format!("Гілка гвардії: {}", w.name), w.tell(), GOLD));
    }
    if let Some(r) = db::race_of(&now.id) {
        let n = kin_count(&now.id);
        let state = if now.foe { "діє, коли їх троє".to_string() } else if n >= db::KIN { "діє".to_string() } else { format!("{n} із {} загонів", db::KIN) };
        l.push((r.icon.to_string(), format!("{}: «{}» ({state})", r.name, r.trait_name), r.trait_text.clone(), r.col));
    }
    for t in db::traits_of(now.way).into_iter().filter(|t| *t > 0) {
        if let Some((_, t)) = db::db().gr.traits.get_index(t as usize - 1) {
            l.push((t.icon.to_string(), t.name.clone(), t.text.clone(), rgb(0.6, 1.0, 0.55)));
        }
    }
    let luck: Vec<String> = [("сильний удар", u.crit), ("блок", u.block), ("менше шкоди", u.res), ("повертає здоров'я", u.drain), ("лікується щораунду", u.mend), ("лікування", u.heal)].into_iter().filter(|q| q.1 > 0).map(|q| format!("{} {}%", q.0, q.1)).chain((u.retal > 0).then(|| format!("відповідей {}", u.retal + 1))).collect();
    if !luck.is_empty() && !now.foe {
        l.push(("puzzle".into(), "Від класу, рис, рун і речей".into(), luck.join(", "), rgb(0.7, 0.85, 1.0)));
    }
    l
}
/// Вікно «Докладно»: ранг, пасивки, уміння, гілки, історія й порада.
pub fn lore_page(now: Shown, w: f32, h: f32) -> Gd<Control> {
    let u = now.unit();
    let (cell, col) = fixed(w, h);
    fit(&col, |k| {
        clear_kids(&col);
        let mut v = col.clone();
        v.add_theme_constant_override("separation", 7 - k);
        let mut part = |ic: &str, name: &str, text: &str, c: Color| {
            let mut q = hb(12);
            v.add_child(&q);
            // мальована картинка більша, значки стоять посередині того самого стовпчика
            let mut i = match ic.split_once('=') {
                Some((ic, key)) => painted(key, ic, 44.0, c),
                None => icon(ic, 32.0, c),
            };
            min_size(&i, 44.0, if ic.contains('=') { 44.0 } else { 32.0 });
            i.set_v_size_flags(godot::classes::control::SizeFlags::SHRINK_BEGIN);
            q.add_child(&i);
            let mut t = vb(0);
            q.add_child(&t);
            t.add_child(&strong(name, 20 - k, c));
            t.add_child(&wrap(text, w - 58.0, 18 - k, TEXT));
        };
        if u.tier > 0 {
            let q = db::TIERS[u.tier as usize];
            part("crown_a", &format!("Ранг {}, {}", q.0, q.1), &format!("{} Кожен займає {} лідерства. Лідерство спільне на все військо.", q.2, if now.foe { u.lead } else { g::need(&now.id) }), tier_col(u.tier));
        }
        for (ic, name, text, c) in skills_of(&u, &now) {
            part(&ic, &name, &text, c);
        }
        if db::rank(now.xp) >= 3 && !now.foe && db::branch(now.way) == 0 && !u.ways.is_empty() {
            let l: Vec<String> = u.ways.iter().map(|q| format!("{}: {}", q.name, q.tell())).collect();
            part("banner", "Може обрати гілку гвардії", &l.join(". "), rgb(0.6, 1.0, 0.55));
        }
        if let Some((tale, tip)) = db::about(&now.id) {
            part("book_open", "Хто вони", tale, rgb(0.86, 0.78, 0.66));
            part("target2", "Порада", tip, rgb(0.86, 0.78, 0.66));
        }
    });
    cell
}

/// Звідки дивитися на загін, щоб він став у кадр повністю.
fn frame(u: &db::Unit, m: &Gd<Node3D>) -> (Vector3, Vector3) {
    let d = &u.looks[0];
    let s = d.size();
    match d.file.map(|f| f.s()) {
        Some("Bull.gltf") => (v3(0.0, 1.8, 7.0), v3(0.0, 0.9, 0.0)),
        Some("forest_monster.glb") => {
            let h = u.height();
            (v3(0.0, h * 0.85, h * 4.0), v3(0.0, h * 0.62, 0.0))
        }
        Some(f) if !["Fox.gltf", "Wolf.gltf", "Husky.gltf"].contains(&f) => {
            let q = art::bounds(&m);
            let (h, c) = (q.size.y.max(q.size.x * 0.8) * s, (q.position.y + q.size.y * 0.5) * s);
            (v3(0.0, c + h * 0.2, h * 2.7), v3(0.0, c, 0.0))
        }
        Some(_) => (v3(0.0, 0.95, 4.2), v3(0.0, 0.55, 0.0)),
        None if d.beast.is_some() => {
            let h = u.height();
            (v3(0.0, h * 0.75, h * 3.4), v3(0.0, h * 0.48, 0.0))
        }
        None if d.mount.as_ref().is_some_and(|m| m.file == "mammoth") => (v3(0.0, 3.2, 13.5), v3(0.0, 1.9, 0.0)),
        // народи різного зросту, велетні та крилаті: кадр від справжньої висоти
        None if d.folk.is_some() || d.frame.is_some() || d.mount.as_ref().is_some_and(|m| m.file != "horse.glb") => {
            let h = u.height();
            let wide = if d.mount.is_some() || d.trim.iter().any(|t| t.starts_with("+wings")) { 3.0 } else { 2.45 };
            (v3(0.0, h * 0.68, h * wide), v3(0.0, h * 0.48, 0.0))
        }
        None if d.mount.is_some() => (v3(0.0, 2.1, 8.4), v3(0.0, 1.35, 0.0)),
        None => (v3(0.0, 1.25, 4.6) * s, v3(0.0, 0.95, 0.0) * s),
    }
}

/// Показники загону для порівняння: знак, назва, текст, число.
fn table(u: &db::Unit, id: &str) -> Vec<(&'static str, &'static str, String, f32)> {
    let shot = u.shots > 0;
    let n = |v: i32| (v.to_string(), v as f32);
    let ((hp, a), (atk, b), (df, c), (spd, d), (ini, e)) = (n(u.hp), n(u.atk), n(u.def), n(u.spd), n(u.init));
    let dash = || "немає".to_string();
    vec![
        ("suit_hearts", "Здоров'я", hp, a),
        ("swords", "Шкода", format!("{}-{}", u.dmg[0], u.dmg[1]), (u.dmg[0] + u.dmg[1]) as f32),
        ("sword", "Атака", atk, b),
        ("shield", "Захист", df, c),
        ("boot", "Хід", spd, d),
        ("hourglass", "Черга", ini, e),
        ("bow", "Постріли", if shot { u.shots.to_string() } else { dash() }, u.shots as f32),
        ("target2", "Дальність", if shot { u.range.to_string() } else { dash() }, if shot { u.range as f32 } else { 0.0 }),
        // менше лідерства на воїна краще, тому число від'ємне
        ("crown_a", "Лідерство", g::need(id).to_string(), -g::need(id) as f32),
        ("pawns", "У загоні", format!("до {}", g::cap(id)), g::cap(id) as f32),
    ]
}
/// Картка загону у вікні найму: модель, показники й уміння. Дві картки поруч легко порівняти.
pub struct HireCard {
    pub node: Gd<PanelContainer>,
    st: Stage,
    col: Gd<VBoxContainer>,
    id: Option<Id>,
}
impl HireCard {
    pub fn new(edge: Color) -> Self {
        let mut node = panel(&card_box(edge, 10.0));
        let mut v = vb(6);
        node.add_child(&v);
        let (c, st) = stage(290.0, 200.0, 30.0, true, 0.45);
        v.add_child(&c);
        let (cell, col) = fixed(290.0, 330.0);
        v.add_child(&cell);
        HireCard { node, st, col, id: None }
    }
    /// Порожня картка: порівнювати ще нема з ким.
    pub fn empty(&mut self, t: &str) {
        clear_kids(&self.col);
        clear_kids(&self.st.pivot);
        self.id = None;
        self.col.add_child(&wrap(t, 290.0, 20, DIM));
    }
    /// `with` — загін, із яким порівнюємо: кращі показники зелені, гірші червоні.
    pub fn show(&mut self, (id, xp, way): (Id, i32, i32), sub: &str, with: Option<(Id, i32, i32)>) {
        let troop = |q: (Id, i32, i32)| g::troop(db::ranked(q.0, db::rank(q.1), q.2));
        let u = troop((id, xp, way));
        let now = Shown { id, n: 0, xp, way, foe: false };
        fit(&self.col, |k| {
            clear_kids(&self.col);
        let v = &mut self.col.clone();
        v.add_child(&title(&u.name, 25 - k, GOLD));
        let mut tg = hb(8);
        v.add_child(&tg);
        tg.add_child(&tier_tag(u.tier, 16 - k));
        tg.add_child(&strong(&format!("{} ранг", db::TIERS[u.tier.clamp(0, 5) as usize].1), 16 - k, tier_col(u.tier)));
        tg.add_child(&kind_tag(&u, 16 - k));
        let mut h = hb(10);
        v.add_child(&h);
        h.add_child(&starred(db::rank(xp), db::RANKS[db::rank(xp) as usize].0, 17 - k, if db::rank(xp) > 0 { GOLD } else { DIM }));
        h.add_child(&label(sub, 17 - k, DIM));
        let other = with.map(|q| table(&troop(q), &q.0));
        let mut gr = grid(2, 10, 2);
        v.add_child(&gr);
        for (i, (ic, name, text, n)) in table(&u, &id).into_iter().enumerate() {
            let col = match other.as_ref().map(|o| n - o[i].3) {
                Some(d) if d > 0.01 => rgb(0.55, 0.95, 0.5),
                Some(d) if d < -0.01 => rgb(1.0, 0.55, 0.45),
                _ => TEXT,
            };
            let mut q = hb(5);
            min_size(&q, 139.0, 0.0);
            gr.add_child(&q);
            q.add_child(&icon(ic, 20.0, rgb(0.85, 0.72, 0.5)));
            let l = label(name, 17 - k, DIM);
            expand(&l);
            q.add_child(&l);
            q.add_child(&strong(&text, 18 - k, col));
        }
        v.add_child(&more_button(now));
        });
        if self.id == Some(id) {
            return;
        }
        self.id = Some(id);
        clear_kids(&self.st.pivot);
        let m = art::figure(&id, 0);
        self.st.pivot.add_child(&m);
        crate::trim::spread(&m);
        art::play(&m, &u.idle, 0.0, 1.0);
        self.st.pivot.set_rotation(v3(0.0, -0.5, 0.0));
        self.st.env.set_bg_color(rgb(0.09, 0.115, 0.135));
        let (p, t) = frame(&u, &m);
        look_from(&mut self.st.cam, p, t);
    }
}
