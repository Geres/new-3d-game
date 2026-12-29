//! Небо й погода: барви години, хмари, сонце, місяць, дощ, сніговії, пилові бурі й туман.
//! На правила гри не впливає. Погода залежить лише від дня й години, тож та сама мить завжди однакова.
use crate::battle;
use crate::g::{self, cfg, g};
use crate::snd;
use crate::terrain::Land;
use crate::util::*;
use crate::wild;
use crate::world::{self, World, sun_height};
use godot::classes::environment::{AmbientSource, BgMode};
use godot::classes::light_3d::Param;
use godot::classes::*;
use godot::prelude::*;
use std::cell::Cell;

thread_local!(static FORCE: Cell<Option<f32>> = const { Cell::new(None) });
/// Для знімків: погода заданої сили 0..1 замість звичайної.
pub fn force(w: Option<f32>) {
    FORCE.set(w);
}
fn forced() -> Option<f32> {
    FORCE.get().or_else(|| std::env::var("WEATHER").ok()?.parse().ok())
}

/// Напрям на світило за нахилом і поворотом світла в градусах; остання складова — видимість.
pub fn v4(pitch: f32, yaw: f32, on: f32) -> Vector4 {
    let (a, b) = (rad(-pitch), rad(yaw));
    Vector4::new(a.cos() * b.sin(), a.sin(), a.cos() * b.cos(), on)
}
fn share(name: &str, v: impl ToGodot) {
    RenderingServer::singleton().global_shader_parameter_set(name, &v.to_variant());
}

/// Усі барви неба для однієї миті.
#[derive(Clone)]
pub struct Tone {
    top: Color,
    hor: Color,
    pub haze: Color,
    ground: Color,
    sun: Color,
    lit: Color,
    shade: Color,
    cover: f32,
    veil: f32,
    glow: f32,
    murk: f32,
    warm: f32,
    night: f32,
}
impl Tone {
    /// Вечірній туман Сутіні: неба майже не видно, лише місяць крізь імлу.
    pub fn dusk() -> Tone {
        Tone { top: rgb(0.02, 0.036, 0.085), hor: rgb(0.09, 0.16, 0.24), haze: rgb(0.12, 0.2, 0.28), ground: rgb(0.03, 0.05, 0.08), sun: rgb(0.4, 0.5, 0.7), lit: rgb(0.16, 0.24, 0.34), shade: rgb(0.045, 0.075, 0.12), cover: 0.62, veil: 0.3, glow: 0.0, murk: 2.6, warm: 0.0, night: 0.6 }
    }
    /// Перший світанок звільненої Сутіні.
    pub fn free() -> Tone {
        Tone { top: rgb(0.24, 0.34, 0.54), hor: rgb(0.98, 0.68, 0.5), haze: rgb(0.85, 0.62, 0.5), ground: rgb(0.3, 0.24, 0.22), sun: rgb(1.0, 0.72, 0.45), lit: rgb(1.0, 0.78, 0.62), shade: rgb(0.42, 0.4, 0.52), cover: 0.46, veil: 0.6, glow: 0.9, murk: 9.0, warm: 0.8, night: 0.0 }
    }
    fn lerp(&self, o: &Tone, t: f32) -> Tone {
        let c = |a: Color, b: Color| a.lerp(b, t as f64);
        let f = |a: f32, b: f32| lerp(a, b, t);
        Tone { top: c(self.top, o.top), hor: c(self.hor, o.hor), haze: c(self.haze, o.haze), ground: c(self.ground, o.ground), sun: c(self.sun, o.sun), lit: c(self.lit, o.lit), shade: c(self.shade, o.shade), cover: f(self.cover, o.cover), veil: f(self.veil, o.veil), glow: f(self.glow, o.glow), murk: f(self.murk, o.murk), warm: f(self.warm, o.warm), night: f(self.night, o.night) }
    }
    fn of(d: &crate::db::SkyDef) -> Tone {
        let c = |c: [f32; 3]| rgb(c[0], c[1], c[2]);
        Tone { top: c(d.top), hor: c(d.hor), haze: c(d.haze), ground: c(d.ground), sun: c(d.sun), lit: c(d.lit), shade: c(d.shade), cover: d.cover, veil: d.veil, glow: d.glow, murk: d.murk, warm: d.warm, night: d.night }
    }
    /// День кожної землі має свій настрій.
    pub fn day(l: Land) -> Tone {
        if let Some(t) = wild::tone(l) {
            return Tone::of(&t.sky);
        }
        if let Some(s) = wild::turn_of(l).and_then(|t| t.sky.as_ref()) {
            return Tone::of(s);
        }
        let base = Tone { top: rgb(0.13, 0.33, 0.6), hor: rgb(0.54, 0.7, 0.82), haze: rgb(0.62, 0.7, 0.75), ground: rgb(0.22, 0.2, 0.17), sun: rgb(1.0, 0.93, 0.8), lit: rgb(0.98, 0.97, 0.94), shade: rgb(0.48, 0.56, 0.68), cover: 0.44, veil: 0.45, glow: 1.0, murk: 12.0, warm: 0.0, night: 0.0 };
        match l {
            Land::Snow => Tone { top: rgb(0.17, 0.37, 0.64), hor: rgb(0.63, 0.75, 0.86), haze: rgb(0.66, 0.74, 0.82), ground: rgb(0.45, 0.5, 0.58), lit: rgb(0.97, 0.98, 1.0), shade: rgb(0.52, 0.61, 0.74), cover: 0.4, veil: 0.6, ..base },
            Land::Bog => Tone { top: rgb(0.25, 0.36, 0.37), hor: rgb(0.54, 0.61, 0.5), haze: rgb(0.49, 0.57, 0.45), ground: rgb(0.14, 0.16, 0.11), sun: rgb(0.95, 0.95, 0.72), lit: rgb(0.74, 0.79, 0.68), shade: rgb(0.36, 0.43, 0.38), cover: 0.66, veil: 0.6, glow: 0.7, murk: 6.0, ..base },
            Land::Sand => Tone { top: rgb(0.2, 0.39, 0.58), hor: rgb(0.8, 0.7, 0.52), haze: rgb(0.74, 0.59, 0.42), ground: rgb(0.36, 0.26, 0.16), sun: rgb(1.0, 0.88, 0.66), lit: rgb(1.0, 0.95, 0.84), shade: rgb(0.6, 0.54, 0.5), cover: 0.26, veil: 0.55, glow: 1.4, murk: 7.5, ..base },
            _ => base,
        }
    }
    /// Схід і захід сонця.
    fn low(l: Land) -> Tone {
        if let Some(t) = wild::tone(l) {
            let day = Tone::of(&t.sky);
            return t.dusk.as_ref().map_or_else(|| Tone { hor: day.hor.lerp(rgb(1.0, 0.5, 0.2), 0.7), haze: day.haze.lerp(rgb(0.9, 0.54, 0.33), 0.6), sun: rgb(1.0, 0.6, 0.3), lit: day.lit.lerp(rgb(1.0, 0.67, 0.47), 0.7), warm: 1.0, ..day.clone() }, Tone::of);
        }
        if let Some(s) = wild::turn_of(l).and_then(|t| t.dusk.as_ref()) {
            return Tone::of(s);
        }
        let base = Tone { top: rgb(0.17, 0.27, 0.46), hor: rgb(1.0, 0.5, 0.2), haze: rgb(0.9, 0.54, 0.33), ground: rgb(0.2, 0.15, 0.14), sun: rgb(1.0, 0.6, 0.3), lit: rgb(1.0, 0.67, 0.47), shade: rgb(0.34, 0.33, 0.45), warm: 1.0, veil: 0.6, glow: 1.1, murk: 11.0, ..Tone::day(l) };
        match l {
            Land::Snow => Tone { hor: rgb(1.0, 0.57, 0.38), haze: rgb(0.84, 0.6, 0.54), ground: rgb(0.36, 0.34, 0.42), lit: rgb(1.0, 0.72, 0.62), ..base },
            Land::Bog => Tone { top: rgb(0.24, 0.29, 0.33), hor: rgb(0.8, 0.56, 0.32), haze: rgb(0.6, 0.48, 0.34), lit: rgb(0.84, 0.62, 0.42), murk: 6.0, glow: 0.8, ..base },
            Land::Sand => Tone { hor: rgb(0.97, 0.52, 0.26), haze: rgb(0.8, 0.46, 0.28), murk: 8.0, glow: 1.4, ..base },
            _ => base,
        }
    }
    fn dark(l: Land) -> Tone {
        if let Some(t) = wild::tone(l) {
            let day = Tone::of(&t.sky);
            // ніч зберігає відтінок свого дня
            let k = |c: Color, n: Color| n.lerp(rgb(n.r * c.r * 2.2, n.g * c.g * 2.2, n.b * c.b * 2.2), 0.6);
            return t.night.as_ref().map_or_else(|| Tone { top: k(day.top, rgb(0.05, 0.08, 0.17)), hor: k(day.hor, rgb(0.12, 0.18, 0.29)), haze: k(day.haze, rgb(0.085, 0.13, 0.215)), ground: rgb(0.02, 0.025, 0.04), sun: rgb(0.3, 0.35, 0.5), lit: rgb(0.25, 0.31, 0.44), shade: rgb(0.085, 0.12, 0.2), glow: 0.0, night: 1.0, warm: 0.0, veil: 0.3, ..day.clone() }, Tone::of);
        }
        let base = Tone { top: rgb(0.05, 0.08, 0.17), hor: rgb(0.12, 0.18, 0.29), haze: rgb(0.085, 0.13, 0.215), ground: rgb(0.02, 0.025, 0.04), sun: rgb(0.3, 0.35, 0.5), lit: rgb(0.25, 0.31, 0.44), shade: rgb(0.085, 0.12, 0.2), glow: 0.0, murk: 8.0, night: 1.0, warm: 0.0, veil: 0.3, ..Tone::day(l) };
        match l {
            Land::Bog => Tone { top: rgb(0.045, 0.08, 0.11), hor: rgb(0.1, 0.17, 0.185), haze: rgb(0.08, 0.135, 0.145), murk: 4.5, night: 0.7, ..base },
            Land::Sand => Tone { hor: rgb(0.12, 0.13, 0.2), haze: rgb(0.105, 0.115, 0.17), ..base },
            _ => base,
        }
    }
    /// Те саме небо в найгіршу погоду; `d` — наскільки темно.
    fn storm(&self, l: Land, d: f32) -> Tone {
        let k = |c: Color| c.lerp(times(c, 0.32).with_alpha(1.0), d as f64);
        match l.base() {
            Land::Sand => Tone { top: k(rgb(0.52, 0.38, 0.24)), hor: k(rgb(0.68, 0.48, 0.29)), haze: k(rgb(0.66, 0.46, 0.28)), sun: k(rgb(1.0, 0.7, 0.4)), lit: k(rgb(0.74, 0.55, 0.36)), shade: k(rgb(0.46, 0.33, 0.21)), cover: 0.6, murk: 1.6, glow: 0.55, warm: self.warm * 0.3, night: self.night * 0.2, ..self.clone() },
            Land::Snow => Tone { top: k(rgb(0.5, 0.57, 0.66)), hor: k(rgb(0.66, 0.72, 0.79)), haze: k(rgb(0.7, 0.76, 0.83)), lit: k(rgb(0.78, 0.83, 0.89)), shade: k(rgb(0.52, 0.59, 0.68)), cover: 0.92, murk: 2.2, glow: 0.2, warm: self.warm * 0.3, night: self.night * 0.15, ..self.clone() },
            _ => {
                let green = if l.base() == Land::Bog { 1.0 } else { 0.0 };
                let m = |r: f32, g: f32, b: f32| k(rgb(r - 0.02 * green, g + 0.01 * green, b - 0.05 * green));
                Tone { top: m(0.27, 0.32, 0.38), hor: m(0.44, 0.49, 0.54), haze: m(0.45, 0.5, 0.54), lit: m(0.56, 0.6, 0.65), shade: m(0.26, 0.3, 0.36), cover: 0.96, murk: 5.0, glow: 0.15, warm: self.warm * 0.35, night: self.night * 0.15, ..self.clone() }
            }
        }
    }
}

/// Натовп часток, що весь живе у шейдері: скільки їх видно, каже `visible_instance_count`.
struct Swarm {
    node: Gd<MultiMeshInstance3D>,
    mm: Gd<MultiMesh>,
    mat: Gd<ShaderMaterial>,
    /// Скільки часток за кожної якості графіки.
    most: [i32; 3],
    space: Vector3,
    run: Vector3,
    shown: i32,
}
impl Swarm {
    fn new(root: &mut Gd<Node3D>, sh: &str, most: [i32; 3], space: Vector3) -> Swarm {
        let mut mat = shader(sh);
        mat.set_shader_parameter("box", &space.to_variant());
        mat.set_render_priority(2);
        let mut q = QuadMesh::new_gd();
        q.set_material(&mat);
        let mut mm = MultiMesh::new_gd();
        mm.set_transform_format(multi_mesh::TransformFormat::TRANSFORM_3D);
        mm.set_mesh(&q);
        mm.set_instance_count(most[2]);
        for i in 0..most[2] {
            mm.set_instance_transform(i, Transform3D::IDENTITY);
        }
        mm.set_visible_instance_count(0);
        let mut node = MultiMeshInstance3D::new_alloc();
        node.set_multimesh(&mm);
        // частки завжди довкола камери, де б не стояв вузол
        node.set_custom_aabb(Aabb::new(Vector3::ONE * -2000.0, Vector3::ONE * 4000.0));
        node.set_visible(false);
        no_shadow(&mut node);
        root.add_child(&node);
        Swarm { node, mm, mat, most, space, run: Vector3::ZERO, shown: 0 }
    }
    fn set(&mut self, k: &str, v: impl ToGodot) {
        self.mat.set_shader_parameter(k, &v.to_variant());
    }
    fn show(&mut self, share: f32) {
        let n = (self.most[cfg().look()] as f32 * share.clamp(0.0, 1.0)) as i32;
        if n != self.shown {
            self.shown = n;
            self.mm.set_visible_instance_count(n);
            self.node.set_visible(n > 0);
        }
    }
    fn blow(&mut self, by: Vector3) {
        let w = |a: f32, b: f32| (a).rem_euclid(b * 4.0);
        let r = self.run + by;
        self.run = v3(w(r.x, self.space.x), w(r.y, self.space.y), w(r.z, self.space.z));
        let r = self.run;
        self.set("run", r);
    }
}

pub struct Sky {
    land: Land,
    mat: Gd<ShaderMaterial>,
    /// 0..1: наскільки героїня під склепінням, де не сніжить.
    roofed: f32,
    fall: Option<Swarm>,
    mist: Option<Swarm>,
    pub sun: Vector4,
    pub moon: Vector4,
    /// Густина туману без погоди.
    pub fog: f32,
    /// Сила погоди зараз: 0 ясно, 1 негода.
    pub now: f32,
    fresh: bool,
    field: bool,
    on: bool,
    wet: f32,
    t: f32,
    drift: Vector4,
    haze: Color,
    amb: f32,
    bolt_in: f32,
    bolt: f32,
    boom: f32,
    bolts: u32,
}
/// Випадкове 0..1 за номером: не чіпає спільного генератора, яким грають бої.
fn dice(n: i32, salt: i32) -> f32 {
    let mut x = (n as u32).wrapping_mul(0x9E37_79B9) ^ (salt as u32).wrapping_mul(0x85EB_CA6B);
    x = (x ^ (x >> 15)).wrapping_mul(0x2C1B_3C6D);
    x = (x ^ (x >> 12)).wrapping_mul(0x297A_2D39);
    (x ^ (x >> 15)) as f32 / u32::MAX as f32
}
fn wave(t: f32, salt: i32) -> f32 {
    let i = t.floor();
    lerp(dice(i as i32, salt), dice(i as i32 + 1, salt), ss(0.0, 1.0, t - i))
}
/// Погода землі о такій порі: 0 ясно, 1 злива, хуртовина чи пилова буря.
fn forecast(l: Land, now: f32) -> f32 {
    let salt = l.num() * 7 + 3;
    let n = wave(now * 6.0, salt) * 0.7 + wave(now * 17.0, salt + 1) * 0.3;
    // частки, що завжди в повітрі, заступають негоду
    if wild::fall(l).is_some() || wild::turn_of(l).is_some_and(|t| t.still) {
        return 0.0;
    }
    match l.base() {
        // перший ранок ясний, щоб роздивитися світ
        Land::Home => ss(0.54, 0.78, n) * ss(1.5, 1.8, now),
        Land::Bog => ss(0.44, 0.74, n),
        Land::Snow => ss(0.45, 0.78, n),
        Land::Sand => ss(0.56, 0.78, n),
        Land::City => n,
        Land::Crypt | Land::Wild(_) => 0.0,
    }
}

impl Sky {
    /// Негода зараз: сила й мокра земля.
    pub fn bad(&self) -> (f32, f32) {
        (forecast(self.land, self.now), self.wet)
    }
    pub fn in_field(&self) -> bool {
        self.field
    }
    pub fn new(land: Land) -> Sky {
        Sky { land, mat: shader("sky"), roofed: 0.0, fall: None, mist: None, sun: v4(-33.0, 52.0, 1.0), moon: v4(-24.0, 28.0, 0.0), fog: 0.0062, now: 0.0, fresh: true, field: false, on: true, wet: 0.0, t: 0.0, drift: Vector4::ZERO, haze: Color::WHITE, amb: 0.85, bolt_in: 12.0, bolt: 9.0, boom: 0.0, bolts: 0 }
    }
    /// Ставить небо в оточення й готує частки погоди для своєї землі.
    pub fn raise(&mut self, e: &mut Gd<Environment>, root: &mut Gd<Node3D>) {
        if self.land == Land::Crypt {
            return;
        }
        let tex = res::<Texture2D>("res://assets/sky/clouds.png");
        self.mat.set_shader_parameter("clouds", &tex.to_variant());
        let mut s = godot::classes::Sky::new_gd();
        s.set_material(&self.mat);
        s.set_radiance_size(sky::RadianceSize::SIZE_128);
        s.set_process_mode(sky::ProcessMode::INCREMENTAL);
        e.set_background(BgMode::SKY);
        e.set_sky(&s);
        // темне небо без цього йде сходинками
        crate::util::root().set_use_debanding(true);
        let own = wild::fall(self.land);
        let turned = wild::turn_of(self.land);
        let mut fall = match self.land.base() {
            _ if own.is_some() => own.map(|q| {
                let k = [0.4, 0.7, 1.0].map(|k| (k * 1500.0 * q.share) as i32);
                Swarm::new(root, "fall", k, v3(26.0, 12.0, 26.0))
            }),
            _ if turned.is_some_and(|t| t.still) => None,
            Land::City => None,
            Land::Snow => Some(Swarm::new(root, "fall", [450, 900, 1500], v3(24.0, 13.0, 24.0))),
            Land::Sand => Some(Swarm::new(root, "fall", [300, 600, 1000], v3(26.0, 9.0, 26.0))),
            _ => Some(Swarm::new(root, "fall", [700, 1300, 2000], v3(17.0, 11.0, 17.0))),
        };
        if let Some(f) = &mut fall {
            match self.land.base() {
                _ if own.is_some() => {
                    let q = own.unwrap();
                    f.set("round_", q.round);
                    f.set("size", v2(q.size[0], q.size[1]));
                }
                Land::Snow => {
                    f.set("round_", 1.0);
                    f.set("size", v2(0.075, 0.075));
                }
                Land::Sand => f.set("size", v2(0.024, 0.42)),
                _ => f.set("size", v2(0.014, 0.62)),
            }
        }
        self.fall = fall;
        let mist = match self.land.base() {
            // туман зійшов разом із правдою
            _ if !self.land.wild() && turned.is_some_and(|t| t.mist.is_none()) => None,
            _ if self.land.wild() => wild::tone(self.land).and_then(|t| t.mist).map(|_| ([0, 14, 22], v3(64.0, 3.4, 64.0), v2(20.0, 5.0))),
            Land::City | Land::Bog => Some(([0, 16, 26], v3(64.0, 3.0, 64.0), v2(19.0, 4.6))),
            Land::Snow => Some(([0, 12, 20], v3(60.0, 2.6, 60.0), v2(20.0, 4.2))),
            Land::Sand => Some(([0, 14, 22], v3(66.0, 5.0, 66.0), v2(24.0, 9.0))),
            _ => None,
        };
        self.mist = mist.map(|(n, b, s)| {
            let mut m = Swarm::new(root, "mist", n, b);
            m.set("clouds", tex.clone());
            m.set("size", s);
            m
        });
    }
    pub fn paint(&mut self, t: &Tone) {
        self.haze = t.haze;
        let m = &mut self.mat;
        for (k, c) in [("top", t.top), ("hor", t.hor), ("haze", t.haze), ("ground", t.ground), ("sun_col", t.sun), ("lit", t.lit), ("shade", t.shade)] {
            m.set_shader_parameter(k, &c.to_variant());
        }
        for (k, x) in [("cover", t.cover), ("veil", t.veil), ("glow", t.glow), ("murk", t.murk), ("warm", t.warm), ("night", t.night), ("rich", if cfg().quality > 0 { 1.0 } else { 0.0 })] {
            m.set_shader_parameter(k, &x.to_variant());
        }
    }
    fn target(&self) -> f32 {
        if !cfg().weather {
            return 0.0;
        }
        // перевірки й знімки бачать ясний день, якщо не просять іншого
        forced().unwrap_or_else(|| if crate::game::auto().is_some() { 0.0 } else { forecast(self.land, g::now()) })
    }
    /// Погода, якою вона здається: у бою спокійніша, щоб поле читалося.
    fn feel(&self) -> f32 {
        if self.field { self.now.min(0.35) } else { self.now }
    }
}

/// Щокадру, навіть у бою та під час розмов: вітер, частки, блискавки.
pub fn frame(dt: f32) {
    if !world::ready() || world::w().land == Land::Crypt {
        return;
    }
    let field = battle::on_field();
    let at = if field {
        battle::b().pos
    } else if crate::player::ready() {
        crate::player::p().pos()
    } else {
        Vector3::ZERO
    };
    let boom = world::wm().air(dt, at, field);
    if let Some(v) = boom {
        snd::pitched("thunder", v, 0.9);
    }
}

impl World {
    /// Куди світять сонце й місяць. Диск сонця сідає за обрій, а світло лишається трохи вище.
    pub(crate) fn sun_pos(&mut self) {
        let e = sun_height();
        let c = g().clock;
        let yaw = lerp(118.0, -58.0, ((c - 0.25) / 0.5).clamp(0.0, 1.0));
        let pitch = lerp(8.0, 52.0, e.clamp(0.0, 1.0));
        let n = ((c - 0.75).rem_euclid(1.0) / 0.5).clamp(0.0, 1.0);
        let (my, mp) = (lerp(96.0, -34.0, n), 9.0 + 19.0 * (n * PI).sin());
        self.sun.set_rotation_degrees(if e > -0.05 { v3(-pitch, yaw, 0.0) } else { v3(-(mp + 14.0).max(30.0), my, 0.0) });
        let seen = if e < 0.2 { lerp(-5.0, 16.8, (e + 0.1) / 0.3) } else { pitch };
        self.sky.sun = v4(-seen, yaw, ss(-0.14, -0.04, e));
        self.sky.moon = v4(-mp, my, self.dark() * ss(0.02, 0.12, n) * ss(0.98, 0.88, n));
    }
    /// Кольори неба, сонця й туману для поточної години та погоди.
    pub fn daylight(&mut self) {
        let e = sun_height();
        let d = self.dark();
        let warm = ss(0.62, 0.02, e) * (1.0 - d);
        self.sun_pos();
        let l = self.land;
        let w = self.sky.feel();
        // найтепліше небо саме біля обрію, вище воно швидко синішає
        let fire = ss(0.5, 0.05, e) * (1.0 - d);
        let clear = Tone::day(l).lerp(&Tone::low(l), fire).lerp(&Tone::dark(l), d);
        let t = clear.lerp(&clear.storm(l, d), w);
        self.sky.paint(&t);
        let mix = |a: Color, b: Color, c: Color| a.lerp(b, warm as f64).lerp(c, d as f64);
        let mut sun = lerp(1.5, 1.2, warm) * (1.0 - d) + 0.5 * d;
        if e.abs() < 0.09 {
            sun *= 0.35 + e.abs() * 7.0;
        }
        let mut amb = if d < 0.5 { lerp(0.84, 0.3, d * 2.0) } else { lerp(0.3, 0.55, d * 2.0 - 1.0) };
        // звичайна густина туману, наскільки її множить негода, скільки сонця вона краде
        let (fog, thick, dim) = match l.base() {
            _ if l.wild() => (wild::tone(l).unwrap().fog, if l.base() == Land::Snow { 2.4 } else { 1.3 }, 0.65),
            Land::Snow => (0.0085, 2.6, 0.6),
            Land::Sand => (0.006, 3.6, 0.55),
            Land::Bog => (0.015, 0.8, 0.6),
            _ => (0.0062, 1.3, 0.72),
        };
        match l {
            Land::Wild(_) => {
                let t = wild::tone(l).unwrap();
                sun *= lerp(t.sun[3], 1.0, d);
                amb *= lerp(t.amb, 1.0, d);
            }
            Land::Snow => (sun, amb) = (sun * 0.8, amb * 0.72),
            Land::Sand => (sun, amb) = (sun * 0.95, amb * 0.8),
            Land::Bog => sun *= 0.72,
            _ => {}
        }
        let turned = wild::turn_of(l).filter(|_| !l.wild());
        let fog = turned.and_then(|t| t.fog).unwrap_or(fog);
        if let Some(t) = turned {
            sun *= lerp(t.sun.map_or(1.0, |s| s[3]), 1.0, d);
            amb *= lerp(t.amb.unwrap_or(1.0), 1.0, d);
        }
        let grey = rgb(0.86, 0.9, 0.96).lerp(rgb(0.55, 0.7, 1.0), d as f64);
        let tint = if l.base() == Land::Sand { rgb(1.0, 0.74, 0.48) } else { grey };
        let noon = wild::tone(l).map(|t| t.sun).or(turned.and_then(|t| t.sun)).map_or(rgb(1.0, 0.95, 0.88), |s| rgb(s[0], s[1], s[2]));
        self.sun.set_color(mix(noon, rgb(1.0, 0.62, 0.36), rgb(0.55, 0.7, 1.0)).lerp(tint, (w * 0.7) as f64));
        self.sun.set_param(Param::ENERGY, sun * (1.0 - dim * w * (1.0 - 0.6 * d)));
        // у бою камера далеко: туман рідшає, щоб поле читалося
        self.sky.fog = if self.sky.field { fog * 0.4 } else { fog * (1.0 + thick * w) };
        self.sky.amb = amb;
        let v = &mut self.env;
        v.set_fog_density(self.sky.fog);
        v.set_fog_aerial_perspective(0.35);
        v.set_fog_sun_scatter(0.25 * (1.0 - w));
        v.set_fog_light_color(t.haze);
        v.set_ambient_source(if d < 0.5 { AmbientSource::SKY } else { AmbientSource::COLOR });
        v.set_ambient_light_color(rgb(0.36, 0.48, 0.72));
        v.set_ambient_light_energy(amb);
        self.shelter();
    }
    /// Рухає хмари й погоду. Повертає гучність грому, якщо він саме докотився.
    fn air(&mut self, dt: f32, at: Vector3, field: bool) -> Option<f32> {
        let cycle = self.def.cycle;
        let dark = self.dark();
        let s = &mut self.sky;
        let want = s.target();
        let was = s.now;
        let jump = s.fresh || forced().is_some() || (crate::game::auto().is_some() && dt == 0.0);
        s.now = if jump { want } else { s.now + (want - s.now).clamp(-dt / 8.0, dt / 8.0) };
        let redo = field != s.field || cfg().weather != s.on || (jump && (was != s.now || dt == 0.0));
        (s.fresh, s.field, s.on) = (false, field, cfg().weather);
        if redo && cycle {
            self.daylight();
        }
        let s = &mut self.sky;
        let w = s.feel();
        s.t += dt;
        let t = s.t;
        let gust = 0.65 + 0.35 * (t * 0.43).sin() * (t * 0.19 + 1.0).sin() + 0.1 * (t * 1.7).sin();
        // хмари: у негоду біжать швидше
        let v = dt * 0.0011 * (1.0 + 1.6 * w);
        s.drift.x = (s.drift.x + v) % 1.0;
        s.drift.y = (s.drift.y + v * 0.45) % 1.0;
        s.drift.z = (s.drift.z + dt * 0.0004) % 5.0;
        // мокра земля сохне повільніше, ніж мокріє
        let rains = matches!(s.land.base(), Land::Home | Land::Bog) && !(s.land.wild() && (!cycle || wild::tone(s.land).is_some_and(|t| t.fall.is_some())));
        let soak = if rains { ss(0.12, 0.6, s.now) } else { 0.0 };
        s.wet = if jump { soak } else if soak > s.wet { (s.wet + dt / 25.0).min(soak) } else { (s.wet - dt / 70.0).max(soak) };
        // далека блискавка: м'який спалах, а грім згодом
        let mut boom = None;
        if rains && s.now > 0.66 && !field {
            s.bolt_in -= dt;
            if s.bolt_in <= 0.0 {
                s.bolts += 1;
                let k = dice(s.bolts as i32, 40);
                s.bolt_in = 28.0 + 45.0 * k;
                s.bolt = 0.0;
                s.boom = 2.2 + 3.5 * dice(s.bolts as i32, 41);
            }
        }
        s.bolt += dt;
        if s.boom > 0.0 {
            s.boom -= dt;
            if s.boom <= 0.0 {
                boom = Some(0.35 + 0.3 * dice(s.bolts as i32, 42));
            }
        }
        let b = s.bolt;
        let flash = if b < 1.5 { ((-b * 6.0).exp() + if b > 0.22 { 0.7 * (-(b - 0.22) * 5.0).exp() } else { 0.0 }) * ss(0.0, 0.05, b) * 0.6 } else { 0.0 };
        s.drift.w = flash;
        if cycle && b < 1.6 {
            self.env.set_ambient_light_energy(s.amb * (1.0 + flash * 0.9));
        }
        if s.land == Land::City {
            // туман міста дихає
            self.env.set_fog_density(s.fog * if s.on { 1.0 + 0.16 * (t * 0.11).sin() } else { 1.0 });
        }
        share("sky_run", s.drift);
        share("sky_sun", s.sun);
        share("sky_moon", s.moon);
        share("land_wet", s.wet);
        s.roofed = self.wild.as_ref().map_or(0.0, |w| w.cave);
        s.flow(dt, at, w, gust, dark);
        self.under_roof(dt, at, field, jump);
        boom
    }
}
impl Sky {
    /// Дощ, сніг, пісок і клуби туману.
    fn flow(&mut self, dt: f32, at: Vector3, w: f32, gust: f32, dark: f32) {
        let calm = if self.field { 0.5 } else { 1.0 };
        let on = if self.on { calm } else { 0.0 };
        let t = self.t;
        let light = |day: Color, night: Color| day.lerp(night, dark as f64);
        if let Some(f) = &mut self.fall {
            // напрям, швидкість, частка, барва, гойдання
            let own = wild::fall(self.land);
            let (go, share, col, sway) = match self.land.base() {
                _ if own.is_some() => {
                    let q = own.unwrap();
                    let c = rgba(q.col[0], q.col[1], q.col[2], q.col[3]);
                    (v3(q.go[0] * gust, q.go[1], q.go[2] * gust), 1.0, light(c, times(c, 0.75).with_alpha(c.a)), q.sway)
                }
                Land::Snow => {
                    let h = 0.5 + w * 10.0 * gust;
                    (v3(h, -1.3 - 2.2 * w, h * 0.35), 0.28 + 0.72 * w, light(rgba(0.95, 0.97, 1.0, 0.85), rgba(0.55, 0.63, 0.8, 0.75)), 0.35)
                }
                Land::Sand => (v3(4.0 + 11.0 * w * gust, -0.25, 1.6 + 4.0 * w * gust), 0.16 + 0.84 * w, light(rgba(1.0, 0.84, 0.6, 0.4 + 0.3 * w), rgba(0.3, 0.27, 0.27, 0.3)), 0.25),
                _ => (v3(1.6 + 2.4 * w * gust, -16.0, 0.8), ss(0.12, 0.95, w), light(rgba(0.84, 0.89, 0.95, 0.4), rgba(0.42, 0.5, 0.64, 0.38)), 0.0),
            };
            f.show(share * on * if own.is_none() { 1.0 - self.roofed } else { 1.0 });
            if f.shown > 0 {
                f.blow(go * dt);
                f.set("dir", go.normalized());
                f.set("col", col);
                f.set("sway", sway);
                f.set("phase", t % 1000.0);
                f.set("ahead", if self.field { 17.0 } else { 6.5 });
            }
        }
        if let Some(m) = &mut self.mist {
            let own = wild::tone(self.land).and_then(|t| t.mist);
            let (go, a) = match self.land.base() {
                _ if self.land.wild() => (v3(0.7, 0.0, 0.3), own.map_or(0.0, |q| q[3])),
                Land::Snow => (v3(9.0 * gust, 0.0, 3.2 * gust), ss(0.25, 1.0, w) * 0.42),
                Land::Sand => (v3(10.0 * gust, 0.0, 3.6 * gust), ss(0.2, 1.0, w) * 0.5),
                Land::Bog => (v3(0.5, 0.0, 0.25), 0.3 + 0.1 * w),
                _ => (v3(0.45, 0.0, -0.2), 0.34),
            };
            // у бою хуртовина й пил стелилися б просто на загонах
            let hush = self.field && matches!(self.land.base(), Land::Snow | Land::Sand);
            m.show(if a > 0.01 && !hush { on } else { 0.0 });
            if m.shown > 0 {
                m.blow(go * dt);
                let c = self.haze.lerp(light(rgb(0.9, 0.93, 0.95), rgb(0.3, 0.38, 0.48)), 0.22);
                let c = own.map_or(c, |q| c.lerp(rgb(q[0], q[1], q[2]), 0.6));
                m.set("col", c.with_alpha(a * calm));
                m.set("mid", at + v3(0.0, 0.9, 0.0));
                m.set("phase", t % 1000.0);
            }
        }
    }
}
