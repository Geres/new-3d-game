//! Інтерфейс мандрівки: компас угорі, завдання праворуч, військо внизу.
use crate::g::{self, g};
use crate::player::p;
use crate::ui::*;
use crate::util::*;
use crate::world::{Act, w};
use crate::{game, rt, world};
use godot::classes::box_container::AlignmentMode;
use godot::classes::control::{GrowDirection, LayoutPreset, LayoutPresetMode};
use godot::classes::*;
use godot::builtin::Side;
use godot::global::HorizontalAlignment;
use godot::prelude::*;

pub struct Hud {
    pub root: Gd<Control>,
    army: Gd<HBoxContainer>,
    q1: Gd<Label>,
    q2: Gd<Label>,
    stats: Gd<Label>,
    lead: Gd<Label>,
    xp: Gd<Control>,
    clock: Gd<Label>,
    prompt: (Gd<HBoxContainer>, Gd<Label>),
    horse: (Gd<HBoxContainer>, Gd<Label>),
    toasts: Gd<VBoxContainer>,
    compass: Gd<Control>,
    rev: u64,
}
impl Hud {
    pub fn new() -> Hud {
        let mut root = Control::new_alloc();
        game::under(&root);
        fill(&root);
        pass(&root);
        let mut compass = gap(620.0, 56.0);
        root.add_child(&compass);
        compass.set_anchors_and_offsets_preset(LayoutPreset::CENTER_TOP);
        for (s, v) in [(Side::LEFT, -310.0), (Side::RIGHT, 310.0), (Side::TOP, 12.0), (Side::BOTTOM, 68.0)] {
            compass.set_offset(s, v);
        }
        let mut c = compass.clone();
        now_on(&compass, "draw", move || paint(&mut c));

        let mut q = panel(&style(rgba(0.06, 0.05, 0.05, 0.6), NONE, 0, 6, 14.0));
        pass(&q);
        let mut v = vb(2);
        pass(&v);
        let (q1, q2) = (title("", 24, GOLD), wrap("", 270.0, 20, TEXT));
        v.add_child(&q1);
        v.add_child(&q2);
        q.add_child(&v);
        root.add_child(&q);
        dock(&q, LayoutPreset::TOP_RIGHT, 16);
        q.set_h_grow_direction(GrowDirection::BEGIN);

        let mut st = vb(0);
        pass(&st);
        root.add_child(&st);
        st.set_position(v2(20.0, 16.0));
        let mut stats = strong("", 22, GOLD);
        let mut lead = label("", 19, TEXT);
        let mut clock = label("", 18, DIM);
        let xp = vb(0);
        pass(&xp);
        st.add_child(&xp);
        for l in [&mut stats, &mut lead, &mut clock] {
            outline(l, 6);
            st.add_child(&*l);
        }

        let mut bot = vb(8);
        bot.set_alignment(AlignmentMode::END);
        pass(&bot);
        root.add_child(&bot);
        let mut army = hb(8);
        let mut hints = hb(26);
        for r in [&mut army, &mut hints] {
            r.set_alignment(AlignmentMode::CENTER);
            pass(r);
            bot.add_child(&*r);
        }
        let horse = hint("horse", "Осідлати коня", 18);
        hints.add_child(&horse.0);
        for (k, t) in [("sprint", "Швидше"), ("army", "Військо"), ("map", "Карта"), ("talents", "Вміння"), ("gear", "Речі"), ("deeds", "Літопис"), ("pause", "Меню")] {
            hints.add_child(&hint(k, t, 18).0);
        }
        dock(&bot, LayoutPreset::BOTTOM_WIDE, 12);
        bot.set_v_grow_direction(GrowDirection::BEGIN);

        let mut prompt = hint("use", "", 25);
        root.add_child(&prompt.0);
        prompt.0.set_visible(false);
        prompt.0.set_anchors_and_offsets_preset_ex(LayoutPreset::CENTER).resize_mode(LayoutPresetMode::MINSIZE).done();
        prompt.0.set_h_grow_direction(GrowDirection::BOTH);
        prompt.0.set_offset(Side::TOP, 130.0);
        prompt.0.set_offset(Side::BOTTOM, 170.0);

        Hud { root, army, q1, q2, stats, lead, xp: xp.upcast(), clock, prompt, horse, toasts: toast_box(), compass, rev: 0 }
    }
    fn refresh(&mut self) {
        clear_kids(&self.army);
        let s = g().clone();
        self.army.add_child(&card("hero", s.level, 68.0, false));
        for a in &s.army {
            self.army.add_child(&card_r(&a.0, a.1, a.rank(), if s.army.len() < 8 { 68.0 } else { 58.0 }, false));
        }
        let q = g::quest();
        self.q1.set_text(&g::call(q.0));
        let more: Vec<String> = g::side_list().into_iter().map(|(d, t)| format!("{}: {t}", d.name)).collect();
        self.q2.set_text(&g::call(&if more.is_empty() { q.1 } else { format!("{}\n\n{}", q.1, more.join("\n")) }));
        clear_kids(&self.xp);
        self.xp.add_child(&xp_bar(296.0));
        self.stats.set_text(&format!("{} золота", s.gold));
        self.lead.set_text(&format!("Лідерство {} на загін{}", g::stat("lead"), if s.points + s.hpoints + s.kpoints > 0 { "     Є очки вмінь!" } else { "" }));
    }
    pub fn say(&mut self, t: &str) {
        self.prompt.0.set_visible(!t.is_empty());
        if !t.is_empty() {
            self.prompt.1.set_text(t);
        }
    }
    pub fn process(&mut self) {
        if self.rev != g::rev() {
            self.rev = g::rev();
            self.refresh();
        }
        while let Some(t) = g::next_toast() {
            self.toast(&t);
        }
        if !self.root.is_visible() {
            return;
        }
        let s = g();
        let m = (s.clock * 1440.0) as i32;
        self.clock.set_text(&if world::w().def.cycle { format!("День {}, {:02}:{:02}{}", s.day, m / 60, m % 60 / 10 * 10, if g::night() { ", ніч" } else { "" }) } else { String::new() });
        self.compass.queue_redraw();
        self.horse.0.set_visible(p().riding);
        self.horse.1.set_text(if p().mounted { "Спішитися" } else { "Осідлати коня" });
    }
    /// Скільки повідомлень зараз угорі.
    pub fn toasts(&self) -> i32 {
        self.toasts.get_child_count()
    }
    fn toast(&mut self, t: &str) {
        let mut b = panel(&style(rgba(0.06, 0.05, 0.05, 0.8), rgba(0.7, 0.5, 0.25, 0.8), 1, 6, 10.0));
        pass(&b);
        b.add_child(&label(t, 22, TEXT));
        shrink(&b, true);
        b.set_modulate(rgba(1.0, 1.0, 1.0, 0.0));
        self.toasts.add_child(&b);
        // повідомлення висять довго: більше чотирьох разом закривали б огляд
        while self.toasts.get_child_count() > 4 {
            let Some(old) = self.toasts.get_child(0) else { break };
            self.toasts.remove_child(&old);
            kill(Some(old));
        }
        slide(&b, "modulate:a", 1.0f32, 0.25);
        rt::spawn(async move {
            rt::sleep(11.4).await;
            if b.is_instance_valid() {
                slide(&b, "modulate:a", 0.0f32, 0.6);
            }
            rt::sleep(0.7).await;
            if b.is_instance_valid() {
                kill(Some(b));
            }
        });
    }
}
/// Повідомлення видно і в мандрівці, і в бою, але вікна їх перекривають.
fn toast_box() -> Gd<VBoxContainer> {
    let mut t = vb(6);
    game::ui_root().add_child(&t);
    pass(&t);
    t.set_anchors_and_offsets_preset(LayoutPreset::CENTER_TOP);
    t.set_offset(Side::TOP, 104.0);
    t.set_h_grow_direction(GrowDirection::BOTH);
    t
}
impl Drop for Hud {
    fn drop(&mut self) {
        kill(Some(self.root.clone()));
        kill(Some(self.toasts.clone()));
    }
}

fn paint(c: &mut Gd<Control>) {
    if !world::ready() || !crate::player::ready() {
        return;
    }
    let (w, p) = (w(), p());
    let wide = c.get_size().x;
    let f = bold();
    c.draw_style_box(&style(rgba(0.05, 0.04, 0.04, 0.55), NONE, 0, 16, 0.0), Rect2::new(v2(0.0, 6.0), v2(wide, 32.0)));
    let hd = -p.yaw; // 0 — північ (-Z), за годинниковою
    let span = rad(150.0);
    let me = p.pos();
    let put = |c: &mut Gd<Control>, x: f32, y: f32, w: f32, t: &str, s: i32, col: Color| {
        c.draw_string_ex(&f, v2(x - w * 0.5, y), t).alignment(HorizontalAlignment::CENTER).width(w).font_size(s).modulate(col).done();
    };
    for i in 0..24 {
        let d = wrap_pi(i as f32 * TAU / 24.0 - hd);
        if d.abs() > span * 0.5 {
            continue;
        }
        let x = wide * 0.5 + d / span * wide;
        let fade = 1.0 - (d.abs() / (span * 0.5)).powi(3);
        if i % 6 == 0 {
            put(c, x, 30.0, 40.0, ["Пн", "Сх", "Пд", "Зх"][i / 6], 22, TEXT.with_alpha(fade));
        } else {
            c.draw_line_ex(v2(x, 17.0), v2(x, if i % 3 != 0 { 27.0 } else { 31.0 }), DIM.with_alpha(fade * 0.7)).width(1.5).done();
        }
    }
    let bear = |q: Vector3| wrap_pi((q.x - me.x).atan2(-(q.z - me.z)) - hd);
    // помічник чує скарби здалеку, зокрема й скрині
    let nose = crate::pet::sense();
    for u in w.uses.iter().filter(|u| (matches!(u.act, Act::Find(..)) || nose.is_some() && matches!(u.act, Act::Box { .. })) && dist2(u.pos.x, u.pos.z, me.x, me.z) < nose.unwrap_or(26.0)) {
        let e = bear(u.pos);
        if e.abs() < span * 0.48 {
            c.draw_circle(v2(wide * 0.5 + e / span * wide, 22.0), 4.5, rgba(1.0, 0.88, 0.5, 0.95));
        }
    }
    let mut marks: Vec<(Vector3, Color, &str)> = w.marks().into_iter().map(|q| (q, GOLD, "!")).collect();
    marks.extend(w.side_marks().into_iter().filter(|q| dist2(q.x, q.z, me.x, me.z) < 260.0).map(|q| (q, rgb(0.6, 0.85, 1.0), "?")));
    marks.extend(w.sites.iter().filter(|(id, s)| s.live && (!crate::db::battle(id).again && !id.starts_with("a_") || dist2(s.pos.x, s.pos.z, me.x, me.z) < 170.0)).map(|(_, s)| (s.pos, rgb(1.0, 0.36, 0.16), "×")));
    if !p.mounted && p.riding {
        marks.push((p.horse.get_position(), rgb(0.75, 0.6, 0.4), "к"));
    }
    let far = |q: Vector3| dist2(q.x, q.z, me.x, me.z);
    marks.sort_by(|a, b| far(a.0).total_cmp(&far(b.0)));
    let mut used: Vec<f32> = vec![];
    for (q, col, t) in marks {
        let d = bear(q);
        let x = wide * 0.5 + (d / span).clamp(-0.485, 0.485) * wide;
        c.draw_circle(v2(x, 22.0), 12.0, rgba(0.05, 0.04, 0.04, 0.9));
        c.draw_arc_ex(v2(x, 22.0), 12.0, 0.0, TAU, 24, col).width(2.0).antialiased(true).done();
        put(c, x, 29.0, 24.0, t, 20, col);
        if d.abs() < 0.35 && used.iter().all(|u| (u - x).abs() > 46.0) {
            used.push(x);
            let t = format!("{} м", far(q) as i32);
            c.draw_string_outline_ex(&f, v2(x - 40.0, 54.0), &t).alignment(HorizontalAlignment::CENTER).width(80.0).font_size(17).size(6).modulate(rgba(0.0, 0.0, 0.0, 0.8)).done();
            put(c, x, 54.0, 80.0, &t, 17, TEXT);
        }
    }
    let m = wide * 0.5;
    c.draw_colored_polygon(&PackedVector2Array::from([v2(m - 6.0, 3.0), v2(m + 6.0, 3.0), v2(m, 11.0)]), GOLD);
}
