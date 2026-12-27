//! Покроковий бій на гексах просто на місцевості.
use crate::pet;
use crate::art::{self, merged, part};
use crate::battle_hud::Hud;
use crate::db::{self, Abil, BattleDef, Id, Kind, Unit};
use crate::g::{self, Squad, cfg, cfg_mut, g, gm, toast};
use crate::terrain::{Land, WATER, ground, y};
use crate::util::*;
use crate::{game, inp, rt, screens, snd, world};
use godot::classes::base_material_3d::{BillboardMode, CullMode, Feature, Flags};
use godot::classes::mesh::PrimitiveType;
use godot::classes::node::PhysicsInterpolationMode;
use godot::classes::*;
use godot::prelude::*;
use std::cell::{Cell as Flag, Ref, RefCell, RefMut};
use std::collections::VecDeque;

/// Поле — прямокутник: 7 клітинок упоперек і від 9 до 11 між військами.
pub const COLS: i32 = 7;
pub const ROWS: i32 = 11;
const R: f32 = 1.42;
/// Перешкоди: літера на карті бою, назва й висота. Дорогу заступають усі, стрілу не спиняє жодна, лише прикриває ціль.
const BLOCKS: [(char, &str, f32); 15] = [
    ('g', "crag", 2.4),
    ('t', "tree", 4.0),
    ('i', "ice", 2.4),
    ('p', "pillar", 3.0),
    ('w', "wall", 2.6),
    ('v', "wagon", 2.2),
    ('h', "hay", 2.2),
    ('s', "stack", 2.3),
    ('o', "fountain", 1.0),
    ('r', "rock", 0.9),
    ('l', "log", 0.6),
    ('b', "barrel", 1.0),
    ('c', "crate", 1.0),
    ('f', "fence", 1.0),
    ('d', "dummy", 1.0),
];
const FORM: [[f32; 2]; 5] = [[0.0, 0.62], [-0.62, 0.12], [0.62, 0.12], [-0.34, -0.55], [0.38, -0.55]];

pub struct Cell {
    pub pos: Vector3,
    /// Можна стояти.
    pub ok: bool,
    /// Належить полю (разом із перешкодами).
    pub inb: bool,
    /// Висота перешкоди, що закриває огляд; 0 — огляд вільний.
    pub tall: f32,
    /// Чотири кільця по 12 точок для малювання.
    ring: [[Vector3; 12]; 4],
}
pub struct Stack {
    pub id: Id,
    pub u: &'static Unit,
    pub side: i32,
    pub n: i32,
    pub n0: i32,
    /// Здоров'я першого воїна.
    pub top: i32,
    pub slot: i32,
    pub cd: i32,
    pub sweep: bool,
    pub spears: bool,
    /// Скільки раундів загін приймає удари на себе і скільки не може вжити вміння.
    pub lure: i32,
    pub hush: i32,
    /// Відповіді понад звичайну одну.
    extra: i32,
    pub weak: i32,
    pub rage: i32,
    pub slow: bool,
    pub cell: i32,
    pub node: Gd<Node3D>,
    pub figs: Vec<Gd<Node3D>>,
    pub shots: i32,
    pub ap: i32,
    pub retal: bool,
    pub waited: bool,
    /// Уже вдарив навздогін цього раунду; і чи вислизає сам, доки біжить ривком.
    pub snap: bool,
    pub slip: bool,
    pub guard: bool,
    pub stone: i32,
    pub stone_t: i32,
    /// Прокляття, лють, вітер: сила й скільки раундів лишилося.
    pub curse: (i32, i32),
    pub fury: (i32, i32),
    pub wind: (i32, i32),
    /// Отрута: шкода щораунду й раунди.
    pub poison: (i32, i32),
    pub frozen: bool,
    /// Уже бив цього бою; по кому стріляє поспіль і скільки разів.
    begun: bool,
    /// Гексів пройдено цього ходу.
    ran: i32,
    aimed: (usize, i32),
    /// Мітка слідопитки до кінця раунду, %.
    pub mark: i32,
    pub rank: i32,
    /// Обрана дія героїні.
    act: Option<Id>,
    way: i32,
    /// Прикликані на час бою.
    pub guest: bool,
    face: f32,
    pub flash: f32,
}
impl Stack {
    pub fn total(&self) -> i32 {
        if self.n > 0 { (self.n - 1) * self.u.hp + self.top } else { 0 }
    }
    pub fn full(&self) -> i32 {
        self.n0 * self.u.hp
    }
    pub fn abil(&self) -> Option<&'static Abil> {
        match self.act {
            Some(a) => Some(&db::db().m.acts[&a]),
            None => db::abil(&self.id),
        }
    }
    /// Скільки раундів відновлюється вміння: ветеранам треба на один менше.
    fn cooldown(&self, a: &Abil) -> i32 {
        let less = if self.act.is_some() {
            let k = match a.id.s() {
                "rally" => "y4",
                "falcon" => "u4",
                "circle" => "z4",
                "roar" => "r4",
                _ => return a.cd,
            };
            g::sk(k)
        } else {
            (self.rank >= 2) as i32
        };
        (a.cd - less).max(1)
    }
    fn has_abil(&self, id: &str) -> bool {
        self.abil().is_some_and(|a| a.id == *id)
    }
    pub fn pos(&self) -> Vector3 {
        self.node.get_position()
    }
}
thread_local! {
    /// Чи вгадано слабкість звіра перед полюванням.
    static TRIG: std::cell::Cell<[bool; 2]> = const { std::cell::Cell::new([false; 2]) };
    pub static PREP: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode {
    Plain,
    Abil,
    Spell(Id),
    /// Перехід: загін обрано, тепер гекс.
    Hop(usize),
    /// Помічник: його вміння обрано, тепер ціль.
    Pet(Id),
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Intent {
    None,
    Move,
    Melee,
    Shoot,
    Abil,
    Cast,
}
#[derive(Clone, Debug, Default)]
pub struct Outcome {
    pub win: bool,
    /// Скільки лишилося в кожному слоті війська.
    pub left: Vec<(i32, i32)>,
    pub rounds: i32,
    pub mana: i32,
}

pub struct Battle {
    pub root: Gd<Node3D>,
    pub id: Id,
    def: &'static BattleDef,
    pos: Vector3,
    yaw: f32,
    land: Land,
    pub cells: Vec<Cell>,
    pub stacks: Vec<Stack>,
    pub cur: Option<usize>,
    pub queue: VecDeque<usize>,
    pub round: i32,
    pub mana: i32,
    casts: i32,
    /// Чи вже спрацювала «Незламна».
    risen: bool,
    pub mode: Mode,
    pub cursor: i32,
    side_i: usize,
    from_cell: i32,
    /// Ціна кроку до гекса, -1 — недосяжний.
    pub reach: Vec<i32>,
    prev: Vec<i32>,
    pub player_turn: bool,
    pub busy: bool,
    pub auto: bool,
    pub fast: f32,
    pub over: bool,
    pub acted: bool,
    /// Гравець увімкнув автобій посеред свого ходу.
    handover: bool,
    /// Відновлення кожної дії героїні.
    pub cds: std::collections::HashMap<Id, i32>,
    /// Крижані стіни: гекс, раунди, модель.
    walls: Vec<(i32, i32, Gd<Node3D>)>,
    mesh: Gd<ImmediateMesh>,
    pub cam: Gd<Camera3D>,
    /// Скільки рядів між краями поля й перший з них.
    len: i32,
    off: i32,
    c_yaw: f32,
    c_pitch: f32,
    c_dist: f32,
    /// Для якого розміру екрана пораховано камеру.
    c_for: Vector2,
    /// Клітинка, яку вибрали дотиком: другий дотик по ній підтверджує.
    pub tapped: i32,
    /// Пальці на екрані: номер, місце, чи вже рухався.
    fingers: Vec<(i32, Vector2, bool)>,
    /// Коли курсор востаннє перескочив на іншу клітинку, мс.
    leapt: u64,
    c_pos: Vector3,
    /// Ярина як боєць.
    pub hs: usize,
    pub hud: Hud,
    rep: f32,
    mouse: Option<Vector3>,
    hidden: Vec<Gd<Node3D>>,
    /// Супутник стоїть позаду строю.
    mate: Option<Gd<Node3D>>,
    /// Помічник: постать і місце, куди він вертається.
    pup: Option<(Gd<Node3D>, Vector3)>,
    pub done: Option<Outcome>,
}

thread_local! {
    static B: &'static RefCell<Option<Battle>> = Box::leak(Box::new(RefCell::new(None)));
    static GEN: Flag<u32> = const { Flag::new(0) };
}
pub fn on_field() -> bool {
    B.with(|x| x.borrow().is_some())
}
pub fn b() -> Ref<'static, Battle> {
    Ref::map(B.with(|w| *w).borrow(), |w| w.as_ref().expect("бою немає"))
}
pub fn bm() -> RefMut<'static, Battle> {
    RefMut::map(B.with(|w| *w).borrow_mut(), |w| w.as_mut().expect("бою немає"))
}
/// Прибирає поле бою та повертає траву.
pub fn close() {
    GEN.set(GEN.get() + 1);
    if let Some(mut o) = B.with(|w| w.borrow_mut().take()) {
        for n in o.hidden.iter_mut().filter(|n| n.is_instance_valid()) {
            n.set_visible(true);
        }
        kill(o.hud.book.take());
        kill(Some(o.hud.root));
        kill(Some(o.root));
        if world::ready() {
            world::wm().quality();
        }
    }
}
async fn wait(t: f32) {
    let f = b().fast;
    if f <= 5.0 {
        rt::sleep((t / f) as f64).await;
    }
}

pub fn idx(c: i32, r: i32) -> i32 {
    r * COLS + c
}
/// Сусід у напрямку 0..5 (по 60 градусів), -1 — за краєм.
fn side_of(i: i32, d: i32) -> i32 {
    let (r, c) = (i / COLS, i % COLS);
    let o = if r & 1 == 1 { [[1, 0], [1, 1], [0, 1], [-1, 0], [0, -1], [1, -1]] } else { [[1, 0], [0, 1], [-1, 1], [-1, 0], [-1, -1], [0, -1]] }[d as usize];
    let (cc, rr) = (c + o[0], r + o[1]);
    if (0..COLS).contains(&cc) && (0..ROWS).contains(&rr) { idx(cc, rr) } else { -1 }
}
fn nbrs(i: i32) -> impl Iterator<Item = i32> {
    (0..6).map(move |d| side_of(i, d)).filter(|j| *j >= 0)
}
pub fn dist(a: i32, b: i32) -> i32 {
    let q = |i: i32| {
        let r = i / COLS;
        (i % COLS - (r - (r & 1)) / 2, r)
    };
    let ((aq, ar), (bq, br)) = (q(a), q(b));
    let (dq, dr) = (aq - bq, ar - br);
    (dq.abs() + dr.abs() + (dq + dr).abs()) / 2
}
fn path_to(mut i: i32, prev: &[i32]) -> Vec<i32> {
    let mut p = vec![i];
    while prev[i as usize] >= 0 {
        i = prev[i as usize];
        p.push(i);
    }
    p.reverse();
    p
}
/// На клітинці стоїть одна велика постать: скільки воїнів за нею, каже прапорець.
fn figs_for(_: &Unit, n: i32) -> usize {
    (n > 0) as usize
}
/// Постаті в бою більші, ніж у мандрівці: так їх видно й на малому екрані.
pub fn grow(u: &Unit) -> f32 {
    let k: f32 = match u {
        u if u.boss => 1.45,
        u if u.big > 0 => 1.6,
        u if u.beast => 2.2,
        _ => 2.05,
    };
    // велетні вищі за людей, але не заступають сусідніх клітинок; мамут довгий, тож іще нижчий
    let long = u.looks[0].beast.is_some_and(|b| b == "mammoth") || u.looks[0].mount.as_ref().is_some_and(|m| m.file == "mammoth");
    k.min(if u.boss { 6.8 } else if long { 3.9 } else { 5.0 } / u.height())
}
fn spot_of(u: &Unit, i: usize, f: usize) -> Vector3 {
    if f <= 1 {
        return Vector3::ZERO;
    }
    let (o, k) = if u.big > 0 { (FORM[i + 1], 1.05) } else { (FORM[i], if u.beast { 1.1 } else { 1.0 }) };
    v3(o[0], 0.0, o[1]) * k
}
fn roll(r: [i32; 2]) -> i32 {
    lerp(r[0] as f32, r[1] as f32, (rnd() + rnd()) * 0.5).round() as i32
}

/// Починає бій на місці `id`. `mana` задано під час штурму, коли мана лишилася від попереднього бою.
pub fn start(id: Id, mana: Option<i32>, fast: f32, auto: bool) {
    SUNG.set(0);
    close();
    let def = db::battle(&id);
    let (host, pos, yaw, dark, grass) = {
        let w = world::w();
        let s = &w.sites[&id];
        (w.root.clone(), s.pos, s.yaw, w.dark(), w.grass.clone())
    };
    let mut m = mana.unwrap_or_else(|| g::stat("mana_max"));
    if !def.drill && mana.is_none() {
        let h = std::mem::take(&mut gm().herbs);
        m += (h * 3).min(12);
    }
    let mut root = node3();
    root.set_physics_interpolation_mode(PhysicsInterpolationMode::OFF);
    host.get_parent().unwrap().add_child(&root);
    let mut hidden = vec![];
    for n in grass.get_children().iter_shared() {
        let mut n: Gd<Node3D> = n.cast();
        let p = n.get_position();
        if n.is_visible() && dist2(p.x, p.z, pos.x, pos.z) < 25.0 {
            n.set_visible(false);
            hidden.push(n);
        }
    }
    let mesh = ImmediateMesh::new_gd();
    let mut im = mi(&mesh);
    no_shadow(&mut im);
    let mut mt = sprite_mat(None, Color::WHITE, false, BillboardMode::DISABLED);
    mt.set_flag(Flags::ALBEDO_FROM_VERTEX_COLOR, true);
    mt.set_flag(Flags::SRGB_VERTEX_COLOR, true);
    mt.set_cull_mode(CullMode::DISABLED);
    mt.set_render_priority(1);
    im.set_material_override(&mt);
    root.add_child(&im);
    let mut cam = Camera3D::new_alloc();
    // вузький кут: поле лишається прямокутником, а не звужується вдалину
    cam.set_fov(30.0);
    // м'яке світло від глядача: спини загонів не зливаються в чорне
    let mut fill = DirectionalLight3D::new_alloc();
    fill.set_color(rgb(0.8, 0.88, 1.0));
    fill.set_param(light_3d::Param::ENERGY, 0.42);
    fill.set_param(light_3d::Param::SPECULAR, 0.1);
    fill.set_sky_mode(directional_light_3d::SkyMode::LIGHT_ONLY);
    fill.set_rotation(v3(0.35, 0.0, 0.0));
    cam.add_child(&fill);
    cam.set_far(420.0);
    root.add_child(&cam);
    if dark > 0.4 {
        // уночі поле бою трохи підсвічене, щоб загони було добре видно
        let mut l = DirectionalLight3D::new_alloc();
        l.set_rotation_degrees(v3(-50.0, yaw.to_degrees() + 20.0, 0.0));
        l.set_color(rgb(0.85, 0.88, 1.0));
        l.set_param(light_3d::Param::ENERGY, 0.7);
        root.add_child(&l);
    }
    let mut x = Battle {
        hud: Hud::new(),
        root,
        id,
        def,
        pos,
        yaw,
        land: ground().land,
        cells: vec![],
        stacks: vec![],
        cur: None,
        queue: VecDeque::new(),
        round: 0,
        mana: m,
        casts: 0,
        risen: false,
        mode: Mode::Plain,
        cursor: -1,
        side_i: 0,
        from_cell: -1,
        reach: vec![],
        prev: vec![],
        player_turn: false,
        busy: false,
        auto,
        fast,
        over: false,
        acted: false,
        handover: false,
        cds: Default::default(),
        walls: vec![],
        mesh,
        cam,
        len: ROWS,
        off: 0,
        // своє військо ліворуч, вороже праворуч
        c_yaw: PI * 0.5,
        c_pitch: -0.92,
        c_dist: 36.0,
        c_for: Vector2::ZERO,
        tapped: -1,
        fingers: vec![],
        leapt: 0,
        c_pos: pos,
        hs: 0,
        rep: 0.0,
        mouse: None,
        hidden,
        mate: None,
        pup: None,
        done: None,
    };
    x.len = if def.enemies.len() > 4 || def.enemies.iter().any(|q| db::unit(&q.0).boss) { 11 } else if def.enemies.len() == 4 { 10 } else { 9 };
    x.off = (ROWS - x.len) / 2;
    x.grid();
    let mut mine: g::Squads = vec![Squad("hero".into(), 1, 0, 0)];
    mine.extend(if def.drill { g::squads(&def.army) } else { g().army.clone() });
    x.place(&mine, 0);
    x.place(&g::squads(&def.enemies), 1);
    if !def.drill {
        def.enemies.iter().for_each(|q| crate::deeds::meet(q.0));
        x.pal();
        x.pup();
    }
    x.camera();
    x.cam.make_current();
    B.with(|w| *w.borrow_mut() = Some(x));
    if game::auto().is_none() {
        Input::singleton().set_mouse_mode(input::MouseMode::VISIBLE);
    }
    rt::spawn(run());
}

// ---------- поле ----------
fn ice_node(p: Vector3, rng: &mut Gd<RandomNumberGenerator>) -> Gd<Node3D> {
    let mut m = mat(rgba(0.5, 0.78, 0.95, 0.88), 0.08, 0.0, 0.06);
    see_through(&mut m);
    m.set_feature(Feature::RIM, true);
    let mut n = node3();
    n.set_position(p);
    for _ in 0..5 {
        let h = rng.randf_range(0.9, 2.3);
        let mut i = mi_at(&prism(v3(0.5, h, 0.45), &m), v3(rng.randf_range(-0.6, 0.6), h * 0.42, rng.randf_range(-0.6, 0.6)));
        i.set_rotation(v3(rng.randf_range(-0.3, 0.3), rng.randf() * TAU, rng.randf_range(-0.3, 0.3)));
        n.add_child(&i);
    }
    n
}
impl Battle {
    fn local(&self, x: f32, z: f32) -> Vector3 {
        let p = self.pos + Basis::from_axis_angle(Vector3::UP, self.yaw) * v3(x, 0.0, z);
        v3(p.x, y(p.x, p.z), p.z)
    }
    /// Прямокутне поле, а на ньому скелі, вози, мури: середина карти бою.
    fn grid(&mut self) {
        let t = ground();
        let ww = 3f32.sqrt() * R;
        let lift = if self.id == "c_stairs" { 0.24 } else { 0.07 };
        let near: Vec<[f32; 3]> = world::w().blockers.iter().filter(|q| dist2(q[0], q[1], self.pos.x, self.pos.z) < 40.0).copied().collect();
        for i in 0..COLS * ROWS {
            let (c, r) = ((i % COLS) as f32, (i / COLS) as f32);
            let odd = if (i / COLS) & 1 == 1 { 0.25 } else { -0.25 };
            let lx = (c - (COLS - 1) as f32 * 0.5 + odd) * ww;
            let lz = (r - self.off as f32 - (self.len - 1) as f32 * 0.5) * 1.5 * R;
            let p = self.local(lx, lz);
            let mark = self.mark_at(i);
            let mut inb = (self.off..self.off + self.len).contains(&(i / COLS));
            inb &= !(matches!(self.land, Land::Home | Land::Bog) && p.y < WATER + 0.3) && t.normal(p.x, p.z).y >= 0.8;
            inb &= near.iter().all(|q| dist2(q[0], q[1], p.x, p.z) >= q[2] + 0.75);
            let kind = BLOCKS.iter().find(|q| q.0 == mark);
            // будинок чи стовбур посеред поля теж прикриває
            let wall = near.iter().any(|q| q[2] >= 0.8 && dist2(q[0], q[1], p.x, p.z) < q[2] + 0.4);
            let tall = if wall { 4.0 } else { kind.filter(|_| inb).map_or(0.0, |q| q.2) };
            let ring = [0.52, 0.86, 0.95, 1.0].map(|k| {
                std::array::from_fn(|i| {
                    let a = TAU * i as f32 / 12.0 + PI / 6.0;
                    let rr = R * k * if i % 2 == 0 { 1.0 } else { 0.866 };
                    self.local(lx + a.cos() * rr, lz + a.sin() * rr) + v3(0.0, lift, 0.0)
                })
            });
            self.cells.push(Cell { pos: p, ok: inb, inb, ring, tall });
        }
        for i in 0..self.cells.len() {
            if let Some(o) = BLOCKS.iter().find(|q| q.0 == self.mark_at(i as i32)).filter(|_| self.cells[i].inb) {
                self.cells[i].ok = false;
                self.obstacle(o.1, self.cells[i].pos);
            }
        }
        // відрізані клаптики поля прибираємо
        let start = (0..self.cells.len()).filter(|i| self.cells[*i].ok).min_by(|a, b| {
            let k = |i: usize| v2((i as i32 % COLS - 3) as f32, (i as i32 / COLS - self.off - self.len + 2) as f32).length();
            k(*a).total_cmp(&k(*b))
        });
        let f = self.flood(start.expect("поле бою порожнє") as i32, 99, true).0;
        for (c, k) in self.cells.iter_mut().zip(f) {
            if c.ok && k < 0 {
                c.ok = false;
                c.inb = false;
            }
        }
        // камінь, до якого вже ніхто не підійде, лишається за межею поля
        for i in 0..self.cells.len() {
            if !self.cells[i].ok && !nbrs(i as i32).any(|j| self.c(j).ok) {
                self.cells[i].inb = false;
            }
        }
        self.border();
    }
    /// Що стоїть на клітинці. Ряди, де шикуються війська, завжди чисті.
    fn mark_at(&self, i: i32) -> char {
        let (c, r) = (i % COLS, i / COLS);
        if r < self.off + 2 || r >= self.off + self.len - 2 {
            return '.';
        }
        self.def.map.get(r as usize).and_then(|l| l.chars().nth(c as usize + 2)).filter(|m| *m != ' ').unwrap_or('.')
    }
    fn obstacle(&mut self, kind: &str, p: Vector3) {
        let mut rng = seeded((p.x * 31.0 + p.z * 17.0) as i64 as u64);
        let ash = self.id == "farm" || self.id == "fort";
        let mut tone = if ash { rgb(0.5, 0.46, 0.46) } else { Color::WHITE };
        if self.id.starts_with("c_") {
            tone = rgb(0.55, 0.6, 0.72);
        }
        if self.land == Land::Sand {
            tone = rgb(1.25, 0.9, 0.62);
        }
        let ry = rng.randf() * 360.0;
        let yaw = self.yaw.to_degrees();
        let t = Transform3D::IDENTITY;
        let parts = match kind {
            "ice" => {
                let n = ice_node(p, &mut rng);
                self.root.add_child(&n);
                return;
            }
            "hay" => {
                let mut h = art::hay();
                h.set_position(p - v3(0.0, 0.08, 0.0));
                h.set_rotation(v3(0.0, ry, 0.0));
                h.set_scale(Vector3::ONE * rng.randf_range(1.15, 1.3));
                self.root.add_child(&h);
                return;
            }
            "fountain" => {
                let mut n = node3();
                n.set_position(p);
                self.root.add_child(&n);
                let s = mat(rgb(0.3, 0.33, 0.38), 0.9, 0.0, 0.0);
                cyl(&mut n, 1.25, 1.2, 0.6, 0.3, &s);
                cyl(&mut n, 0.28, 0.22, 1.5, 0.75, &s);
                cyl(&mut n, 0.7, 0.75, 0.16, 1.5, &s);
                cyl(&mut n, 1.1, 1.1, 0.05, 0.59, &mat(rgb(0.2, 0.55, 0.7), 0.1, 0.0, 0.6));
                return;
            }
            "tree" => {
                let m = world::w().mesh_of(if ash { "DeadTree_1" } else { "CommonTree_1" }, 7.0, 0.1, rgb(0.95, 0.95, 0.75), 0.35);
                let mut i = mi(&m.0);
                i.set_transform(xform(turn(ry).scaled(Vector3::ONE * 0.46), p - v3(0.0, 0.1, 0.0)) * m.1);
                self.root.add_child(&i);
                return;
            }
            "rock" => vec![part(format!("nature/Rock_Medium_{}", rng.randi_range(1, 3)), xf(0.0, -0.2, 0.0, ry, 0.72)), part("nature/Rock_Medium_1", xf(0.7, -0.15, 0.5, ry * 2.0, 0.3))],
            "crag" => vec![part(format!("nature/Rock_Medium_{}", rng.randi_range(1, 3)), Transform3D::new(turn(ry).scaled(v3(0.95, 1.45, 0.95)), v3(0.0, -0.3, 0.0))), part("nature/Rock_Medium_2", xf(0.75, -0.2, 0.5, ry * 2.0, 0.4))],
            "stack" => vec![part("village/Prop_Crate", xf(-0.45, 0.0, 0.1, 12.0, 1.0)), part("village/Prop_Crate", xf(0.55, 0.0, 0.0, 40.0, 1.0)), part("village/Prop_Crate", xf(0.0, 0.95, 0.05, 25.0, 0.95)), part("props/Barrel", mv(0.2, 0.0, -0.85))],
            "crate" => vec![part("village/Prop_Crate", xf(-0.4, 0.0, 0.0, 20.0, 1.0)), part("village/Prop_Crate", xf(0.55, 0.0, 0.35, 50.0, 0.75)), part("props/Barrel", mv(0.3, 0.0, -0.7))],
            "barrel" => vec![part("props/Barrel", mv(-0.4, 0.0, 0.2)), part("props/Barrel", mv(0.4, 0.0, 0.35)), part("props/Barrel", mv(0.1, 0.0, -0.45))],
            "wagon" => vec![part("village/Prop_Wagon", xf(0.2, 0.0, 1.0, 95.0, 1.0))],
            "fence" => vec![part("village/Prop_WoodenFence_Single", xf(0.0, 0.0, 0.0, yaw, 1.0)), part("village/Prop_WoodenFence_Single", xf(0.0, 0.35, 0.0, yaw, 1.0))],
            "wall" => {
                tone = rgb(0.42, 0.39, 0.4);
                vec![part("village/Wall_UnevenBrick_Straight", xf(0.0, -1.3, 0.0, yaw + 62.0, 1.1))]
            }
            "dummy" => vec![part("props/Dummy", xf(0.0, 0.0, 0.0, ry, 1.0))],
            "log" => vec![part("village/Roof_Log", xf(0.0, 0.2, 0.0, ry, 0.22)), part("nature/Rock_Medium_2", xf(0.3, -0.15, 0.4, ry, 0.35))],
            "pillar" => {
                tone = rgb(0.5, 0.54, 0.62);
                vec![part("village/Corner_ExteriorWide_Brick", t), part("village/Corner_ExteriorWide_Brick", xf(0.0, 0.0, 0.0, 180.0, 1.0)), part("village/Prop_Brick1", xf(0.7, 0.0, 0.5, ry, 1.0))]
            }
            _ => panic!("невідома перешкода {kind}"),
        };
        let mut o = merged(&parts, tone);
        o.set_position(p);
        self.root.add_child(&o);
    }
    fn border(&mut self) {
        let mut st = SurfaceTool::new_gd();
        st.begin(PrimitiveType::TRIANGLES);
        for i in 0..self.cells.len() as i32 {
            let c = &self.cells[i as usize];
            if !c.inb {
                continue;
            }
            for d in 0..6 {
                let j = side_of(i, d);
                if j >= 0 && self.cells[j as usize].inb {
                    continue;
                }
                let k0 = (d * 2 - 2).rem_euclid(12) as usize;
                for s in 0..2 {
                    let k = (k0 + s) % 12;
                    let q = (k + 1) % 12;
                    let (a, z) = (&c.ring[2], &c.ring[3]);
                    for v in [a[k], z[k], a[q], a[q], z[k], z[q]] {
                        st.add_vertex(v + v3(0.0, 0.03, 0.0));
                    }
                }
            }
        }
        let mut m = sprite_mat(None, rgb(1.3, 0.85, 0.2), false, BillboardMode::DISABLED);
        m.set_cull_mode(CullMode::DISABLED);
        st.set_material(&m);
        let mut i = mi(&st.commit().unwrap());
        no_shadow(&mut i);
        self.root.add_child(&i);
    }
    pub fn c(&self, i: i32) -> &Cell {
        &self.cells[i as usize]
    }
    /// Сусіди, між якими можна ступити: уступ вищий за 1.05 м непрохідний.
    pub fn near(&self, i: i32) -> impl Iterator<Item = i32> {
        let y0 = self.c(i).pos.y;
        nbrs(i).filter(move |j| (self.c(*j).pos.y - y0).abs() <= 1.05)
    }
    pub fn at(&self, i: i32) -> Option<usize> {
        self.stacks.iter().position(|s| s.n > 0 && s.cell == i)
    }
    /// Сусідні загони вказаної сторони.
    pub fn around(&self, cell: i32, side: i32) -> Vec<usize> {
        self.near(cell).filter_map(|i| self.at(i)).filter(|q| self.stacks[*q].side == side).collect()
    }
    /// Ціна шляху до кожного гекса та попередній гекс; `through` не зважає на загони.
    fn flood(&self, from: i32, lim: i32, through: bool) -> (Vec<i32>, Vec<i32>) {
        self.flood_as(from, lim, through, false)
    }
    /// `fly` — над перешкодами й загонами; стати можна лише на вільний гекс.
    fn flood_as(&self, from: i32, lim: i32, through: bool, fly: bool) -> (Vec<i32>, Vec<i32>) {
        let n = self.cells.len();
        let (mut cost, mut prev) = (vec![-1; n], vec![-1; n]);
        cost[from as usize] = 0;
        // з рівних доріг беремо ту, де менше ворогів устигне вдарити в спину
        let mover = if fly || through { None } else { self.at(from) };
        let mut risk = vec![0; n];
        let mut q = VecDeque::from([from]);
        while let Some(a) = q.pop_front() {
            let d = cost[a as usize];
            if d >= lim {
                continue;
            }
            let l: Vec<i32> = if fly { nbrs(a).filter(|j| self.c(*j).inb).collect() } else { self.near(a).collect() };
            for x in l {
                if cost[x as usize] == d + 1
                    && let Some(m) = mover
                {
                    let r = risk[a as usize] + self.stab(m, a, x).len();
                    if r < risk[x as usize] {
                        risk[x as usize] = r;
                        prev[x as usize] = a;
                    }
                }
                if cost[x as usize] >= 0 || (!fly && (!self.c(x).ok || (!through && self.at(x).is_some()))) {
                    continue;
                }
                cost[x as usize] = d + 1;
                prev[x as usize] = a;
                if let Some(m) = mover {
                    risk[x as usize] = risk[a as usize] + self.stab(m, a, x).len();
                }
                q.push_back(x);
            }
        }
        if fly {
            for i in 0..n as i32 {
                if i != from && (!self.c(i).ok || (!through && self.at(i).is_some())) {
                    cost[i as usize] = -1;
                }
            }
        }
        (cost, prev)
    }

    // ---------- загони ----------
    fn place(&mut self, list: &[Squad], side: i32) {
        let n = list.len() as f32;
        let mut used: Vec<i32> = vec![];
        for (k, sq) in list.iter().enumerate() {
            let (id, cnt) = (&sq.0, &sq.1);
            let u = if side == 1 && !self.def.drill { db::foe(sq.0, g().diff) } else { sq.unit() };
            let u: &'static Unit = if side == 1 && u.boss && PREP.get() {
                // підготовка до полювання: звір уже ослаблений
                let mut q = u.clone();
                q.hp = q.hp * 3 / 4;
                q.dmg = q.dmg.map(|d| d * 4 / 5);
                Box::leak(Box::new(q))
            } else {
                u
            };
            let u: &'static Unit = if side == 0 && *id != "hero" { Box::leak(Box::new(g::troop(u))) } else { u };
            let kf = k as f32;
            // загони рівно вздовж краю, героїня посередині позаду них
            let k0 = if side == 0 { kf - 1.0 } else { kf };
            let n0 = if side == 0 { n - 1.0 } else { n };
            let col = if side == 0 && k == 0 { 3 } else { ((k0 + 0.5) * COLS as f32 / n0 - 0.5).round() as i32 };
            let shooter = u.shots > 0;
            let last = self.off + self.len - 1;
            let row = match (side, shooter) {
                (0, true) => last,
                (0, false) => if k == 0 { last } else { last - 1 },
                (_, true) => self.off,
                _ => self.off + 1,
            };
            let cell = (0..self.cells.len() as i32)
                .filter(|i| self.c(*i).ok && !used.contains(i))
                .min_by(|a, b| {
                    let d = |i: i32| (i % COLS - col).abs() as f32 + (i / COLS - row).abs() as f32 * 1.5;
                    d(*a).total_cmp(&d(*b))
                })
                .expect("на полі немає місця");
            used.push(cell);
            let mut node = node3();
            self.root.add_child(&node);
            node.set_position(self.c(cell).pos);
            let face = self.yaw + if side == 0 { PI } else { 0.0 };
            node.set_rotation(v3(0.0, face, 0.0));
            node.set_scale(Vector3::ONE * grow(u));
            let mut s = stack(*id, u, side, *cnt, if side == 0 { k as i32 - 1 } else { k as i32 }, cell, node, face);
            s.rank = sq.rank();
            s.way = db::branch(sq.3);
            if *id == "hero" {
                s.act = Some(g::hero().act);
            }
            fill_figs(&mut s);
            art::spot(&mut s.node, if s.u.big > 0 || s.u.boss { 1.0 } else { 0.55 });
            for f in &s.figs {
                art::shuffle(f, rnd() * 1.5);
            }
            if id == "hero" {
                self.hs = self.stacks.len();
            }
            self.stacks.push(s);
        }
        self.settle_ground();
    }
    /// Супутник героїні за останнім рядом.
    fn pal(&mut self) {
        let Some(id) = g().mate else { return };
        let c = self.c(self.stacks[self.hs].cell).pos;
        let b = Basis::from_axis_angle(Vector3::UP, self.yaw);
        let p = c + b * v3(2.4, 0.0, 2.6);
        let mut n = art::figure(&format!("m_{id}"), 0);
        self.root.add_child(&n);
        n.set_position(v3(p.x, y(p.x, p.z), p.z));
        n.set_rotation(v3(0.0, self.yaw + PI, 0.0));
        art::play(&n, "Idle", 0.0, 1.0);
        self.mate = Some(n);
    }
    /// Помічник героїні: сидить або кружляє по другий бік від супутника.
    fn pup(&mut self) {
        let Some(id) = g().pet else { return };
        let c = self.c(self.stacks[self.hs].cell).pos;
        let q = c + Basis::from_axis_angle(Vector3::UP, self.yaw) * v3(-2.2, 0.0, 2.5);
        let q = v3(q.x, y(q.x, q.z) + pet::def(&id).lift, q.z);
        let mut n = pet::figure(&id);
        self.root.add_child(&n);
        n.set_position(q);
        n.set_rotation(v3(0.0, self.yaw + PI, 0.0));
        art::play(&n, &db::unit(&pet::unit_id(&id)).idle, 0.0, 1.0);
        self.pup = Some((n, q));
    }
    /// Помічник робить свою справу, а з ціллю ще й летить до неї. Повертає мить удару.
    fn pup_act(&mut self, to: Option<usize>) -> f32 {
        let (Some((n, home)), Some(id)) = (self.pup.clone(), g().pet) else { return 0.0 };
        let u = db::unit(&pet::unit_id(&id));
        let fast = self.fast > 5.0;
        let Some(z) = to.map(|t| self.stacks[t].pos()).filter(|_| !fast) else {
            art::play(&n, &u.hit, 0.1, 1.0);
            let now = GEN.get();
            rt::spawn(async move {
                rt::sleep(1.1).await;
                if GEN.get() == now && n.is_instance_valid() {
                    art::play(&n, &u.idle, 0.3, 1.0);
                }
            });
            return 0.0;
        };
        let d = z - home;
        let at = z - v3(d.x, 0.0, d.z).normalized_or_zero() * 1.0 + v3(0.0, if pet::def(&id).lift > 0.0 || id == "chick" { 0.9 } else { 0.0 }, 0.0);
        let t = 0.25 + d.length() * 0.035;
        let (mut m, k) = (n.clone(), self.fast);
        let face = m.get_rotation();
        m.set_rotation(v3(0.0, d.x.atan2(d.z), 0.0));
        art::play(&m, &u.walk, 0.1, 1.3);
        slide(&m, "position", at, t / k as f64 as f32);
        let now = GEN.get();
        rt::spawn(async move {
            let ok = |n: &Gd<Node3D>| GEN.get() == now && n.is_instance_valid();
            wait(t).await;
            if ok(&n) {
                art::play(&n, &u.hit, 0.05, 1.2);
            }
            wait(0.6).await;
            if ok(&n) {
                n.clone().set_rotation(v3(0.0, (-d.x).atan2(-d.z), 0.0));
                art::play(&n, &u.walk, 0.1, 1.3);
                slide(&n, "position", home, t / k);
            }
            wait(t).await;
            if ok(&n) {
                n.clone().set_rotation(face);
                art::play(&n, &u.idle, 0.2, 1.0);
            }
        });
        t + 0.15
    }
    /// Супутник робить свою справу; повертає місце, звідки летить удар.
    fn pal_act(&mut self) -> Vector3 {
        let Some(n) = self.mate.clone() else { return self.stacks[self.hs].pos() };
        art::play(&n, "Spell_Simple_Shoot", 0.1, 1.1);
        let now = GEN.get();
        rt::spawn(async move {
            rt::sleep(1.3).await;
            if GEN.get() == now && n.is_instance_valid() {
                art::play(&n, "Idle", 0.3, 1.0);
            }
        });
        self.mate.as_ref().unwrap().get_position()
    }
    fn settle_ground(&mut self) {
        for s in self.stacks.iter_mut().filter(|s| s.n > 0) {
            let t = s.node.get_transform();
            for f in &mut s.figs {
                let mut p = f.get_position();
                let q = t * v3(p.x, 0.0, p.z);
                p.y = (y(q.x, q.z) - t.origin.y) / grow(s.u);
                f.set_position(p);
            }
        }
    }
    pub fn anim(&self, s: usize, n: &str, sp: f32) {
        // удари йдуть у лад зі швидкістю бою, спокій у кожного трохи свій
        let k = if n.contains("Idle") || n == "Guard" { rr(0.93, 1.07) } else { self.fast.min(5.0) };
        for f in &self.stacks[s].figs {
            art::play(f, n, 0.15 / k, sp * k);
        }
    }
    fn idle(&self, s: usize) {
        let q = &self.stacks[s];
        if q.n > 0 {
            self.anim(s, if q.guard && q.figs.first().is_some_and(|f| art::armed(f).is_some()) { "Guard" } else { &q.u.idle }, 1.0);
        }
    }
    fn turn_to(&mut self, s: usize, p: Vector3) {
        let d = p - self.stacks[s].pos();
        if flat(d).length() >= 0.05 {
            self.stacks[s].face = d.x.atan2(d.z);
        }
    }
    pub fn alive(&self, side: i32) -> Vec<usize> {
        (0..self.stacks.len()).filter(|i| self.stacks[*i].n > 0 && self.stacks[*i].side == side).collect()
    }
    fn check_end(&mut self) {
        if self.alive(0).is_empty() || self.alive(1).is_empty() {
            self.over = true;
        }
    }
    pub fn me(&self) -> usize {
        self.cur.unwrap_or(0)
    }

    // ---------- вибір дії ----------
    fn find_reach(&mut self) {
        let s = &self.stacks[self.me()];
        (self.reach, self.prev) = self.flood_as(s.cell, s.ap, false, s.u.is("fly"));
    }
    fn threatened(&self, s: usize) -> bool {
        !self.around(self.stacks[s].cell, 1 - self.stacks[s].side).is_empty()
    }
    /// Хто вдарить навздогін, якщо загін `s` ступить з `a` на `z`: сусід, від якого відходять.
    fn stab(&self, s: usize, a: i32, z: i32) -> Vec<usize> {
        let m = &self.stacks[s];
        if m.slip || m.u.is("fly") || self.sly(s) {
            return vec![];
        }
        let next: Vec<i32> = self.near(z).collect();
        self.around(a, 1 - m.side).into_iter().filter(|q| !next.contains(&self.stacks[*q].cell) && self.can_stab(*q)).collect()
    }
    fn can_stab(&self, q: usize) -> bool {
        let e = &self.stacks[q];
        e.n > 0 && !e.snap && !e.frozen && !e.slow && e.u.shots == 0
    }
    /// Хто вдарить у спину на всьому шляху; кожен лише раз.
    pub fn stabs(&self, s: usize, p: &[i32]) -> Vec<usize> {
        let mut l = vec![];
        for w in p.windows(2) {
            for q in self.stab(s, w[0], w[1]) {
                if !l.contains(&q) {
                    l.push(q);
                }
            }
        }
        l
    }
    /// Шлях, який зараз показує курсор.
    pub fn route(&self) -> Vec<i32> {
        let to = match self.intent() {
            Intent::Move => self.cursor,
            Intent::Melee => self.from_cell,
            _ => -1,
        };
        if to < 0 { vec![] } else { path_to(to, &self.prev) }
    }
    fn range_of(&self, s: usize) -> i32 {
        let q = &self.stacks[s];
        if q.u.range > 0 { q.u.range } else { 9 } 
    }
    /// Чи вільний гекс для прикликаних, стіни або переходу.
    pub fn vacant(&self, c: i32) -> bool {
        c >= 0 && self.c(c).ok && self.at(c).is_none()
    }
    pub fn can_shoot(&self, s: usize) -> bool {
        self.stacks[s].shots > 0 && !self.threatened(s)
    }
    /// Наскільки перешкода на лінії пострілу береже ціль: дрібна 5%, середня 15%, велика 25%.
    pub fn shade(&self, a: i32, z: i32) -> i32 {
        let (p, q) = (self.c(a).pos, self.c(z).pos);
        let flat = v2(q.x - p.x, q.z - p.z);
        let len = flat.length_squared().max(0.01);
        (0..self.cells.len() as i32)
            .filter(|i| *i != a && *i != z && self.c(*i).tall > 0.0 && !self.c(*i).ok)
            .filter(|i| {
                let o = self.c(*i).pos - p;
                let k = (o.x * flat.x + o.z * flat.y) / len;
                (0.0..=1.0).contains(&k) && (v2(o.x, o.z) - flat * k).length() < 1.0
            })
            .map(|i| match self.c(i).tall {
                t if t > 2.35 => 25,
                t if t >= 0.9 => 15,
                _ => 5,
            })
            .max()
            .unwrap_or(0)
    }
    /// Для перевірок: де на екрані клітинка, де кнопка, і повний хід загону.
    pub fn screen(&self, c: i32) -> Vector2 {
        self.cam.unproject_position(self.c(c).pos)
    }
    pub fn hint_at(&self, k: &str) -> Vector2 {
        self.hud.keys.iter().find(|q| q.0 == k).map_or(Vector2::ZERO, |q| q.1.get_global_rect().center())
    }
    pub fn refill(&mut self) {
        let m = self.me();
        self.stacks[m].ap = self.stacks[m].u.spd;
        self.find_reach();
        self.aim();
    }
    /// Для перевірки: скільки клітинок посередині поля перекривають дорогу наодинці.
    pub fn chokes(&self) -> usize {
        let top = |i: i32| i / COLS <= self.off;
        let start = (0..self.cells.len() as i32).rev().find(|i| self.c(*i).ok).unwrap_or(0);
        (0..self.cells.len() as i32)
            .filter(|x| self.c(*x).ok && (self.off + 2..self.off + self.len - 2).contains(&(x / COLS)))
            .filter(|x| {
                let mut seen = vec![false; self.cells.len()];
                let mut q = vec![start];
                seen[start as usize] = true;
                while let Some(a) = q.pop() {
                    for j in self.near(a) {
                        if j != *x && self.c(j).ok && !std::mem::replace(&mut seen[j as usize], true) {
                            q.push(j);
                        }
                    }
                }
                !(0..self.cells.len() as i32).any(|i| top(i) && seen[i as usize])
            })
            .count()
    }
    /// Гекси, з яких можна дістати ціль, від найближчого.
    fn melee_from(&self, t: usize) -> Vec<i32> {
        let mut l: Vec<i32> = self.near(self.stacks[t].cell).filter(|i| self.reach[*i as usize] >= 0).collect();
        l.sort_by_key(|i| self.reach[*i as usize]);
        l
    }
    pub fn target(&self) -> Option<usize> {
        if self.cursor >= 0 { self.at(self.cursor) } else { None }
    }
    /// Що станеться, якщо підтвердити вибір.
    pub fn intent(&self) -> Intent {
        if !self.player_turn || self.busy || self.cursor < 0 {
            return Intent::None;
        }
        let (cur, t) = (self.me(), self.target());
        match (self.mode, t) {
            (Mode::Abil, Some(t)) if self.abil_ok(cur, t) => Intent::Abil,
            (Mode::Pet(id), Some(t)) if self.act_ok(&db::db().m.acts[&id], self.hs, t) => Intent::Abil,
            (Mode::Spell(s), t) if db::spell(&s).target == Kind::Cell => {
                if t.is_none() && self.vacant(self.cursor) { Intent::Cast } else { Intent::None }
            }
            (Mode::Hop(q), _) => {
                if self.vacant(self.cursor) && dist(self.stacks[q].cell, self.cursor) <= spell_power("hop") { Intent::Cast } else { Intent::None }
            }
            (Mode::Spell(s), Some(t)) if (db::spell(&s).target == Kind::Enemy) == (self.stacks[t].side == 1) => Intent::Cast,
            (Mode::Plain, Some(t)) if self.stacks[t].side == 1 => {
                if self.can_shoot(cur) {
                    Intent::Shoot
                } else if !self.melee_from(t).is_empty() {
                    Intent::Melee
                } else {
                    Intent::None
                }
            }
            (Mode::Plain, None) if self.reach[self.cursor as usize] >= 0 => Intent::Move,
            _ => Intent::None,
        }
    }
    pub fn aim(&mut self) {
        self.from_cell = -1;
        if self.intent() == Intent::Melee {
            let l = self.melee_from(self.target().unwrap());
            self.from_cell = match self.mouse {
                Some(m) => *l.iter().min_by(|a, b| self.c(**a).pos.distance_to(m).total_cmp(&self.c(**b).pos.distance_to(m))).unwrap(),
                _ => l[self.side_i % l.len()],
            };
        }
        self.draw();
        self.hover();
    }
    pub fn abil_ready(&self, s: usize) -> bool {
        let x = &self.stacks[s];
        x.abil().is_some_and(|a| a.kind != Kind::Passive && x.cd == 0 && x.hush == 0 && (!a.ranged || self.can_shoot(s)))
    }
    pub fn abil_ok(&self, s: usize, t: usize) -> bool {
        self.stacks[s].abil().is_some_and(|a| self.act_ok(a, s, t))
    }
    pub fn act_ok(&self, a: &Abil, s: usize, t: usize) -> bool {
        let (x, q) = (&self.stacks[s], &self.stacks[t]);
        if a.id == "madness" && (q.u.boss || q.total() > x.total() * 3) {
            return false;
        }
        if a.kind == Kind::Enemy {
            return q.side != x.side && dist(x.cell, q.cell) <= a.reach.unwrap_or(99);
        }
        if q.side != x.side || dist(x.cell, q.cell) > a.reach.unwrap_or(99) {
            return false;
        }
        a.id != "mend" || q.total() < q.full() || q.poison.1 > 0 || q.curse.0 > 0 || q.slow
    }

    // ---------- шкода ----------
    /// Чи є на полі пагорби.
    pub fn hilly(&self) -> bool {
        let h = |f: fn(f32, f32) -> f32, z: f32| self.cells.iter().filter(|c| c.inb && c.ok).map(|c| c.pos.y).fold(z, f);
        h(f32::max, -1e9) - h(f32::min, 1e9) > 0.9
    }
    fn high(&self, a: usize, d: usize) -> bool {
        self.c(self.stacks[a].cell).pos.y - self.c(self.stacks[d].cell).pos.y > 0.9
    }
    fn cover(&self, a: usize, d: usize) -> i32 {
        let c = self.shade(self.stacks[a].cell, self.stacks[d].cell);
        // «Лісові очі» знаходять щілину в будь-якій перешкоді
        if self.stacks[a].side == 0 { c * (100 - g::sk("uh_eyes")).max(0) / 100 } else { c }
    }
    fn damage(&self, ai: usize, di: usize, ranged: bool, back: bool) -> [i32; 2] {
        let (a, d) = (&self.stacks[ai], &self.stacks[di]);
        let at = a.u.atk + if a.side == 0 { g::stat("atk") } else { 0 };
        let mut df = (d.u.def + if d.side == 0 { g::stat("def") } else { 0 }) as f32;
        if d.guard {
            df = df * 1.3 + 2.0;
        }
        if a.u.magic && ranged {
            df = 0.0;
        }
        if a.u.is("pierce") {
            df *= 0.5;
        }
        let mut m = (1.0 + 0.05 * (at as f32 - df)).clamp(0.3, 3.0);
        let mut k = |on: bool, x: f32| {
            if on {
                m *= x;
            }
        };
        k(a.id == "militia" && a.n * 2 >= a.n0, 1.2);
        k(a.u.boss && a.total() * 2 < a.u.hp, 1.3);
        if ranged {
            k(d.u.is("shield") && !a.u.magic, 0.65);
            k(dist(a.cell, d.cell) > self.range_of(ai) && !a.u.is("far"), 0.5);
            k(a.u.is("steady") && a.ap >= a.u.spd, 1.25);
            k(a.u.is("focus") && a.aimed.0 == di, 1.0 + 0.12 * a.aimed.1.min(4) as f32);
            k(self.high(ai, di), 1.2);
            k(d.u.ghost, 0.75);
            k(d.u.is("solid") && !a.u.magic, 0.65);
            k(true, 1.0 - self.cover(ai, di) as f32 / 100.0);
        } else {
            k(a.u.shots > 0 && !a.u.is("both"), 0.5);
        }
        k(a.rage > 0, 1.0 + a.rage as f32 / 100.0);
        k(a.weak > 0, 1.0 - a.weak as f32 / 100.0);
        k(a.fury.0 > 0, 1.0 + a.fury.0 as f32 / 100.0);
        k(a.u.is("hunter") && d.u.beast, 1.3);
        k(a.u.is("first") && !a.begun, 1.4);
        k(a.u.is("brave") && a.total() * 2 < a.full(), 1.3);
        k(self.near(a.cell).filter_map(|i| self.at(i)).any(|q| q != ai && self.stacks[q].side == a.side && self.stacks[q].u.is("banner")), 1.12);
        if a.side == 0 {
            if ranged {
                k(true, 1.0 + g::hero().shot as f32 / 100.0);
                k(self.beside(d.cell, 0, ai), 1.0 + g::skp("s_cross"));
            } else if !back {
                k(true, 1.0 + g::skp("s_run") * self.run_up(ai) as f32);
            }
            k(back, 1.0 + g::skp("s_back"));
            k(a.u.beast, 1.0 + g::skp("s_beast") + 0.05 * g::keep("stable") as f32);
            k(d.n < d.n0, 1.0 + g::skp("s_merc"));
            if ai == self.hs {
                let own = self.alive(0).len() as i32 - 1;
                k(true, 1.0 + g::skp("yh_heart") * own.max(0) as f32);
                k(true, 1.0 + g::skp("rh_rage") * ((a.full() - a.total()) * 10 / a.full().max(1)) as f32);
            }
        } else {
            k(true, 1.0 - g::skp("s_wall"));
            k(self.beside(d.cell, 0, di), 1.0 - g::skp("s_close"));
            k(self.round == 1, 1.0 - g::skp("d_line"));
        }
        k(a.side == 0 && crate::deeds::studied(&d.id), 1.05);
        k(true, self.worn(di));
        a.u.dmg.map(|x| ((a.n * x) as f32 * m) as i32).map(|x| x.max(1))
    }
    /// Чи стоїть поруч із гексом загін сторони `side`, крім самого `not`.
    fn beside(&self, c: i32, side: i32, not: usize) -> bool {
        self.near(c).filter_map(|i| self.at(i)).any(|q| q != not && self.stacks[q].side == side && self.stacks[q].n > 0)
    }
    /// Скільки гексів розгону має загін: пройдене цього ходу й шлях, який він зараз задумав.
    fn run_up(&self, a: usize) -> i32 {
        let plan = if self.cur == Some(a) && !self.busy && self.intent() == Intent::Melee && self.from_cell >= 0 && self.from_cell != self.stacks[a].cell { self.reach[self.from_cell as usize] } else { 0 };
        (self.stacks[a].ran + plan).clamp(0, 8)
    }
    /// Множник шкоди від чар на самій цілі: кам'яна шкіра, прокляття, мітка, обладунок героїні.
    fn worn(&self, d: usize) -> f32 {
        let q = &self.stacks[d];
        (1.0 - q.u.res.min(60) as f32 / 100.0) * (1.0 - q.stone as f32 / 100.0) * (1.0 + (q.curse.0 + q.mark) as f32 / 100.0) * 1.0
    }
    /// Удача удару: сильне влучання нападника й блок захисника.
    fn fate(&mut self, a: usize, d: usize, n: i32) -> i32 {
        let mut n = n as f32;
        if rnd() * 100.0 < self.stacks[a].u.crit as f32 {
            // «Сойчине око» посилює саме стрільців Устини
            let eye = if self.stacks[a].side == 0 && self.stacks[a].u.role("ranged") { g::sk("u5") } else { 0 };
            n *= if eye > 0 { eye as f32 / 100.0 } else { 1.5 };
            self.pop(a, "Сильний удар!", rgb(1.0, 0.85, 0.3));
        }
        if self.stacks[d].u.is("dodge") && rnd() < 0.2 {
            n *= 0.5;
            self.pop(d, "Ухилились", rgb(0.75, 0.95, 0.8));
        }
        if rnd() * 100.0 < self.stacks[d].u.block as f32 {
            n *= 0.5;
            self.pop(d, "Блок", rgb(0.7, 0.85, 1.0));
        }
        (n as i32).max(1)
    }
    fn kills(&self, d: usize, x: i32) -> i32 {
        let s = &self.stacks[d];
        let t = s.total() - x;
        if t <= 0 { s.n } else { s.n - (t + s.u.hp - 1) / s.u.hp }
    }
    fn hurt(&mut self, d: usize, x: i32) {
        // «Незламна»: раз за бій смертельний удар лише збиває з ніг
        let again = g::sk("yh_last");
        if d == self.hs && again > 0 && !self.risen && self.stacks[d].n > 0 && x >= self.stacks[d].total() {
            self.risen = true;
            let s = &mut self.stacks[d];
            s.top = (s.u.hp * again / 100).max(1);
            s.n = 1;
            s.flash = 1.0;
            let p = s.pos();
            self.pop(d, "Незламна!", rgb(1.0, 0.8, 0.35));
            self.burst(p + v3(0.0, 1.0, 0.0), rgb(1.0, 0.7, 0.2), 50, 0.16, 4.0, 1.0);
            snd::play("horn", 0.7);
            return;
        }
        let k = self.kills(d, x);
        let fast = self.fast > 5.0;
        let s = &mut self.stacks[d];
        let t = s.total() - x;
        s.n -= k;
        s.top = if s.n <= 0 { 0 } else { t - (s.n - 1) * s.u.hp };
        s.flash = 1.0;
        let p = s.pos();
        // полеглі падають і зникають під землею
        while s.figs.len() > figs_for(s.u, s.n) {
            let mut f = s.figs.pop().unwrap();
            if fast {
                f.queue_free();
                continue;
            }
            f.reparent(&self.root);
            crate::moves::die(&f, self.fast);
            rt::spawn(async move {
                rt::sleep(2.6).await;
                if f.is_instance_valid() {
                    let y = f.get_position().y - 0.8;
                    slide(&f, "position:y", y, 1.4);
                }
                rt::sleep(1.4).await;
                kill(Some(f));
            });
        }
        let part = x as f32 / (t + x).max(1) as f32;
        for f in &s.figs {
            crate::moves::hurt(f, s.u.react.map_or("Idle_HitReact1", |r| r.s()), part, self.fast);
        }
        let (side, dead) = (s.side, s.n <= 0);
        if side == 1 && k > 0 && !self.def.drill {
            crate::deeds::slay(self.stacks[d].id, k, dead);
        }
        self.pop(d, &if k > 0 { format!("-{x}   полягло {k}") } else { format!("-{x}") }, rgb(1.0, 0.55, 0.4));
        snd::play("hurt", 0.7);
        if k > 0 {
            snd::play("fall", 0.6);
        }
        self.burst(p + v3(0.0, 1.0, 0.0), if side == 1 { rgb(1.0, 0.45, 0.15) } else { rgb(0.7, 0.1, 0.08) }, 14, 0.09, 2.4, 0.7);
        if d == self.hs && dead {
            self.mode = Mode::Plain;
            self.pop(d, &g::call("Ярину поранено!"), rgb(1.0, 0.8, 0.4));
            toast(g::call("Ярину поранено. Військо б'ється далі, але заклять до кінця бою не буде"));
        }
        self.refresh();
        let now = GEN.get();
        rt::spawn(async move {
            wait(0.65).await;
            if GEN.get() == now {
                b().idle(d);
            }
        });
    }
    /// Отрута, приголомшення й викрадене здоров'я після удару.
    fn after_hit(&mut self, a: usize, d: usize, n: i32, far: bool) {
        let u = self.stacks[a].u;
        let up = self.stacks[d].n > 0;
        let s = &mut self.stacks[a];
        s.begun = true;
        s.aimed = if s.aimed.0 == d { (d, s.aimed.1 + 1) } else { (d, 1) };
        if up && u.is("beacon") {
            self.stacks[d].mark = self.stacks[d].mark.max(10);
        }
        if up && u.is("stun") && !self.stacks[d].u.boss && rnd() < 0.2 {
            self.stacks[d].slow = true;
            self.pop(d, "Приголомшено", rgb(1.0, 0.9, 0.5));
        }
        if up && u.is("hush") && self.stacks[d].cd > 0 {
            self.stacks[d].cd += 1;
        }
        // відлуння й іскри дістають лише сусідів і далі не стрибають
        let (cell, foe) = (self.stacks[d].cell, self.stacks[d].side);
        if u.is("echo") {
            for q in self.around(cell, foe).into_iter().filter(|q| *q != d) {
                self.hurt(q, (n / 4).max(1));
            }
        }
        if u.is("chain") {
            let l: Vec<usize> = (0..self.stacks.len()).filter(|q| *q != d && self.stacks[*q].side == foe && self.stacks[*q].n > 0 && dist(self.stacks[*q].cell, cell) <= 3).collect();
            if !l.is_empty() {
                let q = l[(rnd() * l.len() as f32) as usize % l.len()];
                if self.fast <= 5.0 {
                    let (p, z) = (self.stacks[d].pos() + v3(0.0, 1.1, 0.0), self.stacks[q].pos() + v3(0.0, 1.1, 0.0));
                    self.missile(p, z, 0.25, Shot::Magic(if u.stone_shot { rgb(1.0, 0.8, 0.2) } else { rgb(0.5, 0.75, 1.0) }, 0.07));
                }
                self.hurt(q, (n / 4).max(1));
            }
        }
        if !far && self.stacks[d].u.is("thorns") && self.stacks[a].n > 0 {
            self.hurt(a, (n / 5).max(1));
        }
        if a == self.hs {
            let v = g::sk("uh_venom");
            if up && v > 0 && !self.stacks[d].u.is("solid") {
                let e = &mut self.stacks[d];
                e.poison = (e.poison.0.max(v), e.poison.1.max(2));
            }
            let m = g::sk("zh_spark");
            if m > 0 {
                self.mana = (self.mana + m).min(g::stat("mana_max").max(self.mana));
                self.pop(a, &format!("Мана +{m}"), rgb(0.5, 0.75, 1.0));
            }
        }
        if up && u.is("poison") && !self.stacks[d].u.is("solid") {
            let p = (self.stacks[a].n * (u.dmg[0] + u.dmg[1]) / 2) * 3 / 10;
            let e = &mut self.stacks[d];
            e.poison = (e.poison.0.max(p.max(1)), if e.u.is("calm") { 1 } else { 2 });
        }
        if up && u.is("daze") {
            self.stacks[d].slow = true;
        }
        if u.drain > 0 && self.stacks[a].n > 0 && self.stacks[a].total() < self.stacks[a].full() {
            self.restore(a, (n * u.drain / 100).max(1));
        }
        if u.is("leech") && self.stacks[a].n > 0 && self.stacks[a].total() < self.stacks[a].full() {
            self.restore(a, (n / 3).max(1));
        }
    }
    /// Лікарі й ченці самі допомагають випадковому пораненому загонові.
    fn tend(&mut self, s: usize) {
        let (n, side) = (self.stacks[s].n * self.stacks[s].u.tend, self.stacks[s].side);
        let l: Vec<usize> = (0..self.stacks.len()).filter(|q| self.stacks[*q].side == side && self.stacks[*q].n > 0 && self.stacks[*q].total() < self.stacks[*q].full()).collect();
        if n <= 0 || l.is_empty() {
            return;
        }
        let q = l[(rnd() * l.len() as f32) as usize % l.len()];
        let n = (n as f32 * if side == 0 { 1.0 + g::skp("d_heal") + self.stacks[s].u.heal as f32 / 100.0 } else { 1.0 }) as i32;
        if self.fast <= 5.0 && q != s {
            let (p, z) = (self.stacks[s].pos() + v3(0.0, 1.5, 0.0), self.stacks[q].pos() + v3(0.0, 1.1, 0.0));
            self.missile(p, z, 0.4, Shot::Magic(rgb(0.55, 1.0, 0.45), 0.09));
        }
        self.restore(q, n);
    }
    /// Прикликаний загін: діє до кінця бою.
    fn summon(&mut self, id: Id, n: i32, cell: i32) {
        let n = n.min(db::MAX_STACK);
        let mut node = node3();
        self.root.add_child(&node);
        node.set_position(self.c(cell).pos);
        let face = self.yaw + PI;
        node.set_rotation(v3(0.0, face, 0.0));
        node.set_scale(Vector3::ONE * grow(db::unit(&id)));
        let mut s = stack(id, db::unit(&id), 0, n, -1, cell, node, face);
        s.guest = true;
        fill_figs(&mut s);
        art::spot(&mut s.node, 0.55);
        self.stacks.push(s);
        let i = self.stacks.len() - 1;
        self.queue.push_back(i);
        self.settle_ground();
    }
    fn restore(&mut self, t: usize, p: i32) {
        let s = &mut self.stacks[t];
        let nt = s.full().min(s.total() + p);
        let (gain, was) = (nt - s.total(), s.n);
        s.n = (nt + s.u.hp - 1) / s.u.hp;
        s.top = nt - (s.n - 1) * s.u.hp;
        fill_figs(s);
        let back = s.n - was;
        self.pop(t, &if back > 0 { format!("+{gain}   повернулося {back}") } else { format!("+{gain}") }, rgb(0.7, 1.0, 0.55));
    }
    fn heal_power(&self, s: usize) -> i32 {
        let x = &self.stacks[s];
        ((x.n * x.abil().map_or(10, |a| a.n)) as f32 * if x.side == 0 { 1.0 + g::skp("d_heal") + x.u.heal as f32 / 100.0 } else { 1.0 }) as i32
    }
    /// Чи б'є загін так, що ціль не відповідає.
    fn sly(&self, s: usize) -> bool {
        self.stacks[s].u.is("swift") || (s == self.hs && g::sk("h_duel") > 0)
    }
    /// Середня шкода прицільних дій героїні.
    fn act_hit(&self, id: &str) -> Option<i32> {
        let u = self.stacks[self.hs].u;
        let mid = (u.dmg[0] + u.dmg[1]) as f32 * 0.5 * (1.0 + 0.05 * (u.atk + g::stat("atk")) as f32);
        let k = match id {
            "falcon" => 1.0 + g::skp("u1"),
            "knife" => g::skp("h_knife"),
            "m_taras" | "m_iskra" => return Some(g::mate_power()),
            "pj_ember" | "pw_bite" | "pg_dive" | "pc_claw" => return Some(pet::power(id)),
            _ => return None,
        };
        Some((mid * k) as i32)
    }
    /// Рядки прогнозу для обраної цілі.
    pub fn forecast(&self) -> Vec<String> {
        let it = self.intent();
        let (Some(t), cur) = (self.target(), self.me()) else { return vec![] };
        let q = &self.stacks[t];
        let mut k = 1.0;
        match it {
            Intent::None | Intent::Move => return vec![],
            Intent::Cast => {
                let Mode::Spell(s) = self.mode else { return vec![] };
                let p = spell_power(&s);
                let hit = |k: f32| {
                    let x = (p as f32 * k * self.worn(t)) as i32;
                    format!("Шкода {x}, поляже {}", self.kills(t, x))
                };
                let long = 3 + g::sk("m_time");
                return match s.s() {
                    "fire" => vec![hit(1.0)],
                    "bolt" => vec![hit(1.0), "Ще двом найближчим: половина".into()],
                    "frost" => vec![hit(1.0), if q.u.boss { "Ватажка лише сповільнить".into() } else { "Пропустить наступний хід".into() }],
                    "heal" => vec![format!("+{} здоров'я", p.min(q.full() - q.total()))],
                    "curse" => vec![format!("Отримує +{p}% шкоди, {long} р.")],
                    "fury" => vec![format!("Завдає +{p}% шкоди, {long} р.")],
                    "wind" => vec![format!("Хід +{p}, {long} р.")],
                    "hop" => vec![format!("Перенести до {p} гексів")],
                    _ => vec![format!("Шкода -{p}%, {long} р.")],
                };
            }
            Intent::Abil => {
                let a = if let Mode::Pet(id) = self.mode { &db::db().m.acts[&id] } else { self.stacks[cur].abil().unwrap() };
                if a.kind == Kind::Ally {
                    return vec![if a.id == "mend" { format!("{}: +{} здоров'я", a.name, self.heal_power(cur).min(q.full() - q.total())) } else { a.name.clone() }];
                }
                if let Some(x) = self.act_hit(a.id.s()) {
                    let x = (x as f32 * self.worn(t)) as i32;
                    return vec![format!("{}: {x}, поляже {}", a.name, self.kills(t, x))];
                }
                k = if a.id == "volley" { 0.65 } else if a.id == "daze_near" { 0.8 } else { 0.7 };
            }
            _ => {}
        }
        let rg = it != Intent::Melee && self.stacks[cur].u.shots > 0;
        let [r0, r1] = self.damage(cur, t, rg, false).map(|x| ((x as f32 * k) as i32).max(1));
        let (k0, k1) = (self.kills(t, r0), self.kills(t, r1));
        let mut out = vec![format!("Шкода {r0}-{r1}, поляже {}", if k0 == k1 { k0.to_string() } else { format!("{k0}-{k1}") })];
        let mut add = |on: bool, s: &str| {
            if on {
                out.push(s.into());
            }
        };
        add(rg && self.high(cur, t), "З висоти: шкода +20%");
        let hid = if rg { self.cover(cur, t) } else { 0 };
        add(hid > 0, &format!("Перешкода береже ціль: шкода -{hid}%"));
        add(!rg && q.spears, "Стіна списів: вдарять першими");
        add(it == Intent::Melee && !q.spears && q.retal && !self.sly(cur), "Відповість ударом");
        add(q.u.is("shield") && rg, "Щити: стріли шкодять менше");
        out
    }

    // ---------- закляття ----------
    pub fn hero_turn(&self) -> bool {
        self.cur == Some(self.hs) && self.stacks[self.hs].n > 0
    }
    pub fn casts_left(&self) -> bool {
        self.casts < 1 + g::sk("m_two")
    }
    /// Книга окрема від ходів: читати можна в хід будь-якого свого загону, доки героїня на ногах.
    pub fn can_cast(&self, s: &str) -> bool {
        g::knows(s) && self.stacks[self.hs].n > 0 && self.cur.is_some_and(|c| self.stacks[c].side == 0) && self.casts_left() && self.mana >= spell_cost(s)
    }

    // ---------- видовища ----------
    fn missile(&mut self, a: Vector3, z: Vector3, t: f32, look: Shot) {
        let mut n = node3();
        self.root.add_child(&n);
        n.set_position(a);
        let magic = matches!(look, Shot::Magic(..));
        match look {
            Shot::Magic(c, r) => {
                n.add_child(&mi(&ball(r, &mat(c, 0.3, 0.0, 5.0))));
                n.add_child(&lamp(c, 1.5, 4.0, Vector3::ZERO));
            }
            Shot::Pebble(ash) => {
                let m = if ash { mat(rgb(1.0, 0.4, 0.1), 0.5, 0.0, 2.5) } else { paint(rgb(0.5, 0.48, 0.45)) };
                n.add_child(&mi(&ball(0.07, &m)));
            }
            Shot::Arrow(ash) => {
                let m = if ash { mat(rgb(1.0, 0.4, 0.1), 0.5, 0.0, 2.5) } else { paint(rgb(0.5, 0.36, 0.2)) };
                let mut h = node3();
                h.set_rotation(v3(PI / 2.0, 0.0, 0.0));
                cyl(&mut h, 0.02, 0.012, 0.85, 0.0, &m);
                n.add_child(&h);
            }
        }
        let arc = 0.8 + a.distance_to(z) * if magic { 0.09 } else { 0.17 };
        let t = (t / self.fast) as f64;
        rt::spawn(async move {
            let from = rt::now();
            let mut was = a;
            loop {
                rt::next_frame().await;
                let k = ((rt::now() - from) / t) as f32;
                if k >= 1.0 || !n.is_instance_valid() {
                    break;
                }
                let p = a.lerp(z, k) + v3(0.0, arc * 4.0 * k * (1.0 - k), 0.0);
                let d = p - was;
                let basis = if d.length() > 0.01 && d.normalized().y.abs() < 0.99 { Basis::looking_at(d) } else { n.get_basis() };
                n.set_transform(xform(basis, p));
                was = p;
            }
            kill(Some(n));
        });
    }
    /// Блискавка: ламана з яскравих відрізків, що гасне за мить.
    fn arc(&mut self, a: Vector3, z: Vector3, c: Color) {
        if self.fast > 5.0 {
            return;
        }
        let mut n = node3();
        self.root.add_child(&n);
        let k = 9;
        let mut was = a;
        for i in 1..=k {
            let mut p = a.lerp(z, i as f32 / k as f32);
            if i < k {
                p += v3(rr(-0.5, 0.5), rr(-0.25, 0.25), rr(-0.5, 0.5));
            }
            let d = p - was;
            for (w, col, al) in [(0.05, Color::WHITE, 1.0), (0.18, c, 0.45)] {
                let m = sprite_mat(None, times(col, 2.0).with_alpha(al), true, BillboardMode::DISABLED);
                let mut q = mi(&boxed(v3(w, w, d.length()), &m));
                no_shadow(&mut q);
                let up = if d.normalized().y.abs() > 0.98 { Vector3::RIGHT } else { Vector3::UP };
                q.set_transform(xform(Basis::looking_at_ex(d).up(up).done(), (p + was) * 0.5));
                n.add_child(&q);
            }
            was = p;
        }
        rt::spawn(async move {
            rt::sleep(0.22).await;
            kill(Some(n));
        });
    }
    fn burst(&mut self, p: Vector3, c: Color, n: i32, size: f32, up: f32, life: f32) {
        if self.fast > 5.0 {
            return;
        }
        use cpu_particles_3d::Parameter as P;
        let mut x = CpuParticles3D::new_alloc();
        x.set_one_shot(true);
        x.set_explosiveness_ratio(0.95);
        x.set_amount(n);
        x.set_lifetime(life as f64);
        x.set_direction(Vector3::UP);
        x.set_spread(70.0);
        x.set_param_min(P::INITIAL_LINEAR_VELOCITY, up * 0.4);
        x.set_param_max(P::INITIAL_LINEAR_VELOCITY, up);
        x.set_gravity(v3(0.0, -5.0, 0.0));
        x.set_param_min(P::SCALE, 0.5);
        x.set_param_max(P::SCALE, 1.2);
        let mut q = QuadMesh::new_gd();
        q.set_size(v2(size, size) * 2.0);
        q.set_material(&sprite_mat(Some(&art::blob()), times(c, 1.6).with_alpha(1.0), c.r > 0.75 || c.b > 0.75, BillboardMode::PARTICLES));
        x.set_mesh(&q);
        x.set_position(p);
        self.root.add_child(&x);
        x.set_emitting(true);
        rt::spawn(async move {
            rt::sleep(life as f64 * 2.0 + 0.2).await;
            kill(Some(x));
        });
    }
    fn blink(&mut self, p: Vector3, c: Color) {
        let l = lamp(c, 6.0, 7.0, p + v3(0.0, 0.8, 0.0));
        self.root.add_child(&l);
        slide(&l, "light_energy", 0.0f32, 0.7);
        rt::spawn(async move {
            rt::sleep(0.8).await;
            kill(Some(l));
        });
    }

    // ---------- малювання гексів ----------
    fn fill(&mut self, i: i32, mut c: Color) {
        if self.land == Land::Snow {
            c = times(c, 0.75).with_alpha((c.a * 1.5).min(1.0));
        }
        let q = &self.cells[i as usize];
        let (r, s, m) = (&q.ring[0], &q.ring[1], q.pos + v3(0.0, 0.07, 0.0));
        for k in 0..12 {
            let j = (k + 1) % 12;
            for v in [m, r[k], r[j], r[k], s[k], r[j], r[j], s[k], s[j]] {
                self.mesh.surface_set_color(c);
                self.mesh.surface_add_vertex(v);
            }
        }
    }
    fn edge(&mut self, i: i32, mut c: Color) {
        if self.land == Land::Snow {
            c = if c.a < 0.12 { rgba(0.1, 0.2, 0.35, 0.3) } else { times(c, 0.7) };
        }
        let (r, s) = (&self.cells[i as usize].ring[1], &self.cells[i as usize].ring[2]);
        for k in 0..12 {
            let j = (k + 1) % 12;
            for v in [r[k], s[k], r[j], r[j], s[k], s[j]] {
                self.mesh.surface_set_color(c);
                self.mesh.surface_add_vertex(v + v3(0.0, 0.012, 0.0));
            }
        }
    }
    fn mark(&mut self, i: i32, c: Color, a: f32) {
        self.fill(i, c.with_alpha(a));
        self.edge(i, c.with_alpha(0.95));
    }
    /// Куди дістане ворог під курсором.
    fn threat(&self, s: usize) -> Vec<i32> {
        let q = &self.stacks[s];
        let f = self.flood_as(q.cell, q.u.spd, false, q.u.is("fly")).0;
        let shoots = q.shots > 0 && !self.threatened(s);
        let range = self.range_of(s);
        (0..self.cells.len() as i32).filter(|i| f[*i as usize] >= 0 || (self.c(*i).ok && (self.near(*i).any(|j| f[j as usize] >= 0) || (shoots && dist(*i, q.cell) <= range)))).collect()
    }
    /// Гекси крижаної стіни: обраний і двоє вільних сусідів упоперек поля.
    fn wall_cells(&self, c: i32) -> Vec<i32> {
        let mut l: Vec<i32> = nbrs(c).filter(|i| self.vacant(*i)).collect();
        l.sort_by_key(|i| (i / COLS - c / COLS).abs());
        l.truncate(2);
        l.insert(0, c);
        l
    }
    pub fn draw(&mut self) {
        self.mesh.clear_surfaces();
        self.mesh.surface_begin(PrimitiveType::TRIANGLES);
        let act = self.player_turn && !self.busy;
        for i in 0..self.cells.len() as i32 {
            if self.c(i).ok {
                // на світлому снігу й піску сітка темна
                self.edge(i, match self.land {
                    Land::Snow => rgba(0.1, 0.2, 0.38, 0.3),
                    Land::Sand => rgba(0.3, 0.16, 0.06, 0.3),
                    _ => rgba(0.95, 0.88, 0.75, 0.2),
                });
            }
        }
        if act
            && self.mode == Mode::Plain
            && let Some(t) = self.target()
            && self.stacks[t].side == 1
        {
            for i in self.threat(t) {
                self.fill(i, rgba(0.8, 0.07, 0.03, 0.26));
            }
        }
        if let Some(c) = self.cur.filter(|c| self.stacks[*c].n > 0) {
            self.mark(self.stacks[c].cell, rgb(0.93, 0.63, 0.11), 0.35);
        }
        if act {
            let cur = self.me();
            match self.mode {
                Mode::Plain => {
                    for i in 0..self.cells.len() as i32 {
                        if self.reach[i as usize] > 0 {
                            self.fill(i, rgba(0.1, 0.62, 0.16, 0.3));
                            self.edge(i, rgba(0.2, 0.8, 0.25, 0.75));
                        }
                    }
                    for d in self.alive(1) {
                        if self.can_shoot(cur) || !self.melee_from(d).is_empty() {
                            self.mark(self.stacks[d].cell, rgb(0.9, 0.09, 0.05), 0.45);
                        }
                    }
                }
                Mode::Abil => {
                    for d in 0..self.stacks.len() {
                        if self.stacks[d].n > 0 && self.abil_ok(cur, d) {
                            self.mark(self.stacks[d].cell, rgb(1.0, 0.78, 0.25), 0.4);
                        }
                    }
                }
                Mode::Pet(id) => {
                    let a = &db::db().m.acts[&id];
                    for d in 0..self.stacks.len() {
                        if self.stacks[d].n > 0 && self.act_ok(a, self.hs, d) {
                            self.mark(self.stacks[d].cell, rgb(0.55, 0.95, 0.6), 0.4);
                        }
                    }
                }
                Mode::Spell(s) => {
                    let sp = db::spell(&s);
                    if sp.target == Kind::Cell {
                        for i in 0..self.cells.len() as i32 {
                            if self.vacant(i) {
                                self.fill(i, sp.col.with_alpha(0.16));
                            }
                        }
                        if self.vacant(self.cursor) {
                            self.mark(self.cursor, sp.col, 0.5);
                            if s == "icewall" {
                                for i in self.wall_cells(self.cursor) {
                                    self.mark(i, sp.col, 0.4);
                                }
                            }
                        }
                    } else { for d in self.alive(if sp.target == Kind::Enemy { 1 } else { 0 }) {
                        self.mark(self.stacks[d].cell, sp.col, 0.34);
                    } }
                }
                Mode::Hop(q) => {
                    let (c, p) = (self.stacks[q].cell, spell_power("hop"));
                    for i in 0..self.cells.len() as i32 {
                        if self.vacant(i) && dist(i, c) <= p {
                            self.fill(i, rgba(0.3, 0.45, 1.0, 0.3));
                        }
                    }
                    self.mark(c, rgb(0.45, 0.6, 1.0), 0.5);
                }
            }
            if self.from_cell >= 0 {
                self.fill(self.from_cell, rgba(0.3, 0.9, 0.3, 0.55));
                self.edge(self.from_cell, rgba(0.7, 1.0, 0.7, 1.0));
            }
            if self.cursor >= 0 {
                self.edge(self.cursor, rgba(1.0, 1.0, 1.0, 0.95));
            }
        }
        self.mesh.surface_end();
    }

    // ---------- камера й курсор ----------
    fn pick(&mut self, p: Vector2) {
        let o = self.cam.project_ray_origin(p);
        let d = self.cam.project_ray_normal(p);
        if d.y > -0.05 {
            return;
        }
        let (mut h, mut q) = (self.pos.y, Vector3::ZERO);
        for _ in 0..4 {
            q = o + d * ((h - o.y) / d.y);
            h = y(q.x, q.z);
        }
        self.mouse = Some(q);
        let gap = |i: &i32| dist2(self.c(*i).pos.x, self.c(*i).pos.z, q.x, q.z);
        let mut best = (0..self.cells.len() as i32).filter(|i| self.c(*i).inb && gap(i) < R).min_by(|a, b| gap(a).total_cmp(&gap(b))).unwrap_or(-1);
        // наведення на самих воїнів, не лише на землю
        for s in self.stacks.iter().filter(|s| s.n > 0) {
            if self.cam.unproject_position(s.pos() + v3(0.0, 1.0, 0.0)).distance_to(p) < 34.0 {
                best = s.cell;
            }
        }
        if best != self.cursor {
            self.leapt = Time::singleton().get_ticks_msec();
        }
        if best != self.cursor || self.intent() == Intent::Melee {
            self.cursor = best;
            self.aim();
        }
    }
    /// Дотик по полю: перший показує, що буде, другий по тій самій клітинці підтверджує.
    /// Повертає `true`, коли час діяти.
    fn tap(&mut self, p: Vector2) -> bool {
        self.pick(p);
        if self.cursor < 0 {
            self.tapped = -1;
            return false;
        }
        let again = std::mem::replace(&mut self.tapped, self.cursor) == self.cursor;
        self.hover();
        if again {
            self.tapped = -1;
        }
        again
    }
    fn step(&mut self, d: Vector3) {
        self.mouse = None;
        self.tapped = -1;
        if self.cursor < 0 {
            self.cursor = self.stacks[self.me()].cell;
        }
        let here = self.c(self.cursor).pos;
        let best = nbrs(self.cursor)
            .filter(|q| self.c(*q).inb)
            .map(|q| {
                let o = self.c(q).pos - here;
                (v3(o.x, 0.0, o.z).normalized().dot(d), q)
            })
            .filter(|q| q.0 > 0.35)
            .max_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, q)) = best {
            self.cursor = q;
            self.side_i = 0;
            snd::play("move", 0.2);
            self.aim();
        }
    }
    /// Камера стоїть нерухомо й бере поле рівно стільки, щоб воно лягло між верхнім рядком і рамкою.
    fn camera(&mut self) {
        let see = root().get_visible_rect().size;
        if see == self.c_for {
            return;
        }
        self.c_for = see;
        let b = Basis::from_axis_angle(Vector3::UP, self.yaw + self.c_yaw) * Basis::from_axis_angle(Vector3::RIGHT, self.c_pitch);
        let half = (self.cam.get_fov().to_radians() * 0.5).tan();
        // точки, які мають бути видні: кути клітинок, голови загонів і місце супутника з помічником
        let mut pts: Vec<Vector3> = self.cells.iter().filter(|c| c.inb).flat_map(|c| c.ring[3].iter().step_by(2).copied().chain([c.pos + v3(0.0, 4.0, 0.0)])).collect();
        let end = (self.len as f32 - 1.0) * 0.75 * R;
        pts.extend([self.local(2.4, end + 3.0), self.local(-2.4, end + 3.0)]);
        // вільне місце екрана в частках від -1 до 1
        let (x0, x1) = (-1.0 + 30.0 / see.x, 1.0 - 30.0 / see.x);
        let (y0, y1) = (-1.0 + 2.0 * (BAR + 10.0) / see.y, 1.0 - 2.0 * TOP / see.y);
        let wide = see.x / see.y;
        let mut at = self.pos;
        let mut far = 36.0f32;
        for _ in 0..24 {
            let cam = at + b * v3(0.0, 0.0, far);
            let (mut lo, mut hi) = (Vector2::ONE * 9.0, Vector2::ONE * -9.0);
            for p in &pts {
                let q = b.transposed() * (*p - cam);
                let z = (-q.z * half).max(0.1);
                let s = v2(q.x / z / wide, q.y / z);
                lo = v2(lo.x.min(s.x), lo.y.min(s.y));
                hi = v2(hi.x.max(s.x), hi.y.max(s.y));
            }
            let k = ((hi.x - lo.x) / (x1 - x0)).max((hi.y - lo.y) / (y1 - y0));
            let off = v2((lo.x + hi.x - x0 - x1) * 0.5 * wide, (lo.y + hi.y - y0 - y1) * 0.5) * half * far;
            at += b * v3(off.x, off.y, 0.0);
            far *= 1.0 + (k - 1.0) * 0.7;
        }
        self.c_dist = far;
        self.c_pos = at;
        self.show();
    }
    fn show(&mut self) {
        let b = Basis::from_axis_angle(Vector3::UP, self.yaw + self.c_yaw) * Basis::from_axis_angle(Vector3::RIGHT, self.c_pitch);
        let p = self.c_pos + b * v3(0.0, 0.0, self.c_dist);
        self.cam.set_transform(xform(b, p));
        // дерева й дахи між камерою та полем не малюються
        let edge = self.cells.iter().filter(|c| c.inb).map(|c| -(b.transposed() * (c.pos - p)).z).fold(f32::MAX, f32::min);
        self.cam.set_near((edge - 3.2).max(0.1));
        world::shade(self.c_dist + 16.0);
    }
    /// Для знімків перевірки: погляд ближче або далі.
    pub fn view(&mut self, dist: f32, pitch: f32) {
        self.camera();
        self.c_dist = dist;
        self.c_pitch = pitch;
        self.show();
    }
    pub fn process(&mut self, dt: f32) {
        let k = 1.0 - (-dt * 12.0 * self.fast).exp();
        for s in self.stacks.iter_mut().filter(|s| s.n > 0) {
            let r = s.node.get_rotation().y;
            s.node.set_rotation(v3(0.0, angle_to(r, s.face, k), 0.0));
            s.flash = (s.flash - dt * 3.0).max(0.0);
        }
        self.settle_ground();
        self.tick_pops(dt);
        self.camera();
        if screens::busy() || self.book_open() {
            return;
        }
        let i = Input::singleton();
        let turned = Basis::from_axis_angle(Vector3::UP, self.yaw + self.c_yaw);
        if inp::pad() && self.player_turn && !self.busy {
            let k = i.get_vector_ex("left", "right", "fwd", "back").deadzone(0.45).done() + i.get_vector("b_lf", "b_rt", "b_up", "b_dn");
            if k.length() < 0.4 {
                self.rep = 0.0;
            } else {
                self.rep -= dt;
                if self.rep <= 0.0 {
                    self.rep = 0.17;
                    self.step((turned * v3(k.x, 0.0, k.y)).normalized());
                }
            }
        }
    }
    fn value(&self, a: usize, d: usize, ranged: bool) -> f32 {
        let q = &self.stacks[d];
        let mid = |r: [i32; 2]| (r[0] + r[1]) as f32 * 0.5;
        let x = mid(self.damage(a, d, ranged, false)).min(q.total() as f32);
        let mut v = x / q.u.hp as f32 * db::power(&q.id, 1);
        if q.u.shots > 0 {
            v *= 1.25;
        }
        let me = &self.stacks[a];
        if !ranged && q.retal && !self.sly(a) {
            let left = (q.n - self.kills(d, x as i32)) as f32;
            if left > 0.0 {
                v -= mid(self.damage(d, a, false, false)) * left / q.n as f32 / me.u.hp as f32 * db::power(&me.id, 1) * 0.45;
            }
        }
        v
    }
}

#[derive(Clone, Copy)]
enum Shot {
    Magic(Color, f32),
    Arrow(bool),
    Pebble(bool),
}
fn shot_of(u: &Unit, side: i32) -> Shot {
    if u.magic {
        Shot::Magic(if u.id.is_some_and(|i| i == "drakes") { rgb(1.0, 0.45, 0.12) } else if u.is("poison") { rgb(0.5, 1.0, 0.35) } else { rgb(0.4, 0.8, 1.0) }, 0.1)
    } else if u.stone_shot {
        Shot::Pebble(side == 1)
    } else {
        Shot::Arrow(side == 1)
    }
}
#[allow(clippy::too_many_arguments)]
fn stack(id: Id, u: &'static Unit, side: i32, n: i32, slot: i32, cell: i32, node: Gd<Node3D>, face: f32) -> Stack {
    let shots = u.shots;
    Stack { id, u, side, n, n0: n, top: u.hp, slot, cd: 0, sweep: false, spears: false, lure: 0, hush: 0, extra: u.retal, weak: 0, rage: 0, slow: false, cell, node, figs: vec![], shots, ap: 0, retal: true, waited: false, snap: false, slip: false, guard: false, stone: 0, stone_t: 0, curse: (0, 0), fury: (0, 0), wind: (0, 0), poison: (0, 0), frozen: false, mark: 0, begun: false, ran: 0, aimed: (99, 0), rank: 0, act: None, way: 0, guest: false, face, flash: 0.0 }
}
/// Додає постаті, поки їх не стане стільки, скільки треба для кількості воїнів.
fn fill_figs(s: &mut Stack) {
    let want = figs_for(s.u, s.n);
    while s.figs.len() < want {
        let i = s.figs.len();
        let mut f = art::figure(&s.id, i);
        s.node.add_child(&f);
        f.set_position(spot_of(s.u, i, want));
        let k = f.get_scale();
        // гвардія з обраною гілкою трохи більша
        f.set_scale(k * if s.way > 0 { 1.05 } else { 0.95 });
        art::play(&f, &s.u.idle, 0.0, 1.0);
        crate::moves::warm(&f, s.u);
        s.figs.push(f);
    }
}

/// Рівень закляття з «Архімагинею».
pub fn spell_level(s: &str) -> i32 {
    (g().spells.get(s).copied().unwrap_or(1) + g::sk("m_arch")).clamp(1, 3)
}
pub fn spell_power(s: &str) -> i32 {
    let p = db::spell(s).power[spell_level(s) as usize - 1];
    if s == "wolfcall" {
        return p + g::sk("m_wild");
    }
    if !["fire", "heal", "bolt", "frost"].contains(&s) {
        return p;
    }
    let mut k = 1.0 + 0.08 * g::stat("magic") as f32 + g::skp("m_pow");
    if s == "fire" || s == "bolt" {
        k += g::skp("m_fire");
    }
    if s == "heal" {
        k += g::skp("d_heal");
    }
    (p as f32 * k) as i32
}
thread_local!(/// Скільки заклять прочитано в цьому бою.
    static SUNG: std::cell::Cell<i32> = const { std::cell::Cell::new(0) });
pub fn spell_cost(s: &str) -> i32 {
    // «Відлуння»: кожне кілька-те закляття бою задарма
    let e = g::sk("m_echo");
    if e > 0 && (SUNG.get() + 1) % e == 0 {
        return 0;
    }
    (db::spell(s).cost[spell_level(s) as usize - 1] - g::sk("m_cheap")).max(1)
}

// ---------- хід бою ----------
async fn run() {
    rt::next_frame().await;
    wait(0.7).await;
    while !b().over {
        new_round();
        bm().check_end();
        loop {
            let next = bm().queue.pop_front();
            let Some(c) = next.filter(|_| !b().over) else { break };
            if b().stacks[c].n <= 0 {
                continue;
            }
            if std::mem::take(&mut bm().stacks[c].frozen) {
                {
                    let mut x = bm();
                    x.cur = Some(c);
                    x.pop(c, "Скуто кригою", rgb(0.6, 0.85, 1.0));
                    x.refresh();
                }
                wait(0.8).await;
                continue;
            }
            let ai = {
                let mut x = bm();
                x.cur = Some(c);
                let x_round = x.round;
                if std::mem::take(&mut x.stacks[c].guard) {
                    x.idle(c);
                }
                let s = &mut x.stacks[c];
                s.spears = false;
                s.ap = s.u.spd + s.wind.0 + if s.side == 0 && c != 0 { g::sk("s_march") + if x_round == 1 { g::sk("s_storm") } else { 0 } } else { 0 };
                s.ran = 0;
                if std::mem::take(&mut s.slow) {
                    s.ap = (s.ap + 1) / 2;
                }
                let ai = s.side == 1 || x.auto;
                x.tend(c);
                x.refresh();
                ai
            };
            if ai {
                bm().busy = true;
                bm().aim();
                think(c).await;
                bm().busy = false;
            } else {
                human().await;
                // автобій увімкнули посеред ходу: загін дограє його сам
                let mut x = bm();
                if std::mem::take(&mut x.handover) && x.stacks[c].n > 0 {
                    x.busy = true;
                    x.aim();
                    drop(x);
                    think(c).await;
                    bm().busy = false;
                }
            }
            if b().stacks[c].guard {
                b().idle(c);
            }
            bm().check_end();
        }
        let mut x = bm();
        if x.round > 60 && x.fast > 5.0 {
            x.over = true;
        }
    }
    {
        let mut x = bm();
        x.player_turn = false;
        x.draw();
        x.stacks.iter().filter(|s| s.n > 0).flat_map(|s| &s.figs).for_each(|f| crate::moves::cheer(f, x.fast));
    }
    wait(1.1).await;
    let mut x = bm();
    let left = x.alive(0).into_iter().map(|i| (x.stacks[i].slot, x.stacks[i].n)).filter(|q| q.0 >= 0).collect();
    let o = Outcome { win: x.alive(1).is_empty(), left, rounds: x.round, mana: x.mana };
    x.done = Some(o);
}
fn new_round() {
    let mut x = bm();
    x.round += 1;
    x.casts = 0;
    let tact = g::sk("s_tact");
    if x.round > 1 {
        let m = g::sk("m_flow");
        if m > 0 && x.stacks[x.hs].n > 0 {
            x.mana = (x.mana + m).min(g::stat("mana_max").max(x.mana));
        }
        x.cds.values_mut().for_each(|c| *c = (*c - 1).max(0));
        // крига тане
        for (c, t, n) in std::mem::take(&mut x.walls) {
            if t > 1 {
                x.walls.push((c, t - 1, n));
            } else {
                x.cells[c as usize].ok = true;
                x.cells[c as usize].tall = 0.0;
                kill(Some(n));
            }
        }
    }
    let mut q: Vec<usize> = (0..x.stacks.len()).filter(|i| x.stacks[*i].n > 0).collect();
    q.sort_by_key(|i| (-x.stacks[*i].u.init - if x.stacks[*i].side == 0 { tact } else { 0 }, x.stacks[*i].side));
    for i in &q {
        let s = &mut x.stacks[*i];
        s.retal = true;
        s.extra = s.u.retal;
        s.waited = false;
        s.snap = false;
        s.slip = false;
        s.weak = 0;
        s.rage = 0;
        s.mark = 0;
        s.cd = (s.cd - 1).max(0);
        s.lure = (s.lure - 1).max(0);
        s.hush = (s.hush - 1).max(0);
        if s.stone_t > 0 {
            s.stone_t -= 1;
            if s.stone_t == 0 {
                s.stone = 0;
            }
        }
        for e in [&mut s.curse, &mut s.fury, &mut s.wind] {
            e.1 = (e.1 - 1).max(0);
            if e.1 == 0 {
                e.0 = 0;
            }
        }
        let sick = if s.poison.1 > 0 {
            s.poison.1 -= 1;
            s.poison.0
        } else {
            0
        };
        let (reg, hurt) = (s.u.regen + s.full() * s.u.mend / 100, s.total() < s.full());
        if reg > 0 && hurt && x.round > 1 {
            x.restore(*i, reg);
        }
        if sick > 0 {
            x.hurt(*i, sick);
        }
    }
    let hs = x.hs;
    if let Some(a) = x.stacks[hs].act {
        x.stacks[hs].cd = x.cds.get(&a).copied().unwrap_or(0);
    }
    x.queue = q.into();
}
async fn human() {
    {
        let mut x = bm();
        x.player_turn = true;
        x.acted = false;
        x.mode = Mode::Plain;
        x.side_i = 0;
        x.find_reach();
        if inp::pad() || x.cursor < 0 {
            x.cursor = x.stacks[x.me()].cell;
        }
        x.tapped = -1;
        x.aim();
        x.refresh();
    }
    snd::play("turn", 0.35);
    crate::teach::turn();
    rt::until(|| b().acted).await;
    let mut x = bm();
    x.player_turn = false;
    x.draw();
}
/// Дію зроблено: або хід закінчено, або загін ще може діяти.
fn after(end: bool) {
    let mut x = bm();
    x.busy = false;
    x.check_end();
    if end || x.over {
        x.acted = true;
    } else {
        x.find_reach();
        x.aim();
        x.refresh();
    }
}

/// Виконує те, що показує курсор.
pub fn confirm() {
    let it = b().intent();
    if it == Intent::None {
        let x = b();
        if x.cursor >= 0 && x.cursor != x.stacks[x.me()].cell {
            snd::play("error", 0.3);
        }
        return;
    }
    let (cur, t, c, from, mode) = {
        let x = b();
        (x.me(), x.target(), x.cursor, x.from_cell, x.mode)
    };
    {
        let mut x = bm();
        x.busy = true;
        x.draw();
    }
    rt::spawn(async move {
        let route = |to: i32| {
            let x = b();
            (path_to(to, &x.prev), x.reach[to as usize])
        };
        let end = match it {
            Intent::Move => {
                let (p, cost) = route(c);
                walk(cur, p).await;
                let mut x = bm();
                x.stacks[cur].ap -= cost;
                x.stacks[cur].n <= 0 || !(x.stacks[cur].ap > 0 || x.can_shoot(cur) || x.threatened(cur))
            }
            Intent::Shoot => {
                shoot(cur, t.unwrap(), 1.0).await;
                true
            }
            Intent::Melee => {
                if from != b().stacks[cur].cell {
                    walk(cur, route(from).0).await;
                }
                if b().stacks[cur].n > 0 {
                    melee(cur, t.unwrap()).await;
                }
                true
            }
            Intent::Abil if matches!(mode, Mode::Pet(_)) => {
                bm().mode = Mode::Plain;
                if let Mode::Pet(id) = mode {
                    pet_act(id, t.unwrap()).await;
                }
                false
            }
            Intent::Abil => {
                bm().mode = Mode::Plain;
                use_abil(cur, t.unwrap()).await;
                b().stacks[cur].abil().unwrap().fin
            }
            Intent::Cast => match mode {
                // перехід питає ще й гекс
                Mode::Spell(s) if s == "hop" => {
                    bm().mode = Mode::Hop(t.unwrap());
                    false
                }
                Mode::Hop(q) => {
                    bm().mode = Mode::Plain;
                    cast("hop".into(), q, c).await;
                    false
                }
                Mode::Spell(s) => {
                    bm().mode = Mode::Plain;
                    cast(s, t.unwrap_or(usize::MAX), c).await;
                    false
                }
                _ => false,
            },
            Intent::None => false,
        };
        after(end);
    });
}
/// Висота нижньої рамки бою.
pub const BAR: f32 = 128.0;
/// Скільки місця вгорі займають черга й героїня.
const TOP: f32 = 92.0;
pub fn free_turn() -> bool {
    let x = b();
    x.player_turn && !x.busy
}
pub fn do_wait() {
    if !free_turn() {
        return;
    }
    let mut x = bm();
    let c = x.me();
    if x.stacks[c].waited {
        return;
    }
    x.stacks[c].waited = true;
    // хто чекає, ходить наприкінці, швидші — останніми
    let mut i = x.queue.len();
    while i > 0 && x.stacks[x.queue[i - 1]].waited && x.stacks[x.queue[i - 1]].u.init < x.stacks[c].u.init {
        i -= 1;
    }
    x.queue.insert(i, c);
    snd::play("cloth", 0.4);
    x.acted = true;
}
pub fn do_guard() {
    if !free_turn() {
        return;
    }
    let mut x = bm();
    let c = x.me();
    x.stacks[c].guard = true;
    snd::play("wood", 0.6);
    x.pop(c, "Захист", rgb(0.7, 0.85, 1.0));
    x.acted = true;
}
pub fn do_abil() {
    if !free_turn() {
        return;
    }
    let cur = b().me();
    if b().hero_turn() && g::acts().len() > 1 {
        bm().open_acts();
        return;
    }
    fire_abil(cur);
}
impl Battle {
    pub fn take_act(&mut self, id: Id) {
        let hs = self.hs;
        self.stacks[hs].act = Some(id);
    }
}
/// Обрана в списку дія героїні.
pub fn pick_act(id: Id) {
    let cur = {
        let mut x = bm();
        let hs = x.hs;
        x.stacks[hs].act = Some(id);
        x.stacks[hs].cd = x.cds.get(&id).copied().unwrap_or(0);
        hs
    };
    fire_abil(cur);
}
/// Окрема кнопка книги заклять.
pub fn do_book() {
    if !free_turn() {
        return;
    }
    let mut x = bm();
    if x.stacks[x.hs].n > 0 {
        x.open_book();
    } else {
        snd::play("error", 0.4);
        let c = x.me();
        x.pop(c, "Поранені заклять не читають", rgb(0.8, 0.85, 1.0));
    }
}
/// Окрема кнопка помічника: одне вміння діє одразу, з кількох обирають.
pub fn do_pet() {
    if !free_turn() {
        return;
    }
    let l = pet::acts();
    match l.len() {
        0 => {
            snd::play("error", 0.4);
            let mut x = bm();
            let c = x.me();
            x.pop(c, "Помічника поруч немає", rgb(0.8, 0.85, 1.0));
        }
        1 => pick_pet(l[0]),
        _ => bm().open_pet(),
    }
}
pub fn pick_pet(id: Id) {
    if !free_turn() {
        return;
    }
    if act_wait(&b(), &id) > 0 {
        snd::play("error", 0.4);
        return;
    }
    let mut x = bm();
    if db::db().m.acts[&id].kind != Kind::Own {
        x.mode = Mode::Pet(id);
        x.snap_target();
        x.aim();
        x.refresh();
        return;
    }
    x.mode = Mode::Plain;
    x.busy = true;
    let hs = x.hs;
    drop(x);
    rt::spawn(async move {
        pet_act(id, hs).await;
        after(false);
    });
}
/// Вміння помічника не забирає ходу ні в загону, ні в героїні.
async fn pet_act(id: Id, t: usize) {
    let (hs, old) = {
        let mut x = bm();
        let hs = x.hs;
        (hs, x.stacks[hs].act.replace(id))
    };
    use_abil(hs, t).await;
    let mut x = bm();
    x.stacks[hs].act = old;
    x.stacks[hs].cd = old.and_then(|a| x.cds.get(&a).copied()).unwrap_or(0);
}
pub fn act_wait(x: &Battle, id: &str) -> i32 {
    x.cds.get(id).copied().unwrap_or(0)
}
fn fire_abil(cur: usize) {
    if !b().abil_ready(cur) {
        snd::play("error", 0.4);
        return;
    }
    let a = b().stacks[cur].abil().unwrap();
    let mut x = bm();
    if a.kind != Kind::Own {
        x.mode = Mode::Abil;
        x.snap_target();
        x.aim();
        x.refresh();
        return;
    }
    x.busy = true;
    drop(x);
    rt::spawn(async move {
        use_abil(cur, cur).await;
        after(a.fin);
    });
}

/// Стрибок до цілі з ударом без відповіді; `home` — повернутися на своє місце.
async fn leap(s: usize, t: usize, k: f32, home: bool) {
    let (from, near, spot) = {
        let mut x = bm();
        let (a, z) = (x.stacks[s].pos(), x.stacks[t].pos());
        x.turn_to(s, z);
        x.anim(s, &x.stacks[s].u.walk, 1.6);
        let tc = x.stacks[t].cell;
        let me = x.stacks[s].cell;
        let spot = if home { None } else { nbrs(tc).filter(|c| x.vacant(*c)).min_by_key(|c| dist(*c, me)) };
        (a, z + (a - z).normalized_or_zero() * 1.5, spot)
    };
    let (quick, fast) = { let x = b(); (x.fast > 5.0, x.fast) };
    if !quick {
        slide(&b().stacks[s].node, "position", near, 0.32 / fast);
    }
    snd::play("cloth", 0.6);
    wait(0.32).await;
    {
        let x = b();
        x.anim(s, &x.stacks[s].u.hit, 1.3);
    }
    wait(0.35).await;
    snd::play("blade", 0.8);
    let d = b().damage(s, t, false, false);
    {
        let mut x = bm();
        let n = ((roll(d) as f32 * k) as i32).max(1).min(x.stacks[t].total());
        x.hurt(t, n);
        x.after_hit(s, t, n, false);
    }
    wait(0.4).await;
    let end = {
        let mut x = bm();
        if let Some(c) = spot {
            x.stacks[s].cell = c;
        }
        x.c(x.stacks[s].cell).pos
    };
    let end = if spot.is_none() { from } else { end };
    if quick {
        b().stacks[s].node.clone().set_position(end);
    } else {
        slide(&b().stacks[s].node, "position", end, 0.35 / fast);
    }
    wait(0.35).await;
    b().idle(s);
}
/// Для перевірок: лікування без наведення.
pub async fn abil_test(s: usize, t: usize) {
    use_abil(s, t).await;
}
async fn use_abil(s: usize, t: usize) {
    let a = b().stacks[s].abil().unwrap();
    let blue = rgb(0.7, 0.85, 1.0);
    let (p, side, cell, near, foes) = {
        let mut x = bm();
        let cd = x.stacks[s].cooldown(a);
        x.stacks[s].cd = cd;
        if x.stacks[s].side == 0 && !x.def.drill {
            crate::deeds::add("abils", 1);
        }
        if s == x.hs {
            x.cds.insert(a.id, cd);
        }
        x.pop(s, &a.name, rgb(1.0, 0.85, 0.5));
        x.refresh();
        let (side, cell) = (x.stacks[s].side, x.stacks[s].cell);
        (x.stacks[s].pos(), side, cell, x.around(cell, side), x.around(cell, 1 - side))
    };
    let up = |h: f32| p + v3(0.0, h, 0.0);
    match a.id.s() {
        "sweep" => {
            bm().stacks[s].sweep = true;
            snd::play("blade", 0.5);
        }
        "dash" => {
            let mut x = bm();
            x.stacks[s].ap += 3;
            x.stacks[s].slip = true;
            drop(x);
            snd::play("cloth", 0.6);
        }
        "spears" => {
            let mut x = bm();
            x.stacks[s].guard = true;
            x.stacks[s].spears = true;
            snd::play("wood", 0.7);
        }
        "wall" => {
            let mut x = bm();
            x.stacks[s].guard = true;
            for q in near {
                x.stacks[q].guard = true;
                x.pop(q, "Захист", blue);
            }
            snd::play("wood", 0.8);
        }
        "flash" => {
            let mut x = bm();
            x.burst(up(1.2), rgb(1.0, 0.9, 0.5), 40, 0.16, 5.0, 0.7);
            x.blink(up(1.0), rgb(1.0, 0.85, 0.45));
            snd::play("magic", 0.8);
            for q in foes {
                let e = &mut x.stacks[q];
                e.slow = true;
                e.weak = e.weak.max(20);
                x.pop(q, "Засліплено", rgb(1.0, 0.95, 0.6));
            }
        }
        "rally" => {
            snd::play("horn", 0.5);
            let mut x = bm();
            x.burst(up(1.4), rgb(1.0, 0.8, 0.35), 34, 0.13, 4.5, 0.7);
            let (r, p, w) = (4 + g::sk("y1"), 25 + g::sk("y2"), g::sk("y3"));
            for q in x.alive(side) {
                if dist(x.stacks[q].cell, cell) <= r {
                    let e = &mut x.stacks[q];
                    e.rage = p;
                    if w > e.stone {
                        (e.stone, e.stone_t) = (w, 1);
                    }
                    x.pop(q, &format!("Шкода +{p}%"), rgb(1.0, 0.8, 0.4));
                }
            }
        }
        "circle" => {
            snd::play("magic", 0.8);
            let mut x = bm();
            x.blink(up(1.2), rgb(0.5, 0.7, 1.0));
            let (p, h) = (15 + g::sk("z1"), g::sk("z2"));
            for q in x.alive(side) {
                let c = x.stacks[q].pos() + v3(0.0, 0.8, 0.0);
                x.burst(c, rgb(0.45, 0.7, 1.0), 14, 0.1, 2.6, 0.8);
                let e = &mut x.stacks[q];
                if p >= e.stone {
                    (e.stone, e.stone_t) = (p, 2);
                }
                if h > 0 && x.stacks[q].total() < x.stacks[q].full() {
                    x.restore(q, h);
                } else {
                    x.pop(q, &format!("Шкода -{p}%"), rgb(0.6, 0.85, 1.0));
                }
            }
            let m = g::sk("z3");
            x.mana = (x.mana + m).min(g::stat("mana_max").max(x.mana));
        }
        "roar" => {
            snd::pitched("horn", 0.9, 0.6);
            let mut x = bm();
            x.burst(up(1.2), rgb(1.0, 0.6, 0.35), 40, 0.16, 5.5, 0.8);
            let (r, p, h) = (3 + g::sk("r1"), 20 + g::sk("r2"), g::sk("r3"));
            for q in x.alive(1 - side) {
                if dist(x.stacks[q].cell, cell) <= r {
                    let e = &mut x.stacks[q];
                    e.weak = e.weak.max(p);
                    e.slow = true;
                    if h > 0 {
                        let k = (h as f32 * x.worn(q)) as i32;
                        x.hurt(q, k.max(1));
                    }
                    x.pop(q, &format!("Шкода -{p}%"), rgb(0.8, 0.8, 1.0));
                }
            }
        }
        id @ ("falcon" | "knife") => {
            let hit = {
                let mut x = bm();
                let (tp, n) = (x.stacks[t].pos(), x.act_hit(id).unwrap());
                x.turn_to(s, tp);
                x.anim(s, "OverhandThrow", 1.3);
                n
            };
            snd::play("bow", 0.8);
            wait(0.45).await;
            let far = hero_shot(s, t, id == "knife");
            wait(far).await;
            snd::play("arrow", 0.8);
            {
                let mut x = bm();
                let k = (hit as f32 * x.worn(t) * rr(0.9, 1.1)) as i32;
                x.hurt(t, k.max(1));
                if id == "falcon" && x.stacks[t].n > 0 {
                    x.stacks[t].mark = g::sk("u2");
                }
            }
            let again = g::skp("u3");
            if id == "falcon" && again > 0.0 {
                let best = {
                    let x = b();
                    x.alive(1).into_iter().max_by_key(|q| x.stacks[*q].total())
                };
                if let Some(q) = best {
                    wait(0.3).await;
                    let far = hero_shot(s, q, false);
                    wait(far).await;
                    let mut x = bm();
                    let k = (hit as f32 * again * x.worn(q)) as i32;
                    x.hurt(q, k.max(1));
                }
            }
            wait(0.5).await;
            b().idle(s);
        }
        "whirl" => {
            b().anim(s, "Sword_Regular_B", 1.4);
            snd::play("blade", 0.9);
            wait(0.35).await;
            let k = g::skp("h_whirl");
            for q in foes {
                let d = b().damage(s, q, false, false);
                bm().hurt(q, ((roll(d) as f32 * k) as i32).max(1));
            }
            wait(0.6).await;
            b().idle(s);
        }
        id @ ("m_taras" | "m_iskra") => {
            let (hit, far) = {
                let mut x = bm();
                let a = x.pal_act() + v3(0.0, 1.6, 0.0);
                let z = x.stacks[t].pos() + v3(0.0, 1.0, 0.0);
                let d = 0.3 + a.distance_to(z) * 0.018;
                if x.fast <= 5.0 {
                    x.missile(a, z, d, Shot::Magic(if id == "m_taras" { rgb(1.0, 0.75, 0.35) } else { rgb(1.0, 0.4, 0.1) }, if id == "m_taras" { 0.2 } else { 0.14 }));
                }
                (g::mate_power(), d)
            };
            snd::play(if id == "m_taras" { "wood" } else { "magic" }, 0.8);
            wait(far).await;
            snd::play("fire", 0.8);
            let mut x = bm();
            let around = {
                let q = &x.stacks[t];
                x.around(q.cell, q.side)
            };
            let c = x.stacks[t].pos() + v3(0.0, 1.0, 0.0);
            x.burst(c, rgb(1.0, 0.55, 0.15), 36, 0.15, 4.5, 0.8);
            let k = (hit as f32 * x.worn(t)) as i32;
            x.hurt(t, k.max(1));
            if id == "m_taras" {
                if x.stacks[t].n > 0 {
                    x.stacks[t].slow = true;
                    x.pop(t, "Приголомшено", rgb(1.0, 0.9, 0.6));
                }
            } else {
                for q in around {
                    let k = (hit as f32 * 0.5 * x.worn(q)) as i32;
                    x.hurt(q, k.max(1));
                }
            }
        }
        id @ ("pj_ember" | "pw_bite" | "pg_dive" | "pc_claw") => {
            snd::pitched("cloth", 0.7, 1.3);
            let far = bm().pup_act(Some(t));
            wait(far).await;
            snd::play(if id == "pj_ember" { "fire" } else { "hurt" }, 0.9);
            let hit = pet::power(id);
            let mut x = bm();
            let c = x.stacks[t].pos() + v3(0.0, 0.8, 0.0);
            let col = match id {
                "pj_ember" => rgb(1.0, 0.55, 0.15),
                "pw_bite" | "pc_claw" => rgb(0.9, 0.3, 0.25),
                _ => rgb(0.7, 0.66, 0.6),
            };
            x.burst(c, col, 34, 0.15, 4.0, 0.8);
            let k = (hit as f32 * x.worn(t)) as i32;
            x.hurt(t, k.max(1));
            if x.stacks[t].n > 0 {
                let e = &mut x.stacks[t];
                match id {
                    "pj_ember" => e.poison = (e.poison.0.max(hit / 4), e.poison.1.max(2)),
                    "pw_bite" => e.slow = true,
                    "pc_claw" => (e.retal, e.extra) = (false, 0),
                    _ => e.weak = e.weak.max(25),
                }
                x.pop(t, match id { "pj_ember" => "Палає", "pw_bite" => "Сповільнено", "pc_claw" => "Без відповіді", _ => "Ослаблено" }, col);
            }
            drop(x);
            wait(0.4).await;
        }
        id @ ("pj_blind" | "pj_rain" | "pw_howl" | "pw_pack" | "pg_wing" | "pg_roost" | "pc_shade" | "pc_lives") => {
            let k = pet::power(id);
            match id {
                "pj_blind" => snd::play("magic", 0.7),
                "pj_rain" => snd::play("fire", 0.9),
                "pw_howl" | "pw_pack" => snd::pitched("horn", 0.6, 2.2),
                "pc_shade" => snd::pitched("cloth", 0.8, 1.4),
                "pc_lives" => snd::play("magic", 0.8),
                _ => snd::play("wood", 0.8),
            }
            bm().pup_act(None);
            wait(0.35).await;
            let mut x = bm();
            match id {
                "pj_blind" => for q in x.alive(1 - side) {
                    x.stacks[q].weak = x.stacks[q].weak.max(k);
                    x.pop(q, &format!("Шкода -{k}%"), rgb(1.0, 0.9, 0.6));
                },
                "pj_rain" => for q in x.alive(1 - side) {
                    let c = x.stacks[q].pos() + v3(0.0, 1.0, 0.0);
                    x.burst(c, rgb(1.0, 0.55, 0.15), 26, 0.14, 3.6, 0.8);
                    let h = (k as f32 * x.worn(q)) as i32;
                    x.hurt(q, h.max(1));
                },
                "pw_howl" => for q in x.alive(side) {
                    x.stacks[q].rage = x.stacks[q].rage.max(k);
                    x.pop(q, &format!("Шкода +{k}%"), rgb(1.0, 0.7, 0.4));
                },
                "pc_shade" => for q in x.alive(side) {
                    let e = &mut x.stacks[q];
                    e.slip = true;
                    e.rage = e.rage.max(k);
                    x.pop(q, &format!("Вислизає, шкода +{k}%"), rgb(0.8, 1.0, 0.7));
                },
                "pc_lives" => {
                    let c = x.stacks[t].pos() + v3(0.0, 0.9, 0.0);
                    x.burst(c, rgb(0.7, 1.0, 0.6), 34, 0.12, 2.8, 1.1);
                    x.restore(t, k);
                }
                "pw_pack" => {
                    let spot = (0..x.cells.len() as i32).filter(|c| x.vacant(*c)).min_by_key(|c| dist(*c, cell));
                    if let Some(c) = spot {
                        x.summon("wolves".into(), k, c);
                        let c = x.c(c).pos + v3(0.0, 0.8, 0.0);
                        x.burst(c, rgb(0.75, 0.8, 0.9), 40, 0.2, 3.6, 1.0);
                    }
                }
                "pg_wing" => {
                    let c = x.stacks[t].pos() + v3(0.0, 1.0, 0.0);
                    x.burst(c, rgb(0.75, 0.7, 0.62), 30, 0.13, 2.8, 1.0);
                    let e = &mut x.stacks[t];
                    (e.stone, e.stone_t) = (e.stone.max(k), 2);
                    x.pop(t, &format!("Шкода -{k}%"), rgb(0.8, 0.8, 0.9));
                }
                _ => for q in x.alive(side) {
                    x.stacks[q].guard = true;
                    let c = x.stacks[q].pos() + v3(0.0, 0.8, 0.0);
                    x.burst(c, rgb(0.8, 0.85, 0.7), 14, 0.1, 2.6, 0.9);
                    if x.stacks[q].total() < x.stacks[q].full() {
                        x.restore(q, k);
                    } else {
                        x.pop(q, "Захист", blue);
                    }
                },
            }
        }
        "m_mriana" => {
            snd::play("magic", 0.8);
            let mut x = bm();
            x.pal_act();
            let k = g::mate_power();
            let c = x.stacks[t].pos() + v3(0.0, 1.0, 0.0);
            x.burst(c, rgb(0.45, 0.4, 0.9), 34, 0.14, 2.6, 1.1);
            let e = &mut x.stacks[t];
            (e.stone, e.stone_t) = (e.stone.max(k), 2);
            x.pop(t, &format!("Шкода -{k}%"), rgb(0.7, 0.7, 1.0));
        }
        "m_hnat" => {
            snd::pitched("horn", 0.9, 0.55);
            let spot = {
                let x = b();
                (0..x.cells.len() as i32).filter(|c| x.vacant(*c)).min_by_key(|c| dist(*c, cell))
            };
            if let Some(c) = spot {
                let mut x = bm();
                x.pal_act();
                let mut u = db::unit("tur").clone();
                u.hp = g::mate_power();
                x.summon("tur".into(), 1, c);
                let q = x.stacks.last_mut().unwrap();
                q.u = Box::leak(Box::new(u));
                q.top = q.u.hp;
                let c = q.pos() + v3(0.0, 1.0, 0.0);
                x.burst(c, rgb(0.9, 0.95, 1.0), 40, 0.16, 4.0, 0.9);
            }
        }
        "m_kvitka" => {
            snd::play("ok", 0.7);
            let mut x = bm();
            x.pal_act();
            let k = g::mate_power();
            for q in x.alive(side) {
                x.stacks[q].poison = (0, 0);
                let c = x.stacks[q].pos() + v3(0.0, 0.8, 0.0);
                x.burst(c, rgb(0.6, 1.0, 0.45), 14, 0.1, 2.6, 0.9);
                if x.stacks[q].total() < x.stacks[q].full() {
                    x.restore(q, k);
                }
            }
        }
        "c_war" => {
            snd::play("horn", 0.7);
            let mut x = bm();
            x.burst(up(1.4), rgb(1.0, 0.35, 0.2), 40, 0.14, 5.0, 0.8);
            let k = g::sk("kwh2");
            for q in x.alive(side) {
                if x.stacks[q].u.role("melee") || q == s {
                    x.stacks[q].rage = x.stacks[q].rage.max(k);
                    x.pop(q, &format!("Шкода +{k}%"), rgb(1.0, 0.7, 0.4));
                }
            }
        }
        "c_scout" => {
            let l: Vec<usize> = {
                let x = b();
                x.alive(side).into_iter().filter(|q| x.stacks[*q].u.role("ranged") && x.stacks[*q].shots > 0).collect()
            };
            snd::pitched("horn", 0.5, 1.6);
            for q in l {
                if b().stacks[t].n > 0 {
                    shoot(q, t, g::skp("ksh2")).await;
                    bm().stacks[q].shots += 1;
                }
            }
        }
        "c_guard" => {
            snd::play("wood", 0.9);
            let mut x = bm();
            let k = g::sk("kgh2");
            for q in x.alive(side) {
                let c = x.stacks[q].pos() + v3(0.0, 0.9, 0.0);
                x.burst(c, rgb(0.6, 0.8, 1.0), 16, 0.1, 2.6, 0.9);
                let e = &mut x.stacks[q];
                (e.stone, e.stone_t) = (e.stone.max(k), 2);
                if x.stacks[q].total() < x.stacks[q].full() {
                    let h = x.stacks[q].full() / 10;
                    x.restore(q, h);
                } else {
                    x.pop(q, &format!("Шкода -{k}%"), blue);
                }
            }
        }
        "c_mage" => {
            snd::play("magic", 0.9);
            let mut x = bm();
            x.burst(up(1.3), rgb(0.5, 0.7, 1.0), 44, 0.13, 3.6, 1.0);
            x.mana = (x.mana + g::sk("kmh2")).min(g::stat("mana_max").max(x.mana));
            x.casts -= 1;
        }
        "c_gen" => {
            snd::play("horn", 0.8);
            let mut x = bm();
            let k = g::sk("kvh2");
            for q in x.alive(side) {
                if x.stacks[q].u.role("beast") {
                    let e = &mut x.stacks[q];
                    e.rage = e.rage.max(k);
                    e.wind = (e.wind.0.max(2), 1);
                    x.pop(q, &format!("Хід +2, шкода +{k}%"), rgb(1.0, 0.8, 0.4));
                }
            }
        }
        "breath" => {
            snd::play("ok", 0.6);
            let mut x = bm();
            let h = x.stacks[s].full() * g::sk("h_breath") / 100;
            x.burst(up(1.0), rgb(0.7, 1.0, 0.6), 26, 0.12, 3.2, 1.0);
            x.restore(s, h);
        }
        "flag" => {
            snd::play("horn", 0.6);
            let mut x = bm();
            for q in x.alive(side) {
                if dist(x.stacks[q].cell, cell) <= 4 {
                    x.stacks[q].guard = true;
                    x.pop(q, "Захист", blue);
                }
            }
        }
        "charge" => {
            let mut x = bm();
            x.stacks[s].ap += g::sk("h_charge");
            x.stacks[s].slip = true;
            drop(x);
            snd::play("cloth", 0.6);
        }
        "frenzy" => {
            bm().stacks[s].rage = 50;
            snd::pitched("horn", 0.5, 1.5);
        }
        "daze_near" => {
            {
                let mut x = bm();
                let tp = x.stacks[t].pos();
                x.turn_to(s, tp);
                x.anim(s, &x.stacks[s].u.hit, 1.2);
            }
            wait(0.4).await;
            let d = b().damage(s, t, false, false);
            {
                let mut x = bm();
                x.hurt(t, ((roll(d) as f32 * 0.8) as i32).max(1));
                x.stacks[t].slow = true;
            }
            wait(0.5).await;
            b().idle(s);
        }
        "howl" => {
            snd::pitched("horn", 0.4, 2.2);
            let mut x = bm();
            x.burst(up(1.0), rgb(0.8, 0.85, 1.0), 26, 0.12, 4.0, 0.7);
            for q in x.alive(1 - side) {
                if dist(x.stacks[q].cell, cell) <= 3 {
                    x.stacks[q].weak = 25;
                    x.pop(q, "Шкода -25%", rgb(0.75, 0.8, 1.0));
                }
            }
        }
        "daze" => {
            shoot(s, t, 0.7).await;
            let mut x = bm();
            if x.stacks[t].n > 0 {
                x.stacks[t].slow = true;
                x.pop(t, "Приголомшено", rgb(1.0, 0.9, 0.6));
            }
        }
        "volley" => {
            let hit: Vec<usize> = {
                let mut x = bm();
                let q = &x.stacks[t];
                let (tp, tc, ts) = (q.pos(), q.cell, q.side);
                x.turn_to(s, tp);
                x.stacks[s].shots -= 1;
                x.anim(s, &x.stacks[s].u.shoot.unwrap(), 1.3);
                std::iter::once(t).chain(x.around(tc, ts)).collect()
            };
            snd::play("bow", 0.8);
            let at = crate::moves::release(b().stacks[s].figs.first(), 1.3);
            wait(at).await;
            volley(s, &hit, true);
            wait(0.75).await;
            snd::play("arrow", 0.8);
            for q in hit {
                let d = b().damage(s, q, true, false);
                bm().hurt(q, ((roll(d) as f32 * 0.65) as i32).max(1));
            }
            wait(0.6).await;
            b().idle(s);
        }
        id @ ("mend" | "ward") => {
            {
                let mut x = bm();
                let tp = x.stacks[t].pos();
                x.turn_to(s, tp);
                x.anim(s, "Spell_Simple_Shoot", 1.0);
            }
            snd::play("magic", 0.6);
            wait(0.4).await;
            {
                let mut x = bm();
                let c = x.stacks[t].pos() + v3(0.0, 1.0, 0.0);
                if id == "mend" {
                    let k = x.heal_power(s);
                    let q = &mut x.stacks[t];
                    (q.poison, q.curse, q.slow) = ((0, 0), (0, 0), false);
                    x.restore(t, k);
                    x.burst(c, rgb(0.8, 1.0, 0.5), 24, 0.1, 3.0, 1.0);
                } else {
                    let q = &mut x.stacks[t];
                    q.stone = q.stone.max(30);
                    q.stone_t = 3;
                    x.burst(c, rgb(0.4, 0.8, 1.0), 24, 0.1, 3.0, 1.0);
                    x.pop(t, "Шкода -30%", rgb(0.6, 0.85, 1.0));
                }
            }
            wait(0.45).await;
            b().idle(s);
        }
        id @ ("strike" | "shadow" | "blink" | "sunder" | "plague" | "execute") => {
            let weak = {
                let x = b();
                x.stacks[t].total() * 2 < x.stacks[t].full()
            };
            let k = a.n as f32 / 100.0 * if id == "execute" && weak { 2.0 } else { 1.0 };
            leap(s, t, k, id != "blink").await;
            let mut x = bm();
            if x.stacks[t].n > 0 {
                let poison = (x.stacks[s].n * x.stacks[s].u.dmg[0] / 4).max(1);
                let solid = x.stacks[t].u.is("solid");
                let e = &mut x.stacks[t];
                if ["shadow", "plague"].contains(&id) && !solid {
                    e.poison = (e.poison.0.max(poison), 2);
                }
                if ["sunder", "plague"].contains(&id) {
                    e.curse = (e.curse.0.max(25), 2);
                }
                if id == "plague" {
                    e.weak = e.weak.max(25);
                }
                x.refresh();
            }
        }
        "line" => {
            let hits: Vec<usize> = {
                let mut x = bm();
                let z = x.stacks[t].pos();
                x.turn_to(s, z);
                x.anim(s, &x.stacks[s].u.hit, 1.0);
                let dir = flat(z - p).normalized_or_zero();
                let far = flat(z - p).length() + 4.0;
                x.alive(1 - side).into_iter().filter(|q| {
                    let d = flat(x.stacks[*q].pos() - p);
                    let l = d.dot(dir);
                    *q == t || (l > 0.0 && l <= far && (d - dir * l).length() < 1.1)
                }).collect()
            };
            wait(0.35).await;
            snd::play("fire", 0.9);
            let hot = b().stacks[s].u.is("poison");
            for q in hits {
                let d = b().damage(s, q, false, false);
                let mut x = bm();
                let c = x.stacks[q].pos() + v3(0.0, 0.8, 0.0);
                x.burst(c, if hot { rgb(1.0, 0.45, 0.1) } else { rgb(0.6, 0.95, 1.0) }, 34, 0.16, 4.0, 0.8);
                let n = ((roll(d) * a.n / 100).max(1)).min(x.stacks[q].total());
                x.hurt(q, n);
                x.after_hit(s, q, n, true);
                drop(x);
                wait(0.15).await;
            }
            wait(0.45).await;
            b().idle(s);
        }
        "coldwave" => {
            snd::pitched("magic", 0.9, 0.7);
            {
                let mut x = bm();
                x.anim(s, &x.stacks[s].u.hit, 1.0);
                x.burst(up(0.9), rgb(0.6, 0.9, 1.0), 60, 0.16, 6.5, 0.9);
                x.blink(up(1.0), rgb(0.5, 0.8, 1.0));
            }
            wait(0.35).await;
            let l: Vec<usize> = {
                let x = b();
                x.alive(1 - side).into_iter().filter(|q| dist(x.stacks[*q].cell, cell) <= 2).collect()
            };
            for q in l {
                let d = b().damage(s, q, false, false);
                let mut x = bm();
                x.hurt(q, (roll(d) * a.n / 100).max(1));
                if x.stacks[q].n > 0 {
                    x.stacks[q].slow = true;
                    x.pop(q, "Мерзне", rgb(0.6, 0.85, 1.0));
                }
            }
            wait(0.4).await;
            b().idle(s);
        }
        id @ ("smite" | "storm" | "hush") => {
            let (hit, far) = {
                let mut x = bm();
                let z = x.stacks[t].pos();
                x.turn_to(s, z);
                x.anim(s, &x.stacks[s].u.shoot.unwrap_or(x.stacks[s].u.hit), 1.2);
                let l: Vec<usize> = if id == "storm" { let q = &x.stacks[t]; std::iter::once(t).chain(x.around(q.cell, q.side)).collect() } else { vec![t] };
                (l, 0.3 + p.distance_to(z) * 0.018)
            };
            snd::play("magic", 0.9);
            wait(0.4).await;
            if id != "storm" {
                let mut x = bm();
                if x.fast <= 5.0 {
                    let z = x.stacks[t].pos() + v3(0.0, 1.0, 0.0);
                    x.missile(up(1.5), z, far, Shot::Magic(if id == "hush" { rgb(0.7, 0.3, 1.0) } else { rgb(1.0, 0.85, 0.4) }, 0.14));
                }
            }
            wait(far).await;
            for q in hit {
                let d = b().damage(s, q, true, false);
                let mut x = bm();
                let c = x.stacks[q].pos();
                if id == "storm" {
                    x.arc(c + v3(0.0, 9.0, 0.0), c + v3(0.0, 0.8, 0.0), rgb(0.7, 0.85, 1.0));
                }
                x.hurt(q, (roll(d) * a.n / 100).max(1));
                let e = &mut x.stacks[q];
                if e.n > 0 {
                    if id == "hush" {
                        e.hush = 3;
                        e.curse = (e.curse.0.max(30), 2);
                        x.pop(q, "Німота", rgb(0.8, 0.5, 1.0));
                    } else {
                        e.slow = true;
                    }
                }
            }
            snd::play("fire", 0.7);
            wait(0.5).await;
            b().idle(s);
        }
        "barb" => {
            shoot(s, t, a.n as f32 / 100.0).await;
            let mut x = bm();
            let bleed = (x.stacks[s].n * x.stacks[s].u.dmg[0] / 3).max(1);
            let e = &mut x.stacks[t];
            if e.n > 0 && !e.u.is("solid") {
                e.poison = (e.poison.0.max(bleed), 2);
                x.pop(t, &format!("Рана: {bleed} на раунд"), rgb(1.0, 0.5, 0.4));
            }
        }
        "triple" => {
            for _ in 0..3 {
                if b().stacks[t].n > 0 {
                    shoot(s, t, a.n as f32 / 100.0).await;
                    bm().stacks[s].shots += 1;
                }
            }
            bm().stacks[s].shots -= 1;
        }
        "madness" => {
            snd::pitched("magic", 0.8, 0.6);
            let prey = {
                let mut x = bm();
                let z = x.stacks[t].pos();
                x.turn_to(s, z);
                x.anim(s, "Spell_Simple_Shoot", 1.1);
                x.burst(z + v3(0.0, 1.6, 0.0), rgb(0.7, 0.3, 1.0), 40, 0.12, 2.6, 1.0);
                x.pop(t, "Нестяма", rgb(0.8, 0.5, 1.0));
                let q = &x.stacks[t];
                x.around(q.cell, q.side).into_iter().max_by_key(|q| x.stacks[*q].total())
            };
            wait(0.6).await;
            match prey {
                Some(q) => strike(t, q, false).await,
                None => {
                    let d = b().damage(t, t, false, false);
                    bm().hurt(t, (roll(d) / 2).max(1));
                }
            }
            b().idle(s);
        }
        "provoke" => {
            snd::pitched("horn", 0.7, 0.8);
            let mut x = bm();
            x.stacks[s].lure = 2;
            x.stacks[s].guard = true;
            x.burst(up(1.3), rgb(1.0, 0.45, 0.25), 36, 0.13, 4.5, 0.8);
        }
        "brace" => {
            let mut x = bm();
            let q = &mut x.stacks[s];
            (q.stone, q.stone_t) = (q.stone.max(a.n), 2);
            x.pop(s, &format!("Шкода -{}%", a.n), blue);
            snd::play("wood", 0.7);
        }
        "march" => {
            let mut x = bm();
            let q = &mut x.stacks[s];
            q.ap += 2;
            q.slow = false;
            (q.stone, q.stone_t) = (q.stone.max(20), 2);
            snd::play("step", 0.8);
        }
        "warcry" => {
            snd::play("horn", 0.7);
            let mut x = bm();
            x.burst(up(1.3), rgb(1.0, 0.35, 0.15), 36, 0.13, 4.5, 0.8);
            for q in near.into_iter().chain([s]) {
                x.stacks[q].rage = x.stacks[q].rage.max(a.n);
                x.pop(q, &format!("Шкода +{}%", a.n), rgb(1.0, 0.7, 0.4));
            }
        }
        "renew" => {
            snd::play("ok", 0.6);
            let mut x = bm();
            let h = x.stacks[s].full() * a.n / 100;
            x.burst(up(1.0), rgb(0.7, 1.0, 0.8), 40, 0.14, 3.4, 1.0);
            x.restore(s, h);
        }
        _ => {}
    }
    wait(0.35).await;
}
/// Кожен стрілець випускає снаряд у кожну ціль.
fn volley(s: usize, hit: &[usize], high: bool) {
    if b().fast > 5.0 {
        return;
    }
    let mut x = bm();
    let me = &x.stacks[s];
    let look = shot_of(me.u, me.side);
    let t = me.node.get_transform();
    let from: Vec<Vector3> = me.figs.iter().map(crate::moves::muzzle).collect();
    for q in hit {
        let to = x.stacks[*q].pos();
        let fly = 0.32 + t.origin.distance_to(to) * 0.022;
        for a in &from {
            let (p, dur) = if high { (v3(rr(-0.7, 0.7), 0.5, rr(-0.7, 0.7)), rr(0.6, 0.85)) } else { (v3(rr(-0.6, 0.6), 0.9, rr(-0.6, 0.6)), fly * rr(0.92, 1.08)) };
            x.missile(*a, to + p, dur, look);
        }
    }
}
/// Удар навздогін: дві третини звичайної шкоди. Повертає `false`, якщо загін поліг.
async fn chase(q: usize, s: usize) -> bool {
    let to = b().stacks[s].pos();
    let at = {
        let mut x = bm();
        x.stacks[q].snap = true;
        x.turn_to(q, to);
        x.pop(q, "Навздогін!", rgb(1.0, 0.7, 0.4));
        let (nm, t) = crate::moves::blow(x.stacks[q].figs.first(), &x.stacks[q].u.hit, false, 1.5);
        x.anim(q, &nm, 1.5);
        t
    };
    wait(at).await;
    snd::play("blade", 0.7);
    let r = b().damage(q, s, false, true);
    {
        let mut x = bm();
        let n = ((roll(r) as f32 * 0.66) as i32).clamp(1, x.stacks[s].total());
        x.hurt(s, n);
    }
    wait(0.25).await;
    let x = b();
    x.idle(q);
    x.stacks[s].n > 0
}
/// Веде загін шляхом. Його можуть спинити удари навздогін.
async fn walk(s: usize, p: Vec<i32>) {
    if p.len() < 2 {
        return;
    }
    let v = {
        let x = b();
        let u = x.stacks[s].u;
        x.anim(s, &u.walk, 1.0);
        match u.walk.s() {
            "Canter" => 6.6,
            _ if u.beast => 5.4,
            w if w.contains("Zombie") => 2.0,
            "Walk" => 2.4,
            _ => 4.2,
        }
    };
    for (k, c) in p.iter().enumerate().skip(1) {
        let back = b().stab(s, p[k - 1], *c);
        for q in back {
            if !chase(q, s).await {
                bm().stacks[s].cell = p[k - 1];
                return;
            }
            let x = b();
            x.anim(s, &x.stacks[s].u.walk, 1.0);
        }
        let t = {
            let mut x = bm();
            let to = x.c(*c).pos;
            x.turn_to(s, to);
            if x.fast > 5.0 {
                x.stacks[s].node.set_position(to);
                continue;
            }
            let t = x.stacks[s].pos().distance_to(to) / v / x.fast;
            slide(&x.stacks[s].node, "position", to, t);
            t
        };
        if k % 2 == 1 {
            snd::play("step", 0.25);
        }
        rt::sleep(t as f64).await;
    }
    let mut x = bm();
    let end = *p.last().unwrap();
    x.stacks[s].cell = end;
    x.idle(s);
}
async fn melee(a: usize, d: usize) {
    if std::mem::take(&mut bm().stacks[d].spears) {
        bm().pop(d, "Списи!", rgb(1.0, 0.85, 0.5));
        strike(d, a, true).await;
        wait(0.2).await;
        if b().stacks[a].n <= 0 {
            return;
        }
    }
    let wide = {
        let mut x = bm();
        let s = &mut x.stacks[a];
        if std::mem::take(&mut s.sweep) { 0.5 } else if s.has_abil("cleave") { 0.4 } else { 0.0 }
    };
    strike(a, d, false).await;
    if wide > 0.0 {
        let l = {
            let x = b();
            x.around(x.stacks[a].cell, 1 - x.stacks[a].side)
        };
        for q in l.into_iter().filter(|q| *q != d) {
            let r = b().damage(a, q, false, false);
            bm().hurt(q, ((roll(r) as f32 * wide) as i32).max(1));
        }
        wait(0.3).await;
    }
    let answer = {
        let x = b();
        x.stacks[d].n > 0 && x.stacks[a].n > 0 && (x.stacks[d].retal || x.stacks[d].extra > 0) && !x.sly(a)
    };
    if answer {
        {
            let mut x = bm();
            let s = &mut x.stacks[d];
            if s.retal { s.retal = false } else { s.extra -= 1 }
        }
        wait(0.25).await;
        strike(d, a, true).await;
    }
    wait(0.35).await;
}
async fn strike(a: usize, d: usize, back: bool) {
    let (home, to) = {
        let mut x = bm();
        let (pa, pd) = (x.stacks[a].pos(), x.stacks[d].pos());
        x.turn_to(a, pd);
        x.turn_to(d, pa);
        (x.c(x.stacks[a].cell).pos, pd)
    };
    wait(0.16).await;
    let at = {
        let x = b();
        let (nm, t) = crate::moves::blow(x.stacks[a].figs.first(), &x.stacks[a].u.hit, back, 1.15);
        x.anim(a, &nm, 1.15);
        if x.fast <= 5.0 {
            slide(&x.stacks[a].node, "position", home + (to - home).normalized_or_zero() * 0.75, t * 0.6 / x.fast);
        }
        t
    };
    wait(at).await;
    snd::play("blade", 0.7);
    let r = b().damage(a, d, false, back);
    {
        let mut x = bm();
        let mut n = roll(r);
        if a == x.hs && rnd() * 100.0 < g::sk("h_crit") as f32 {
            n *= 2;
            x.pop(a, "Смертельний удар!", rgb(1.0, 0.85, 0.3));
        }
        let n = x.fate(a, d, n).min(x.stacks[d].total());
        x.hurt(d, n);
        x.after_hit(a, d, n, false);
    }
    wait(0.45).await;
    let x = b();
    if x.fast <= 5.0 {
        slide(&x.stacks[a].node, "position", home, 0.25 / x.fast);
    }
    x.idle(a);
}
async fn shoot(a: usize, d: usize, k: f32) {
    shot(a, d, k).await;
    // спритні руки інколи встигають пустити другу стрілу
    let again = {
        let x = b();
        x.stacks[a].u.is("twin") && x.stacks[d].n > 0 && x.stacks[a].shots > 0 && rnd() < 0.25
    };
    if again {
        bm().pop(a, "Другий постріл", rgb(1.0, 0.9, 0.5));
        shot(a, d, k * 0.7).await;
    }
}
async fn shot(a: usize, d: usize, k: f32) {
    let (magic, dur, at) = {
        let mut x = bm();
        let (pa, pd) = (x.stacks[a].pos(), x.stacks[d].pos());
        x.turn_to(a, pd);
        x.stacks[a].shots -= 1;
        if x.stacks[a].side == 0 && !x.def.drill {
            crate::deeds::add("shots", 1);
        }
        let u = x.stacks[a].u;
        x.anim(a, &u.shoot.unwrap(), 1.3);
        (u.magic, 0.32 + pa.distance_to(pd) * 0.022, crate::moves::release(x.stacks[a].figs.first(), 1.3))
    };
    snd::play(if magic { "magic" } else { "bow" }, 0.6);
    wait(at).await;
    volley(a, &[d], false);
    wait(dur).await;
    snd::play("arrow", 0.7);
    let r = b().damage(a, d, true, false);
    {
        let mut x = bm();
        let n = ((roll(r) as f32 * k) as i32).max(1);
        let n = x.fate(a, d, n);
        x.hurt(d, n);
        x.after_hit(a, d, n, true);
    }
    wait(0.6).await;
    b().idle(a);
}
/// Стріла чи ніж героїні; повертає час польоту.
fn hero_shot(s: usize, t: usize, knife: bool) -> f32 {
    let mut x = bm();
    let (a, z) = (x.stacks[s].pos() + v3(0.0, 1.5, 0.0), x.stacks[t].pos() + v3(0.0, 1.0, 0.0));
    let d = 0.25 + a.distance_to(z) * 0.018;
    if x.fast <= 5.0 {
        x.missile(a, z, d, if knife { Shot::Arrow(false) } else { Shot::Magic(rgb(1.0, 0.85, 0.4), 0.07) });
    }
    d
}
/// `t` — загін-ціль, `cell` — гекс; закляття бере те, що йому треба.
async fn cast(s: Id, t: usize, cell: i32) {
    let sp = db::spell(&s);
    let p = spell_power(&s);
    let long = 4 + g::sk("m_time");
    let hs = b().hs;
    let (from, c) = {
        let mut x = bm();
        x.mana -= spell_cost(&s);
        x.casts += 1;
        SUNG.set(SUNG.get() + 1);
        if !x.def.drill {
            crate::deeds::add("casts", 1);
        }
        x.refresh();
        let tp = if sp.target == Kind::Cell { x.c(cell).pos } else { x.stacks[t].pos() };
        x.turn_to(hs, tp);
        x.anim(hs, "Spell_Simple_Shoot", 1.0);
        let h = x.stacks[hs].pos();
        x.pop_at(h + v3(0.0, 2.2, 0.0), &sp.name, sp.col);
        (h + v3(0.0, 1.6, 0.0), tp + v3(0.0, 0.9, 0.0))
    };
    snd::play("magic", 0.8);
    wait(0.45).await;
    let calm = sp.target == Kind::Enemy && b().stacks[t].u.is("calm");
    let turns = if calm { 1 + (long - 1) / 2 } else { long };
    match s.s() {
        "fire" => {
            if b().fast <= 5.0 {
                bm().missile(from, c, 0.6, Shot::Magic(sp.col, 0.24));
            }
            wait(0.6).await;
            snd::play("fire", 1.0);
            let mut x = bm();
            x.burst(c, rgb(1.0, 0.4, 0.08), 46, 0.24, 5.0, 0.9);
            x.blink(c, sp.col);
            let k = x.worn(t);
            x.hurt(t, (p as f32 * k) as i32);
        }
        "bolt" => {
            let hit: Vec<usize> = {
                let x = b();
                let c = x.stacks[t].cell;
                let mut l: Vec<usize> = x.alive(1).into_iter().filter(|q| *q != t).collect();
                l.sort_by_key(|q| dist(x.stacks[*q].cell, c));
                l.truncate(2);
                l.insert(0, t);
                l
            };
            let mut at = c + v3(0.0, 11.0, 0.0);
            for (i, q) in hit.into_iter().enumerate() {
                {
                    let mut x = bm();
                    let to = x.stacks[q].pos() + v3(0.0, 1.0, 0.0);
                    x.arc(at, to, sp.col);
                    x.burst(to, rgb(0.6, 0.75, 1.0), 26, 0.12, 4.5, 0.5);
                    x.blink(to, sp.col);
                    let k = x.worn(q) * if i == 0 { 1.0 } else { 0.5 };
                    x.hurt(q, ((p as f32 * k) as i32).max(1));
                    at = to;
                }
                snd::pitched("fire", 0.9, 1.8);
                wait(0.28).await;
            }
        }
        "frost" => {
            snd::pitched("magic", 0.9, 1.5);
            let mut x = bm();
            x.blink(c, sp.col);
            x.burst(c, rgb(0.6, 0.85, 1.0), 40, 0.14, 3.0, 1.0);
            let k = x.worn(t);
            x.hurt(t, ((p as f32 * k) as i32).max(1));
            let e = &mut x.stacks[t];
            if e.u.boss || calm {
                e.slow = true;
            } else {
                e.frozen = true;
            }
        }
        "wolfcall" => {
            snd::pitched("horn", 0.6, 2.2);
            let mut x = bm();
            x.blink(c, sp.col);
            x.burst(c, rgb(0.75, 0.8, 0.9), 40, 0.2, 3.6, 1.0);
            x.summon("wolves".into(), p, cell);
        }
        "icewall" => {
            snd::pitched("wood", 0.9, 0.7);
            let mut x = bm();
            for i in x.wall_cells(cell) {
                let at = x.c(i).pos;
                x.cells[i as usize].ok = false;
                x.cells[i as usize].tall = 2.4;
                let n = ice_node(at, &mut seeded(i as u64 * 7 + 3));
                x.root.add_child(&n);
                x.burst(at + v3(0.0, 0.8, 0.0), rgb(0.7, 0.9, 1.0), 20, 0.12, 3.0, 0.8);
                x.walls.push((i, p + g::sk("m_time"), n));
            }
        }
        "hop" => {
            let mut x = bm();
            x.burst(c, rgb(0.4, 0.55, 1.0), 40, 0.16, 4.0, 0.8);
            let to = x.c(cell).pos;
            x.stacks[t].cell = cell;
            x.stacks[t].node.set_position(to);
            x.blink(to + v3(0.0, 1.0, 0.0), sp.col);
            x.burst(to + v3(0.0, 0.8, 0.0), rgb(0.4, 0.55, 1.0), 40, 0.16, 4.0, 0.8);
            x.settle_ground();
        }
        "heal" => {
            let mut x = bm();
            x.blink(c, sp.col);
            x.burst(c, rgb(1.0, 0.85, 0.4), 36, 0.13, 3.4, 1.1);
            x.restore(t, p);
        }
        id => {
            let mut x = bm();
            x.blink(c, sp.col);
            x.burst(c, sp.col, 30, 0.14, 2.6, 0.9);
            let e = &mut x.stacks[t];
            let note = match id {
                "curse" => {
                    e.curse = (p, turns);
                    format!("Отримує +{p}% шкоди")
                }
                "fury" => {
                    e.fury = (p, turns);
                    format!("Шкода +{p}%")
                }
                "wind" => {
                    e.wind = (p, turns);
                    e.ap += p;
                    format!("Хід +{p}")
                }
                _ => {
                    (e.stone, e.stone_t) = (p, turns);
                    format!("Шкода -{p}%")
                }
            };
            x.pop(t, &note, sp.col);
            snd::pitched("fire", 0.5, 0.7);
        }
    }
    {
        let mut x = bm();
        // «Крижаний слід» і «Ланцюг рун»
        if ["fire", "bolt", "frost"].contains(&s.s()) && x.stacks[t].n > 0 && rnd() * 100.0 < g::sk("zh_frost") as f32 {
            x.stacks[t].slow = true;
            x.pop(t, "Крижаний слід", rgb(0.6, 0.85, 1.0));
        }
        let v = g::sk("zh_chain");
        let weak = x.alive(0).into_iter().filter(|q| x.stacks[*q].total() < x.stacks[*q].full()).min_by_key(|q| x.stacks[*q].total() * 1000 / x.stacks[*q].full().max(1));
        if let Some(q) = weak.filter(|_| v > 0) {
            x.restore(q, v);
        }
    }
    wait(0.8).await;
    let mut x = bm();
    x.idle(hs);
    x.refresh();
}
/// Автобій: вмикається й вимикається будь-коли.
pub fn toggle_auto() {
    let mut x = bm();
    x.auto = !x.auto;
    x.mode = Mode::Plain;
    let on = x.auto;
    if on && x.player_turn && !x.busy {
        x.handover = true;
        x.acted = true;
    }
    if x.book_open() {
        x.close_book();
    }
    x.refresh();
    drop(x);
    snd::play("click", 0.6);
    toast(if on { "Автобій увімкнено" } else { "Автобій вимкнено: наступний хід твій" });
}
/// Швидкість бою: 1, 2, 4 і знову 1. Запам'ятовується для наступних боїв.
pub fn next_speed() {
    let v = match cfg().bspeed {
        1 => 2,
        2 => 4,
        _ => 1,
    };
    cfg_mut().bspeed = v;
    g::save_cfg();
    let mut x = bm();
    if x.fast <= 5.0 {
        x.fast = v as f32;
    }
    x.refresh();
    drop(x);
    snd::play("click", 0.6);
}

/// Хід суперника (або загону Ярини в автобою перевірок).
async fn think(c: usize) {
    wait(0.35).await;
    let hero = c == b().hs;
    if hero {
        let act = {
            let x = b();
            let hurt = x.stacks[c].total() * 2 < x.stacks[c].full();
            let foe = |r: i32| x.alive(1).into_iter().filter(|q| dist(x.stacks[*q].cell, x.stacks[c].cell) <= r).max_by_key(|q| x.stacks[*q].total());
            g::acts().into_iter().filter(|a| act_wait(&x, a) == 0).find_map(|a| match a.s() {
                "falcon" => foe(99).map(|q| (a, q)),
                "knife" => foe(5).map(|q| (a, q)),
                "m_taras" | "m_iskra" => foe(99).map(|q| (a, q)),
                "m_hnat" => Some((a, c)),
                "c_scout" => foe(99).map(|q| (a, q)),
                "c_war" | "c_guard" | "c_gen" if x.round > 1 => Some((a, c)),
                "m_kvitka" if x.alive(0).into_iter().any(|q| x.stacks[q].total() * 4 < x.stacks[q].full() * 3) => Some((a, c)),
                "m_mriana" if x.round > 1 => x.alive(0).into_iter().filter(|q| *q != c).max_by_key(|q| x.stacks[*q].total()).map(|q| (a, q)),
                "roar" => foe(3).map(|_| (a, c)),
                "breath" if hurt => Some((a, c)),
                "rally" | "circle" | "flag" if x.round > 1 => Some((a, c)),
                _ => None,
            })
        };
        if let Some((a, q)) = act {
            {
                let mut x = bm();
                x.stacks[c].act = Some(a);
            }
            use_abil(c, q).await;
        }
        if b().alive(1).is_empty() {
            return;
        }
        let act = {
            let x = b();
            pet::acts().into_iter().filter(|a| act_wait(&x, a) == 0).find_map(|a| match a.s() {
                "pj_ember" | "pw_bite" | "pg_dive" | "pc_claw" => x.alive(1).into_iter().max_by_key(|q| x.stacks[*q].total()).map(|q| (a, q)),
                "pj_rain" | "pw_pack" => Some((a, c)),
                "pj_blind" | "pw_howl" | "pc_shade" if x.round > 1 => Some((a, c)),
                "pg_roost" if x.alive(0).into_iter().any(|q| x.stacks[q].total() * 4 < x.stacks[q].full() * 3) => Some((a, c)),
                "pc_lives" => x.alive(0).into_iter().filter(|q| *q != c && x.stacks[*q].total() * 5 < x.stacks[*q].full() * 3).max_by_key(|q| x.stacks[*q].full() - x.stacks[*q].total()).map(|q| (a, q)),
                "pg_wing" if x.round > 1 => x.alive(0).into_iter().filter(|q| *q != c).max_by_key(|q| x.stacks[*q].total()).map(|q| (a, q)),
                _ => None,
            })
        };
        if let Some((a, q)) = act {
            pet_act(a, q).await;
        }
        if b().alive(1).is_empty() {
            return;
        }
        while let Some((s, t)) = {
            let x = b();
            let hurt = x.alive(0).into_iter().find(|i| {
                let s = &x.stacks[*i];
                (s.full() - s.total()) as f32 > spell_power("heal") as f32 * 0.9 && (*i == x.hs || s.u.cost > 30)
            });
            let foe = x.alive(1).into_iter().max_by_key(|i| x.stacks[*i].total());
            let arrow = if x.can_cast("bolt") && x.alive(1).len() > 1 { "bolt" } else { "fire" };
            match (hurt, foe) {
                (Some(q), _) if x.can_cast("heal") => Some((Id::new("heal"), q)),
                (_, Some(q)) if x.can_cast("frost") && x.round < 3 && !x.stacks[q].frozen => Some(("frost".into(), q)),
                (_, Some(q)) if x.can_cast(arrow) => Some((Id::new(arrow), q)),
                _ => None,
            }
        } {
            cast(s, t, -1).await;
            if b().alive(1).is_empty() {
                return;
            }
        }
        if b().alive(1).is_empty() {
            return;
        }
    }
    bm().find_reach();
    enum Plan {
        Abil(usize),
        Shoot(usize),
        Melee(usize, Vec<i32>),
        Go(Vec<i32>),
        /// Перейти туди, звідки видно ціль, і вистрілити.
        Hunt(usize, Vec<i32>),
        Stay,
    }
    let plan = {
        let x = b();
        let me = &x.stacks[c];
        // той, хто викликав на себе, забирає увагу ворогів поруч
        let all = x.alive(1 - me.side);
        let lured: Vec<usize> = all.iter().copied().filter(|q| x.stacks[*q].lure > 0 && dist(x.stacks[*q].cell, me.cell) <= 6).collect();
        let foes = if lured.is_empty() { all } else { lured };
        let ready = x.abil_ready(c);
        let near = |r: i32| foes.iter().any(|q| dist(x.stacks[*q].cell, me.cell) <= r);
        let special = me.abil().filter(|_| ready && !hero).and_then(|a| match a.id.s() {
            "provoke" if near(3) => Some(c),
            "coldwave" if near(2) => Some(c),
            "warcry" if near(3) => Some(c),
            "renew" if me.total() * 2 < me.full() => Some(c),
            "strike" | "shadow" | "blink" | "sunder" | "plague" | "execute" | "line" | "madness" | "hush" | "smite" | "storm" | "barb" | "triple" | "daze_near" => {
                foes.iter().copied().filter(|q| x.abil_ok(c, *q)).max_by(|p, q| x.value(c, *p, false).total_cmp(&x.value(c, *q, false)))
            }
            _ => None,
        });
        let route = |to: i32| path_to(to, &x.prev);
        let best = |l: Vec<(usize, i32)>, rg: bool| l.into_iter().map(|q| (x.value(c, q.0, rg), q)).max_by(|a, b| a.0.total_cmp(&b.0)).map(|q| q.1);
        let mend = (me.side == 0 && ready && me.has_abil("mend")).then(|| x.alive(0).into_iter().filter(|q| x.abil_ok(c, *q) && x.stacks[*q].n < x.stacks[*q].n0).max_by_key(|q| x.stacks[*q].full() - x.stacks[*q].total())).flatten();
        if let Some(q) = mend.or(special) {
            Plan::Abil(q)
        } else if x.can_shoot(c) && !foes.is_empty() {
            let fastest = foes.iter().copied().max_by_key(|i| x.stacks[*i].u.spd);
            let crowd = foes.iter().copied().find(|i| !x.around(x.stacks[*i].cell, x.stacks[*i].side).is_empty());
            match (fastest, crowd) {
                (Some(q), _) if me.has_abil("daze") && me.side == 1 && ready && x.round > 1 => Plan::Abil(q),
                (_, Some(q)) if me.has_abil("volley") && ready => Plan::Abil(q),
                _ => best(foes.iter().map(|d| (*d, 0)).collect(), true).map_or(Plan::Stay, |q| Plan::Shoot(q.0)),
            }
        } else if let Some((q, i)) = Some(c)
            .filter(|_| x.can_shoot(c))
            .and_then(|_| (0..x.cells.len() as i32).filter(|i| x.reach[*i as usize] > 0 && x.around(*i, 1 - me.side).is_empty()).filter_map(|i| best(foes.iter().map(|q| (*q, 0)).collect(), true).map(|q| (q.0, i))).min_by_key(|q| x.reach[q.1 as usize]))
        {
            Plan::Hunt(q, route(i))
        } else if let Some((d, spot)) = best(foes.iter().filter_map(|d| x.melee_from(*d).first().map(|s| (*d, *s))).collect(), false) {
            Plan::Melee(d, route(spot))
        } else {
            // підійти ближче до найближчого ворога
            let near = foes.iter().map(|d| x.flood_as(x.stacks[*d].cell, 40, true, me.u.is("fly")).0).filter(|f| f[me.cell as usize] >= 0).min_by_key(|f| f[me.cell as usize]);
            let goal = near.and_then(|f| (0..x.cells.len()).filter(|i| x.reach[*i] >= 0 && f[*i] >= 0).min_by_key(|i| f[*i]));
            match goal {
                Some(i) if i as i32 != me.cell => Plan::Go(route(i as i32)),
                _ => Plan::Stay,
            }
        }
    };
    if std::env::var("AIDBG").is_ok() {
        let x = b();
        let p = match &plan {
            Plan::Abil(q) => format!("abil {q}"),
            Plan::Shoot(q) => format!("shoot {q}"),
            Plan::Melee(q, _) => format!("melee {q}"),
            Plan::Hunt(q, _) => format!("hunt {q}"),
            Plan::Go(p) => format!("go {}", p.len()),
            Plan::Stay => "stay".into(),
        };
        godot_print!("r{} {} side{} n{} cell{} {p}", x.round, x.stacks[c].id, x.stacks[c].side, x.stacks[c].n, x.stacks[c].cell);
    }
    // коротке власне вміння перед ударом
    if matches!(plan, Plan::Melee(..) | Plan::Shoot(_) | Plan::Hunt(..)) && !hero {
        let own = {
            let x = b();
            x.abil_ready(c) && ["frenzy", "sweep", "brace", "march"].contains(&x.stacks[c].abil().unwrap().id.s())
        };
        if own {
            use_abil(c, c).await;
        }
    }
    match plan {
        Plan::Abil(q) => use_abil(c, q).await,
        Plan::Shoot(q) => shoot(c, q, 1.0).await,
        Plan::Melee(q, p) => {
            walk(c, p).await;
            if b().stacks[c].n > 0 {
                melee(c, q).await;
            }
        }
        Plan::Hunt(q, p) => {
            walk(c, p).await;
            // дорогою могли вдарити навздогін
            let ok = b().stacks[c].n > 0 && b().can_shoot(c) && b().stacks[q].n > 0;
            if ok {
                shoot(c, q, 1.0).await;
            }
        }
        Plan::Go(p) => {
            walk(c, p).await;
            wait(0.15).await;
        }
        Plan::Stay => {
            bm().stacks[c].guard = true;
            wait(0.15).await;
        }
    }
}

// ---------- керування ----------
/// Дотик по клітинці: показати, підтвердити або вийти з вибору цілі.
fn tap_at(p: Vector2) {
    if !bm().tap(p) {
        snd::play("click", 0.35);
        return;
    }
    let (none, plain) = (b().intent() == Intent::None, b().mode == Mode::Plain);
    if none && !plain {
        let mut x = bm();
        x.mode = Mode::Plain;
        x.aim();
        x.refresh();
    } else {
        confirm();
    }
}
/// Сенсорний екран: один палець вибирає або тягне поле, два наближають і повертають камеру.
fn touch(e: &Gd<InputEvent>) -> bool {
    if let Ok(t) = e.clone().try_cast::<InputEventScreenTouch>() {
        let (i, p) = (t.get_index(), t.get_position());
        if t.is_pressed() {
            let mut x = bm();
            x.fingers.retain(|f| f.0 != i);
            x.fingers.push((i, p, false));
            if x.fingers.len() > 1 {
                x.fingers.iter_mut().for_each(|f| f.2 = true);
            }
            return true;
        }
        let tap = {
            let mut x = bm();
            let k = x.fingers.iter().position(|f| f.0 == i);
            k.map(|k| x.fingers.remove(k)).is_some_and(|f| !f.2) && !t.is_canceled()
        };
        if tap && !b().book_open() && free_turn() {
            tap_at(p);
        }
        return true;
    }
    if let Ok(d) = e.clone().try_cast::<InputEventScreenDrag>() {
        let (i, p) = (d.get_index(), d.get_position());
        let mut x = bm();
        let Some(k) = x.fingers.iter().position(|f| f.0 == i) else { return true };
        let was = x.fingers[k].1;
        if !x.fingers[k].2 && was.distance_to(p) < 14.0 {
            return true;
        }
        x.fingers[k].2 = true;
        x.fingers[k].1 = p;
        return true;
    }
    // миша, яку рушій сам робить із дотику, полю бою не потрібна
    e.get_device() == -1 && (e.clone().try_cast::<InputEventMouseButton>().is_ok() || e.clone().try_cast::<InputEventMouseMotion>().is_ok())
}
pub fn input(e: &Gd<InputEvent>) {
    if screens::busy() {
        return;
    }
    if touch(e) {
        return;
    }
    let click = e.clone().try_cast::<InputEventMouseButton>().ok();
    if let Ok(m) = e.clone().try_cast::<InputEventMouseMotion>() {
        let mut x = bm();
        if x.player_turn && !x.busy && !x.book_open() {
            x.pick(m.get_position());
        }
        return;
    }
    // курок шле десятки подій за натиск: рахується лише мить, коли його втиснуто
    if let Ok(m) = e.clone().try_cast::<InputEventJoypadMotion>() {
        let k = match m.get_axis() {
            godot::global::JoyAxis::TRIGGER_LEFT => 0,
            godot::global::JoyAxis::TRIGGER_RIGHT => 1,
            _ => return,
        };
        let was = TRIG.with(|t| t.get()[k]);
        let now = m.get_axis_value() > if was { 0.25 } else { 0.5 };
        TRIG.with(|t| {
            let mut v = t.get();
            v[k] = now;
            t.set(v);
        });
        if was || !now {
            return;
        }
    }
    let hit = |a: &str| e.is_action_pressed(a);
    if b().book_open() {
        if hit("b_back") || hit("b_book") || hit("b_pet") {
            bm().close_book();
        }
        return;
    }
    if hit("b_auto") {
        toggle_auto();
        return;
    }
    if hit("b_speed") {
        next_speed();
        return;
    }
    let mode = b().mode;
    if hit("pause") && mode == Mode::Plain {
        rt::spawn(async {
            game::pause(false).await;
        });
        return;
    }
    if !free_turn() {
        return;
    }
    if hit("b_back") && mode != Mode::Plain {
        let mut x = bm();
        x.mode = Mode::Plain;
        snd::play("close", 0.5);
        x.aim();
        x.refresh();
    } else if hit("b_ok") {
        if let Some(m) = click {
            // Steam Deck може віддавати дотик як клацання миші: тоді курсор щойно перескочив під палець
            let jump = inp::deck() && {
                let mut x = bm();
                x.pick(m.get_position());
                Time::singleton().get_ticks_msec() - x.leapt < 180 || x.tapped >= 0
            };
            if jump {
                tap_at(m.get_position());
                return;
            }
            bm().pick(m.get_position());
        }
        confirm();
    } else if hit("b_book") {
        do_book();
    } else if hit("b_pet") {
        do_pet();
    } else if hit("b_wait") {
        do_wait();
    } else if hit("b_def") {
        do_guard();
    } else if hit("b_abil") {
        do_abil();
    } else if hit("b_info") {
        let (id, n, foe) = {
            let x = b();
            let s = &x.stacks[x.target().unwrap_or(x.me())];
            (s.id, s.n, s.side == 1)
        };
        rt::spawn(screens::inspect(id, n, foe));
    } else if hit("b_side") {
        let mut x = bm();
        x.side_i += 1;
        x.mouse = None;
        x.aim();
    }
}
impl Battle {
    /// Для перевірок: закляття знову доступні.
    pub fn renew(&mut self) {
        self.casts = 0;
    }
}
/// Чекає кінця бою.
pub async fn outcome() -> Outcome {
    rt::until(|| b().done.is_some()).await;
    b().done.clone().unwrap()
}
