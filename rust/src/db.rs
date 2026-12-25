//! Дані гри: загони, закляття, бої, спорядження, землі. Самі таблиці лежать у `data/*.json`.
use godot::builtin::{Color, Vector3};
use indexmap::IndexMap;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::borrow::Borrow;
use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::fmt;
use std::ops::Deref;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// Найбільше воїнів в одному загоні.
pub const MAX_STACK: i32 = 10;
pub const HERO: &str = "Ярина Гарт";

/// Короткий ідентифікатор: копіюється, як число, а порівнюється, як рядок.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Id(&'static str);
thread_local!(static NAMES: RefCell<HashSet<&'static str>> = RefCell::new(HashSet::new()));
impl Id {
    pub fn new(s: &str) -> Id {
        NAMES.with(|n| {
            let mut n = n.borrow_mut();
            if let Some(x) = n.get(s) {
                return Id(x);
            }
            let l: &'static str = Box::leak(s.to_owned().into_boxed_str());
            n.insert(l);
            Id(l)
        })
    }
    pub fn s(self) -> &'static str {
        self.0
    }
}
impl Deref for Id {
    type Target = str;
    fn deref(&self) -> &str {
        self.0
    }
}
impl Borrow<str> for Id {
    fn borrow(&self) -> &str {
        self.0
    }
}
impl PartialEq<str> for Id {
    fn eq(&self, o: &str) -> bool {
        self.0 == o
    }
}
impl PartialEq<&str> for Id {
    fn eq(&self, o: &&str) -> bool {
        self.0 == *o
    }
}
impl From<&str> for Id {
    fn from(s: &str) -> Id {
        Id::new(s)
    }
}
impl fmt::Display for Id {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(self.0)
    }
}
impl fmt::Debug for Id {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:?}", self.0)
    }
}
impl<'de> Deserialize<'de> for Id {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        String::deserialize(d).map(|s| Id::new(&s))
    }
}
impl Serialize for Id {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.0)
    }
}

pub type Map<T> = IndexMap<Id, T>;

fn color<'de, D: Deserializer<'de>>(d: D) -> Result<Color, D::Error> {
    let [r, g, b, a] = <[f32; 4]>::deserialize(d)?;
    Ok(Color::from_rgba(r, g, b, a))
}
fn color_opt<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Color>, D::Error> {
    color(d).map(Some)
}
fn vec3<'de, D: Deserializer<'de>>(d: D) -> Result<Vector3, D::Error> {
    let [x, y, z] = <[f32; 3]>::deserialize(d)?;
    Ok(Vector3::new(x, y, z))
}
fn one() -> f32 {
    1.0
}

/// Річ у руці: модель, місце, кути, розмір.
#[derive(Deserialize, Clone, Debug)]
pub struct Held {
    pub model: Id,
    #[serde(deserialize_with = "vec3")]
    pub pos: Vector3,
    #[serde(deserialize_with = "vec3")]
    pub rot: Vector3,
    #[serde(default = "one")]
    pub scale: f32,
}

/// Вигляд одного воїна: людина з частин або звір з файлу.
#[derive(Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Look {
    pub body: Option<Id>,
    pub file: Option<Id>,
    pub parts: Vec<Id>,
    pub hide: Vec<Id>,
    pub hair: Vec<Id>,
    #[serde(deserialize_with = "color_opt")]
    pub hair_col: Option<Color>,
    #[serde(deserialize_with = "color_opt")]
    pub tint: Option<Color>,
    pub right: Option<Held>,
    pub left: Option<Held>,
    pub scale: Option<f32>,
    pub ash: bool,
    pub fog: bool,
    pub frost: bool,
    pub dark: bool,
}
impl Look {
    pub fn size(&self) -> f32 {
        self.scale.unwrap_or(1.0)
    }
}

#[derive(Deserialize, Clone, Debug)]
pub struct Unit {
    #[serde(skip)]
    pub id: Option<Id>,
    pub name: String,
    pub hp: i32,
    pub atk: i32,
    pub def: i32,
    pub dmg: [i32; 2],
    pub spd: i32,
    pub init: i32,
    pub lead: i32,
    pub cost: i32,
    pub trait_name: String,
    pub trait_text: String,
    #[serde(deserialize_with = "color")]
    pub col: Color,
    pub looks: Vec<Look>,
    pub idle: Id,
    pub walk: Id,
    pub hit: Id,
    #[serde(default)]
    pub shoot: Option<Id>,
    #[serde(default)]
    pub react: Option<Id>,
    #[serde(default)]
    pub shots: i32,
    #[serde(default)]
    pub range: i32,
    #[serde(default)]
    pub regen: i32,
    /// Велика істота: на полі видно не більше двох.
    #[serde(default)]
    pub big: i32,
    #[serde(default)]
    pub stone_shot: bool,
    #[serde(default)]
    pub beast: bool,
    #[serde(default)]
    pub magic: bool,
    #[serde(default)]
    pub boss: bool,
    #[serde(default)]
    pub hero: bool,
    #[serde(default)]
    pub ghost: bool,
}

#[derive(Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    #[serde(rename = "self")]
    Own,
    Enemy,
    Ally,
    Passive,
}

#[derive(Deserialize, Debug)]
pub struct Abil {
    pub id: Id,
    pub name: String,
    pub icon: Id,
    pub kind: Kind,
    pub cd: i32,
    /// Чи завершує вміння хід загону.
    pub fin: bool,
    pub text: String,
    #[serde(default)]
    pub ranged: bool,
    #[serde(default)]
    pub reach: Option<i32>,
}

#[derive(Deserialize, Debug)]
pub struct Spell {
    pub name: String,
    pub school: String,
    #[serde(deserialize_with = "color")]
    pub col: Color,
    pub target: Kind,
    pub cost: [i32; 3],
    pub power: [i32; 3],
    /// Опис, де `%d` — сила закляття.
    pub text: String,
}

#[derive(Deserialize, Debug)]
pub struct Path {
    pub name: String,
    #[serde(deserialize_with = "color")]
    pub col: Color,
}

#[derive(Deserialize, Debug)]
pub struct Talent {
    pub path: Id,
    pub ring: i32,
    pub icon: Id,
    pub name: String,
    pub text: String,
}

#[derive(Deserialize, Debug)]
pub struct Block {
    pub c: i32,
    pub r: i32,
    pub kind: Id,
}

#[derive(Deserialize, Debug)]
pub struct BattleDef {
    pub name: String,
    pub intro: String,
    pub enemies: Vec<(Id, i32)>,
    #[serde(default)]
    pub army: Vec<(Id, i32)>,
    pub gold: i32,
    pub xp: i32,
    #[serde(default)]
    pub drill: bool,
    #[serde(default)]
    pub night: bool,
    #[serde(default)]
    pub loot: Option<Id>,
    /// Еліпси поля: центр і радіуси в клітинках.
    pub shape: Vec<[f32; 4]>,
    pub block: Vec<Block>,
}

#[derive(Deserialize, Debug)]
pub struct Weapon {
    pub model: Id,
    #[serde(deserialize_with = "color")]
    pub tint: Color,
    pub scale: f32,
}
#[derive(Deserialize, Clone, Debug)]
pub struct Wear {
    pub outfit: Id,
    pub parts: Vec<Id>,
    #[serde(deserialize_with = "color")]
    pub tint: Color,
    pub metal: bool,
}

#[derive(Deserialize, Debug)]
pub struct Item {
    pub name: String,
    pub slot: Id,
    pub rar: usize,
    pub price: i32,
    pub icon: Id,
    pub stats: Map<i32>,
    #[serde(default)]
    pub set: Option<Id>,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub weapon: Option<Weapon>,
    #[serde(default)]
    pub wear: Option<Wear>,
    #[serde(default, deserialize_with = "color_opt")]
    pub col: Option<Color>,
}

#[derive(Deserialize, Debug)]
pub struct Set {
    pub name: String,
    /// Кількість речей -> прибавка.
    pub bonus: Map<Map<i32>>,
}
#[derive(Deserialize, Debug)]
pub struct Rarity {
    pub name: String,
    #[serde(deserialize_with = "color")]
    pub col: Color,
}
/// Слот спорядження: у якого ключа яка річ лежить.
#[derive(Deserialize, Debug)]
pub struct Slot {
    pub key: Id,
    pub kind: Id,
    pub name: String,
    pub horse: bool,
    pub icon: Id,
}

#[derive(Deserialize, Debug)]
pub struct Town {
    pub name: String,
    pub x: f32,
    pub z: f32,
}
#[derive(Deserialize, Debug)]
pub struct SiteDef {
    pub id: Id,
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
}
#[derive(Deserialize, Debug)]
pub struct Stone {
    pub x: f32,
    pub z: f32,
    pub name: String,
}
#[derive(Deserialize, Debug)]
pub struct Find {
    pub kind: Id,
    pub x: f32,
    pub z: f32,
}
#[derive(Deserialize, Debug)]
pub struct ChestDef {
    pub key: Id,
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
    pub gold: i32,
    pub items: Vec<Id>,
}
#[derive(Deserialize, Debug)]
pub struct LandDef {
    pub title: String,
    pub town: Town,
    pub riding: bool,
    pub music: Id,
    pub cycle: bool,
    pub stone_base: i32,
    pub pref: Id,
    pub sites: Vec<SiteDef>,
    pub stones: Vec<Stone>,
    pub finds: Vec<Find>,
    pub boxes: Vec<ChestDef>,
}

#[derive(Deserialize)]
pub struct Units {
    pub units: Map<Unit>,
    pub abil: Map<Abil>,
    pub recruits: Vec<Id>,
    pub recruits_city: Vec<Id>,
    pub recruits_snow: Vec<Id>,
    pub recruits_camp: Vec<Id>,
}
#[derive(Deserialize)]
pub struct Magic {
    pub spells: Map<Spell>,
    pub paths: Map<Path>,
    pub talents: Map<Talent>,
}
#[derive(Deserialize)]
struct Battles {
    battles: Map<BattleDef>,
}
#[derive(Deserialize)]
pub struct Items {
    pub items: Map<Item>,
    pub sets: Map<Set>,
    pub slots: Map<String>,
    pub stat_names: Map<String>,
    pub rarity: Vec<Rarity>,
    pub equip: Vec<Slot>,
}
#[derive(Deserialize)]
struct WorldData {
    lands: Map<LandDef>,
    notes: Vec<(String, String)>,
}

pub struct Db {
    pub u: Units,
    pub m: Magic,
    pub battles: Map<BattleDef>,
    pub i: Items,
    pub lands: Map<LandDef>,
    pub notes: Vec<(String, String)>,
}

thread_local! {
    static DB: &'static Db = Box::leak(Box::new(load()));
    static HERO_UNIT: Cell<Option<&'static Unit>> = const { Cell::new(None) };
}

fn load() -> Db {
    fn p<T: for<'a> Deserialize<'a>>(n: &str, s: &str) -> T {
        serde_json::from_str(s).unwrap_or_else(|e| panic!("data/{n}.json: {e}"))
    }
    let mut u: Units = p("units", include_str!("../data/units.json"));
    for (k, v) in u.units.iter_mut() {
        v.id = Some(*k);
    }
    let b: Battles = p("battles", include_str!("../data/battles.json"));
    let w: WorldData = p("world", include_str!("../data/world.json"));
    Db { u, m: p("magic", include_str!("../data/magic.json")), battles: b.battles, i: p("items", include_str!("../data/items.json")), lands: w.lands, notes: w.notes }
}

pub fn db() -> &'static Db {
    DB.with(|d| *d)
}

/// Картка загону. Картка Ярини залежить від рівня й речей, її оновлює `g::sync`.
pub fn unit(id: &str) -> &'static Unit {
    if id == "hero"
        && let Some(h) = HERO_UNIT.get()
    {
        return h;
    }
    db().u.units.get(id).unwrap_or_else(|| panic!("немає загону {id}"))
}
pub fn set_hero(u: Unit) {
    HERO_UNIT.set(Some(Box::leak(Box::new(u))));
}
pub fn abil(id: &str) -> Option<&'static Abil> {
    db().u.abil.get(id)
}
pub fn item(id: &str) -> &'static Item {
    db().i.items.get(id).unwrap_or_else(|| panic!("немає речі {id}"))
}
pub fn spell(id: &str) -> &'static Spell {
    &db().m.spells[id]
}
pub fn battle(id: &str) -> &'static BattleDef {
    db().battles.get(id).unwrap_or_else(|| panic!("немає бою {id}"))
}
pub fn rarity(id: &str) -> &'static Rarity {
    &db().i.rarity[item(id).rar]
}

pub fn stat_text(st: &Map<i32>) -> String {
    let n = &db().i.stat_names;
    st.iter().map(|(k, v)| format!("{} +{}{}", n[k], v, if *k == "ride" || *k == "spoils" { "%" } else { "" })).collect::<Vec<_>>().join(", ")
}

/// Груба сила загону: для порівняння армій і рішень суперника.
pub fn power(id: &str, n: i32) -> f32 {
    let u = unit(id);
    let d = (u.dmg[0] + u.dmg[1]) as f32 * 0.5;
    let k = if u.shots > 0 { 1.25 } else { 1.0 };
    n as f32 * (u.hp as f32 * d * (1.0 + 0.05 * u.atk as f32) * (1.0 + 0.05 * u.def as f32)).sqrt() * k
}

pub fn rating(mine: f32, theirs: f32) -> (&'static str, Color) {
    let r = theirs / mine.max(1.0);
    match r {
        r if r < 0.6 => ("Легкий бій", Color::from_rgb(0.5, 0.85, 0.45)),
        r if r < 0.95 => ("Посильний бій", Color::from_rgb(0.75, 0.85, 0.4)),
        r if r < 1.3 => ("Важкий бій", Color::from_rgb(1.0, 0.7, 0.3)),
        _ => ("Смертельна небезпека", Color::from_rgb(1.0, 0.35, 0.25)),
    }
}
