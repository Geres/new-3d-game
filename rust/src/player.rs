//! Героїня: ходьба, їзда верхи, камера за спиною.
use crate::g::{self, g, gm, toast};
use crate::terrain::{Land, Terrain, ground, y};
use crate::util::*;
use crate::{art, hero, snd};
use godot::classes::node::PhysicsInterpolationMode;
use godot::classes::*;
use godot::prelude::*;
use std::cell::{Ref, RefCell, RefMut};
use std::rc::Rc;

pub struct Player {
    pub body: Gd<CharacterBody3D>,
    pub cam: Gd<Camera3D>,
    pub mounted: bool,
    pub active: bool,
    pub riding: bool,
    pub yaw: f32,
    pub pitch: f32,
    pub horse: Gd<Node3D>,
    pub hero: Gd<Node3D>,
    /// Поворотна частина: Ярина або Ярина на коні.
    pub vis: Gd<Node3D>,
    host: Gd<Node3D>,
    t: Rc<Terrain>,
    lamps: Vec<(Gd<OmniLight3D>, f32)>,
    anim: &'static str,
    hanim: &'static str,
    face: f32,
    step: f32,
    speed: f32,
    cam_pos: Vector3,
    dist: f32,
    /// Останнє тверде місце під ногами.
    safe: Vector3,
    /// Пройдені місця, щонайменше 8 м одне від одного: туди вертає кнопка «Я застряг».
    trail: Vec<Vector3>,
    shape: Gd<CapsuleShape3D>,
}
thread_local!(static P: &'static RefCell<Option<Player>> = Box::leak(Box::new(RefCell::new(None))));
pub fn ready() -> bool {
    P.with(|p| p.borrow().is_some())
}
pub fn p() -> Ref<'static, Player> {
    Ref::map(P.with(|w| *w).borrow(), |w| w.as_ref().expect("Ярини ще немає"))
}
pub fn pm() -> RefMut<'static, Player> {
    RefMut::map(P.with(|w| *w).borrow_mut(), |w| w.as_mut().expect("Ярини ще немає"))
}
pub fn put(x: Option<Player>) {
    if let Some(o) = P.with(|w| std::mem::replace(&mut *w.borrow_mut(), x)) {
        kill(Some(o.body));
    }
}
/// Запам'ятовує місце Ярини й тихо записує гру.
pub fn save_soft() {
    if ready() {
        p().store();
    }
    if crate::game::auto().is_none() {
        g::save();
    }
}

impl Player {
    pub fn new(host: &Gd<Node3D>, riding: bool) -> Player {
        let mut host = host.clone();
        let t = ground();
        let mut body = CharacterBody3D::new_alloc();
        host.add_child(&body);
        body.set_physics_interpolation_mode(PhysicsInterpolationMode::ON);
        let mut shape = CapsuleShape3D::new_gd();
        shape.set_radius(0.36);
        shape.set_height(1.75);
        let mut col = CollisionShape3D::new_alloc();
        col.set_shape(&shape);
        col.set_position(v3(0.0, 0.9, 0.0));
        body.add_child(&col);
        body.set_floor_max_angle(rad(48.0));
        body.set_floor_snap_length(0.6);
        let mut vis = node3();
        body.add_child(&vis);
        let mut hero = hero::make_hero();
        crate::art::spot(&mut hero, 0.5);
        vis.add_child(&hero);
        let mut horse = hero::make_horse();
        crate::art::spot(&mut horse, 1.0);
        host.add_child(&horse);
        // ліхтарик на поясі: тепле світло навколо Ярини вночі й під землею
        let lamps: Vec<_> = [(rgb(1.0, 0.8, 0.55), 1.5, 8.0, v3(0.7, 2.1, 1.3)), (rgb(0.7, 0.8, 1.0), 0.9, 5.0, v3(-0.8, 2.3, -1.6))]
            .into_iter()
            .map(|(c, e, r, p)| {
                let l = lamp(c, e, r, p);
                vis.add_child(&l);
                (l, e)
            })
            .collect();
        let mut cam = Camera3D::new_alloc();
        cam.set_fov(62.0);
        // далі туман однаково ховає все
        cam.set_far(match crate::world::ready().then(|| crate::world::w().land) {
            Some(Land::Snow) => 320.0,
            Some(Land::Bog) => 270.0,
            Some(l @ Land::Wild(_)) => crate::wild::sight(l),
            _ => 420.0,
        });
        cam.set_near(0.15);
        cam.set_physics_interpolation_mode(PhysicsInterpolationMode::OFF);
        host.add_child(&cam);
        let s = g().clone();
        let mut pos = v3(s.pos[0], y(s.pos[0], s.pos[1]) + 0.1, s.pos[1]);
        if t.land == Land::Home && (pos.x - 18.0).abs() < 2.5 && pos.z > -33.0 && pos.z < -8.0 {
            pos.y = 1.7;
        }
        body.set_position(pos);
        vis.set_rotation(v3(0.0, s.yaw + PI, 0.0));
        horse.set_visible(riding);
        horse.set_position(v3(s.horse[0], y(s.horse[0], s.horse[1]), s.horse[1]));
        horse.set_rotation(v3(0.0, 0.6, 0.0));
        let mut p = Player { body, cam, mounted: false, active: false, riding, yaw: s.yaw, pitch: -0.22, horse, hero, vis, host, t, lamps, anim: "", hanim: "", face: s.yaw + PI, step: 0.0, speed: 0.0, cam_pos: Vector3::ZERO, dist: 4.0, safe: pos, trail: vec![], shape };
        p.play("Idle", 1.0);
        p.hplay("Graze", 1.0);
        p.snap();
        p
    }
    pub fn pos(&self) -> Vector3 {
        self.body.get_position()
    }
    pub fn lamp(&mut self, d: f32) {
        for (l, e) in &mut self.lamps {
            l.set_param(light_3d::Param::ENERGY, *e * d);
            l.set_visible(d > 0.02);
        }
    }
    /// Перевдягає Ярину й коня після змін у спорядженні.
    pub fn redress(&mut self) {
        let mut par = self.hero.get_parent().unwrap();
        let tr = self.hero.get_transform();
        self.hero.queue_free();
        self.hero = hero::make_hero();
        crate::art::spot(&mut self.hero, 0.5);
        par.add_child(&self.hero);
        self.hero.set_transform(tr);
        if self.mounted {
            hero::mount(&self.horse, &mut self.hero, "Ride");
        }
        self.anim = "";
        self.rest();
        hero::tack(&self.horse);
    }
    fn rest(&mut self) {
        self.play(if self.mounted { "Ride" } else { "Idle" }, 1.0);
    }
    pub fn place(&mut self, p: Vector3) {
        // інший кінець землі чи інший ярус: старі сліди туди не ведуть
        if self.pos().distance_to(p) > 40.0 {
            self.trail = vec![p];
        }
        self.body.set_position(p);
        self.body.set_velocity(Vector3::ZERO);
        self.safe = p;
        self.snap();
    }
    /// Дописує слід: для перевірки.
    pub fn mark(&mut self, p: Vector3) {
        self.trail.push(p);
    }
    /// Повертає героя, що застряг, на пройдену стежку; коли слідів немає, до входу в землю.
    pub fn unstick(&mut self) {
        let at = self.pos();
        let far = |q: &Vector3| dist2(q.x, q.z, at.x, at.z) > 5.0;
        while let Some(q) = self.trail.pop() {
            if far(&q) {
                self.place(q + v3(0.0, 0.25, 0.0));
                return;
            }
        }
        let l = g::g().land;
        let (x, z) = match l.s() {
            "home" => (2.0, 84.0),
            "crypt" => (0.0, 31.0),
            "city" => crate::wild::arrive("city", "").map_or((30.0, -28.0), |q| (q.0, q.1)),
            l => crate::wild::arrive(l, "").map_or((at.x, at.z), |q| (q.0, q.1)),
        };
        self.place(crate::terrain::on(x, z) + v3(0.0, 0.25, 0.0));
    }
    pub fn snap(&mut self) {
        self.body.reset_physics_interpolation();
        self.cam_pos = self.pos() + v3(0.0, 1.6, 0.0);
        self.camera(1.0);
    }
    fn play(&mut self, n: &'static str, sp: f32) {
        if self.anim != n {
            art::play(&self.hero, n, 0.22, sp);
            self.anim = n;
        }
    }
    fn hplay(&mut self, n: &'static str, sp: f32) {
        if self.hanim != n {
            art::rate(&self.horse, 1.0);
            art::shift(&self.horse, n, 0.25, sp);
            self.hanim = n;
        }
    }
    pub fn mouse(&mut self, d: Vector2) {
        self.look(-d.x * 0.0028, -d.y * 0.0024);
    }
    fn look(&mut self, dx: f32, dy: f32) {
        let c = g::cfg();
        self.yaw = wrap_pi(self.yaw + dx * c.sens);
        self.pitch = (self.pitch + dy * c.sens * if c.invert { -1.0 } else { 1.0 }).clamp(-1.15, 0.45);
    }
    pub fn toggle_mount(&mut self) {
        if !self.mounted && !self.riding {
            snd::play("error", 0.4);
            toast("Тут верхи не проїхати");
            return;
        }
        let pos = self.pos();
        if self.mounted {
            self.mounted = false;
            self.hero.reparent_ex(&self.vis).keep_global_transform(false).done();
            self.hero.set_transform(Transform3D::IDENTITY);
            self.horse.reparent(&self.host);
            let ry = self.vis.get_rotation().y;
            // на мосту кінь стоїть на дошках, а не в річці
            let deck = pos.y >= 1.4 && (pos.x - 18.0).abs() <= 2.4;
            self.horse.set_position(if deck { pos } else { v3(pos.x, crate::terrain::footing(pos), pos.z) });
            self.horse.set_rotation(v3(0.0, ry, 0.0));
            let side = Basis::from_axis_angle(Vector3::UP, ry) * v3(1.3, 0.0, 0.0);
            self.body.set_position(pos + side);
            if self.body.move_and_collide_ex(Vector3::ZERO).test_only(true).done().is_some() {
                self.body.set_position(pos - side);
            }
            self.body.reset_physics_interpolation();
        } else {
            // кінь прибігає на свист
            if self.horse.get_position().distance_to(pos) > 3.0 {
                snd::pitched("horn", 0.25, 1.8);
            }
            self.body.set_position(v3(pos.x, pos.y.max(crate::terrain::footing(pos)), pos.z));
            self.face = self.vis.get_rotation().y;
            self.horse.reparent_ex(&self.vis).keep_global_transform(false).done();
            self.horse.set_transform(Transform3D::IDENTITY);
            hero::mount(&self.horse, &mut self.hero, "Ride");
            self.mounted = true;
        }
        self.anim = "";
        self.rest();
        self.hplay("Idle", 1.0);
        snd::play("cloth", 1.0);
        self.shape.set_radius(if self.mounted { 0.6 } else { 0.36 });
    }
    pub fn physics(&mut self, dt: f32) {
        if !self.active {
            self.body.set_velocity(Vector3::ZERO);
            return;
        }
        let input = Input::singleton();
        let iv = input.get_vector_ex("left", "right", "fwd", "back").deadzone(0.2).done();
        let dir = Basis::from_axis_angle(Vector3::UP, self.yaw) * v3(iv.x, 0.0, iv.y);
        let run = input.is_action_pressed("sprint");
        let top = match (self.mounted, run) {
            (true, r) => (if r { 13.0 } else { 7.0 }) * (1.0 + g::stat("ride") as f32 / 100.0),
            (false, true) => 7.2,
            (false, false) => 4.4,
        };
        let pos = self.pos();
        let v = self.body.get_velocity();
        let mut hv = v3(v.x, 0.0, v.z).move_toward(dir * top, dt * if self.mounted { 14.0 } else { 26.0 });
        let nx = pos + hv.normalized_or_zero() * 0.9;
        if self.t.land.wild() && hv.length() > 0.1 && self.t.blocked(pos, nx) {
            // біля урвища не стаємо як укопані, а йдемо вздовж краю
            hv = [0.5f32, 1.0, 1.4]
                .into_iter()
                .flat_map(|a| [a, -a])
                .map(|a| Basis::from_axis_angle(Vector3::UP, a) * hv * a.cos().max(0.35))
                .find(|v| !self.t.blocked(pos, pos + v.normalized_or_zero() * 0.9))
                .unwrap_or(Vector3::ZERO);
        }
        let nx = pos + hv.normalized_or_zero() * 0.9;
        if (hv.length() > 0.1 && self.t.blocked(pos, nx)) || nx.x.abs().max(nx.z.abs()) > crate::terrain::edge() {
            hv = Vector3::ZERO;
        }
        let vy = if self.body.is_on_floor() { -1.0 } else { v.y - 22.0 * dt };
        self.body.set_velocity(v3(hv.x, vy, hv.z));
        self.body.move_and_slide();
        let pos = self.pos();
        let gy = y(pos.x, pos.z);
        if pos.y < gy - 1.0 {
            self.body.set_position(v3(pos.x, gy + 0.2, pos.z));
        }
        let firm = self.body.is_on_floor() && self.body.get_floor_normal().y > 0.85 && pos.y > crate::terrain::WATER + 0.2;
        if firm && hv.length() > 1.0 && self.trail.last().is_none_or(|q| q.distance_to(pos) > 8.0) {
            if self.trail.len() > 30 {
                self.trail.remove(0);
            }
            self.trail.push(pos);
        }
        if self.t.land.wild() {
            // хто все ж зісковзнув у воду, лаву чи хмари, повертається на останнє тверде місце
            if pos.y < crate::terrain::WATER - 0.9 {
                let p = self.safe;
                self.place(p + v3(0.0, 0.2, 0.0));
                return;
            }
            if self.body.is_on_floor() && pos.y > crate::terrain::WATER + 0.2 && self.body.get_floor_normal().y > 0.85 && (gy > crate::terrain::WATER || pos.y > gy + 0.5) {
                self.safe = pos;
            }
        }
        self.speed = flat(self.body.get_velocity()).length();
        if dir.length() > 0.1 {
            let k = 1.0 - (-dt * if self.mounted { 6.0 } else { 11.0 }).exp();
            self.face = angle_to(self.face, dir.x.atan2(dir.z), k);
        }
        self.vis.set_rotation(v3(0.0, self.face, 0.0));
        let floor = self.body.is_on_floor();
        let s = self.speed;
        if self.mounted {
            // кінь нахиляється разом зі схилом
            let n = if floor { self.body.get_floor_normal() } else { Vector3::UP };
            let tilt = n.dot(v3(self.face.sin(), 0.0, self.face.cos())).clamp(-0.5, 0.5).asin();
            let mut r = self.horse.get_rotation();
            r.x = angle_to(r.x, tilt, dt * 6.0);
            self.horse.set_rotation(r);
            self.play(if s > 9.0 { "RideFast" } else { "Ride" }, 1.0);
            match s {
                s if s < 0.35 => self.hplay("Idle", 1.0),
                s => {
                    // зміна ходи з запасом, щоб кінь не смикався між двома
                    let k = |a: &'static str, up: f32| if self.hanim == a { up - 0.5 } else { up };
                    let (n, v) = if s > k("Gallop", 9.6) {
                        ("Gallop", 12.4)
                    } else if s > k("Canter", 5.2).min(k("Gallop", 5.7)) {
                        ("Canter", 6.6)
                    } else if s > k("Trot", 2.5).min(k("Canter", 3.0)) {
                        ("Trot", 3.7)
                    } else {
                        ("Walk", 1.75)
                    };
                    self.hplay(n, 1.0);
                    // ноги встигають рівно за землею: копита не ковзають
                    art::rate(&self.horse, (s / v).clamp(0.45, 1.5));
                }
            }
        } else {
            match s {
                s if s > 5.6 => self.play("Sprint", 1.1),
                s if s > 2.2 => self.play("Jog_Fwd", 1.05),
                s if s > 0.4 => self.play("Walk", 1.2),
                _ => self.play("Idle", 1.0),
            }
        }
        self.step += s * dt;
        if self.step > if self.mounted { 2.4 } else { 1.9 } && floor {
            self.step = 0.0;
            crate::amb::step(self.pos(), self.mounted);
        }
    }
    pub fn halt(&mut self) {
        self.body.set_velocity(Vector3::ZERO);
        self.speed = 0.0;
        self.rest();
        self.hplay("Idle", 1.0);
    }
    pub fn process(&mut self, dt: f32) {
        if !self.cam.is_current() {
            return;
        }
        if self.active {
            let r = Input::singleton().get_vector_ex("cam_l", "cam_r", "cam_u", "cam_d").deadzone(0.15).done();
            self.look(-r.x * r.x.abs() * 3.2 * dt, -r.y * r.y.abs() * 2.2 * dt);
        }
        self.camera(1.0 - (-dt * 14.0).exp());
    }
    fn camera(&mut self, k: f32) {
        let base = self.body.get_global_transform_interpolated().origin;
        self.cam_pos = self.cam_pos.lerp(base + v3(0.0, if self.mounted { 2.35 } else { 1.55 }, 0.0), k);
        let want = if self.mounted { 6.2 } else { 3.7 } + (self.speed * 0.09).clamp(0.0, 1.3);
        let rot = Basis::from_axis_angle(Vector3::UP, self.yaw) * Basis::from_axis_angle(Vector3::RIGHT, self.pitch);
        let from = self.cam_pos + rot * v3(if self.mounted { 0.0 } else { 0.42 }, 0.0, 0.0);
        let off = rot * v3(0.0, 0.0, 1.0);
        let mut lim = want;
        if let Some(mut q) = PhysicsRayQueryParameters3D::create(from, from + off * (want + 0.3)) {
            q.set_exclude(&array![self.body.get_rid()]);
            let space = self.body.get_world_3d().and_then(|w| w.get_direct_space_state());
            if let Some(h) = space.map(|mut s| s.intersect_ray(&q)).and_then(|h| h.get("position")) {
                lim = (from.distance_to(h.to::<Vector3>()) - 0.3).max(0.7);
            }
        }
        self.dist = if lim < self.dist { lim } else { lerp(self.dist, lim, k * 0.4) };
        let mut p = from + off * self.dist;
        p.y = p.y.max(y(p.x, p.z) + 0.3);
        self.cam.set_global_transform(xform(rot, p));
    }
    pub fn store(&self) {
        let p = self.pos();
        let mut s = gm();
        s.pos = [p.x, p.z];
        s.yaw = self.yaw;
        s.horse = if self.mounted {
            [p.x + 1.5, p.z]
        } else {
            let h = self.horse.get_position();
            [h.x, h.z]
        };
    }
}
