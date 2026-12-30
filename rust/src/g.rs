//! Стан гри: військо, речі, завдання, збереження й налаштування.
use crate::db::{self, Id, Map, db};
use godot::classes::ConfigFile;
use godot::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::cell::{Cell, Ref, RefCell, RefMut};
use std::collections::VecDeque;

const SAVE: &str = "user://save1.json";
const CFG: &str = "user://settings.cfg";
/// Загонів у війську; Ярина має власний, десятий слот.
/// Загонів у строю. Героїня окремо: місця не займає.
pub const SLOTS: usize = 5;
/// Резерв: 40 загонів, у кожному до 10 воїнів незалежно від лідерства.
pub const RES: usize = 100;

/// Загін: вид, кількість, досвід, гілка гвардії (0 — ще не обрано). Старі збереження мають менше.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub struct Squad(pub Id, pub i32, #[serde(default)] pub i32, #[serde(default)] pub i32);
impl Squad {
    pub fn rank(&self) -> i32 {
        db::rank(self.2)
    }
    pub fn unit(&self) -> &'static db::Unit {
        db::ranked(self.0, self.rank(), self.3)
    }
    /// Гвардія, що ще не обрала гілки.
    pub fn ripe(&self) -> bool {
        db::branch(self.3) == 0 && self.rank() >= 3 && !db::unit(&self.0).ways.is_empty()
    }
    /// Чи може загін обрати рису: перша за загартованих, друга за ветеранів.
    pub fn eager(&self) -> Option<i32> {
        let t = db::traits_of(self.3);
        (0..2).find(|i| self.rank() > *i && t[*i as usize] == 0).map(|i| i + 1)
    }
    /// Три риси на вибір; для того самого загону завжди ті самі.
    pub fn offers(&self, tier: i32) -> Vec<Id> {
        let u = db::unit(&self.0);
        let mut l: Vec<Id> = db().gr.traits.iter().filter(|(_, t)| t.tier == tier && t.roles.iter().any(|r| u.role(r))).map(|(k, _)| *k).collect();
        let own = |k: &Id| db().gr.traits[k].roles.iter().any(|r| *r != "any");
        let seed = self.0.bytes().fold(7usize, |a, b| a * 31 % 9973 + b as usize);
        l.sort_by_key(|k| (!own(k), k.bytes().fold(seed, |a, b| a * 17 % 7919 + b as usize)));
        // дві риси за призначенням загону та одна загальна
        let mut out: Vec<Id> = l.iter().copied().filter(own).take(2).collect();
        out.extend(l.iter().copied().filter(|k| !own(k)));
        out.truncate(3);
        out
    }
}
pub type Squads = Vec<Squad>;
pub fn squads(l: &[(Id, i32)]) -> Squads {
    l.iter().map(|q| Squad(q.0, q.1, 0, 0)).collect()
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct State {
    pub ver: String,
    pub gold: i32,
    pub xp: i32,
    pub level: i32,
    pub lead: i32,
    pub atk: i32,
    pub def: i32,
    pub magic: i32,
    pub mana_max: i32,
    pub army: Squads,
    pub reserve: Squads,
    pub stock: Map<i32>,
    pub spells: Map<i32>,
    /// Обрана героїня та її вишкіл.
    pub hero: Id,
    pub class: Id,
    /// Ранги вмінь.
    pub skills: Map<i32>,
    /// Постійні прибавки за завдання.
    pub extra: Map<i32>,
    /// Рівні покращених речей.
    pub lv: Map<i32>,
    /// Побічні завдання: 1 — взято, 2 — виконано.
    pub side: Map<i32>,
    pub bog: i32,
    /// Коли повернуться несюжетні вороги: день і частка доби.
    pub felled: Map<f32>,
    /// Місця, які вже бачено: вони є на карті.
    pub seen: Vec<Id>,
    pub hpoints: i32,
    /// Очки дерева класу.
    pub kpoints: i32,
    /// Очки вже видано втричі, як заведено з 2.1.
    pub triple: bool,
    /// Загони перелічено за чотирма рангами (з 2.9).
    pub tiers: bool,
    /// Лідерство спільне на все військо, а дерево вмінь коротше (2.12).
    pub pool: bool,
    /// Замість прибраних загонів стоять ті, що їх заступили (2.13).
    pub folk: bool,
    /// Руни на речах.
    pub runes: Map<Vec<Id>>,
    pub stage: i32,
    pub won: Vec<Id>,
    pub chest: bool,
    pub choice: String,
    pub pos: [f32; 2],
    pub yaw: f32,
    pub horse: [f32; 2],
    pub points: i32,
    pub time: f64,
    pub found: Vec<Id>,
    pub stones: Vec<i32>,
    pub herbs: i32,
    /// Сторінки заклять зі старих версій; тепер замість них кристали.
    pub pages: i32,
    /// Рунні кристали: ними платять у Школі чарів.
    pub gems: i32,
    /// Обрані дари присяги: поріг і номер дару (2 — власний дар героя).
    pub gifts: Map<i32>,
    pub notes: Vec<String>,
    pub items: Vec<Id>,
    pub eq: Map<Id>,
    pub shops: Map<Vec<Id>>,
    pub land: Id,
    pub city: i32,
    pub lit: i32,
    pub snow: i32,
    pub clock: f32,
    pub day: i32,
    pub fallen: Map<i32>,
    /// Поранені: загін, скільки, досвід, гілка й коли стануть у стрій.
    pub hurt: Vec<(Id, i32, i32, i32, f32)>,
    pub nights: Map<i32>,
    /// Коли знову з'являться підібрані торби й прапорці.
    pub regrow: Map<f32>,
    pub lens: Vec<i32>,
    /// Складність: 0 легка, 1 звичайна, 2 важка.
    pub diff: i32,
    /// П'ята частина: Вигорілі Піски.
    pub sand: i32,
    /// Чаші вартових вогнів: де ще горить.
    pub bowls: Vec<bool>,
    /// Рівні будівель застави.
    pub keep: Map<i32>,
    /// День, коли востаннє забирали золото з комори.
    pub till: i32,
    /// Супутники, що приєдналися, і той, хто йде поруч.
    pub mates: Vec<Id>,
    pub mate: Option<Id>,
    /// Помічник поруч, досвід кожного, обрана вдача й коли востаннє щось знайшов.
    pub pet: Option<Id>,
    pub pets: Map<i32>,
    pub petways: Map<Id>,
    /// Обрані поліпшення помічників.
    pub petups: Map<i32>,
    /// Знайдене вбрання звірів і вигляди коня; що з цього вдягнено.
    pub wardrobe: Vec<Id>,
    pub outfit: Map<Id>,
    /// Ким помічник виріс на п'ятнадцятому рівні.
    pub petpath: Map<Id>,
    pub petdig: f32,
    /// Чим закінчилася історія: 1 — варту прийнято, 2 — вогонь згашено.
    pub fin: i32,
    /// Лічильники для досягнень і медалей.
    pub tally: Map<i32>,
    /// Бестіарій: скільки воїнів кожного виду здолано.
    pub beasts: Map<i32>,
    pub feats: Vec<Id>,
    pub medals: Map<i32>,
    /// Підказки, які вже показано.
    pub tips: Vec<Id>,
    /// Кроки великої історії: земля (або її фінал) і скільки вже пройдено.
    pub tale: Map<i32>,
    /// 0 звичайний світ, 1 правда відкрита, 2 після кінця.
    pub dawn: i32,
    /// Загони, про які вже сказано «Новий загін!».
    pub known: Vec<Id>,
    /// Супутники, що зараз не поруч.
    pub away: Vec<Id>,
}

fn map<T>(l: Vec<(&str, T)>) -> Map<T> {
    l.into_iter().map(|(k, v)| (Id::new(k), v)).collect()
}
fn ids(s: &str) -> Vec<Id> {
    s.split_whitespace().map(Id::new).collect()
}

impl Default for State {
    fn default() -> Self {
        State {
            ver: db::VERSION.into(),
            gold: 420,
            xp: 0,
            level: 1,
            lead: 80,
            atk: 1,
            def: 1,
            magic: 2,
            mana_max: 14,
            army: squads(&[("reapers".into(), 8), ("slingers".into(), 5), ("militia".into(), 4)]),
            reserve: vec![],
            stock: Map::new(),
            spells: map(vec![("fire", 1), ("heal", 1), ("stone", 1)]),
            hero: "yaryna".into(),
            class: "general".into(),
            skills: Map::new(),
            extra: Map::new(),
            lv: Map::new(),
            side: Map::new(),
            bog: 0,
            felled: Map::new(),
            seen: vec![],
            hpoints: 3,
            kpoints: 3,
            triple: true,
            tiers: true,
            pool: true,
            folk: true,
            runes: Map::new(),
            stage: 0,
            won: vec![],
            chest: false,
            choice: String::new(),
            pos: [2.0, 84.0],
            yaw: 0.0,
            horse: [6.0, 86.0],
            points: 6,
            time: 0.0,
            found: vec![],
            stones: vec![],
            herbs: 0,
            pages: 0,
            gems: 0,
            gifts: Map::new(),
            notes: vec![],
            items: ids("w_captain b_leather f_boots p_saddle"),
            eq: map(vec![("weapon", "w_captain".into()), ("body", "b_leather".into()), ("feet", "f_boots".into()), ("h_saddle", "p_saddle".into())]),
            // речі добувають лише із завдань, тож крамниці торгують сувоями й зіллям
            shops: map(vec!["olana", "pylyp", "camp", "snow", "bog", "sand", "keep"].into_iter().map(|k| (k, vec![])).collect()),
            land: "home".into(),
            city: 0,
            lit: 0,
            snow: 0,
            clock: 0.36,
            day: 1,
            fallen: Map::new(),
            hurt: vec![],
            nights: Map::new(),
            regrow: Map::new(),
            lens: vec![5, 3, 1, 0],
            diff: 1,
            sand: 0,
            bowls: vec![false, true, true, false, false],
            keep: Map::new(),
            till: 0,
            mates: vec![],
            mate: None,
            pet: None,
            pets: map(vec![]),
            petways: Map::new(),
            petups: Map::new(),
            wardrobe: vec![],
            outfit: Map::new(),
            petpath: Map::new(),
            petdig: 0.0,
            fin: 0,
            tally: Map::new(),
            beasts: Map::new(),
            feats: vec![],
            medals: Map::new(),
            tips: vec![],
            tale: Map::new(),
            dawn: 0,
            known: vec![],
            away: vec![],
        }
    }
}

#[derive(Clone, Debug)]
pub struct Cfg {
    pub music: f32,
    pub sfx: f32,
    /// Гучність голосів.
    pub voice: f32,
    pub quality: i32,
    /// Тіні: 0 — без них, 1 — прості, 2 — повні.
    pub shadows: i32,
    /// Текстури: 0 — легкі, 1 — звичайні, 2 — чіткі.
    pub tex: i32,
    pub full: bool,
    pub sens: f32,
    pub invert: bool,
    /// Швидкість бою: 1, 2 або 4.
    pub bspeed: i32,
    /// Кадрів за секунду: 30, 40, 60 або 0 — скільки дає екран.
    pub fps: i32,
    /// Показувати підказки.
    pub tips: bool,
    /// Дощ, сніговії, пилові бурі й туман.
    pub weather: bool,
    /// «Кіно в бою»: наїзд камери на вирішальний удар.
    pub cine: bool,
    /// Гра сама спрощує картинку, коли кадрів не вистачає.
    pub auto: bool,
    /// Показник кадрів у кутку.
    pub meter: bool,
    /// Розмір тексту: 0 звичайний, 1 більший, 2 великий.
    pub text: i32,
    /// Кольори для тих, хто погано їх розрізняє: 0 звичайні, 1 і 2 червоно-зелені, 3 синьо-жовті.
    pub hues: i32,
    /// Вібрація геймпада.
    pub rumble: bool,
    /// Показувати на героєві те, що на голові.
    pub helm: bool,
}
thread_local!(static EASE: Cell<i32> = const { Cell::new(0) });
/// На скільки сходинок автографіка зараз спростила картинку.
pub fn ease() -> i32 {
    EASE.get()
}
pub fn set_ease(n: i32) {
    EASE.set(n);
}
impl Cfg {
    /// Графіка, яка діє зараз: вибрана в налаштуваннях мінус сходинки автографіки.
    pub fn look(&self) -> usize {
        (self.quality - ease()).clamp(0, 2) as usize
    }
    /// Тіні спрощуються після графіки.
    pub fn shade(&self) -> i32 {
        (self.shadows - (ease() - self.quality).max(0)).clamp(0, 2)
    }
}

thread_local! {
    static S: &'static RefCell<State> = Box::leak(Box::new(RefCell::new(State::default())));
    static C: &'static RefCell<Cfg> = Box::leak(Box::new(RefCell::new(Cfg { music: 0.6, sfx: 0.8, voice: 1.0, quality: 1, shadows: if crate::inp::deck() || cfg!(any(target_os = "macos", target_os = "ios")) { 1 } else { 2 }, tex: if crate::inp::deck() { 1 } else { 2 }, full: true, sens: 1.0, invert: false, bspeed: 1, fps: 0, tips: true, weather: true, cine: true, auto: true, meter: false, text: 0, hues: 0, rumble: true, helm: true })));
    static REV: Cell<u64> = const { Cell::new(1) };
    static WEAR: Cell<u64> = const { Cell::new(1) };
    static TOASTS: RefCell<VecDeque<String>> = const { RefCell::new(VecDeque::new()) };
}

/// Стан для читання. Не тримай довше за один вираз.
pub fn g() -> Ref<'static, State> {
    S.with(|s| *s).borrow()
}
/// Стан для зміни. Не тримай довше за один вираз.
pub fn gm() -> RefMut<'static, State> {
    S.with(|s| *s).borrow_mut()
}
pub fn cfg() -> Ref<'static, Cfg> {
    C.with(|s| *s).borrow()
}
pub fn cfg_mut() -> RefMut<'static, Cfg> {
    C.with(|s| *s).borrow_mut()
}

/// Лічильник змін: вікна й HUD оновлюються, коли він інший, ніж минулого разу.
pub fn rev() -> u64 {
    REV.get()
}
pub fn changed() {
    REV.set(REV.get() + 1);
}
/// Лічильник змін одягу Ярини та коня.
pub fn wear_rev() -> u64 {
    WEAR.get()
}
pub fn dressed() {
    WEAR.set(WEAR.get() + 1);
}
pub fn toast(t: impl Into<String>) {
    TOASTS.with(|q| q.borrow_mut().push_back(t.into()));
}
pub fn next_toast() -> Option<String> {
    TOASTS.with(|q| q.borrow_mut().pop_front())
}

// ---------- налаштування ----------
pub fn load_cfg() {
    let mut c = ConfigFile::new_gd();
    if c.load(CFG) != godot::global::Error::OK {
        return;
    }
    let f = |k: &str, d: f32| c.get_value_ex("main", k).default(&d.to_variant()).done().try_to_relaxed::<f32>().unwrap_or(d);
    let b = |k: &str, d: bool| c.get_value_ex("main", k).default(&d.to_variant()).done().try_to_relaxed::<bool>().unwrap_or(d);
    let o = cfg().clone();
    *cfg_mut() = Cfg { music: f("music", o.music), sfx: f("sfx", o.sfx), voice: f("voice", o.voice), quality: f("quality", o.quality as f32) as i32, shadows: f("shadows", o.shadows as f32) as i32, tex: f("tex", o.tex as f32) as i32, full: b("full", o.full), sens: f("sens", o.sens), invert: b("invert", o.invert), bspeed: f("bspeed", o.bspeed as f32) as i32, fps: f("fps", o.fps as f32) as i32, tips: b("tips", o.tips), weather: b("weather", o.weather), cine: b("cine", o.cine), auto: b("auto", o.auto), meter: b("meter", o.meter), text: f("text", o.text as f32) as i32, hues: f("hues", o.hues as f32) as i32, rumble: b("rumble", o.rumble), helm: b("helm", o.helm) };
}
pub fn save_cfg() {
    let mut c = ConfigFile::new_gd();
    let o = cfg().clone();
    for (k, v) in [("music", o.music.to_variant()), ("sfx", o.sfx.to_variant()), ("voice", o.voice.to_variant()), ("quality", o.quality.to_variant()), ("shadows", o.shadows.to_variant()), ("tex", o.tex.to_variant()), ("full", o.full.to_variant()), ("sens", o.sens.to_variant()), ("invert", o.invert.to_variant()), ("bspeed", o.bspeed.to_variant()), ("fps", o.fps.to_variant()), ("tips", o.tips.to_variant()), ("weather", o.weather.to_variant()), ("cine", o.cine.to_variant()), ("auto", o.auto.to_variant()), ("meter", o.meter.to_variant()), ("text", o.text.to_variant()), ("hues", o.hues.to_variant()), ("rumble", o.rumble.to_variant()), ("helm", o.helm.to_variant())] {
        c.set_value("main", k, &v);
    }
    c.save(CFG);
}

// ---------- збереження ----------
fn path(p: &str) -> String {
    godot::classes::ProjectSettings::singleton().globalize_path(p).to_string()
}
pub fn new_game() {
    start_as("yaryna", "general");
}
/// Нова гра за обрану героїню з обраним вишколом.
pub fn start_as(hero: &str, class: &str) {
    let army = db().m.heroes[hero].army.clone();
    start_with(hero, class, &army);
}
/// Те саме з обраними стартовими загонами.
pub fn start_with(hero: &str, class: &str, army: &[(Id, i32)]) {
    let (h, c) = (&db().m.heroes[hero], &db().m.classes[class]);
    let mut s = State { hero: hero.into(), class: class.into(), ..State::default() };
    s.army = squads(army);
    s.army.extend(h.extra.map(|q| Squad(q.0, q.1, 0, 0)));
    if let Some(a) = c.army {
        match s.army.iter_mut().find(|q| q.0 == a.0) {
            Some(q) => q.1 += a.1,
            None => s.army.push(Squad(a.0, a.1, 0, 0)),
        }
    }
    s.items = ids(&h.eq);
    s.eq = s.items.iter().map(|i| (db().i.equip.iter().find(|q| q.kind == db::item(i).slot).unwrap().key, *i)).collect();
    for (k, v) in &h.spells {
        s.spells.insert(*k, *v);
    }
    test_kit(&mut s);
    if let Some(k) = c.spell {
        s.spells.insert(k, 1);
    }
    s.hpoints += c.hpoints;
    fill_stock(&mut s);
    *gm() = s;
    // зайві воїни вишколу чекають у резерві, повідомляти про це ще нікому
    fit();
    TOASTS.with(|q| q.borrow_mut().clear());
    sync();
}
/// Тестова броня: лежить у торбі, раз на гру.
fn test_kit(s: &mut State) {
    let (i, k) = (Id::new("b_test"), Id::new("test_kit"));
    if TEST_KIT && !s.found.contains(&k) && db().i.items.contains_key(&i) {
        s.found.push(k);
        if !s.items.contains(&i) {
            s.items.push(i);
        }
    }
}
pub const TEST_KIT: bool = true;
/// Річ, якої ще немає: приходить замість повтору.
pub fn other_item(id: &str) -> Option<Id> {
    let s = g();
    let rar = db::item(id).rar;
    let l: Vec<Id> = db().i.items.iter().filter(|(k, i)| i.rar == rar && i.price > 90 && !s.items.contains(k) && !db().lands.values().any(|l| l.boxes.iter().any(|b| b.items.contains(k))) && !db().battles.values().any(|b| b.loot == Some(**k))).map(|q| *q.0).collect();
    l.get(s.found.len() % l.len().max(1)).copied()
}
/// Скільки воїнів кожного загону чекає у вербувальників; нові загони з'являються й у старих збереженнях.
fn fill_stock(s: &mut State) {
    let u = &db().u;
    let keep = db().c.hire.iter().map(|q| &q.2);
    for l in [&u.recruits, &u.recruits_city, &u.recruits_snow, &u.recruits_camp, &u.recruits_bog, &u.recruits_sand].into_iter().chain(u.recruits_far.values()).chain(keep) {
        for i in l {
            s.stock.entry(*i).or_insert([0, 36, 12, 4, 1, 1][db::unit(i).tier.clamp(0, 5) as usize]);
        }
    }
}
pub fn hero() -> &'static db::HeroDef {
    &db().m.heroes[&g().hero]
}
pub fn hero_name() -> String {
    format!("{} {}", hero().name, hero().last)
}
/// Підставляє ім'я й рід обраного героя в текст, написаний для Ярини: `{прийшла~прийшов}`.
pub fn call(t: &str) -> String {
    let h = hero();
    let t = gender(t, h.man);
    if !["Ярин", "апітанк", "ероїн"].iter().any(|k| t.contains(k)) {
        return t;
    }
    let mut t = t.replace("Капітанка Гарт", &format!("{} {}", if h.man { "Капітан" } else { "Капітанка" }, h.last)).replace("Ярина Гарт", &format!("{} {}", h.name, h.last));
    if !h.man {
        return t.replace("Ярин", &h.stem);
    }
    // Жарина теж капітанка, її не чіпаємо
    for (a, b) in [
        ("Капітанко Жарино", "\u{1}"),
        ("капітанко", "капітане"),
        ("Капітанко", "Капітане"),
        ("\u{1}", "Капітанко Жарино"),
        ("для героїні", "для героя"),
        ("додає героїні", "додає героєві"),
        ("героїнею", "героєм"),
        ("героїню", "героя"),
        ("героїня", "герой"),
        ("героїні", "героя"),
        ("Героїнею", "Героєм"),
        ("Героїню", "Героя"),
        ("Героїня", "Герой"),
        ("Героїні", "Героя"),
        ("Яриною", &h.cases[4]),
        ("Ярині", &h.cases[2]),
        ("Ярини", &h.cases[1]),
        ("Ярину", &h.cases[3]),
        ("Ярино", &h.cases[5]),
        ("Ярина", &h.cases[0]),
    ] {
        if t.contains(a) {
            t = t.replace(a, b);
        }
    }
    t
}
/// Лишає з кожного `{вона~він}` потрібну половину.
pub fn gender(t: &str, man: bool) -> String {
    if !t.contains('~') {
        return t.into();
    }
    let (mut out, mut rest) = (String::with_capacity(t.len()), t);
    while let Some(i) = rest.find('{') {
        let Some(j) = rest[i..].find('}').map(|j| i + j) else { break };
        let Some((a, b)) = rest[i + 1..j].split_once('~') else {
            out += &rest[..=j];
            rest = &rest[j + 1..];
            continue;
        };
        out += &rest[..i];
        out += if man { b } else { a };
        rest = &rest[j + 1..];
    }
    out + rest
}
pub fn has_save() -> bool {
    std::path::Path::new(&path(SAVE)).exists()
}
pub fn save() -> bool {
    let to = path(SAVE);
    let tmp = format!("{to}.tmp");
    let Ok(t) = serde_json::to_string(&*g()) else { return false };
    if let Some(d) = std::path::Path::new(&to).parent() {
        let _ = std::fs::create_dir_all(d);
    }
    std::fs::write(&tmp, t).is_ok() && std::fs::rename(&tmp, &to).is_ok()
}
pub fn load_game() -> bool {
    match std::fs::read_to_string(path(SAVE)) {
        Ok(t) => load_text(&t),
        Err(_) => false,
    }
}
pub fn delete_save() {
    let _ = std::fs::remove_file(path(SAVE));
}

/// Старі збереження писали цілі числа як 8.0; вирівнюємо їх перед читанням.
fn whole(v: &mut Value) {
    match v {
        Value::Number(n) => {
            if let Some(f) = n.as_f64().filter(|f| n.is_f64() && f.fract() == 0.0 && f.abs() < 1e9) {
                *v = Value::from(f as i64);
            }
        }
        Value::Array(a) => a.iter_mut().for_each(whole),
        Value::Object(o) => o.values_mut().for_each(whole),
        _ => {}
    }
}

pub fn load_text(t: &str) -> bool {
    let Ok(mut v) = serde_json::from_str::<Value>(t) else { return false };
    if v.get("army").is_none() {
        return false;
    }
    whole(&mut v);
    let old14 = v.get("skills").is_none();
    let known: Vec<String> = v.get("talents").and_then(|t| t.as_array()).map(|l| l.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
    let old16 = v.get("tally").is_none();
    let old18 = v.get("kpoints").is_none();
    let old29 = v.get("tiers").is_none();
    let old211 = v.get("pool").is_none();
    // народи прийшли пізніше: у старих збереженнях цього поля немає
    let old213 = v.get("folk").is_none();
    let (old10, old12) = (v.get("talents").is_none() && old14, v.get("snow").is_none());
    let s: State = match serde_json::from_value(v) {
        Ok(s) => s,
        Err(e) => {
            godot_warn!("збереження не прочитано: {e}");
            return false;
        }
    };
    let fresh = State::default();
    *gm() = s;
    for (k, n) in &fresh.stock {
        gm().stock.entry(*k).or_insert(*n);
    }
    if old18 {
        // дерево класу з'явилося в 1.9: очки за всі пройдені рівні
        let mut s = gm();
        s.kpoints = s.level;
    }
    if old16 {
        // до 1.7 перемог і скринь не рахували: відновлюємо, що можна
        let mut s = gm();
        let (w, f) = (s.won.len() as i32, s.found.len() as i32);
        s.tally.insert("wins".into(), w);
        s.tally.insert("chests".into(), f);
    }
    {
        // три сторінки посилювали закляття, тож кожна варта трьох кристалів
        let mut s = gm();
        s.gems += std::mem::take(&mut s.pages) * 3;
    }
    fill_stock(&mut gm());
    test_kit(&mut gm());
    if old10 {
        migrate_1_0();
    }
    if !old12 {
        // крамниці, що з'явилися пізніше за збереження
        let mut s = gm();
        for (k, l) in &fresh.shops {
            if !s.shops.contains_key(k) {
                let l = l.iter().copied().filter(|i| !s.items.contains(i)).collect();
                s.shops.insert(*k, l);
            }
        }
    }
    if old12 {
        // збереження до 1.3: нові речі в крамницях і сідло для коня
        let mut s = gm();
        for (k, l) in fresh.shops {
            let mut have = s.shops.get(&k).cloned().unwrap_or_default();
            let known = s.shops.contains_key(&k);
            for id in l {
                let sl = db::item(&id).slot;
                if (!known || sl == "belt" || sl == "relic" || sl.starts_with("h_")) && !have.contains(&id) && !s.items.contains(&id) {
                    have.push(id);
                }
            }
            s.shops.insert(k, have);
        }
        let p = Id::new("p_saddle");
        if !s.items.contains(&p) {
            s.items.push(p);
            s.eq.insert("h_saddle".into(), p);
        }
    }
    if old14 {
        migrate_1_4(&known);
    }
    if !db().m.heroes.contains_key(&*g().hero) || !db().m.classes.contains_key(&*g().class) {
        let mut s = gm();
        (s.hero, s.class) = ("yaryna".into(), "general".into());
    }
    gm().spells.retain(|k, v| {
        *v = (*v).clamp(1, 3);
        db().m.spells.contains_key(k)
    });
    if old211 {
        // лідерство тепер у вп'ятеро більших числах, бо його ділить усе військо
        if let Some(n) = gm().extra.get_mut("lead") {
            *n *= 5;
        }
    }
    if old29 || old211 {
        // дерево вмінь менше: усі очки повертаються, розподілити їх можна заново
        {
            let mut s = gm();
            let (a, h, k) = points_at(s.level);
            s.skills.clear();
            (s.points, s.hpoints, s.kpoints) = (a, h + db().m.classes[&s.class].hpoints, k);
        }
        gm().pool = true;
    }
    if old29 {
        // сила загону лишається тією самою, змінюється лише число воїнів
        let turn = |id: &Id, n: i32| {
            let u = db::unit(id);
            if u.was > 0.0 { ((n as f32 * u.was / db::might(u, 1)).round() as i32).max(1) } else { n }
        };
        let mut s = gm();
        let s = &mut *s;
        for a in s.army.iter_mut().chain(s.reserve.iter_mut()) {
            a.1 = turn(&a.0, a.1);
        }
        for (k, n) in s.fallen.iter_mut() {
            *n = turn(k, *n);
        }
        s.stock.clear();
        fill_stock(s);
        s.tiers = true;
    }
    if old213 || !g().folk {
        renew_folk(&mut gm());
    }
    fit();
    sync();
    true
}
/// Прибрані загони стають найближчими з тих, що лишилися; сила загону зберігається.
fn renew_folk(s: &mut State) {
    let swap = &db().u.swap;
    let turn = |id: &mut Id, n: &mut i32| {
        if let Some(to) = swap.get(id) {
            let k = db::power(id, 1) / db::power(to, 1).max(0.1);
            *n = ((*n as f32 * k).round() as i32).max(1);
            *id = *to;
        }
    };
    for l in [&mut s.army, &mut s.reserve] {
        let mut out: Squads = vec![];
        for mut a in std::mem::take(l) {
            let was = a.0;
            turn(&mut a.0, &mut a.1);
            if a.0 != was {
                // гілки й риси старого загону новому не пасують, досвід лишається
                a.3 = 0;
            }
            match out.iter_mut().find(|q| q.0 == a.0 && q.3 == a.3) {
                // зайвих воїнів далі розкладе fit()
                Some(q) => q.1 += a.1,
                None => out.push(a),
            }
        }
        *l = out;
    }
    for q in s.hurt.iter_mut() {
        let was = q.0;
        turn(&mut q.0, &mut q.1);
        if q.0 != was {
            q.3 = 0;
        }
    }
    let gone: Vec<Id> = s.fallen.keys().chain(s.stock.keys()).filter(|k| swap.contains_key(*k)).copied().collect();
    for k in gone {
        if let Some(mut n) = s.fallen.shift_remove(&k) {
            let mut id = k;
            turn(&mut id, &mut n);
            *s.fallen.entry(id).or_insert(0) += n;
        }
        s.stock.shift_remove(&k);
    }
    fill_stock(s);
    s.folk = true;
}

/// До 1.5 таланти були колом: повертаємо їхні прибавки й віддаємо очки для нового дерева.
fn migrate_1_4(known: &[String]) {
    let shops = State::default().shops;
    let mut s = gm();
    for t in known {
        match t.as_str() {
            "o1" => s.lead -= 15,
            "o4" => s.lead -= 25,
            "o2" => s.def -= 2,
            "p1" => s.atk -= 2,
            "p4" => s.atk -= 3,
            "m1" => s.mana_max -= 6,
            "m2" => s.magic -= 2,
            "m5" => s.mana_max -= 10,
            _ => {}
        }
    }
    // показники самої Ярини тепер дає її картка героїні
    s.lead -= 8;
    s.triple = true;
    if let Some(l) = shops.get("bog") {
        let l = l.iter().copied().filter(|i| !s.items.contains(i)).collect();
        s.shops.entry("bog".into()).or_insert(l);
    }
}

/// Збереження версії 1.0: лідерство тепер на загін, а замість бонусів за рівень таланти.
fn migrate_1_0() {
    let o = g().clone();
    let mut n = State { gold: o.gold, xp: o.xp, level: o.level, army: o.army, reserve: o.reserve, spells: o.spells, stage: o.stage, won: o.won, chest: o.chest, choice: o.choice, pos: o.pos, yaw: o.yaw, horse: o.horse, time: o.time, ..State::default() };
    n.lead += (n.level - 1) * 12 + if n.choice == "order" { 20 } else { 0 };
        *gm() = n;
    let fix = |l: Squads| -> (Squads, i32) {
        let mut back = 0;
        let l = l
            .into_iter()
            .map(|Squad(id, n, x, k)| {
                let c = cap(&id);
                back += (n - c).max(0) * db::unit(&id).cost;
                Squad(id, n.min(c), x, k)
            })
            .filter(|q| q.1 > 0)
            .collect();
        (l, back)
    };
    let (a, r) = (g().army.clone(), g().reserve.clone());
    let ((a, x), (r, y)) = (fix(a), fix(r));
    let mut s = gm();
    s.army = if a.is_empty() { vec![Squad("reapers".into(), 8, 0, 0)] } else { a };
    s.reserve = r;
    s.gold += x + y;
}

// ---------- спорядження ----------
pub fn set_count(set: &str) -> i32 {
    g().eq.values().filter(|i| db::item(i).set.is_some_and(|s| s == *set)).count() as i32
}

/// Очки за рівень: військові та героїні.
/// Скільки очок дає сам рівень: (військо й магія, героїня, клас). На 30-му вистачає на все.
pub fn points_at(level: i32) -> (i32, i32, i32) {
    let l = level.max(1) - 1;
    (7 + l + l / 7, 3 + l - l / 7, 3 + l / 3)
}
/// Найвищий рівень речі; кузня застави піднімає його.
pub fn item_max() -> i32 {
    5 + keep("smith")
}

/// Показник речі з покращенням: головний росте щорівня, решта на десяту частину.
pub fn item_stat(id: &str, k: &str, lv: i32) -> i32 {
    let st = &db::item(id).stats;
    let Some(v) = st.get(k).copied() else { return 0 };
    let main = st.keys().find(|q| **q != "spd").or(st.keys().next()).is_some_and(|q| *q == *k);
    if k == "spd" {
        v
    } else if main {
        v + (lv as f32 * (v as f32 * 0.15).max(1.0)).round() as i32
    } else {
        v + (v as f32 * 0.1 * lv as f32).round() as i32
    }
}
pub fn item_level(id: &str) -> i32 {
    g().lv.get(id).copied().unwrap_or(0)
}
/// Показники речі на певному рівні.
pub fn item_stats(id: &str, lv: i32) -> Vec<(Id, i32)> {
    db::item(id).stats.keys().map(|k| (*k, item_stat(id, k, lv))).collect()
}
pub fn upgrade_cost(id: &str) -> i32 {
    let it = db::item(id);
    ((it.price.max(80) as f32 * 0.45 + 40.0 * it.rar as f32) * (1 + item_level(id)) as f32 * (1.0 - 0.1 * keep("smith") as f32) / 10.0).round() as i32 * 10
}
/// Показник можна покращити, лише якщо він у речі є.
pub fn can_upgrade(id: &str) -> bool {
    item_level(id) < item_max() && !db::item(id).stats.is_empty()
}
pub fn upgrade(id: Id) -> bool {
    let c = upgrade_cost(&id);
    if !can_upgrade(&id) || g().gold < c {
        return false;
    }
    {
        let mut s = gm();
        s.gold -= c;
        *s.lv.entry(id).or_insert(0) += 1;
        *s.tally.entry("smith".into()).or_insert(0) += 1;
    }
    sync();
    changed();
    true
}
pub fn sell_price(id: &str) -> i32 {
    (db::item(id).price as f32 * (0.4 + 0.15 * item_level(id) as f32)) as i32
}
/// Продає річ; вдягнену спершу знімає.
pub fn sell(id: Id) {
    let pay = sell_price(&id);
    if let Some(on) = slot_of(&id) {
        put(on, None);
    }
    {
        let mut s = gm();
        s.items.retain(|x| *x != id);
        s.lv.shift_remove(&id);
        s.runes.shift_remove(&id);
        s.gold += pay;
    }
    changed();
}
/// На скільки річ краща за вдягнену в той самий слот: груба оцінка для стрілок ▲ і ▼.
pub fn item_gain(id: &str) -> i32 {
    let score = |i: &str| -> i32 {
        item_stats(i, item_level(i)).iter().map(|(k, v)| v * match k.s() {
            "atk" | "def" | "magic" => 10,
            "spd" => 25,
            "mana_max" | "init" => 5,
            "dmg" | "regen" => 3,
            _ => 1,
        }).sum()
    };
    let score = |i: &str| score(i) + db::item(i).eff.iter().map(|q| 8 + q.1.abs()).sum::<i32>();
    let kind = db::item(id).slot;
    let worn: Vec<Option<Id>> = db().i.equip.iter().filter(|q| q.kind == kind).map(|q| g().eq.get(&q.key).copied()).collect();
    let low = worn.iter().map(|w| w.map_or(0, |w| score(&w))).min().unwrap_or(0);
    score(id) - low
}

/// Показник героїні разом зі спорядженням і комплектами.
pub fn stat(k: &str) -> i32 {
    let s = g();
    let mut v = match k {
        "atk" => s.atk,
        "def" => s.def,
        "magic" => s.magic,
        "mana_max" => s.mana_max,
        "lead" => s.lead * 5,
        _ => 0,
    };
    for i in s.eq.values() {
        v += item_stat(i, k, s.lv.get(i).copied().unwrap_or(0));
    }
    let m = &db().m;
    v += m.heroes[&s.hero].stats.get(k).copied().unwrap_or(0) + m.classes[&s.class].stats.get(k).copied().unwrap_or(0);
    v += s.extra.get(k).copied().unwrap_or(0);
    for (id, r) in &s.skills {
        if let Some(d) = m.skills.get(id).filter(|d| d.stat.is_some_and(|x| x == *k)) {
            v += d.vals[(*r as usize).clamp(1, d.vals.len()) - 1];
        }
    }
    // застава й супутник
    let kl = |b: &str| s.keep.get(b).copied().unwrap_or(0).clamp(0, 3) as usize;
    v += match k {
        // запас один на все військо, тож із рівнями воно стає більшим або добірнішим
        "lead" => [0, 20, 40, 70][kl("barracks")] + 20 * (s.level - 1),
        "mana_max" => [0, 4, 8, 14][kl("tower")],
        "magic" => [0, 1, 2, 4][kl("tower")],
        "ride" => [0, 8, 16, 25][kl("stable")],
        _ => 0,
    };
    if let Some(d) = s.mate.and_then(|m| db().c.mates.get(&m)) {
        let full = s.side.get(&d.quests[1]).copied().unwrap_or(0) == 2;
        v += d.stats.get(k).copied().unwrap_or(0) * if full { 2 } else { 1 };
    }
    v += crate::pet::stat(k, &s) + crate::kit::stat(k, &s);
    v += crate::deeds::gives(k, &s.medals);
    boosts(|q, n| {
        if q.strip_prefix("stat.") == Some(k) {
            v += n;
        }
    });
    for (id, st) in &db().i.sets {
        let n = set_count(id);
        for (need, b) in &st.bonus {
            if n >= need.parse::<i32>().unwrap_or(99) {
                v += b.get(k).copied().unwrap_or(0);
            }
        }
    }
    v
}

/// Оновлює бойову картку Ярини: рівень, речі й таланти.
pub fn sync() {
    let l = g().level;
    let mut u = db().u.units["hero"].clone();
    u.name = hero_name();
    // героїня росте окремо від війська й на вищих рівнях варта кількох загонів
    u.hp = 140 + 24 * (l - 1) + stat("hp");
    u.atk = 8 + l;
    u.def = 5 + l / 2;
    u.dmg = [16 + 3 * (l - 1) + stat("dmg"), 24 + 4 * (l - 1) + stat("dmg")];
    u.spd = 4 + stat("spd");
    u.init = 6 + stat("init");
    u.regen = stat("regen");
    db::set_hero(troop(&u));
}

pub fn slot_of(id: &str) -> Option<Id> {
    g().eq.iter().find(|(_, v)| **v == *id).map(|(k, _)| *k)
}

/// Вдягнути або зняти: річ сама шукає вільний слот свого виду.
pub fn equip(id: Id) {
    if let Some(on) = slot_of(&id) {
        put(on, None);
        return;
    }
    let kind = db::item(&id).slot;
    let fits: Vec<Id> = db().i.equip.iter().filter(|q| q.kind == kind).map(|q| q.key).collect();
    let free = fits.iter().find(|k| !g().eq.contains_key(*k)).copied();
    if let Some(k) = free.or(fits.first().copied()) {
        put(k, Some(id));
    }
}

/// Покласти річ у певний слот; `None` знімає.
pub fn put(slot: Id, id: Option<Id>) {
    match id {
        Some(id) => {
            if let Some(was) = slot_of(&id) {
                gm().eq.shift_remove(&was);
            }
            gm().eq.insert(slot, id);
        }
        None => {
            gm().eq.shift_remove(&slot);
        }
    }
    sync();
    fit();
    changed();
    dressed();
}

/// Якщо лідерство впало, зайві воїни йдуть у резерв або повертаються золотом.
fn fit() {
    // до 2.8 у строю стояло дев'ять загонів: зайві йдуть у резерв, а як і там тісно, лишають золото
    let mut late = vec![];
    while g().army.len() > SLOTS {
        let a = gm().army.remove(SLOTS);
        late.push(db::unit(&a.0).name.clone());
        if g().reserve.len() < RES {
            gm().reserve.push(a);
        } else {
            gm().gold += a.1 * db::unit(&a.0).cost;
        }
    }
    if !late.is_empty() {
        toast(format!("У строю тепер п'ять загонів. У резерв пішли: {}", late.join(", ").to_lowercase()));
    }
    // у 2.9 загони бували більші за десять: зайві в резерві стають окремими загонами
    let len = g().reserve.len();
    for i in 0..len {
        let Squad(id, n, x, way) = g().reserve[i];
        let most = db::most(&id);
        if n > most {
            gm().reserve[i].1 = most;
            let k = (n - most).min(room_as(&id, List::Reserve, way));
            add(id, k, List::Reserve, x, way);
            gm().gold += (n - most - k) * db::unit(&id).cost;
        }
    }
    // другий загін того самого виду чекає в резерві
    let mut k = 0;
    while k < g().army.len() {
        let a = g().army[k];
        if g().army[..k].iter().any(|q| q.0 == a.0) {
            gm().army.remove(k);
            add(a.0, a.1, List::Reserve, a.2, a.3);
            toast(format!("Один вид стає в стрій одним загоном: {} пішли в резерв", db::unit(&a.0).name.to_lowercase()));
        } else {
            k += 1;
        }
    }
    // завеликий загін лишає в строю найбільше дозволене
    let len = g().army.len();
    for i in 0..len {
        let Squad(id, n, x, way) = g().army[i];
        let m = n - db::most(&id);
        if m > 0 {
            gm().army[i].1 -= m;
            let k = m.min(room_as(&id, List::Reserve, way));
            add(id, k, List::Reserve, x, way);
            gm().gold += (m - k) * db::unit(&id).cost;
        }
    }
    // бракує лідерства: воїни йдуть із кінця строю, а перший загін лишає хоча б одного
    let mut gone = vec![];
    while used() > stat("lead") {
        let Some(i) = g().army.len().checked_sub(1) else { break };
        let Squad(id, n, x, way) = g().army[i];
        let m = (n - cap(&id).max((i == 0) as i32)).max(0);
        if m == 0 {
            break;
        }
        gm().army[i].1 -= m;
        if n == m {
            gm().army.pop();
        }
        let k = m.min(room_as(&id, List::Reserve, way));
        add(id, k, List::Reserve, x, way);
        gm().gold += (m - k) * db::unit(&id).cost;
        gone.push(format!("{} {m}", db::unit(&id).name.to_lowercase()));
    }
    if !gone.is_empty() {
        toast(format!("Замало лідерства. У резерв пішли: {}", gone.join(", ")));
    }
}

pub fn gain(id: Id) {
    let mut s = gm();
    if s.items.contains(&id) {
        s.gold += (db::item(&id).price as f32 * 0.4) as i32;
    } else {
        s.items.push(id);
    }
    drop(s);
    changed();
}

// ---------- дари присяги ----------
fn gift_of(q: &'static db::Gifts, k: i32) -> &'static db::Gift {
    match k {
        0 | 1 => &q.all[k as usize],
        _ => q.own.get(&g().hero).unwrap_or(&q.all[0]),
    }
}
/// Три дари порога: два спільні й власний дар героя.
pub fn gift_row(q: &'static db::Gifts) -> [&'static db::Gift; 3] {
    [0, 1, 2].map(|k| gift_of(q, k))
}
pub fn gifts() -> impl Iterator<Item = &'static db::Gift> {
    let l: Vec<_> = g().gifts.iter().map(|(k, v)| (*k, *v)).collect();
    l.into_iter().filter_map(|(k, v)| db().gr.gifts.iter().find(|q| k == *q.level.to_string()).map(|q| gift_of(q, v)))
}
/// Найнижчий пройдений поріг, де дар іще не обрано.
pub fn gift_due() -> Option<&'static db::Gifts> {
    let s = g();
    db().gr.gifts.iter().find(|q| s.level >= q.level && !s.gifts.contains_key(&Id::new(&q.level.to_string())))
}
// ---------- школа чарів ----------
/// Чого коштує наступний рівень закляття: золото й кристали. `None` — вищого немає.
pub fn school_price(id: &str) -> Option<(i32, i32)> {
    let (gold, gems) = match g().spells.get(id).copied().unwrap_or(0) {
        1 => (700, 8),
        2 => (2400, 20),
        _ => return None,
    };
    Some(((gold as f32 * (1.0 - 0.1 * keep("tower") as f32)) as i32, gems))
}
pub fn school(id: Id) -> bool {
    let Some((gold, gems)) = school_price(&id) else { return false };
    {
        let mut s = gm();
        if s.gold < gold || s.gems < gems {
            return false;
        }
        s.gold -= gold;
        s.gems -= gems;
        *s.spells.get_mut(&id).unwrap() += 1;
    }
    changed();
    true
}

// ---------- вміння ----------
pub fn rank_of(id: &str) -> usize {
    g().skills.get(id).copied().unwrap_or(0) as usize
}
/// Значення вивченого вміння, 0 — не вивчено.
pub fn sk(id: &str) -> i32 {
    let r = rank_of(id);
    let worn: i32 = g().eq.values().filter_map(|i| db::item(i).eff.iter().find(|q| q.0.strip_prefix("sk.") == Some(id)).map(|q| *q.1)).sum();
    let gift: i32 = gifts().filter_map(|q| q.eff.iter().find(|e| e.0.strip_prefix("sk.") == Some(id)).map(|e| *e.1)).sum();
    // зібрані регалії підсилюють ту, що на героїні
    let kin = if id == "m_flow" { regalia_kin() } else { 0 };
    // одне вміння відповідає одразу за кілька прибавок
    let twin = match id {
        "d_learn" | "s_vet" => sk("d_school"),
        "d_find" => sk("d_luck"),
        "d_trade" => sk("d_luck") / 2,
        _ => 0,
    };
    worn + gift + kin + twin + if r == 0 { 0 } else { db().m.skills[id].vals[r.min(db().m.skills[id].vals.len()) - 1] }
}
/// Скільки ще регалій знайдено, крім вдягненої; 0, якщо жодної не вдягнено.
pub fn regalia_kin() -> i32 {
    let s = g();
    if !s.eq.contains_key("regalia") {
        return 0;
    }
    s.items.iter().filter(|i| db::item(i).slot == "regalia").count() as i32 - 1
}
/// Те саме у частках: 14 -> 0.14.
pub fn skp(id: &str) -> f32 {
    sk(id) as f32 / 100.0
}
pub fn points_in(b: usize) -> i32 {
    match db().m.branches[b].pool.s() {
        "army" => g().points,
        "class" => g().kpoints,
        _ => g().hpoints,
    }
}
/// Усі нерозподілені очки.
pub fn free_points() -> i32 {
    // коли все вивчено, зайві очки вже нікуди не кличуть
    ["army", "hero", "class"].iter().map(|p| {
        let l = || (0..db().m.branches.len()).filter(|b| db().m.branches[*b].pool == *p);
        let left: i32 = l().flat_map(crate::tree::of).map(|i| (db().m.skills[&i].vals.len() - rank_of(&i).min(db().m.skills[&i].vals.len())) as i32).sum();
        l().next().map_or(0, points_in).min(left)
    }).sum()
}
pub fn can_learn(id: &str) -> bool {
    let d = &db().m.skills[id];
    points_in(d.b) > 0 && rank_of(id) < d.vals.len() && d.req.iter().all(|q| rank_of(&q.0) >= q.1) && d.hero.is_none_or(|h| h == g().hero) && d.class.is_none_or(|c| c == g().class)
}
pub fn learn(id: Id) -> bool {
    if !can_learn(&id) {
        return false;
    }
    {
        let pool = db().m.branches[db().m.skills[&id].b].pool;
        let mut s = gm();
        match pool.s() {
            "army" => s.points -= 1,
            "class" => s.kpoints -= 1,
            _ => s.hpoints -= 1,
        }
        *s.skills.entry(id).or_insert(0) += 1;
    }
    sync();
    changed();
    true
}
/// Скільки коштує забути все й розподілити очки заново.
pub fn reset_cost() -> i32 {
    50 * g().level
}
pub fn reset_skills() -> bool {
    let c = reset_cost();
    if g().gold < c || g().skills.is_empty() {
        return false;
    }
    let old = std::mem::take(&mut gm().skills);
    let (mut a, mut h, mut k) = (0, 0, 0);
    for (id, r) in old {
        match db().m.branches[db().m.skills[&id].b].pool.s() {
            "army" => a += r,
            "class" => k += r,
            _ => h += r,
        }
    }
    {
        let mut s = gm();
        s.gold -= c;
        s.points += a;
        s.hpoints += h;
        s.kpoints += k;
    }
    sync();
    fit();
    changed();
    true
}
/// Скільки коштує перейти до іншого класу; очки класу повертаються.
pub fn class_cost() -> i32 {
    300 + 60 * g().level
}
pub fn change_class(c: Id) -> bool {
    let pay = class_cost();
    if g().gold < pay || g().class == c {
        return false;
    }
    let old: Vec<Id> = g().skills.keys().copied().filter(|k| db().m.skills[k].class.is_some()).collect();
    {
        let mut s = gm();
        s.gold -= pay;
        for k in old {
            let r = s.skills.shift_remove(&k).unwrap_or(0);
            s.kpoints += r;
        }
        s.class = c;
    }
    sync();
    fit();
    changed();
    true
}
/// Усе, що посилює війська та героїню: дерево класу й руни на вдягнених речах.
fn boosts(mut f: impl FnMut(&str, i32)) {
    let s = g();
    let m = &db().m;
    for (id, r) in &s.skills {
        let Some(d) = m.skills.get(id).filter(|d| !d.eff.is_empty() && *r > 0) else { continue };
        let v = d.vals[(*r as usize).clamp(1, d.vals.len()) - 1];
        d.eff.iter().for_each(|(k, n)| f(k, v * n));
    }
    for q in gifts() {
        q.eff.iter().filter(|e| !e.0.starts_with("sk.")).for_each(|(k, v)| f(k, *v));
    }
    for i in s.eq.values() {
        db::item(i).eff.iter().filter(|q| !q.0.starts_with("sk.")).for_each(|(k, v)| f(k, *v));
        for r in s.runes.get(i).into_iter().flatten() {
            if let Some(r) = db().gr.runes.get(r) {
                r.eff.iter().for_each(|(k, v)| f(k, *v));
            }
        }
    }
}
/// Картка загону з усім, що дають героїня, її клас і руни.
pub fn troop(u: &db::Unit) -> db::Unit {
    let mut o = u.clone();
    boosts(|k, v| {
        if let Some((r, k)) = k.split_once('.')
            && r != "stat"
            && u.role(r)
        {
            o.grow(k, v);
        }
    });
    if !u.hero {
        o.mend += regalia_kin();
        if u.role("ranged") && rank_of("u5") > 0 {
            o.crit += 10;
        }
    }
    o
}
/// Три руни на вибір для речі; для того самого рівня завжди ті самі.
pub fn rune_offers(id: &str, lv: i32) -> Vec<Id> {
    let have = g().runes.get(id).cloned().unwrap_or_default();
    let seed = id.bytes().fold(lv as usize * 131 + 3, |a, b| a * 31 % 9973 + b as usize);
    let mut l: Vec<Id> = db().gr.runes.keys().copied().filter(|k| !have.contains(k)).collect();
    l.sort_by_key(|k| k.bytes().fold(seed, |a, b| a * 17 % 7919 + b as usize));
    l.truncate(3);
    l
}
/// Рівні покращення, на яких річ приймає руну.
pub const RUNE_AT: [i32; 3] = [3, 5, 7];
/// Скільки рун річ уже могла б мати, але не має.
pub fn rune_free(id: &str) -> bool {
    let lv = item_level(id);
    RUNE_AT.iter().filter(|q| lv >= **q).count() > g().runes.get(id).map_or(0, |r| r.len())
}
pub fn set_rune(id: Id, r: Id) {
    gm().runes.entry(id).or_default().push(r);
    sync();
    changed();
}
/// Бойові дії героїні: власна навичка й відкриті вмінням.
pub fn acts() -> Vec<Id> {
    let s = g();
    let m = &db().m;
    // вміння помічника мають власну кнопку: pet::acts
    let mut l = vec![m.heroes[&s.hero].act];
    l.extend(s.skills.keys().filter_map(|k| m.skills.get(k)?.abil));
    l.extend(s.mate.and_then(|k| db().c.mates.get(&k)).map(|d| d.act));
    l
}
pub fn knows(spell: &str) -> bool {
    g().spells.contains_key(spell)
}
/// Вивчити закляття або підняти його рівень. Повертає новий рівень, 0 — вже найвищий.
pub fn teach(id: Id) -> i32 {
    let mut s = gm();
    let n = s.spells.entry(id).or_insert(0);
    if *n >= 3 {
        return 0;
    }
    *n += 1;
    *n
}

// ---------- військо ----------
#[derive(Clone, Copy, PartialEq)]
pub enum List {
    Army,
    Reserve,
}
impl List {
    fn slots(self) -> usize {
        if self == List::Army { SLOTS } else { RES }
    }
}
fn list(l: List) -> Ref<'static, Squads> {
    Ref::map(g(), |s| if l == List::Army { &s.army } else { &s.reserve })
}
fn list_mut(l: List) -> RefMut<'static, Squads> {
    RefMut::map(gm(), |s| if l == List::Army { &mut s.army } else { &mut s.reserve })
}

/// Скільки лідерства займає один воїн: вміння героя роблять близьких йому дешевшими.
pub fn need(id: &str) -> i32 {
    let u = db::unit(id);
    let mut k = 0;
    boosts(|q, v| {
        if let Some(r) = q.strip_suffix(".save") && u.role(r) {
            k += v;
        }
    });
    ((u.lead * (100 - k.min(60)) + 99) / 100).max(1)
}
/// Скільки лідерства займає військо. «Власна гвардія» здешевлює найдорожчий загін.
pub fn weigh(l: impl Iterator<Item = (Id, i32)>) -> i32 {
    let l: Vec<i32> = l.map(|(id, n)| need(&id) * n).collect();
    l.iter().sum::<i32>() - l.iter().max().copied().unwrap_or(0) * sk("d_elite") / 100
}
/// Чи діє «Не числом»: у строю не більше трьох загонів.
pub fn few() -> bool {
    g().army.len() <= 3
}
/// Перевіряє стрій після зміни лідерства.
pub fn refit() {
    fit();
    changed();
}
pub fn used() -> i32 {
    weigh(g().army.iter().map(|a| (a.0, a.1)))
}
/// Найбільше воїнів цього виду в строю поруч із тими, хто вже там стоїть.
pub fn cap(id: &str) -> i32 {
    let all = stat("lead");
    let rest: Vec<(Id, i32)> = g().army.iter().filter(|a| a.0 != *id).map(|a| (a.0, a.1)).collect();
    (1..=db::most(id)).rev().find(|n| weigh(rest.iter().copied().chain([(Id::new(id), *n)])) <= all).unwrap_or(0)
}
pub fn power() -> f32 {
    let t = db::power("hero", 1) + g().army.iter().map(|a| db::might(a.unit(), a.1)).sum::<f32>();
    t * (1.0 + 0.04 * (stat("atk") + stat("def")) as f32) + stat("magic") as f32 * 10.0
}
/// Найбільший загін у списку: у війську його обмежує лідерство, у резерві — ніщо.
fn top(id: &str, l: List) -> i32 {
    if l == List::Reserve { db::most(id) } else { cap(id) }
}
/// Скільки ще воїнів цього виду вміститься: у неповні загони та вільні слоти.
pub fn room(id: &str, l: List) -> i32 {
    room_as(id, l, 0)
}
/// Те саме для загону з гілкою: чужа гілка місцем не ділиться.
fn room_as(id: &str, l: List, way: i32) -> i32 {
    let c = top(id, l);
    let q = list(l);
    if l == List::Army {
        // один вид стає в стрій лише одним загоном: так його лідерство видно одразу
        return match q.iter().find(|a| a.0 == *id) {
            Some(a) if way == 0 || a.3 == way => (c - a.1).max(0),
            Some(_) => 0,
            None if q.len() < SLOTS => c.max(0),
            None => 0,
        };
    }
    l.slots().saturating_sub(q.len()) as i32 * c + q.iter().filter(|a| a.0 == *id && (way == 0 || a.3 == way)).map(|a| (c - a.1).max(0)).sum::<i32>()
}
fn add(id: Id, mut n: i32, l: List, xp: i32, way: i32) {
    let c = db::most(&id).max(1);
    let mut q = list_mut(l);
    // різні гілки не змішуються, а новачки вчаться в тих, хто є
    for a in q.iter_mut().filter(|a| a.0 == id && (way == 0 || a.3 == way)) {
        let k = (c - a.1).clamp(0, n.max(0));
        // новачки розбавляють досвід загону
        if k > 0 {
            a.2 = (a.2 * a.1 + xp * k) / (a.1 + k);
        }
        a.1 += k;
        n -= k;
    }
    while n > 0 {
        let k = n.min(c);
        q.push(Squad(id, k, xp, way));
        n -= k;
    }
}

/// Ціна воїна з торгівлею.
pub fn cost(id: &str) -> i32 {
    cheap(db::unit(id).cost)
}
pub fn cheap(price: i32) -> i32 {
    (price as f32 * (1.0 - skp("d_trade"))).round() as i32
}
/// Приєднує загін: у військо, а що не влізло — у резерв.
pub fn join(id: Id, n: i32, xp: i32, way: i32) {
    let k = n.min(room_as(&id, List::Army, way));
    add(id, k, List::Army, xp, way);
    let j = (n - k).min(room_as(&id, List::Reserve, way));
    add(id, j, List::Reserve, xp, way);
    changed();
}
/// Досвід загонам після перемоги.
pub fn drill_army(xp: i32) -> Vec<(Id, i32)> {
    let gain = (xp as f32 / 3.0 * (1.0 + skp("s_vet"))) as i32;
    let mut up = vec![];
    for a in gm().army.iter_mut() {
        let was = a.rank();
        a.2 += gain;
        if a.rank() > was {
            up.push((a.0, a.rank()));
        }
    }
    // навчальний двір застави вчить і тих, хто чекає в резерві
    let part = gain * [0, 1, 2, 3][keep("yard").clamp(0, 3) as usize] / 3;
    if part > 0 {
        gm().reserve.iter_mut().for_each(|a| a.2 += part);
    }
    up
}

/// Найняти можна й понад військо: зайві стають у резерв.
pub fn can_hire(id: &str) -> i32 {
    let cost = cost(id).max(1);
    let m = g().stock.get(id).copied().unwrap_or(0).min(g().gold / cost);
    m.min(room(id, List::Army) + room(id, List::Reserve)).max(0)
}
pub fn hire(id: Id, n: i32) {
    if n <= 0 || n > can_hire(&id) {
        return;
    }
    let price = cost(&id) * n;
    {
        let mut s = gm();
        s.gold -= price;
        *s.stock.get_mut(&id).unwrap() -= n;
    }
    let k = n.min(room(&id, List::Army));
    let xp = if keep("yard") >= 3 { db::RANKS[1].1 } else { 0 };
    add(id, k, List::Army, xp, 0);
    if n > k {
        add(id, n - k, List::Reserve, xp, 0);
        toast(format!("У резерв: {}, {}", db::unit(&id).name.to_lowercase(), n - k));
    }
    changed();
}
pub fn to_reserve(i: i32) -> bool {
    if i < 0 || i as usize >= g().army.len() {
        return false;
    }
    let a = g().army[i as usize];
    if room_as(&a.0, List::Reserve, a.3) < a.1 {
        return false;
    }
    gm().army.remove(i as usize);
    add(a.0, a.1, List::Reserve, a.2, a.3);
    changed();
    true
}
pub fn from_reserve(i: i32) -> bool {
    let i = i as usize;
    let Some(a) = g().reserve.get(i).copied() else { return false };
    let n = a.1.min(room_as(&a.0, List::Army, a.3));
    if n <= 0 {
        return false;
    }
    let mut s = gm();
    s.reserve[i].1 -= n;
    if s.reserve[i].1 <= 0 {
        s.reserve.remove(i);
    }
    drop(s);
    add(a.0, n, List::Army, a.2, a.3);
    changed();
    true
}
pub fn swap(i: usize, j: usize) {
    gm().army.swap(i, j);
    changed();
}

/// Скільки досвіду треба, щоб закінчити рівень `l`: далі щоразу більше.
pub fn xp_at(l: i32) -> i32 {
    45 + (l - 1) * 35 + ((l - 1) * (l - 1) * 53) / 20
}
pub fn xp_need() -> i32 {
    xp_at(g().level)
}
pub fn add_xp(n: i32) {
    gm().xp += n;
    while g().xp >= xp_need() {
        let need = xp_need();
        let mut s = gm();
        s.xp -= need;
        s.level += 1;
        s.lead += 8;
        let (a, z) = (points_at(s.level - 1), points_at(s.level));
        s.points += z.0 - a.0;
        s.hpoints += z.1 - a.1;
        s.kpoints += z.2 - a.2;
    }
    sync();
    changed();
}

/// Скільки коштує повернути полеглих останнього бою.
pub fn heal_cost() -> i32 {
    let k = 1.0 - 0.25 * keep("clinic") as f32;
    g().fallen.iter().map(|(id, n)| (db::unit(id).cost as f32 * *n as f32 * 0.5 * k) as i32).sum()
}
pub fn heal() {
    let c = heal_cost();
    gm().gold -= c;
    let f = std::mem::take(&mut gm().fallen);
    for (id, n) in f {
        join(id, n, 0, 0);
    }
    changed();
}

/// Частка полеглих, яких лише поранено: легка, звичайна, важка складність.
pub const WOUNDED: [f32; 3] = [1.0, 0.5, 0.3];
/// Скільки днів поранений лікується сам, без табору.
pub const REST: f32 = 0.75;
/// Повертає поранених у стрій: усіх або лише тих, чий час настав.
pub fn recover(all: bool) -> i32 {
    let t = now();
    let l = std::mem::take(&mut gm().hurt);
    let (ready, wait): (Vec<_>, Vec<_>) = l.into_iter().partition(|q| all || q.4 <= t);
    gm().hurt = wait;
    ready.iter().for_each(|q| join(q.0, q.1, q.2, q.3));
    ready.iter().map(|q| q.1).sum()
}
pub fn hurt_count() -> i32 {
    g().hurt.iter().map(|q| q.1).sum()
}

// ---------- застава й супутники ----------
/// Рівень будівлі застави.
pub fn keep(b: &str) -> i32 {
    g().keep.get(b).copied().unwrap_or(0)
}
pub fn build(id: Id) -> bool {
    let n = keep(&id);
    let Some(l) = db().c.keep[&id].levels.get(n as usize) else { return false };
    if g().gold < l.cost {
        return false;
    }
    {
        let mut s = gm();
        s.gold -= l.cost;
        s.keep.insert(id, n + 1);
        if id == "store" && n == 0 {
            s.till = s.day;
        }
    }
    sync();
    changed();
    true
}
/// Скільки золота чекає в коморі.
pub fn till() -> i32 {
    let s = g();
    let n = s.keep.get("store").copied().unwrap_or(0).clamp(0, 3) as usize;
    (s.day - s.till).clamp(0, 5) * [0, 80, 190, 380][n]
}
pub fn take_till() -> i32 {
    let n = till();
    let mut s = gm();
    s.gold += n;
    s.till = s.day;
    n
}
/// Кого зараз можна найняти на заставі.
pub fn keep_hire() -> Vec<Id> {
    db().c.hire.iter().filter(|q| keep(&q.0) >= q.1).flat_map(|q| q.2.iter().copied()).collect()
}
pub fn mate() -> Option<&'static db::MateDef> {
    db().c.mates.get(&g().mate?)
}
/// Чи відкрив супутник повну силу.
pub fn mate_full(id: &str) -> bool {
    side_state(&db().c.mates[id].quests[1]) == 2
}
/// Сила дії супутника, що йде поруч.
pub fn mate_power() -> i32 {
    let (Some(d), Some(id)) = (mate(), g().mate) else { return 0 };
    let k = if mate_full(&id) { 2 } else { 0 };
    d.power[k] + d.power[k + 1] * (g().level - 1) / if d.power[0] >= 300 { 1 } else { 2 }
}
/// Опис бойової дії; у супутників «%» — сила.
pub fn act_text(id: &str) -> String {
    let t = &db().m.acts[id].text;
    if crate::pet::is_act(id) { t.replace('%', &crate::pet::power(id).to_string()) } else if id.starts_with("m_") { t.replace('%', &mate_power().to_string()) } else { t.clone() }
}
/// Гвардія обирає гілку.
pub fn set_way(l: List, i: usize, way: i32) {
    if let Some(q) = list_mut(l).get_mut(i) {
        q.3 += way;
    }
    changed();
}
/// Загін отримує рису `tier` за номером у таблиці.
pub fn set_trait(l: List, i: usize, tier: i32, id: Id) {
    let n = db().gr.traits.get_index_of(&id).unwrap() as i32 + 1;
    if let Some(q) = list_mut(l).get_mut(i) {
        q.3 += n * if tier == 1 { 10 } else { 1000 };
    }
    changed();
}

/// Час гри в добах.
pub fn grown(key: &str) -> bool {
    g().regrow.get(key).is_none_or(|t| now() >= *t)
}
pub fn now() -> f32 {
    let s = g();
    s.day as f32 + s.clock
}
pub fn night() -> bool {
    let c = g().clock;
    !(0.22..=0.8).contains(&c)
}
pub fn won(id: &str) -> bool {
    g().won.iter().any(|w| *w == *id)
}
pub fn found(id: &str) -> bool {
    g().found.iter().any(|w| *w == *id)
}

/// Стан побічного завдання: 0 — ще не чули, 1 — у роботі, 2 — виконано.
pub fn side_state(id: &str) -> i32 {
    g().side.get(id).copied().unwrap_or(0)
}
pub fn side_count(d: &db::Side) -> (usize, usize) {
    if let Some(b) = &d.battle.filter(|b| !d.trail || trail_done(d) || won(b)) {
        return (won(b) as usize, 1);
    }
    ((0..d.spots.len()).filter(|i| found(&format!("{}_{i}", d.id))).count(), d.spots.len())
}
/// Скільки слідів уже оглянуто.
pub fn trail(d: &db::Side) -> usize {
    (0..d.spots.len()).filter(|i| found(&format!("{}_{i}", d.id))).count()
}
pub fn trail_done(d: &db::Side) -> bool {
    trail(d) >= d.spots.len()
}
/// Чи можна вже почути про це завдання.
pub fn side_open(d: &db::Side) -> bool {
    d.after.is_none_or(|a| side_state(&a) == 2)
}
pub fn side_ready(d: &db::Side) -> bool {
    let (a, b) = side_count(d);
    side_state(&d.id) == 1 && a >= b && d.battle.is_none_or(|b| won(&b))
}
/// Кому здавати завдання; якщо він в іншій землі, то й де саме.
pub fn giver(d: &db::Side) -> String {
    let who = if d.hunt.is_some() { "дошка полювань" } else { d.who.as_str() };
    if d.land == g().land { who.into() } else { format!("{who} ({})", db().lands[&d.land].title) }
}
/// Узяті завдання для вікна карти й підказки на екрані.
pub fn side_list() -> Vec<(&'static db::Side, String)> {
    db().side
        .iter()
        .filter(|d| side_state(&d.id) == 1)
        .map(|d| {
            let (a, b) = side_count(d);
            (d, if side_ready(d) { if d.by.is_some() { format!("Поговори із супутником: {}", d.who) } else { format!("Готово! Здай: {}", giver(d)) } } else if d.trail { if trail_done(d) { "Слід скінчився. Ворог там, де позначка на карті".into() } else { format!("{}: {} із {}", d.goal, trail(d), d.spots.len()) } } else if d.battle.is_some() { d.goal.clone() } else { format!("{} ({a}/{b})", d.goal) })
        })
        .collect()
}

pub fn quest() -> (&'static str, String) {
    if let Some(q) = crate::tale::quest() {
        return q;
    }
    let s = g();
    let n = |l: &[&str]| l.iter().filter(|x| s.won.iter().any(|w| *w == **x)).count();
    if s.land == "sand" || s.sand > 0 {
        let q = "Присяга вогню";
        return match s.sand {
            0 | 1 => (q, "Поговори з караванницею Соломією в Семи Криницях".into()),
            2 => (q, format!("Звільни Соляний шлях і Скляне поле ({}/2)", n(&["d_salt", "d_glass"]))),
            3 => (q, "Згаси всі вартові вогні на сході".into()),
            4 => (q, "Візьми Першу заставу: три бої поспіль".into()),
            5 => (q, "Підійди до вогнища Першої застави".into()),
            _ => ("Попіл і присяга", "Історію завершено. Усі землі відкриті, застава чекає".into()),
        };
    }
    if s.land == "bog" || s.bog > 0 {
        let q = "Дзвони Драговини";
        return match s.bog {
            0 | 1 => (q, "Поговори з Одаркою-перевізницею в Жаб'ячій Гаті".into()),
            2 => (q, format!("Звільни Стару гать і Павучий ліс ({}/2)", n(&["b_dam", "b_nest"]))),
            3 => (q, "Послухай камінь біля дзвонів на сході й повтори мелодію".into()),
            4 => (q, "Іди на північ, до Серця Драговини".into()),
            5 => (q, "Повернися до Одарки".into()),
            _ => ("Присяга вогню", "На краю Жаб'ячої Гаті відкрився гарячий портал: він веде у Вигорілі Піски".into()),
        };
    }
    if s.land == "snow" || s.snow > 0 {
        let q = "Крижана присяга";
        return match s.snow {
            0 | 1 => (q, "Поговори з Горицвітою в Зимівнику".into()),
            2 => (q, format!("Звільни перевал Хуг і замерзле озеро ({}/2)", n(&["s_pass", "s_lake"]))),
            3 => (q, "Проведи промені крізь лінзи в обсерваторії, щоб розтопити браму".into()),
            4 => (q, "Візьми штурмом замок Білий Іклан: три бої поспіль".into()),
            5 => (q, "Повернися до Горицвіти".into()),
            _ => ("Дзвони Драговини", "Талі води відкрили в Зимівнику портал до Тихої Драговини".into()),
        };
    }
    if s.land != "home" || s.city > 0 {
        let q = "Ліхтар Сутіні";
        return match s.city {
            0 | 1 => (q, "Поговори з Пилипом-ліхтарником біля південної брами".into()),
            2 => (q, format!("Звільни браму й Сходи ткачів ({}/2)", n(&["c_gate", "c_stairs"]))),
            3 => (q, "Знайди Ліхтар сходу в підземеллі під каплицею".into()),
            4 => (q, "Здолай Пані Сутінь на верхній площі".into()),
            5 => (q, "Повернися до Пилипа-ліхтарника".into()),
            _ => ("Крижана присяга", "На верхній площі Сутіні відкрився портал у засніжені гори".into()),
        };
    }
    let q = "Присяга на попелі";
    match s.stage {
        0 => (q, "Знайди старосту Маркіяна у Вільшанці".into()),
        1 => (q, "Найми бодай один новий загін у Богдана Кременя".into()),
        2 => (q, format!("Прожени попільників ({}/3)", n(&["farm", "bridge", "fort"]))),
        3 => (q, "Повернися до старости Маркіяна".into()),
        _ => ("Ліхтар Сутіні", "За Сьомою заставою відкрився портал до міста Сутінь".into()),
    }
}
