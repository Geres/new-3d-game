//! Велика історія: шістнадцять земель, чотири повороти й фінал. Дані в data/tale.json.
//! Землі, що були раніше (home, city, snow, bog, sand), мають власні кроки в story.rs; кроки звідси йдуть після них.
use crate::db::{self, Id, Look, Map, db};
use crate::g::{self, found, g, gm, toast, won};
use crate::player::{p, save_soft};
use crate::screens::{self, talk};
use crate::terrain::on;
use crate::util::*;
use crate::world::{self, Act, Aim, Goal, Use, World, w, wm};
use crate::{art, keep, rt, snd};
use godot::classes::*;
use godot::prelude::*;
use serde::Deserialize;

/// Точка на землі. Назву точки (`spot`) замінює числами dev/tale.py; що лишилося назвою, те ще не розміщено.
#[derive(Deserialize, Debug, Clone)]
#[serde(untagged)]
pub enum Place {
    At([f32; 2]),
    Name(String),
    Spot { spot: String },
}
impl Place {
    fn at(&self) -> Option<[f32; 2]> {
        if let Place::At(q) = self { Some(*q) } else { None }
    }
    fn name(&self) -> &str {
        match self {
            Place::Name(s) => s,
            Place::Spot { spot } => spot,
            _ => "",
        }
    }
}
#[derive(Deserialize, Debug)]
pub struct Npc {
    pub id: Id,
    pub name: String,
    /// `тіло|зачіска|колір волосся|відтінок одягу` або `u:загін` чи `u:загін:номер вигляду`.
    pub look: String,
    #[serde(default)]
    pub x: f32,
    #[serde(default)]
    pub z: f32,
    #[serde(default)]
    pub yaw: f32,
    #[serde(default = "idle")]
    pub anim: String,
    /// На яких кроках стоїть тут: від першого до другого включно.
    #[serde(default)]
    pub on: Option<[i32; 2]>,
    /// Що каже, коли крок не про нього: від початку землі до її кінця.
    #[serde(default)]
    pub idle: Vec<String>,
    /// Ця людина вже стоїть на землі (староста, ліхтарник...): нової постаті не треба.
    #[serde(default)]
    pub same: String,
}
fn idle() -> String {
    "Idle_Talking".into()
}
#[derive(Deserialize, Debug, Clone, Copy, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Talk,
    Battle,
    Reach,
    Gather,
}
#[derive(Deserialize, Debug)]
pub struct Step {
    pub id: Id,
    pub goal: String,
    pub at: Place,
    pub kind: Kind,
    #[serde(default)]
    pub label: String,
    /// Репліки. У боях `before` звучить перед боєм, а `lines` після перемоги.
    #[serde(default)]
    pub before: Vec<(String, String)>,
    #[serde(default)]
    pub lines: Vec<(String, String)>,
    /// Місця для збирання.
    #[serde(default)]
    pub n: Vec<[f32; 2]>,
    /// Що видно, коли бере чергову знахідку.
    #[serde(default)]
    pub bits: Vec<String>,
    #[serde(default)]
    pub thing: String,
    #[serde(default)]
    pub gold: i32,
    #[serde(default)]
    pub xp: i32,
    #[serde(default)]
    pub gems: i32,
    #[serde(default)]
    pub stat: Map<i32>,
    #[serde(default)]
    pub unlock: Vec<Id>,
    #[serde(default)]
    pub gain: Option<Id>,
    /// Супутник приєднується, йде або вертається.
    #[serde(default)]
    pub join: Option<Id>,
    #[serde(default)]
    pub leave: Option<Id>,
}
/// Загони, які дає земля за рух власної історії (для земель із кроками в story.rs).
#[derive(Deserialize, Debug)]
pub struct Grant {
    pub units: Vec<Id>,
    /// Скільки треба пройти: число кроку story.rs, а від 100 номер кроку звідси.
    pub at: i32,
}
#[derive(Deserialize, Debug, Default)]
#[serde(default)]
pub struct LandTale {
    /// Назва частини для рамки завдань.
    pub name: String,
    /// Перші слова на новій землі.
    pub arrive: Vec<(String, String)>,
    pub npcs: Vec<Npc>,
    pub steps: Vec<Step>,
    pub grants: Vec<Grant>,
    /// Репліки супутників у дорозі: хто, після якого кроку, що каже.
    pub road: Vec<(Id, i32, String)>,
    pub end: Vec<(String, String)>,
    pub opens: Option<Id>,
}
#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Tale {
    pub side: Vec<db::Side>,
    pub notes: Map<Vec<(String, String)>>,
    pub finale: Map<LandTale>,
    pub last: LandTale,
    pub titles: Vec<String>,
    /// Сцени після головних боїв земель із кроками в story.rs: бій -> репліки.
    pub scenes: Map<Vec<(String, String)>>,
    /// Місця боїв, яких немає у файлі землі.
    pub sites: Map<Vec<db::SiteDef>>,
    #[serde(flatten)]
    pub lands: Map<LandTale>,
}

/// Землі за порядком історії.
pub const ORDER: [&str; 16] = ["home", "salt", "city", "pale", "snow", "deep", "drown", "bog", "silver", "under", "steppe", "dump", "sand", "ashsea", "cloud", "rift"];
/// Землі, що змінюються у фіналі.
pub const TURNED: [&str; 8] = ["home", "salt", "city", "pale", "snow", "deep", "drown", "bog"];
/// Стан кроків story.rs, після якого земля говорить звідси.
fn base(land: &str) -> Option<(i32, i32)> {
    let s = g();
    Some(match land {
        "home" => (s.stage, 4),
        "city" => (s.city, 6),
        "snow" => (s.snow, 6),
        "bog" => (s.bog, 6),
        "sand" => (s.sand, 6),
        _ => return None,
    })
}
pub fn base_done(land: &str) -> bool {
    base(land).is_none_or(|(a, b)| a >= b)
}
fn at_step(key: &str) -> i32 {
    g().tale.get(key).copied().unwrap_or(0)
}
fn over(land: &str) -> bool {
    base_done(land) && db().tale.lands.get(land).is_none_or(|t| at_step(land) >= t.steps.len() as i32)
}
/// Чи пройдено головну історію землі.
pub fn done(land: &str) -> bool {
    g().dawn > 0 || over(land)
}
/// Чи є такі землі у грі: доки файлів землі немає, історія переступає через неї.
fn there(land: &str) -> bool {
    db().lands.contains_key(land)
}
pub fn next(land: &str) -> Option<&'static str> {
    let i = ORDER.iter().position(|l| *l == land)?;
    ORDER[i + 1..].iter().copied().find(|l| there(l))
}
pub fn prev(land: &str) -> Option<&'static str> {
    let i = ORDER.iter().position(|l| *l == land)?;
    ORDER[..i].iter().rev().copied().find(|l| there(l))
}
/// Чи можна вже піти до цієї землі.
pub fn open(land: &str) -> bool {
    if land == "home" || g().dawn > 0 {
        return true;
    }
    if land == "crypt" {
        return open("city");
    }
    g().tale.contains_key(land) || base(land).is_some_and(|b| b.0 > 0) || prev(land).is_some_and(over)
}
/// Земля, де зараз триває головна історія.
pub fn front() -> Option<&'static str> {
    if g().dawn > 0 {
        return None;
    }
    ORDER.into_iter().filter(|l| there(l)).find(|l| !over(l))
}
/// Старі портали ведуть уздовж нової історії: куди справді веде портал `to` на землі `land`.
pub fn route(land: &str, to: &'static str) -> &'static str {
    if to == "crypt" || land == "crypt" || !ORDER.contains(&to) || !ORDER.contains(&land) {
        return to;
    }
    let i = |q: &str| ORDER.iter().position(|l| *l == q).unwrap();
    if i(to) > i(land) { next(land) } else { prev(land) }.unwrap_or(to)
}
/// Земля змінила вигляд: правда відкрита, а кінець ще не настав.
pub fn changed(land: &str) -> bool {
    g().dawn == 1 && TURNED.contains(&land)
}
/// Кінець позаду: землі живі, море має обрій, пси не гарчать.
#[allow(dead_code)]
pub fn healed() -> bool {
    g().dawn >= 2
}
fn fin(land: &str) -> String {
    format!("fin_{land}")
}
/// Скільки з восьми земель уже дали свої слова.
fn told() -> usize {
    TURNED.iter().filter(|l| there(l) && fin_done(l)).count()
}
fn fin_done(l: &str) -> bool {
    db().tale.finale.get(l).is_none_or(|t| at_step(&fin(l)) >= t.steps.len() as i32)
}
fn ready_last() -> bool {
    TURNED.iter().all(|l| !there(l) || fin_done(l))
}
/// Що зараз розповідає земля: ключ у збереженні та її глава.
pub fn chapter(land: &str) -> Option<(Id, &'static LandTale)> {
    let t = &db().tale;
    match g().dawn {
        0 => t.lands.get(land).filter(|_| base_done(land)).map(|q| (Id::new(land), q)),
        1 if land == "home" && ready_last() => Some(("last".into(), &t.last)),
        1 => t.finale.get(land).map(|q| (Id::new(&fin(land)), q)),
        _ => None,
    }
}
/// Крок, на якому зупинилася історія цієї землі.
pub fn now() -> Option<(Id, usize, &'static Step)> {
    let (k, t) = chapter(&g().land)?;
    let i = at_step(&k) as usize;
    t.steps.get(i).map(|s| (k, i, s))
}

// ---------- завдання, позначки ----------
fn title(l: &str) -> &'static str {
    db().lands.get(l).map_or("", |d| d.title.as_str())
}
/// Рядок завдання на екрані. `None`: говорять кроки story.rs.
pub fn quest() -> Option<(&'static str, String)> {
    let (land, dawn) = (g().land, g().dawn);
    let here = if land == "crypt" { Id::new("city") } else { land };
    if dawn >= 2 {
        return Some(("Після кінця", "Землі живі й відкриті. Мандруй, куди хочеш".into()));
    }
    if dawn == 1 {
        if let Some((_, _, s)) = now() {
            return Some(("Дев'яносто третій удар", count(s)));
        }
        if ready_last() {
            return Some(("Дев'яносто третій удар", "Усі слова зібрано. Повертайся на Сьому заставу, до Вільшанки".into()));
        }
        let l: Vec<&str> = TURNED.iter().copied().filter(|l| there(l) && !fin_done(l)).map(title).collect();
        return Some(("Дев'яносто третій удар", format!("Скажи правду тим, кому {{допомогла~допоміг}} ({} із 8). Лишилися: {}", told(), l.join(", "))));
    }
    let f = front()?;
    if f != here.s() {
        return Some((db().tale.lands.get(f).map_or("Дорога далі", |t| t.name.as_str()), format!("Дорога кличе далі: {}. Туди ведуть портал і камені мандрів", title(f))));
    }
    if !base_done(here.s()) {
        return None;
    }
    let (_, _, s) = now()?;
    Some((db().tale.lands[f].name.as_str(), count(s)))
}
fn count(s: &Step) -> String {
    if s.kind == Kind::Gather && s.n.len() > 1 { format!("{} ({}/{})", s.goal, (0..s.n.len()).filter(|k| found(&bit(s, *k))).count(), s.n.len()) } else { s.goal.clone() }
}
fn bit(s: &Step, k: usize) -> String {
    format!("t_{}_{}_{k}", chapter(&g().land).map_or("".into(), |c| c.0), s.id)
}
/// Куди веде головна історія на цій землі: стовпи світла, компас і карта.
pub fn goals(w: &World) -> Vec<Goal> {
    let mut l = vec![];
    let Some((_, _, s)) = now() else {
        // землю пройдено: кличе портал
        let land = g().land;
        if over(&land) && front().is_some() {
            let to = next(&land);
            l.extend(w.uses.iter().filter(|u| matches!(u.act, Act::Gate(t) if Some(t) == to)).map(|u| Goal { pos: u.pos, aim: Aim::Item, main: true, site: None }));
        }
        return l;
    };
    match s.kind {
        Kind::Talk => l.extend(w.tale.who(s.at.name()).map(|pos| Goal { pos, aim: Aim::Talk, main: true, site: None })),
        Kind::Battle => l.extend(w.sites.get(s.at.name()).map(|q| Goal { pos: q.pos, aim: Aim::Foe, main: true, site: Some(Id::new(s.at.name())) })),
        Kind::Reach => l.extend(s.at.at().map(|q| Goal { pos: v3(q[0], 0.0, q[1]), aim: Aim::Item, main: true, site: None })),
        Kind::Gather => l.extend(w.tale.bits.iter().map(|b| Goal { pos: b.2, aim: Aim::Item, main: true, site: None })),
    }
    l
}

// ---------- люди й речі на землі ----------
/// Постаті й речі історії, що зараз стоять на землі.
#[derive(Default)]
pub struct Cast {
    folk: Vec<(usize, Option<Gd<Node3D>>, Vector3)>,
    pub bits: Vec<(usize, Gd<Node3D>, Vector3)>,
    glows: Vec<Gd<MeshInstance3D>>,
    key: Option<(Id, usize)>,
    /// Місце, знайдене для кожного мешканця: щоразу те саме.
    spots: std::collections::HashMap<(Id, usize), (f32, f32)>,
    talk: f32,
}
impl Cast {
    /// Де стоїть мешканець.
    pub fn who(&self, id: &str) -> Option<Vector3> {
        let (_, t) = chapter(&g().land)?;
        self.folk.iter().find(|q| t.npcs[q.0].id == *id).map(|q| q.2)
    }
    /// Де зараз ноги того, хто говорить: за ключем або ім'ям.
    fn feet(&self, id: &str) -> Option<Vector3> {
        let (_, t) = chapter(&g().land)?;
        let q = self.folk.iter().find(|q| t.npcs.get(q.0).is_some_and(|n| n.id == *id || n.name == id))?;
        Some(q.1.as_ref().filter(|n| n.is_instance_valid()).map_or(q.2, |n| n.get_position()))
    }
}
pub fn dress(look: &str) -> (Option<Look>, Option<(Id, usize)>) {
    if let Some(u) = look.strip_prefix("u:") {
        let (id, k) = u.split_once(':').unwrap_or((u, "0"));
        if db().u.units.contains_key(id) {
            return (None, Some((id.into(), k.parse().unwrap_or(0))));
        }
        return dress("Male_Peasant|Hair_Beard|0.4,0.3,0.2|0.7,0.7,0.7");
    }
    let q: Vec<&str> = look.split('|').collect();
    let col = |t: &str| {
        let c: Vec<f32> = t.split(',').map(|x| x.parse().unwrap_or(0.5)).collect();
        rgb(c[0], c[1], c[2])
    };
    let mut l = if q[0] == "Male_Noble" { world::noble(q[1], col(q[2])) } else { world::folk(q[0], q[1], col(q[2])) };
    l.tint = q.get(3).map(|t| col(t));
    (Some(l), None)
}
impl World {
    /// Ставить людей історії за поточним кроком і прибирає тих, чий час минув.
    pub fn cast(&mut self) {
        let Some((key, t)) = chapter(&g().land) else {
            self.strike(|_| true);
            self.tale.key = None;
            self.givers(&[], None);
            return;
        };
        let step = at_step(&key) as usize;
        if self.tale.key == Some((key, step)) {
            return;
        }
        let foe = t.steps.get(step).filter(|s| s.kind == Kind::Battle).map(|s| Id::new(s.at.name()));
        for (id, q) in self.sites.iter_mut().filter(|q| staged(q.0)) {
            q.live = foe == Some(*id) && !won(id);
        }
        let same = self.tale.key.is_some_and(|q| q.0 == key);
        self.tale.key = Some((key, step));
        // ті, хто має ще й побічне завдання: історія підходить до них, а не ставить двійника
        let twin = |n: &Npc| db().side.iter().position(|d| d.who == n.name && d.land == g().land && d.folk() && d.mate.is_none());
        let turn = t.steps.get(step).filter(|s| s.kind == Kind::Talk).map(|s| Id::new(s.at.name()));
        let on_now = |n: &Npc| n.on.is_none_or(|q| (q[0]..=q[1]).contains(&(step as i32)));
        self.strike(|k| !same || !on_now(&t.npcs[k]) || twin(&t.npcs[k]).is_some());
        let mates: Vec<Id> = t.npcs.iter().filter(|n| on_now(n)).map(|n| n.id).collect();
        self.givers(&mates, t.npcs.iter().find(|n| Some(n.id) == turn).and_then(twin));
        for (k, n) in t.npcs.iter().enumerate() {
            if !on_now(n) || self.tale.folk.iter().any(|q| q.0 == k) || (n.x == 0.0 && n.z == 0.0) {
                continue;
            }
            if !n.same.is_empty() {
                if let Some(pos) = self.uses.iter().find(|u| stands(&u.act) == n.same).map(|u| u.pos) {
                    self.tale.folk.push((k, None, pos));
                }
                continue;
            }
            if let Some(i) = twin(n) {
                let d = &db().side[i];
                let at = on(d.x, d.z);
                self.tale.folk.push((k, None, at));
                // чужа черга: людина говорить про власну справу, а коли її залагоджено, просто балакає
                if turn == Some(n.id) || g::side_state(&d.id) == 2 {
                    self.uses.push(Use { act: Act::Tale(k), pos: at, r: 3.2, label: format!("Поговорити: {}", n.name) });
                }
                continue;
            }
            let (x, z) = match self.tale.spots.get(&(key, k)) {
                Some(q) => *q,
                None => {
                    let q = self.near(n.x, n.z);
                    self.tale.spots.insert((key, k), q);
                    q
                }
            };
            let node = self.person(&n.look, x, z, n.yaw, &n.anim);
            self.tale.folk.push((k, Some(node), on(x, z)));
            self.uses.push(Use { act: Act::Tale(k), pos: on(x, z), r: 3.2, label: format!("Поговорити: {}", n.name) });
        }
        // речі поточного кроку
        let Some(s) = t.steps.get(step).filter(|s| s.kind == Kind::Gather) else { return };
        for (k, q) in s.n.iter().enumerate() {
            if found(&format!("t_{key}_{}_{k}", s.id)) {
                continue;
            }
            let (x, z) = self.near(q[0], q[1]);
            let (parts, c) = world::trinket(&s.thing);
            let mut n = art::merged(&parts, Color::WHITE);
            n.set_position(on(x, z));
            self.add(&n);
            let l = self.glow(on(x, z) + v3(0.0, 0.6, 0.0), c, 1.5);
            self.tale.glows.push(l);
            self.tale.bits.push((k, n.upcast(), on(x, z)));
            self.uses.push(Use { act: Act::Pick(k), pos: on(x, z), r: 2.8, label: if s.label.is_empty() { "Оглянути".into() } else { s.label.clone() } });
        }
    }
    /// Розмови про побічні завдання: усі на місці, крім того, хто саме зараз потрібен історії,
    /// і супутників, яких історія на цьому кроці поставила деінде.
    fn givers(&mut self, mates: &[Id], busy: Option<usize>) {
        let land = g().land;
        for (i, d) in db().side.iter().enumerate().filter(|(_, d)| d.land == land && d.by.is_none() && d.hunt.is_none()) {
            let away = d.mate.is_some_and(|m| mates.contains(&m) && g::side_state(&d.id) != 2);
            self.folk_show(i, !away);
            let on = !away && busy != Some(i);
            let have = self.uses.iter().any(|u| matches!(u.act, Act::Side(k) if k == i));
            if on && !have {
                self.spot(Act::Side(i), d.x, d.z, 3.0, &format!("Поговорити: {}", d.who));
            } else if !on && have {
                self.uses.retain(|u| !matches!(u.act, Act::Side(k) if k == i));
            }
        }
    }
    /// Ставить людину за описом вигляду: звичайну або постать загону (`u:загін`).
    pub fn person(&mut self, look: &str, x: f32, z: f32, yaw: f32, anim: &str) -> Gd<Node3D> {
        match dress(look) {
            (Some(l), _) => self.npc(&l, x, z, yaw, anim),
            (_, q) => {
                let (u, i) = q.unwrap();
                let mut m = art::figure(&u, i);
                m.set_position(on(x, z));
                m.set_rotation_degrees(v3(0.0, yaw, 0.0));
                self.add(&m);
                art::play(&m, &db::unit(&u).idle, 0.0, 1.0);
                m
            }
        }
    }
    /// Прибирає людей, на яких вказано, і всі речі кроку.
    fn strike(&mut self, gone: impl Fn(usize) -> bool) {
        let old = std::mem::take(&mut self.tale.folk);
        for q in old {
            if gone(q.0) {
                let k = q.0;
                if let Some(n) = q.1 {
                    self.evict(&n);
                    kill(Some(n));
                }
                self.uses.retain(|u| !matches!(u.act, Act::Tale(i) if i == k));
            } else {
                self.tale.folk.push(q);
            }
        }
        for q in std::mem::take(&mut self.tale.bits) {
            kill(Some(q.1));
        }
        for q in std::mem::take(&mut self.tale.glows) {
            kill(Some(q));
        }
        self.uses.retain(|u| !matches!(u.act, Act::Pick(_)));
    }
    /// Підписує портали там, куди вони справді ведуть.
    pub fn signs(&mut self) {
        let land = g().land;
        for u in &mut self.uses {
            if let Act::Gate(to) = u.act {
                let r = route(&land, to);
                u.act = Act::Gate(r);
                if r != to {
                    u.label = format!("Увійти в портал: {}", title(r));
                }
            }
        }
    }
}

// ---------- сцени ----------
/// Камера розмови: показує того, хто говорить.
struct Cine {
    cam: Gd<Camera3D>,
    left: bool,
    /// Наїзд попереднього кадру: новий план його спиняє, інакше камера їде до старого місця.
    push: Option<Gd<Tween>>,
}
impl Cine {
    fn new() -> Option<Cine> {
        if headless() || crate::check::fast() > 1.0 {
            return None;
        }
        let mut cam = Camera3D::new_alloc();
        cam.set_fov(38.0);
        w().root.clone().add_child(&cam);
        Some(Cine { cam, left: false, push: None })
    }
    /// Відходить від цілі, доки не вперлася в стіну.
    fn free(from: Vector3, to: Vector3) -> Vector3 {
        let Some(mut q) = PhysicsRayQueryParameters3D::create(from, to) else { return to };
        let b = p().body.clone();
        q.set_exclude(&array![b.get_rid()]);
        let hit = b.get_world_3d().and_then(|w| w.get_direct_space_state()).map(|mut s| s.intersect_ray(&q)).and_then(|h| h.get("position"));
        let mut to = hit.map_or(to, |h| from.lerp(h.to::<Vector3>(), 0.85));
        to.y = to.y.max(crate::terrain::y(to.x, to.z) + 0.4);
        to
    }
    fn set(&mut self, pos: Vector3, look: Vector3) {
        if pos.distance_to(look) < 0.3 {
            return;
        }
        if let Some(mut m) = self.push.take() {
            m.kill();
        }
        self.cam.set_transform(xform(Basis::looking_at(look - pos), pos));
        self.cam.make_current();
        // повільний наїзд, щоб кадр дихав
        self.push = Some(slide(&self.cam, "position", pos.lerp(look, 0.07), 9.0));
    }
    /// `who`: обличчя того, хто говорить; `other`: той, до кого звертаються.
    fn face(&mut self, who: Vector3, other: Vector3) {
        let d = v3(other.x - who.x, 0.0, other.z - who.z);
        let d = if d.length() < 0.2 { v3(0.0, 0.0, 1.0) } else { d.normalized() };
        let side = v3(-d.z, 0.0, d.x) * if self.left { 0.95 } else { -0.95 };
        let at = Self::free(who, who + d * 2.6 + side + v3(0.0, 0.1, 0.0));
        self.set(at, who - v3(0.0, 0.12, 0.0) + side * 0.2);
    }
    fn wide(&mut self, a: Vector3, b: Vector3) {
        let m = a.lerp(b, 0.5);
        let d = v3(b.x - a.x, 0.0, b.z - a.z);
        let d = if d.length() < 0.2 { v3(1.0, 0.0, 0.0) } else { d.normalized() };
        self.left = !self.left;
        let side = v3(-d.z, 0.0, d.x) * if self.left { 5.2 } else { -5.2 };
        let at = Self::free(m, m + side + v3(0.0, 1.0, 0.0));
        self.set(at, m - v3(0.0, 0.3, 0.0));
    }
    fn far(&mut self, a: Vector3) {
        let f = Basis::from_axis_angle(Vector3::UP, p().yaw) * v3(0.35, 0.0, 1.0);
        let at = Self::free(a, a + f * 13.0 + v3(0.0, 6.5, 0.0));
        self.set(at, a + v3(0.0, 0.6, 0.0));
    }
    fn sky(&mut self, a: Vector3) {
        let f = Basis::from_axis_angle(Vector3::UP, p().yaw) * v3(0.0, 0.0, 1.0);
        let at = Self::free(a, a + f * 2.6 - v3(0.0, 0.9, 0.0));
        self.set(at, a - f * 6.0 + v3(0.0, 5.0, 0.0));
    }
}
impl Drop for Cine {
    fn drop(&mut self) {
        if self.cam.is_instance_valid() {
            self.cam.queue_free();
        }
        if crate::player::ready() && !crate::battle::on_field() {
            p().cam.clone().make_current();
        }
    }
}
/// Чи поруч супутник і чи не пішов він.
pub fn has_mate(id: &str) -> bool {
    let s = g();
    s.mates.iter().any(|m| *m == *id) && !s.away.iter().any(|m| *m == *id)
}
async fn pause(t: f64) {
    if crate::check::fast() <= 1.0 {
        rt::sleep(t).await;
    }
}
/// Грає розмову. Рядки, де ім'я починається із зірочки, керують сценою:
/// `*bell` удари дзвона, `*card` текст на темному, `*cam` план (far, wide, sky), `*music` музика (порожньо: тиша), `*wait` секунди, `*snd` звук.
pub async fn play(key: &str, lines: &'static [(String, String)]) {
    if lines.is_empty() {
        return;
    }
    let mut cine = Cine::new();
    let me = || p().pos() + v3(0.0, 1.62, 0.0);
    let mut last: Option<Vector3> = None;
    let mut held = false;
    for (i, (who, text)) in lines.iter().enumerate() {
        match who.as_str() {
            "*bell" => {
                for _ in 0..text.parse::<i32>().unwrap_or(1) {
                    snd::pitched("horn", 1.0, 0.5);
                    pause(1.6).await;
                }
                continue;
            }
            "*card" => {
                snd::speak(&format!("{key}.{i}"));
                screens::dark(text).await;
                continue;
            }
            "*cam" => {
                if let Some(c) = &mut cine {
                    held = true;
                    match text.as_str() {
                        "far" => c.far(me()),
                        "sky" => c.sky(me()),
                        "wide" => c.wide(me(), last.unwrap_or(me() + v3(2.0, 0.0, 0.0))),
                        _ => held = false,
                    }
                }
                continue;
            }
            "*music" => {
                snd::music(if text.is_empty() { "" } else { Id::new(text).s() });
                continue;
            }
            "*wait" => {
                pause(text.parse().unwrap_or(1.0)).await;
                continue;
            }
            "*snd" => {
                snd::play(Id::new(text).s(), 1.0);
                continue;
            }
            _ => {}
        }
        // супутник, якого немає поруч, мовчить
        let mate = db().c.mates.get(who.as_str());
        if mate.is_some() && !has_mate(who) && w().tale.feet(who).is_none() {
            continue;
        }
        let (name, feet) = match who.as_str() {
            "hero" => (g::hero_name(), None),
            _ => {
                let npc = chapter(&g().land).and_then(|c| c.1.npcs.iter().find(|n| n.id == *who.as_str()));
                let name = mate.map(|m| m.name.clone()).or(npc.map(|n| n.name.clone())).unwrap_or(who.clone());
                {
                    let n = w().tale.feet(&name);
                    let n = n.or_else(|| w().tale.feet(who)).or_else(|| keep::beside(who).map(|n| n.get_position()));
                    (name, n)
                }
            }
        };
        let at = feet.map(|n| n + v3(0.0, 1.55, 0.0)).filter(|q| q.distance_to(me()) < 30.0);
        if let Some(c) = &mut cine
            && !std::mem::take(&mut held)
        {
            match at {
                Some(q) => c.face(q, me()),
                None if who == "hero" => c.face(me(), last.unwrap_or_else(|| me() + Basis::from_axis_angle(Vector3::UP, p().vis.get_rotation().y) * v3(0.0, 0.0, 3.0))),
                None => c.wide(me(), last.unwrap_or(me() + v3(2.0, 0.0, 0.0))),
            }
        }
        last = at.or(last);
        snd::speak(&format!("{key}.{i}"));
        screens::say(&name, text).await;
    }
    snd::hush();
    if lines.iter().any(|l| l.0 == "*music") {
        snd::music(&w().def.music);
    }
}
/// Кого зі старих мешканців землі історія впізнає.
fn stands(a: &Act) -> &'static str {
    match a {
        Act::Elder => "elder",
        Act::Pylyp => "pylyp",
        Act::Horytsvita => "hory",
        Act::Odarka => "odarka",
        Act::Solomia => "solomia",
        _ => "-",
    }
}
/// Чи говорить зараз історія з цим старим мешканцем: номер його в главі.
pub fn stand_in(a: &Act) -> Option<usize> {
    let k = stands(a);
    let (_, i, s) = now()?;
    let (_, t) = chapter(&g().land)?;
    let _ = i;
    t.npcs.iter().position(|n| n.same == k && s.kind == Kind::Talk && s.at.name() == n.id.s())
}
/// Говорить із мешканцем історії.
pub async fn meet(k: usize) {
    let Some((key, t)) = chapter(&g().land) else { return };
    let Some(n) = t.npcs.get(k) else { return };
    if let Some((_, _, s)) = now()
        && s.kind == Kind::Talk
        && s.at.name() == n.id.s()
    {
        play(&format!("{key}.{}", s.id), &s.lines).await;
        step_done().await;
        return;
    }
    // та сама людина може мати й власну справу
    let own = db().side.iter().position(|d| d.who == n.name && d.land == g().land && d.folk() && d.mate.is_none() && g::side_state(&d.id) < 2 && g::side_open(d));
    if let Some(i) = own {
        crate::story::side(i).await;
        return;
    }
    if n.idle.is_empty() {
        talk(&n.name, "Іди, {капітанко~капітане}. Я тут, коли що.", &["Бувай"]).await;
        return;
    }
    // з ходом історії люди говорять про інше
    let i = at_step(&key) as usize * n.idle.len() / t.steps.len().max(1);
    let i = i.min(n.idle.len() - 1);
    snd::speak(&format!("{key}.{}.idle{i}", n.id));
    talk(&n.name, &n.idle[i], &["Бувай"]).await;
    snd::hush();
}
/// Бере чергову річ кроку.
pub async fn pick(k: usize) {
    let Some((key, _, s)) = now().filter(|q| q.2.kind == Kind::Gather) else { return };
    snd::play("cloth", 0.8);
    let key_bit = Id::new(&bit(s, k));
    gm().found.push(key_bit);
    {
        let mut w = wm();
        if let Some(i) = w.tale.bits.iter().position(|b| b.0 == k) {
            let b = w.tale.bits.remove(i);
            kill(Some(b.1));
            if i < w.tale.glows.len() {
                let l = w.tale.glows.remove(i);
                kill(Some(l));
            }
        }
        w.uses.retain(|u| !matches!(u.act, Act::Pick(i) if i == k));
    }
    g::changed();
    if let Some(t) = s.bits.get(k) {
        snd::speak(&format!("{key}.{}.bit{k}", s.id));
        screens::say(&g::hero_name(), t).await;
        snd::hush();
    }
    if (0..s.n.len()).all(|i| found(&bit(s, i))) {
        play(&format!("{key}.{}", s.id), &s.lines).await;
        step_done().await;
    } else {
        save_soft();
    }
}
/// Чи дійшла героїня до місця кроку.
pub fn arrived(pos: Vector3) -> bool {
    now().is_some_and(|(_, _, s)| s.kind == Kind::Reach && s.at.at().is_some_and(|q| dist2(q[0], q[1], pos.x, pos.z) < 7.0))
}
pub async fn reach() {
    let Some((key, _, s)) = now().filter(|q| q.2.kind == Kind::Reach) else { return };
    play(&format!("{key}.{}", s.id), &s.lines).await;
    step_done().await;
}
/// Чи рано ще для цього бою: ватажок чекає, доки історія до нього дійде.
pub fn early(id: &str) -> bool {
    let Some((key, t)) = chapter(&g().land) else {
        // до кроків звідси черга ще не дійшла
        return db().tale.lands.get(&g().land).is_some_and(|t| t.steps.iter().any(|s| s.kind == Kind::Battle && s.at.name() == id));
    };
    if g().dawn == 0 && !id.ends_with("_boss") {
        return false;
    }
    t.steps.iter().position(|s| s.kind == Kind::Battle && s.at.name() == id).is_some_and(|i| i as i32 > at_step(&key))
}
/// Бої фіналу стоять на землі лише тоді, коли до них дійшла історія.
pub fn staged(id: &str) -> bool {
    id == "last" || id.starts_with("fin_")
}
/// Слова перед боєм історії.
pub async fn before(id: &str) {
    if let Some((key, _, s)) = now()
        && s.kind == Kind::Battle
        && s.at.name() == id
        && !won(id)
        && !found(&format!("b_{id}"))
    {
        gm().found.push(Id::new(&format!("b_{id}")));
        play(&format!("{key}.{}.pre", s.id), &s.before).await;
    }
}
/// Після перемоги: чи не цього чекала історія.
pub async fn fought(id: &str) {
    if let Some(l) = db().tale.scenes.get(id)
        && !found(&format!("sc_{id}"))
    {
        gm().found.push(Id::new(&format!("sc_{id}")));
        play(&format!("scene.{id}"), l).await;
    }
    if let Some((key, _, s)) = now()
        && s.kind == Kind::Battle
        && s.at.name() == id
    {
        play(&format!("{key}.{}", s.id), &s.lines).await;
        step_done().await;
    }
}
/// Крок виконано: нагорода, нові загони, наступний крок.
async fn step_done() {
    loop {
        let Some((key, i, s)) = now() else { return };
        gm().tale.insert(key, i as i32 + 1);
        let mut got = vec![];
        if s.gold > 0 {
            gm().gold += s.gold;
            got.push(format!("{} золота", s.gold));
        }
        if s.gems > 0 {
            gm().gems += s.gems;
            got.push(format!("рунні кристали: {}", s.gems));
        }
        for (k, v) in &s.stat {
            *gm().extra.entry(*k).or_insert(0) += v;
        }
        if !s.stat.is_empty() {
            got.push(db::stat_text(&s.stat));
        }
        if let Some(q) = s.gain.filter(|q| db().i.items.contains_key(q)) {
            g::gain(q);
            got.push(format!("{} ({})", db::item(&q).name, db::item_text(&q)));
        }
        if let Some(m) = s.leave {
            let mut st = gm();
            if !st.away.contains(&m) {
                st.away.push(m);
            }
            if st.mate == Some(m) {
                st.mate = None;
            }
        }
        if let Some(m) = s.join {
            join(m);
        }
        g::sync();
        wm().cast();
        g::changed();
        if !got.is_empty() {
            snd::play("ok", 1.0);
            if s.gain.is_some() {
                screens::say("Нагорода", &format!("{}. Досвід +{}.", got.join("; "), s.xp)).await;
            } else {
                toast(got.join("; "));
            }
        }
        g::add_xp(s.xp);
        crate::game::spend().await;
        news().await;
        save_soft();
        let Some((key, _, s)) = now() else {
            land_end(key).await;
            return;
        };
        snd::play("page", 0.8);
        toast(s.goal.clone());
        // бій, який уже виграно дорогою, рахується
        if s.kind == Kind::Battle && won(s.at.name()) {
            play(&format!("{key}.{}", s.id), &s.lines).await;
            continue;
        }
        return;
    }
}
/// Супутник стає поруч: уперше або знову.
fn join(m: Id) {
    gm().away.retain(|q| *q != m);
    if let Some(d) = db().c.mates.get(&m) {
        // хто приєднався за історією, тому вже не треба окремого завдання
        if g::side_state(&d.quests[0]) != 2 {
            gm().side.insert(d.quests[0], 2);
            let i = db().side.iter().position(|q| q.id == d.quests[0]);
            if let Some(i) = i {
                wm().leave(i);
            }
            wm().side_state();
        }
        keep::welcome(m);
    }
}
async fn land_end(key: Id) {
    let t = &db().tale;
    if key == "last" {
        curtain().await;
        return;
    }
    if let Some(l) = key.strip_prefix("fin_") {
        play(&format!("{key}.end"), &t.finale[l].end).await;
        gm().gems += 5;
        if ready_last() {
            screens::say("Вісім слів", "Усі сказали своє. На Сьомій заставі над згарищем стоїть світло, і воно чекає на тебе.").await;
        } else {
            toast(format!("Слів зібрано: {} із 8", told()));
        }
        g::changed();
        save_soft();
        roads("Куди тепер?").await;
        return;
    }
    let Some(l) = t.lands.get(&key) else { return };
    play(&format!("{key}.fin"), &l.end).await;
    if key == "rift" {
        // правда відкрита: світ показує справжнє обличчя
        gm().dawn = 1;
        gm().away.clear();
        g::sync();
        g::changed();
        save_soft();
        roads("Дев'яносто третій удар. Куди спершу?").await;
        return;
    }
    let Some(to) = next(&key) else {
        screens::finale().await;
        return;
    };
    snd::play("magic", 0.8);
    for n in w().root.get_children().iter_shared() {
        if let Some(s) = n.get_node_or_null("Swirl") {
            s.cast::<Node3D>().set_visible(true);
        }
    }
    g::changed();
    save_soft();
    if talk("Дорога далі", &format!("Відкрито нову землю: {}. Повернутися сюди можна будь-коли: порталом або від каменя мандрів.", title(to)), &["Рушати зараз", "Ще побуду тут"]).await == 0 {
        crate::game::go_land(to).await;
    }
}
/// Кінець: титри й живий світ.
async fn curtain() {
    let t = &db().tale;
    snd::music("victory");
    play("last.end", &t.last.end).await;
    {
        let mut s = gm();
        s.dawn = 2;
        s.fin = 1;
        s.away.clear();
    }
    g::sync();
    g::changed();
    save_soft();
    for (i, q) in t.titles.iter().enumerate() {
        snd::speak(&format!("titles.{i}"));
        screens::dark(q).await;
    }
    snd::hush();
    screens::finale().await;
    news().await;
    save_soft();
    crate::game::go_land("home").await;
    toast("Історію завершено. Усі землі живі й відкриті");
}

// ---------- дороги між землями ----------
/// Вибір землі від каменя мандрів.
pub async fn roads(head: &str) {
    let here = g().land;
    let l: Vec<&'static str> = ORDER.into_iter().filter(|l| there(l) && open(l) && here != **l).collect();
    if l.is_empty() {
        toast("Камінь поки що знає лише цю землю");
        return;
    }
    const N: usize = 7;
    let mut from = 0;
    loop {
        let part = &l[from..(from + N).min(l.len())];
        let mark = |q: &str| {
            let d = g().dawn;
            if d == 1 && TURNED.contains(&q) && !fin_done(q) || d == 1 && q == "home" && ready_last() || d == 0 && front() == Some(q) { format!("{} (сюди веде історія)", title(q)) } else { title(q).to_string() }
        };
        let mut o: Vec<String> = part.iter().map(|q| mark(q)).collect();
        if l.len() > N {
            o.push("Інші землі".into());
        }
        o.push("Лишитися тут".into());
        let r: Vec<&str> = o.iter().map(|s| s.as_str()).collect();
        let k = talk("Камінь мандрів", head, &r).await;
        if let Some(to) = part.get(k) {
            crate::game::go_land(to).await;
            return;
        }
        if l.len() > N && k == part.len() {
            from = if from + N < l.len() { from + N } else { 0 };
            continue;
        }
        return;
    }
}
/// Перша хвилина на землі.
pub async fn hello() {
    let land = g().land;
    let Some((key, t)) = chapter(&land) else { return };
    if g().tale.contains_key(&key) || base(&land).is_some() && !key.starts_with("fin_") && key != "last" {
        return;
    }
    gm().tale.insert(key, 0);
    wm().cast();
    g::changed();
    play(&format!("{key}.arrive"), &t.arrive).await;
    news().await;
}
/// Супутник поруч інколи щось каже в дорозі.
pub fn chatter(dt: f32) {
    {
        let Ok(mut w) = world::try_wm() else { return };
        w.tale.talk += dt;
        if w.tale.talk < 75.0 {
            return;
        }
        w.tale.talk = 0.0;
    }
    let Some((key, t)) = chapter(&g().land) else { return };
    let step = at_step(&key);
    let Some(m) = g().mate else { return };
    let q = t.road.iter().enumerate().find(|(i, r)| r.0 == m && r.1 <= step && !found(&format!("say_{key}_{i}")));
    if let Some((i, r)) = q {
        gm().found.push(Id::new(&format!("say_{key}_{i}")));
        snd::speak(&format!("{key}.way.{i}"));
        toast(format!("{}: «{}»", db().c.mates[&m].name, r.2));
    }
}

// ---------- нові загони ----------
/// Коли відкривається загін: земля, чи вже відкрито, що для нього зробити.
struct Key {
    unit: Id,
    land: &'static str,
    open: bool,
    how: String,
}
fn keys() -> Vec<Key> {
    let mut l = vec![];
    for land in ORDER {
        let Some(t) = db().tale.lands.get(land) else { continue };
        let ahead = g().dawn > 0;
        for q in &t.grants {
            let (open, how) = if q.at >= 100 {
                let i = q.at - 100;
                (over_step(land, i), t.steps.get(i as usize).map_or(String::new(), |s| s.goal.clone()))
            } else {
                let b = base(land);
                (b.is_none_or(|b| b.0 >= q.at), base_goal(land, q.at))
            };
            l.extend(q.units.iter().map(|u| Key { unit: *u, land, open: open || ahead, how: how.clone() }));
        }
        for (i, s) in t.steps.iter().enumerate() {
            l.extend(s.unlock.iter().map(|u| Key { unit: *u, land, open: ahead || over_step(land, i as i32), how: s.goal.clone() }));
        }
    }
    for s in &db().tale.last.steps {
        l.extend(s.unlock.iter().map(|u| Key { unit: *u, land: "home", open: g().dawn > 1, how: "Дійди до кінця історії".into() }));
    }
    l.retain(|k| db().u.units.contains_key(&k.unit));
    // за кого заплачено будівлею на заставі, той на історію не чекає
    let built = g::keep_hire();
    l.iter_mut().filter(|k| built.contains(&k.unit)).for_each(|k| k.open = true);
    l
}
fn over_step(land: &str, i: i32) -> bool {
    base_done(land) && at_step(land) > i
}
/// Що робити на кроках story.rs, щоб дійти до вказаного.
fn base_goal(land: &str, at: i32) -> String {
    match (land, at) {
        ("home", ..=2) => "Поговори зі старостою Маркіяном і Богданом Кременем",
        ("home", 3) => "Прожени попільників із хутора, мосту й застави",
        ("home", _) => "Повернися до старости Маркіяна після бою за заставу",
        ("city", ..=3) => "Звільни браму й Сходи ткачів",
        ("city", 4) => "Знайди Ліхтар сходу в підземеллі",
        ("city", _) => "Здолай Пані Сутінь",
        ("snow", ..=3) => "Звільни перевал Хуг і замерзле озеро",
        ("snow", 4) => "Розтопи браму Білого Ікла променями",
        ("snow", _) => "Візьми замок Білий Іклан",
        ("bog", ..=3) => "Звільни Стару гать і Павучий ліс",
        ("bog", 4) => "Збери мелодію дзвонів",
        ("bog", _) => "Дійди до Серця Драговини",
        ("sand", ..=3) => "Звільни Соляний шлях і Скляне поле",
        ("sand", 4) => "Згаси вартові вогні",
        _ => "Візьми Першу заставу",
    }
    .into()
}
/// Чи відкрито загін для найму. Про кого історія мовчить, той доступний завжди.
pub fn hired(id: &str) -> bool {
    let l = keys();
    let mut mine = l.iter().filter(|k| k.unit == *id).peekable();
    mine.peek().is_none() || mine.any(|k| k.open)
}
/// Наступний закритий загін і що для нього зробити.
pub fn next_unit() -> Option<(Id, String)> {
    let l = keys();
    let k = l.iter().find(|k| !k.open && !l.iter().any(|q| q.open && q.unit == k.unit))?;
    Some((k.unit, format!("{}: {}", title(k.land), low(&k.how))))
}
fn low(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_lowercase().collect::<String>() + c.as_str())
}
/// Кого наймають у таборі цієї землі: її власні загони й люди, відкриті раніше.
pub fn market(land: &str) -> &'static [Id] {
    let l = keys();
    let i = ORDER.iter().position(|q| *q == land).unwrap_or(0);
    let mut out: Vec<Id> = l.iter().filter(|k| k.open && (k.land == land || !k.unit.contains('_') && ORDER.iter().position(|q| *q == k.land).unwrap_or(0) <= i)).map(|k| k.unit).collect();
    // нових воїнів спершу показують тих, що з цієї землі
    out.sort_by_key(|u| !l.iter().any(|k| k.unit == *u && k.land == land));
    out.dedup();
    let mut seen = vec![];
    out.retain(|u| !seen.contains(u) && {
        seen.push(*u);
        true
    });
    Vec::leak(out)
}
/// Список найму землі разом із тими, кого вже відкрила історія.
pub fn with(l: &[Id]) -> &'static [Id] {
    let mut v = l.to_vec();
    v.extend(market(&g().land).iter().filter(|u| !l.contains(u)));
    Vec::leak(v)
}
/// Показує вікно для кожного щойно відкритого загону.
pub async fn news() {
    let l = keys();
    let known = g().known.clone();
    let fresh: Vec<Id> = l.iter().filter(|k| k.open && !known.contains(&k.unit)).map(|k| k.unit).collect();
    if fresh.is_empty() {
        return;
    }
    let first = known.is_empty();
    for u in fresh {
        if g().known.contains(&u) {
            continue;
        }
        gm().known.push(u);
        if first {
            continue;
        }
        let n = db::most(&u) * if db::unit(&u).tier > 4 { 1 } else { 2 };
        let have = g().stock.get(&u).copied().unwrap_or(0);
        gm().stock.insert(u, have.max(n));
        snd::play("horn", 0.7);
        screens::new_unit(u).await;
    }
}

/// Усі місця історії на землі: люди, цілі, знахідки, побічні завдання. Для перевірки.
pub fn places(land: &str) -> Vec<(String, f32, f32)> {
    let mut l = vec![];
    let t = &db().tale;
    for q in t.lands.get(land).into_iter().chain(t.finale.get(land)) {
        l.extend(q.npcs.iter().map(|n| (format!("npc:{}", n.id), n.x, n.z)));
        for s in &q.steps {
            l.extend(s.at.at().map(|p| (format!("step:{}", s.id), p[0], p[1])));
            l.extend(s.n.iter().enumerate().map(|(k, p)| (format!("step:{}:{k}", s.id), p[0], p[1])));
        }
    }
    for d in db().side.iter().filter(|d| d.land == *land) {
        l.push((format!("side:{}", d.id), d.x, d.z));
        l.extend(d.spots.iter().enumerate().map(|(k, s)| (format!("side:{}:{k}", d.id), s.x, s.z)));
    }
    l
}
/// Номер людини, до якої веде крок.
pub fn npc_of(s: &Step) -> Option<usize> {
    chapter(&g().land)?.1.npcs.iter().position(|n| n.id == *s.at.name())
}
pub fn foe_of(s: &Step) -> Id {
    Id::new(s.at.name())
}
/// Перевірка даних: люди, бої, порядок земель, місця. Повертає всі знайдені помилки.
pub fn faults() -> Vec<String> {
    let mut e = vec![];
    let t = &db().tale;
    let mut all: Vec<(String, &str, &LandTale)> = t.lands.iter().map(|(k, q)| (k.to_string(), k.s(), q)).collect();
    all.extend(t.finale.iter().map(|(k, q)| (format!("fin_{k}"), k.s(), q)));
    all.push(("last".into(), "home", &t.last));
    for l in ORDER {
        if !t.lands.contains_key(l) {
            e.push(format!("{l}: немає землі в tale.json"));
        }
    }
    for l in TURNED {
        if !t.finale.contains_key(l) {
            e.push(format!("{l}: немає фінальних кроків"));
        }
    }
    for (key, land, q) in &all {
        if t.lands.contains_key(key.as_str()) {
            let i = ORDER.iter().position(|l| l == land);
            match i {
                None => e.push(format!("{key}: землі немає в порядку історії")),
                Some(i) if i + 1 < ORDER.len() && q.opens.is_none_or(|o| o != ORDER[i + 1]) => e.push(format!("{key}: відкриває {:?}, а має {}", q.opens, ORDER[i + 1])),
                _ => {}
            }
        }
        if q.steps.is_empty() {
            e.push(format!("{key}: жодного кроку"));
        }
        let ready = there(land);
        for (i, s) in q.steps.iter().enumerate() {
            let at = format!("{key}.{}", s.id);
            match s.kind {
                Kind::Talk => match q.npcs.iter().find(|n| n.id == *s.at.name()) {
                    None => e.push(format!("{at}: немає людини {:?}", s.at)),
                    Some(n) if n.on.is_some_and(|o| !(o[0]..=o[1]).contains(&(i as i32))) => e.push(format!("{at}: {} тут не стоїть на цьому кроці", n.name)),
                    _ => {}
                },
                Kind::Battle => {
                    let id = s.at.name();
                    if !db().battles.contains_key(id) {
                        e.push(format!("{at}: немає бою {id}"));
                    } else if ready && !db().lands[*land].sites.iter().any(|q| q.id == *id) && *land != "city" {
                        e.push(format!("{at}: бою {id} немає на землі"));
                    }
                }
                Kind::Reach if s.at.at().is_none() && ready => e.push(format!("{at}: місце {:?} без координат", s.at)),
                Kind::Gather if s.n.is_empty() && ready => e.push(format!("{at}: нічого збирати")),
                _ => {}
            }
            if s.goal.is_empty() || s.kind != Kind::Battle && s.lines.is_empty() && s.bits.is_empty() {
                e.push(format!("{at}: порожня мета або репліки"));
            }
            for u in &s.unlock {
                if !db().u.units.contains_key(u) {
                    e.push(format!("{at}: немає загону {u}"));
                }
            }
            if let Some(i) = s.gain.filter(|i| !db().i.items.contains_key(i)) {
                e.push(format!("{at}: немає речі {i}"));
            }
        }
        for n in &q.npcs {
            if ready && n.x == 0.0 && n.z == 0.0 {
                e.push(format!("{key}: {} без місця", n.name));
            }
        }
    }
    e
}
