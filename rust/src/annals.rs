//! Літопис: бестіарій, медалі, досягнення й порадник в одному вікні з вкладками.
use crate::db::{self, Id, db};
use crate::deeds::{self, STEPS};
use crate::g::g;
use crate::rt::Chan;
use crate::screens::{Win, heading, right, row_button, scroll, send, spacer};
use crate::ui::*;
use crate::util::*;
use crate::views::UnitView;
use crate::{snd, teach};
use godot::classes::box_container::AlignmentMode;
use godot::classes::control::FocusMode;
use godot::classes::*;
use godot::prelude::*;

#[derive(Clone, Copy)]
enum Ev {
    Tab(i32),
    Look(usize),
    Done,
}
const TABS: [(&str, &str); 4] = [("Бестіарій", "skull"), ("Медалі", "award"), ("Досягнення", "star"), ("Порадник", "book_open")];
const METAL: [Color; 4] = [Color::from_rgb(0.34, 0.31, 0.29), Color::from_rgb(0.85, 0.52, 0.3), Color::from_rgb(0.82, 0.86, 0.92), Color::from_rgb(1.0, 0.8, 0.32)];

pub async fn open(tab: usize) {
    teach::first("beasts").await;
    view(tab, true).await;
}
/// Самі поради: доступні й з головного меню.
pub async fn guide() {
    view(3, false).await;
}
/// Смужка поступу з підписом.
fn bar(v: &mut Gd<VBoxContainer>, w: f32, n: i32, of: i32, c: Color) {
    let mut b = ProgressBar::new_alloc();
    b.set_max(of.max(1) as f64);
    b.set_value(n.min(of) as f64);
    b.set_show_percentage(false);
    min_size(&b, w, 14.0);
    b.add_theme_stylebox_override("background", &style(rgb(0.16, 0.13, 0.11), EDGE, 1, 5, 0.0));
    b.add_theme_stylebox_override("fill", &style(c, NONE, 0, 5, 0.0));
    v.add_child(&b);
}
async fn view(tab: usize, all: bool) {
    let mut w = Win::open(0.65);
    let mut v = w.center(1262.0);
    let ch: Chan<Ev> = Chan::new();
    let mut tabs: Vec<Gd<Button>> = vec![];
    if all {
        let mut t = hb(8);
        v.add_child(&t);
        t.add_child(&hint("b_def", "", 19).0);
        for (i, q) in TABS.iter().enumerate() {
            let c = ch.clone();
            let mut b = button(q.0, 246.0, move || c.send(Ev::Tab(i as i32)));
            b.set_focus_mode(FocusMode::NONE);
            t.add_child(&b);
            tabs.push(b);
        }
        t.add_child(&hint("b_abil", "", 19).0);
        for (k, e) in [("b_def", -1), ("b_abil", -2)] {
            let c = ch.clone();
            w.key(k, move || c.send(Ev::Tab(e)));
        }
        w.key("b_info", || {
            crate::rt::spawn(crate::screens::lore());
        });
    } else {
        heading(&mut v, "Порадник");
    }
    let mut body = hb(18);
    v.add_child(&body);
    let mut f = hb(12);
    v.add_child(&f);
    let mut sum = label("", 20, DIM);
    expand(&sum);
    f.add_child(&sum);
    f.add_child(&spacer());
    let c = ch.clone();
    f.add_child(&button("Закрити", 160.0, move || c.send(Ev::Done)));

    let foes = deeds::foes();
    let tips: Vec<(usize, Id)> = db().guide.iter().enumerate().flat_map(|(i, c)| c.tips.keys().map(move |k| (i, *k))).collect();
    let mut at = tab;
    let mut fresh = true;
    let mut info = vb(8);
    let mut unit: Option<UnitView> = None;
    loop {
        if std::mem::take(&mut fresh) {
            for (i, b) in tabs.iter_mut().enumerate() {
                picked(b, i == at, 10.0);
                b.add_theme_color_override("font_color", if i == at { GOLD } else { TEXT });
            }
            clear_kids(&body);
            unit = None;
            let mut s = scroll(&mut body, if at == 0 { 590.0 } else { 640.0 }, 500.0);
            let mut first: Option<Gd<Button>> = None;
            let mut keep = |b: &Gd<Button>, i: usize| {
                send(b, "focus_entered", &ch, Ev::Look(i));
                let mut b2 = b.clone();
                now_on(b, "mouse_entered", move || b2.grab_focus());
                if i == 0 {
                    first = Some(b.clone());
                }
            };
            if at == 0 {
                let mut gr = grid(6, 7, 7);
                s.add_child(&gr);
                for (i, id) in foes.iter().enumerate() {
                    let met = g().beasts.contains_key(id);
                    let (mut b, mut q) = row_button(88.0, 88.0, 5);
                    q.set_alignment(AlignmentMode::CENTER);
                    if met {
                        q.add_child(&pic(id, 78.0));
                    } else {
                        q.add_child(&title("?", 40, METAL[0]));
                    }
                    if deeds::studied(id) {
                        let mut e = icon("eye", 26.0, METAL[3]);
                        b.add_child(&e);
                        e.set_position(v2(58.0, 4.0));
                    }
                    keep(&b, i);
                    gr.add_child(&b);
                }
                let (n, k) = (g().beasts.keys().filter(|i| foes.contains(i)).count(), deeds::count("studied"));
                sum.set_text(&format!("Зустріли {n} із {}, вивчили {k}. По вивчених ворогах шкода +5%", foes.len()));
                info = vb(8);
                body.add_child(&info);
                min_size(&info, 610.0, 500.0);
            } else {
                let mut l = vb(6);
                expand(&l);
                s.add_child(&l);
                info = vb(8);
                match at {
                    1 => {
                        for (i, (id, m)) in db().aw.medals.iter().enumerate() {
                            let n = deeds::step(m);
                            let (b, mut q) = row_button(0.0, 62.0, 8);
                            q.add_child(&medal_pic(id, &m.icon, n, 50.0));
                            let t = title(&m.name, 22, if n > 0 { METAL[n] } else { DIM });
                            expand(&t);
                            q.add_child(&t);
                            q.add_child(&strong(STEPS[n], 18, if n > 0 { TEXT } else { DIM }));
                            keep(&b, i);
                            l.add_child(&b);
                        }
                        sum.set_text("Кожен ступінь медалі додає сили назавжди");
                    }
                    2 => {
                        for (i, (id, a)) in db().aw.feats.iter().enumerate() {
                            let got = g().feats.contains(id);
                            let (b, mut q) = row_button(0.0, 56.0, 8);
                            q.add_child(&won_pic(&format!("ft_{id}"), &a.icon, got, 44.0));
                            let t = title(&a.name, 21, if got { TEXT } else { DIM });
                            expand(&t);
                            q.add_child(&t);
                            q.add_child(&right(&if got { "здобуто".into() } else { format!("{} із {}", deeds::count(&a.stat).min(a.n), a.n) }, 18, if got { GOLD } else { DIM }));
                            keep(&b, i);
                            l.add_child(&b);
                        }
                        sum.set_text(&format!("Здобуто {} із {}", g().feats.len(), db().aw.feats.len()));
                    }
                    _ => {
                        let mut ch0 = usize::MAX;
                        for (i, (c, id)) in tips.iter().enumerate() {
                            if ch0 != *c {
                                ch0 = *c;
                                l.add_child(&title(&db().guide[*c].name, 23, GOLD));
                            }
                            let (b, mut q) = row_button(0.0, 42.0, 8);
                            q.add_child(&strong(&db().guide[*c].tips[id].name, 20, TEXT));
                            keep(&b, i);
                            l.add_child(&b);
                        }
                        sum.set_text("Підказки можна вимкнути в налаштуваннях");
                    }
                }
                let mut p = panel(&card_box(COPPER, 18.0));
                min_size(&p, 560.0, 500.0);
                p.add_child(&info);
                body.add_child(&p);
            }
            if let Some(mut b) = first {
                b.grab_focus();
            }
        }
        match ch.recv().await {
            Ev::Done => break,
            Ev::Tab(k) => {
                at = match k {
                    -1 => (at + 3) % 4,
                    -2 => (at + 1) % 4,
                    k => k as usize,
                };
                snd::play("page", 0.6);
                fresh = true;
            }
            Ev::Look(i) if at == 0 => {
                let id = foes[i];
                let known = g().beasts.get(&id).copied();
                if known.is_none() {
                    unit = None;
                }
                if unit.is_none() {
                    clear_kids(&info);
                }
                let Some(n) = known else {
                    info.add_child(&title("Невідомий ворог", 28, DIM));
                    info.add_child(&wrap("Його ще не зустрічали. Запис з'явиться після першого бою з ним.", 580.0, 20, DIM));
                    continue;
                };
                if unit.is_none() {
                    let u = UnitView::new(610.0, 430.0);
                    info.add_child(&u.node);
                    let mut x = vb(4);
                    x.set_name("more");
                    info.add_child(&x);
                    unit = Some(u);
                }
                if let Some(u) = &mut unit {
                    u.show(id, 1, true);
                    u.count(&if db::unit(&id).boss { "Ватажок".into() } else { format!("Здолано: {n}") });
                }
                let mut x: Gd<VBoxContainer> = info.get_node_as("more");
                clear_kids(&x);
                let of = deeds::need(&id);
                let done = n >= of;
                x.add_child(&strong(&if done { "Вивчено: твоє військо завдає йому на 5% більше шкоди".into() } else { format!("Щоб вивчити, здолай іще {}", of - n) }, 19, if done { METAL[3] } else { TEXT }));
                bar(&mut x, 600.0, n, of, if done { METAL[3] } else { rgb(0.75, 0.3, 0.16) });
            }
            Ev::Look(i) => {
                clear_kids(&info);
                match at {
                    1 => {
                        let (id, m) = db().aw.medals.get_index(i).unwrap();
                        let (n, have) = (deeds::step(m), deeds::count(&m.stat));
                        let mut q = hb(14);
                        info.add_child(&q);
                        q.add_child(&medal_pic(id, &m.icon, n, 104.0));
                        q.add_child(&title(&m.name, 30, if n > 0 { METAL[n] } else { TEXT }));
                        info.add_child(&wrap(&m.text, 520.0, 21, TEXT));
                        for k in 0..3 {
                            let on = n > k;
                            let s = STEPS[k + 1];
                            info.add_child(&strong(&format!("{}: {} +{}", s[..2].to_uppercase() + &s[2..], db().i.stat_names[&m.gives].to_lowercase(), m.bonus[k]), 21, if on { METAL[k + 1] } else { DIM }));
                            info.add_child(&label(&format!("{} із {}", have.min(m.steps[k]), m.steps[k]), 18, DIM));
                            bar(&mut info, 520.0, have, m.steps[k], if on { METAL[k + 1] } else { rgb(0.5, 0.38, 0.26) });
                        }
                    }
                    2 => {
                        let (id, a) = db().aw.feats.get_index(i).unwrap();
                        let got = g().feats.contains(id);
                        let face = won_pic(&format!("ft_{id}"), &a.icon, got, 104.0);
                        shrink(&face, false);
                        info.add_child(&face);
                        info.add_child(&title(&a.name, 30, if got { GOLD } else { TEXT }));
                        info.add_child(&wrap(&a.text, 520.0, 22, TEXT));
                        if a.gold > 0 {
                            info.add_child(&label(&format!("Нагорода: {} золота", a.gold), 20, DIM));
                        }
                        let n = if got { a.n } else { deeds::count(&a.stat).min(a.n) };
                        info.add_child(&strong(&if got { "Здобуто".into() } else { format!("{n} із {}", a.n) }, 20, if got { GOLD } else { DIM }));
                        bar(&mut info, 520.0, n, a.n, if got { GOLD } else { rgb(0.5, 0.38, 0.26) });
                    }
                    _ => {
                        let (c, id) = tips[i];
                        let t = &db().guide[c].tips[&id];
                        info.add_child(&label(&db().guide[c].name, 19, DIM));
                        info.add_child(&title(&t.name, 30, GOLD));
                        info.add_child(&wrap(&teach::words(&t.text), 520.0, 23, TEXT));
                    }
                }
            }
        }
    }
    w.close();
}
