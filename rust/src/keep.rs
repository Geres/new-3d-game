//! Сьома застава, що відбудовується, та супутник, який іде слідом за героїнею.
use crate::db::{Id, Look, db};
use crate::g::{self, g};
use crate::player::p;
use crate::terrain::{Land, on, y};
use crate::util::*;
use crate::world::{Act, World, folk, held, w};
use crate::{art, hero};
use godot::classes::*;
use godot::prelude::*;
use std::cell::RefCell;

const TONE: Color = Color::from_rgb(0.95, 0.9, 0.84);

impl World {
    /// Подвір'я застави: управитель, стяг і все, що вже збудовано.
    pub fn keep_yard(&mut self) {
        if !self.keep.is_empty() {
            return;
        }
        let base = self.gather(|w| {
            w.npc(&Look { hide: crate::world::wardrobe("Horns"), tint: Some(rgb(0.85, 0.6, 0.55)), ..folk("Male_Knight_Cloth", "Hair_Beard Hair_Balding", rgb(0.72, 0.7, 0.68)) }, -18.0, -87.5, 200.0, "Idle_FoldArms");
            w.npc(&Look { right: held("@spear", 1.0), hide: crate::world::wardrobe("Horns"), ..folk("Male_Knight_Cloth", "Hair_Buzzed", rgb(0.3, 0.2, 0.12)) }, -26.5, -67.0, 0.0, "Idle_FoldArms");
            let mut n = node3();
            n.set_position(on(-25.0, -88.0));
            w.add(&n);
            cyl(&mut n, 0.09, 0.06, 7.0, 3.5, &paint(rgb(0.3, 0.2, 0.12)));
            let mut f = mi_at(&boxed(v3(1.9, 1.15, 0.05), &paint(rgb(0.62, 0.12, 0.1))), v3(1.0, 6.2, 0.0));
            f.set_rotation(v3(0.0, 0.25, 0.04));
            n.add_child(&f);
            n.add_child(&mi_at(&ball(0.13, &mat(rgb(0.95, 0.72, 0.25), 0.3, 0.8, 0.0)), v3(0.0, 7.05, 0.0)));
            w.solid(-25.0, -88.0, 0.2, 4.0);
            w.fire(on(-22.0, -80.5), 0.7, false);
            w.solid(-22.0, -80.5, 0.5, 0.8);
        });
        self.keep.insert("base".into(), (1, base.0, base.1));
        self.spot(Act::Keeper, -18.0, -87.5, 3.2, "Сьома застава: писар Овсій");
        for id in db().c.keep.keys() {
            self.raise(*id);
        }
    }
    /// Збирає все, що створить `f`, в один вузол разом із його колізіями.
    fn gather(&mut self, f: impl FnOnce(&mut World)) -> (Gd<Node3D>, Vec<Gd<CollisionShape3D>>) {
        let (a, b) = (self.root.get_child_count(), self.body.get_child_count());
        f(self);
        let mut n = node3();
        let l: Vec<Gd<Node>> = (a..self.root.get_child_count()).filter_map(|i| self.root.get_child(i)).collect();
        self.root.add_child(&n);
        for mut c in l {
            c.reparent(&n);
        }
        let s = (b..self.body.get_child_count()).filter_map(|i| self.body.get_child(i)?.try_cast().ok()).collect();
        n.set_name("Keep");
        (n, s)
    }
    /// Ставить або перебудовує будівлю за її рівнем.
    pub fn raise(&mut self, id: Id) {
        let n = g::keep(&id);
        if self.land != Land::Home || n == 0 || self.keep.get(&id).is_some_and(|q| q.0 == n) {
            return;
        }
        if let Some((_, o, s)) = self.keep.remove(&id) {
            kill(Some(o));
            s.into_iter().for_each(|c| kill(Some(c)));
        }
        let fl = if n >= 2 { 2 } else { 1 };
        let q = self.gather(|w| match id.s() {
            "barracks" => {
                w.house(-34.0, -73.5, 90.0, 4, 6, fl, true, TONE, false);
                w.props(&[("props/WeaponStand", -30.5, -69.8, 90.0, 1.0, 0.0), ("props/Bench", -30.6, -76.5, 90.0, 1.0, 0.0)], TONE);
                if n >= 3 {
                    w.props(&[("props/Banner_1", -31.8, -71.6, 90.0, 1.3, 3.2), ("props/Banner_1", -31.8, -75.4, 90.0, 1.3, 3.2)], TONE);
                    w.npc(&Look { tint: Some(rgb(1.0, 0.5, 0.45)), right: held("!Sword_Golden", 1.0), ..folk("Male_Knight_Cloth", "", Color::WHITE) }, -29.6, -73.5, 90.0, "Idle_FoldArms");
                }
            }
            "smith" => {
                w.house(-9.8, -73.0, -90.0, 4, 6, 1, true, TONE, false);
                w.props(&[("props/Anvil_Log", -14.0, -70.5, 20.0, 1.0, 0.0), ("props/Workbench", -13.6, -75.4, -90.0, 1.0, 0.0), ("props/Barrel", -13.4, -72.6, 0.0, 1.0, 0.0)], TONE);
                w.fire(on(-14.4, -73.2), 0.4 + 0.2 * n as f32, n >= 3);
                w.solid(-14.0, -72.0, 1.0, 1.4);
            }
            "tower" => {
                w.tower(-35.5, -84.5, 1 + n, TONE, true, 0.3);
                let c = on(-35.5, -84.5) + v3(0.0, 3.0 * (1 + n) as f32 + 3.4, 0.0);
                w.glow(c, rgb(0.45, 0.7, 1.0), 1.6 + n as f32 * 0.8).set_visibility_range_end(160.0);
                w.far_lamp(rgb(0.45, 0.7, 1.0), 1.5 + n as f32 * 0.6, 14.0, c, 120.0);
            }
            "clinic" => {
                for (k, z) in [-82.5, -87.0, -91.5].into_iter().enumerate().take(n as usize) {
                    let mut t = art::tent(rgb(0.92, 0.9, 0.84), rgb(0.35, 0.6, 0.38), 1.05);
                    t.set_position(on(-8.8, z) - v3(0.0, 0.05, 0.0));
                    t.set_rotation_degrees(v3(0.0, -90.0 + k as f32 * 6.0, 0.0));
                    w.add(&t);
                    w.solid(-8.8, z, 1.6, 3.0);
                }
                w.props(&[("props/Table_Large", -12.4, -84.6, 90.0, 0.9, 0.0), ("props/Bucket_Wooden_1", -12.2, -86.4, 0.0, 1.0, 0.0), ("props/Potion_1", -12.4, -84.6, 0.0, 1.6, 0.85)], TONE);
                w.solid(-12.4, -84.6, 1.0, 1.0);
            }
            "stable" => {
                let mut l = vec![];
                for k in 0..4 {
                    l.push(("village/Prop_WoodenFence_Single", -16.0 + k as f32 * 2.0, -95.5, 0.0, 1.0, 0.0));
                }
                for k in 0..3 {
                    l.push(("village/Prop_WoodenFence_Single", -17.0, -96.5 - k as f32 * 2.0, 90.0, 1.0, 0.0));
                }
                w.props(&l, TONE);
                for k in 0..n {
                    let mut h = hero::make_horse();
                    h.set_position(on(-14.8 + k as f32 * 2.6, -99.5));
                    h.set_rotation_degrees(v3(0.0, 160.0 + k as f32 * 25.0, 0.0));
                    w.add(&h);
                    art::play(&h, "Graze", 0.0, 1.0);
                    art::shuffle(&h, k as f32 * 0.8);
                    w.solid(-14.8 + k as f32 * 2.6, -99.5, 0.9, 2.0);
                }
                let mut h = art::hay();
                h.set_position(on(-7.6, -97.6));
                w.add(&h);
            }
            "store" => {
                w.house(-32.5, -98.5, 0.0, 4, 6, fl, false, TONE, false);
                w.props(&[("village/Prop_Crate", -29.2, -96.0, 20.0, 1.0, 0.0), ("props/Barrel", -29.3, -97.4, 0.0, 1.0, 0.0), ("props/Bag", -29.0, -98.6, 40.0, 1.0, 0.0)], TONE);
                if n >= 3 {
                    w.props(&[("props/Chest_Wood", -28.8, -100.0, 90.0, 1.0, 0.0), ("props/Coin_Pile_2", -28.2, -101.0, 0.0, 1.6, 0.0)], TONE);
                }
                w.solid(-29.2, -96.8, 1.0, 1.3);
            }
            _ => {
                for k in 0..n {
                    for s in [-1.0, 1.0] {
                        let (x, z) = (-22.0 + s * 6.0, -72.0 - k as f32 * 3.0);
                        w.props(&[("props/Dummy", x, z, 90.0 * s, 1.0, 0.0)], TONE);
                        w.solid(x, z, 0.4, 1.8);
                    }
                }
                w.npc(&folk("Male_Peasant", "Hair_SlickBack", rgb(0.4, 0.25, 0.12)), -26.4, -72.2, 300.0, "Sword_Regular_A");
            }
        });
        self.keep.insert(id, (n, q.0, q.1));
    }
}

// ---------- супутник ----------
struct Pal {
    id: Id,
    node: Gd<Node3D>,
    face: f32,
    run: bool,
}
thread_local!(static PAL: RefCell<Option<Pal>> = const { RefCell::new(None) });
pub fn drop_all() {
    let old = PAL.with(|c| c.borrow_mut().take());
    if let Some(o) = old {
        kill(Some(o.node));
    }
}
/// Ховає супутника на час бою.
pub fn hide(on: bool) {
    PAL.with(|c| {
        if let Some(q) = c.borrow_mut().as_mut() {
            q.node.set_visible(!on);
        }
    });
}
/// Супутник тримається за плечем героїні. Коли вона верхи, він їде поперед і його не видно.
pub fn follow(dt: f32) {
    let want = g().mate;
    if PAL.with(|c| c.borrow().as_ref().map(|q| q.id)) != want {
        drop_all();
        let Some(id) = want else { return };
        let node = art::figure(&format!("m_{id}"), 0);
        w().root.clone().add_child(&node);
        art::play(&node, "Idle", 0.0, 1.0);
        PAL.with(|c| *c.borrow_mut() = Some(Pal { id, node, face: 0.0, run: false }));
    }
    let (at, yaw, up) = {
        let p = p();
        (p.pos(), p.vis.get_rotation().y, p.mounted)
    };
    PAL.with(|c| {
        let mut c = c.borrow_mut();
        let Some(q) = c.as_mut() else { return };
        // коли історія ставить супутника окремо, за плечем його немає
        q.node.set_visible(!up && w().tale.who(&q.id).is_none());
        let to = at - Basis::from_axis_angle(Vector3::UP, yaw) * v3(1.75, 0.0, 0.3);
        let mut pos = q.node.get_position();
        let gap = v3(to.x - pos.x, 0.0, to.z - pos.z);
        let d = gap.length();
        if d > 16.0 || up {
            pos = to;
        }
        let go = d > if q.run { 0.35 } else { 1.6 };
        if go && d <= 16.0 && !up {
            let v = (d * 2.6).clamp(2.0, 9.5);
            pos += gap / d * (v * dt).min(d);
            q.face = angle_to(q.face, gap.x.atan2(gap.z), (dt * 10.0).min(1.0));
        } else {
            // стоїть і дивиться туди ж, куди героїня
            q.face = angle_to(q.face, yaw, (dt * 3.0).min(1.0));
        }
        // на мосту земля нижче за настил
        let ground = crate::terrain::footing(pos);
        pos.y = if at.y - y(at.x, at.z) > 0.8 && (at - pos).length() < 5.0 { at.y } else { ground };
        q.node.set_position(pos);
        q.node.set_rotation(v3(0.0, q.face, 0.0));
        if go != q.run {
            q.run = go;
            art::play(&q.node, if go { "Jog_Fwd" } else { "Idle" }, 0.2, 1.0);
        }
    });
}
/// Постать супутника, якщо він поруч і його видно.
pub fn beside(id: &str) -> Option<Gd<Node3D>> {
    PAL.with(|c| c.borrow().as_ref().filter(|q| q.id == *id && q.node.is_visible()).map(|q| q.node.clone()))
}
/// Приймає супутника; якщо поруч нікого, він одразу йде слідом.
pub fn welcome(id: Id) {
    {
        let mut s = g::gm();
        if !s.mates.contains(&id) {
            s.mates.push(id);
        }
        if s.mate.is_none() {
            s.mate = Some(id);
        }
    }
    g::sync();
    g::changed();
}
pub fn take(id: Option<Id>) {
    g::gm().mate = id;
    g::sync();
    g::changed();
}
/// Чи можна вже дістатися цієї землі.
pub fn open(land: &str) -> bool {
    crate::tale::open(land)
}
