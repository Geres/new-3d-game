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
    pub fn new(h: f32) -> Self {
        let mut node = panel(&style(rgba(0.1, 0.08, 0.075, 0.95), EDGE, 1, 6, 12.0));
        let mut row = hb(14);
        node.add_child(&row);
        let (c, st) = stage(230.0, h, 30.0, false, 0.45);
        row.add_child(&c);
        let col = vb(5);
        min_size(&col, 330.0, 0.0);
        row.add_child(&col);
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
        clear_kids(&self.col);
        let rank = db::rank(xp);
        let own;
        let u = if foe {
            db::foe(id, g().diff)
        } else {
            own = if id == "hero" { db::unit(&id).clone() } else { g::troop(db::ranked(id, rank, way)) };
            &own
        };
        let full = way;
        let way = db::branch(way);
        let v = &mut self.col;
        let hero = id == "hero";
        v.add_child(&title(&u.name, 28, if foe { rgb(1.0, 0.55, 0.35) } else { GOLD }));
        let sub = if hero {
            format!("Десятий слот, рівень {}", g().level)
        } else if foe {
            format!("У загоні {n}")
        } else {
            format!("У загоні {n}, найбільше {}", g::cap(&id))
        };
        v.add_child(&label(&sub, 20, DIM));
        if !foe && !hero {
            let next = db::RANKS.get(rank as usize + 1).map_or(String::new(), |q| format!(", досвід {xp}/{}", q.1));
            v.add_child(&starred(rank, &format!("{}{next}", db::RANKS[rank as usize].0), 18, if rank > 0 { GOLD } else { DIM }));
        }
        let mut gr = grid(4, 12, 2);
        v.add_child(&gr);
        let mut st = vec![("Здоров'я", u.hp.to_string()), ("Хід", u.spd.to_string()), ("Атака", u.atk.to_string()), ("Черга", u.init.to_string()), ("Захист", u.def.to_string()), ("Шкода", format!("{}-{}", u.dmg[0], u.dmg[1]))];
        if u.shots > 0 {
            st.extend([("Постріли", u.shots.to_string()), ("Дальність", u.range.to_string())]);
        }
        if !foe && !hero {
            st.extend([("Лідерство", u.lead.to_string()), ("Ціна", g::cost(&id).to_string())]);
        }
        for (k, x) in st {
            gr.add_child(&label(k, 19, DIM));
            gr.add_child(&strong(&x, 20, TEXT));
        }
        v.add_child(&strong(&u.trait_name, 20, TEXT));
        v.add_child(&wrap(&u.trait_text, 330.0, 18, DIM));
        if way > 0
            && let Some(w) = u.ways.get(way as usize - 1)
        {
            v.add_child(&strong(&format!("Гілка гвардії: {}", w.name), 19, GOLD));
            v.add_child(&wrap(&w.tell(), 330.0, 17, DIM));
        } else if rank >= 3 && !foe && !u.ways.is_empty() {
            v.add_child(&strong("Може обрати гілку", 19, rgb(0.6, 1.0, 0.55)));
        }
        for t in db::traits_of(full).into_iter().filter(|t| *t > 0) {
            if let Some((_, t)) = db::db().gr.traits.get_index(t as usize - 1) {
                let mut h = hb(8);
                v.add_child(&h);
                h.add_child(&icon(&t.icon, 24.0, rgb(0.6, 1.0, 0.55)));
                h.add_child(&strong(&format!("{}: {}", t.name, t.text.to_lowercase()), 17, TEXT));
            }
        }
        let luck: Vec<String> = [("сильний удар", u.crit), ("блок", u.block), ("менше шкоди", u.res), ("повертає здоров'я", u.drain), ("лікується щораунду", u.mend), ("лікування", u.heal)].into_iter().filter(|q| q.1 > 0).map(|q| format!("{} {}%", q.0, q.1)).chain((u.retal > 0).then(|| format!("відповідей {}", u.retal + 1))).collect();
        if !luck.is_empty() {
            v.add_child(&wrap(&format!("Від класу, рис, рун і речей: {}", luck.join(", ")), 330.0, 17, rgb(0.7, 0.85, 1.0)));
        }
        if let Some(a) = if hero { Some(&db::db().m.acts[&g::hero().act]) } else { abil(&id) } {
            let mut h = hb(8);
            v.add_child(&h);
            h.add_child(&icon(&a.icon, 30.0, GOLD));
            let cd = if a.kind == Kind::Passive { String::new() } else { format!(" (раз на {} раунди)", a.cd) };
            h.add_child(&strong(&format!("{}{cd}", a.name), 20, GOLD));
            v.add_child(&wrap(&a.text, 330.0, 18, DIM));
        }
        if self.id == Some(id) && !hero {
            return;
        }
        self.id = Some(id);
        clear_kids(&self.st.pivot);
        let m = art::figure(&id, 0);
        self.st.pivot.add_child(&m);
        art::play(&m, &u.idle, 0.0, 1.0);
        self.st.pivot.set_rotation(v3(0.0, -0.5, 0.0));
        self.st.env.set_bg_color(if foe { rgb(0.17, 0.085, 0.055) } else { rgb(0.09, 0.115, 0.135) });
        let (p, t) = frame(u, &m);
        look_from(&mut self.st.cam, p, t);
    }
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
        ("crown_a", "Лідерство", u.lead.to_string(), -u.lead as f32),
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
        let mut node = panel(&style(rgba(0.1, 0.08, 0.075, 0.95), edge, 1, 6, 10.0));
        let mut v = vb(6);
        node.add_child(&v);
        let (c, st) = stage(290.0, 180.0, 30.0, true, 0.45);
        v.add_child(&c);
        let col = vb(4);
        min_size(&col, 290.0, 350.0);
        v.add_child(&col);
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
        clear_kids(&self.col);
        let troop = |q: (Id, i32, i32)| g::troop(db::ranked(q.0, db::rank(q.1), q.2));
        let u = troop((id, xp, way));
        let v = &mut self.col;
        v.add_child(&title(&u.name, 25, GOLD));
        let mut h = hb(10);
        v.add_child(&h);
        h.add_child(&starred(db::rank(xp), db::RANKS[db::rank(xp) as usize].0, 17, if db::rank(xp) > 0 { GOLD } else { DIM }));
        h.add_child(&label(sub, 17, DIM));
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
            let l = label(name, 17, DIM);
            expand(&l);
            q.add_child(&l);
            q.add_child(&strong(&text, 18, col));
        }
        let mut skill = |ic: &str, name: &str, text: &str, col: Color| {
            let mut q = hb(8);
            v.add_child(&q);
            q.add_child(&icon(ic, 28.0, col));
            let mut t = vb(-1);
            q.add_child(&t);
            t.add_child(&strong(name, 17, col));
            t.add_child(&wrap(text, 252.0, 16, DIM));
        };
        skill("star", &u.trait_name, &u.trait_text, TEXT);
        if let Some(a) = abil(&id) {
            let cd = if a.kind == Kind::Passive { String::new() } else { format!(" (раз на {} р.)", a.cd) };
            skill(&a.icon, &format!("{}{cd}", a.name), &a.text, GOLD);
        }
        if self.id == Some(id) {
            return;
        }
        self.id = Some(id);
        clear_kids(&self.st.pivot);
        let m = art::figure(&id, 0);
        self.st.pivot.add_child(&m);
        art::play(&m, &u.idle, 0.0, 1.0);
        self.st.pivot.set_rotation(v3(0.0, -0.5, 0.0));
        self.st.env.set_bg_color(rgb(0.09, 0.115, 0.135));
        let (p, t) = frame(&u, &m);
        look_from(&mut self.st.cam, p, t);
    }
}
