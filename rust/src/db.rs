//! Дані гри: загони, закляття, бої, спорядження, землі. Самі таблиці лежать у `data/*.json`.
use godot::builtin::{Color, Vector3};
use crate::files;
use indexmap::IndexMap;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::borrow::Borrow;
use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::fmt;
use std::ops::Deref;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// Найбільше воїнів в одному загоні.
/// Скільки воїнів тримає один слот: у строю раніше зупинить лідерство.
pub const MAX_STACK: i32 = 10;
/// Скільки воїнів щонайбільше тримає загін такого рангу.
pub const MOST: [i32; 6] = [10, 10, 10, 9, 6, 3];
/// Скільки загонів однієї раси треба, щоб подіяла риса народу.
pub const KIN: usize = 3;
pub fn most(id: &str) -> i32 {
    MOST[unit(id).tier.clamp(0, 5) as usize]
}
/// П'ять рангів військ. Один воїн вищого рангу вартий трьох нижчого: і силою, і лідерством.
pub const TIERS: [(&str, &str, &str); 6] = [
    ("", "", ""),
    ("I", "базовий", "Прості воїни, їх у загоні багато."),
    ("II", "кращий", "Навчені бійці. Один вартий приблизно трьох базових."),
    ("III", "середній", "Досвідчені майстри. Один вартий приблизно трьох із рангу II."),
    ("IV", "високий", "Велетні, змії й легенди. Один вартий приблизно трьох із рангу III."),
    ("V", "ультра", "Ті, про кого складають пісні. Один вартий приблизно трьох із рангу IV і сам важить, як цілий загін."),
];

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
    /// Голова з теки heroes замість спільної.
    pub face: Option<Id>,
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
    /// Кольори частин моделі, що прийшла без власних.
    pub paint: Vec<[f32; 4]>,
    /// Висота над землею для крилатих.
    pub lift: f32,
    pub ash: bool,
    pub fog: bool,
    pub frost: bool,
    pub dark: bool,
    /// Грозова луска змія.
    pub storm: bool,
    /// Істота, збудована кодом: clay, iron, bronze, first, stone, fire, ice, wind, light, dark.
    pub build: Option<Id>,
    /// Істота з теки beasts; `scale` тоді — її висота в метрах.
    pub beast: Option<Id>,
    /// Камінь або кістка замість шкіри.
    pub stone: bool,
    pub bone: bool,
    /// Живе дерево: oak, swamp, ember; rock — велет без гілля.
    pub bark: Option<Id>,
    /// Довжина хутра відносно висоти звіра.
    pub fur: f32,
    /// Під вершником: модель, розмір, місце сідла (висота, вперед).
    pub mount: Option<Mount>,
    /// Оздоби: плащ, хутро, кристали тощо (див. trim.rs); `+назва|…` і `~вид|…` — з folk.rs.
    pub trim: Vec<String>,
    /// Народ: будова тіла (elf, dwarf, orc, goblin, …), голова з теки races, барва шкіри (прозорість — сила) й очей (прозорість — світло).
    pub folk: Option<Id>,
    pub head: Option<Id>,
    #[serde(deserialize_with = "color_opt")]
    pub skin: Option<Color>,
    #[serde(deserialize_with = "color_opt")]
    pub eyes: Option<Color>,
    /// Голі частини тіла: Torso, Arms, Legs, Feet.
    pub bare: Vec<Id>,
    /// Без одягу взагалі: лише те, що назвали.
    pub naked: bool,
    /// Кістяк чи інша постать, виліплена на людському скелеті, та її колір із силою світла.
    pub frame: Option<Id>,
    pub frame_col: Option<[f32; 4]>,
}
#[derive(Deserialize, Clone, Debug)]
pub struct Mount {
    pub file: Id,
    pub scale: f32,
    pub seat: [f32; 2],
    #[serde(default)]
    pub paint: Vec<[f32; 4]>,
    /// Оздоби звіра (див. `gear` в beast.rs) і решта залоги: хто ще сидить на спині.
    #[serde(default)]
    pub trim: Vec<String>,
    #[serde(default)]
    pub crew: Vec<Crew>,
}
/// Ще один вершник: вигляд, місце таза й поворот у градусах.
#[derive(Deserialize, Clone, Debug)]
pub struct Crew {
    pub look: Look,
    pub at: [f32; 3],
    #[serde(default)]
    pub yaw: f32,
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
    /// Служать лише цьому героєві.
    #[serde(default)]
    pub only: Option<Id>,
    /// Скільки здоров'я кожен воїн сам повертає пораненому загонові на початку ходу.
    #[serde(default)]
    pub tend: i32,
    /// Ранг 1..4; 0 — ватажки та ті, кого не наймають.
    #[serde(default)]
    pub tier: i32,
    /// Сила одного воїна до появи рангів: потрібна лише старим збереженням.
    #[serde(default)]
    pub was: f32,
    /// Велика істота.
    #[serde(default)]
    pub big: i32,
    /// Довжина й ширина постаті в спокої, м (без побільшення в бою): за ними постать вміщується на клітинку.
    #[serde(default)]
    pub span: Option<[f32; 2]>,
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
    /// Особливості: pierce, swift, fly, poison, leech, daze, hunter, calm, shield.
    #[serde(default)]
    pub tags: Vec<Id>,
    /// Висота прапорця над загоном; без неї рахується за виглядом.
    #[serde(default)]
    pub tall: Option<f32>,
    /// Шанси й частки у відсотках: сильний удар, блок, повернення здоров'я, менша шкода, сильніше лікування.
    #[serde(skip)]
    pub crit: i32,
    #[serde(skip)]
    pub block: i32,
    #[serde(skip)]
    pub drain: i32,
    /// Частка здоров'я, що вертається щораунду.
    #[serde(skip)]
    pub mend: i32,
    #[serde(skip)]
    pub res: i32,
    #[serde(skip)]
    pub heal: i32,
    /// Додаткові відповіді за раунд.
    #[serde(skip)]
    pub retal: i32,
    /// Дві гілки, з яких обирає гвардія.
    #[serde(default)]
    pub ways: Vec<Way>,
    /// Народ: el, dk, gn, or, gb, dm, un, an.
    #[serde(default)]
    pub race: Option<Id>,
    /// Більше не наймають; лишився для старих боїв і збережень.
    #[serde(default)]
    pub retired: bool,
}
/// Народ і його риса: діє, коли у війську три й більше його загони.
#[derive(Deserialize)]
pub struct Race {
    pub name: String,
    pub land: Id,
    pub icon: Id,
    #[serde(deserialize_with = "color")]
    pub col: Color,
    pub trait_name: String,
    pub trait_text: String,
}
/// Гілка поліпшення загону: відсотки здоров'я й шкоди, прибавки, нові особливості.
#[derive(Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Way {
    pub name: String,
    pub hp: i32,
    pub dmg: i32,
    pub atk: i32,
    pub def: i32,
    pub spd: i32,
    pub init: i32,
    pub shots: i32,
    pub range: i32,
    pub regen: i32,
    pub tags: Vec<Id>,
}
impl Way {
    /// Опис гілки словами.
    pub fn tell(&self) -> String {
        let mut l: Vec<String> = vec![];
        for (n, v, p) in [("здоров'я", self.hp, "%"), ("шкода", self.dmg, "%"), ("атака", self.atk, ""), ("захист", self.def, ""), ("хід", self.spd, ""), ("черга", self.init, ""), ("постріли", self.shots, ""), ("дальність", self.range, "")] {
            if v != 0 {
                l.push(format!("{n} +{v}{p}"));
            }
        }
        if self.regen > 0 {
            l.push(format!("загоює {} здоров'я щораунду", self.regen));
        }
        for t in &self.tags {
            l.push(
                match t.s() {
                    "pierce" => "захист цілі рахується наполовину",
                    "poison" => "удари отруюють",
                    "leech" => "третина шкоди повертається здоров'ям",
                    "daze" => "удари вкорочують хід цілі вдвічі",
                    "hunter" => "проти звірів шкода +30%",
                    "calm" => "прокляття, отрута й пута діють удвічі коротше",
                    "shield" => "стріли шкодять на 35% менше",
                    "swift" => "вороги не відповідають на удари",
                    "first" => "перший удар у бою на 40% сильніший",
                    "stun" => "20% шансу приголомшити ціль",
                    "dodge" => "20% шансу ухилитися: шкода вдвічі менша",
                    "steady" => "постріл без руху на 25% сильніший",
                    "brave" => "після втрати половини здоров'я шкода +30%",
                    "hush" => "ворог на хід довше чекає на своє вміння",
                    "thorns" => "хто б'є впритул, отримує назад 20% шкоди",
                    "beacon" => "влучна ціль до кінця раунду отримує на 10% більше шкоди",
                    "banner" => "союзники поруч б'ють на 12% сильніше",
                    "far" => "відстань не послаблює пострілів",
                    "chain" => "чверть шкоди перескакує на ще одного ворога",
                    "focus" => "кожен постріл у ту саму ціль на 12% сильніший",
                    "echo" => "вороги поруч із ціллю отримують 25% шкоди",
                    "twin" => "25% шансу стріляти двічі",
                    "both" => "упритул б'ються на повну силу",
                    _ => "літають",
                }
                .into(),
            );
        }
        l.join(", ")
    }
}
impl Unit {
    pub fn is(&self, t: &str) -> bool {
        self.tags.iter().any(|x| *x == *t)
    }
    /// Кому пасує вміння чи риса: all, melee, ranged, heal, magic, beast, hero.
    pub fn role(&self, r: &str) -> bool {
        let mend = self.id.and_then(|i| abil(&i)).is_some_and(|a| a.id == "mend");
        match r {
            "hero" => self.hero,
            _ if self.hero => false,
            "all" | "any" => true,
            "melee" => self.shots == 0 && !self.beast,
            "ranged" => self.shots > 0 && !self.magic,
            "magic" => self.magic,
            "beast" => self.beast,
            "heal" => mend,
            _ => false,
        }
    }
    /// Додає прибавку: здоров'я й шкода у відсотках, решта числом.
    pub fn grow(&mut self, k: &str, v: i32) {
        let up = |x: i32| (x as f32 * (1.0 + v as f32 / 100.0)).round() as i32;
        match k {
            "hp" => self.hp = up(self.hp).max(self.hp + (v > 0) as i32),
            "dmg" => self.dmg = [up(self.dmg[0]), up(self.dmg[1]).max(self.dmg[1] + (v > 0) as i32)],
            "atk" => self.atk += v,
            "def" => self.def += v,
            "spd" => self.spd += v,
            "init" => self.init += v,
            "regen" => self.regen += v,
            "shots" if self.shots > 0 => self.shots += v,
            "range" if self.shots > 0 => self.range += v,
            "crit" => self.crit += v,
            "block" => self.block += v,
            "drain" => self.drain += v,
            "mend" => self.mend += v,
            "res" => self.res += v,
            "heal" => self.heal += v,
            "retal" => self.retal += v,
            _ => {}
        }
    }
    pub fn height(&self) -> f32 {
        self.tall.unwrap_or(2.0 * self.looks[0].size())
    }
}

#[derive(Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    #[serde(rename = "self")]
    Own,
    Enemy,
    Ally,
    Cell,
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
    /// Сила: відсоток шкоди удару або здоров'я за одного воїна.
    #[serde(default = "full")]
    pub n: i32,
}
fn full() -> i32 {
    100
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
    pub icon: Id,
    /// Ціна сувою в крамниці.
    pub price: i32,
    /// Опис, де `%d` — сила закляття.
    pub text: String,
}


/// Гілка дерева вмінь: `pool` каже, чиї очки вона бере — війська чи героїні.
#[derive(Deserialize, Debug)]
pub struct Branch {
    pub name: String,
    pub icon: Id,
    #[serde(deserialize_with = "color")]
    pub col: Color,
    pub pool: Id,
}
#[derive(Deserialize, Debug)]
pub struct Skill {
    pub b: usize,
    /// Стовпчик і рядок у гілці.
    pub p: [i32; 2],
    pub icon: Id,
    pub name: String,
    /// Опис, де `%` — значення рангу, а `%%` — знак відсотка.
    pub text: String,
    /// Значення для кожного рангу.
    pub vals: Vec<i32>,
    pub req: Vec<(Id, usize)>,
    /// Показник, до якого вміння просто додає значення.
    #[serde(default)]
    pub stat: Option<Id>,
    /// Вміння лише цієї героїні.
    #[serde(default)]
    pub hero: Option<Id>,
    /// Вміння лише цього класу.
    #[serde(default)]
    pub class: Option<Id>,
    /// Що й кому додає: «melee.dmg», «all.hp», «stat.mana_max».
    #[serde(default)]
    pub eff: Map<i32>,
    /// Бойова дія, яку відкриває вміння.
    #[serde(default)]
    pub abil: Option<Id>,
}
impl Skill {
    pub fn tell(&self, rank: usize) -> String {
        let v = self.vals[rank.clamp(1, self.vals.len()) - 1].to_string();
        self.text.replace("%%%", "\u{1}%%").replace("%%", "\u{2}").replace('%', &v).replace('\u{1}', &v).replace('\u{2}', "%")
    }
}
/// Героїня на вибір.
#[derive(Deserialize, Debug)]
pub struct HeroDef {
    pub name: String,
    pub last: String,
    /// Основа для відмінків: «Ярин» + «а», «и», «у», «о».
    pub stem: String,
    /// Відмінки чоловічого імені: хто, кого, кому, бачу кого, ким, гей.
    #[serde(default)]
    pub cases: Vec<String>,
    pub title: String,
    pub bio: String,
    pub act: Id,
    pub perk: String,
    pub stats: Map<i32>,
    /// Прибавка до пострілів війська у відсотках.
    #[serde(default)]
    pub shot: i32,
    pub hair: Id,
    #[serde(deserialize_with = "color")]
    pub hair_col: Color,
    #[serde(deserialize_with = "color")]
    pub hair_tip: Color,
    /// Чоловік: своя постава й «прийшов» замість «прийшла».
    #[serde(default)]
    pub man: bool,
    #[serde(deserialize_with = "color")]
    pub tint: Color,
    /// Одяг, у якому вона починає, і барва, що лягає на все її вбрання.
    pub garb: Id,
    #[serde(deserialize_with = "color")]
    pub dye: Color,
    #[serde(default)]
    pub size: Option<f32>,
    /// Те, за чим її впізнають: плащ, пір'я, хутро, руни.
    pub trim: Vec<String>,
    pub army: Vec<(Id, i32)>,
    /// Загін, який завжди йде з нею понад три обрані.
    #[serde(default)]
    pub extra: Option<(Id, i32)>,
    pub eq: String,
    pub spells: Map<i32>,
}
/// Клас героїні.
#[derive(Deserialize, Debug)]
pub struct ClassDef {
    pub name: String,
    pub icon: Id,
    pub text: String,
    pub stats: Map<i32>,
    #[serde(default)]
    pub hpoints: i32,
    #[serde(default)]
    pub spell: Option<Id>,
    #[serde(default)]
    pub army: Option<(Id, i32)>,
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
    /// Вороги повертаються сюди згодом.
    #[serde(default)]
    pub again: bool,
    #[serde(default)]
    pub loot: Option<Id>,
    /// Вишкіл ворогів: частка їхнього здоров'я й шкоди, %.
    #[serde(default = "full")]
    pub hard: i32,
    /// Скільки рунних кристалів дає перша перемога.
    #[serde(default)]
    pub gems: i32,
    /// Ватажок (перший у списку ворогів) має другу фазу.
    #[serde(default)]
    pub phase2: Option<Phase>,
    /// Мета, коли просто перемогти замало.
    #[serde(default)]
    pub goal: Option<crate::battle::goal::Goal>,
    /// Поле рядками, перший — бік ворога: пробіл — поза полем, крапка — вільно, літера — перешкода з `battle::BLOCKS`.
    pub map: Vec<String>,
}

/// Друга фаза: на якій частці здоров'я (%), що каже, кого кличе, чим сильнішає (rage, heal, def, spd).
#[derive(Deserialize, Debug)]
pub struct Phase {
    pub at: i32,
    /// Власне ім'я ватажка й у скільки разів (%) він дужчий за звичайного.
    #[serde(default)]
    pub name: String,
    #[serde(default = "full")]
    pub might: i32,
    #[serde(default)]
    pub say: String,
    #[serde(default)]
    pub summon: Vec<(Id, i32)>,
    #[serde(default)]
    pub buff: Map<i32>,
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
    #[serde(default)]
    pub metal: bool,
    /// Оздоби, що приходять разом із річчю: плащ, хутро, наплічники.
    #[serde(default)]
    pub trim: Vec<String>,
}

#[derive(Deserialize, Debug)]
pub struct Item {
    pub name: String,
    pub slot: Id,
    pub rar: usize,
    pub price: i32,
    pub icon: Id,
    pub stats: Map<i32>,
    /// Особливі властивості: «хто.що» для загонів і «sk.вміння» для прибавок до вмінь.
    #[serde(default)]
    pub eff: Map<i32>,
    /// Ті самі властивості словами.
    #[serde(default)]
    pub perk: String,
    #[serde(default)]
    pub set: Option<Id>,
    /// Річ із давніх версій: здобути її вже не можна, але хто мав, той має.
    #[serde(default)]
    pub old: bool,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub weapon: Option<Weapon>,
    #[serde(default)]
    pub wear: Option<Wear>,
    #[serde(default, deserialize_with = "color_opt")]
    pub col: Option<Color>,
}

impl Item {
    pub fn rarity_col(&self) -> Color {
        db().i.rarity[self.rar].col
    }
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
    #[serde(default)]
    pub gems: i32,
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
    /// Рівні майданчики далеких теренів: x, z, радіус, спад, висота.
    pub flats: Vec<[f32; 5]>,
    pub roads: Vec<Vec<[f32; 2]>>,
    pub zones: Vec<Zone>,
    pub pois: Vec<Poi>,
    pub camps: Vec<Mark>,
    /// Земля з даних: рельєф, барви й оздоба, з яких її будує `wild.rs`.
    #[serde(default)]
    pub wild: Option<WildDef>,
}
/// Нова земля: коридор від брами до брами через зали й кишені. Файл пише `dev/lands.py`.
#[derive(Deserialize, Debug)]
pub struct WildDef {
    /// Чий набір неба, звуків і живності брати за основу.
    pub base: Id,
    /// Половина сторони, м (кратна 64).
    pub size: i32,
    /// Головна дорога від входу до фіналу.
    pub path: Vec<[f32; 2]>,
    /// Коротша назва раси чи краю для пам'ятників: el, gn, salt…
    pub kin: Id,
    pub walls: Id,
    /// Що лежить унизу: water, lava, glow, ash, cloud; порожньо, якщо нічого.
    #[serde(default)]
    pub liquid: String,
    #[serde(default)]
    pub tone: WildTone,
    /// Рукотворна середина перших земель: x0, z0, x1, z1. Її рельєф рахує сама земля, коридори починаються за нею.
    #[serde(default)]
    pub heart: Option<[f32; 4]>,
    /// Дороги коридору: x, z, висота, півширина.
    pub lanes: Vec<Vec<[f32; 4]>>,
    /// Зали: x, z, півосі, поворот у градусах, висота, 1 якщо прямокутна.
    pub halls: Vec<[f32; 7]>,
    pub outs: Vec<Out>,
    /// Розколини впоперек усього: лінія, півширина, дно, крутість.
    #[serde(default)]
    pub cuts: Vec<Cut>,
    /// Пагорби за межею коридору: x, z, радіус, висота, крутість 0..1.
    #[serde(default)]
    pub mounds: Vec<[f32; 5]>,
    #[serde(default)]
    pub decks: Vec<DeckDef>,
    #[serde(default)]
    pub roof: Option<Roof>,
    pub gate_in: [f32; 2],
    pub gate_out: [f32; 2],
    /// Рівні досяжні місця для мешканців, завдань і боїв.
    pub spots: Map<[f32; 2]>,
    #[serde(default)]
    pub decor: Vec<Decor>,
    #[serde(default)]
    pub scatter: Vec<Scatter>,
    /// Завали на зрізах: зникають, коли здолано названого ворога.
    #[serde(default)]
    pub seals: Vec<Seal>,
    /// Світло без речі: x, висота над землею, z, барва, сила, відстань.
    #[serde(default)]
    pub lamps: Vec<[f32; 8]>,
}
/// Змінене обличчя землі: 1 правда відкрита, 2 після кінця. Файл пише `dev/faces.py`.
#[derive(Deserialize, Debug, Default)]
#[serde(default)]
pub struct Turn {
    /// Небо дня, вечора й ночі.
    pub sky: Option<SkyDef>,
    pub dusk: Option<SkyDef>,
    pub night: Option<SkyDef>,
    pub fog: Option<f32>,
    /// Барва сонця й множник сили.
    pub sun: Option<C4>,
    pub amb: Option<f32>,
    pub sat: Option<f32>,
    /// Замість звичних часток у повітрі: попіл, пелюстки, краплі.
    pub fall: Option<Fall>,
    /// Без жодних часток.
    pub still: bool,
    /// Туман над землею лишається.
    pub mist: Option<C4>,
    /// Барви, жили й шапки нових земель.
    pub paint: Map<Vec<f32>>,
    /// Відтінок ґрунту всієї землі з часткою.
    pub soil: C4,
    /// Де розтав сніг: x, z, радіус.
    pub melt: Vec<[f32; 3]>,
    /// Вода відступила: вище цього рівня все як було, нижче дно підіймається; друге число каже, яка частка глибини лишилася.
    pub drain: Option<[f32; 2]>,
    /// Відтінок листя.
    pub leaf: Option<C3>,
    /// Одна порода замість іншої.
    pub swap: Map<Id>,
    /// Чого вже немає: початки назв.
    pub hide: Vec<Id>,
    pub decks: Vec<DeckDef>,
    pub decor: Vec<Decor>,
    pub scatter: Vec<Scatter>,
    /// Хутори стоять згорілими, люди прозорі.
    pub burnt: bool,
    /// Барви землі з даних, уже з правками.
    #[serde(skip)]
    pub tone: Option<WildTone>,
}
/// Що стоїть за межею коридору в цій стороні землі.
#[derive(Deserialize, Debug)]
pub struct Out {
    pub x: f32,
    pub z: f32,
    pub r: f32,
    /// Висота стін над дорогою; якщо є `to`, земля натомість спадає до цієї висоти.
    #[serde(default)]
    pub up: f32,
    #[serde(default)]
    pub to: Option<f32>,
    /// На скількох метрах стіна сягає висоти.
    pub soft: f32,
    #[serde(default)]
    pub rough: f32,
    /// Висота далеких верхів.
    #[serde(default)]
    pub peak: f32,
    /// Висота уступів, 0 без них.
    #[serde(default)]
    pub step: f32,
    /// Нерівність самої дороги.
    #[serde(default)]
    pub floor: f32,
    pub tint: [f32; 4],
}
#[derive(Deserialize, Debug)]
pub struct Cut {
    pub p: Vec<[f32; 2]>,
    pub w: f32,
    pub to: f32,
    pub soft: f32,
}
#[derive(Deserialize, Debug)]
pub struct DeckDef {
    pub a: [f32; 3],
    pub b: [f32; 3],
    pub w: f32,
    pub kind: Id,
    /// Наскільки середина вища за краї; від'ємне провисає.
    #[serde(default)]
    pub arc: f32,
    /// Скільки метрів з кожного краю міст лежить рівно на землі.
    #[serde(default = "lap")]
    pub lap: f32,
    /// Міст з'являється, коли здолано цього ворога.
    #[serde(default)]
    pub need: Option<Id>,
}
#[derive(Deserialize, Debug)]
pub struct Seal {
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
    /// Півширина проходу.
    pub w: f32,
    pub need: Id,
    pub kind: Id,
}
#[derive(Deserialize, Debug)]
pub struct Roof {
    /// Висота склепіння над дорогою й розмах його нерівностей.
    pub y: f32,
    pub rough: f32,
    /// Де є склепіння: x, z, радіус. Порожньо, якщо всюди.
    #[serde(default)]
    pub areas: Vec<[f32; 3]>,
}
#[derive(Deserialize, Debug)]
pub struct Decor {
    pub kind: Id,
    pub x: f32,
    pub z: f32,
    #[serde(default)]
    pub yaw: f32,
    #[serde(default = "whole")]
    pub s: f32,
    /// Підняти чи втопити, м; у воді й хмарах лік іде від поверхні, якщо `float`.
    #[serde(default)]
    pub dy: f32,
    #[serde(default)]
    pub float: bool,
    /// Нахил у градусах.
    #[serde(default)]
    pub lean: f32,
    /// Висить під склепінням.
    #[serde(default)]
    pub hang: bool,
}
fn lap() -> f32 {
    1.4
}
fn whole() -> f32 {
    1.0
}
#[derive(Deserialize, Debug)]
pub struct Scatter {
    pub kind: Id,
    pub n: i32,
    pub s: [f32; 2],
    /// Смуга від краю коридору: від'ємні метри всередині, додатні за ним.
    pub band: [f32; 2],
    /// Найменша відстань між сусідами.
    #[serde(default)]
    pub gap: f32,
    /// Які висоти годяться.
    #[serde(default)]
    pub alt: Option<[f32; 2]>,
    /// Найкрутіший схил: 1 рівне, 0 стрімке.
    #[serde(default)]
    pub flat: f32,
    #[serde(default)]
    pub sink: f32,
    #[serde(default)]
    pub lean: f32,
    #[serde(default)]
    pub tint: Option<[f32; 3]>,
    /// Лише в цих краях.
    #[serde(default)]
    pub zones: Vec<Id>,
    /// Звідки видно, м; 0 завжди.
    #[serde(default)]
    pub far: f32,
    /// Висить під склепінням.
    #[serde(default)]
    pub hang: bool,
    /// Обличчям до коридору.
    #[serde(default)]
    pub face: bool,
    /// Плаває на поверхні рідини.
    #[serde(default)]
    pub float: bool,
    #[serde(default)]
    pub dy: [f32; 2],
}
type C3 = [f32; 3];
type C4 = [f32; 4];
/// Барви землі.
#[derive(Deserialize, Clone, Debug, Default)]
pub struct WildTone {
    pub low: C3,
    pub high: C3,
    pub path: C3,
    pub path2: C3,
    pub rock: C3,
    pub rock2: C3,
    pub shore: C3,
    /// Візерунок ґрунту й дороги: 0 трава, 1 стежка, 2 скеля, 3 пісок, 4 сніг, 5 болото, 6 бруківка, 7 попіл.
    pub face: f32,
    pub road: f32,
    #[serde(default)]
    pub gloss: f32,
    /// Жили, що світяться: барва й сила.
    #[serde(default)]
    pub vein: C4,
    /// Шапки на рівному верху скель: барва й частка.
    #[serde(default)]
    pub cap: C4,
    /// Смуги порід на стінах: 0..1.
    #[serde(default)]
    pub strata: f32,
    /// Рідина: мілина, глибина, світіння.
    #[serde(default)]
    pub liq: C3,
    #[serde(default)]
    pub liq2: C3,
    pub sky: SkyDef,
    #[serde(default)]
    pub dusk: Option<SkyDef>,
    #[serde(default)]
    pub night: Option<SkyDef>,
    /// Густина туману.
    pub fog: f32,
    /// Барва й сила сонця.
    pub sun: C4,
    /// Нахил і поворот світила, коли доба не минає.
    #[serde(default)]
    pub sun_at: [f32; 2],
    pub amb: f32,
    #[serde(default)]
    pub amb_col: Option<C3>,
    pub sat: f32,
    #[serde(default)]
    pub cave: Option<Cave>,
    #[serde(default)]
    pub grass: Option<Lawn>,
    #[serde(default)]
    pub fall: Option<Fall>,
    /// Клуби туману над землею: барва й сила.
    #[serde(default)]
    pub mist: Option<C4>,
    /// Довгі звуки землі та їхня гучність.
    #[serde(default)]
    pub air: Vec<(String, f32)>,
}
impl WildTone {
    fn turned(&self, t: &Turn) -> WildTone {
        let mut q = self.clone();
        for (k, v) in &t.paint {
            let three = |c: &mut C3| c.copy_from_slice(&v[..3]);
            let four = |c: &mut C4| c.copy_from_slice(&v[..4]);
            match k.s() {
                "low" => three(&mut q.low),
                "high" => three(&mut q.high),
                "path" => three(&mut q.path),
                "path2" => three(&mut q.path2),
                "rock" => three(&mut q.rock),
                "rock2" => three(&mut q.rock2),
                "shore" => three(&mut q.shore),
                "liq" => three(&mut q.liq),
                "liq2" => three(&mut q.liq2),
                "cap" => four(&mut q.cap),
                "vein" => four(&mut q.vein),
                "tip" => {
                    if let Some(g) = &mut q.grass {
                        four(&mut g.tip);
                    }
                }
                "face" => q.face = v[0],
                k => panic!("обличчя землі: невідома барва {k}"),
            }
        }
        if let Some(s) = &t.sky {
            (q.sky, q.dusk, q.night) = (s.clone(), t.dusk.clone(), t.night.clone());
        }
        q.fog = t.fog.unwrap_or(q.fog);
        q.sun = t.sun.unwrap_or(q.sun);
        q.amb = t.amb.unwrap_or(q.amb);
        q.sat = t.sat.unwrap_or(q.sat);
        q.mist = t.mist.or(q.mist.filter(|_| !t.still));
        q.fall = t.fall.clone().or(q.fall.filter(|_| !t.still));
        q
    }
}
#[derive(Deserialize, Clone, Debug, Default)]
pub struct SkyDef {
    pub top: C3,
    pub hor: C3,
    pub haze: C3,
    pub ground: C3,
    pub sun: C3,
    pub lit: C3,
    pub shade: C3,
    pub cover: f32,
    pub veil: f32,
    pub glow: f32,
    pub murk: f32,
    #[serde(default)]
    pub warm: f32,
    #[serde(default)]
    pub night: f32,
}
/// Світло під склепінням.
#[derive(Deserialize, Clone, Debug)]
pub struct Cave {
    pub haze: C3,
    pub fog: f32,
    pub amb_col: C3,
    pub amb: f32,
    pub sun: C4,
}
#[derive(Deserialize, Clone, Debug)]
pub struct Lawn {
    /// Який набір трав сіяти.
    pub set: Id,
    /// Барва кінчиків стебел і її частка.
    pub tip: C4,
}
/// Частки, що завжди в повітрі: попіл, пелюстки, спори, іскри.
#[derive(Deserialize, Clone, Debug)]
pub struct Fall {
    pub round: f32,
    pub size: [f32; 2],
    pub go: C3,
    pub share: f32,
    pub col: C4,
    pub sway: f32,
}
/// Край землі зі своїм краєвидом.
#[derive(Deserialize, Debug)]
pub struct Zone {
    pub x: f32,
    pub z: f32,
    pub r: f32,
    pub kind: Id,
}
/// Оселя, святилище, криниця або просто цікаве місце.
#[derive(Deserialize, Debug)]
pub struct Poi {
    pub kind: Id,
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
    pub name: String,
    pub text: String,
    pub key: String,
}
#[derive(Deserialize, Debug)]
pub struct Mark {
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
}

#[derive(Deserialize)]
pub struct Units {
    pub units: Map<Unit>,
    pub abil: Map<Abil>,
    pub recruits: Vec<Id>,
    pub recruits_city: Vec<Id>,
    pub recruits_snow: Vec<Id>,
    pub recruits_bog: Vec<Id>,
    pub recruits_sand: Vec<Id>,
    pub recruits_camp: Vec<Id>,
    /// Кого наймають у нових землях: земля -> загони.
    #[serde(default)]
    pub recruits_far: Map<Vec<Id>>,
    #[serde(default)]
    pub races: Map<Race>,
    /// Хто заступає зниклий загін у старих збереженнях: старий -> новий.
    #[serde(default)]
    pub swap: Map<Id>,
}
#[derive(Deserialize)]
pub struct Magic {
    /// Загони, з яких на старті обирають три.
    /// По два власні загони кожного героя на початок гри.
    pub own_start: Vec<(Id, i32)>,
    pub start: Vec<(Id, i32)>,
    pub spells: Map<Spell>,
    pub branches: Vec<Branch>,
    pub skills: Map<Skill>,
    /// Бойові дії героїні.
    pub acts: Map<Abil>,
    pub heroes: Map<HeroDef>,
    pub classes: Map<ClassDef>,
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
    side: Vec<Side>,
}
/// Побічне завдання: хто дає, що знайти, чим закінчити.
#[derive(Deserialize, Debug)]
pub struct Side {
    pub id: Id,
    pub land: Id,
    pub name: String,
    pub who: String,
    /// Тіло|зачіска|колір волосся|відтінок одягу.
    pub look: String,
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
    pub anim: String,
    pub intro: Vec<String>,
    pub ask: String,
    pub goal: String,
    pub spots: Vec<Spot>,
    #[serde(default)]
    pub battle: Option<Id>,
    /// Хто приєднається після завдання.
    #[serde(default)]
    pub mate: Option<Id>,
    /// Завдання супутника: просить він сам, а не хтось на дорозі.
    #[serde(default)]
    pub by: Option<Id>,
    /// Завдання ланцюжка відкривається після цього.
    #[serde(default)]
    pub after: Option<Id>,
    /// Місця пошуку відкриваються по черзі, а ворог з'являється в кінці сліду.
    #[serde(default)]
    pub trail: bool,
    /// Полювання з дошки замовлень.
    #[serde(default)]
    pub hunt: Option<Hunt>,
    pub done: String,
    pub choices: Vec<Choice>,
}
impl Side {
    /// Чи стоїть за завданням окремий мешканець.
    pub fn folk(&self) -> bool {
        self.by.is_none() && self.after.is_none() && self.hunt.is_none()
    }
}
#[derive(Deserialize, Debug)]
pub struct Hunt {
    /// Способи підготуватися; один із них підказують сліди.
    pub ways: Vec<String>,
    pub right: usize,
    pub gold: i32,
    pub xp: i32,
    pub stat: Map<i32>,
}
#[derive(Deserialize, Debug)]
pub struct Spot {
    pub x: f32,
    pub z: f32,
    pub label: String,
    pub text: String,
    pub look: Id,
}
#[derive(Deserialize, Debug)]
pub struct Choice {
    pub label: String,
    pub text: String,
    pub gold: i32,
    pub xp: i32,
    #[serde(default)]
    pub stat: Map<i32>,
    #[serde(default)]
    pub item: Option<Id>,
    #[serde(default)]
    pub spell: Option<Id>,
    #[serde(default)]
    pub units: Option<(Id, i32)>,
    #[serde(default)]
    pub hp: i32,
}

/// Супутник героїні.
#[derive(Deserialize, Debug)]
pub struct MateDef {
    pub name: String,
    pub title: String,
    pub bio: String,
    /// Дія в бою.
    pub act: Id,
    /// Завдання, що приводить, і завдання, що відкриває повну силу.
    pub quests: [Id; 2],
    pub stats: Map<i32>,
    /// Сила дії: основа й за рівень, а далі те саме після другого завдання.
    pub power: [i32; 4],
    pub talks: Vec<String>,
}
#[derive(Deserialize, Debug)]
pub struct Build {
    pub name: String,
    pub icon: Id,
    pub levels: Vec<BuildLevel>,
}
#[derive(Deserialize, Debug)]
pub struct BuildLevel {
    pub cost: i32,
    pub text: String,
}
#[derive(Deserialize)]
pub struct Camp {
    pub mates: Map<MateDef>,
    pub keep: Map<Build>,
    /// Кого можна найняти на заставі: будівля, рівень, загони.
    pub hire: Vec<(Id, i32, Vec<Id>)>,
    pub pets: Map<PetDef>,
    pub pet_ways: Map<PetWay>,
}
/// Помічник, що росте разом із героїнею.
#[derive(Deserialize, Debug)]
pub struct PetDef {
    pub name: String,
    pub kind: String,
    pub bio: String,
    /// Що сказати, коли він щось знайшов.
    pub find: String,
    /// На якій висоті літає.
    pub lift: f32,
    /// Що дає героїні за кожні три рівні.
    pub stats: Map<i32>,
    /// Бойові вміння на 1, 4 і 7 рівнях.
    pub acts: [Id; 3],
}
#[derive(Deserialize, Debug)]
pub struct PetWay {
    pub name: String,
    pub icon: String,
    pub text: String,
}

/// Досягнення, медалі й бестіарій.
#[derive(Deserialize)]
pub struct Awards {
    pub feats: Map<Feat>,
    pub medals: Map<Medal>,
    /// Скільки треба здолати, щоб вивчити ворога: за силою загону.
    pub study: [i32; 3],
}
/// Що рахуємо: лічильник `stat` має дійти до `n`.
#[derive(Deserialize)]
pub struct Feat {
    pub name: String,
    pub text: String,
    pub icon: Id,
    pub stat: Id,
    pub n: i32,
    #[serde(default)]
    pub gold: i32,
}
/// Медаль має три ступені; кожен додає `bonus` до показника `gives`.
#[derive(Deserialize)]
pub struct Medal {
    pub name: String,
    pub text: String,
    pub icon: Id,
    pub stat: Id,
    pub steps: [i32; 3],
    pub gives: Id,
    pub bonus: [i32; 3],
}
/// Розділ порадника: підказки з'являються самі, коли до них доходить.
#[derive(Deserialize)]
pub struct Chapter {
    pub name: String,
    pub tips: Map<Tip>,
}
#[derive(Deserialize)]
pub struct Tip {
    pub name: String,
    pub text: String,
}

/// Риса загону: `tier` — за яке звання, `roles` — кому пасує.
#[derive(Deserialize, Debug)]
pub struct Trait {
    pub name: String,
    pub icon: Id,
    pub tier: i32,
    pub roles: Vec<Id>,
    pub text: String,
    pub eff: Map<i32>,
}
#[derive(Deserialize, Debug)]
pub struct Rune {
    pub name: String,
    pub icon: Id,
    pub text: String,
    pub eff: Map<i32>,
}
#[derive(Deserialize)]
pub struct Growth {
    pub traits: Map<Trait>,
    pub runes: Map<Rune>,
    /// Дари присяги: на кожному порозі обирають один із трьох.
    pub gifts: Vec<Gifts>,
}
#[derive(Deserialize)]
pub struct Gifts {
    pub level: i32,
    pub all: [Gift; 2],
    pub own: Map<Gift>,
}
#[derive(Deserialize)]
pub struct Gift {
    pub name: String,
    pub text: String,
    pub icon: String,
    pub eff: Map<i32>,
}
/// У числі зберігаються гілка гвардії (одиниці), перша риса (десятки, сотні) й друга (тисячі).
pub fn branch(way: i32) -> i32 {
    way % 10
}
pub fn traits_of(way: i32) -> [i32; 2] {
    [way / 10 % 100, way / 1000 % 100]
}

pub struct Db {
    /// Обличчя земель у фіналі: перше, коли правда відкрита, друге після кінця.
    pub faces: Map<Vec<Turn>>,
    pub gr: Growth,
    pub aw: Awards,
    pub guide: Vec<Chapter>,
    pub c: Camp,
    pub u: Units,
    pub m: Magic,
    pub battles: Map<BattleDef>,
    pub i: Items,
    pub lands: Map<LandDef>,
    pub notes: Vec<(String, String)>,
    pub side: Vec<Side>,
    /// Велика історія.
    pub tale: crate::tale::Tale,
    /// Що кажуть люди на вулиці.
    pub gossip: crate::gossip::Gossip,
    /// Гравці в «Жар»: хто сидить у кожній землі.
    pub dice: Map<crate::dice::Rival>,
}

thread_local! {
    static FOES: RefCell<std::collections::HashMap<(Id, i32, i32), &'static Unit>> = RefCell::new(Default::default());
    static RANKED: RefCell<std::collections::HashMap<(Id, i32, i32), &'static Unit>> = RefCell::new(Default::default());
    static DB: &'static Db = Box::leak(Box::new(load()));
    static HERO_UNIT: Cell<Option<&'static Unit>> = const { Cell::new(None) };
}

fn load() -> Db {
    let d = tables(true);
    match d.check() {
        None => d,
        Some(e) => {
            files::mismatch(e);
            tables(false)
        }
    }
}
/// `open` — читати відкриті файли з теки гри, інакше лише вбудовані.
fn tables(open: bool) -> Db {
    macro_rules! t {
        ($($n:literal),+) => {
            files::table(concat!($($n),+), include_str!(concat!("../data/", $($n,)+ ".json")), open)
        };
    }
    let mut u: Units = t!("units");
    for (k, v) in u.units.iter_mut() {
        v.id = Some(*k);
    }
    let b: Battles = t!("battles");
    let mut w: WorldData = t!("world");
    let mut tale: crate::tale::Tale = t!("tale");
    macro_rules! wild {
        ($($n:literal)*) => { $(w.lands.insert($n.into(), t!("lands/", $n));)* };
    }
    wild!("home" "city" "snow" "bog" "sand" "salt" "pale" "deep" "drown" "silver" "under" "steppe" "dump" "ashsea" "cloud" "rift");
    // побічні завдання й місця боїв нових земель живуть поруч з їхньою історією
    w.side.extend(std::mem::take(&mut tale.side).into_iter().filter(|d| w.lands.contains_key(&d.land)));
    for (land, l) in std::mem::take(&mut tale.sites) {
        if let Some(d) = w.lands.get_mut(&land) {
            for s in l {
                if !d.sites.iter().any(|q| q.id == s.id) {
                    d.sites.push(s);
                }
            }
        }
    }
    // барви змінених земель: ті самі, крім того, що названо
    let mut faces: Map<Vec<Turn>> = t!("faces");
    for (l, v) in &mut faces {
        let Some(q) = w.lands.get(l).and_then(|d| d.wild.as_ref()).filter(|q| q.heart.is_none()) else { continue };
        for t in v {
            t.tone = Some(q.tone.turned(t));
        }
    }
    Db { faces, tale, c: t!("camp"), u, m: t!("magic"), battles: b.battles, i: t!("items"), gr: t!("growth"), aw: t!("awards"), guide: t!("guide"), gossip: t!("gossip"), dice: t!("dice"), lands: w.lands, notes: w.notes, side: w.side }
}
impl Db {
    /// Чи сходяться посилання між таблицями. Повертає першу розбіжність.
    fn check(&self) -> Option<String> {
        let unit = |i: &Id| self.u.units.contains_key(i);
        for (k, b) in &self.battles {
            if let Some(q) = b.enemies.iter().chain(&b.army).chain(b.phase2.iter().flat_map(|f| &f.summon)).find(|q| !unit(&q.0)) {
                return Some(format!("у бою {k} загін {}, якого немає в units.json", q.0));
            }
            if let Some(l) = b.loot.filter(|l| !self.i.items.contains_key(l)) {
                return Some(format!("у бою {k} здобич {l}, якої немає в items.json"));
            }
        }
        for (k, h) in &self.m.heroes {
            if let Some(q) = h.army.iter().find(|q| !unit(&q.0)) {
                return Some(format!("у героїні {k} загін {}, якого немає в units.json", q.0));
            }
        }
        if let Some(q) = self.c.hire.iter().flat_map(|q| &q.2).find(|q| !unit(q)) {
            return Some(format!("на заставі наймають {q}, а в units.json такого немає"));
        }
        if let Some(q) = self.u.recruits_far.values().flatten().chain(self.u.swap.values()).find(|q| !unit(q)) {
            return Some(format!("у списках найму чи замін є {q}, а загону такого немає"));
        }
        if let Some((k, _)) = self.u.units.iter().find(|q| q.1.race.is_some_and(|r| !self.u.races.contains_key(&r))) {
            return Some(format!("у загону {k} невідома раса"));
        }
        None
    }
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
/// Звання загону за досвідом.
pub const RANKS: [(&str, i32); 4] = [("Новобранці", 0), ("Загартовані", 60), ("Ветерани", 200), ("Гвардія", 500)];
pub fn rank(xp: i32) -> i32 {
    RANKS.iter().rposition(|r| xp >= r.1).unwrap_or(0) as i32
}
/// Картка загону зі званням: кожне додає 8% здоров'я, 6% шкоди, атаку й захист; гвардія ще й ходить далі.
pub fn ranked(id: Id, rank: i32, way: i32) -> &'static Unit {
    let base = unit(&id);
    if (rank <= 0 && way == 0) || id == "hero" {
        return base;
    }
    RANKED.with(|m| {
        *m.borrow_mut().entry((id, rank, way)).or_insert_with(|| {
            let mut u = base.clone();
            let up = |v: i32, k: f32| (v as f32 * (1.0 + k * rank as f32)).round() as i32;
            u.hp = up(u.hp, 0.08);
            u.dmg = u.dmg.map(|d| up(d, 0.06));
            u.atk += rank;
            u.def += rank;
            u.spd += (rank >= 3) as i32;
            let b = branch(way);
            if let Some(w) = base.ways.get(b as usize - (b > 0) as usize).filter(|_| b > 0) {
                let up = |v: i32, k: i32| (v as f32 * (1.0 + k as f32 / 100.0)).round() as i32;
                u.name = w.name.clone();
                u.hp = up(u.hp, w.hp);
                u.dmg = u.dmg.map(|d| up(d, w.dmg));
                u.atk += w.atk;
                u.def += w.def;
                u.spd += w.spd;
                u.init += w.init;
                u.regen += w.regen;
                if u.shots > 0 {
                    u.shots += w.shots;
                    u.range += w.range;
                }
                for t in &w.tags {
                    if !u.tags.contains(t) {
                        u.tags.push(*t);
                    }
                }
            }
            for t in traits_of(way) {
                if let Some((_, t)) = db().gr.traits.get_index((t - 1).max(-1) as usize) {
                    t.eff.iter().for_each(|(k, v)| u.grow(k, *v));
                }
            }
            Box::leak(Box::new(u))
        })
    })
}
/// Рівні складності: назва, здоров'я ворогів, їхня шкода, золото за бої.
pub const HARD: [(&str, f32, f32, f32); 3] = [("Легка", 0.78, 0.72, 1.0), ("Звичайна", 1.0, 1.0, 1.0), ("Важка", 1.25, 1.2, 1.2)];
/// На менших аренах вороги ходять повільніше: найшвидші втрачають два кроки, а двоє кроків має кожен.
pub fn slower(spd: i32) -> i32 {
    match spd {
        ..=2 => spd,
        3 | 4 => spd - 1,
        _ => spd - 2,
    }
}
/// Картка ворога за обраною складністю.
pub fn foe(id: Id, diff: i32, hard: i32) -> &'static Unit {
    let base = unit(&id);
    FOES.with(|m| {
        *m.borrow_mut().entry((id, diff, hard)).or_insert_with(|| {
            let q = HARD[diff.clamp(0, 2) as usize];
            let h = hard as f32 / 100.0;
            let mut u = base.clone();
            u.spd = slower(u.spd);
            u.hp = ((u.hp as f32 * q.1 * h).round() as i32).max(1);
            u.dmg = u.dmg.map(|d| ((d as f32 * q.2 * h).round() as i32).max(1));
            Box::leak(Box::new(u))
        })
    })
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

pub fn stat_text<'a>(st: impl IntoIterator<Item = (&'a Id, &'a i32)>) -> String {
    let n = &db().i.stat_names;
    st.into_iter().map(|(k, v)| format!("{} +{}{}", n[k], v, if *k == "ride" || *k == "spoils" { "%" } else { "" })).collect::<Vec<_>>().join(", ")
}

/// Усе, що дає річ: показники й особлива властивість.
pub fn item_text(id: &str) -> String {
    let it = item(id);
    [stat_text(&it.stats), it.perk.clone()].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(". ")
}
/// Груба сила загону: для порівняння армій і рішень суперника.
pub fn power(id: &str, n: i32) -> f32 {
    might(unit(id), n)
}
pub fn might(u: &Unit, n: i32) -> f32 {
    let d = (u.dmg[0] + u.dmg[1]) as f32 * 0.5;
    let k = if u.shots > 0 { 1.25 } else { 1.0 };
    n as f32 * (u.hp as f32 * d * (1.0 + 0.05 * u.atk as f32) * (1.0 + 0.05 * u.def as f32)).sqrt() * k
}

impl BattleDef {
    /// Вишкіл загону за його місцем у списку: ватажок двофазного бою стоїть перший і дужчий за решту.
    pub fn hard_of(&self, i: usize) -> i32 {
        self.phase2.as_ref().filter(|_| i == 0).map_or(self.hard, |p| self.hard * p.might / 100)
    }
    /// Сила ворогів на обраній складності.
    pub fn might(&self, diff: i32) -> f32 {
        let d = if self.drill { 1 } else { diff };
        self.enemies.iter().enumerate().map(|(i, e)| might(foe(e.0, d, self.hard_of(i)), e.1)).sum()
    }
}
pub fn rating(mine: f32, theirs: f32) -> (&'static str, Color) {
    let r = theirs / mine.max(1.0);
    match r {
        r if r < 0.6 => ("Легкий бій", Color::from_rgb(0.5, 0.85, 0.45)),
        r if r < 0.95 => ("Посильний бій", Color::from_rgb(0.75, 0.85, 0.4)),
        r if r < 1.4 => ("Важкий бій", Color::from_rgb(1.0, 0.7, 0.3)),
        _ => ("Смертельна небезпека", Color::from_rgb(1.0, 0.35, 0.25)),
    }
}

/// Риса народу цього загону.
pub fn race_of(id: &str) -> Option<&'static Race> {
    unit(id).race.and_then(|r| db().u.races.get(&r))
}
/// Історія загону й порада, як ним битися: `загін|історія|порада`.
pub fn about(id: &str) -> Option<(&'static str, &'static str)> {
    include_str!("../data/about.txt").lines().find_map(|l| {
        let mut q = l.splitn(3, '|');
        (q.next() == Some(id)).then(|| (q.next().unwrap_or(""), q.next().unwrap_or("")))
    })
}
