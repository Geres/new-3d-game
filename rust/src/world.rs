//! Земля та її наповнення: світло, доба, ліс, будинки, мешканці, місця боїв, скрині.
use crate::art::{self, Part, merged, part};
use crate::db::{self, Held, Id, LandDef, Look, Map, db};
use crate::g::{self, g, gm, toast};
use crate::terrain::{Land, Terrain, WATER, on, y};
use crate::ui::{bar, dock, outline, title, vb};
use crate::util::*;
use crate::rt;
use godot::classes::base_material_3d::{BillboardMode, Flags, TextureParam, Transparency};
use godot::classes::control::{GrowDirection, LayoutPreset};
use godot::classes::environment::{AmbientSource, ToneMapper};
use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::light_3d::Param;
use godot::classes::particle_process_material::{EmissionShape, Parameter};
use godot::classes::*;
use godot::prelude::*;
use std::cell::{Ref, RefCell, RefMut};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

/// Тестова збірка: у скринях удесятеро більше золота.
const CAMPS: [[f32; 2]; 2] = [[30.0, 66.0], [6.0, -76.0]];

/// Що станеться, коли Ярина скористається місцем.
#[derive(Clone)]
pub enum Act {
    Elder,
    Recruiter,
    Seller,
    Drill,
    Pylyp,
    Horytsvita,
    Odarka,
    Solomia,
    /// Чаша вартового вогню.
    Bowl(usize),
    /// Вогнище Першої застави: останнє рішення.
    Hearth,
    /// Управитель Сьомої застави.
    Keeper,
    /// Далекі терени: оселя, святилище, криниця.
    Hamlet(usize),
    Shrine(usize),
    Well(usize),
    /// Дзвін Драговини.
    Bell(usize),
    /// Камінь, що співає мелодію.
    Tune,
    /// Дошка полювань.
    Board,
    /// Стіл для гри в кості.
    Dice,
    /// Скриня для проби вбрання та кравчиня для звірів.
    Trial,
    Tailor,
    /// Гніздо з малятами: вибір помічника.
    Nest,
    /// Вівтар: дар на вибір.
    Altar(usize),
    /// Побічне завдання: розмова та місце пошуку.
    Side(usize),
    Spot(usize, usize),
    Camp,
    Chest,
    Lens(usize),
    Gate(&'static str),
    Sign(&'static str, &'static str),
    Box { key: Id, gold: i32, items: Vec<Id>, gems: i32, node: Gd<Node3D>, need: Option<&'static str> },
    School(usize),
    Find(usize, Id),
    Stone(usize),
    /// Людина великої історії та річ, яку треба оглянути.
    Tale(usize),
    Pick(usize),
}
#[derive(Clone)]
pub struct Use {
    pub act: Act,
    pub pos: Vector3,
    pub r: f32,
    pub label: String,
}
pub struct Site {
    pub pos: Vector3,
    pub yaw: f32,
    pub r: f32,
    pub node: Gd<Node3D>,
    pub live: bool,
    /// Чи вже стоять постаті ворогів.
    pub filled: bool,
}
struct Muster {
    pos: Vector3,
    yaw: f32,
    r: f32,
}
/// Смужка завантаження.
pub struct Loader {
    pub node: Gd<Control>,
    bar: Gd<ProgressBar>,
    text: Gd<Label>,
    /// Відсотки й скільки ще чекати.
    eta: Gd<Label>,
    began: std::time::Instant,
    key: String,
    /// Скільки це саме завантаження тривало минулого разу.
    was: Option<f32>,
}
const TIMES: &str = "user://loads.json";
fn times() -> std::collections::BTreeMap<String, f32> {
    serde_json::from_str(&FileAccess::get_file_as_string(TIMES).to_string()).unwrap_or_default()
}
impl Loader {
    pub fn new(mut node: Gd<Control>, t: &str) -> Self {
        let mut v = vb(10);
        node.add_child(&v);
        let mut text = title(t, 28, crate::ui::GOLD);
        outline(&mut text, 6);
        v.add_child(&text);
        let b = bar(0.0, 1.0, rgb(0.85, 0.5, 0.2), 520.0, 14.0);
        v.add_child(&b);
        let mut eta = crate::ui::label("0 %", 19, crate::ui::TEXT);
        outline(&mut eta, 5);
        v.add_child(&eta);
        dock(&v, LayoutPreset::BOTTOM_LEFT, 60);
        v.set_v_grow_direction(GrowDirection::BEGIN);
        let key = g::g().land.to_string();
        let was = if FileAccess::file_exists(TIMES) { times().get(&key).copied() } else { None };
        Loader { node, bar: b, text, eta, began: std::time::Instant::now(), key, was }
    }
    /// Запам'ятовує тривалість, щоб наступного разу чесно сказати, скільки чекати.
    pub fn done(&self) {
        let mut l = if FileAccess::file_exists(TIMES) { times() } else { Default::default() };
        l.insert(self.key.clone(), self.began.elapsed().as_secs_f32());
        if let Some(mut f) = FileAccess::open(TIMES, file_access::ModeFlags::WRITE) {
            f.store_string(&serde_json::to_string(&l).unwrap_or_default());
        }
        self.node.clone().queue_free();
    }
    pub async fn step(&self, p: f32, t: &str) {
        self.bar.clone().set_value(p as f64);
        self.text.clone().set_text(t);
        let t0 = self.began.elapsed().as_secs_f32();
        let left = match self.was {
            Some(w) => w - t0,
            None if p > 0.2 => t0 / p * (1.0 - p),
            None => 0.0,
        };
        let left = if left >= 1.0 { format!(", лишилося близько {} с", left.ceil()) } else { String::new() };
        self.eta.clone().set_text(&format!("{:.0} %{left}", p * 100.0));
        if crate::game::auto() == Some("mem") {
            let m = std::fs::read_to_string("/proc/self/statm").unwrap_or_default();
            godot_print!("mem {} MB before «{t}»", m.split(' ').nth(1).and_then(|x| x.parse::<usize>().ok()).unwrap_or(0) / 256);
        }
        rt::frames(2).await;
    }
}

pub type MeshPart = (Gd<Mesh>, Transform3D);
pub struct World {
    pub land: Land,
    pub def: &'static LandDef,
    pub root: Gd<Node3D>,
    pub t: Rc<Terrain>,
    pub rng: Gd<RandomNumberGenerator>,
    pub uses: Vec<Use>,
    pub sites: Map<Site>,
    pub env: Gd<Environment>,
    pub sky: crate::sky::Sky,
    pub sun: Gd<DirectionalLight3D>,
    shaded: (i32, f32),
    /// Стовпи світла над цілями завдань.
    beams: std::collections::HashMap<(i32, i32, Aim, bool), Gd<Node3D>>,
    beam_in: f32,
    pub body: Gd<StaticBody3D>,
    pub grass: Gd<Node3D>,
    pub chest: Option<Gd<Node3D>>,
    /// Перешкоди для гексів: x, z, радіус.
    pub blockers: Vec<[f32; 3]>,
    /// Мешканці, що ходять і працюють, і ті, з ким розмовляють.
    pub souls: Vec<crate::life::Soul>,
    pub hosts: Vec<crate::life::Host>,
    pub hour: f32,
    /// Скільки ще мовчать перехожі.
    pub gab: f32,
    pub night: crate::night::Night,
    pub critters: crate::critters::Critters,
    /// Кому вже призначено межу видимості й скільки було вузлів.
    tamed: (std::collections::HashSet<InstanceId>, i32),
    pub crypt: Option<crate::crypt::Crypt>,
    pub snow: Option<crate::snow::Snow>,
    pub bog: Option<crate::bog::Bog>,
    pub sand: Option<crate::sand::Sand>,
    /// Люди й речі великої історії.
    pub tale: crate::tale::Cast,
    pub wild: Option<crate::wild::Wild>,
    /// Будівлі застави: що вже стоїть і якого рівня.
    pub keep: HashMap<Id, (i32, Gd<Node3D>, Vec<Gd<CollisionShape3D>>)>,
    /// Мешканці з завданнями: супутники звідси йдуть.
    folk: HashMap<usize, Gd<Node3D>>,
    /// Знаки побічних завдань: номер завдання й місця.
    sides: HashMap<(usize, usize), (Gd<Node3D>, Gd<MeshInstance3D>)>,
    stones: Vec<Gd<MeshInstance3D>>,
    nest: Option<Gd<Node3D>>,
    pub glows: HashMap<Id, Gd<MeshInstance3D>>,
    pub stream: crate::far::Stream,
    finds: HashMap<usize, (Gd<MeshInstance3D>, Gd<MeshInstance3D>)>,
    map: Option<Gd<Texture2D>>,
    light_in: f32,
    age_in: f32,
    was_night: bool,
}
thread_local!(static W: &'static RefCell<Option<World>> = Box::leak(Box::new(RefCell::new(None))));
/// Що саме чекає в місці, куди веде завдання.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Aim {
    Talk,
    Item,
    Foe,
    /// Тут можна взяти нове завдання.
    Take,
    /// Тут здають виконане.
    Give,
    /// Сюди доведеться вернутися, коли завдання буде виконано: лише на карті.
    Later,
}
impl Aim {
    pub fn icon(self) -> &'static str {
        match self {
            Aim::Talk => "award",
            Aim::Item => "star",
            Aim::Foe => "swords",
            Aim::Take => "q_take",
            Aim::Give | Aim::Later => "q_give",
        }
    }
}
pub struct Goal {
    pub pos: Vector3,
    pub aim: Aim,
    /// Головна історія чи побічне завдання.
    pub main: bool,
    /// Ворожий загін, якщо треба битися.
    pub site: Option<Id>,
}
/// Головні цілі золоті, побічні блакитні, ворог завдання додає червоного.
pub fn aim_col(a: Aim, main: bool) -> Color {
    match (a, main) {
        (Aim::Foe, true) => rgb(1.0, 0.5, 0.16),
        (Aim::Foe, false) => rgb(1.0, 0.36, 0.62),
        (_, true) => crate::ui::GOLD,
        (Aim::Give, false) => rgb(0.45, 0.95, 0.4),
        (Aim::Later, false) => rgb(0.42, 0.6, 0.4),
        (_, false) => rgb(0.42, 0.82, 1.0),
    }
}
pub fn ready() -> bool {
    W.with(|w| w.borrow().is_some())
}
#[track_caller]
pub fn w() -> Ref<'static, World> {
    Ref::map(W.with(|w| *w).borrow(), |w| w.as_ref().expect("світу ще немає"))
}
#[track_caller]
pub fn wm() -> RefMut<'static, World> {
    RefMut::map(W.with(|w| *w).borrow_mut(), |w| w.as_mut().expect("світу ще немає"))
}
/// Світ, якщо його зараз ніхто не тримає.
pub fn try_wm() -> Result<RefMut<'static, World>, ()> {
    let w = W.with(|w| *w).try_borrow_mut().map_err(|_| ())?;
    RefMut::filter_map(w, |w| w.as_mut()).map_err(|_| ())
}
/// Тіні слухаються камери бою; якщо світ саме зайнятий, вистачить і наступного кадру.
pub fn shade(far: f32) {
    W.with(|w| {
        if let Ok(mut w) = w.try_borrow_mut()
            && let Some(w) = w.as_mut()
        {
            w.shade(far);
        }
    });
}
pub fn put(x: Option<World>) {
    if let Some(o) = W.with(|w| std::mem::replace(&mut *w.borrow_mut(), x)) {
        kill(Some(o.root));
    }
}

pub fn wardrobe(s: &str) -> Vec<Id> {
    s.split_whitespace().map(Id::new).collect()
}
/// Мешканець: тіло, зачіска через пробіл, колір волосся.
pub fn folk(body: &str, hair: &str, c: Color) -> Look {
    Look { body: Some(body.into()), hair: wardrobe(hair), hair_col: Some(c), ..Look::default() }
}
pub fn noble(hair: &str, c: Color) -> Look {
    Look { parts: wardrobe("Male_Noble_Body Male_Noble_Arms Male_Noble_Legs Male_Noble_Feet"), hide: wardrobe("Guards"), ..folk("Male_Noble", hair, c) }
}
pub fn held(model: &str, scale: f32) -> Option<Held> {
    Some(Held { model: model.into(), pos: v3(0.0, 0.09, 0.02), rot: v3(90.0, 0.0, 0.0), scale })
}

/// Дрібна річ, яку треба знайти: з чого складена і якого кольору її світло.
pub fn trinket(look: &str) -> (Vec<Part>, Color) {
    match look {
        "bell" => (vec![part("nature/Rock_Medium_2", xf(0.0, 0.0, 0.0, 30.0, 0.24)), part("props/Coin_Pile", xf(0.1, 0.12, 0.0, 0.0, 2.2))], rgb(1.0, 0.7, 0.35)),
        "reed" => (vec![part("nature/Grass_Wispy_Tall", xf(0.0, 0.0, 0.0, 0.0, 1.3)), part("nature/Flower_4_Group", xf(0.2, 0.0, 0.1, 60.0, 0.45))], rgb(0.6, 1.0, 0.55)),
        "bag" => (vec![part("props/Pouch_Large", xf(0.0, 0.0, 0.0, 40.0, 1.7))], rgb(1.0, 0.85, 0.4)),
        "blue" => (vec![part("props/Potion_1", xf(0.0, 0.0, 0.0, 0.0, 2.2))], rgb(0.4, 0.6, 1.0)),
        "gold" => (vec![part("props/Coin_Pile_2", xf(0.0, 0.0, 0.0, 0.0, 2.0))], rgb(1.0, 0.85, 0.35)),
        "ember" => (vec![part("nature/Pebble_Round_2", xf(0.0, 0.05, 0.0, 0.0, 1.6))], rgb(1.0, 0.45, 0.15)),
        "track" => (vec![part("nature/Pebble_Round_2", xf(0.0, 0.02, 0.0, 0.0, 0.9)), part("nature/Pebble_Round_1", xf(0.45, 0.02, 0.35, 40.0, 0.8)), part("nature/Pebble_Round_3", xf(-0.4, 0.02, 0.4, 90.0, 0.8))], rgb(1.0, 0.5, 0.25)),
        "relic" => (vec![part("props/Stool", xf(0.0, 0.0, 0.0, 0.0, 1.0)), part("props/Coin_Pile", xf(0.0, 0.5, 0.0, 0.0, 1.6))], rgb(1.0, 0.4, 0.6)),
        _ => (vec![part("props/Scroll_1", xf(0.0, 0.05, 0.0, 30.0, 1.6))], rgb(1.0, 0.95, 0.7)),
    }
}
/// Торби й прапорці з часом з'являються знову, решта знахідок одна на гру.
pub fn loot(kind: &str) -> bool {
    kind == "sack" || kind == "flag"
}
/// Прапорець лідерства: держак із золотим вістрям і полотнище, що завмерло на вітрі.
fn flag() -> Gd<MeshInstance3D> {
    let m = BANNER.with(|f| f.borrow_mut().get_or_insert_with(sew).clone());
    mi_at(&m, Vector3::ZERO)
}
fn sew() -> Gd<ArrayMesh> {
    let mut out = ArrayMesh::new_gd();
    let mut put = |l: Vec<(Gd<Mesh>, Transform3D)>, m: Gd<StandardMaterial3D>| {
        let mut st = SurfaceTool::new_gd();
        for (q, t) in l {
            st.append_from(&q, 0, t);
        }
        st.set_material(&m);
        out = st.commit_ex().existing(&out).done().unwrap();
    };
    let rod = |a: f32, b: f32, h: f32, y: f32| {
        let mut c = CylinderMesh::new_gd();
        c.set_top_radius(a);
        c.set_bottom_radius(b);
        c.set_height(h);
        c.set_radial_segments(8);
        c.set_rings(1);
        (c.upcast::<Mesh>(), xform(Basis::IDENTITY, v3(0.0, y, 0.0)))
    };
    put(vec![rod(0.028, 0.035, 1.9, 0.95)], mat(rgb(0.36, 0.23, 0.13), 0.9, 0.0, 0.0));
    put(vec![rod(0.0, 0.06, 0.2, 1.99), rod(0.045, 0.045, 0.05, 1.86), rod(0.045, 0.045, 0.05, 1.2)], mat(rgb(1.0, 0.75, 0.3), 0.35, 0.6, 0.15));
    art::cloth(Some(out), v3(0.03, 1.83, 0.0), 0.95, 0.6, 0.28, rgb(0.72, 0.08, 0.06), 0.11)
}

impl World {
    /// Створює землю й усе на ній. Поки йде завантаження, `ld` показує поступ.
    pub async fn build(id: Id, mut host: Gd<Node>, ld: &Loader) -> World {
        let land = Land::of(&id);
        // правда відкрита: вісім земель показують справжнє обличчя; після кінця вони живі
        crate::wild::face(if crate::tale::changed(&id) { 1 } else if crate::tale::healed() { 2 } else { 0 });
        let mut root = node3();
        host.add_child(&root);
        let t = Terrain::build(land, &mut root);
        let body = StaticBody3D::new_alloc();
        root.add_child(&body);
        let grass = node3();
        root.add_child(&grass);
        let seed = match land {
            Land::Home => 77,
            Land::City => 31,
            Land::Crypt => 9,
            Land::Snow => 53,
            Land::Bog => 88,
            Land::Sand => 64,
            Land::Wild(k) => 200 + k as u64,
        };
        let mut w = World {
            land,
            def: &db().lands[&id],
            t,
            rng: seeded(seed),
            uses: vec![],
            sites: Map::new(),
            env: Environment::new_gd(),
            sky: crate::sky::Sky::new(land),
            sun: DirectionalLight3D::new_alloc(),
            shaded: (-1, 0.0),
            beams: Default::default(),
            beam_in: 0.0,
            body,
            grass,
            chest: None,
            blockers: vec![],
            souls: vec![],
            hosts: vec![],
            hour: -1.0,
            gab: 4.0,
            night: Default::default(),
            critters: Default::default(),
            tamed: Default::default(),
            crypt: None,
            snow: None,
            bog: None,
            sand: None,
            tale: Default::default(),
            wild: None,
            keep: HashMap::new(),
            folk: HashMap::new(),
            sides: HashMap::new(),
            stones: vec![],
            nest: None,
            glows: HashMap::new(),
            stream: Default::default(),
            finds: HashMap::new(),
            map: None,
            light_in: 0.0,
            age_in: 0.0,
            was_night: g::night(),
            root,
        };
        match land {
            Land::Home => w.build_home(ld).await,
            Land::City => w.build_city(ld).await,
            Land::Crypt => w.build_crypt(ld).await,
            Land::Snow => w.build_snow(ld).await,
            Land::Bog => w.build_bog(ld).await,
            Land::Sand => w.build_sand(ld).await,
            Land::Wild(_) => w.build_wild(ld).await,
        }
        if !land.wild() && w.def.wild.is_some() {
            w.outskirts();
        }
        w.side_folk();
        ld.step(0.86, "Обживаю далекі терени").await;
        w.build_far().await;
        ld.step(0.9, "Саджу далекі ліси").await;
        w.far_wood();
        if !land.wild() {
            w.wake();
        }
        w.boxes();
        // бої нових земель дописує сюжет: чого ще немає в таблиці, те не стоїть
        for s in w.def.sites.iter().filter(|s| db().battles.contains_key(&s.id)) {
            w.site(s.id, s.x, s.z, s.yaw);
        }
        w.board();
        w.gamer();
        w.nest();
        w.side_state();
        w.signs();
        w.cast();
        ld.step(0.95, "Сідлаю коня").await;
        let at = v3(g().pos[0], 0.0, g().pos[1]);
        w.follow(at, true);
        w
    }

    pub fn add<T: Inherits<Node> + GodotClass>(&mut self, n: &Gd<T>) {
        self.root.add_child(&n.clone().upcast::<Node>());
    }
    /// Дрібне здалеку не малюється: межа росте разом із розміром речі, будинки й скелі видно завжди.
    pub fn tame(&mut self) {
        let n = self.root.get_child_count();
        if n == self.tamed.1 {
            return;
        }
        self.tamed.1 = n;
        let k = [0.7, 1.0, 1.25][g::cfg().look()] * if matches!(self.land.base(), Land::Snow | Land::Bog) { 0.8 } else { 1.0 };
        for c in self.root.get_children().iter_shared() {
            if self.tamed.0.insert(c.instance_id()) {
                tame(&c, k);
            }
        }
        if self.tamed.0.len() > n as usize * 2 + 2000 {
            self.tamed.0 = self.root.get_children().iter_shared().map(|c| c.instance_id()).collect();
        }
    }
    pub fn rr(&mut self, a: f32, b: f32) -> f32 {
        self.rng.randf_range(a, b)
    }
    pub fn spot(&mut self, act: Act, x: f32, z: f32, r: f32, label: &str) {
        self.uses.push(Use { act, pos: on(x, z), r, label: label.into() });
    }

    // ---------- перебіг гри ----------
    /// Куди відійти від межі бою.
    pub fn retreat(&self, id: &str, from: Vector3) -> Vector3 {
        let s = &self.sites[id];
        let mut o = from - s.pos;
        o.y = 0.0;
        let p = s.pos + o.normalized_or_zero() * (s.r + 3.0);
        if id == "bridge" && p.z > -31.0 && (p.x - 18.0).abs() < 9.0 {
            return v3(18.0, 1.7, -27.0);
        }
        on(p.x, p.z) + v3(0.0, 0.2, 0.0)
    }
    /// Позначки завдань для компаса й карти.
    pub fn marks(&self) -> Vec<Vector3> {
        if crate::tale::quest().is_some() {
            return vec![];
        }
        let s = g();
        let one = |x: f32, z: f32| vec![v3(x, 0.0, z)];
        if self.land == Land::Sand {
            return match s.sand {
                0 | 1 => one(-22.0, 60.0),
                3 => one(58.0, -4.0),
                4 => one(0.0, -28.0),
                5 => one(0.0, -106.0),
                _ => vec![],
            };
        }
        // пройдену землю лишають через дальню браму
        let out = self.def.wild.as_ref().map_or([0.0; 2], |q| q.gate_out);
        if self.land == Land::Bog && s.bog >= 6 && s.sand == 0 {
            return one(out[0], out[1]);
        }
        if self.land == Land::Bog {
            return match s.bog {
                0 | 1 | 5 => one(-22.5, 59.0),
                3 => one(56.0, -4.0),
                _ => vec![],
            };
        }
        if self.land == Land::Snow && s.snow >= 6 && s.bog == 0 {
            return one(out[0], out[1]);
        }
        match (self.land, s.stage, s.city, s.snow) {
            (Land::Home, 0 | 3, ..) => one(-29.0, 26.0),
            (Land::Home, 1, ..) => one(-18.6, 26.0),
            (Land::Home, 4, ..) => one(out[0], out[1]),
            (Land::City, _, 0 | 1 | 5, _) => one(-3.5, 71.0),
            (Land::City, _, 3, _) => one(31.0, -32.0),
            (Land::City, _, 6, _) => one(out[0], out[1]),
            (Land::Snow, _, _, 0 | 1 | 5) => one(-22.0, 58.0),
            (Land::Snow, _, _, 3) => one(58.0, -4.0),
            _ => vec![],
        }
    }
    /// Усе, куди кличуть завдання: з ким говорити, що знайти, кого здолати.
    pub fn goals(&self) -> Vec<Goal> {
        let s = g();
        let mut l: Vec<Goal> = vec![];
        // головна історія: загони, яких треба здолати
        let foes: &[&str] = match self.land {
            Land::Home if s.stage == 2 => &["farm", "bridge", "fort"],
            Land::City if s.city == 2 => &["c_gate", "c_stairs"],
            Land::City if s.city == 4 => &["c_lady"],
            Land::Crypt => &["c_crypt"],
            Land::Snow if s.snow == 2 => &["s_pass", "s_lake"],
            Land::Snow if s.snow == 4 => &["s_wall"],
            Land::Bog if s.bog == 2 => &["b_dam", "b_nest"],
            Land::Bog if s.bog == 4 => &["b_heart"],
            Land::Sand if s.sand == 2 => &["d_salt", "d_glass"],
            Land::Sand if s.sand == 4 => &["d_gate"],
            _ => &[],
        };
        let foes = if crate::tale::quest().is_some() { &[] } else { foes };
        for id in foes.iter().map(|q| Id::new(q)).filter(|q| !g::won(q)) {
            l.extend(self.sites.get(&id).map(|q| Goal { pos: q.pos, aim: Aim::Foe, main: true, site: Some(id) }));
        }
        // а також розмови, загадки й портали
        let puzzle = matches!((self.land, s.stage, s.city, s.snow, s.bog, s.sand), (Land::Sand, _, _, _, _, 3 | 5) | (Land::Bog, _, _, _, 3, _) | (Land::City, _, 3 | 6, ..) | (Land::Snow, _, _, 3 | 6, _, _)) || self.land == Land::Home && s.stage >= 4 || self.land == Land::Bog && s.bog >= 6;
        // «Повернися до…»: головну справу теж здають
        let back = g::quest().1.starts_with("Повернися");
        if !(self.land == Land::Sand && s.sand == 4) {
            l.extend(self.marks().into_iter().map(|pos| Goal { pos, aim: if puzzle { Aim::Item } else if back { Aim::Give } else { Aim::Talk }, main: true, site: None }));
        }
        l.extend(crate::tale::goals(self));
        // побічні: узяті завдання ведуть до речей і ворогів, нові лише кличуть до розмови
        for (i, d) in db().side.iter().enumerate().filter(|(_, d)| d.land == *self.land.id()) {
            // де взяти, де здати: людина на місці або дошка полювань
            let home = if d.hunt.is_some() { self.uses.iter().find(|u| matches!(u.act, Act::Board)).map(|u| u.pos) } else { d.by.is_none().then(|| v3(d.x, 0.0, d.z)) };
            let ready = g::side_ready(d);
            let sign = match g::side_state(&d.id) {
                0 if d.hunt.is_none() && g::side_open(d) => Some(Aim::Take),
                1 if ready => Some(Aim::Give),
                1 => Some(Aim::Later),
                _ => None,
            };
            if let (Some(aim), Some(pos)) = (sign, home) {
                l.push(Goal { pos, aim, main: false, site: None });
            }
            if g::side_state(&d.id) != 1 || ready {
                continue;
            }
            let mut put = |pos: Vector3, aim: Aim, site: Option<Id>| l.push(Goal { pos, aim, main: false, site });
            if d.trail && !g::trail_done(d) {
                if let Some(q) = d.spots.get(g::trail(d)) {
                    put(v3(q.x, 0.0, q.z), Aim::Item, None);
                }
                continue;
            }
            if !d.trail {
                for (_, q) in d.spots.iter().enumerate().filter(|(k, _)| self.sides.contains_key(&(i, *k)) && !g::found(&format!("{}_{k}", d.id))) {
                    put(v3(q.x, 0.0, q.z), Aim::Item, None);
                }
            }
            if let Some(b) = d.battle.filter(|b| !g::won(b))
                && let Some(q) = self.sites.get(&b)
            {
                put(q.pos, Aim::Foe, Some(b));
            }
        }
        l
    }
    /// Стовпи світла над цілями: ставить нові й прибирає досягнуті.
    pub fn beacons(&mut self) {
        let want: Vec<(i32, i32, Aim, bool)> = self.goals().into_iter().filter(|q| q.aim != Aim::Later).map(|q| (q.pos.x.round() as i32, q.pos.z.round() as i32, q.aim, q.main)).collect();
        let old: Vec<_> = self.beams.keys().filter(|k| !want.contains(k)).copied().collect();
        for k in old {
            kill(self.beams.remove(&k));
        }
        for k in want {
            if self.beams.contains_key(&k) {
                continue;
            }
            let c = aim_col(k.2, k.3);
            let mut n = node3();
            n.set_position(on(k.0 as f32, k.1 as f32));
            // над людьми світиться лише знак, без стовпа
            let person = matches!(k.2, Aim::Take | Aim::Give | Aim::Talk);
            let mut m = CylinderMesh::new_gd();
            m.set_top_radius(0.55);
            m.set_bottom_radius(0.55);
            m.set_height(26.0);
            m.set_radial_segments(16);
            m.set_rings(1);
            m.set_cap_top(false);
            m.set_cap_bottom(false);
            let mut q = shader("beam");
            q.set_shader_parameter("col", &c.to_variant());
            m.set_material(&q);
            let mut i = mi_at(&m, v3(0.0, 13.0, 0.0));
            no_shadow(&mut i);
            if person { i.free() } else { n.add_child(&i) }
            // знак завжди однаковий на екрані й не ховається за деревами
            let mut t = Sprite3D::new_alloc();
            t.set_texture(&res::<Texture2D>(&format!("res://assets/icons/{}.png", if k.2 == Aim::Talk { "q_take_main" } else if person && k.3 { "q_give_main" } else { k.2.icon() })));
            t.set_modulate(if person { c.lerp(Color::WHITE, 0.25) } else { c.lightened(0.45) });
            t.set_render_priority(3);
            t.set_billboard_mode(BillboardMode::ENABLED);
            t.set_draw_flag(sprite_base_3d::DrawFlags::DISABLE_DEPTH_TEST, true);
            t.set_draw_flag(sprite_base_3d::DrawFlags::FIXED_SIZE, true);
            t.set_draw_flag(sprite_base_3d::DrawFlags::SHADED, false);
            t.set_pixel_size(if person { 0.00044 } else { 0.00042 });
            t.set_position(v3(0.0, if k.2 == Aim::Foe { 5.4 } else { 2.6 }, 0.0));
            // нове завдання кличе зблизька, а виконане видно здалеку
            t.set_visibility_range_end(if k.2 == Aim::Take { 55.0 } else { 120.0 });
            n.add_child(&t);
            self.add(&n);
            self.beams.insert(k, n);
        }
    }
    /// Побічні завдання: хто чекає розмови й де ще шукати.
    pub fn side_marks(&self) -> Vec<Vector3> {
        let mut l = vec![];
        l.extend(self.nest.as_ref().map(|n| n.get_position()));
        if self.land == Land::Home && g().stage >= 4 && !g().keep.contains_key("met") {
            l.push(v3(-18.0, 0.0, -87.5));
        }
        for (i, d) in db().side.iter().enumerate().filter(|(_, d)| d.land == *self.land.id()) {
            match g::side_state(&d.id) {
                0 if d.by.is_some() || d.hunt.is_some() || !g::side_open(d) => {}
                1 if d.by.is_some() && g::side_ready(d) => {}
                0 => l.push(v3(d.x, 0.0, d.z)),
                1 if g::side_ready(d) => l.push(v3(d.x, 0.0, d.z)),
                1 if d.trail && g::trail_done(d) => l.extend(d.battle.and_then(|b| self.sites.get(&b)).map(|s| s.pos)),
                1 if d.trail => l.extend(d.spots.get(g::trail(d)).map(|s| v3(s.x, 0.0, s.z))),
                1 if d.battle.is_some() && d.after.is_some() => l.extend(d.battle.and_then(|b| self.sites.get(&b)).map(|s| s.pos)),
                1 => l.extend(d.spots.iter().enumerate().filter(|(k, _)| self.sides.contains_key(&(i, *k)) && !g::found(&format!("{}_{k}", d.id))).map(|(_, s)| v3(s.x, 0.0, s.z))),
                _ => {}
            }
        }
        l
    }
    /// Чи далеко місце від мешканців і знахідок побічних завдань.
    pub fn quiet(&self, x: f32, z: f32) -> bool {
        db().side.iter().filter(|d| d.land == *self.land.id()).all(|d| dist2(x, z, d.x, d.z) >= 3.5 && d.spots.iter().all(|s| dist2(x, z, s.x, s.z) >= 3.0))
    }
    /// Мешканці з побічними завданнями та місця, де щось сховано.
    fn side_folk(&mut self) {
        let land = self.land.id();
        for (i, d) in db().side.iter().enumerate().filter(|(_, d)| d.land == *land) {
            // супутник, що вже пішов із героїнею, тут більше не стоїть, а завдання супутників дає він сам
            if d.folk() && !(d.mate.is_some() && g::side_state(&d.id) == 2) {
                let n = self.person(&d.look, d.x, d.z, d.yaw, &d.anim);
                self.folk.insert(i, n);
            }
            if d.by.is_none() && d.hunt.is_none() {
                self.spot(Act::Side(i), d.x, d.z, 3.0, &format!("Поговорити: {}", d.who));
            }
            for (k, s) in d.spots.iter().enumerate() {
                if g::found(&format!("{}_{k}", d.id)) {
                    continue;
                }
                let p = on(s.x, s.z);
                let (parts, c): (Vec<Part>, Color) = trinket(&s.look);
                let mut n = merged(&parts, Color::WHITE);
                n.set_position(p);
                self.add(&n);
                let l = self.glow(p + v3(0.0, 0.6, 0.0), c, 1.5);
                self.sides.insert((i, k), (n.upcast(), l));
                self.uses.push(Use { act: Act::Spot(i, k), pos: p, r: 2.6, label: s.label.clone() });
            }
        }
    }
    /// Задане місце, а якщо воно зайняте, то найближче вільне.
    pub fn near(&self, x: f32, z: f32) -> (f32, f32) {
        let ok = self.blockers.iter().all(|q| dist2(q[0], q[1], x, z) > q[2] + 0.9) && self.uses.iter().all(|u| dist2(u.pos.x, u.pos.z, x, z) > 2.2);
        if ok { (x, z) } else { self.gap(x, z) }
    }
    /// Перше вільне місце поруч: не на дорозі в людей і не в камені.
    fn gap(&self, x0: f32, z0: f32) -> (f32, f32) {
        let ok = |x: f32, z: f32| {
            let p = on(x, z);
            self.blockers.iter().all(|q| dist2(q[0], q[1], x, z) > q[2] + 1.7) && self.uses.iter().all(|u| dist2(u.pos.x, u.pos.z, x, z) > u.r + 2.6) && self.t.normal(x, z).y > 0.9 && p.y > 0.4 && (self.land == Land::City || self.t.river(x, z) > 9.0) && self.t.open(x, z) < -2.0
        };
        (0..900).map(|k| (k as f32 * 2.4, 0.9 * (k as f32).sqrt())).map(|(a, r)| (x0 + r * a.cos(), z0 + r * a.sin())).find(|q| ok(q.0, q.1)).unwrap_or((x0, z0))
    }
    /// Покинуте гніздо з чотирма малятами чекає, доки хтось обере собі помічника.
    fn nest(&mut self) {
        if self.land == Land::Crypt || g().pet.is_some() {
            return;
        }
        let q = if self.land == Land::Home { self.gap(9.0, 74.0) } else { self.gap(self.def.town.x * 0.4, self.def.town.z + 22.0) };
        let n = crate::pet::nest(q);
        self.add(&n);
        self.nest = Some(n);
        self.uses.push(Use { act: Act::Nest, pos: on(q.0, q.1), r: 3.0, label: "Зазирнути в гніздо".into() });
    }
    pub fn drop_nest(&mut self) {
        kill(self.nest.take());
        self.uses.retain(|u| !matches!(u.act, Act::Nest));
    }
    /// Дошка полювань: перше вільне місце біля головного табору землі.
    fn board(&mut self) {
        let Some(d) = db().side.iter().find(|d| d.hunt.is_some() && d.land == *self.land.id()) else { return };
        let at = self.gap(d.x, d.z);
        let p = on(at.0, at.1);
        let face = (self.def.town.x - at.0).atan2(self.def.town.z - at.1);
        let mut n = node3();
        self.add(&n);
        n.set_position(p);
        n.set_rotation(v3(0.0, face, 0.0));
        let wood = rgb(0.34, 0.23, 0.15);
        for (q, s, c) in [(v3(-0.95, 1.1, 0.0), v3(0.14, 2.2, 0.14), wood), (v3(0.95, 1.1, 0.0), v3(0.14, 2.2, 0.14), wood), (v3(0.0, 1.45, 0.0), v3(1.9, 1.1, 0.07), rgb(0.45, 0.32, 0.2)), (v3(0.0, 2.25, 0.02), v3(2.3, 0.1, 0.5), wood), (v3(-0.5, 1.5, 0.05), v3(0.5, 0.68, 0.02), rgb(0.86, 0.79, 0.62)), (v3(0.15, 1.4, 0.05), v3(0.46, 0.58, 0.02), rgb(0.8, 0.72, 0.55)), (v3(0.66, 1.55, 0.05), v3(0.36, 0.5, 0.02), rgb(0.88, 0.82, 0.68))] {
            let mut b = BoxMesh::new_gd();
            b.set_size(s);
            let mut m = StandardMaterial3D::new_gd();
            m.set_albedo(c);
            m.set_roughness(0.95);
            b.set_material(&m);
            let mut i = MeshInstance3D::new_alloc();
            i.set_mesh(&b);
            i.set_position(q);
            n.add_child(&i);
        }
        self.solid(p.x, p.z, 0.8, 2.2);
        self.uses.push(Use { act: Act::Board, pos: p, r: 3.0, label: "Дошка полювань".into() });
    }
    /// Гравець у кості: бочка з костями й двоє ослінчиків неподалік головного поселення.
    fn gamer(&mut self) {
        let id = self.land.id();
        let Some(r) = crate::dice::rival(id).filter(|_| !crate::tale::changed(id)) else { return };
        // у Вільшанці стіл на вигоні між ліхтарями, деінде біля середини поселення
        let (c, to) = if self.land == Land::Home { ((-26.0, 27.0), (-31.0, 25.0)) } else { ((self.def.town.x + 7.0, self.def.town.z + 6.0), (self.def.town.x, self.def.town.z)) };
        let at = self.gap(c.0, c.1);
        let p = on(at.0, at.1);
        let face = (to.0 - at.0).atan2(to.1 - at.1);
        let mut o = merged(&[part("props/Barrel", xf(0.0, 0.0, 0.0, 0.0, 1.0)), part("props/Stool", xf(0.15, 0.0, 1.05, 30.0, 1.0))], Color::WHITE);
        o.set_position(p);
        o.set_rotation(v3(0.0, face, 0.0));
        self.add(&o);
        let high = art::bounds(&o.clone().upcast()).size.y.clamp(0.6, 1.3);
        let ivory = mat(rgb(0.92, 0.87, 0.74), 0.5, 0.0, 0.0);
        for (x, z, t) in [(-0.12f32, 0.05f32, 20.0f32), (0.08, 0.12, 55.0), (0.1, -0.1, 5.0), (-0.05, -0.14, 70.0)] {
            let mut d = mi_at(&boxed(Vector3::ONE * 0.065, &ivory), v3(x, high + 0.033, z));
            d.set_rotation_degrees(v3(0.0, t, 0.0));
            o.add_child(&d);
        }
        self.solid(p.x, p.z, 0.45, 1.0);
        let q = p - v3(face.sin(), 0.0, face.cos()) * 0.95;
        self.person(&r.look, q.x, q.z, face.to_degrees(), "Idle_Talking");
        self.uses.push(Use { act: Act::Dice, pos: p, r: 3.0, label: format!("{}: зіграти в «Жар»", r.name) });
    }
    /// Показує або ховає мешканця із завданням.
    pub fn folk_show(&mut self, i: usize, on: bool) {
        if let Some(n) = self.folk.get_mut(&i).filter(|n| n.is_instance_valid()) {
            n.set_visible(on);
        }
    }
    /// Супутник рушає з місця, де чекав.
    pub fn leave(&mut self, i: usize) {
        kill(self.folk.remove(&i));
    }
    /// Показує знаки взятих завдань і ворогів, що їх чекають.
    pub fn side_state(&mut self) {
        for ((i, k), (n, l)) in &mut self.sides {
            let d = &db().side[*i];
            let on = g::side_state(&d.id) == 1 && (!d.trail || g::trail(d) == *k);
            n.set_visible(on);
            l.set_visible(on);
        }
        for d in &db().side {
            if let Some(s) = d.battle.and_then(|b| self.sites.get_mut(&b)) {
                let on = g::side_state(&d.id) == 1 && !g::won(&d.battle.unwrap()) && (!d.trail || g::trail_done(d));
                s.live = on;
                s.node.set_visible(on);
            }
        }
    }
    pub fn take_spot(&mut self, i: usize, k: usize) {
        if let Some((n, l)) = self.sides.remove(&(i, k)) {
            kill(Some(n));
            kill(Some(l));
        }
        self.uses.retain(|u| !matches!(u.act, Act::Spot(a, b) if (a, b) == (i, k)));
    }
    /// Щокадру: час доби, нічні вороги, пастки землі. Повертає місце, якщо Ярину кудись перенесло.
    pub fn tick(&mut self, dt: f32, p: Vector3) -> Option<Vector3> {
        self.live(dt, p);
        self.nightfall(dt, p);
        self.wildlife(dt, p);
        self.follow(p, false);
        self.beam_in -= dt;
        if self.beam_in <= 0.0 {
            self.beam_in = 0.6;
            self.beacons();
        }
        self.tame();
        self.age_in -= dt;
        if self.age_in <= 0.0 {
            self.age_in = 2.0;
            self.dangers();
            self.revive(p);
            self.unlock(false);
        }
        if !self.def.cycle {
            // під туманом і під землею неба не видно, але час іде
            let mut s = gm();
            let was = s.clock;
            s.clock = (was + dt / 960.0) % 1.0;
            if was < 0.25 && s.clock >= 0.25 {
                s.day += 1;
            }
        }
        if self.crypt.is_some() {
            return self.tick_crypt(p);
        }
        if let Some(s) = &mut self.bog {
            s.motes.set_position(p + v3(0.0, 2.0, 0.0));
        }
        if self.def.cycle {
            self.day(dt, p);
        }
        None
    }
    fn day(&mut self, dt: f32, p: Vector3) {
        {
            let mut s = gm();
            let was = s.clock;
            s.clock = (was + dt / 960.0) % 1.0;
            if was < 0.25 && s.clock >= 0.25 {
                s.day += 1;
            }
        }
        self.light_in -= dt;
        if self.light_in <= 0.0 {
            self.light_in = 1.5;
            self.daylight();
        } else {
            self.sun_pos();
        }
        let n = g::night();
        if n != self.was_night {
            self.was_night = n;
            toast(if n { "Сутеніє. Уночі на полях з'являються інші вороги" } else { "Світає. Нічні вороги розійшлися" });
        }
        self.nights(p);
    }
    /// 0 удень, 1 уночі.
    pub fn dark(&self) -> f32 {
        let cave = self.wild.as_ref().map_or(0.0, |w| w.cave);
        if self.def.cycle { (1.0 - ss(-0.14, 0.12, sun_height())).max(cave * 0.8) } else { 1.0 }
    }
    /// Нічні вороги: стоять лише поночі й один раз за ніч.
    fn nights(&mut self, p: Vector3) {
        let no = night_no();
        for (id, s) in self.sites.iter_mut().filter(|(id, _)| db::battle(id).night) {
            let mut on = g::night() && g().nights.get(id).copied().unwrap_or(0) != no;
            if on && !s.live && dist2(p.x, p.z, s.pos.x, s.pos.z) < s.r + 5.0 {
                on = false;
            }
            s.live = on;
            s.node.set_visible(on);
        }
    }
    pub fn clear_site(&mut self, id: Id) {
        let s = &mut self.sites[&id];
        s.live = false;
        if db::battle(&id).night {
            let n = night_no();
            gm().nights.insert(id, n);
            s.node.set_visible(false);
        } else if db::battle(&id).again {
            // приблизно за ігрову добу сюди прийдуть інші
            let t = g::now() + 1.0;
            gm().felled.insert(id, t);
        }
        clear_kids(&s.node);
        s.filled = false;
    }
    pub fn light_stone(&mut self, k: usize) {
        self.stones[k].set_visible(true);
    }
    pub fn take_find(&mut self, i: usize) {
        if let Some((n, l)) = self.finds.remove(&i) {
            kill(Some(n));
            kill(Some(l));
        }
        self.uses.retain(|u| !matches!(u.act, Act::Find(k, _) if k == i));
    }
    pub fn drop_glow(&mut self, key: Id) {
        kill(self.glows.remove(&key));
    }
    /// Уже намальована карта землі, якщо вона є.
    pub fn chart(&self) -> Option<Gd<Texture2D>> {
        self.map.clone()
    }
    pub fn map(&mut self) -> Gd<Texture2D> {
        self.map.get_or_insert_with(|| self.t.map(&self.blockers)).clone()
    }
    pub fn open_chest(&mut self, node: &Gd<Node3D>, instant: bool) {
        let lid = art::meshes(node).into_iter().rfind(|m| {
            let n = m.get_name().to_string();
            n.contains("Lid") || n.contains("Top")
        });
        if let Some(mut l) = lid {
            if instant {
                l.set_rotation(v3(-1.7, 0.0, 0.0));
            } else {
                slide(&l, "rotation:x", -1.7f32, 0.8);
            }
        }
        if !instant {
            let l = lamp(rgb(1.0, 0.8, 0.4), 3.0, 5.0, node.get_position() + v3(0.0, 0.9, 0.0));
            self.add(&l);
            slide(&l, "light_energy", 0.0f32, 2.5);
        }
    }

    // ---------- світло ----------
    pub fn light(&mut self) {
        let mut we = WorldEnvironment::new_alloc();
        let e = &mut self.env;
        we.set_environment(&*e);
        self.sky.raise(e, &mut self.root);
        e.set_ambient_source(AmbientSource::SKY);
        e.set_ambient_light_energy(0.85);
        e.set_tonemapper(ToneMapper::ACES);
        e.set_tonemap_exposure(1.02);
        e.set_tonemap_white(5.0);
        e.set_fog_enabled(true);
        e.set_fog_light_color(rgb(0.78, 0.63, 0.5));
        e.set_fog_density(0.0062);
        e.set_fog_aerial_perspective(0.35);
        e.set_fog_sun_scatter(0.25);
        e.set_glow_enabled(true);
        e.set_glow_intensity(0.55);
        e.set_glow_bloom(0.04);
        e.set_glow_hdr_bleed_threshold(1.1);
        e.set_adjustment_enabled(true);
        e.set_adjustment_saturation(crate::wild::turn_of(self.land).and_then(|t| t.sat).unwrap_or(0.78));
        e.set_adjustment_contrast(1.07);
        e.set_ssao_radius(1.4);
        e.set_ssao_intensity(2.2);
        self.root.add_child(&we);
        let s = &mut self.sun;
        s.set_rotation_degrees(v3(-33.0, 52.0, 0.0));
        s.set_color(rgb(1.0, 0.87, 0.7));
        s.set_param(Param::ENERGY, 1.6);
        self.root.add_child(&*s);
        self.quality();
        if self.def.cycle {
            self.daylight();
        }
    }
    /// Застосовує обрану якість графіки.
    pub fn quality(&mut self) {
        let q = g::cfg().look();
        self.env.set_ssao_enabled(q >= 1);
        self.shade([40.0, 70.0, 100.0][q]);
        let mut v = root();
        // легкі текстури беруть меншу копію картки, чіткі не розпливаються на схилах і дахах
        let phone = cfg!(target_os = "ios");
        let t = g::cfg().tex.clamp(0, if phone { 1 } else { 2 }) as usize;
        v.set_texture_mipmap_bias([1.0, 0.0, -0.4][t]);
        v.set_anisotropic_filtering_level([viewport::AnisotropicFiltering::DISABLED, viewport::AnisotropicFiltering::ANISOTROPY_4X, viewport::AnisotropicFiltering::ANISOTROPY_16X][t]);
        // на телефоні точки такі дрібні, що досить подвійного згладжування, а пам'ять там рахована
        v.set_msaa_3d([viewport::Msaa::DISABLED, viewport::Msaa::MSAA_2X, viewport::Msaa::MSAA_4X][if phone { q.min(1) } else { q }]);
        v.set_scaling_3d_scale(sharpness());
        // наскільки помітною на екрані може бути підміна далекої моделі простішою
        v.set_mesh_lod_threshold([3.0, 1.8, 1.0][q]);
        self.flora_quality(q);
    }

    /// Тіні за налаштуванням: повні, прості (одна карта, лише поблизу) або самі плями під ногами.
    pub fn shade(&mut self, far: f32) {
        use directional_light_3d::ShadowMode;
        use rendering_server::ShadowQuality;
        let q = g::cfg().shade();
        // бій кличе сюди щокадру з камерою: перебудовувати карту тіней треба лише після змін
        let far = far.round();
        if self.shaded == (q, far) {
            return;
        }
        let same = self.shaded.0 == q;
        self.shaded = (q, far);
        let s = &mut self.sun;
        s.set_param(Param::SHADOW_MAX_DISTANCE, if q == 2 { far } else { far.min(if crate::battle::on_field() { far } else { 34.0 }) });
        if same {
            return;
        }
        s.set_shadow(q > 0);
        s.set_shadow_mode(if q == 2 { ShadowMode::PARALLEL_2_SPLITS } else { ShadowMode::ORTHOGONAL });
        s.set_param(Param::SHADOW_SPLIT_1_OFFSET, 0.22);
        s.set_param(Param::SHADOW_BLUR, if q == 2 { 1.2 } else { 0.7 });
        s.set_param(Param::SHADOW_NORMAL_BIAS, if q == 2 { 1.4 } else { 2.2 });
        let mut r = RenderingServer::singleton();
        r.directional_shadow_atlas_set_size(if q == 2 { 2048 } else { 1024 }, true);
        r.directional_soft_shadow_filter_set_quality(if q == 2 { ShadowQuality::SOFT_LOW } else { ShadowQuality::HARD });
        // без тіней людей і звірів тримає на землі проста темна пляма
        art::spots(q == 0);
    }

    // ---------- рослини ----------
    pub fn mesh_of(&self, path: &str, h: f32, sway: f32, tint: Color, flat_n: f32) -> MeshPart {
        let (m, t) = art::parts_of(&format!("nature/{path}"))[0].clone();
        let mut m: Gd<Mesh> = m.duplicate_resource().cast();
        // листяні крони й кущі збираємо наново з пухких купок
        let leafy = |m: &Gd<Mesh>| (0..m.get_surface_count()).find_map(|i| m.surface_get_material(i).map(|q| q.get_name().to_string()).filter(|n| n == "Leaves_NormalTree" || n == "Leaves_TwistedTree").map(|n| (i, n)));
        let crown = leafy(&m);
        if let Some((i, nm)) = &crown {
            let mut s = shader("crown");
            let k = if path.starts_with("Bush_Common") && nm.contains("Twisted") {
                [1.1, 0.86, 0.75]
            } else if nm.contains("Twisted") {
                [1.5, 0.62, 0.85]
            } else {
                [1.0, 1.0, 1.0]
            };
            s.set_shader_parameter("tex", &res::<Texture2D>("res://assets/nature/Crown.png").to_variant());
            s.set_shader_parameter("height", &(if path.starts_with("Bush") { 1.3 } else { h }).to_variant());
            s.set_shader_parameter("sway", &sway.to_variant());
            s.set_shader_parameter("tint", &rgb(tint.r * k[0], tint.g * k[1], tint.b * k[2]).to_variant());
            let n = if path.starts_with("Bush") { 54 } else if path.starts_with("Tw") { 400 } else { 250 };
            let mut a: Gd<ArrayMesh> = m.clone().cast();
            crate::flora::crown(&m, *i, n, path.ends_with("Flowers"), &s, &mut a);
            a.surface_remove(*i);
            // цвіт уже на купках
            if path.ends_with("Flowers") {
                a.surface_remove(0);
            }
            m = a.upcast();
        }
        for i in 0..m.get_surface_count() {
            let Some(mt) = m.surface_get_material(i).and_then(|x| x.try_cast::<BaseMaterial3D>().ok()) else { continue };
            let nm = mt.get_name().to_string();
            let new: Gd<Material> = if nm.starts_with("Lea") || nm == "Grass" || nm == "Flowers" {
                let mut s = shader("foliage");
                s.set_shader_parameter("tex", &mt.get_texture(TextureParam::ALBEDO).to_variant());
                s.set_shader_parameter("height", &h.to_variant());
                s.set_shader_parameter("sway", &sway.to_variant());
                s.set_shader_parameter("tint", &(if nm == "Flowers" { Color::WHITE } else { tint }).to_variant());
                s.set_shader_parameter("flat_n", &flat_n.to_variant());
                s.upcast()
            } else {
                let mut b: Gd<BaseMaterial3D> = mt.duplicate_resource().cast();
                b.set_transparency(Transparency::DISABLED);
                if nm == "Bark_NormalTree" {
                    b.set_albedo(rgb(0.56, 0.66, 0.68));
                }
                b.set_flag(Flags::ALBEDO_FROM_VERTEX_COLOR, false);
                b.upcast()
            };
            m.surface_set_material(i, &new);
        }
        (m, t)
    }
    /// Розсипає копії моделі клітинками, щоб невидиме не малювалося.
    pub fn scatter(&mut self, mesh: &MeshPart, xf: &[Transform3D], cell: f32, vis: f32, shadow: bool, grass: bool) -> Vec<Gd<MultiMeshInstance3D>> {
        if grass {
            self.bloom(&mesh.0, xf);
        }
        let mut cells: indexmap::IndexMap<(i32, i32), Vec<Transform3D>> = indexmap::IndexMap::new();
        for x in xf {
            cells.entry(((x.origin.x / cell).floor() as i32, (x.origin.z / cell).floor() as i32)).or_default().push(*x);
        }
        let mut out = vec![];
        for (k, l) in cells {
            let c = on((k.0 as f32 + 0.5) * cell, (k.1 as f32 + 0.5) * cell);
            let mut mm = MultiMesh::new_gd();
            mm.set_transform_format(multi_mesh::TransformFormat::TRANSFORM_3D);
            mm.set_mesh(&mesh.0);
            mm.set_instance_count(l.len() as i32);
            for (i, x) in l.iter().enumerate() {
                mm.set_instance_transform(i as i32, xform(x.basis, x.origin - c) * mesh.1);
            }
            let mut m = MultiMeshInstance3D::new_alloc();
            m.set_multimesh(&mm);
            m.set_position(c);
            m.set_cast_shadows_setting(if shadow { ShadowCastingSetting::ON } else { ShadowCastingSetting::OFF });
            if vis > 0.0 {
                let vis = if grass { [30.0, 46.0, 70.0][g::cfg().look()] } else { vis };
                m.set_visibility_range_end(vis);
                m.set_visibility_range_end_margin(4.0);
            }
            if grass { self.grass.add_child(&m) } else { self.root.add_child(&m) }
            out.push(m);
        }
        out
    }
    /// Випадково повернута копія на землі.
    pub fn plant(&mut self, x: f32, z: f32, s: f32, sink: f32, lean: f32) -> Transform3D {
        let r = &mut self.rng;
        let mut b = Basis::from_axis_angle(Vector3::UP, r.randf() * TAU);
        if lean > 0.0 {
            let a = v3(r.randf() - 0.5, 0.0, r.randf() - 0.5).normalized_or_zero();
            if a != Vector3::ZERO {
                b = Basis::from_axis_angle(a, r.randf() * lean) * b;
            }
        }
        xform(b.scaled(Vector3::ONE * s), v3(x, y(x, z) - sink, z))
    }

    // ---------- перешкоди ----------
    pub fn solid(&mut self, x: f32, z: f32, r: f32, h: f32) {
        let mut s = CylinderShape3D::new_gd();
        s.set_radius(r);
        s.set_height(h);
        self.shape(&s.upcast(), v3(x, y(x, z) + h * 0.5 - 0.3, z), 0.0);
        self.blockers.push([x, z, r]);
    }
    pub fn shape(&mut self, s: &Gd<Shape3D>, p: Vector3, ry: f32) -> Gd<CollisionShape3D> {
        let mut c = CollisionShape3D::new_alloc();
        c.set_shape(s);
        c.set_position(p);
        c.set_rotation_degrees(v3(0.0, ry, 0.0));
        self.body.add_child(&c);
        c
    }
    pub fn wall_box(&mut self, p: Vector3, size: Vector3, ry: f32, block: bool) -> Gd<CollisionShape3D> {
        let mut s = BoxShape3D::new_gd();
        s.set_size(size);
        if block {
            let b = turn(ry);
            let (n, m) = ((size.x / 1.5).round().max(1.0), (size.z / 1.5).round().max(1.0));
            for i in 0..n as i32 {
                for j in 0..m as i32 {
                    let o = b * v3((i as f32 + 0.5) / n * size.x - size.x * 0.5, 0.0, (j as f32 + 0.5) / m * size.z - size.z * 0.5);
                    self.blockers.push([p.x + o.x, p.z + o.z, 0.7]);
                }
            }
        }
        self.shape(&s.upcast(), p, ry)
    }

    // ---------- будівлі ----------
    /// Будинок із модулів по 2 м: стіни, вікна, двері, дах.
    #[allow(clippy::too_many_arguments)]
    pub fn house(&mut self, x: f32, z: f32, ry: f32, w: i32, d: i32, floors: i32, brick: bool, tone: Color, roofless: bool) {
        // у світі, що вже згорів, хати стоять чорні й без дахів
        let burnt = crate::wild::turn_of(self.land).is_some_and(|t| t.burnt);
        let (tone, roofless) = if burnt { (rgb(0.24, 0.21, 0.2), true) } else { (tone, roofless) };
        let (hw, hd) = (w as f32 / 2.0, d as f32 / 2.0);
        let mut gy = y(x, z);
        for (a, b) in [(-hw, -hd), (hw, -hd), (-hw, hd), (hw, hd)] {
            let p = v3(x, 0.0, z) + turn(ry) * v3(a, 0.0, b);
            gy = gy.min(y(p.x, p.z));
        }
        gy += 0.05;
        let mut l: Vec<Part> = vec![];
        for f in 0..floors {
            let st = if brick && f == 0 { "village/Wall_UnevenBrick_" } else { "village/Wall_Plaster_" };
            let fy = f as f32 * 3.0;
            for side in 0..4 {
                let (ln, off) = if side % 2 == 0 { (w, hd) } else { (d, hw) };
                let rot = xform(turn(90.0 * side as f32), Vector3::ZERO);
                let n = ln / 2;
                for i in 0..n {
                    let wt = rot * mv(-ln as f32 / 2.0 + 1.0 + 2.0 * i as f32, fy, off);
                    if f == 0 && side == 0 && i == n / 2 {
                        l.push(part(format!("{st}Door_Flat"), wt));
                        l.push(part("village/DoorFrame_Flat_WoodDark", wt));
                        l.push(part("village/Door_1_Flat", wt * mv(-0.51, 0.0, 0.0)));
                    } else if (i + side + f) % 2 == 0 {
                        l.push(part(format!("{st}Window_Wide_Flat"), wt));
                        l.push(part("village/Window_Wide_Flat1", wt));
                        if f == 0 || side == 0 {
                            l.push(part("village/WindowShutters_Wide_Flat_Open", wt));
                        }
                    } else {
                        l.push(part(if f == 0 && brick { "village/Wall_UnevenBrick_Straight" } else { "village/Wall_Plaster_WoodGrid" }, wt));
                    }
                }
                l.push(part("village/Corner_Exterior_Wood", rot * mv(-ln as f32 / 2.0, fy, off)));
            }
        }
        let top = floors as f32 * 3.0;
        if roofless {
            let hi = (floors - 1) as f32 * 3.0 - 0.1;
            l.retain(|(n, t)| !(t.origin.y > hi && (t.origin.x * 3.0 + t.origin.z * 5.0) as i32 % 3 == 0 && n.contains("Wall")));
        } else {
            l.push(part(format!("village/Roof_RoundTiles_{w}x{d}"), mv(0.0, top, 0.0)));
            l.push(part(format!("village/Roof_Front_Brick{w}"), mv(0.0, top, hd)));
            l.push(part(format!("village/Roof_Front_Brick{w}"), xf(0.0, top, -hd, 180.0, 1.0)));
            l.push(part("village/Prop_Chimney", mv(w as f32 * 0.25, top + 0.6, -d as f32 * 0.2)));
        }
        let mut m = merged(&l, tone);
        m.set_position(v3(x, gy, z));
        m.set_rotation_degrees(v3(0.0, ry, 0.0));
        self.add(&m);
        self.hearthside(&mut m, &l, roofless);
        self.wall_box(v3(x, gy + top * 0.5, z), v3(w as f32 + 0.3, top, d as f32 + 0.3), ry, true);
    }
    /// Дрібні речі: модель, x, z, поворот, розмір, висота над землею.
    pub fn props(&mut self, l: &[(&str, f32, f32, f32, f32, f32)], tone: Color) -> Gd<MeshInstance3D> {
        let parts: Vec<Part> = l.iter().map(|q| part(q.0, xf(q.1, y(q.1, q.2) + q.5, q.2, q.3, q.4))).collect();
        let m = merged(&parts, tone);
        self.add(&m);
        m
    }
    /// Башта: поверхи по 3 м, `n` вікон або стін на сторону, дах.
    pub fn tower_parts(floors: i32, n: i32, roof: Option<f32>) -> Vec<Part> {
        let mut l = vec![];
        let r = n as f32;
        for f in 0..floors {
            for s in 0..4 {
                let rot = xform(turn(90.0 * s as f32), v3(0.0, f as f32 * 3.0, 0.0));
                for i in 0..n {
                    let plain = (i + s + f) % (n + 1) != 0;
                    l.push(part(if plain { "village/Wall_UnevenBrick_Straight" } else { "village/Wall_UnevenBrick_Window_Thin_Round" }, rot * mv(1.0 - r + 2.0 * i as f32, 0.0, r)));
                }
                l.push(part("village/Corner_Exterior_Brick", rot * mv(r, 0.0, r)));
            }
        }
        if let Some(s) = roof {
            l.push(part("village/Roof_Tower_RoundTiles", xf(0.0, floors as f32 * 3.0, 0.0, 0.0, s)));
        }
        l
    }
    pub fn tower(&mut self, x: f32, z: f32, floors: i32, tone: Color, roof: bool, sink: f32) -> Gd<MeshInstance3D> {
        let mut m = merged(&Self::tower_parts(floors, 2, roof.then_some(1.0)), tone);
        let p = v3(x, y(x, z) - sink, z);
        m.set_position(p);
        self.add(&m);
        let h = floors as f32 * 3.0;
        self.wall_box(p + v3(0.0, h * 0.5, 0.0), v3(4.6, h, 4.6), 0.0, true);
        m
    }
    pub fn ruin(&mut self, x: f32, z: f32, ry: f32, n: i32, seed: i32, tone: Color) {
        let mut l = vec![];
        for i in 0..n {
            let k = (i * 7 + seed) % 5;
            if k == 3 {
                continue;
            }
            let o = mv((i * 2 - n + 1) as f32, 0.0, 0.0);
            l.push(part(if k == 1 { "village/Wall_UnevenBrick_Window_Wide_Flat" } else { "village/Wall_UnevenBrick_Straight" }, o));
            if k == 0 || k == 4 {
                l.push(part("village/Wall_UnevenBrick_Straight", o * mv(0.0, 3.0, 0.0)));
            }
            let c = v3(x, 0.0, z) + turn(ry) * o.origin;
            self.wall_box(on(c.x, c.z) + v3(0.0, 1.5, 0.0), v3(2.0, 3.0, 0.5), ry, true);
        }
        let mut m = merged(&l, tone);
        m.set_position(v3(x, y(x, z) - 0.25, z));
        m.set_rotation_degrees(v3(0.0, ry, 0.0));
        self.add(&m);
    }

    // ---------- вогонь, сяйво, люди ----------
    pub fn fire(&mut self, p: Vector3, s: f32, smoke: bool) {
        let flame = puff(&Puff { cols: [rgba(1.0, 0.75, 0.3, 0.0), rgba(1.0, 0.45, 0.1, 0.75), rgba(0.8, 0.1, 0.0, 0.0)], life: 0.9, vel: 1.7 * s, size: 0.75 * s, n: 22, add: true, r: 0.28 * s });
        let mut a = flame;
        a.set_position(p);
        a.set_visibility_range_end(90.0);
        self.add(&a);
        if smoke {
            let mut b = puff(&Puff { cols: [rgba(0.12, 0.11, 0.12, 0.0), rgba(0.16, 0.15, 0.16, 0.36), rgba(0.35, 0.32, 0.32, 0.0)], life: 7.0, vel: 2.2, size: 3.6 * s, n: 16, add: false, r: 0.28 * s });
            b.set_position(p);
            self.add(&b);
        }
        self.far_lamp(rgb(1.0, 0.5, 0.18), 1.6 * s, 6.0 * s + 2.0, p + v3(0.0, 0.9, 0.0), 45.0);
        self.sparks(p, s);
        if !smoke {
            let mut c = CylinderMesh::new_gd();
            c.set_top_radius(0.07);
            c.set_bottom_radius(0.08);
            c.set_height(0.8);
            c.set_material(&paint(rgb(0.1, 0.07, 0.05)));
            for i in 0..3 {
                let mut m = mi_at(&c, p + v3(0.0, 0.07, 0.0));
                m.set_rotation_degrees(v3(82.0, i as f32 * 60.0, 0.0));
                self.add(&m);
            }
        }
    }
    /// Світло, що згасає здалеку, щоб не навантажувати відеокарту.
    pub fn far_lamp(&mut self, c: Color, e: f32, r: f32, p: Vector3, fade: f32) {
        let mut l = lamp(c, e, r, p);
        l.set_enable_distance_fade(true);
        l.set_distance_fade_begin(fade);
        self.add(&l);
    }
    pub fn glow(&mut self, p: Vector3, c: Color, s: f32) -> Gd<MeshInstance3D> {
        let mut m = sprite_mat(Some(&art::blob()), c.with_alpha(0.55), true, BillboardMode::ENABLED);
        m.set_flag(Flags::DISABLE_FOG, true);
        let mut q = QuadMesh::new_gd();
        q.set_size(v2(s, s));
        q.set_material(&m);
        let mut i = mi_at(&q, p);
        no_shadow(&mut i);
        i.set_visibility_range_end(40.0);
        self.add(&i);
        i
    }
    pub fn npc(&mut self, d: &Look, x: f32, z: f32, ry: f32, anim: &str) -> Gd<Node3D> {
        let mut n = art::human(&self.shade_of(d));
        n.set_position(on(x, z));
        n.set_rotation_degrees(v3(0.0, ry, 0.0));
        self.add(&n);
        art::play(&n, anim, 0.0, 1.0);
        art::shuffle(&n, self.rng.randf() * 2.0);
        art::spot(&mut n, 0.5);
        let mut s = CylinderShape3D::new_gd();
        s.set_radius(0.4);
        s.set_height(2.0);
        let c = self.shape(&s.upcast(), v3(x, y(x, z) + 0.7, z), 0.0);
        self.blockers.push([x, z, 0.4]);
        self.host(&n, c, anim);
        n
    }
    /// Мешканці землі, яка вже згоріла, прозорі.
    pub fn shade_of(&self, d: &Look) -> Look {
        let ghost = crate::wild::turn_of(self.land).is_some_and(|t| t.burnt);
        Look { fog: d.fog || ghost, hair_col: d.hair_col.filter(|_| !ghost), ..d.clone() }
    }
    pub fn portal(&mut self, p: Vector3, c: Color, s: f32, open: bool) {
        let mut o = art::portal(c, s);
        o.set_position(p);
        self.add(&o);
        o.get_node_as::<Node3D>("Swirl").set_visible(open);
    }
    pub fn chest_at(&mut self, p: Vector3, ry: f32, r: f32) -> Gd<Node3D> {
        let mut n = art::prop("Chest_Wood");
        n.set_position(p);
        n.set_rotation_degrees(v3(0.0, ry, 0.0));
        self.add(&n);
        self.solid(p.x, p.z, r, 1.2);
        n
    }
    /// Скриня з однією річчю.
    #[allow(clippy::too_many_arguments)]
    pub fn story_box(&mut self, key: &'static str, p: Vector3, ry: f32, r: f32, gold: i32, item: &str, need: Option<&'static str>) {
        let n = self.chest_at(p, ry, 0.7);
        self.chest = Some(n.clone());
        if g::found(key) {
            self.open_chest(&n, true);
        }
        self.uses.push(Use { act: Act::Box { key: key.into(), gold, items: if item.is_empty() { vec![] } else { vec![item.into()] }, gems: 4, node: n, need }, pos: p, r, label: "Відкрити скриню".into() });
    }
    fn boxes(&mut self) {
        for q in &self.def.boxes {
            let p = on(q.x, q.z);
            let n = self.chest_at(p, q.yaw, 0.7);
            if g::found(&q.key) {
                self.open_chest(&n, true);
            } else {
                let l = self.glow(p + v3(0.0, 0.9, 0.0), rgb(1.0, 0.75, 0.35), 1.6);
                self.glows.insert(q.key, l);
            }
            self.uses.push(Use { act: Act::Box { key: q.key, gold: q.gold, items: q.items.clone(), gems: q.gems, node: n, need: None }, pos: p, r: 2.8, label: "Відкрити скриню".into() });
        }
    }
    /// Камені мандрів.
    pub fn stones(&mut self) {
        for (k, d) in self.def.stones.iter().enumerate() {
            let p = on(d.x, d.z);
            let mut o = art::monolith(self.land);
            o.set_position(p);
            o.set_rotation(v3(0.0, k as f32 * 1.7, 0.0));
            self.add(&o);
            self.solid(d.x, d.z, 0.8, 3.0);
            let mut l = self.glow(p + v3(0.0, 1.5, 0.0), rgb(0.35, 0.8, 1.0), 1.5);
            l.set_visible(g().stones.contains(&(k as i32 + self.def.stone_base)));
            self.stones.push(l);
            self.uses.push(Use { act: Act::Stone(k), pos: p, r: 2.8, label: format!("{}: камінь мандрів", d.name) });
        }
    }
    pub fn scroll(&mut self, p: Vector3, ti: &'static str, tx: &'static str, lbl: &str) {
        let mut o = merged(&[part("props/Stool", Transform3D::IDENTITY), part("props/Scroll_1", xf(0.0, 0.5, 0.0, 20.0, 1.4))], Color::WHITE);
        o.set_position(p);
        self.add(&o);
        self.glow(p + v3(0.0, 0.8, 0.0), rgb(0.6, 0.85, 1.0), 1.4);
        self.uses.push(Use { act: Act::Sign(ti, tx), pos: p, r: 2.4, label: lbl.into() });
    }
    pub fn finds(&mut self) {
        self.lay(None);
    }
    /// Розкладає знахідки; `far_from` — лише ті, що відросли далеко від героїні.
    pub fn lay(&mut self, far_from: Option<Vector3>) {
        for (i, f) in self.def.finds.iter().enumerate() {
            let key = format!("{}{i}", self.def.pref);
            if self.finds.contains_key(&i) || if loot(&f.kind) { !g::grown(&key) } else { g::found(&key) } {
                continue;
            }
            // нове з'являється лише осторонь очей
            if far_from.is_some_and(|q| !loot(&f.kind) || dist2(q.x, q.z, f.x, f.z) < 32.0) {
                continue;
            }
            let p = on(f.x, f.z);
            let k = i as f32;
            let (parts, c, name) = match f.kind.s() {
                "sack" => (vec![part("props/Pouch_Large", xf(0.0, 0.0, 0.0, k * 50.0, 1.7)), part("props/Coin_Pile", xf(0.35, 0.0, 0.2, 0.0, 1.6))], rgb(1.0, 0.75, 0.3), "Обшукати торбу"),
                "flag" => (vec![], rgb(1.0, 0.45, 0.35), "Підняти прапорець"),
                kind => {
                    let l = vec![part("props/Stool", xf(0.0, 0.0, 0.0, k * 40.0, 1.0)), if kind == "note" { part("props/Scroll_1", xf(0.0, 0.5, 0.0, k * 70.0, 1.3)) } else { part("props/Potion_1", xf(0.0, 0.5, 0.0, k * 70.0, 1.8)) }];
                    if kind == "note" { (l, rgb(1.0, 0.9, 0.6), "Прочитати записку") } else { (l, rgb(0.45, 0.7, 1.0), "Узяти рунний кристал") }
                }
            };
            let mut n = if f.kind == "flag" { flag() } else { merged(&parts, Color::WHITE) };
            n.set_position(p);
            if f.kind == "flag" {
                n.set_rotation_degrees(v3(0.0, k * 47.0, 0.0));
            }
            self.add(&n);
            let l = self.glow(p + v3(0.0, 0.6, 0.0), c, 1.1);
            self.finds.insert(i, (n, l));
            self.uses.push(Use { act: Act::Find(i, f.kind), pos: p, r: 2.3, label: name.into() });
        }
    }
    /// Місце бою: межа та вороги, що чекають усередині.
    fn site(&mut self, id: Id, x: f32, z: f32, yaw: f32) {
        let mut root = node3();
        self.add(&root);
        let d = db::battle(&id);
        let mut st = Site { pos: on(x, z), yaw: rad(yaw), r: if id == "bridge" { 12.0 } else if d.night { 13.0 } else { 15.0 }, node: root.clone(), live: true, filled: false };
        if d.again {
            st.live = g().felled.get(&id).is_none_or(|t| g::now() >= *t);
        }
        if (g::won(&id) && !d.again) || id == "drill" {
            st.live = false;
            self.sites.insert(id, st);
            return;
        }
        if d.night {
            st.live = false;
            root.set_visible(false);
        }
        if ["s_yard", "s_throne", "d_wyrm", "d_queen"].contains(&id.s()) || crate::tale::staged(&id) {
            st.live = false;
        }
        self.sites.insert(id, st);
    }
    /// Напис над ворогами: хто це й наскільки вони небезпечні саме зараз. Видно здалеку, щоб шукати ворога по силі.
    fn danger(&self, id: Id, at: Vector3) -> Gd<Label3D> {
        let (t, c) = db::rating(g::power(), db::battle(&id).might(g().diff));
        let mut l = Label3D::new_alloc();
        l.set_name("Danger");
        l.set_text(&format!("{}\n{t}", db::battle(&id).name));
        l.set_font(&crate::ui::bold());
        l.set_font_size(44);
        l.set_outline_size(14);
        l.set_modulate(c);
        l.set_billboard_mode(godot::classes::base_material_3d::BillboardMode::ENABLED);
        l.set_draw_flag(label_3d::DrawFlags::DISABLE_DEPTH_TEST, true);
        // завжди читається: розмір на екрані не залежить від відстані
        l.set_draw_flag(label_3d::DrawFlags::FIXED_SIZE, true);
        l.set_pixel_size(0.0007);
        l.set_position(at + v3(0.0, 6.6, 0.0));
        l.set_visibility_range_end(85.0);
        l
    }
    /// Сила війська змінилася: написи над ворогами теж.
    pub fn dangers(&self) {
        let mine = g::power();
        for (id, s) in self.sites.iter().filter(|(_, s)| s.live && s.filled) {
            if let Some(l) = s.node.get_node_or_null("Danger") {
                let (t, c) = db::rating(mine, db::battle(id).might(g().diff));
                let mut l: Gd<Label3D> = l.cast();
                l.set_text(&format!("{}\n{t}", db::battle(id).name));
                l.set_modulate(c);
            }
        }
    }
    /// Розставляє постаті ворогів і межу бою.
    pub fn muster(&mut self, id: Id) {
        let d = db::battle(&id);
        let (st, mut root) = {
            let s = &mut self.sites[&id];
            s.filled = true;
            (Muster { pos: s.pos, yaw: s.yaw, r: s.r }, s.node.clone())
        };
        root.add_child(&ring(st.pos, st.r));
        root.add_child(&self.danger(id, st.pos));
        let b = Basis::from_axis_angle(Vector3::UP, st.yaw);
        let (fw, sd) = (b * v3(0.0, 0.0, -1.0), b * v3(1.0, 0.0, 0.0));
        let len = d.enemies.len() as f32;
        for (i, (e, cnt)) in d.enemies.iter().enumerate() {
            let u = db::unit(e);
            let n = if u.boss || (len > 5.0 && i % 2 == 1) { 1 } else { ((*cnt + 1) / 2).min(4) };
            for k in 0..n {
                let o = sd * ((i as f32 - (len - 1.0) * 0.5) * (17.0 / len).min(3.6) + self.rr(-0.6, 0.6)) + fw * (4.0 + (k % 2) as f32 * 1.3 + self.rr(-0.4, 0.4)) + sd * (k - 1) as f32 * 0.9;
                let mut f = art::figure(e, k as usize);
                f.set_position(on(st.pos.x + o.x, st.pos.z + o.z));
                f.set_rotation(v3(0.0, st.yaw + self.rr(-0.6, 0.6), 0.0));
                root.add_child(&f);
                art::play(&f, &u.idle, 0.0, 1.0);
                art::shuffle(&f, self.rng.randf() * 2.0);
            }
        }
    }
    /// Табір у полі: намети, вогнище, маркітант.
    pub fn camp(&mut self, x: f32, z: f32, ry: f32, c1: Color, c2: Color) {
        let b = turn(ry);
        let at = |a: f32, c: f32| {
            let p = v3(x, 0.0, z) + b * v3(a, 0.0, c);
            on(p.x, p.z)
        };
        for (a, c, s, k1, k2) in [(-3.6, -2.4, 1.0, c1, c2), (3.4, -2.8, 0.9, c2, c1), (0.2, -5.0, 1.15, c1, c2)] {
            let p = at(a, c);
            let mut n = art::tent(k1, k2, s);
            n.set_position(p - v3(0.0, 0.05, 0.0));
            n.set_rotation_degrees(v3(0.0, ry + a * 12.0, 0.0));
            self.add(&n);
            self.solid(p.x, p.z, 1.5 * s, 3.0);
        }
        self.fire(on(x, z), 0.8, false);
        self.solid(x, z, 0.5, 0.8);
        let m = at(1.9, 0.6);
        self.npc(&Look { body: Some("Female_Ranger".into()), tint: Some(rgb(0.9, 0.75, 0.55)), ..Look::default() }, m.x, m.z, ry + 200.0, "Idle_FoldArms");
        let c = at(-2.2, 1.4);
        self.props(&[("village/Prop_Crate", c.x, c.z, 20.0, 0.8, 0.0), ("props/Barrel", c.x - 0.9, c.z + 0.5, 0.0, 1.0, 0.0), ("props/Bag", c.x + 0.8, c.z + 0.3, 40.0, 1.0, 0.0)], Color::WHITE);
        self.solid(c.x, c.z, 0.8, 1.2);
        self.spot(Act::Camp, m.x, m.z, 3.2, "Табір: найм, крам, лікування, відпочинок");
    }

    // ---------- Вільшанське прикордоння ----------
    async fn build_home(&mut self, ld: &Loader) {
        ld.step(0.3, "Саджу ліс").await;
        self.light();
        self.trees();
        ld.step(0.5, "Сію траву").await;
        self.quality();
        ld.step(0.65, "Будую Вільшанку").await;
        self.village();
        self.bridge();
        self.fort();
        self.farm();
        self.start();
        ld.step(0.8, "Кличу людей").await;
        self.people();
        let c = self.chest_at(on(-84.5, -5.0), 60.0, 0.7);
        if g().chest {
            self.open_chest(&c, true);
        }
        self.chest = Some(c);
        self.spot(Act::Chest, -84.5, -5.0, 2.8, "Відкрити скриню");
        self.stones();
        self.finds();
        // дорога далі відкривається, коли заставу звільнено й присягу вирішено
        self.way_out("city", rgb(0.3, 0.75, 1.0), g().stage >= 4, "Увійти в портал: місто Сутінь");
        self.camp(30.0, 66.0, 200.0, rgb(0.75, 0.16, 0.12), rgb(0.92, 0.82, 0.6));
        self.camp(6.0, -76.0, 150.0, rgb(0.16, 0.3, 0.55), rgb(0.9, 0.8, 0.55));
    }
    fn free_spot(&self, x: f32, z: f32, road: f32, river: f32) -> bool {
        const KEEP: [[f32; 3]; 10] = [[84.0, -62.0, 17.0], [-30.0, 22.0, 27.0], [-22.0, -84.0, 27.0], [56.0, 46.0, 20.0], [18.0, -43.5, 17.0], [-64.0, 60.0, 19.0], [0.0, 84.0, 9.0], [50.0, 8.0, 16.0], [-66.0, -78.0, 16.0], [-86.0, -4.0, 9.0]];
        let far = |a: f32, b: f32, r: f32| dist2(x, z, a, b) >= r;
        self.t.open(x, z) < -0.6 && self.quiet(x, z) && self.t.road(x, z) >= road && self.t.river(x, z) >= river && KEEP.iter().all(|k| far(k[0], k[1], k[2])) && self.def.stones.iter().all(|s| far(s.x, s.z, 4.0)) && self.def.boxes.iter().all(|s| far(s.x, s.z, 3.2)) && CAMPS.iter().all(|c| far(c[0], c[1], 9.0))
    }
    fn trees(&mut self) {
        let mut kinds: Map<Vec<Transform3D>> = Map::new();
        let mut used = HashSet::new();
        let mut dens = FastNoiseLite::new_gd();
        dens.set_seed(5);
        dens.set_frequency(0.022);
        for _ in 0..5200 {
            let (x, z) = (self.rr(-124.0, 124.0), self.rr(-124.0, 124.0));
            let edge = x.abs().max(z.abs()) > 88.0;
            if !self.free_spot(x, z, 4.6, 10.5) || dens.get_noise_2d(x, z) < if edge { 0.0 } else { 0.09 } || !cell_free(&used, x, z, 3.4) || self.t.normal(x, z).y < 0.72 {
                continue;
            }
            used.insert(cell_of(x, z, 3.4));
            let burnt = self.t.ash(x, z) > 0.12 || (dist2(x, z, -22.0, -84.0) < 48.0 && self.rng.randf() < 0.7);
            let coin = self.rng.randf() < 0.5;
            let (n, t) = if burnt {
                let s = self.rr(0.6, 0.95);
                (if coin { "DeadTree_1" } else { "DeadTree_3" }, self.plant(x, z, s, 0.1, 0.1))
            } else if y(x, z) > 7.5 || z < -20.0 {
                let s = self.rr(1.0, 1.7);
                (if coin { "Pine_1" } else { "Pine_3" }, self.plant(x, z, s, 0.05, 0.0))
            } else {
                let n = ["CommonTree_1", "CommonTree_3", "CommonTree_5", "Pine_3"][self.rng.randi() as usize % 4];
                let s = self.rr(0.85, 1.35);
                (n, self.plant(x, z, s, 0.05, 0.0))
            };
            kinds.entry(n.into()).or_default().push(t);
            self.solid(x, z, 0.38, 4.0);
        }
        kinds.insert("TwistedTree_1".into(), vec![xf(-90.0, y(-90.0, -8.0) - 0.2, -8.0, 0.0, 0.85)]);
        self.solid(-90.0, -8.0, 1.3, 4.0);
        for (k, l) in kinds {
            let tint = match k.s() {
                "CommonTree_1" => rgb(0.95, 0.95, 0.75),
                "CommonTree_3" => rgb(1.0, 0.9, 0.6),
                "CommonTree_5" => rgb(0.85, 0.95, 0.7),
                "TwistedTree_1" => rgb(0.95, 0.62, 0.5),
                "Pine_1" => rgb(0.8, 0.9, 0.8),
                "Pine_3" => rgb(0.75, 0.9, 0.75),
                _ => Color::WHITE,
            };
            let m = self.mesh_of(&k, 7.0, 0.16, tint, 0.35);
            self.scatter(&m, &l, 96.0, 0.0, true, false);
        }
        let mut rocks: Map<Vec<Transform3D>> = Map::new();
        for _ in 0..190 {
            let (x, z) = (self.rr(-120.0, 120.0), self.rr(-120.0, 120.0));
            if !self.free_spot(x, z, 4.0, 5.5) {
                continue;
            }
            let mut s = self.rr(0.35, 1.0);
            if x.abs().max(z.abs()) > 92.0 {
                s *= 2.6;
            }
            let k = format!("Rock_Medium_{}", self.rng.randi_range(1, 3));
            let t = self.plant(x, z, s, 0.25 * s, 0.3);
            rocks.entry(Id::new(&k)).or_default().push(t);
            self.solid(x, z, 1.35 * s, 3.0);
        }
        for r in [[-93.0, -1.0, 1.5], [-85.0, -12.0, 1.8], [-79.0, -9.0, 1.0], [-94.0, 3.0, 0.9]] {
            let t = self.plant(r[0], r[1], r[2], 0.3, 0.0);
            rocks.entry("Rock_Medium_1".into()).or_default().push(t);
            self.solid(r[0], r[1], 1.3 * r[2], 3.0);
        }
        for (k, l) in rocks {
            let m = self.mesh_of(&k, 1.0, 0.0, Color::WHITE, 0.0);
            self.scatter(&m, &l, 96.0, 0.0, true, false);
        }
        // кущі й папороть
        let mut low: Map<Vec<Transform3D>> = Map::new();
        for _ in 0..1500 {
            let (x, z) = (self.rr(-105.0, 105.0), self.rr(-105.0, 105.0));
            if !self.free_spot(x, z, 3.0, 8.0) || self.t.ash(x, z) > 0.1 || dens.get_noise_2d(x, z) < -0.02 {
                continue;
            }
            let k = ["Bush_Common", "Fern_1", "Fern_1", "Bush_Common_Flowers", "Mushroom_Common", "Plant_7"][self.rng.randi() as usize % 6];
            let s = self.rr(0.45, 0.8) * if k == "Mushroom_Common" { 0.8 } else { 1.0 };
            let t = self.plant(x, z, s, 0.0, 0.0);
            low.entry(k.into()).or_default().push(t);
        }
        for (k, l) in low {
            let m = self.mesh_of(&k, 1.6, 0.06, rgb(0.85, 0.95, 0.7), 0.5);
            self.scatter(&m, &l, 48.0, 65.0, false, false);
        }
    }
    fn village(&mut self) {
        for (x, z, ry, w, d, f, b) in [(-42.0, 12.0, 40.0, 6, 8, 2, true), (-28.0, 6.0, -5.0, 6, 6, 1, false), (-46.0, 30.0, 95.0, 6, 8, 1, true), (-34.0, 42.0, 165.0, 6, 6, 2, true), (-15.0, 38.0, 215.0, 4, 6, 1, false), (-10.0, 21.0, 270.0, 6, 8, 2, true)] {
            self.house(x, z, ry, w, d, f, b, Color::WHITE, false);
        }
        self.props(
            &[
                ("props/Stall_Empty", -26.0, 17.0, 150.0, 1.0, 0.0), ("props/Stall_Cart_Empty", -33.0, 15.0, 200.0, 1.0, 0.0), ("props/FarmCrate_Apple", -25.2, 18.5, 20.0, 1.0, 0.0), ("props/FarmCrate_Carrot", -27.0, 18.9, 70.0, 1.0, 0.0),
                ("props/Barrel_Apples", -23.8, 17.0, 0.0, 1.0, 0.0), ("props/Barrel", -38.5, 18.2, 0.0, 1.0, 0.0), ("props/Barrel", -39.3, 18.9, 40.0, 1.0, 0.0), ("village/Prop_Crate", -13.8, 15.2, 25.0, 0.8, 0.0),
                ("props/Bench", -31.0, 29.5, 20.0, 1.0, 0.0), ("props/Table_Large", -40.0, 26.0, 10.0, 1.0, 0.0), ("props/Bench", -40.0, 27.1, 10.0, 1.0, 0.0), ("props/WeaponStand", -17.2, 28.2, 240.0, 1.0, 0.0), ("props/Dummy", -20.5, 33.5, 30.0, 1.0, 0.0), ("props/Dummy", -18.4, 34.6, 10.0, 1.0, 0.0),
                ("props/Cauldron", -35.5, 33.5, 0.0, 1.0, 0.0), ("village/Prop_Wagon", -21.5, 6.5, 60.0, 1.0, 0.0), ("props/Barrel", -14.4, 28.8, 0.0, 1.0, 0.0), ("props/Anvil_Log", -37.2, 10.6, 0.0, 1.0, 0.0), ("props/Workbench", -36.0, 8.0, 130.0, 1.0, 0.0),
            ],
            Color::WHITE,
        );
        for b in [[-26.0, 17.0, 1.0], [-33.0, 15.0, 1.2], [-40.0, 26.5, 1.2], [-17.2, 28.2, 0.7], [-20.5, 33.5, 0.4], [-18.4, 34.6, 0.4], [-35.5, 33.5, 0.6], [-21.5, 6.5, 1.6], [-23.8, 17.0, 0.45], [-38.9, 18.5, 0.7], [-13.8, 15.2, 0.7], [-36.4, 9.0, 1.0]] {
            self.solid(b[0], b[1], b[2], 1.6);
        }
        // огорожа городу й грядки
        let mut f = vec![];
        let fence = "village/Prop_WoodenFence_Single";
        for i in 0..6 {
            f.push((fence, -56.0 + i as f32 * 2.0, 20.0, 0.0, 1.0, 0.0));
            f.push((fence, -56.0 + i as f32 * 2.0, 30.0, 0.0, 1.0, 0.0));
        }
        for i in 0..5 {
            f.push((fence, -57.0, 21.0 + i as f32 * 2.0, 90.0, 1.0, 0.0));
        }
        for i in 0..24 {
            f.push(("nature/Clover_1", -55.5 + (i % 6) as f32 * 1.8, 22.0 + (i / 6) as f32 * 2.0, i as f32 * 50.0, 0.55, 0.0));
        }
        self.props(&f, Color::WHITE);
        self.fire(on(-35.5, 33.5) + v3(0.0, 0.1, 0.0), 0.5, false);
    }
    /// Настил через річку: дошки по 2 м.
    fn bridge(&mut self) {
        let mut l = vec![];
        let deck = 1.5;
        for i in 0..12 {
            let z = -31.5 + i as f32 * 2.0;
            for x in [-1.0, 1.0] {
                l.push(part("village/Floor_WoodDark", mv(18.0 + x, deck, z)));
            }
            for s in [-2.0, 2.0] {
                l.push(part("village/Prop_WoodenFence_Single", xf(18.0 + s, deck, z, 90.0, 1.0)));
                if i % 2 == 0 {
                    l.push(part("village/Corner_Exterior_Wood", xform(Basis::IDENTITY.scaled(v3(2.2, 1.5, 2.2)), v3(18.0 + s * 0.9, deck - 4.5, z))));
                }
                l.push(part("village/Corner_Exterior_Wood", xform(Basis::from_axis_angle(Vector3::RIGHT, PI / 2.0), v3(18.0 + s, deck - 0.12, z - 1.0))));
            }
        }
        self.add(&merged(&l, Color::WHITE));
        self.wall_box(v3(18.0, deck - 0.2, -20.5), v3(4.2, 0.4, 24.0), 0.0, false);
        for s in [-2.1, 2.1] {
            self.wall_box(v3(18.0 + s, deck + 0.6, -20.5), v3(0.15, 1.4, 24.0), 0.0, false);
        }
    }
    fn fort(&mut self) {
        let tone = rgb(0.42, 0.39, 0.4);
        // мури довкола двору, брама з півдня
        for (x, z, ry, n, s) in [(-41.0, -84.0, 90.0, 12, 0), (-3.0, -84.0, -90.0, 12, 1), (-22.0, -104.0, 0.0, 16, 2), (-34.0, -64.5, 180.0, 5, 4), (-9.5, -64.5, 180.0, 5, 0)] {
            self.ruin(x, z, ry, n, s, tone);
        }
        for (x, z) in [(-41.0, -104.0), (-3.0, -104.0), (-41.0, -65.0), (-3.0, -65.0)] {
            self.tower(x, z, 3, tone, z < -90.0, 0.4);
        }
        // відбудована застава має власні речі
        if g().stage < 4 {
            self.props(
                &[("village/Prop_Wagon", -33.0, -97.0, 30.0, 1.0, 0.0), ("props/WeaponStand", -10.0, -98.0, 200.0, 1.0, 0.0), ("props/Barrel", -8.5, -95.0, 0.0, 1.0, 0.0), ("village/Prop_Crate", -36.5, -90.0, 15.0, 1.0, 0.0), ("village/Prop_Crate", -37.0, -88.4, 50.0, 0.8, 0.0), ("props/Dummy", -7.5, -90.0, 270.0, 1.0, 0.0), ("village/Prop_Brick1", -12.0, -69.0, 0.0, 1.0, 0.0), ("village/Prop_Brick2", -31.0, -69.0, 40.0, 1.0, 0.0)],
                rgb(0.4, 0.36, 0.36),
            );
            for f in [[-36.0, -96.0, 1.6], [-8.0, -76.0, 1.3], [-31.0, -66.5, 1.0], [-13.0, -66.5, 1.0], [-29.0, -101.0, 1.6]] {
                self.fire(on(f[0], f[1]), f[2], true);
            }
        } else {
            self.keep_yard();
        }
    }
    fn farm(&mut self) {
        let tone = rgb(0.36, 0.33, 0.33);
        self.ruin(66.0, 32.0, 160.0, 4, 1, tone);
        self.ruin(70.0, 37.0, 250.0, 3, 0, tone);
        self.props(&[("village/Prop_Wagon", 45.0, 33.5, 70.0, 1.0, 0.0), ("props/Barrel", 63.0, 34.5, 0.0, 1.0, 0.0), ("props/Barrel", 62.0, 34.0, 0.0, 1.0, 0.0), ("village/Prop_Crate", 64.5, 35.5, 30.0, 1.0, 0.0)], tone);
        self.solid(45.0, 33.5, 1.6, 1.6);
        self.solid(62.7, 34.4, 0.9, 1.5);
        let f: Vec<_> = (0..7).map(|i| ("village/Prop_WoodenFence_Single", 44.0 + i as f32 * 2.0, 63.0, 0.0, 1.0, 0.0)).collect();
        self.props(&f, rgb(0.7, 0.65, 0.6));
        self.fire(on(67.0, 34.5), 1.4, true);
    }
    fn start(&mut self) {
        self.props(&[("village/Prop_Wagon", 6.0, 79.5, 120.0, 1.0, 0.0), ("props/Barrel", 3.6, 78.2, 0.0, 1.0, 0.0), ("props/Bag", 4.0, 80.4, 40.0, 1.0, 0.0), ("village/Prop_Crate", 7.6, 82.4, 15.0, 0.8, 0.0)], Color::WHITE);
        self.solid(6.0, 79.5, 1.5, 1.6);
        self.solid(3.6, 78.2, 0.45, 1.2);
        self.fire(on(-2.6, 81.5), 0.7, false);
        // тестова скриня з усім вбранням: прибрати, коли речі розійдуться по завданнях
        self.chest_at(on(-3.6, 77.4), 35.0, 0.6);
        self.spot(Act::Trial, -3.6, 77.4, 2.8, "Тестова скриня: вбрання, коні, рівні");
        // Оленка біля свого воза
        self.npc(&folk("Female_Peasant", "Hair_Long", rgb(0.72, 0.5, 0.24)), 3.4, 82.6, -60.0, "Idle_Talking");
        self.props(&[("props/Bag", 5.2, 83.6, 10.0, 1.0, 0.0), ("props/Stool", 4.4, 83.9, 60.0, 1.0, 0.0)], Color::WHITE);
        self.spot(Act::Tailor, 3.4, 82.6, 2.8, "Поговорити: кравчиня Оленка");
    }
    fn people(&mut self) {
        self.npc(&noble("Hair_Beard Hair_SlickBack", rgb(0.8, 0.79, 0.76)), -29.0, 26.0, 160.0, "Idle_Talking");
        self.npc(&Look { hide: wardrobe("Horns"), right: held("Sword_Bronze", 1.0), ..folk("Male_Knight_Cloth", "Hair_Buzzed Hair_Moustache", rgb(0.2, 0.13, 0.08)) }, -18.6, 26.0, 230.0, "Idle_FoldArms");
        self.npc(&folk("Female_Peasant", "Hair_Long", rgb(0.6, 0.38, 0.18)), -26.3, 15.6, 30.0, "Idle");
        self.npc(&folk("Male_Peasant", "Hair_SlickBack Hair_Beard", rgb(0.3, 0.2, 0.12)), -52.0, 25.0, 90.0, "Farm_Harvest");
        self.npc(&folk("Female_Peasant", "Hair_Bob", rgb(0.2, 0.13, 0.1)), -36.5, 32.2, 40.0, "Fixing_Kneeling");
        self.npc(&folk("Male_Peasant", "Hair_Buzzed", rgb(0.4, 0.26, 0.14)), -31.6, 18.4, 200.0, "Idle_Talking");
        let bow = db::unit("archers").looks[0].left.clone().or_else(|| db::unit("archers").looks[0].right.clone());
        self.npc(&Look { left: bow, ..folk("Female_Ranger", "", Color::WHITE) }, -11.0, 9.0, 170.0, "Idle_FoldArms");
        self.villagers();
        self.spot(Act::Elder, -29.0, 26.0, 3.2, "Поговорити: староста Маркіян");
        self.spot(Act::Recruiter, -18.6, 26.0, 3.2, "Найняти військо: Богдан Кремінь");
        self.spot(Act::Drill, -11.0, 9.0, 3.0, "Навчальний двір: Зоряна");
        self.spot(Act::Seller, -26.3, 15.6, 2.8, "Крамниця: Оляна");
    }
}

pub fn sun_height() -> f32 {
    ((g().clock - 0.25) * TAU).sin()
}
fn night_no() -> i32 {
    let s = g();
    s.day + if s.clock > 0.5 { 1 } else { 0 }
}
pub fn cell_of(x: f32, z: f32, s: f32) -> (i32, i32) {
    ((x / s).floor() as i32, (z / s).floor() as i32)
}
pub fn cell_free(u: &HashSet<(i32, i32)>, x: f32, z: f32, s: f32) -> bool {
    let (a, b) = cell_of(x, z, s);
    !u.contains(&(a, b)) && !u.contains(&(a + 1, b)) && !u.contains(&(a, b + 1))
}

pub fn ring(c: Vector3, r: f32) -> Gd<MeshInstance3D> {
    let mut st = SurfaceTool::new_gd();
    st.begin(mesh::PrimitiveType::TRIANGLE_STRIP);
    for i in 0..=128 {
        let a = TAU * i as f32 / 128.0;
        for q in [0.0, 1.0] {
            let (x, z) = (c.x + a.cos() * (r + q * 0.35), c.z + a.sin() * (r + q * 0.35));
            st.set_uv(v2(i as f32 / 4.0, q));
            st.add_vertex(v3(x, y(x, z).max(WATER) + 0.07 + q * 0.02, z));
        }
    }
    st.set_material(&shader("ring"));
    let mut m = mi(&st.commit().unwrap());
    no_shadow(&mut m);
    m
}

/// Полум'я або дим.
pub struct Puff {
    pub cols: [Color; 3],
    pub life: f32,
    pub vel: f32,
    pub size: f32,
    pub n: i32,
    pub add: bool,
    pub r: f32,
}
pub fn puff(q: &Puff) -> Gd<GpuParticles3D> {
    let mut pm = ParticleProcessMaterial::new_gd();
    pm.set_direction(Vector3::UP);
    pm.set_spread(14.0);
    pm.set_param_min(Parameter::INITIAL_LINEAR_VELOCITY, q.vel * 0.6);
    pm.set_param_max(Parameter::INITIAL_LINEAR_VELOCITY, q.vel);
    pm.set_gravity(v3(0.25, 0.4, 0.0));
    pm.set_emission_shape(EmissionShape::SPHERE);
    pm.set_emission_sphere_radius(q.r);
    pm.set_param_min(Parameter::ANGLE, 0.0);
    pm.set_param_max(Parameter::ANGLE, 360.0);
    let mut cu = Curve::new_gd();
    let pts: &[(f32, f32)] = if q.add { &[(0.0, 0.5), (0.25, 1.0), (1.0, 0.1)] } else { &[(0.0, 0.3), (1.0, 1.0)] };
    for p in pts {
        cu.add_point(v2(p.0, p.1));
    }
    let mut ct = CurveTexture::new_gd();
    ct.set_curve(&cu);
    pm.set_param_texture(Parameter::SCALE, &ct);
    pm.set_color_ramp(&ramp(&[(0.0, q.cols[0]), (0.3, q.cols[1]), (1.0, q.cols[2])]));
    let mut m = sprite_mat(Some(&art::blob()), Color::WHITE, q.add, BillboardMode::PARTICLES);
    m.set_flag(Flags::ALBEDO_FROM_VERTEX_COLOR, true);
    let mut g = particles(&pm, &m, v2(q.size, q.size), q.n, q.life, 24);
    g.set_visibility_aabb(Aabb::new(v3(-6.0, -1.0, -6.0), v3(12.0, 26.0, 12.0)));
    g
}
pub fn ramp(p: &[(f32, Color)]) -> Gd<GradientTexture1D> {
    let mut t = GradientTexture1D::new_gd();
    t.set_gradient(&art::gradient(p));
    t
}
/// Найбільша чіткість світу для вибраної графіки.
pub fn sharpness() -> f32 {
    // екран Mac має вчетверо більше точок, ніж Steam Deck: світ малюємо дрібніше, а написи лишаються чіткими
    let mac = if cfg!(any(target_os = "macos", target_os = "ios")) { (if cfg!(target_os = "ios") { 1000.0 } else { 1200.0 } / DisplayServer::singleton().window_get_size().y.max(1) as f32).clamp(0.5, 1.0) } else { 1.0 };
    mac * if g::cfg().look() == 0 { 0.8 } else { 1.0 }
}
pub fn particles(pm: &Gd<ParticleProcessMaterial>, m: &Gd<StandardMaterial3D>, size: Vector2, n: i32, life: f32, fps: i32) -> Gd<GpuParticles3D> {
    let mut q = QuadMesh::new_gd();
    q.set_size(size);
    q.set_material(m);
    let mut g = GpuParticles3D::new_alloc();
    g.set_amount(n);
    g.set_lifetime(life as f64);
    g.set_pre_process_time(life as f64);
    g.set_fixed_fps(fps);
    g.set_process_material(pm);
    g.set_draw_pass_mesh(0, &q);
    no_shadow(&mut g);
    g
}
thread_local!(static BANNER: std::cell::RefCell<Option<Gd<ArrayMesh>>> = const { std::cell::RefCell::new(None) });
pub fn drop_all() {
    BANNER.with(|f| f.borrow_mut().take());
}
fn tame(n: &Gd<Node>, k: f32) {
    if let Ok(mut m) = n.clone().try_cast::<MeshInstance3D>()
        && m.get_visibility_range_end() == 0.0
        && m.get_visibility_range_begin() == 0.0
        && m.get_mesh().is_some()
    {
        let s = (m.get_global_transform().basis.get_scale() * m.get_aabb().size).length();
        if s > 0.0 && s < 8.0 {
            m.set_visibility_range_end((55.0 + 30.0 * s) * k);
            m.set_visibility_range_end_margin(3.0);
        }
    }
    for c in n.get_children().iter_shared() {
        tame(&c, k);
    }
}
