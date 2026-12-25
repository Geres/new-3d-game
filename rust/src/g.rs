//! Стан гри: військо, речі, завдання, збереження й налаштування.
use crate::db::{self, Id, MAX_STACK, Map, db};
use godot::classes::ConfigFile;
use godot::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::cell::{Cell, Ref, RefCell, RefMut};
use std::collections::VecDeque;

const SAVE: &str = "user://save1.json";
const CFG: &str = "user://settings.cfg";
/// Загонів у війську; Ярина має власний, десятий слот.
pub const SLOTS: usize = 9;
/// Резерв: 40 загонів, у кожному до 10 воїнів незалежно від лідерства.
pub const RES: usize = 40;

pub type Squads = Vec<(Id, i32)>;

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
    pub paths: Map<i32>,
    pub talents: Vec<Id>,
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
    pub pages: i32,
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
    pub nights: Map<i32>,
    pub lens: Vec<i32>,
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
            army: vec![("reapers".into(), 8), ("slingers".into(), 5), ("militia".into(), 4)],
            reserve: vec![],
            stock: map(vec![("huskies", 10), ("bulls", 4), ("yetis", 2), ("lampers", 8), ("stags", 6), ("reapers", 30), ("slingers", 24), ("foxes", 20), ("healers", 12), ("militia", 24), ("wolves", 12), ("archers", 14), ("swords", 10), ("runists", 6)]),
            spells: map(vec![("fire", 1), ("heal", 1), ("stone", 1)]),
            paths: map(vec![("order", 0), ("power", 0), ("anarchy", 0), ("mastery", 0)]),
            talents: vec![],
            stage: 0,
            won: vec![],
            chest: false,
            choice: String::new(),
            pos: [2.0, 84.0],
            yaw: 0.0,
            horse: [6.0, 86.0],
            points: 0,
            time: 0.0,
            found: vec![],
            stones: vec![],
            herbs: 0,
            pages: 0,
            notes: vec![],
            items: ids("w_captain b_leather f_boots p_saddle"),
            eq: map(vec![("weapon", "w_captain".into()), ("body", "b_leather".into()), ("feet", "f_boots".into()), ("h_saddle", "p_saddle".into())]),
            shops: map(vec![
                ("olana", ids("w_axe w_spear w_staff h_hood b_mail g_brac r_moon a_ember t_belt x_tear x_coin p_shoes p_bridle p_saddle2")),
                ("pylyp", ids("f_iron h_fog g_fog r_blood b_guard t_iron x_spark x_glass p_cloth p_bell")),
                ("camp", ids("r_hunter x_crown p_saddle3 p_bridle2")),
                ("snow", ids("t_frost r_frost p_shoes2 p_cloth2 p_mane")),
            ]),
            land: "home".into(),
            city: 0,
            lit: 0,
            snow: 0,
            clock: 0.36,
            day: 1,
            fallen: Map::new(),
            nights: Map::new(),
            lens: vec![5, 3, 1, 0],
        }
    }
}

#[derive(Clone, Debug)]
pub struct Cfg {
    pub music: f32,
    pub sfx: f32,
    pub quality: i32,
    pub full: bool,
    pub sens: f32,
    pub invert: bool,
}

thread_local! {
    static S: &'static RefCell<State> = Box::leak(Box::new(RefCell::new(State::default())));
    static C: &'static RefCell<Cfg> = Box::leak(Box::new(RefCell::new(Cfg { music: 0.6, sfx: 0.8, quality: 1, full: true, sens: 1.0, invert: false })));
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
    *cfg_mut() = Cfg { music: f("music", o.music), sfx: f("sfx", o.sfx), quality: f("quality", o.quality as f32) as i32, full: b("full", o.full), sens: f("sens", o.sens), invert: b("invert", o.invert) };
}
pub fn save_cfg() {
    let mut c = ConfigFile::new_gd();
    let o = cfg().clone();
    for (k, v) in [("music", o.music.to_variant()), ("sfx", o.sfx.to_variant()), ("quality", o.quality.to_variant()), ("full", o.full.to_variant()), ("sens", o.sens.to_variant()), ("invert", o.invert.to_variant())] {
        c.set_value("main", k, &v);
    }
    c.save(CFG);
}

// ---------- збереження ----------
fn path(p: &str) -> String {
    godot::classes::ProjectSettings::singleton().globalize_path(p).to_string()
}
pub fn new_game() {
    *gm() = State::default();
    sync();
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
    let (old10, old12) = (v.get("talents").is_none(), v.get("snow").is_none());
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
    if old10 {
        migrate_1_0();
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
    sync();
    true
}

/// Збереження версії 1.0: лідерство тепер на загін, а замість бонусів за рівень таланти.
fn migrate_1_0() {
    let o = g().clone();
    let mut n = State { gold: o.gold, xp: o.xp, level: o.level, army: o.army, reserve: o.reserve, spells: o.spells, stage: o.stage, won: o.won, chest: o.chest, choice: o.choice, pos: o.pos, yaw: o.yaw, horse: o.horse, time: o.time, ..State::default() };
    n.lead += (n.level - 1) * 12 + if n.choice == "order" { 20 } else { 0 };
    n.points = n.level - 1;
    *gm() = n;
    let fix = |l: Squads| -> (Squads, i32) {
        let mut back = 0;
        let l = l
            .into_iter()
            .map(|(id, n)| {
                let c = cap(&id);
                back += (n - c).max(0) * db::unit(&id).cost;
                (id, n.min(c))
            })
            .filter(|q| q.1 > 0)
            .collect();
        (l, back)
    };
    let (a, r) = (g().army.clone(), g().reserve.clone());
    let ((a, x), (r, y)) = (fix(a), fix(r));
    let mut s = gm();
    s.army = if a.is_empty() { vec![("reapers".into(), 8)] } else { a };
    s.reserve = r;
    s.gold += x + y;
}

// ---------- спорядження ----------
pub fn set_count(set: &str) -> i32 {
    g().eq.values().filter(|i| db::item(i).set.is_some_and(|s| s == *set)).count() as i32
}

/// Показник героїні разом зі спорядженням і комплектами.
pub fn stat(k: &str) -> i32 {
    let s = g();
    let mut v = match k {
        "atk" => s.atk,
        "def" => s.def,
        "magic" => s.magic,
        "mana_max" => s.mana_max,
        "lead" => s.lead,
        _ => 0,
    };
    for i in s.eq.values() {
        v += db::item(i).stats.get(k).copied().unwrap_or(0);
    }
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
    u.hp = 150 + 22 * (l - 1) + stat("hp");
    u.atk = 8 + l;
    u.def = 5 + l / 2;
    u.dmg = [18 + 3 * (l - 1) + stat("dmg"), 26 + 4 * (l - 1) + stat("dmg")];
    u.spd = 4 + stat("spd");
    u.init = 6 + stat("init");
    u.regen = stat("regen");
    db::set_hero(u);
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
    for i in 0..g().army.len() {
        let (id, n) = g().army[i];
        let m = n - cap(&id).max(1);
        if m <= 0 {
            continue;
        }
        gm().army[i].1 -= m;
        let k = m.min(room(&id, List::Reserve));
        add(id, k, List::Reserve);
        if m > k {
            gm().gold += (m - k) * db::unit(&id).cost;
        }
        toast(format!("Лідерства замало: {}, {m} пішли в резерв", db::unit(&id).name.to_lowercase()));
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

// ---------- таланти ----------
pub fn has(t: &str) -> bool {
    g().talents.iter().any(|x| *x == *t)
}
pub fn path_steps(p: &str) -> i32 {
    let s = g();
    s.paths[p] + s.talents.iter().filter(|t| db().m.talents[*t].path == *p).count() as i32
}
pub fn can_learn(t: &str) -> bool {
    let d = &db().m.talents[t];
    g().points > 0 && !has(t) && path_steps(&d.path) >= [0, 0, 1, 3][d.ring as usize]
}
pub fn learn(t: Id) {
    if !can_learn(&t) {
        return;
    }
    let mut s = gm();
    s.points -= 1;
    s.talents.push(t);
    match t.s() {
        "o1" => s.lead += 15,
        "o4" => s.lead += 25,
        "o2" => s.def += 2,
        "p1" => s.atk += 2,
        "p4" => s.atk += 3,
        "m1" => s.mana_max += 6,
        "m2" => s.magic += 2,
        "m5" => s.mana_max += 10,
        _ => {}
    }
    drop(s);
    sync();
    changed();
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

/// Найбільше воїнів у загоні: лідерство діє на кожен загін окремо, але не більше 10.
pub fn cap(id: &str) -> i32 {
    (stat("lead") / db::unit(id).lead).clamp(0, MAX_STACK)
}
pub fn power() -> f32 {
    let t = db::power("hero", 1) + g().army.iter().map(|a| db::power(&a.0, a.1)).sum::<f32>();
    t * (1.0 + 0.04 * (stat("atk") + stat("def")) as f32) + stat("magic") as f32 * 10.0
}
/// Найбільший загін у списку: у війську його обмежує лідерство, у резерві лише правило про 10.
fn top(id: &str, l: List) -> i32 {
    if l == List::Reserve { MAX_STACK } else { cap(id) }
}
/// Скільки ще воїнів цього виду вміститься: у неповні загони та вільні слоти.
pub fn room(id: &str, l: List) -> i32 {
    let c = top(id, l);
    let q = list(l);
    l.slots().saturating_sub(q.len()) as i32 * c + q.iter().filter(|a| a.0 == *id).map(|a| (c - a.1).max(0)).sum::<i32>()
}
fn add(id: Id, mut n: i32, l: List) {
    let c = top(&id, l).max(1);
    let mut q = list_mut(l);
    for a in q.iter_mut().filter(|a| a.0 == id) {
        let k = (c - a.1).clamp(0, n.max(0));
        a.1 += k;
        n -= k;
    }
    while n > 0 {
        let k = n.min(c);
        q.push((id, k));
        n -= k;
    }
}

/// Найняти можна й понад військо: зайві стають у резерв.
pub fn can_hire(id: &str) -> i32 {
    let cost = db::unit(id).cost.max(1);
    let m = g().stock.get(id).copied().unwrap_or(0).min(g().gold / cost);
    m.min(room(id, List::Army) + room(id, List::Reserve)).max(0)
}
pub fn hire(id: Id, n: i32) {
    if n <= 0 || n > can_hire(&id) {
        return;
    }
    {
        let mut s = gm();
        s.gold -= db::unit(&id).cost * n;
        *s.stock.get_mut(&id).unwrap() -= n;
    }
    let k = n.min(room(&id, List::Army));
    add(id, k, List::Army);
    if n > k {
        add(id, n - k, List::Reserve);
        toast(format!("У резерв: {}, {}", db::unit(&id).name.to_lowercase(), n - k));
    }
    changed();
}
pub fn to_reserve(i: i32) -> bool {
    if i < 0 || i as usize >= g().army.len() {
        return false;
    }
    let a = g().army[i as usize];
    if room(&a.0, List::Reserve) < a.1 {
        return false;
    }
    gm().army.remove(i as usize);
    add(a.0, a.1, List::Reserve);
    changed();
    true
}
pub fn from_reserve(i: i32) -> bool {
    let i = i as usize;
    let Some(a) = g().reserve.get(i).copied() else { return false };
    let n = a.1.min(room(&a.0, List::Army));
    if n <= 0 {
        return false;
    }
    let mut s = gm();
    s.reserve[i].1 -= n;
    if s.reserve[i].1 <= 0 {
        s.reserve.remove(i);
    }
    drop(s);
    add(a.0, n, List::Army);
    changed();
    true
}
pub fn swap(i: usize, j: usize) {
    gm().army.swap(i, j);
    changed();
}

pub fn xp_need() -> i32 {
    90 + (g().level - 1) * 70
}
pub fn add_xp(n: i32) {
    gm().xp += n;
    while g().xp >= xp_need() {
        let need = xp_need();
        let mut s = gm();
        s.xp -= need;
        s.level += 1;
        s.lead += 12;
        s.points += 1;
    }
    sync();
    changed();
}

/// Скільки коштує повернути полеглих останнього бою.
pub fn heal_cost() -> i32 {
    g().fallen.iter().map(|(id, n)| (db::unit(id).cost as f32 * *n as f32 * 0.5) as i32).sum()
}
pub fn heal() {
    let c = heal_cost();
    gm().gold -= c;
    let f = std::mem::take(&mut gm().fallen);
    for (id, n) in f {
        let k = n.min(room(&id, List::Army));
        add(id, k, List::Army);
        let j = (n - k).min(room(&id, List::Reserve));
        add(id, j, List::Reserve);
    }
    changed();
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

pub fn quest() -> (&'static str, String) {
    let s = g();
    let n = |l: &[&str]| l.iter().filter(|x| s.won.iter().any(|w| *w == **x)).count();
    if s.land == "snow" || s.snow > 0 {
        let q = "Крижана присяга";
        return match s.snow {
            0 | 1 => (q, "Поговори з Горицвітою в Зимівнику".into()),
            2 => (q, format!("Звільни перевал Хуг і замерзле озеро ({}/2)", n(&["s_pass", "s_lake"]))),
            3 => (q, "Проведи промені крізь лінзи в обсерваторії, щоб розтопити браму".into()),
            4 => (q, "Візьми штурмом замок Білий Іклан: три бої поспіль".into()),
            5 => (q, "Повернися до Горицвіти".into()),
            _ => ("Відлига", "Лід на Кряжі тріщить. Далі буде".into()),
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
