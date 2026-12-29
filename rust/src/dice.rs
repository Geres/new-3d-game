//! «Жар»: кості на золото. Відкладай те, що дає очки, кидай решту далі або вчасно зупинись.
use crate::db::db;
use crate::g::{self, changed, g, gm, toast};
use crate::rt::{self, Chan};
use crate::screens::{Win, say, talk};
use crate::ui::*;
use crate::util::*;
use crate::{deeds, snd};
use godot::classes::control::SizeFlags;
use godot::classes::*;
use godot::prelude::*;
use serde::Deserialize;

#[derive(Deserialize, Debug)]
pub struct Rival {
    pub name: String,
    pub look: String,
    pub hello: String,
    pub win: String,
    pub lose: String,
    /// Наскільки любить ризик, від 0 до 1.
    pub bold: f32,
}
/// До скількох очок грають.
const GOAL: i32 = 2000;
/// Скільки разів на день із гравця можна виграти.
const DAILY: i32 = 2;

/// Скільки дають саме ці кості, якщо кожна з них чогось варта.
pub fn score(l: &[i32]) -> Option<i32> {
    if l.is_empty() {
        return None;
    }
    let mut n = [0; 7];
    l.iter().for_each(|d| n[*d as usize] += 1);
    if l.len() == 6 {
        if n[1..].iter().all(|k| *k == 1) {
            return Some(1500);
        }
        if n[1..].iter().filter(|k| **k == 2).count() == 3 {
            return Some(750);
        }
    }
    let mut s = 0;
    for f in 1..=6 {
        s += match (f, n[f]) {
            (_, 0) => 0,
            (1, k @ 3..) => 1000 << (k - 3),
            (f, k @ 3..) => (f as i32 * 100) << (k - 3),
            (1, k) => k * 100,
            (5, k) => k * 50,
            _ => return None,
        };
    }
    Some(s)
}
/// Усі способи щось відкласти: маска костей і очки.
fn ways(l: &[i32]) -> Vec<(usize, i32)> {
    (1..1usize << l.len()).filter_map(|m| score(&l.iter().enumerate().filter(|q| m >> q.0 & 1 == 1).map(|q| *q.1).collect::<Vec<_>>()).map(|s| (m, s))).collect()
}
/// Шанс, що кидок `n` костей нічого не дасть, і скільки він приносить у середньому.
const BUST: [f32; 7] = [0.023, 0.667, 0.444, 0.278, 0.157, 0.077, 0.023];
const MEAN: [f32; 7] = [350.0, 25.0, 50.0, 90.0, 150.0, 220.0, 350.0];
/// Рішення суперника: що відкласти й чи кидати далі.
pub fn think(l: &[i32], turn: i32, own: i32, foe: i32, bold: f32) -> Option<(usize, i32, bool)> {
    let fear = 1.12 - 0.3 * bold - if foe >= GOAL - 350 { 0.18 } else { 0.0 };
    ways(l)
        .into_iter()
        .map(|(m, s)| {
            let left = l.len() - m.count_ones() as usize;
            let t = (turn + s) as f32;
            let go = (1.0 - BUST[left]) * (t + MEAN[left]);
            let more = own + turn + s < GOAL && go > t * fear;
            (if more { go / fear } else { t }, m, s, more)
        })
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .map(|q| (q.1, q.2, q.3))
}
fn roll(n: usize) -> Vec<i32> {
    (0..n).map(|_| (rnd() * 6.0) as i32 % 6 + 1).collect()
}

/// Шість граней, намальованих кодом: слонова кістка, темні очка, одиниця червона.
fn faces() -> Vec<Gd<ImageTexture>> {
    const S: i32 = 96;
    (1..=6)
        .map(|f| {
            let mut i = Image::create(S, S, false, image::Format::RGBA8).unwrap();
            let pips: &[(f32, f32)] = match f {
                1 => &[(0.5, 0.5)],
                2 => &[(0.28, 0.28), (0.72, 0.72)],
                3 => &[(0.26, 0.26), (0.5, 0.5), (0.74, 0.74)],
                4 => &[(0.28, 0.28), (0.72, 0.28), (0.28, 0.72), (0.72, 0.72)],
                5 => &[(0.26, 0.26), (0.74, 0.26), (0.5, 0.5), (0.26, 0.74), (0.74, 0.74)],
                _ => &[(0.28, 0.24), (0.72, 0.24), (0.28, 0.5), (0.72, 0.5), (0.28, 0.76), (0.72, 0.76)],
            };
            let pr = if f == 1 { 0.15 } else { 0.095 };
            let ink = if f == 1 || f == 5 { rgb(0.66, 0.1, 0.06) } else { rgb(0.13, 0.09, 0.07) };
            for y in 0..S {
                for x in 0..S {
                    let (u, v) = ((x as f32 + 0.5) / S as f32, (y as f32 + 0.5) / S as f32);
                    // відстань до закругленого квадрата
                    let q = v2(((u - 0.5).abs() - 0.29).max(0.0), ((v - 0.5).abs() - 0.29).max(0.0)).length();
                    let a = 1.0 - ss(0.175, 0.195, q);
                    if a <= 0.0 {
                        continue;
                    }
                    let shade = 1.0 - 0.32 * ss(0.1, 0.19, q) - 0.12 * (u + v - 1.0);
                    let mut c = rgb(0.93 * shade, 0.88 * shade, 0.76 * shade);
                    for (px, py) in pips {
                        let d = dist2(u, v, *px, *py);
                        c = c.lerp(ink, (1.0 - ss(pr - 0.018, pr + 0.006, d)) as f64);
                        // світла нижня кромка заглибини
                        let e = (1.0 - ss(0.0, 0.02, (d - pr).abs())) * ss(0.0, 0.08, v - py);
                        c = c.lerp(rgb(1.0, 0.98, 0.9), (e * 0.6) as f64);
                    }
                    i.set_pixel(x, y, c.with_alpha(a));
                }
            }
            ImageTexture::create_from_image(&i).unwrap()
        })
        .collect()
}

#[derive(Clone, Copy)]
enum Ev {
    Die(usize),
    Roll,
    Bank,
    Quit,
}
thread_local! {
    /// Лише для перевірки: канал відкритої партії та кості, які зараз можна брати.
    static AUTO: std::cell::RefCell<Option<Chan<Ev>>> = const { std::cell::RefCell::new(None) };
    static SEE: std::cell::RefCell<Option<(Vec<(usize, i32)>, i32)>> = const { std::cell::RefCell::new(None) };
}
/// Грає за гравця одним ходом: відкладає найвигідніше й вирішує, як суперник.
pub fn auto() {
    let Some((l, turn)) = SEE.with(|s| s.borrow_mut().take()) else { return };
    let v: Vec<i32> = l.iter().map(|q| q.1).collect();
    let Some((m, _, more)) = think(&v, turn, 0, 0, 0.5) else { return };
    AUTO.with(|a| {
        if let Some(c) = a.borrow().as_ref() {
            l.iter().enumerate().filter(|q| m >> q.0 & 1 == 1).for_each(|q| c.send(Ev::Die(q.1.0)));
            c.send(if more { Ev::Roll } else { Ev::Bank });
        }
    });
}
/// Стіл для знімка.
pub async fn table_only() {
    if let Some(r) = rival("home") {
        play(r).await;
    }
}
struct Table {
    ch: Chan<Ev>,
    pics: Vec<Gd<ImageTexture>>,
    dice: Vec<Gd<Button>>,
    note: Gd<Label>,
    sum: Gd<Label>,
    pts: [Gd<Label>; 2],
    bars: [Gd<ProgressBar>; 2],
    names: [Gd<Label>; 2],
    roll: Gd<Button>,
    bank: Gd<Button>,
    /// Значення костей і чи відкладено їх раніше цього ходу.
    val: Vec<i32>,
    kept: Vec<bool>,
    pick: Vec<bool>,
    total: [i32; 2],
}
impl Table {
    fn say(&mut self, t: &str, c: Color) {
        self.note.set_text(&g::call(t));
        self.note.add_theme_color_override("font_color", c);
    }
    fn free(&self) -> Vec<usize> {
        (0..6).filter(|i| !self.kept[*i]).collect()
    }
    fn chosen(&self) -> Vec<i32> {
        (0..6).filter(|i| self.pick[*i]).map(|i| self.val[i]).collect()
    }
    fn draw(&mut self, turn: i32, mine: bool) {
        for i in 0..6 {
            let b = &mut self.dice[i];
            b.set_button_icon(&self.pics[self.val[i] as usize - 1]);
            b.set_modulate(if self.kept[i] { rgba(0.5, 0.47, 0.45, 0.75) } else { Color::WHITE });
            picked(b, self.pick[i], 6.0);
            b.set_disabled(self.kept[i] || !mine);
        }
        let s = score(&self.chosen());
        let add = s.unwrap_or(0);
        self.sum.set_text(&format!("Цього ходу: {turn}{}", if add > 0 { format!(" + {add} = {}", turn + add) } else { String::new() }));
        self.roll.set_disabled(!mine || s.is_none());
        self.bank.set_disabled(!mine || s.is_none());
        let left = 6 - self.kept.iter().filter(|k| **k).count() - self.pick.iter().filter(|k| **k).count();
        self.roll.set_text(&format!("Кинути ще: {}", if left == 0 { 6 } else { left }));
        self.bank.set_text(&format!("Забрати {}", turn + add));
        for k in 0..2 {
            self.pts[k].set_text(&format!("{} / {GOAL}", self.total[k]));
            self.bars[k].set_value(self.total[k].min(GOAL) as f64);
            self.names[k].add_theme_color_override("font_color", if (k == 0) == mine { GOLD } else { DIM });
        }
    }
    /// Кості котяться: грані миготять, доки не ляжуть.
    async fn tumble(&mut self) {
        let l = self.free();
        let end = roll(l.len());
        for b in &mut self.dice {
            b.set_disabled(true);
        }
        self.roll.set_disabled(true);
        self.bank.set_disabled(true);
        for k in 0..9 {
            if !self.note.is_instance_valid() {
                return;
            }
            if k % 3 == 0 {
                snd::pitched("wood", 0.35, 1.3 + rnd() * 0.5);
                crate::inp::rumble(0.2, 0.0, 0.05);
            }
            for i in &l {
                let b = &mut self.dice[*i];
                b.set_button_icon(&self.pics[(rnd() * 6.0) as usize % 6]);
                let half = b.get_size() * 0.5;
                b.set_pivot_offset(half);
                b.set_rotation((rnd() - 0.5) * 0.5 * (1.0 - k as f32 / 9.0));
            }
            rt::sleep(0.05 + k as f64 * 0.008).await;
        }
        for (i, v) in l.iter().zip(end) {
            self.val[*i] = v;
            self.dice[*i].set_rotation(0.0);
        }
        snd::play("wood", 0.7);
    }
    /// Відкладає обране; коли відкладено всі шість, усі знову в грі.
    fn keep(&mut self) {
        for i in 0..6 {
            self.kept[i] |= std::mem::take(&mut self.pick[i]);
        }
        if self.kept.iter().all(|k| *k) {
            self.kept = vec![false; 6];
        }
    }
    fn fresh(&mut self) {
        self.kept = vec![false; 6];
        self.pick = vec![false; 6];
    }
}

/// Хто сидить за столом у цій землі.
pub fn rival(land: &str) -> Option<&'static Rival> {
    db().dice.get(land)
}
fn stake(land: &str) -> i32 {
    50 + 25 * crate::tale::ORDER.iter().position(|l| *l == land).unwrap_or(0) as i32
}
const RULES: &str = "Шість костей, хто перший набере дві тисячі. Після кожного кидка відклади хоч одну кістку, яка щось дає: одиниця 100, п'ятірка 50, три однакові це сотня за кожне очко (три одиниці тисяча), четверта й кожна наступна подвоює. Ряд від одиниці до шістки 1500, три пари 750. Решту кидай далі або забирай набране. Якщо кидок нічого не дав, усе набране за хід згоріло. Відкладеш усі шість, кидай усі знову.";
/// Розмова біля столу й сама гра.
pub async fn sit(land: &str) {
    let Some(r) = rival(land) else { return };
    let key = crate::db::Id::new(&format!("dice_{land}"));
    crate::teach::first("dice").await;
    let mut hello = r.hello.as_str();
    loop {
        // виграші дня: день у сотнях, решта скільки
        let day = g().day;
        let wins = g().nights.get(&key).filter(|v| **v / 100 == day).map_or(0, |v| v % 100);
        if wins >= DAILY {
            say(&r.name, "На сьогодні мій гаманець порожній. Приходь завтра.").await;
            return;
        }
        let (a, b) = (stake(land), stake(land) * 4);
        let k = talk(&r.name, hello, &[&format!("Ставлю {a} золота"), &format!("Ставлю {b} золота"), "Як у це грають?", "Відійти"]).await;
        let bet = match k {
            0 => a,
            1 => b,
            2 => {
                say(&r.name, RULES).await;
                continue;
            }
            _ => return,
        };
        if g().gold < bet {
            snd::play("error", 0.6);
            hello = "Спершу золото на стіл. Стільки в тебе нема.";
            continue;
        }
        gm().gold -= bet;
        changed();
        snd::play("coins", 0.8);
        let won = play(r).await;
        if won {
            {
                let mut s = gm();
                s.gold += bet * 2;
                s.nights.insert(key, day * 100 + wins + 1);
            }
            deeds::add("dice", 1);
            snd::play("coins", 1.0);
            toast(format!("Виграш: {bet} золота"));
            if !g::found(key.s()) {
                gm().found.push(key);
                gm().gems += 2;
                deeds::add("dicers", 1);
                toast(format!("{}: перша перемога, рунні кристали +2", r.name));
            }
        }
        changed();
        crate::player::save_soft();
        hello = if won { &r.win } else { &r.lose };
    }
}
async fn play(r: &Rival) -> bool {
    let mut w = Win::open(0.65);
    let mut v = w.center(860.0);
    let ch: Chan<Ev> = Chan::new();
    let mut t = title("Жар", 36, GOLD);
    center(&mut t);
    v.add_child(&t);
    let mut top = hb(30);
    v.add_child(&top);
    let mut side = |n: &str, c: Color| {
        let mut q = vb(3);
        expand(&q);
        top.add_child(&q);
        let l = strong(n, 21, c);
        q.add_child(&l);
        let p = label("", 18, TEXT);
        let b = bar(0.0, GOAL as f32, c, 380.0, 12.0);
        q.add_child(&b);
        q.add_child(&p);
        (l, p, b)
    };
    let (n0, p0, b0) = side(&g::hero_name(), rgb(0.5, 0.8, 0.4));
    let (n1, p1, b1) = side(&r.name, rgb(0.85, 0.4, 0.25));
    let mut row = hb(14);
    row.set_alignment(box_container::AlignmentMode::CENTER);
    v.add_child(&row);
    let mut dice = vec![];
    for i in 0..6 {
        let mut b = Button::new_alloc();
        min_size(&b, 112.0, 112.0);
        b.set_expand_icon(true);
        b.set_icon_alignment(godot::global::HorizontalAlignment::CENTER);
        for k in ["icon_disabled_color", "icon_normal_color"] {
            b.add_theme_color_override(k, Color::WHITE);
        }
        lively(&b);
        let c = ch.clone();
        on(&b, "pressed", move || c.send(Ev::Die(i)));
        row.add_child(&b);
        dice.push(b);
    }
    let mut sum = strong("", 24, TEXT);
    center(&mut sum);
    v.add_child(&sum);
    let mut note = wrap("", 820.0, 20, DIM);
    center(&mut note);
    min_size(&note, 820.0, 56.0);
    v.add_child(&note);
    let mut low = hb(12);
    v.add_child(&low);
    let mut act = |k: &'static str, t: &str, e: Ev| {
        if !k.is_empty() {
            low.add_child(&hint(k, "", 19).0);
        }
        let c = ch.clone();
        let mut b = button(t, 200.0, move || c.send(e));
        b.set_h_size_flags(SizeFlags::EXPAND_FILL);
        // «Здатися» не має своєї клавіші, тож до неї доходять стіком
        if !k.is_empty() {
            b.set_focus_mode(control::FocusMode::NONE);
        }
        low.add_child(&b);
        b
    };
    let roll_ = act("army", "Кинути", Ev::Roll);
    let bank = act("b_wait", "Забрати", Ev::Bank);
    act("", "Здатися", Ev::Quit);
    for (k, e) in [("army", Ev::Roll), ("b_wait", Ev::Bank)] {
        let c = ch.clone();
        w.key(k, move || c.send(e));
    }
    let mut t = Table { ch: ch.clone(), pics: faces(), dice, note, sum, pts: [p0, p1], bars: [b0, b1], names: [n0, n1], roll: roll_, bank, val: vec![1, 2, 3, 4, 5, 6], kept: vec![false; 6], pick: vec![false; 6], total: [0, 0] };
    AUTO.with(|a| *a.borrow_mut() = Some(ch.clone()));
    let r = run(&mut t, r).await;
    if let Some(won) = r {
        t.say(if won { "Перемога!" } else { "Цього разу не твоє." }, if won { GOLD } else { rgb(1.0, 0.55, 0.4) });
        snd::play(if won { "ok" } else { "fall" }, 0.9);
        rt::sleep(1.4).await;
    }
    w.close();
    r == Some(true)
}
/// Сама партія. `None` — гравець здався.
async fn run(t: &mut Table, r: &Rival) -> Option<bool> {
    t.draw(0, false);
    // хто починає, вирішує випадок
    let mut mine = rnd() < 0.5;
    if !mine {
        t.fresh();
        t.draw(0, false);
        t.say(&format!("Жереб каже: починає {}.", r.name), DIM);
        rt::sleep(1.2).await;
    }
    loop {
        // хід гравця
        t.fresh();
        let mut turn = 0;
        if mine {
            t.tumble().await;
        }
        'mine: while std::mem::replace(&mut mine, true) {
            t.draw(turn, true);
            let l: Vec<i32> = t.free().iter().map(|i| t.val[*i]).collect();
            if ways(&l).is_empty() {
                t.draw(turn, false);
                t.say(if turn > 0 { "Вигоріло! Усе набране за хід згоріло." } else { "Порожній кидок. Хід переходить." }, rgb(1.0, 0.5, 0.35));
                snd::play("fire", 0.8);
                crate::inp::rumble(0.4, 0.5, 0.25);
                rt::sleep(1.5).await;
                break;
            }
            t.say("Обери кості, що дають очки: одиниці, п'ятірки, три й більше однакових.", DIM);
            SEE.with(|s| *s.borrow_mut() = Some((t.free().iter().map(|i| (*i, t.val[*i])).collect(), turn)));
            if let Some(i) = t.free().first() {
                t.dice[*i].grab_focus();
            }
            loop {
                match t.ch.recv().await {
                    Ev::Die(i) => {
                        if !t.kept[i] {
                            t.pick[i] = !t.pick[i];
                            t.draw(turn, true);
                            if !t.chosen().is_empty() && score(&t.chosen()).is_none() {
                                t.say("Серед обраних є кістка, яка нічого не дає.", rgb(1.0, 0.7, 0.4));
                            } else {
                                t.say("Кидай решту далі або забирай набране.", DIM);
                            }
                        }
                    }
                    Ev::Quit => return None,
                    e => {
                        let Some(s) = score(&t.chosen()) else {
                            snd::play("error", 0.5);
                            continue;
                        };
                        turn += s;
                        t.keep();
                        if matches!(e, Ev::Bank) {
                            t.total[0] += turn;
                            t.draw(0, false);
                            snd::play("coins", 0.6);
                            break 'mine;
                        }
                        t.draw(turn, false);
                        t.tumble().await;
                        break;
                    }
                }
            }
        }
        if t.total[0] >= GOAL {
            return Some(true);
        }
        // хід суперника
        t.fresh();
        let mut turn = 0;
        t.draw(0, false);
        t.say(&format!("Кидає {}.", r.name), DIM);
        rt::sleep(0.5).await;
        loop {
            t.tumble().await;
            t.draw(turn, false);
            rt::sleep(0.5).await;
            let l = t.free();
            let v: Vec<i32> = l.iter().map(|i| t.val[*i]).collect();
            let Some((m, s, more)) = think(&v, turn, t.total[1], t.total[0], r.bold) else {
                t.say(&format!("{}: вигоріло, {turn} очок пропало.", r.name), rgb(0.6, 1.0, 0.55));
                snd::play("fire", 0.7);
                rt::sleep(1.4).await;
                break;
            };
            l.iter().enumerate().filter(|q| m >> q.0 & 1 == 1).for_each(|q| t.pick[*q.1] = true);
            t.draw(turn, false);
            rt::sleep(0.8).await;
            turn += s;
            t.keep();
            t.draw(turn, false);
            if !more {
                t.total[1] += turn;
                t.draw(0, false);
                t.say(&format!("{} забирає {turn}.", r.name), rgb(1.0, 0.75, 0.5));
                snd::play("coins", 0.5);
                rt::sleep(1.1).await;
                break;
            }
            t.say(&format!("{} ризикує далі: вже {turn}.", r.name), DIM);
            rt::sleep(0.4).await;
        }
        // натиснуте під час чужого ходу не рахуємо; здатися можна будь-коли
        while let Some(e) = t.ch.try_recv() {
            if matches!(e, Ev::Quit) {
                return None;
            }
        }
        if t.total[1] >= GOAL {
            return Some(false);
        }
    }
}
/// Шлях без вікна: суперник проти суперника. Лише для перевірки.
pub fn duel(a: f32, b: f32) -> usize {
    let mut p = [0, 0];
    loop {
        for k in 0..2 {
            let (mut turn, mut n) = (0, 6);
            while let Some((m, s, more)) = think(&roll(n), turn, p[k], p[1 - k], [a, b][k]) {
                turn += s;
                n -= m.count_ones() as usize;
                if n == 0 {
                    n = 6;
                }
                if !more {
                    p[k] += turn;
                    break;
                }
            }
            if p[k] >= GOAL {
                return k;
            }
        }
    }
}
/// Для довідки й карти.
pub fn beaten() -> usize {
    db().dice.keys().filter(|l| g::found(&format!("dice_{l}"))).count()
}
