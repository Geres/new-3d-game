//! Кругле дерево талантів: чотири шляхи, три кільця.
use crate::db::{Id, db};
use crate::g::{self, g};
use crate::ui::*;
use crate::util::*;
use godot::classes::control::{LayoutPreset, LayoutPresetMode};
use godot::builtin::Side;
use godot::classes::*;
use godot::global::HorizontalAlignment;
use godot::prelude::*;
use std::rc::Rc;

const RAD: [f32; 4] = [0.0, 112.0, 192.0, 274.0];
const O: Vector2 = Vector2::new(310.0, 310.0);
fn base(p: &str) -> f32 {
    match p {
        "order" => 225.0,
        "power" => 315.0,
        "anarchy" => 135.0,
        _ => 45.0,
    }
}
fn at(t: &str) -> Vector2 {
    let l = &db().m.talents;
    let d = &l[t];
    let same: Vec<Id> = l.iter().filter(|(_, q)| q.path == d.path && q.ring == d.ring).map(|(k, _)| *k).collect();
    let i = same.iter().position(|k| *k == *t).unwrap();
    let a = base(&d.path) + if same.len() == 1 { 0.0 } else { [-23.0, 23.0][i] };
    O + Vector2::from_angle(rad(a)) * RAD[d.ring as usize]
}

pub struct Wheel {
    pub node: Gd<Control>,
    btns: Vec<(Id, Gd<Button>, Gd<TextureRect>)>,
}
impl Wheel {
    pub fn new(picked: impl Fn(Id) + 'static, hovered: impl Fn(Id) + 'static) -> Self {
        let mut node = Control::new_alloc();
        min_size(&node, 620.0, 620.0);
        let mut c = node.clone();
        now_on(&node, "draw", move || draw(&mut c));
        let (picked, hovered) = (Rc::new(picked), Rc::new(hovered));
        let mut btns = vec![];
        for (t, d) in &db().m.talents {
            let t = *t;
            let mut b = Button::new_alloc();
            b.set_size(v2(66.0, 66.0));
            b.set_position(at(&t) - v2(33.0, 33.0));
            node.add_child(&b);
            let mut i = icon(&d.icon, 0.0, Color::WHITE);
            i.set_anchors_and_offsets_preset_ex(LayoutPreset::FULL_RECT).resize_mode(LayoutPresetMode::MINSIZE).margin(14).done();
            b.add_child(&i);
            let p = picked.clone();
            on(&b, "pressed", move || p(t));
            let h = hovered.clone();
            on(&b, "focus_entered", move || h(t));
            lively(&b);
            btns.push((t, b, i));
        }
        // сусіди для хрестовини й стіка: найближчий талант у потрібному напрямку
        for (t, b, _) in &btns {
            for (side, dir) in [(Side::LEFT, v2(-1.0, 0.0)), (Side::RIGHT, v2(1.0, 0.0)), (Side::TOP, v2(0.0, -1.0)), (Side::BOTTOM, v2(0.0, 1.0))] {
                let best = btns
                    .iter()
                    .filter(|q| q.0 != *t)
                    .filter_map(|q| {
                        let v = at(&q.0) - at(t);
                        let c = v.normalized().dot(dir);
                        (c >= 0.55).then(|| (v.length() / (c * c), &q.1))
                    })
                    .min_by(|a, b| a.0.total_cmp(&b.0));
                if let Some((_, k)) = best {
                    b.clone().set_focus_neighbor(side, &format!("../{}", k.get_name()));
                }
            }
        }
        let mut w = Wheel { node, btns };
        w.refresh();
        w
    }
    pub fn first(&self) -> Gd<Button> {
        self.btns.iter().find(|q| g::can_learn(&q.0)).unwrap_or(&self.btns[0]).1.clone()
    }
    pub fn refresh(&mut self) {
        for (t, b, i) in &mut self.btns {
            let c = db().m.paths[&db().m.talents[&*t].path].col;
            let (own, can) = (g::has(t), g::can_learn(t));
            let bg = if own { c.darkened(0.55) } else { rgb(0.11, 0.095, 0.09) };
            let bd = if own { c } else if can { c.darkened(0.25) } else { rgb(0.3, 0.27, 0.24) };
            b.add_theme_stylebox_override("normal", &style(bg, bd, if own || can { 3 } else { 1 }, 33, 4.0));
            let f = style(bg, Color::WHITE, 4, 33, 4.0);
            for s in ["hover", "focus", "pressed"] {
                b.add_theme_stylebox_override(s, &f);
            }
            i.set_modulate(if own { Color::WHITE } else if can { c.lightened(0.1) } else { rgb(0.45, 0.42, 0.4) });
        }
        self.node.queue_redraw();
    }
}

fn draw(c: &mut Gd<Control>) {
    let line = |c: &mut Gd<Control>, a: Vector2, b: Vector2, col: Color, w: f32| c.draw_line_ex(a, b, col).width(w).antialiased(true).done();
    for r in &RAD[1..] {
        c.draw_arc_ex(O, *r, 0.0, TAU, 96, EDGE.with_alpha(0.55)).width(1.5).antialiased(true).done();
    }
    for i in 0..4 {
        let v = Vector2::from_angle(i as f32 * PI / 2.0);
        line(c, O + v * 46.0, O + v * 306.0, EDGE.with_alpha(0.4), 1.5);
    }
    let l = &db().m.talents;
    for (t, d) in l {
        for (k, e) in l.iter().filter(|(_, e)| e.path == d.path && e.ring == d.ring + 1) {
            let _ = e;
            if d.ring == 2 && at(t).distance_to(at(k)) > 130.0 {
                continue;
            }
            line(c, at(t), at(k), db().m.paths[&d.path].col.with_alpha(if g::has(t) && g::has(k) { 0.8 } else { 0.22 }), 3.0);
        }
    }
    c.draw_circle_ex(O, 44.0, rgb(0.13, 0.1, 0.085)).done();
    c.draw_arc_ex(O, 44.0, 0.0, TAU, 48, GOLD).width(2.5).antialiased(true).done();
    let f = head();
    c.draw_string_ex(&f, O + v2(-40.0, 14.0), &g().points.to_string()).alignment(HorizontalAlignment::CENTER).width(80.0).font_size(42).modulate(GOLD).done();
    for (p, d) in &db().m.paths {
        let b = base(p);
        let left = b == 225.0 || b == 135.0;
        let x = if left { 0.0 } else { 320.0 };
        let y = if b > 180.0 { 20.0 } else { 612.0 };
        c.draw_string_ex(&f, v2(x, y), &format!("{} {}", d.name, g::path_steps(p)))
            .alignment(if left { HorizontalAlignment::LEFT } else { HorizontalAlignment::RIGHT })
            .width(300.0)
            .font_size(26)
            .modulate(d.col)
            .done();
    }
}
