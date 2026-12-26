//! Інтерфейс бою: черга, прапорці загонів, прогноз, книга заклять.
use crate::battle::{Battle, Mode, bm, spell_cost, spell_level, spell_power};
use crate::db::{self, Id, Kind, db};
use crate::g;
use crate::ui::*;
use crate::util::*;
use crate::{battle, inp, snd};
use godot::classes::box_container::AlignmentMode;
use godot::classes::control::{FocusMode, GrowDirection, LayoutPreset, MouseFilter, SizeFlags};
use godot::classes::*;
use godot::global::HorizontalAlignment;
use godot::prelude::*;

pub struct Hud {
    pub root: Gd<Control>,
    order: Gd<HBoxContainer>,
    round: Gd<Label>,
    mana: Gd<Label>,
    info: Gd<PanelContainer>,
    iv: Gd<VBoxContainer>,
    mode: Gd<Label>,
    ab: (Gd<HBoxContainer>, Gd<Label>),
    auto: Gd<Button>,
    speed: Gd<Button>,
    pops: Vec<(Vector3, String, Color, f32)>,
    pub book: Option<Gd<ColorRect>>,
    /// Підказки внизу, які можна натискати.
    pub keys: Vec<(&'static str, Gd<HBoxContainer>)>,
}

/// Картка у вікні заклять або дій.
struct Leaf {
    id: Id,
    icon: Id,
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
        let mut round = title("", 24, GOLD);
        outline(&mut round, 6);
        center(&mut round);
        top.add_child(&round);
        let mut order = hb(6);
        order.set_alignment(AlignmentMode::CENTER);
        pass(&order);
        top.add_child(&order);
        let mut mode = strong("", 24, Color::WHITE);
        outline(&mut mode, 8);
        center(&mut mode);
        top.add_child(&mode);
        dock(&top, LayoutPreset::TOP_WIDE, 8);

        let edge = rgba(0.52, 0.38, 0.2, 0.8);
        let mut hp = panel(&style(rgba(0.06, 0.05, 0.05, 0.75), edge, 1, 8, 8.0));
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

        // автобій і швидкість: клацнути мишею або кнопкою з підказки
        let mut ctl = hb(10);
        pass(&ctl);
        root.add_child(&ctl);
        let small = |f: fn()| {
            let mut b = Button::new_alloc();
            b.set_focus_mode(FocusMode::NONE);
            b.add_theme_font_size_override("font_size", 20);
            min_size(&b, 0.0, 38.0);
            on(&b, "pressed", f);
            b
        };
        let (auto, speed) = (small(battle::toggle_auto), small(battle::next_speed));
        for (k, b) in [("b_speed", &speed), ("b_auto", &auto)] {
            ctl.add_child(&hint(k, "", 17).0);
            ctl.add_child(b);
        }
        dock(&ctl, LayoutPreset::TOP_RIGHT, 14);
        ctl.set_h_grow_direction(GrowDirection::BEGIN);

        let mut info = panel(&style(rgba(0.06, 0.05, 0.05, 0.85), edge, 1, 8, 12.0));
        pass(&info);
        root.add_child(&info);
        let iv = vb(2);
        info.add_child(&iv);
        info.set_v_grow_direction(GrowDirection::BEGIN);
        info.set_visible(false);

        let mut hints = hb(22);
        hints.set_alignment(AlignmentMode::END);
        pass(&hints);
        root.add_child(&hints);
        let mut ab = None;
        let mut keys = vec![];
        for (k, t) in [("b_ok", "Дія"), ("b_abil", "Уміння"), ("b_book", "Закляття"), ("b_wait", "Чекати"), ("b_def", "Захист"), ("b_info", "Огляд")] {
            let h = hint(k, t, 18);
            hints.add_child(&h.0);
            // підказка водночас і кнопка: для пальця та миші
            let mut row = h.0.clone();
            row.set_mouse_filter(MouseFilter::STOP);
            min_size(&row, 0.0, 44.0);
            press_on(&row, k);
            keys.push((k, row));
            if k == "b_abil" {
                ab = Some(h);
            }
        }
        hints.set_h_grow_direction(GrowDirection::BEGIN);
        hints.set_v_grow_direction(GrowDirection::BEGIN);
        dock(&hints, LayoutPreset::BOTTOM_RIGHT, 16);
        let mut c = root.clone();
        now_on(&root, "draw", move || {
            if battle::on_field() {
                battle::b().paint(&mut c);
            }
        });
        Hud { root, order, round, mana, info, iv, mode, ab: ab.unwrap(), auto, speed, pops: vec![], book: None, keys }
    }
}

fn text(c: &mut Gd<Control>, mut p: Vector2, t: &str, size: i32, col: Color) {
    let f = bold();
    p.x -= f.get_string_size_ex(t).font_size(size).done().x * 0.5;
    c.draw_string_outline_ex(&f, p, t).font_size(size).size(8).modulate(rgba(0.03, 0.02, 0.02, col.a * 0.9)).done();
    c.draw_string_ex(&f, p, t).font_size(size).modulate(col).done();
}

impl Battle {
    pub fn refresh(&mut self) {
        let hs = &self.stacks[self.hs];
        let life = if hs.n <= 0 { "Поранена".to_string() } else { format!("Здоров'я {}/{}", hs.top, hs.u.hp) };
        let h = &mut self.hud;
        h.round.set_text(&format!("Раунд {}", self.round));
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
        if let Some(c) = self.cur.filter(|c| self.stacks[*c].side == 0) {
            let ready = self.abil_ready(c);
            let s = &self.stacks[c];
            let mut t = s.abil().map_or("Уміння".to_string(), |a| a.name.clone());
            if s.cd > 0 {
                t += &format!(" ({})", s.cd);
            }
            let ab = &mut self.hud.ab;
            ab.1.set_text(&t);
            ab.0.set_modulate(rgba(1.0, 1.0, 1.0, if ready { 1.0 } else { 0.45 }));
        }
        self.hover();
    }
    pub fn hover(&mut self) {
        let act = self.player_turn && !self.busy;
        let (t, c) = match self.mode {
            Mode::Abil if act => (format!("{}: обери ціль", self.stacks[self.me()].abil().unwrap().name), GOLD),
            Mode::Spell(s) if act => (format!("{}: обери {}", db::spell(&s).name, if db::spell(&s).target == Kind::Cell { "вільний гекс" } else { "ціль" }), db::spell(&s).col),
            Mode::Hop(_) if act => ("Перехід: обери вільний гекс".into(), db::spell("hop").col),
            _ if act && !self.stabs(self.me(), &self.route()).is_empty() => {
                let l: Vec<&str> = self.stabs(self.me(), &self.route()).into_iter().map(|q| self.stacks[q].u.name.as_str()).collect();
                (format!("Ударять навздогін: {}", l.join(", ")), rgb(1.0, 0.45, 0.35))
            }
            _ if act && self.tapped >= 0 && self.tapped == self.cursor && self.intent() != battle::Intent::None => ("Торкнись ще раз, щоб підтвердити".into(), rgb(0.7, 1.0, 0.75)),
            _ if act && self.target().is_some_and(|t| self.stacks[t].side == 1 && self.can_shoot(self.me()) && !self.sees(self.me(), t)) => ("Ціль за перешкодою: зміни позицію".into(), rgb(1.0, 0.6, 0.35)),
            _ => (String::new(), GOLD),
        };
        self.hud.mode.set_text(&t);
        self.hud.mode.set_modulate(c);
        let s = self.target().or(self.cur).filter(|i| self.stacks[*i].n > 0);
        self.hud.info.set_visible(s.is_some());
        let Some(s) = s else { return };
        let s = &self.stacks[s];
        let v = &mut self.hud.iv;
        clear_kids(v);
        let mine = s.side == 0;
        v.add_child(&title(&if s.n0 == 1 { s.u.name.clone() } else { format!("{}: {}", s.u.name, s.n) }, 25, if mine { GOLD } else { rgb(1.0, 0.55, 0.35) }));
        if s.rank > 0 {
            v.add_child(&starred(s.rank, db::RANKS[s.rank as usize].0, 18, GOLD));
        } else if s.guest {
            v.add_child(&strong("Прикликані на цей бій", 18, DIM));
        }
        let plus = |k: &str| if mine { g::stat(k) } else { 0 };
        v.add_child(&label(&format!("Здоров'я {}/{}   Атака {}   Захист {}", s.top, s.u.hp, s.u.atk + plus("atk"), s.u.def + plus("def")), 19, TEXT));
        let shots = if s.u.shots > 0 { format!("   Пострілів {}", s.shots) } else { String::new() };
        v.add_child(&label(&format!("Шкода {}-{}   Хід {}{shots}", s.u.dmg[0], s.u.dmg[1], s.u.spd), 19, TEXT));
        v.add_child(&wrap(&format!("{}: {}", s.u.trait_name, s.u.trait_text), 330.0, 18, DIM));
        if let Some(a) = s.abil() {
            let st = match (a.kind, s.cd) {
                (Kind::Passive, _) => String::new(),
                (_, 0) => ": готово".into(),
                (_, n) => format!(": через {n} р."),
            };
            v.add_child(&strong(&format!("{}{st}", a.name), 18, if s.cd == 0 { GOLD } else { DIM }));
        }
        let stone = format!("шкода по них -{}%", s.stone);
        let curse = format!("прокляті +{}%", s.curse.0 + s.mark);
        let fury = format!("лють +{}%", s.fury.0);
        let wind = format!("вітер +{}", s.wind.0);
        let sick = format!("отрута {} на раунд", s.poison.0);
        let ef: Vec<&str> = [(s.guard, "захист"), (s.lure > 0, "кличуть ворогів на себе"), (s.hush > 0, "німота: без умінь"), (s.spears, "стіна списів"), (s.sweep, "готує замах"), (s.weak > 0, "налякані"), (s.rage > 0, "натхнені"), (s.frozen, "скуті кригою"), (s.curse.0 + s.mark > 0, &curse), (s.fury.0 > 0, &fury), (s.wind.0 > 0, &wind), (s.poison.1 > 0, &sick), (s.slow, "приголомшені"), (s.stone > 0, &stone), (!s.retal, "уже відповідав")].into_iter().filter(|q| q.0).map(|q| q.1).collect();
        if !ef.is_empty() {
            v.add_child(&label(&format!("Стан: {}", ef.join(", ")), 18, rgb(0.7, 0.85, 1.0)));
        }
        dock(&self.hud.info, LayoutPreset::BOTTOM_LEFT, 16);
    }
    pub fn pop(&mut self, s: usize, t: &str, c: Color) {
        let s = &self.stacks[s];
        let p = s.pos() + v3(0.0, s.u.height() + 0.3, 0.0);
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
            let wp = s.pos() + v3(0.0, s.u.height(), 0.0);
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
            let num = if s.n0 > 1 { s.n } else { s.top };
            text(c, p + v2(-1.0, -12.0), &num.to_string(), if num < 100 { 23 } else { 20 }, Color::WHITE);
            let life = s.top as f32 / s.u.hp as f32;
            c.draw_rect(Rect2::new(p + v2(-w, -4.0), v2(w * 2.0, 4.0)), rgba(0.0, 0.0, 0.0, 0.7));
            c.draw_rect(Rect2::new(p + v2(-w, -4.0), v2(w * 2.0 * life, 4.0)), if mine { rgb(0.5, 0.85, 0.35) } else { rgb(0.95, 0.45, 0.2) });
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
                icon: d.icon,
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
                Leaf { id, icon: a.icon, col: GOLD, name: a.name.clone(), sub: if n > 0 { format!("Буде готове через {n} р.") } else { "Готове".into() }, text: g::act_text(&id), on: n == 0 }
            })
            .collect();
        self.sheet("Уміння героїні", "", "", l, |id| {
            bm().close_book();
            battle::pick_act(id);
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
            c.add_child(&icon(&q.icon, 44.0, q.col));
            let mut t = vb(0);
            t.set_alignment(AlignmentMode::CENTER);
            pass(&t);
            c.add_child(&t);
            t.add_child(&title(&q.name, 20, TEXT));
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
            _ => (0..self.stacks.len()).filter(|i| self.stacks[*i].n > 0 && self.abil_ok(self.me(), *i)).collect(),
        };
        if let Some(t) = l.into_iter().max_by_key(|i| self.stacks[*i].total()) {
            self.cursor = self.stacks[t].cell;
        }
    }
}
