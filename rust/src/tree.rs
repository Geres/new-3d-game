//! Дерево вмінь: вкладки-гілки, картки на сітці, лінії вимог, опис праворуч.
use crate::db::{Id, db};
use crate::g::{self, g};
use crate::ui::*;
use crate::util::*;
use godot::classes::control::{LayoutPreset, SizeFlags};
use godot::classes::*;
use godot::global::HorizontalAlignment;
use godot::prelude::*;
use std::rc::Rc;

const CARD: Vector2 = Vector2::new(232.0, 118.0);
const STEP: Vector2 = Vector2::new(200.0, 134.0);

/// Вміння гілки, доступні обраній героїні.
pub fn of(b: usize) -> Vec<Id> {
    let (h, c) = (g().hero, g().class);
    db().m.skills.iter().filter(|(_, d)| d.b == b && d.hero.is_none_or(|x| x == h) && d.class.is_none_or(|x| x == c)).map(|(k, _)| *k).collect()
}
/// Назва гілки: особиста зветься так, як власна навичка героїні.
pub fn branch_name(b: usize) -> String {
    let n = &db().m.branches[b].name;
    if b == 5 {
        return db().m.classes[&g().class].name.clone();
    }
    if n.is_empty() { db().m.acts[&g::hero().act].name.clone() } else { n.clone() }
}
fn spot(id: &str) -> Vector2 {
    // стовпчики гілки стоять посередині поля
    let d = &db().m.skills[id];
    let n = of(d.b).iter().map(|q| db().m.skills[q].p[0]).max().unwrap_or(0) as f32 + 1.0;
    let step = (STEP.x * 4.0 / n).min(CARD.x + 110.0);
    let left = (STEP.x * 4.0 - (step * (n - 1.0) + CARD.x)) * 0.5;
    v2(left + d.p[0] as f32 * step, d.p[1] as f32 * STEP.y + 5.0)
}

pub struct Field {
    pub node: Gd<Control>,
    btns: Vec<(Id, Gd<Button>, Gd<TextureRect>, Gd<Label>, Gd<Control>)>,
}
impl Field {
    pub fn new(b: usize, picked: impl Fn(Id) + 'static, hovered: impl Fn(Id) + 'static) -> Field {
        let mut node = Control::new_alloc();
        min_size(&node, STEP.x * 4.0, 404.0);
        let ids = of(b);
        let mut c = node.clone();
        let list = ids.clone();
        now_on(&node, "draw", move || lines(&mut c, &list));
        let (picked, hovered) = (Rc::new(picked), Rc::new(hovered));
        let mut btns = vec![];
        for t in ids {
            let d = &db().m.skills[&t];
            let mut b = Button::new_alloc();
            b.set_size(CARD);
            b.set_position(spot(&t));
            node.add_child(&b);
            let mut row = hb(9);
            b.add_child(&row);
            dock(&row, LayoutPreset::FULL_RECT, 9);
            pass(&row);
            let i = skill_pic(&t, 92.0);
            row.add_child(&i);
            let mut v = vb(0);
            v.set_v_size_flags(SizeFlags::SHRINK_CENTER);
            pass(&v);
            row.add_child(&v);
            let mut nm = wrap(&g::call(&d.name), 114.0, 19, TEXT);
            nm.add_theme_font_override("font", &bold());
            nm.add_theme_constant_override("line_spacing", -5);
            let dots = pips(d.vals.len(), GOLD, move || g::rank_of(&t));
            v.add_child(&nm);
            v.add_child(&dots);
            let p = picked.clone();
            on(&b, "pressed", move || p(t));
            let h = hovered.clone();
            on(&b, "focus_entered", move || h(t));
            lively(&b);
            btns.push((t, b, i, nm, dots));
        }
        let mut f = Field { node, btns };
        f.refresh();
        f
    }
    pub fn first(&self) -> Gd<Button> {
        self.btns[0].1.clone()
    }
    pub fn refresh(&mut self) {
        self.node.queue_redraw();
        for (t, b, i, nm, dots) in &mut self.btns {
            let d = &db().m.skills[&*t];
            let col = db().m.branches[d.b].col;
            let r = g::rank_of(t);
            let open = g::can_learn(t);
            let (bg, edge, w) = if r > 0 { (col.darkened(0.72), col, 2) } else if open { (rgba(0.17, 0.13, 0.1, 0.97), GOLD, 2) } else { (rgba(0.1, 0.085, 0.085, 0.97), rgb(0.3, 0.26, 0.22), 1) };
            b.add_theme_stylebox_override("normal", &style(bg, edge, w, 7, 4.0));
            let hot = style(bg.lightened(0.1), Color::WHITE, 3, 7, 4.0);
            for k in ["hover", "focus", "pressed"] {
                b.add_theme_stylebox_override(k, &hot);
            }
            i.set_modulate(if r > 0 { Color::WHITE } else if open { rgb(0.72, 0.7, 0.68) } else { rgb(0.5, 0.5, 0.54) });
            nm.set_modulate(if r > 0 || open { Color::WHITE } else { rgba(1.0, 1.0, 1.0, 0.5) });
            dots.queue_redraw();
        }
    }
}

/// Лінії від вимог до вмінь; біля незакритої — потрібний ранг.
fn lines(c: &mut Gd<Control>, ids: &[Id]) {
    let f = bold();
    for t in ids {
        let d = &db().m.skills[t];
        for (q, need) in &d.req {
            let (a, z) = (spot(q) + v2(CARD.x, CARD.y * 0.5), spot(t) + v2(0.0, CARD.y * 0.5));
            let ok = g::rank_of(q) >= *need;
            let col = if ok { db().m.branches[d.b].col } else { rgb(0.38, 0.33, 0.29) };
            // сусідні рядки одного стовпчика з'єднуються збоку
            let pts = if a.x < z.x { vec![a, a + v2(10.0, 0.0), z - v2(10.0, 0.0), z] } else { vec![spot(q) + v2(CARD.x * 0.5, CARD.y), spot(t) + v2(CARD.x * 0.5, 0.0)] };
            c.draw_polyline_ex(&pts.iter().copied().collect::<PackedVector2Array>(), col).width(if ok { 4.0 } else { 2.5 }).antialiased(true).done();
            if !ok && *need > 1 {
                let m = pts[pts.len() / 2 - 1].lerp(pts[pts.len() / 2], 0.5);
                c.draw_circle(m, 11.0, rgb(0.12, 0.1, 0.09));
                c.draw_string_ex(&f, m + v2(-10.0, 6.0), &need.to_string()).alignment(HorizontalAlignment::CENTER).width(20.0).font_size(17).modulate(DIM).done();
            }
        }
    }
}
