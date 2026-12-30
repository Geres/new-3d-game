//! Інтерфейс бою: черга, прапорці загонів, прогноз, книга заклять.
use crate::battle::{Battle, Mode, bm, spell_cost, spell_level, spell_power};
use crate::db::{self, Id, Kind, db};
use crate::g;
use crate::ui::*;
use crate::util::*;
use crate::{battle, inp, snd};
use godot::classes::box_container::AlignmentMode;
use godot::classes::control::{FocusMode, LayoutPreset, MouseFilter, SizeFlags};
use godot::classes::*;
use godot::global::HorizontalAlignment;
use godot::prelude::*;

pub struct Hud {
    pub root: Gd<Control>,
    order: Gd<HBoxContainer>,
    round: Gd<Label>,
    mana: Gd<Label>,
    /// Хто під курсором або ходить: ліва комірка рамки.
    info: Gd<HBoxContainer>,
    seen: Option<(usize, i32)>,
    /// Вміння загону, книга, помічник, чекати й захист.
    acts: Gd<HBoxContainer>,
    base: Gd<HBoxContainer>,
    mode: Gd<Label>,
    auto: Gd<Button>,
    speed: Gd<Button>,
    pops: Vec<(Vector3, String, Color, f32)>,
    pub book: Option<Gd<ColorRect>>,
    /// Підказки внизу, які можна натискати.
    pub keys: Vec<(&'static str, Gd<Control>)>,
}

/// Картка у вікні заклять або дій.
struct Leaf {
    id: Id,
    col: Color,
    name: String,
    sub: String,
    text: String,
    on: bool,
}

impl Hud {
    pub fn new() -> Hud {
        let mut root = Control::new_alloc();
        pass(&root);
        crate::game::under(&root);
        fill(&root);
        let mut top = vb(4);
        pass(&top);
        root.add_child(&top);
        let mut order = hb(6);
        order.set_alignment(AlignmentMode::CENTER);
        pass(&order);
        top.add_child(&order);
        let mut round = title("", 21, GOLD);
        outline(&mut round, 6);
        center(&mut round);
        // темна плашка: на світлій траві й снігу самої обвідки замало
        let mut plate = StyleBoxFlat::new_gd();
        plate.set_bg_color(rgba(0.05, 0.035, 0.03, 0.72));
        plate.set_corner_radius_all(8);
        plate.set_content_margin_all(4.0);
        plate.set_content_margin(godot::builtin::Side::LEFT, 16.0);
        plate.set_content_margin(godot::builtin::Side::RIGHT, 16.0);
        round.add_theme_stylebox_override("normal", &plate);
        round.set_h_size_flags(control::SizeFlags::SHRINK_CENTER);
        top.add_child(&round);
        let mut mode = strong("", 21, Color::WHITE);
        outline(&mut mode, 8);
        center(&mut mode);
        top.add_child(&mode);
        dock(&top, LayoutPreset::TOP_WIDE, 5);

        let edge = rgba(0.52, 0.38, 0.2, 0.8);
        let mut hp = panel(&card_box(edge, 8.0));
        pass(&hp);
        root.add_child(&hp);
        let mut hh = hb(10);
        pass(&hh);
        hp.add_child(&hh);
        hh.add_child(&pic("hero", 74.0));
        let mut hv = vb(0);
        hv.set_alignment(AlignmentMode::CENTER);
        hh.add_child(&hv);
        hv.add_child(&title(&g::hero().name, 22, GOLD));
        let mana = label("", 20, rgb(0.6, 0.8, 1.0));
        hv.add_child(&mana);
        hp.set_position(v2(16.0, 14.0));

        // усе керування лежить на нижній рамці й не заступає поля
        let (plank, mut row) = plank(battle::BAR);
        root.add_child(&plank);
        let cell = |r: &mut Gd<HBoxContainer>, w: f32| {
            let mut p = panel(&niche(COPPER));
            min_size(&p, w, 0.0);
            p.set_mouse_filter(MouseFilter::STOP);
            r.add_child(&p);
            p
        };
        let mut left = cell(&mut row, 336.0);
        let info = hb(9);
        pass(&info);
        left.add_child(&info);
        press_on(&left, "b_info");
        let mut acts = hb(4);
        acts.set_alignment(AlignmentMode::CENTER);
        pass(&acts);
        expand(&acts);
        row.add_child(&acts);
        let base = hb(4);
        pass(&base);
        row.add_child(&base);

        let mut ctl = vb(6);
        ctl.set_alignment(AlignmentMode::CENTER);
        pass(&ctl);
        row.add_child(&ctl);
        let small = |f: fn()| {
            let mut b = Button::new_alloc();
            b.set_focus_mode(FocusMode::NONE);
            font_size(&b, 16);
            min_size(&b, 128.0, 36.0);
            on(&b, "pressed", f);
            b
        };
        let (auto, speed) = (small(battle::toggle_auto), small(battle::next_speed));
        for (k, b) in [("b_speed", &speed), ("b_auto", &auto)] {
            let mut l = hb(5);
            pass(&l);
            let mut h = hint(k, "", 14).0;
            h.set_v_size_flags(SizeFlags::SHRINK_CENTER);
            l.add_child(&h);
            l.add_child(b);
            ctl.add_child(&l);
        }
        let keys = vec![("b_info", left.upcast())];
        let mut c = root.clone();
        now_on(&root, "draw", move || {
            if !battle::calm() {
                // малювання почалося посеред ходу: намалюємо наступного кадру
                c.call_deferred("queue_redraw", &[]);
            } else if battle::on_field() {
                battle::b().paint(&mut c);
            }
        });
        Hud { root, order, round, mana, info, seen: None, acts, base, mode, auto, speed, pops: vec![], book: None, keys }
    }
}

/// Ширина рядка на картці загону внизу.
const LINE: f32 = 226.0;
fn text(c: &mut Gd<Control>, mut p: Vector2, t: &str, size: i32, col: Color) {
    let size = sz(size);
    let f = bold();
    p.x -= f.get_string_size_ex(t).font_size(size).done().x * 0.5;
    c.draw_string_outline_ex(&f, p, t).font_size(size).size(8).modulate(rgba(0.03, 0.02, 0.02, col.a * 0.9)).done();
    c.draw_string_ex(&f, p, t).font_size(size).modulate(col).done();
}

impl Battle {
    pub fn refresh(&mut self) {
        if battle::BARE.get() {
            return;
        }
        let hs = &self.stacks[self.hs];
        let life = if hs.n <= 0 { "Поранена".to_string() } else { format!("Здоров'я {}/{}", hs.top, hs.u.hp) };
        let task = self.task();
        let h = &mut self.hud;
        h.round.set_text(&if task.is_empty() { format!("Раунд {}", self.round) } else { format!("Раунд {}: {task}", self.round) });
        h.mana.set_text(&format!("Мана {}/{}\n{life}", self.mana, g::stat("mana_max")));
        h.auto.set_text(if self.auto { "Автобій: так" } else { "Автобій: ні" });
        h.auto.set_modulate(if self.auto { rgb(1.0, 0.85, 0.5) } else { Color::WHITE });
        h.speed.set_text(&format!("Швидкість ×{}", g::cfg().bspeed));
        clear_kids(&h.order);
        let line = self.cur.iter().chain(self.queue.iter()).filter(|i| self.stacks[**i].n > 0);
        for (k, i) in line.take(14).enumerate() {
            let s = &self.stacks[*i];
            let mut c = card_r(&s.id, s.n, s.rank, if k == 0 { 52.0 } else { 36.0 }, false);
            c.set_v_size_flags(SizeFlags::SHRINK_CENTER);
            if s.side == 1 {
                c.set_modulate(rgb(1.0, 0.82, 0.78));
            }
            h.order.add_child(&c);
        }
        self.hud.seen = None;
        self.buttons();
        self.hover();
    }
    /// Кнопки рамки: по одній на кожне вміння того, хто ходить, далі книга, помічник, чекати, захист.
    fn buttons(&mut self) {
        let mine = self.cur.filter(|c| self.stacks[*c].side == 0);
        let free = mine.is_some() && !self.auto;
        let mut acts = self.hud.acts.clone();
        clear_kids(&acts);
        self.hud.keys.truncate(1);
        if let Some(c) = mine {
            let s = &self.stacks[c];
            let lone: Vec<(Id, &db::Abil, i32, bool)> = if c == self.hs {
                g::acts().into_iter().map(|id| (id, &db().m.acts[&id], battle::act_wait(self, &id))).map(|(i, a, n)| (i, a, n, n == 0)).collect()
            } else {
                s.abil().map(|a| (a.id, a, s.cd, self.abil_ready(c))).into_iter().collect()
            };
            let many = lone.len() > 1;
            // багато вмінь: менші картинки без підписів, назва у спливній підказці й у вікні дій
            let w = (350.0 / lone.len().max(1) as f32 - 4.0).min(88.0);
            for (k, (id, a, wait, ready)) in lone.into_iter().enumerate() {
                let idle = a.kind == Kind::Passive;
                let text = if c == self.hs { g::act_text(&id) } else { a.text.clone() };
                let tip = format!("{}\n{text}{}", a.name, if a.cd > 0 && !idle { format!("\nВідновлення: {} р.", a.cd) } else { "\nДіє завжди".into() });
                let d = Tile { key: if k == 0 && !idle { "b_abil" } else { "" }, name: &a.name, tip: &tip, edge: GOLD, on: ready || idle, wait };
                let hero = c == self.hs;
                let t = tile(&if hero { act_pic(&id, 58.0, GOLD) } else { abil_pic(a, 58.0, if idle { DIM } else { GOLD }) }, d, move || {
                    if idle || !battle::free_turn() {
                    } else if hero {
                        battle::pick_act(id);
                    } else {
                        battle::do_abil();
                    }
                });
                if w < 80.0 {
                    crate::ui::tight(&t, w);
                }
                acts.add_child(&t);
                if k == 0 {
                    self.hud.keys.push(("b_abil", t));
                }
            }
            if many {
                acts.set_tooltip_text("Дії героїні");
            }
        }
        // «Угода» демонів: окрема кнопка, хід не закінчує
        if let Some(c) = mine.filter(|c| self.kin_of(*c) == "dm") {
            let s = &self.stacks[c];
            let tip = "Угода\nРаз за хід: загін віддає 10% здоров'я й до кінця ходу б'є на 30% сильніше.";
            let t = tile(&painted("ab_deal", "curse", 58.0, rgb(1.0, 0.45, 0.3)), Tile { key: "b_deal", name: if s.plus.deal { "Угоду взято" } else { "Угода" }, tip, edge: rgb(0.9, 0.3, 0.2), on: free && self.deal_open(c), wait: 0 }, battle::do_deal);
            acts.add_child(&t);
            self.hud.keys.push(("b_deal", t));
        }
        let mut base = self.hud.base.clone();
        clear_kids(&base);
        let up = self.stacks[self.hs].n > 0;
        let read = up && self.casts_left();
        let book = Tile {
            key: "b_book",
            name: if !up { "Книга мовчить" } else if read { "Книга магії" } else { "Наступного раунду" },
            tip: "Книга магії\nЗакляття раз на раунд, у хід будь-якого твого загону. Ходу не забирає.",
            edge: rgb(0.45, 0.65, 1.0),
            on: free && read,
            wait: 0,
        };
        let mut put = |k: &'static str, t: Gd<Control>| {
            base.add_child(&t);
            self.hud.keys.push((k, t));
        };
        put("b_book", tile(&painted("bt_book", "book_open", 58.0, rgb(0.6, 0.78, 1.0)), book, battle::do_book));
        let l = crate::pet::acts();
        if let Some(id) = g::g().pet.filter(|_| !l.is_empty()) {
            let wait = l.iter().map(|a| self.cds.get(a).copied().unwrap_or(0)).min().unwrap_or(0);
            let d = crate::pet::def(&id);
            let tip = format!("{}, {}\nВміє: {}. Ходу не забирає.", d.name, d.kind, l.iter().map(|a| db().m.acts[a].name.as_str()).collect::<Vec<_>>().join(", "));
            put("b_pet", tile(&pic(&crate::pet::unit_id(&id), 46.0), Tile { key: "b_pet", name: &d.name, tip: &tip, edge: rgb(0.5, 0.85, 0.5), on: free && wait == 0, wait }, battle::do_pet));
        }
        let waited = mine.is_some_and(|c| self.stacks[c].waited);
        put("b_wait", tile(&painted("bt_wait", "hourglass", 58.0, TEXT), Tile { key: "b_wait", name: "Чекати", tip: "Чекати\nЗагін походить наприкінці раунду.", edge: COPPER, on: free && !waited, wait: 0 }, battle::do_wait));
        put("b_def", tile(&painted("bt_guard", "shield", 58.0, TEXT), Tile { key: "b_def", name: "Захист", tip: "Захист\nЗагін закінчує хід і до наступного дістає менше шкоди.", edge: COPPER, on: free, wait: 0 }, battle::do_guard));
    }
    pub fn hover(&mut self) {
        if battle::BARE.get() {
            return;
        }
        let act = self.player_turn && !self.busy;
        let (t, c) = match self.mode {
            Mode::Abil if act => (format!("{}: обери ціль", self.stacks[self.me()].abil().unwrap().name), GOLD),
            Mode::Pet(id) if act => (format!("{}: обери ціль", db().m.acts[&id].name), rgb(0.6, 1.0, 0.65)),
            Mode::Spell(s) if act => (format!("{}: обери {}", db::spell(&s).name, if db::spell(&s).target == Kind::Cell { "вільний гекс" } else { "ціль" }), db::spell(&s).col),
            Mode::Carry(_) if act => ("Куди нести: обери вільний гекс".into(), GOLD),
            Mode::Hop(_) if act => ("Перехід: обери вільний гекс".into(), db::spell("hop").col),
            _ if act && !self.stabs(self.me(), &self.route()).is_empty() => {
                let l: Vec<&str> = self.stabs(self.me(), &self.route()).into_iter().map(|q| self.stacks[q].u.name.as_str()).collect();
                (format!("Ударять навздогін: {}", l.join(", ")), rgb(1.0, 0.45, 0.35))
            }
            _ if act && self.tapped >= 0 && self.tapped == self.cursor && self.intent() != battle::Intent::None => ("Торкнись ще раз, щоб підтвердити".into(), rgb(0.7, 1.0, 0.75)),
            _ => (String::new(), GOLD),
        };
        // рядок один: або номер раунду, або підказка
        self.hud.round.set_visible(t.is_empty());
        self.hud.mode.set_visible(!t.is_empty());
        self.hud.mode.set_text(&t);
        self.hud.mode.set_modulate(c);
        let s = self.target().or(self.cur).filter(|i| self.stacks[*i].n > 0);
        let Some(i) = s else { return };
        // рамка не перемальовується, доки курсор на тому самому загоні
        if self.hud.seen == Some((i, self.stacks[i].top)) {
            return;
        }
        self.hud.seen = Some((i, self.stacks[i].top));
        let s = &self.stacks[i];
        let mut h = self.hud.info.clone();
        clear_kids(&h);
        let mine = s.side == 0;
        let col = if mine { GOLD } else { rgb(1.0, 0.55, 0.35) };
        let mut face = vb(0);
        pass(&face);
        let mut look = panel(&style(rgba(0.12, 0.1, 0.1, 0.9), col.with_alpha(0.9), 2, 6, 1.0));
        pass(&look);
        look.add_child(&pic(&s.id, 82.0));
        let mut key = hint("b_info", "", 13).0;
        key.set_v_size_flags(SizeFlags::SHRINK_END);
        look.add_child(&key);
        face.add_child(&look);
        h.add_child(&face);
        let mut v = vb(-1);
        expand(&v);
        pass(&v);
        h.add_child(&v);
        let line = |t: &str, z: i32, c: Color| {
            let mut l = label(t, z, c);
            // дрібнішає рівно настільки, щоб рядок уміщався
            let f = theme().get_default_font().unwrap();
            let mut n = sz(z);
            while n > 11 && f.get_string_size_ex(t).font_size(n).done().x > LINE {
                n -= 1;
            }
            l.remove_meta("sz");
            l.add_theme_font_size_override("font_size", n);
            l.set_text_overrun_behavior(text_server::OverrunBehavior::TRIM_ELLIPSIS);
            l.set_clip_text(true);
            l
        };
        let mut head = title(&if s.n0 == 1 { s.u.name.clone() } else { format!("{}: {}", s.u.name, s.n) }, 21, col);
        head.set_clip_text(true);
        v.add_child(&head);
        let plus = |k: &str| if mine { g::stat(k) } else { 0 };
        v.add_child(&line(&format!("Здоров'я {}/{}   Атака {}   Захист {}", s.top, s.u.hp, s.u.atk + plus("atk"), s.u.def + plus("def")), 16, TEXT));
        let kind = if i == self.hs { String::new() } else if s.u.shots > 0 { format!("Дальній бій, стріл {}   ", s.shots) } else { "Ближній бій   ".into() };
        v.add_child(&line(&format!("{kind}Шкода {}-{}   Хід {}", s.u.dmg[0], s.u.dmg[1], s.u.spd), 16, TEXT));
        let stone = format!("шкода по них -{}%", s.stone);
        let curse = format!("прокляті +{}%", s.curse.0 + s.mark);
        let fury = format!("лють +{}%", s.fury.0);
        let wind = format!("вітер +{}", s.wind.0);
        let sick = format!("отрута {} на раунд", s.poison.0);
        let ef: Vec<&str> = [(s.guard, "захист"), (s.lure > 0, "кличуть ворогів на себе"), (s.hush > 0, "німота: без умінь"), (s.spears, "стіна списів"), (s.sweep, "готує замах"), (s.weak > 0, "налякані"), (s.rage > 0, "натхнені"), (s.frozen, "скуті кригою"), (s.curse.0 + s.mark > 0, &curse), (s.fury.0 > 0, &fury), (s.wind.0 > 0, &wind), (s.poison.1 > 0, &sick), (s.slow, "приголомшені"), (s.stone > 0, &stone), (!s.retal, "уже відповідав")].into_iter().filter(|q| q.0).map(|q| q.1).collect();
        let more = s.plus.tell();
        let ef: Vec<&str> = more.iter().map(|q| q.as_str()).chain(ef).collect();
        let own = if !mine { s.abil().map(|a| format!("Уміння: {}{}", a.name, if s.cd > 0 { format!(", через {} р.", s.cd) } else { String::new() })) } else { None };
        let last = if !ef.is_empty() {
            (format!("Стан: {}", ef.join(", ")), rgb(0.7, 0.85, 1.0))
        } else if let Some(t) = own {
            (t, rgb(1.0, 0.75, 0.55))
        } else {
            (s.u.trait_name.clone(), DIM)
        };
        v.add_child(&line(&last.0, 16, last.1));
        let mut tip = format!("{}\n{}", s.u.trait_name, s.u.trait_text);
        if let Some(r) = db::race_of(&s.id) {
            let on = !self.kin_of(i).is_empty();
            tip += &format!("\n{}, риса народу «{}» {}\n{}", r.name, r.trait_name, if on { "діє" } else { "спить: треба три загони" }, r.trait_text);
        }
        if let Some(mut p) = h.get_parent().and_then(|p| p.try_cast::<Control>().ok()) {
            p.set_tooltip_text(&g::call(&tip));
        }
    }
    pub fn pop(&mut self, s: usize, t: &str, c: Color) {
        let s = &self.stacks[s];
        let p = s.pos() + v3(0.0, s.u.height() * battle::grow(s.u) + 0.3, 0.0);
        self.pop_at(p, t, c);
    }
    pub fn pop_at(&mut self, p: Vector3, t: &str, c: Color) {
        self.hud.pops.push((p, g::call(t), c, 0.0));
    }
    pub fn tick_pops(&mut self, dt: f32) {
        let k = dt * self.fast;
        self.hud.pops.iter_mut().for_each(|p| p.3 += k);
        self.hud.pops.retain(|p| p.3 < 1.7);
        self.hud.root.queue_redraw();
    }
    /// Малює прапорці над загонами, прогноз і числа, що спливають.
    fn paint(&self, c: &mut Gd<Control>) {
        let cam = &self.cam;
        let see = root().get_visible_rect().size;
        let k = v2(c.get_size().x / see.x, c.get_size().y / see.y);
        let to = |p: Vector3| {
            let q = cam.unproject_position(p);
            v2(q.x * k.x, q.y * k.y)
        };
        let eye = cam.get_position();
        let mut l: Vec<usize> = (0..self.stacks.len()).filter(|i| self.stacks[*i].n > 0).collect();
        l.sort_by(|a, b| eye.distance_squared_to(self.stacks[*b].pos()).total_cmp(&eye.distance_squared_to(self.stacks[*a].pos())));
        for i in l {
            let s = &self.stacks[i];
            let wp = s.pos() + v3(0.0, s.u.height() * battle::grow(s.u), 0.0);
            if cam.is_position_behind(wp) {
                continue;
            }
            let p = to(wp);
            let mine = s.side == 0;
            let col = if mine { rgb(0.16, 0.34, 0.6) } else { rgb(0.62, 0.17, 0.08) }.lerp(Color::WHITE, (s.flash * 0.7) as f64);
            let w = 23.0;
            // прапорець на держаку
            for (q, t) in [(rgb(0.12, 0.08, 0.05), 5.0), (rgb(0.6, 0.45, 0.25), 2.5)] {
                c.draw_line_ex(p + v2(-w, 4.0), p + v2(-w, -34.0), q).width(t).done();
            }
            let mut f: PackedVector2Array = [(-w, -33.0), (w + 6.0, -33.0), (w - 1.0, -20.0), (w + 6.0, -7.0), (-w, -7.0)].iter().map(|q| p + v2(q.0, q.1)).collect();
            c.draw_colored_polygon(&f, col);
            f.push(p + v2(-w, -33.0));
            let gold = self.cur == Some(i) || i == self.hs;
            c.draw_polyline_ex(&f, if gold { GOLD } else { rgba(0.05, 0.03, 0.03, 0.9) }).width(if gold { 2.5 } else { 1.5 }).antialiased(true).done();
            // здоров'я числом мають герой, ватажки й великі одинаки; загони показують, скільки в них воїнів
            let lone = s.n0 == 1 && (s.u.boss || s.u.big > 0 || self.chief() == Some(i));
            let num = if i == self.hs || lone { s.top } else { s.n };
            text(c, p + v2(-1.0, -12.0), &num.to_string(), if num < 100 { 23 } else { 20 }, Color::WHITE);
            let life = s.top as f32 / s.u.hp as f32;
            c.draw_rect(Rect2::new(p + v2(-w, -4.0), v2(w * 2.0, 4.0)), rgba(0.0, 0.0, 0.0, 0.7));
            c.draw_rect(Rect2::new(p + v2(-w, -4.0), v2(w * 2.0 * life, 4.0)), if mine { rgb(0.5, 0.85, 0.35) } else { rgb(0.95, 0.45, 0.2) });
            // чим б'ється: меч чи лук
            if i != self.hs {
                let far = s.u.shots > 0;
                let r = Rect2::new(p + v2(-w - 23.0, -32.0), v2(19.0, 19.0));
                c.draw_circle(r.position + r.size * 0.5, 11.5, rgba(0.05, 0.04, 0.035, 0.8));
                c.draw_texture_rect_ex(&res::<Texture2D>(if far { "res://assets/icons/bow2.png" } else { "res://assets/icons/sword.png" }), r, false).modulate(if far { rgb(0.65, 0.88, 1.0) } else { rgb(1.0, 0.8, 0.52) }).done();
            }
            for k in 0..s.rank {
                c.draw_circle(p + v2(-w + 6.0 + k as f32 * 9.0, -39.0), 3.6, rgb(0.1, 0.06, 0.03));
                c.draw_circle(p + v2(-w + 6.0 + k as f32 * 9.0, -39.0), 2.8, GOLD);
            }
            // кольорові крапки станів праворуч від прапорця
            let marks = [(s.frozen, rgb(0.5, 0.9, 1.0)), (s.poison.1 > 0, rgb(0.5, 1.0, 0.35)), (s.curse.0 + s.mark > 0, rgb(0.8, 0.45, 1.0)), (s.fury.0 > 0 || s.rage > 0, rgb(1.0, 0.45, 0.25)), (s.wind.0 > 0, rgb(0.75, 1.0, 0.9))];
            for (k, m) in marks.iter().filter(|m| m.0).enumerate() {
                c.draw_circle(p + v2(w + 12.0 + (k / 2) as f32 * 11.0, -6.0 + (k % 2) as f32 * 11.0), 4.5, m.1);
            }
            if s.guard || s.stone > 0 {
                c.draw_circle(p + v2(w + 12.0, -20.0), 7.0, if s.guard { rgb(0.6, 0.8, 1.0) } else { rgb(0.65, 0.75, 0.5) });
            }
        }
        let fc = self.forecast();
        if let Some(t) = self.target() {
            let p = to(self.stacks[t].pos()) + v2(0.0, 38.0);
            for (i, x) in fc.iter().enumerate() {
                let (s, col) = if i == 0 { (23, rgb(1.0, 0.93, 0.8)) } else { (18, rgb(1.0, 0.75, 0.5)) };
                text(c, p + v2(0.0, i as f32 * 24.0), x, s, col);
            }
        }
        for (p, t, col, age) in &self.hud.pops {
            if !cam.is_position_behind(*p) {
                text(c, to(*p) - v2(0.0, 44.0 + age * 34.0), t, 28, col.with_alpha(((1.7 - age) * 2.0).clamp(0.0, 1.0)));
            }
        }
    }

    // ---------- книга заклять ----------
    pub fn book_open(&self) -> bool {
        self.hud.book.is_some()
    }
    pub fn close_book(&mut self) {
        if let Some(b) = self.hud.book.take() {
            kill(Some(b));
            snd::play("close", 0.6);
        }
    }
    pub fn open_book(&mut self) {
        let mana = format!("Мана {}/{}", self.mana, g::stat("mana_max"));
        let note = if self.casts_left() { "" } else { "Цього раунду закляття вже використано." };
        let l: Vec<Leaf> = db()
            .m
            .spells
            .iter()
            .filter(|(id, _)| g::knows(id))
            .map(|(id, d)| Leaf {
                id: *id,
                col: d.col,
                name: format!("{} {}", d.name, "I".repeat(spell_level(id) as usize)),
                sub: format!("{}, мана {}", d.school, spell_cost(id)),
                text: d.text.replace("%d", &spell_power(id).to_string()).replace("%%", "%"),
                on: self.can_cast(id),
            })
            .collect();
        self.sheet("Книга заклять", &mana, note, l, |id| {
            let mut x = bm();
            x.close_book();
            x.mode = Mode::Spell(id);
            x.snap_target();
            x.aim();
            x.refresh();
        });
    }
    /// Список бойових дій героїні.
    pub fn open_acts(&mut self) {
        let l: Vec<Leaf> = g::acts()
            .into_iter()
            .map(|id| {
                let a = &db().m.acts[&id];
                let n = battle::act_wait(self, &id);
                Leaf { id, col: GOLD, name: a.name.clone(), sub: if n > 0 { format!("Буде готове через {n} р.") } else { "Готове".into() }, text: g::act_text(&id), on: n == 0 }
            })
            .collect();
        self.sheet("Уміння героїні", "", "", l, |id| {
            bm().close_book();
            battle::pick_act(id);
        });
    }
    /// Вміння помічника: окрема кнопка, хід лишається за загоном.
    pub fn open_pet(&mut self) {
        let l: Vec<Leaf> = crate::pet::acts()
            .into_iter()
            .map(|id| {
                let a = &db().m.acts[&id];
                let n = battle::act_wait(self, &id);
                let (r, have, need) = crate::pet::rank_of(&id);
                let more = crate::pet::next_here(&id);
                let part = if need > 0 { format!("ранг {r}, {have}/{need}") } else { format!("ранг {r}") };
                Leaf { id, col: rgb(0.6, 0.95, 0.6), name: a.name.clone(), sub: if n > 0 { format!("Через {n} р., {part}") } else { format!("Готове, {part}") }, text: format!("{}\n\n{more}", g::act_text(&id)), on: n == 0 }
            })
            .collect();
        let name = g::g().pet.map_or(String::new(), |p| crate::pet::def(&p).name.clone());
        self.sheet(&name, "Ходу не забирає", "", l, |id| {
            bm().close_book();
            battle::pick_pet(id);
        });
    }
    /// Вікно з картками: ліворуч сітка, праворуч опис вибраної.
    fn sheet(&mut self, head: &str, side: &str, note: &str, l: Vec<Leaf>, go: impl Fn(Id) + Copy + 'static) {
        self.close_book();
        snd::play("open", 0.8);
        let mut bg = ColorRect::new_alloc();
        bg.set_color(rgba(0.0, 0.0, 0.0, 0.45));
        crate::game::ui_root().add_child(&bg);
        fill(&bg);
        let mut cc = CenterContainer::new_alloc();
        bg.add_child(&cc);
        fill(&cc);
        let mut p = PanelContainer::new_alloc();
        cc.add_child(&p);
        let mut v = vb(12);
        p.add_child(&v);
        let mut h = hb(10);
        v.add_child(&h);
        h.add_child(&title(head, 34, GOLD));
        let mut m = label(side, 22, rgb(0.6, 0.8, 1.0));
        expand(&m);
        m.set_horizontal_alignment(HorizontalAlignment::RIGHT);
        h.add_child(&m);
        if !note.is_empty() {
            v.add_child(&label(note, 20, rgb(1.0, 0.7, 0.5)));
        }
        let mut row = hb(18);
        v.add_child(&row);
        let mut gr = grid(3, 10, 10);
        row.add_child(&gr);
        let mut info = vb(8);
        min_size(&info, 300.0, 250.0);
        row.add_child(&info);
        let mut first: Option<Gd<Button>> = None;
        for q in l {
            let id = q.id;
            let mut bt = button("", 0.0, move || go(id));
            min_size(&bt, 218.0, 78.0);
            gr.add_child(&bt);
            let mut c = hb(10);
            bt.add_child(&c);
            dock(&c, LayoutPreset::FULL_RECT, 9);
            pass(&c);
            c.add_child(&if db().m.spells.contains_key(&id) { spell_pic(&id, 54.0) } else { act_pic(&id, 54.0, q.col) });
            let mut t = vb(0);
            t.set_alignment(AlignmentMode::CENTER);
            pass(&t);
            c.add_child(&t);
            t.add_child(&title(&q.name, 18, TEXT));
            t.add_child(&label(&q.sub, 16, DIM));
            let (mut inf, on) = (info.clone(), q.on);
            now_on(&bt, "focus_entered", move || {
                clear_kids(&inf);
                inf.add_child(&title(&q.name, 26, q.col.lightened(0.2)));
                inf.add_child(&strong(&q.sub, 19, DIM));
                inf.add_child(&wrap(&q.text, 300.0, 21, TEXT));
            });
            if !on {
                bt.set_modulate(rgba(1.0, 1.0, 1.0, 0.5));
                bt.set_disabled(true);
                // опис видно й тоді, коли закляття зараз недоступне
                let mut b2 = bt.clone();
                now_on(&bt, "mouse_entered", move || {
                    b2.emit_signal("focus_entered", &[]);
                });
            } else if first.is_none() {
                first = Some(bt);
            }
        }
        v.add_child(&hint("b_back", "Закрити", 19).0);
        match first {
            Some(mut f) => f.grab_focus(),
            None => {
                info.add_child(&wrap("Зараз нічого не можна застосувати.", 300.0, 21, DIM));
            }
        }
        bg.set_mouse_filter(MouseFilter::STOP);
        self.hud.book = Some(bg);
    }
    /// Для геймпада: курсор одразу стає на перспективну ціль.
    pub fn snap_target(&mut self) {
        if !inp::pad() {
            return;
        }
        let l: Vec<usize> = match self.mode {
            Mode::Spell(s) if db::spell(&s).target == Kind::Cell => {
                // вільний гекс біля найближчого ворога
                let me = self.stacks[self.hs].cell;
                if let Some(c) = (0..self.cells.len() as i32).filter(|c| self.vacant(*c)).min_by_key(|c| battle::dist(*c, me)) {
                    self.cursor = c;
                }
                return;
            }
            Mode::Spell(s) => self.alive(if db::spell(&s).target == Kind::Enemy { 1 } else { 0 }),
            Mode::Pet(id) => (0..self.stacks.len()).filter(|i| self.stacks[*i].n > 0 && self.act_ok(&db().m.acts[&id], self.hs, *i)).collect(),
            _ => (0..self.stacks.len()).filter(|i| self.stacks[*i].n > 0 && self.abil_ok(self.me(), *i)).collect(),
        };
        if let Some(t) = l.into_iter().max_by_key(|i| self.stacks[*i].total()) {
            self.cursor = self.stacks[t].cell;
        }
    }
}
