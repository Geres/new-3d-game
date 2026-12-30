//! Помічник, що росте разом із героїнею: іде слідом, чує скарби, щось знаходить і допомагає в бою.
use crate::db::{Id, Map, PetDef, db, unit};
use crate::g::{self, State, g, gm};
use crate::player::p;
use crate::terrain::{on, y};
use crate::util::*;
use crate::world::w;
use crate::{art, snd};
use godot::classes::*;
use godot::prelude::*;
use std::cell::RefCell;

pub const TOP: i32 = 30;
/// Рівні, на яких відкриваються бойові вміння, і той, на якому обирають вдачу.
pub const OPEN: [i32; 7] = [1, 4, 7, 12, 17, 22, 27];
pub const WAY: i32 = 5;
/// Пасивне вміння: рівень, ключ, назва, опис. У кожного звіра свої шість.
pub struct Gift(pub i32, pub &'static str, pub &'static str, pub &'static str);
pub fn gifts(id: &str) -> [Gift; 6] {
    match id {
        "cat" => [
            Gift(5, "first", "Перша подряпина", "На початку бою найсильніший ворожий загін дістає % шкоди."),
            Gift(10, "warm", "Тепло під боком", "Щораунду повертає ману: %."),
            Gift(15, "soft", "М'які лапи", "У першому раунді вороги завдають на 20 відсотків менше шкоди."),
            Gift(20, "life", "Десяте життя", "Раз за бій загін, який мав полягти, лишає в строю одного воїна."),
            Gift(25, "swift", "Тінь лісу", "Усі бойові вміння Кепа відновлюються на раунд швидше."),
            Gift(30, "legend", "Легенда лісу", "Шкода й лікування його бойових вмінь на чверть сильніші."),
        ],
        "jay" => [
            Gift(5, "sparks", "Жар із крил", "На початку бою кожен ворожий загін палає: % шкоди щораунду, два раунди."),
            Gift(10, "ember", "Вугілля до вугілля", "Вогонь помічниці по загону, що вже палає, на третину сильніший."),
            Gift(15, "dawn", "Світанкове пір'я", "Щораунду найслабший свій загін повертає % здоров'я."),
            Gift(20, "glare", "Проти сонця", "Ворожі стрільці весь бій завдають на 20 відсотків менше шкоди."),
            Gift(25, "blaze", "Друге дихання полум'я", "Раз на три раунди перше вміння Жарки готове знову одразу."),
            Gift(30, "legend", "Легенда неба", "Шкода й лікування її бойових вмінь на чверть сильніші."),
        ],
        "pup" => [
            Gift(5, "howl", "Бойове виття", "У першому раунді свої загони завдають на % відсотків більше шкоди."),
            Gift(10, "scent", "Чуття на слабкого", "Перші два раунди кожен ворог отримує на 8 відсотків більше шкоди."),
            Gift(15, "friend", "Старий приятель", "У бій прибігає сірий вовк: %. Після бою він іде."),
            Gift(20, "blood", "Запах перемоги", "З третього раунду свої загони завдають на 12 відсотків більше шкоди."),
            Gift(25, "pack", "Зграя не відступає", "Щораунду кожен свій загін може відповісти ворогові на удар зайвий раз."),
            Gift(30, "legend", "Легенда степу", "Шкода його бойових вмінь на чверть сильніша."),
        ],
        _ => [
            Gift(5, "scale", "Кам'яна луска", "Перші два раунди свої загони отримують на % відсотків менше шкоди."),
            Gift(10, "quake", "Важка хода", "У першому раунді вороги ходять удвічі повільніше."),
            Gift(15, "ward", "Крило над слабшим", "Щораунду найслабший свій загін стає в захист."),
            Gift(20, "toll", "Луна дзвіниці", "Перші два раунди вороги не вживають своїх вмінь."),
            Gift(25, "moss", "Мох на ранах", "Щораунду всі свої загони повертають % здоров'я."),
            Gift(30, "legend", "Легенда вежі", "Шкода й захист його бойових вмінь на чверть сильніші."),
        ],
    }
}
/// Чи відкрите пасивне вміння в того, хто поруч.
pub fn gift(k: &str) -> bool {
    let Some(id) = g().pet else { return false };
    let l = level(&id);
    gifts(&id).iter().any(|q| q.1 == k && l >= q.0)
}
/// Ким помічник виростає на п'ятнадцятому рівні: ключ, назва, що дає.
pub const PATH: i32 = 15;
pub fn paths(id: &str) -> [(&'static str, &'static str, &'static str); 3] {
    match id {
        "cat" => [("hurt", "Мисливець", "удари сильніші на 25 відсотків"), ("trick", "Хитрун", "уміння без удару відновлюються на раунд швидше"), ("heal", "Цілитель", "лікування сильніше на 40 відсотків")],
        "jay" => [("hurt", "Пожежа", "удари й вогонь сильніші на 25 відсотків"), ("trick", "Зірниця", "уміння без удару відновлюються на раунд швидше"), ("heal", "Попелюшка", "лікування сильніше на 40 відсотків")],
        "pup" => [("hurt", "Ікло", "удари сильніші на 25 відсотків"), ("trick", "Гончак", "уміння без удару відновлюються на раунд швидше"), ("bond", "Сторож", "усе, що він додає героєві поруч, більше вдвічі")],
        _ => [("hurt", "Скеля", "удари сильніші на 25 відсотків"), ("trick", "Дзвін", "уміння без удару відновлюються на раунд швидше"), ("bond", "Оберіг", "усе, що він додає героєві поруч, більше вдвічі")],
    }
}
fn path(s: &State, id: &str, k: &str) -> bool {
    s.petpath.get(id).is_some_and(|q| *q == *k)
}
/// Вміння, що б'ють, і ті, що лікують; решта хитрощі.
fn sort_of(act: &str) -> char {
    match act {
        "pj_ember" | "pc_claw" | "pc_king" | "pc_whirl" | "pw_bite" | "pg_dive" | "pj_rain" | "pj_ring" | "pw_tear" | "pg_hail" | "pg_fall" => 'h',
        "pc_lives" | "pc_purr" | "pj_phoenix" => 'm',
        _ => 't',
    }
}
/// Сила пасивного вміння для опису й бою.
pub fn gift_power(k: &str, id: &str, l: i32) -> i32 {
    match k {
        "first" => power_at(def(id).acts[0].s(), l, way(&g(), id, "wild")) * 3 / 5,
        "warm" => 1 + l / 10,
        "sparks" => 6 + 2 * l,
        "dawn" => 20 + 6 * l,
        "howl" => 12 + l / 3,
        "friend" => 1 + l / 10,
        "scale" => 10 + l / 3,
        "moss" => 8 + 2 * l,
        _ => 0,
    }
}
// ---------- вміння міцнішають від ужитку ----------
/// Найвищий ранг бойового вміння і ранг, на якому воно відновлюється швидше.
pub const RANK: i32 = 10;
pub const QUICK: i32 = 5;
/// Скільки разів за бій ужиток вчить.
const LESSONS: i32 = 4;
/// Скільки вжитків треба від рангу `r` до наступного.
fn uses_for(r: i32) -> i32 {
    2 + 2 * r
}
/// Ранг, ужитків у ньому і скільки їх треба до наступного (0 на найвищому).
pub fn rank_of(act: &str) -> (i32, i32, i32) {
    let mut n = g().petups.get(act).copied().unwrap_or(0);
    let mut r = 1;
    while r < RANK && n >= uses_for(r) {
        n -= uses_for(r);
        r += 1;
    }
    if r == RANK { (r, 0, 0) } else { (r, n, uses_for(r)) }
}
fn times_word(n: i32) -> &'static str {
    match (n % 10, n % 100) {
        (1, k) if k != 11 => "раз",
        (2..=4, k) if !(12..=14).contains(&k) => "рази",
        _ => "разів",
    }
}
/// Що дасть наступний ранг: одним рядком для вікна й книги в бою.
pub fn next_text(act: &str, l: i32, wild: bool) -> String {
    let (r, have, need) = rank_of(act);
    if need == 0 {
        return "Найвищий ранг".into();
    }
    let (now, then) = (power_rank(act, l, wild, r), power_rank(act, l, wild, r + 1));
    let mut t = format!("Ще {} {} до рангу {}", need - have, times_word(need - have), r + 1);
    if then != now {
        t += &format!(": сила {now} → {then}");
    }
    if r + 1 == QUICK {
        t += ", відновлення на раунд швидше";
    }
    t
}
/// Після десятого рівня сила росте вдвічі повільніше, щоб не випереджати героя.
fn eff(l: i32) -> i32 {
    if l <= 10 { l } else { 10 + (l - 10) / 2 }
}

pub fn def(id: &str) -> &'static PetDef {
    &db().c.pets[id]
}
/// Скільки досвіду треба від рівня `l` до наступного.
pub fn need(l: i32) -> i32 {
    if l < 10 { 20 + 15 * l } else { 155 + 8 * (l - 9) }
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
    let one = def(&id).stats.get(k).copied().unwrap_or(0);
    let mut v = one * (1 + (l.min(10) - 1) / 3 + (l - 10).max(0) / 10);
    if k == "init" {
        v = v.min(4);
    }
    v * if way(s, &id, "loyal") { 2 } else { 1 } * if path(s, &id, "bond") { 2 } else { 1 }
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
    power_rank(act, l, wild, rank_of(act).0)
}
pub fn power_rank(act: &str, l: i32, wild: bool, rank: i32) -> i32 {
    let h = g().level;
    let top = l >= TOP;
    let l = eff(l);
    // кожен ранг додає сім відсотків сили
    let more = rank - 1;
    let v = match act {
        "pj_ember" => 35 + 15 * l + 3 * h,
        "pc_claw" => 38 + 15 * l + 3 * h,
        "pc_shade" => 8 + 2 * l,
        "pc_lives" => 40 + 20 * l + 4 * h,
        "pw_bite" | "pg_dive" => 42 + 16 * l + 3 * h,
        "pj_rain" => 14 + 8 * l + 2 * h,
        "pj_blind" | "pw_howl" => 12 + 2 * l,
        "pg_wing" => 20 + 2 * l,
        "pg_roost" | "pc_purr" => 12 + 6 * l + 2 * h,
        "pc_eyes" => 14 + l,
        "pc_whirl" => 14 + 7 * l + 2 * h,
        "pc_king" => 60 + 22 * l + 4 * h,
        // Жарка: мана, вогняне коло, спалах, відродження
        "pj_spark" => return 3 + l / 3 + more / 2,
        "pj_ring" => 12 + 6 * l + 2 * h,
        "pj_flash" => 12 + l,
        "pj_phoenix" => 90 + 34 * l + 6 * h,
        // Сірко: гін, сторожа, роздерти, вожак
        "pw_chase" => return 1 + (l + more) / 10,
        "pw_guard" => 18 + l,
        "pw_tear" => 30 + 13 * l + 3 * h,
        "pw_alpha" => 14 + l,
        // Кремінчик: скам'яніння, град, дзвін, скеля
        "pg_stone" => return 1,
        "pg_hail" => 26 + 9 * l + 2 * h,
        "pg_toll" => 10 + l,
        "pg_fall" => 58 + 21 * l + 4 * h,
        _ => return (2 + l / 2 + wild as i32 + more / 3).min(crate::db::MAX_STACK),
    };
    let v = if wild { v * 135 / 100 } else { v };
    if ["pc_shade", "pj_blind", "pw_howl", "pg_wing", "pc_eyes", "pj_flash", "pw_guard", "pw_alpha", "pg_toll"].contains(&act) {
        // відсотки мають стелю
        return (v * (100 + 5 * more) / 100).min(45);
    }
    let turn = {
        let s = g();
        let id = s.pet.unwrap_or("cat".into());
        match sort_of(act) {
            'h' if path(&s, &id, "hurt") => 25,
            'm' if path(&s, &id, "heal") => 40,
            _ => 0,
        }
    };
    v * (100 + 7 * more + 25 * top as i32 + turn) / 100
}
/// Те саме для того, хто зараз поруч.
pub fn next_here(act: &str) -> String {
    let Some(id) = g().pet else { return String::new() };
    let wild = way(&g(), &id, "wild");
    next_text(act, level(&id), wild)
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
    Some((35.0 + 7.0 * eff(level(&id)) as f32) * k)
}
/// Малюк, підліток, дорослий.
pub fn size(l: i32) -> f32 {
    // навіть легенда лишається звіром при нозі, а не верховим
    0.4 + 0.02 * (l.min(10) - 1) as f32 + 0.007 * (l - 10).max(0) as f32
}
pub fn age(l: i32) -> &'static str {
    match l {
        ..=3 => "малюк",
        4..=6 => "підліток",
        7..=14 => "дорослий",
        15..=24 => "материй",
        _ => "легенда",
    }
}
pub fn unit_id(id: &str) -> Id {
    Id::new(&format!("pet_{id}"))
}
/// Постать помічника потрібного зросту.
pub fn figure(id: &str) -> Gd<Node3D> {
    let l = level(id);
    let look = &unit(&unit_id(id)).looks[0];
    // з роками вигляд міцніє: хутро довшає й темнішає, птаха розжарюється, камінь вбирає мох і час
    let t = l as f32 / TOP as f32;
    let (fur, tint) = match id {
        "cat" => (0.013 + 0.018 * t, Some(rgb(1.1 - 0.35 * t, 1.09 - 0.36 * t, 1.08 - 0.38 * t))),
        "pup" => (0.018 + 0.016 * t, Some(rgb(1.08 - 0.42 * t, 1.08 - 0.38 * t, 1.1 - 0.28 * t))),
        "jay" => (0.0, Some(rgba(1.1 + 0.55 * t, 0.86 - 0.16 * t, 0.72 - 0.42 * t, 1.0))),
        _ => (0.0, Some(rgba(1.05 - 0.3 * t, 1.05 - 0.14 * t, 1.05 - 0.28 * t, 1.0))),
    };
    let mut n = art::shape(&crate::db::Look { fur, tint, ..look.clone() });
    if id == "cat" && l >= 20 {
        eyes(&n, l);
    }
    crate::kit::dress(id, &n, l, fur * if id == "cat" { 0.6 } else { 3.0 });
    let s = n.get_scale();
    n.set_scale(s * size(l));
    n
}
/// З двадцятого рівня очі кота жевріють дедалі дужче.
fn eyes(n: &Gd<Node3D>, l: i32) {
    for mut m in art::meshes(n) {
        let q = m.get_mesh().unwrap();
        for i in 0..q.get_surface_count() {
            if q.surface_get_material(i).is_some_and(|x| x.get_name().to_string().contains("Yellow")) {
                m.set_surface_override_material(i, &mat(rgb(1.0, 0.62, 0.12), 0.2, 0.0, 0.6 + 0.16 * (l - 20) as f32));
            }
        }
    }
}
/// Перший нащадок потрібного виду.
pub fn find_kid<T: Inherits<Node> + GodotClass>(n: &Gd<Node>) -> Option<Gd<T>> {
    n.get_children().iter_shared().find_map(|c| c.clone().try_cast::<T>().ok().or_else(|| find_kid(&c)))
}
thread_local! {
    static USED: std::cell::Cell<i32> = const { std::cell::Cell::new(0) };
    static TODAY: RefCell<Map<i32>> = RefCell::new(Map::new());
}
/// Новий бій: лічильники ужитку починаються знову.
pub fn fresh() {
    TODAY.with(|t| t.borrow_mut().clear());
}
/// Кожне застосоване вміння вчить помічника, а саме вміння міцнішає. Повертає новий ранг, якщо виріс.
pub fn used(act: Id, cd: i32) -> Option<i32> {
    USED.set((USED.get() + 4 + 3 * cd).min(40));
    let n = TODAY.with(|t| {
        let mut t = t.borrow_mut();
        let n = t.entry(act).or_insert(0);
        *n += 1;
        *n
    });
    if n > LESSONS {
        return None;
    }
    let was = rank_of(&act).0;
    *gm().petups.entry(act).or_insert(0) += 1;
    let now = rank_of(&act).0;
    (now > was).then_some(now)
}
/// Досвід за перемогу: трохи за саму участь, решта за вміння, які кликали в бою.
pub fn reward() -> i32 {
    6 + USED.replace(0)
}
/// Перезарядка вміння з усіма прискореннями.
pub fn wait(act: &str, cd: i32) -> i32 {
    (cd - (rank_of(act).0 >= QUICK) as i32 - gift("swift") as i32 - (sort_of(act) == 't' && g().pet.is_some_and(|id| path(&g(), &id, "trick"))) as i32).max(1)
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
    rev: i32,
    node: Gd<Node3D>,
    face: f32,
    /// 0 стоїть, 1 йде, 2 біжить.
    run: i32,
    /// Скільки пройдено від останньої знахідки.
    way: f32,
    t: f32,
    /// Скільки героїня стоїть; 0 на землі, 1 на спині; звідки стрибнув.
    still: f32,
    perch: f32,
    from: Vector3,
    last: Vector3,
    hug: bool,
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
/// Де на спині героя торкаються груди кота, і звідки це місце в самого кота.
const BACK: Vector3 = Vector3::new(0.02, 1.3, -0.25);
const BELLY: Vector3 = Vector3::new(0.0, 0.115, 0.13);
/// Лежить уздовж спини: ніс угору, животом до плаща.
pub fn on_back(man: Transform3D, s: f32) -> (Quaternion, Vector3) {
    let b = man.basis.orthonormalized();
    let lean = Basis::from_cols(b.col_a(), -b.col_c(), Vector3::UP) * Basis::from_axis_angle(Vector3::RIGHT, 0.12);
    (lean.get_quaternion().normalized(), man * BACK - lean * (BELLY * s))
}
impl Pup {
    /// Герой стоїть: кіт вистрибує на спину, птаха сідає на плече, вовченя й грифеня тиснуться до ноги.
    /// Повертає true, поки звір не на своєму місці позаду.
    fn ride(&mut self, at: Vector3, mounted: bool, prey: bool, dt: f32) -> bool {
        let moved = at.distance_to(self.last) > 0.015;
        self.last = at;
        self.still = if moved || mounted { 0.0 } else { self.still + dt };
        let pos = self.node.get_position();
        // поки герой щойно спинився, звір ще встигає збігати по знахідку
        let want = self.still > if prey { 6.0 } else { 3.0 } && (self.perch > 0.0 || dist2(pos.x, pos.z, at.x, at.z) < 5.6);
        if !want && self.perch <= 0.0 {
            return false;
        }
        let u = unit(&unit_id(&self.id));
        let (cat, bird) = (self.id == "cat", self.id == "jay");
        if self.perch <= 0.0 {
            self.from = pos;
            art::play(&self.node, &u.walk, 0.1, 1.2);
            if cat {
                snd::pitched("cloth", 0.35, 1.5);
            }
        }
        let was = self.perch;
        self.perch = (self.perch + dt * if want { if cat || bird { 1.9 } else { 1.2 } } else { -3.0 }).clamp(0.0, 1.0);
        let k = self.perch * self.perch * (3.0 - 2.0 * self.perch);
        let full = u.looks[0].size();
        let ground = size(self.lv) * full;
        // на герої звір не більший, ніж той може втримати
        let s = lerp(ground, ground.min(if cat { 0.62 * full } else if bird { 0.5 } else { ground }), k);
        let man = p().vis.get_global_transform();
        let b = man.basis.orthonormalized();
        let ahead = b.col_c().x.atan2(b.col_c().z);
        let nudge = (self.t * 1.7).sin();
        let (turn, spot, hop) = if cat {
            let (q, p) = on_back(man, s);
            (q, p, 0.55)
        } else if bird {
            // лапками на лівому плечі, час від часу треться об щоку
            let r = Quaternion::from_axis_angle(Vector3::UP, ahead - 0.35) * Quaternion::from_axis_angle(Vector3::BACK, 0.1 + 0.07 * nudge);
            (r, man * v3(0.24, 1.5, -0.03), 0.4)
        } else {
            // боком до ноги, легенько тисне плечем
            let r = Quaternion::from_axis_angle(Vector3::UP, ahead + 0.25) * Quaternion::from_axis_angle(Vector3::BACK, 0.11 + 0.035 * nudge);
            let wide = if self.id == "pup" { 0.42 } else { 0.62 } * size(self.lv).max(0.55);
            let p = man * v3(0.2 + wide, 0.0, 0.06);
            (r, v3(p.x, crate::terrain::footing(p), p.z), 0.12)
        };
        if !want && was >= 1.0 {
            // зістрибує поруч
            let side = at + b * v3(1.3, 0.0, -0.5);
            self.from = v3(side.x, crate::terrain::footing(side) + if bird { def(&self.id).lift } else { 0.0 }, side.z);
            self.face = ahead;
            self.hug = false;
            art::play(&self.node, &u.walk, 0.1, 1.2);
        }
        if want && self.perch > 0.72 && !self.hug {
            self.hug = true;
            if cat {
                cuddle(&self.node);
            }
            art::play(&self.node, if cat { "Hug" } else { &u.idle }, 0.22, 1.0);
        }
        if self.perch >= 1.0 && (self.t % if cat { 7.5 } else { 16.0 }) < dt {
            match self.id.s() {
                "cat" => snd::play("purr", 0.55),
                "jay" => snd::pitched("v_sparrow", 0.3, 0.8),
                "pup" => snd::pitched("v_growl", 0.14, 1.9),
                _ => snd::pitched("v_stone", 0.12, 1.6),
            }
        }
        let turn = Quaternion::from_axis_angle(Vector3::UP, self.face).normalized().slerp(turn.normalized(), k).normalized();
        let arc = v3(0.0, (self.perch * PI).sin() * hop, 0.0);
        self.node.set_transform(Transform3D::new(Basis::from_quaternion(turn).scaled(Vector3::ONE * s), self.from.lerp(spot, k) + arc));
        if self.perch <= 0.0 {
            self.run = -1;
            self.still = 0.0;
            return false;
        }
        true
    }
}
/// Рух «тулиться»: лапи обіймають плечі, голова треться об шию, хвіст погойдується.
pub fn cuddle(n: &Gd<Node3D>) {
    let (Some(mut ap), Some(sk)) = (art::player_of(n), find_kid::<Skeleton3D>(&n.clone().upcast::<Node>())) else { return };
    if ap.has_animation("Hug") {
        return;
    }
    // шлях до кісток беремо з готового руху
    let idle = ap.get_animation("Idle").unwrap();
    let Some(path) = (0..idle.get_track_count()).map(|i| idle.track_get_path(i).to_string()).find(|q| q.contains(':')).map(|q| q.split(':').next().unwrap().to_owned()) else { return };
    const LONG: f32 = 4.0;
    let mut a = Animation::new_gd();
    a.set_length(LONG);
    a.set_loop_mode(animation::LoopMode::LINEAR);
    // поворот кістки, заданий в осях кота: x уліво, y від спини героя, z угору вздовж спини
    let pose = |t: f32, b: &str| -> Vector3 {
        let w = t / LONG * TAU;
        let s = if b.ends_with('L') { 1.0 } else { -1.0 };
        match &b[..2] {
            "ne" => v3(24.0 + 5.0 * w.sin(), 0.0, 9.0 * (w + 0.4).sin()),
            "he" => v3(34.0 + 7.0 * (w * 2.0).sin(), 14.0 * w.sin(), 20.0 * w.sin()),
            "ch" => v3(2.0 * (w * 2.0).sin(), 0.0, 0.0),
            "f1" => v3(-48.0 + 3.0 * (w * 2.0 + s).sin(), 0.0, s * 16.0),
            "f2" => v3(-12.0, 0.0, 0.0),
            "f3" => v3(34.0 + 9.0 * (w * 2.0 + s).sin().max(0.0), 0.0, 0.0),
            "h1" => v3(-30.0, 0.0, s * 24.0),
            "h2" => v3(26.0, 0.0, 0.0),
            "t1" | "t2" | "t3" | "t4" | "t5" => v3(-16.0, 13.0 * (w * 2.0 - b[1..2].parse::<f32>().unwrap_or(0.0) * 0.7).sin(), 0.0),
            _ => Vector3::ZERO,
        }
    };
    for i in 0..sk.get_bone_count() {
        let name = sk.get_bone_name(i).to_string();
        let up = sk.get_bone_parent(i);
        let base = if up < 0 { Quaternion::default() } else { sk.get_bone_global_rest(up).basis.get_quaternion() };
        let rest = sk.get_bone_rest(i);
        let full = format!("{path}:{name}");
        let r = a.add_track(animation::TrackType::ROTATION_3D);
        a.track_set_path(r, &full);
        let q = a.add_track(animation::TrackType::POSITION_3D);
        a.track_set_path(q, &full);
        a.position_track_insert_key(q, 0.0, rest.origin);
        for k in 0..=16 {
            let t = LONG * k as f32 / 16.0;
            let e = if name.len() < 2 { Vector3::ZERO } else { pose(t, &name) };
            let turn = Quaternion::from_axis_angle(Vector3::UP, rad(e.y)) * Quaternion::from_axis_angle(Vector3::BACK, rad(e.z)) * Quaternion::from_axis_angle(Vector3::RIGHT, rad(e.x));
            a.rotation_track_insert_key(r, t as f64, base.inverse() * turn * base * rest.basis.get_quaternion());
        }
    }
    if let Some(mut l) = ap.get_animation_library("") {
        l.add_animation("Hug", &a);
    } else {
        ap.add_animation_library("own", &AnimationLibrary::new_gd());
    }
}
pub fn follow(dt: f32) {
    let want = g().pet.map(|id| (id, level(&id)));
    if PUP.with(|c| c.borrow().as_ref().map(|q| (q.id, q.lv, q.rev))) != want.map(|q| (q.0, q.1, crate::kit::rev())) {
        drop_all();
        let Some((id, lv)) = want else { return };
        let mut node = figure(&id);
        w().root.clone().add_child(&node);
        let at = p().pos();
        node.set_position(at + v3(1.4, 0.0, -1.2));
        art::play(&node, &unit(&unit_id(&id)).idle, 0.0, 1.0);
        PUP.with(|c| *c.borrow_mut() = Some(Pup { id, lv, rev: crate::kit::rev(), node, face: 0.0, run: 0, way: 0.0, t: 0.0, still: 0.0, perch: 0.0, from: Vector3::ZERO, last: at, hug: false }));
    }
    let Some(mine) = want else { return };
    let (at, yaw, up) = {
        let p = p();
        (p.pos(), if p.mounted { p.horse.get_rotation().y } else { p.vis.get_rotation().y }, p.mounted)
    };
    // торби й прапорці поруч помічник підбирає сам
    let reach = 26.0 + 2.4 * mine.1 as f32;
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
        if q.ride(at, up, prey.is_some(), dt) {
            return None;
        }
        let to = at + Basis::from_axis_angle(Vector3::UP, yaw) * if up { v3(4.4, 0.0, -0.8) } else { v3(3.0, 0.0, -1.8) };
        // герой стоїть довго: досить ганяти, час до нього
        let prey = prey.filter(|_| q.still < 6.0);
        let to = prey.map_or(to, |t| t.1);
        let mut pos = q.node.get_position();
        if let Some((k, t)) = prey
            && dist2(pos.x, pos.z, t.x, t.z) < 1.1
        {
            got = Some(k);
        }
        let gap = v3(to.x - pos.x, 0.0, to.z - pos.z);
        let d = gap.length();
        // задалеко лишається тільки після стрибка героя між місцями
        let far = reach + 20.0;
        if d > far {
            pos = to;
        }
        let go = d > if q.run > 0 || prey.is_some() { 0.6 } else { 1.8 };
        let mut pace = 0;
        if go && d <= far {
            let v = (d * 2.4).clamp(1.6, if up { 24.0 } else if prey.is_some() { 14.0 } else { 11.0 });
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
        if pace > 0 && q.id == "cat" && crate::kit::worn("c_bell") && (q.t % 0.42) < dt {
            snd::pitched("clank", 0.09, 3.4);
        }
        if pace != q.run {
            q.run = pace;
            let u = unit(&unit_id(&q.id));
            // повільно йде, швидко біжить
            art::play(&q.node, match pace { 0 => &u.idle, 1 => "Walk", _ => &u.walk }, 0.2, 1.0);
        }
        (q.way > 90.0).then_some(q.id)
    });
    growl(&mine.0, at);
    if let Some(k) = got {
        crate::story::grab(k, Some(&def(&mine.0).name));
    }
    if let Some(id) = dig {
        find(id);
    }
}
thread_local!(static WARNED: RefCell<Vec<Id>> = const { RefCell::new(vec![]) });
/// Попереджає про ворогів, що стоять попереду: раз на кожне місце.
fn growl(id: &str, at: Vector3) {
    let near = {
        let w = w();
        w.sites.iter().find(|(k, s)| s.live && dist2(s.pos.x, s.pos.z, at.x, at.z) < s.r + 24.0 && !WARNED.with(|l| l.borrow().contains(k))).map(|q| *q.0)
    };
    let Some(k) = near else { return };
    WARNED.with(|l| l.borrow_mut().push(k));
    let (t, s, pitch) = match id {
        "cat" => ("Кеп вигинає спину й шипить: попереду засідка", "v_hiss", 1.5),
        "jay" => ("Жарка сердито тріщить: попереду вороги", "v_crow", 1.5),
        "pup" => ("Сірко гарчить: попереду чужі", "v_growl", 1.35),
        _ => ("Кремінчик скрегоче кігтями: попереду вороги", "v_stone", 1.2),
    };
    snd::pitched(s, 0.6, pitch);
    g::toast(t);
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
    let gold = ((12 + 8 * eff(l) + 4 * g().level) as f32 * k) as i32;
    // кожен носить своє: кіт мишей, птаха блискітки, вовченя коріння, грифеня камінці
    let twice = 1 + (crate::kit::worn("c_bag") && id == "cat" || crate::kit::worn("w_bags") && id == "pup") as i32;
    let roll = (g().time as i32 / 60 + g().day) % 5;
    let (gold, herbs, gems) = match roll {
        1 | 3 => (gold / 3 * twice, twice, 0),
        4 if l >= 8 => (gold / 2 * twice, 0, 1),
        _ => (gold * twice, 0, 0),
    };
    let what = match (id.s(), herbs, gems) {
        ("cat", 0, 0) => "Кеп виклав під ноги мишу. У миші були гроші, не питай",
        ("cat", _, 0) => "Кеп приніс рідкісну траву й жує її кінчик",
        ("cat", ..) => "Кеп викотив із-під куща рунний кристал",
        ("jay", 0, 0) => "Жарка притягла в дзьобі чийсь гаманець",
        ("jay", _, 0) => "Жарка скинула тобі на голову пучок трав",
        ("jay", ..) => "Жарка сховала блискуче, та ти вже бачиш: рунний кристал",
        ("pup", 0, 0) => "Сірко викопав торбинку й гордо сидить на ямі",
        ("pup", _, 0) => "Сірко приніс корінь завбільшки з себе",
        ("pup", ..) => "Сірко вирив рунний кристал і чхає",
        (_, 0, 0) => "Кремінчик виколупав монети з бруківки",
        (_, _, 0) => "Кремінчик зняв із себе мох. Знахарки таке люблять",
        _ => "Кремінчик розгриз камінь, а всередині рунний кристал",
    };
    {
        let mut s = gm();
        s.petdig = s.day as f32 + s.clock;
        s.gold += gold;
        s.herbs += herbs;
        s.gems += gems;
    }
    snd::play("coins", 0.7);
    let mut t = format!("{what}: {gold} золота");
    if herbs > 0 {
        t += &format!(", трави +{herbs}");
    }
    if gems > 0 {
        t += ", кристал +1";
    }
    g::toast(t);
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
