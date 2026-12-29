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

/// Висота нижньої рамки.
const BAR: f32 = 126.0;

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
    disc: Gd<Control>,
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

        let mut q = panel(&card_box(COPPER.with_alpha(0.55), 14.0));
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

        // нижня рамка: ліворуч рівень і золото, посередині героїня й військо, далі кнопки, праворуч мапа
        let (plank, mut row) = plank(BAR);
        root.add_child(&plank);
        let cell = |r: &mut Gd<HBoxContainer>, w: f32| {
            let mut p = panel(&niche(COPPER));
            min_size(&p, w, 0.0);
            pass(&p);
            r.add_child(&p);
            let mut v = vb(0);
            v.set_alignment(AlignmentMode::CENTER);
            pass(&v);
            p.add_child(&v);
            v
        };
        let mut left = cell(&mut row, 246.0);
        let xp = vb(0);
        pass(&xp);
        left.add_child(&xp);
        let mut purse = hb(6);
        pass(&purse);
        left.add_child(&purse);
        purse.add_child(&icon("coins", 20.0, GOLD));
        let stats = strong("", 17, GOLD);
        let clock = label("", 15, DIM);
        purse.add_child(&stats);
        let sp = gap(0.0, 0.0);
        expand(&sp);
        purse.add_child(&sp);
        purse.add_child(&clock);

        let mut me = hb(8);
        pass(&me);
        row.add_child(&me);
        let mut face = panel(&niche(GOLD));
        pass(&face);
        face.add_child(&pic("hero", 74.0));
        me.add_child(&face);
        let mut who = vb(0);
        who.set_alignment(AlignmentMode::CENTER);
        pass(&who);
        me.add_child(&who);
        who.add_child(&title(&g::hero().name, 20, GOLD));
        let lead = label("", 14, TEXT);
        who.add_child(&lead);

        let mut army = hb(5);
        army.set_alignment(AlignmentMode::CENTER);
        pass(&army);
        expand(&army);
        row.add_child(&army);

        let mut keys = grid(2, 6, 3);
        keys.set_v_size_flags(control::SizeFlags::SHRINK_CENTER);
        pass(&keys);
        row.add_child(&keys);
        for (k, t) in [("army", "Військо"), ("map", "Карта"), ("talents", "Вміння"), ("gear", "Речі"), ("deeds", "Літопис"), ("pause", "Меню")] {
            let mut p = panel(&card_box(COPPER, 2.0));
            min_size(&p, 104.0, 25.0);
            p.set_mouse_filter(control::MouseFilter::STOP);
            let h = hint(k, t, 14);
            p.add_child(&h.0);
            press_on(&p, k);
            keys.add_child(&p);
        }
        row.add_child(&gap(142.0, 0.0));
        // мапа виступає над рамкою
        let mut disc = gap(148.0, 148.0);
        root.add_child(&disc);
        disc.set_anchors_and_offsets_preset(LayoutPreset::BOTTOM_RIGHT);
        for (s, v) in [(Side::LEFT, -156.0), (Side::RIGHT, -8.0), (Side::TOP, -154.0), (Side::BOTTOM, -6.0)] {
            disc.set_offset(s, v);
        }
        let mut dc = disc.clone();
        now_on(&disc, "draw", move || paint_disc(&mut dc));

        // підказки, що залежать від місця, висять одразу над рамкою
        let mut hints = hb(26);
        hints.set_alignment(AlignmentMode::CENTER);
        pass(&hints);
        root.add_child(&hints);
        let horse = hint("horse", "Осідлати коня", 17);
        hints.add_child(&horse.0);
        hints.add_child(&hint("sprint", "Швидше", 17).0);
        hints.set_anchors_and_offsets_preset(LayoutPreset::BOTTOM_WIDE);
        hints.set_offset(Side::TOP, -BAR - 36.0);
        hints.set_offset(Side::BOTTOM, -BAR - 8.0);

        let mut prompt = hint("use", "", 25);
        root.add_child(&prompt.0);
        prompt.0.set_visible(false);
        prompt.0.set_anchors_and_offsets_preset_ex(LayoutPreset::CENTER).resize_mode(LayoutPresetMode::MINSIZE).done();
        prompt.0.set_h_grow_direction(GrowDirection::BOTH);
        prompt.0.set_offset(Side::TOP, 130.0);
        prompt.0.set_offset(Side::BOTTOM, 170.0);

        Hud { root, army, q1, q2, stats, lead, xp: xp.upcast(), clock, prompt, horse, toasts: toast_box(), compass, disc, rev: 0 }
    }
    fn refresh(&mut self) {
        clear_kids(&self.army);
        let s = g().clone();
        for k in 0..g::SLOTS {
            match s.army.get(k) {
                Some(a) => self.army.add_child(&card_r(&a.0, a.1, a.rank(), 70.0, false)),
                None => {
                    // вільне місце у строю
                    let mut p = panel(&style(rgba(0.035, 0.03, 0.03, 0.6), rgba(0.45, 0.31, 0.18, 0.7), 1, 6, 2.0));
                    pass(&p);
                    min_size(&p, 74.0, 74.0);
                    p.set_v_size_flags(control::SizeFlags::SHRINK_BEGIN);
                    self.army.add_child(&p);
                }
            }
        }
        let q = g::quest();
        self.q1.set_text(&g::call(q.0));
        let more: Vec<String> = g::side_list().into_iter().map(|(d, t)| format!("{}: {t}", d.name)).collect();
        self.q2.set_text(&g::call(&if more.is_empty() { q.1 } else { format!("{}\n\n{}", q.1, more.join("\n")) }));
        clear_kids(&self.xp);
        self.xp.add_child(&xp_bar(232.0));
        self.stats.set_text(&s.gold.to_string());
        let free = g::free_points() > 0;
        self.lead.set_text(&format!("Лідерство {}/{}\nМана {}{}", g::used(), g::stat("lead"), g::stat("mana_max"), if free { "\nЄ очки вмінь!" } else { "" }));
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
        self.clock.set_text(&if world::w().def.cycle { format!("День {}, {:02}:{:02}", s.day, m / 60, m % 60 / 10 * 10) } else { String::new() });
        self.compass.queue_redraw();
        self.disc.queue_redraw();
        self.horse.0.set_visible(p().riding);
        self.horse.1.set_text(if p().mounted { "Спішитися" } else { "Осідлати коня" });
    }
    /// Скільки повідомлень зараз угорі.
    pub fn toasts(&self) -> i32 {
        self.toasts.get_child_count()
    }
    fn toast(&mut self, t: &str) {
        let mut b = panel(&sash());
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

/// Кругла мапа околиць: північ угорі, стрілка показує, куди дивиться героїня.
fn paint_disc(c: &mut Gd<Control>) {
    if !world::ready() || !crate::player::ready() {
        return;
    }
    let (o, r) = (v2(74.0, 74.0), 64.0f32);
    let me = p().pos();
    let k = r / 95.0; // метрів від центру до краю
    c.draw_circle(o, r + 8.0, rgb(0.1, 0.065, 0.045));
    if let Some(t) = w().chart() {
        let half = crate::terrain::half();
        let ring = |z: f32| (0..48).map(move |i| Vector2::from_angle(i as f32 * TAU / 48.0) * z);
        let pts: PackedVector2Array = ring(r).map(|q| o + q).collect();
        let uv: PackedVector2Array = ring(r / k).map(|q| (v2(me.x, me.z) + q + v2(half, half)) / (half * 2.0)).collect();
        c.draw_polygon_ex(&pts, &PackedColorArray::from([Color::WHITE])).uvs(&uv).texture(&t).done();
    }
    let put = |c: &mut Gd<Control>, q: Vector3, z: f32, col: Color, edge: bool| {
        let d = v2(q.x - me.x, q.z - me.z) * k;
        if d.length() > r - 5.0 && !edge {
            return;
        }
        let s = o + d.limit_length(Some(r - 5.0));
        c.draw_circle(s, z + 1.6, rgba(0.05, 0.03, 0.02, 0.95));
        c.draw_circle(s, z, col);
    };
    let w = w();
    let pl = p();
    for (id, s) in w.sites.iter().filter(|q| q.1.live) {
        if !id.starts_with("a_") {
            put(c, s.pos, 3.4, rgb(1.0, 0.36, 0.16), false);
        }
    }
    let mut goals = w.goals();
    goals.sort_by_key(|q| (q.main, q.aim == world::Aim::Give));
    for q in w.side_marks().into_iter().filter(|q| !goals.iter().any(|g| dist2(g.pos.x, g.pos.z, q.x, q.z) < 2.0)) {
        put(c, q, 3.6, rgb(0.6, 0.85, 1.0), false);
    }
    if !pl.mounted && pl.riding {
        put(c, pl.horse.get_position(), 3.2, rgb(0.8, 0.62, 0.4), false);
    }
    for q in &goals {
        if q.aim == world::Aim::Later {
            continue;
        }
        // цілі завдань лишаються на краю кружка, навіть коли до них далеко
        let d = v2(q.pos.x - me.x, q.pos.z - me.z) * k;
        let far = d.length() > r - 7.0;
        if far && !q.main && (q.aim == world::Aim::Take || dist2(q.pos.x, q.pos.z, me.x, me.z) > 260.0) {
            continue;
        }
        sign(c, o + d.limit_length(Some(r - 7.0)), if far { 6.5 } else { 8.5 }, q.aim, q.main);
    }
    let a = -pl.yaw;
    let dir = |t: f32, z: f32| o + Vector2::from_angle(a + t - PI * 0.5) * z;
    for (z, col) in [(1.35, rgba(0.05, 0.03, 0.02, 0.95)), (1.0, Color::WHITE)] {
        c.draw_colored_polygon(&PackedVector2Array::from([dir(0.0, 9.0 * z), dir(2.5, 7.5 * z), dir(PI, 3.0 * z), dir(-2.5, 7.5 * z)]), col);
    }
    for (z, t, col) in [(r + 5.0, 7.0, rgb(0.3, 0.06, 0.05)), (r + 9.0, 2.0, rgb(0.72, 0.47, 0.24)), (r + 1.0, 2.0, rgb(0.72, 0.47, 0.24))] {
        c.draw_arc_ex(o, z, 0.0, TAU, 72, col).width(t).antialiased(true).done();
    }
    for i in 0..24 {
        let q = o + Vector2::from_angle(i as f32 * TAU / 24.0) * (r + 5.0);
        c.draw_circle(q, 1.7, rgb(0.88, 0.62, 0.3));
    }
}

thread_local!(/// Малюнки знаків: полотно не тримає їх саме, тож вони мають жити тут.
    static ICONS: std::mem::ManuallyDrop<[Gd<Texture2D>; 2]> = std::mem::ManuallyDrop::new([world::Aim::Item, world::Aim::Foe].map(|a| res::<Texture2D>(&format!("res://assets/icons/{}.png", a.icon())))));
/// Знак цілі завдання: залитий ромб із малюнком усередині, його не сплутати зі звичайними кружками.
pub fn sign(c: &mut Gd<Control>, p: Vector2, r: f32, a: world::Aim, main: bool) {
    let col = world::aim_col(a, main);
    let k = 1.0 + 0.10 * (Time::singleton().get_ticks_msec() as f32 * 0.005).sin();
    let gem = |z: f32| PackedVector2Array::from([p + v2(0.0, -z), p + v2(z, 0.0), p + v2(0.0, z), p + v2(-z, 0.0)]);
    c.draw_colored_polygon(&gem(r * 1.55 * k), col.with_alpha(0.35));
    c.draw_colored_polygon(&gem(r * 1.28), rgba(0.05, 0.03, 0.02, 0.98));
    c.draw_colored_polygon(&gem(r * 1.12), col);
    if matches!(a, world::Aim::Give | world::Aim::Later) {
        // галочка: тут завдання здають
        c.draw_polyline_ex(&PackedVector2Array::from([p + v2(-0.5, 0.02) * r, p + v2(-0.12, 0.4) * r, p + v2(0.52, -0.38) * r]), rgb(0.1, 0.06, 0.03)).width((r * 0.3).max(1.8)).antialiased(true).done();
    } else if matches!(a, world::Aim::Talk | world::Aim::Take) {
        c.draw_string_ex(&bold(), p + v2(-r, r * 0.52), "!").alignment(HorizontalAlignment::CENTER).width(r * 2.0).font_size((r * 1.55) as i32).modulate(rgb(0.1, 0.06, 0.03)).done();
    } else {
        let z = r * if a == world::Aim::Foe { 1.35 } else { 1.05 };
        let t = ICONS.with(|i| i[(a == world::Aim::Foe) as usize].clone());
        c.draw_texture_rect_ex(&t, Rect2::new(p - v2(z, z) * 0.5, v2(z, z)), false).modulate(rgb(0.1, 0.06, 0.03)).done();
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
    let goals = w.goals();
    let mine = |q: Vector3| goals.iter().any(|g| dist2(g.pos.x, g.pos.z, q.x, q.z) < 2.0);
    let mut marks: Vec<(Vector3, Color, &str)> = vec![];
    marks.extend(w.side_marks().into_iter().filter(|q| !mine(*q) && dist2(q.x, q.z, me.x, me.z) < 260.0).map(|q| (q, rgb(0.6, 0.85, 1.0), "?")));
    marks.extend(w.sites.iter().filter(|(id, s)| s.live && !goals.iter().any(|g| g.site == Some(**id)) && (!crate::db::battle(id).again && !id.starts_with("a_") || dist2(s.pos.x, s.pos.z, me.x, me.z) < 170.0)).map(|(_, s)| (s.pos, rgb(1.0, 0.36, 0.16), "×")));
    if !p.mounted && p.riding {
        marks.push((p.horse.get_position(), rgb(0.75, 0.6, 0.4), "к"));
    }
    let far = |q: Vector3| dist2(q.x, q.z, me.x, me.z);
    marks.sort_by(|a, b| far(a.0).total_cmp(&far(b.0)));
    let mut used: Vec<f32> = goals.iter().filter(|q| bear(q.pos).abs() < span * 0.48).map(|q| wide * 0.5 + bear(q.pos) / span * wide).collect();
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
    // цілі завдань поверх усього й завжди з відстанню; ближчі малюються останніми
    let mut goals = goals;
    goals.retain(|q| q.aim != world::Aim::Later && (q.aim != world::Aim::Take || far(q.pos) < 180.0));
    goals.sort_by(|a, b| far(b.pos).total_cmp(&far(a.pos)));
    let mut told: Vec<f32> = vec![];
    for q in goals.iter().rev() {
        let x = wide * 0.5 + (bear(q.pos) / span).clamp(-0.475, 0.475) * wide;
        if (q.main || q.aim == world::Aim::Give || bear(q.pos).abs() < span * 0.48) && told.iter().all(|u| (u - x).abs() > 52.0) {
            told.push(x);
            let t = format!("{} м", far(q.pos) as i32);
            c.draw_string_outline_ex(&f, v2(x - 40.0, 55.0), &t).alignment(HorizontalAlignment::CENTER).width(80.0).font_size(18).size(7).modulate(rgba(0.0, 0.0, 0.0, 0.85)).done();
            put(c, x, 55.0, 80.0, &t, 18, world::aim_col(q.aim, q.main).lightened(0.3));
        }
    }
    for q in &goals {
        let x = wide * 0.5 + (bear(q.pos) / span).clamp(-0.475, 0.475) * wide;
        // побічні цілі за спиною не громадяться по краях, головна видна завжди
        // виконане теж видно завжди: інакше забувається, куди його нести
        if q.main || q.aim == world::Aim::Give || bear(q.pos).abs() < span * 0.48 {
            sign(c, v2(x, 21.0), 14.0, q.aim, q.main);
        }
    }
    let m = wide * 0.5;
    c.draw_colored_polygon(&PackedVector2Array::from([v2(m - 6.0, 3.0), v2(m + 6.0, 3.0), v2(m, 11.0)]), GOLD);
}
