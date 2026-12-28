//! Помічник, що росте разом із героїнею: іде слідом, чує скарби, щось знаходить і допомагає в бою.
use crate::db::{Id, PetDef, db, unit};
use crate::g::{self, State, g, gm};
use crate::player::p;
use crate::terrain::{on, y};
use crate::util::*;
use crate::world::w;
use crate::{art, snd};
use godot::classes::*;
use godot::prelude::*;
use std::cell::RefCell;

pub const TOP: i32 = 10;
/// Рівні, на яких відкриваються бойові вміння, і той, на якому обирають вдачу.
pub const OPEN: [i32; 3] = [1, 4, 7];
pub const WAY: i32 = 5;

pub fn def(id: &str) -> &'static PetDef {
    &db().c.pets[id]
}
/// Скільки досвіду треба від рівня `l` до наступного.
pub fn need(l: i32) -> i32 {
    20 + 15 * l
}
/// Рівень і досвід, набраний після нього.
pub fn level_of(mut xp: i32) -> (i32, i32) {
    let mut l = 1;
    while l < TOP && xp >= need(l) {
        xp -= need(l);
        l += 1;
    }
    (l, xp)
}
pub fn level(id: &str) -> i32 {
    level_of(g().pets.get(id).copied().unwrap_or(0)).0
}
fn way(s: &State, id: &str, k: &str) -> bool {
    s.petways.get(id).is_some_and(|q| *q == *k)
}
/// Прибавка героїні від того, хто поруч: росте що три рівні.
pub fn stat(k: &str, s: &State) -> i32 {
    let Some(id) = s.pet else { return 0 };
    let l = level_of(s.pets.get(&id).copied().unwrap_or(0)).0;
    def(&id).stats.get(k).copied().unwrap_or(0) * (1 + (l - 1) / 3) * if way(s, &id, "loyal") { 2 } else { 1 }
}
pub fn is_act(id: &str) -> bool {
    ["pj_", "pw_", "pg_", "pc_"].iter().any(|q| id.starts_with(q))
}
pub fn acts() -> Vec<Id> {
    let Some(id) = g().pet else { return vec![] };
    let l = level(&id);
    def(&id).acts.iter().zip(OPEN).filter(|q| l >= q.1).map(|q| *q.0).collect()
}
/// Сила бойового вміння за рівнем помічника й героїні.
pub fn power_at(act: &str, l: i32, wild: bool) -> i32 {
    let h = g().level;
    let v = match act {
        "pj_ember" => 35 + 15 * l + 3 * h,
        "pc_claw" => 38 + 15 * l + 3 * h,
        "pc_shade" => 8 + 2 * l,
        "pc_lives" => 40 + 20 * l + 4 * h,
        "pw_bite" | "pg_dive" => 42 + 16 * l + 3 * h,
        "pj_rain" => 14 + 8 * l + 2 * h,
        "pj_blind" | "pw_howl" => 12 + 2 * l,
        "pg_wing" => 20 + 2 * l,
        "pg_roost" => 12 + 6 * l + 2 * h,
        _ => return (2 + l / 2 + wild as i32).min(crate::db::MAX_STACK),
    };
    if wild { v * 135 / 100 } else { v }
}
pub fn power(act: &str) -> i32 {
    let s = g();
    let Some(id) = s.pet else { return 0 };
    let wild = way(&s, &id, "wild");
    drop(s);
    power_at(act, level(&id), wild)
}
/// Як далеко він чує скарби; без помічника героїня бачить лише те, що поруч.
pub fn sense() -> Option<f32> {
    let s = g();
    let id = s.pet?;
    let k = if way(&s, &id, "nose") { 2.0 } else { 1.0 };
    drop(s);
    Some((35.0 + 7.0 * level(&id) as f32) * k)
}
/// Малюк, підліток, дорослий.
pub fn size(l: i32) -> f32 {
    0.4 + 0.062 * (l - 1) as f32
}
pub fn age(l: i32) -> &'static str {
    match l {
        ..=3 => "малюк",
        4..=6 => "підліток",
        _ => "дорослий",
    }
}
pub fn unit_id(id: &str) -> Id {
    Id::new(&format!("pet_{id}"))
}
/// Постать помічника потрібного зросту.
pub fn figure(id: &str) -> Gd<Node3D> {
    let mut n = art::figure(&unit_id(id), 0);
    let s = n.get_scale();
    n.set_scale(s * size(level(id)));
    n
}
/// Після перемоги помічник набирається досвіду. Повертає новий рівень, якщо підріс.
pub fn learn(n: i32) -> Option<i32> {
    let id = g().pet?;
    let was = level(&id);
    *gm().pets.entry(id).or_insert(0) += n;
    let now = level(&id);
    (now > was).then(|| {
        g::sync();
        g::changed();
        now
    })
}
pub fn take(id: Id) {
    {
        let mut s = gm();
        s.pet = Some(id);
        s.pets.entry(id).or_insert(0);
        s.petdig = s.day as f32 + s.clock;
    }
    g::sync();
    g::changed();
}

// ---------- слідом за героїнею ----------
struct Pup {
    id: Id,
    lv: i32,
    node: Gd<Node3D>,
    face: f32,
    /// 0 стоїть, 1 йде, 2 біжить.
    run: i32,
    /// Скільки пройдено від останньої знахідки.
    way: f32,
    t: f32,
}
thread_local!(static PUP: RefCell<Option<Pup>> = const { RefCell::new(None) });
pub fn drop_all() {
    let old = PUP.with(|c| c.borrow_mut().take());
    if let Some(o) = old {
        kill(Some(o.node));
    }
}
pub fn hide(on: bool) {
    PUP.with(|c| {
        if let Some(q) = c.borrow_mut().as_mut() {
            q.node.set_visible(!on);
        }
    });
}
pub fn follow(dt: f32) {
    let want = g().pet.map(|id| (id, level(&id)));
    if PUP.with(|c| c.borrow().as_ref().map(|q| (q.id, q.lv))) != want {
        drop_all();
        let Some((id, lv)) = want else { return };
        let mut node = figure(&id);
        w().root.clone().add_child(&node);
        let at = p().pos();
        node.set_position(at + v3(1.4, 0.0, -1.2));
        art::play(&node, &unit(&unit_id(&id)).idle, 0.0, 1.0);
        PUP.with(|c| *c.borrow_mut() = Some(Pup { id, lv, node, face: 0.0, run: 0, way: 0.0, t: 0.0 }));
    }
    let Some(mine) = want else { return };
    let (at, yaw, up) = {
        let p = p();
        (p.pos(), if p.mounted { p.horse.get_rotation().y } else { p.vis.get_rotation().y }, p.mounted)
    };
    // торби й прапорці поруч помічник підбирає сам
    let reach = 13.0 + 1.2 * mine.1 as f32;
    let prey = {
        let w = w();
        w.uses.iter().filter_map(|u| match &u.act {
            crate::world::Act::Find(k, kind) if crate::world::loot(kind) => Some((dist2(u.pos.x, u.pos.z, at.x, at.z), *k, u.pos)),
            _ => None,
        }).filter(|q| q.0 < reach).min_by(|a, b| a.0.total_cmp(&b.0)).map(|q| (q.1, q.2))
    };
    let mut got = None;
    let dig = PUP.with(|c| {
        let mut c = c.borrow_mut();
        let Some(q) = c.as_mut() else { return None };
        let d_ = def(&q.id);
        q.t += dt;
        let to = at + Basis::from_axis_angle(Vector3::UP, yaw) * if up { v3(2.4, 0.0, -0.4) } else { v3(1.5, 0.0, -0.9) };
        let to = prey.map_or(to, |t| t.1);
        let mut pos = q.node.get_position();
        if let Some((k, t)) = prey
            && dist2(pos.x, pos.z, t.x, t.z) < 1.1
        {
            got = Some(k);
        }
        let gap = v3(to.x - pos.x, 0.0, to.z - pos.z);
        let d = gap.length();
        if d > 30.0 {
            pos = to;
        }
        let go = d > if q.run > 0 || prey.is_some() { 0.4 } else { 1.8 };
        let mut pace = 0;
        if go && d <= 30.0 {
            let v = (d * 2.4).clamp(1.6, if up { 24.0 } else { 11.0 });
            pace = if v > if q.run == 2 { 2.6 } else { 3.6 } { 2 } else { 1 };
            let step = (v * dt).min(d);
            pos += gap / d * step;
            q.way += step;
            q.face = angle_to(q.face, gap.x.atan2(gap.z), (dt * 9.0).min(1.0));
        } else {
            q.face = angle_to(q.face, yaw, (dt * 2.5).min(1.0));
        }
        let ground = crate::terrain::footing(pos);
        let floor = if at.y - y(at.x, at.z) > 0.8 && (at - pos).length() < 5.0 { at.y } else { ground };
        // літун погойдується, а бігун тримається землі
        pos.y = floor + if d_.lift > 0.0 { d_.lift + (q.t * 2.2).sin() * 0.12 } else { 0.0 };
        q.node.set_position(pos);
        q.node.set_rotation(v3(0.0, q.face, 0.0));
        if pace != q.run {
            q.run = pace;
            let u = unit(&unit_id(&q.id));
            // повільно йде, швидко біжить
            art::play(&q.node, match pace { 0 => &u.idle, 1 => "Walk", _ => &u.walk }, 0.2, 1.0);
        }
        (q.way > 90.0).then_some(q.id)
    });
    if let Some(k) = got {
        crate::story::grab(k, Some(&def(&mine.0).name));
    }
    if let Some(id) = dig {
        find(id);
    }
}
/// Раз на пів доби (нишпорка вдвічі частіше) помічник щось приносить.
fn find(id: Id) {
    let nose = way(&g(), &id, "nose");
    if g::now() - g().petdig < if nose { 0.25 } else { 0.5 } {
        return;
    }
    PUP.with(|c| {
        if let Some(q) = c.borrow_mut().as_mut() {
            q.way = 0.0;
        }
    });
    let l = level(&id);
    let k = if nose { 1.5 } else { 1.0 };
    let gold = ((12 + 8 * l + 4 * g().level) as f32 * k) as i32;
    {
        let mut s = gm();
        s.petdig = s.day as f32 + s.clock;
        s.gold += gold;
    }
    snd::play("coins", 0.7);
    g::toast(format!("{}: {gold} золота", def(&id).find));
    g::changed();
}
/// Місце гнізда поруч із клітинкою `(x, z)`.
pub fn nest(q: (f32, f32)) -> Gd<Node3D> {
    let mut n = node3();
    n.set_position(on(q.0, q.1));
    let hay = mat(rgb(0.72, 0.58, 0.3), 0.95, 0.0, 0.0);
    cyl(&mut n, 0.85, 0.95, 0.24, 0.1, &mat(rgb(0.5, 0.38, 0.2), 1.0, 0.0, 0.0));
    for (k, (r, h)) in [(0.98, 0.1), (0.94, 0.24), (0.88, 0.36)].into_iter().enumerate() {
        let mut t = TorusMesh::new_gd();
        t.set_inner_radius(r - 0.13);
        t.set_outer_radius(r + 0.13);
        t.set_rings(28);
        t.set_ring_segments(8);
        t.set_material(&if k == 1 { mat(rgb(0.55, 0.4, 0.2), 0.95, 0.0, 0.0) } else { hay.clone() });
        n.add_child(&mi_at(&t, v3(0.0, h, 0.0)));
    }
    for k in 0..34 {
        let a = k as f32 * 2.4;
        let r = 0.5 + 0.5 * ((k * 7) % 10) as f32 / 10.0;
        let mut m = mi_at(&boxed(v3(0.025, 0.02, 0.5), &hay), v3(a.sin() * r, 0.26 + 0.14 * r, a.cos() * r));
        m.set_rotation(v3(0.25 * (k as f32).sin(), a * 1.7, 0.0));
        n.add_child(&m);
    }
    for (i, id) in db().c.pets.keys().enumerate() {
        let a = TAU * i as f32 / db().c.pets.len() as f32 + 0.4;
        let mut f = art::figure(&unit_id(id), 0);
        let s = f.get_scale();
        f.set_scale(s * 0.36);
        f.set_position(v3(a.cos() * 0.42, 0.34, a.sin() * 0.42));
        f.set_rotation(v3(0.0, -a + PI * 0.5, 0.0));
        n.add_child(&f);
        art::play(&f, &unit(&unit_id(id)).idle, 0.0, 1.0);
    }
    n
}
