//! Особливі сили рас: риси народів, пастки на гексах і вміння вісімдесяти загонів.
use super::*;

/// На скільки гексів крилаті гінці переносять союзника.
pub const CARRY: i32 = 4;

/// Як загін долає поле.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum How {
    Walk,
    /// Над усім.
    Fly,
    /// Крізь хащі й каміння, та не крізь загони.
    Woods,
    /// Поміж загонами.
    Weave,
}



#[derive(Default, Clone)]
pub struct Plus {
    /// «Гаряча кров», %.
    pub blood: i32,
    /// Скільки раундів загін вріс, у сітці, спить, у коконі, засліплений.
    pub root: i32,
    pub net: i32,
    pub asleep: i32,
    pub cocoon: i32,
    pub blind: i32,
    /// З ким двобій і скільки раундів.
    pub duel: Option<(usize, i32)>,
    /// Через скільки ходів прийде розплата за угоду.
    pub debt: i32,
    /// Годинник смерті: скільки ходів лишилося.
    pub clock: i32,
    /// Щит світла на один удар.
    pub aegis: bool,
    /// Перезаряджання рушниці.
    pub load: i32,
    /// Скільки раундів прожити прикликаному; 0 — до кінця бою.
    pub life: i32,
    /// Те, що буває раз за бій.
    pub once: bool,
    pub oath: bool,
    /// Скільки воїнів загін убив.
    pub slain: i32,
    /// Обрана жертва.
    pub prey: Option<usize>,
    pub deal: bool,
    /// Чи вже стріляли цього бою.
    pub fired: bool,
    /// Гекс, з якого почався хід.
    pub from: i32,
    /// Друга подоба: сова.
    pub form: bool,
}
impl Plus {
    /// Загін не може відповісти ні ударом, ні навздогін.
    pub fn out(&self) -> bool {
        self.asleep > 0 || self.cocoon > 0
    }
    /// Рядки стану для рамки бою.
    pub fn tell(&self) -> Vec<String> {
        let mut l = vec![];
        let mut add = |on: bool, t: String| {
            if on {
                l.push(t);
            }
        };
        add(self.blood > 0, format!("гаряча кров +{}%", self.blood));
        add(self.deal, "угода +30%".into());
        add(self.aegis, "щит світла".into());
        add(self.root > 0, "вросли в землю".into());
        add(self.net > 0, "у сітці".into());
        add(self.asleep > 0, "сплять".into());
        add(self.cocoon > 0, "у коконі".into());
        add(self.blind > 0, "засліплені".into());
        add(self.duel.is_some(), "двобій".into());
        add(self.clock > 0, format!("годинник: {}", self.clock));
        add(self.debt > 0, "борг за угодою".into());
        add(self.load > 0, "перезаряджають".into());
        l
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Snare {
    Web,
    Fire,
    Mine,
}
pub struct Trap {
    pub cell: i32,
    /// Чиє це: своїм павутина й міна не шкодять.
    side: i32,
    kind: Snare,
    left: i32,
    power: i32,
    node: Gd<Node3D>,
}

const LIGHT: Color = Color::from_rgb(1.0, 0.88, 0.5);
const VENOM: Color = Color::from_rgb(0.7, 0.35, 1.0);
const LEAF: Color = Color::from_rgb(0.6, 1.0, 0.6);
const EMBER: Color = Color::from_rgb(1.0, 0.5, 0.15);
const BONE: Color = Color::from_rgb(0.65, 0.85, 1.0);

/// Вигляд пастки на гексі.
fn snare_node(kind: Snare, seed: u64) -> Gd<Node3D> {
    let mut n = node3();
    let mut r = seeded(seed);
    match kind {
        Snare::Web => {
            let mut m = mat(rgba(0.88, 0.88, 0.95, 0.75), 0.6, 0.0, 0.25);
            see_through(&mut m);
            let a: Vec<f32> = (0..9).map(|i| i as f32 / 9.0 * TAU + r.randf_range(-0.12, 0.12)).collect();
            let at = |i: usize, k: f32| v3(a[i % 9].cos() * 1.15 * k, 0.05 + 0.1 * k * k, a[i % 9].sin() * 1.15 * k);
            for i in 0..9 {
                n.add_child(&art::rod(at(i, 0.0), at(i, 1.0), 0.012, &m));
                for k in [0.3, 0.55, 0.8] {
                    n.add_child(&art::rod(at(i, k), at(i + 1, k), 0.009, &m));
                }
            }
            art::fuse(&n, "");
        }
        Snare::Fire => {
            for i in 0..7 {
                let (x, z) = if i == 0 { (0.0, 0.0) } else { let a = i as f32 / 6.0 * TAU; (a.cos() * r.randf_range(0.4, 0.85), a.sin() * r.randf_range(0.4, 0.85)) };
                for (s, h, c) in [(0.2, 0.85, rgb(1.0, 0.32, 0.05)), (0.12, 0.6, rgb(1.0, 0.7, 0.2))] {
                    let mut m = shader("flame");
                    m.set_shader_parameter("col", &c.to_variant());
                    let mut b = SphereMesh::new_gd();
                    b.set_radius(s);
                    b.set_height(h);
                    b.set_radial_segments(12);
                    b.set_rings(8);
                    b.set_material(&m);
                    let mut o = mi_at(&b, v3(x, h * 0.42, z));
                    no_shadow(&mut o);
                    n.add_child(&o);
                }
            }
            n.add_child(&lamp(rgb(1.0, 0.5, 0.15), 0.9, 3.2, v3(0.0, 0.8, 0.0)));
        }
        Snare::Mine => {
            let (iron, brass) = (mat(rgb(0.24, 0.22, 0.2), 0.5, 0.6, 0.0), mat(rgb(0.75, 0.5, 0.2), 0.35, 0.7, 0.0));
            n.add_child(&mi_at(&ball(0.34, &iron), v3(0.0, 0.2, 0.0)));
            for i in 0..7 {
                let a = i as f32 / 7.0 * TAU;
                n.add_child(&art::rod(v3(a.cos() * 0.3, 0.26, a.sin() * 0.3), v3(a.cos() * 0.5, 0.34, a.sin() * 0.5), 0.035, &brass));
            }
            n.add_child(&mi_at(&ball(0.08, &mat(rgb(1.0, 0.25, 0.1), 0.4, 0.0, 2.5)), v3(0.0, 0.56, 0.0)));
        }
    }
    n
}

impl Battle {
    fn has(&self, s: usize, t: &str) -> bool {
        self.stacks[s].u.is(t)
    }
    /// Чи діє в загону риса його народу.
    pub fn kin_of(&self, s: usize) -> &'static str {
        let q = &self.stacks[s];
        q.u.race.filter(|r| self.kin[q.side as usize].contains(r)).map_or("", |r| r.s())
    }
    /// Риси народів рахуються раз, перед боєм: треба три загони однієї раси.
    pub fn unite(&mut self) {
        for side in 0..2 {
            let l: Vec<Id> = self.stacks.iter().filter(|s| s.side == side).filter_map(|s| s.u.race).collect();
            let mut out: Vec<Id> = vec![];
            for r in &l {
                if !out.contains(r) && l.iter().filter(|q| *q == r).count() >= db::KIN {
                    out.push(*r);
                }
            }
            self.kin[side as usize] = out;
        }
    }
    pub fn how(&self, s: usize) -> How {
        let q = &self.stacks[s];
        if q.plus.net > 0 {
            How::Walk
        } else if q.u.is("fly") || q.u.is("jump") {
            How::Fly
        } else if q.u.is("weave") {
            How::Weave
        } else if self.kin_of(s) == "el" {
            How::Woods
        } else {
            How::Walk
        }
    }
    /// Кого не бачить чужа сторона: мисливці за тінню, доки не вистрілять і доки ніхто не став упритул.
    pub fn veiled(&self, s: usize) -> bool {
        let q = &self.stacks[s];
        q.u.is("veil") && !q.begun && !self.threatened(s) && self.alive(q.side).len() > 1
    }
    /// Чи можна `a` бити `d`: невидимі, двобої, троль на ланцюгу.
    pub fn may(&self, a: usize, d: usize) -> bool {
        if self.veiled(d) {
            return false;
        }
        let (x, q) = (&self.stacks[a], &self.stacks[d]);
        if let Some((t, _)) = x.plus.duel
            && self.stacks[t].n > 0
        {
            return t == d;
        }
        // троль бачить лише найближчого
        !x.u.is("mad") || self.alive(1 - x.side).iter().all(|o| self.veiled(*o) || dist(self.stacks[*o].cell, x.cell) >= dist(q.cell, x.cell))
    }
    /// Кого вибирає розум суперника.
    pub(super) fn prey(&self, c: usize) -> Vec<usize> {
        let l = self.alive(1 - self.stacks[c].side);
        let k: Vec<usize> = l.iter().copied().filter(|q| self.may(c, *q)).collect();
        // сонних і сповитих без потреби не чіпають
        let up: Vec<usize> = k.iter().copied().filter(|q| !self.stacks[*q].plus.out()).collect();
        if !up.is_empty() { up } else if !k.is_empty() { k } else { l }
    }
    /// Чи годиться ціль для вміння раси.
    pub(super) fn fits(&self, a: &Abil, s: usize, t: usize) -> bool {
        let q = &self.stacks[t];
        if q.side != self.stacks[s].side && !self.may(s, t) {
            return false;
        }
        match a.id.s() {
            "cocoon" | "maze" | "sleep" | "duel" => !q.u.boss && !q.plus.out() && !q.frozen,
            "clock" => q.plus.clock == 0,
            "lift" => q.n < q.n0 && t != self.hs,
            "contract" | "rune" | "carry" => t != s && t != self.hs,
            "aegis" => !q.plus.aegis && t != s,
            _ => true,
        }
    }
    /// Отрута не бере камінь, залізо й тих, хто вже був мертвий.
    pub(super) fn immune(&self, s: usize) -> bool {
        self.has(s, "solid") || self.kin_of(s) == "un"
    }
    /// Множник шкоди від рис народів та особливих сил.
    pub(super) fn gift(&self, ai: usize, di: usize, ranged: bool) -> f32 {
        let (a, d) = (&self.stacks[ai], &self.stacks[di]);
        let mut m = 1.0;
        let mut k = |on: bool, x: f32| {
            if on {
                m *= x;
            }
        };
        let (ka, kd) = (self.kin_of(ai), self.kin_of(di));
        k(ka == "el" && ranged && !a.plus.fired, 1.2);
        k(ka == "dk" && self.beside(d.cell, a.side, ai), 1.25);
        k(a.plus.blood > 0, 1.0 + a.plus.blood as f32 / 100.0);
        k(a.plus.deal, 1.3);
        k(kd == "gn" && d.ran == 0, 0.8);
        k(a.u.is("run") && !ranged, 1.0 + 0.08 * self.run_up(ai) as f32);
        k(a.u.is("ambush") && !a.begun, 2.0);
        k(a.u.is("wrath"), 1.0 + 0.6 * (1.0 - a.total() as f32 / a.full().max(1) as f32));
        k(a.u.is("verdict"), 1.0 + 0.1 * d.plus.slain.min(6) as f32);
        k(a.u.is("smiter") && d.u.race.is_some_and(|r| r == "un" || r == "dm"), 1.5);
        k(a.u.is("light") && kd == "un", 2.0);
        k(a.u.race.is_some_and(|r| r == "gn") && self.alive(a.side).into_iter().any(|q| self.has(q, "crown")), 1.15);
        k(a.plus.prey == Some(di), 1.5);
        k(a.plus.blind > 0 && ranged, 0.4);
        k(d.plus.duel.is_some_and(|q| q.0 != ai), 0.5);
        k(d.plus.cocoon > 0, 0.5);
        k(d.u.is("eatspell") && a.u.magic && ranged, 0.5);
        k(self.near(d.cell).filter_map(|i| self.at(i)).any(|q| q != di && self.stacks[q].side == d.side && self.has(q, "haven")), 0.8);
        m
    }
    /// Те, що стається перед шкодою; `None` — удар не дійшов.
    pub(super) fn bear(&mut self, d: usize, x: i32) -> Option<i32> {
        if std::mem::take(&mut self.stacks[d].plus.aegis) {
            self.pop(d, "Щит світла!", LIGHT);
            let p = self.stacks[d].pos();
            self.show_fx(|f| f.shell(p + v3(0.0, 1.0, 0.0), 1.5, LIGHT, 0.5));
            return None;
        }
        if self.stacks[d].plus.asleep > 0 {
            self.stacks[d].plus.asleep = 0;
            self.pop(d, "Прокинулись", rgb(0.9, 0.85, 1.0));
        }
        if self.kin_of(d) == "or" {
            let b = &mut self.stacks[d].plus.blood;
            *b = (*b + 5).min(30);
        }
        let (total, hp) = (self.stacks[d].total(), self.stacks[d].u.hp);
        if x < total || total <= 0 {
            return Some(x);
        }
        // «Слово хана»: доки він живий, останній воїн орків раз тримається на ногах
        let side = self.stacks[d].side;
        if self.stacks[d].u.race.is_some_and(|r| r == "or") && !self.stacks[d].plus.oath && !self.stacks[d].guest && self.alive(side).into_iter().any(|q| q != d && self.has(q, "oath")) && total > 1 {
            self.stacks[d].plus.oath = true;
            self.pop(d, "Хан дивиться: стоять!", rgb(1.0, 0.6, 0.3));
            return Some(total - 1);
        }
        if self.has(d, "rebuild") && !self.stacks[d].plus.once {
            let s = &mut self.stacks[d];
            s.plus.once = true;
            (s.n, s.top, s.flash) = (1, hp, 1.0);
            let p = s.pos();
            self.pop(d, "Зібралися докупи", BONE);
            self.show_fx(|f| f.helix(p, 1.0, 2.0, 1.5, 2, BONE, 0.7));
            return None;
        }
        Some(x)
    }
    /// Після удару: сили нападника й цілі.
    pub(super) fn touch(&mut self, a: usize, d: usize, n: i32, far: bool) {
        let first = !self.stacks[a].begun;
        let (u, up) = (self.stacks[a].u, self.stacks[d].n > 0);
        let kills = self.lately;
        self.stacks[a].plus.slain += kills;
        if far {
            self.stacks[a].plus.fired = true;
        }
        if self.kin_of(a) == "or" {
            let b = &mut self.stacks[a].plus.blood;
            *b = (*b + 5).min(30);
        }
        if !far && up && self.stacks[a].ran > 0 && u.is("topple") && !self.stacks[d].u.boss {
            let e = &mut self.stacks[d];
            (e.retal, e.extra, e.slow) = (false, 0, true);
            self.pop(d, "Збито з ніг", rgb(1.0, 0.85, 0.5));
        }
        if up && first && u.is("dread") {
            if self.stacks[d].u.boss { self.stacks[d].slow = true } else { self.stacks[d].frozen = true }
            self.pop(d, "Могильний холод", BONE);
        }
        if up && u.is("ignite") {
            self.scorch(d, n / 4, 2);
            let c = self.stacks[d].cell;
            if !matches!(self.land, Land::Snow) {
                self.lay(c, self.stacks[a].side, Snare::Fire, 2, (n / 4).max(1));
            }
        }
        if up && u.is("filch") {
            self.filch(a, d);
        }
        if up && u.is("wild") {
            match (rnd() * 3.0) as i32 {
                0 => {
                    self.scorch(d, n / 3, 2);
                    self.pop(d, "Вогняний горщик", EMBER);
                }
                1 => {
                    self.stacks[d].weak = self.stacks[d].weak.max(35);
                    self.pop(d, "Жаба на шоломі: шкода -35%", LEAF);
                }
                _ => {
                    self.stacks[d].slow = true;
                    self.pop(d, "Каменюка: приголомшено", rgb(0.85, 0.8, 0.7));
                }
            }
        }
        if self.stacks[a].n > 0 {
            let hurt = self.stacks[a].total() < self.stacks[a].full();
            if u.is("vamp") && hurt {
                self.restore(a, (n / 2).max(1));
            }
            if u.is("devour") && kills > 0 && hurt {
                let h = self.stacks[a].full() / 5;
                self.restore(a, h.max(1));
            }
            if u.is("alms") {
                let side = self.stacks[a].side;
                let weak = self.alive(side).into_iter().filter(|q| self.stacks[*q].total() < self.stacks[*q].full()).min_by_key(|q| self.stacks[*q].total() * 1000 / self.stacks[*q].full().max(1));
                if let Some(q) = weak {
                    self.soothe(q, (n / 2).max(1));
                }
            }
            if self.has(d, "cinder") && !far {
                self.scorch(a, n / 3, 2);
                self.pop(a, "Горять", EMBER);
            }
            if self.has(d, "mirror") {
                self.pop(d, "Біль вертається", rgb(1.0, 0.35, 0.5));
                self.hurt(a, (n / 2).max(1));
            }
        }
    }
    /// Опік: та сама рана щораунду, що й отрута.
    fn scorch(&mut self, d: usize, p: i32, t: i32) {
        if self.immune(d) || self.stacks[d].n <= 0 {
            return;
        }
        let e = &mut self.stacks[d];
        e.poison = (e.poison.0.max(p.max(1)), e.poison.1.max(t));
    }
    /// Забирає одне підсилення.
    fn filch(&mut self, a: usize, d: usize) {
        let e = &mut self.stacks[d];
        let got = if e.fury.0 > 0 {
            Some((std::mem::take(&mut e.fury), 0))
        } else if e.wind.0 > 0 {
            Some((std::mem::take(&mut e.wind), 1))
        } else if e.stone > 0 {
            Some(((std::mem::take(&mut e.stone), std::mem::take(&mut e.stone_t)), 2))
        } else if e.rage > 0 {
            Some(((std::mem::take(&mut e.rage), 1), 3))
        } else if std::mem::take(&mut e.plus.aegis) {
            Some(((1, 1), 4))
        } else {
            None
        };
        let Some((v, k)) = got else { return };
        let s = &mut self.stacks[a];
        match k {
            0 => s.fury = (s.fury.0.max(v.0), s.fury.1.max(v.1)),
            1 => s.wind = (s.wind.0.max(v.0), s.wind.1.max(v.1)),
            2 => (s.stone, s.stone_t) = (s.stone.max(v.0), s.stone_t.max(v.1).max(1)),
            3 => s.fury = (s.fury.0.max(v.0), 2),
            _ => s.plus.aegis = true,
        }
        self.pop(a, "Поцупили!", rgb(0.85, 1.0, 0.45));
    }
    /// Полеглий загін: здобич гоблінів.
    pub(super) fn mourn(&mut self, d: usize) {
        if self.stacks[d].n > 0 {
            return;
        }
        let side = 1 - self.stacks[d].side;
        let l: Vec<usize> = self.alive(side).into_iter().filter(|q| self.kin_of(*q) == "gb").collect();
        if self.stacks[d].guest || l.is_empty() {
            return;
        }
        let who = l[(rnd() * l.len() as f32) as usize % l.len()];
        if side == 0 && !self.def.drill {
            let k = 8 + 6 * self.stacks[d].u.tier.max(1).pow(2);
            gm().gold += k;
            self.pop(who, &format!("Наше! +{k} золота"), rgb(1.0, 0.85, 0.35));
        }
        match (rnd() * 3.0) as i32 {
            0 => {
                if let Some(q) = self.alive(side).into_iter().filter(|q| self.stacks[*q].total() < self.stacks[*q].full()).min_by_key(|q| self.stacks[*q].total() * 1000 / self.stacks[*q].full().max(1)) {
                    let h = self.stacks[q].full() / 6;
                    self.restore(q, h.max(1));
                }
            }
            1 => {
                let foes = self.alive(1 - side);
                let spot = (0..self.cells.len() as i32).filter(|c| self.vacant(*c) && self.traps.iter().all(|t| t.cell != *c)).min_by_key(|c| (foes.iter().map(|q| dist(self.stacks[*q].cell, *c)).min().unwrap_or(99) - 2).abs());
                if let Some(c) = spot {
                    let p = self.alive(side).into_iter().map(|q| { let s = &self.stacks[q]; s.n * (s.u.dmg[0] + s.u.dmg[1]) / 2 }).max().unwrap_or(4);
                    self.lay(c, side, Snare::Mine, 99, (p / 2).max(2));
                }
            }
            _ => {
                let foes = self.alive(1 - side);
                if !foes.is_empty() {
                    let q = foes[(rnd() * foes.len() as f32) as usize % foes.len()];
                    let s = &self.stacks[who];
                    let (p, k) = (s.pos(), (s.n * (s.u.dmg[0] + s.u.dmg[1]) / 5).max(1));
                    if self.fast <= 5.0 {
                        let z = self.stacks[q].pos() + v3(0.0, 1.0, 0.0);
                        self.missile(p + v3(0.0, 1.4, 0.0), z, 0.4, Shot::Pebble(true));
                    }
                    self.hurt(q, k);
                }
            }
        }
    }
    /// Кладе пастку на гекс; новіша замінює старішу.
    fn lay(&mut self, cell: i32, side: i32, kind: Snare, left: i32, power: i32) {
        if let Some(i) = self.traps.iter().position(|t| t.cell == cell) {
            kill(Some(self.traps.remove(i).node));
        }
        let mut node = snare_node(kind, cell as u64 * 13 + 5);
        self.root.add_child(&node);
        node.set_position(self.c(cell).pos);
        self.traps.push(Trap { cell, side, kind, left, power, node });
    }
    /// Загін ступив на гекс. `true` — далі не йде.
    pub(super) fn tread(&mut self, s: usize, c: i32) -> bool {
        let side = self.stacks[s].side;
        if self.has(s, "web") && self.stacks[s].cell != c {
            // павукові вершники лишають павутину там, де були
            let was = self.stacks[s].cell;
            self.lay(was, side, Snare::Web, 3, 0);
        }
        if self.stacks[s].u.is("wellrun") {
            self.bless(s, c);
        }
        if self.has(s, "web") {
            self.stacks[s].cell = c;
        }
        if self.how(s) == How::Fly {
            return false;
        }
        let Some(i) = self.traps.iter().position(|t| t.cell == c && (t.side != side || t.kind == Snare::Fire)) else { return false };
        let (kind, power) = (self.traps[i].kind, self.traps[i].power);
        match kind {
            Snare::Web => {
                if self.stacks[s].u.race.is_some_and(|r| r == "dk") {
                    return false;
                }
                kill(Some(self.traps.remove(i).node));
                self.pop(s, "Павутина!", rgb(0.9, 0.9, 1.0));
                self.stacks[s].slow = true;
            }
            Snare::Fire => {
                if self.stacks[s].u.race.is_some_and(|r| r == "dm") {
                    return false;
                }
                self.hurt(s, power);
                if self.stacks[s].n > 0 {
                    return false;
                }
            }
            Snare::Mine => {
                kill(Some(self.traps.remove(i).node));
                let p = self.c(c).pos;
                self.show_fx(|f| {
                    f.splash(p, EMBER, true);
                    f.rocks(p, 1.0, 8, 0.12, 2.0, rgb(0.4, 0.35, 0.3), false);
                });
                snd::play("fire", 0.9);
                self.hurt(s, power);
            }
        }
        self.stacks[s].cell = c;
        self.idle(s);
        true
    }
    /// Єдинороги лікують тих, повз кого пробігли: кожного раз за хід.
    fn bless(&mut self, s: usize, c: i32) {
        let (side, k) = (self.stacks[s].side, self.stacks[s].n * self.stacks[s].u.hp / 12);
        for q in self.around(c, side) {
            if q != s && self.stacks[q].mark >= 0 && self.stacks[q].total() < self.stacks[q].full() {
                // від'ємна мітка: цього раунду вже зцілено
                self.stacks[q].mark = -1;
                self.soothe(q, k.max(1));
                self.boon_fx(q, LEAF, false);
            }
        }
    }
    /// Травники знімають отруту з того, кому найгірше.
    pub(super) fn cure(&mut self, s: usize) {
        if !self.has(s, "cure") {
            return;
        }
        let side = self.stacks[s].side;
        if let Some(q) = self.alive(side).into_iter().filter(|q| self.stacks[*q].poison.1 > 0).max_by_key(|q| self.stacks[*q].poison.0) {
            self.stacks[q].poison = (0, 0);
            self.pop(q, "Рани очищено", LEAF);
        }
    }
    /// «Світло на всіх»: сусіди зціленого отримують третину.
    pub(super) fn share(&mut self, t: usize, p: i32) {
        if self.kin_of(t) != "an" || p < 3 {
            return;
        }
        let (cell, side) = (self.stacks[t].cell, self.stacks[t].side);
        for q in self.around(cell, side) {
            if q != t && self.stacks[q].total() < self.stacks[q].full() {
                self.restore(q, p / 3);
            }
        }
    }
    /// Закляття, спрямоване в пожирачів чар, стає їхнім обідом.
    pub(super) fn swallow(&mut self, t: usize) -> bool {
        if !self.has(t, "eatspell") {
            return false;
        }
        self.pop(t, "З'їли закляття!", VENOM);
        let (p, h) = (self.stacks[t].pos(), self.stacks[t].full() / 6);
        self.show_fx(|f| f.helix(p, 1.2, 2.2, 2.0, 3, VENOM, 0.9));
        self.restore(t, h.max(1));
        true
    }
    /// Хто цього ходу не діє.
    pub(super) fn held(&mut self, c: usize) -> Option<&'static str> {
        let s = &mut self.stacks[c];
        s.ran = 0;
        if std::mem::take(&mut s.frozen) {
            return Some("Пропускають хід");
        }
        if s.plus.asleep > 0 {
            s.plus.asleep -= 1;
            return Some("Сплять");
        }
        if s.plus.cocoon > 0 {
            s.plus.cocoon -= 1;
            return Some("У коконі");
        }
        None
    }
    /// Початок ходу загону: пута, борги, годинники.
    pub(super) fn dawn(&mut self, c: usize) {
        let (cell, side) = (self.stacks[c].cell, self.stacks[c].side);
        let drum = self.around(cell, side).into_iter().any(|q| q != c && self.has(q, "drum"));
        let s = &mut self.stacks[c];
        s.plus.from = cell;
        s.plus.deal = false;
        s.plus.load = (s.plus.load - 1).max(0);
        s.plus.blind = (s.plus.blind - 1).max(0);
        if drum {
            s.ap += 1;
        }
        if s.plus.net > 0 {
            s.plus.net -= 1;
            s.ap = 0;
        }
        if s.plus.root > 0 {
            s.plus.root -= 1;
            s.ap = 0;
            let h = s.full() * 12 / 100;
            if s.total() < s.full() {
                self.restore(c, h.max(1));
            }
        }
        let s = &mut self.stacks[c];
        if s.plus.debt > 0 {
            s.plus.debt -= 1;
            if s.plus.debt == 0 {
                s.curse = (s.curse.0.max(30), s.curse.1.max(2));
                self.pop(c, "Розплата: +30% шкоди по них", VENOM);
            }
        }
        if self.stacks[c].plus.clock > 0 {
            self.stacks[c].plus.clock -= 1;
            let (left, k) = (self.stacks[c].plus.clock, if self.stacks[c].u.boss { 5 } else { 2 });
            if left == 0 {
                let p = self.stacks[c].pos();
                self.show_fx(|f| f.pillar(p, 0.9, 5.0, BONE, 0.8));
                self.pop(c, "Час вийшов", BONE);
                let x = self.stacks[c].total() / k;
                self.hurt(c, x.max(1));
            } else {
                self.pop(c, &format!("Годинник: {left}"), BONE);
            }
        }
        if self.has(c, "blaze") {
            let d = self.stacks[c].n * (self.stacks[c].u.dmg[0] + self.stacks[c].u.dmg[1]) / 2 * 3 / 10;
            let p = self.stacks[c].pos();
            let l = self.around(cell, 1 - side);
            if !l.is_empty() {
                self.show_fx(|f| f.ring(p, 2.8, EMBER, 0.6));
            }
            for q in l {
                let k = self.worn(q);
                self.hurt(q, ((d as f32 * k) as i32).max(1));
            }
        }
    }
    /// Вільний гекс якнайближче до `c`.
    fn free_near(&self, c: i32) -> Option<i32> {
        (0..self.cells.len() as i32).filter(|i| self.vacant(*i)).min_by_key(|i| dist(*i, c))
    }
    /// Кличе підмогу поруч із загоном `s`; той самий рій поповнюється, а не множиться.
    fn spawn(&mut self, s: usize, id: &str, n: i32, life: i32) {
        let (cell, side) = (self.stacks[s].cell, self.stacks[s].side);
        let old = self.alive(side).into_iter().find(|q| self.stacks[*q].guest && self.stacks[*q].id == *id);
        if let Some(q) = old {
            let e = &mut self.stacks[q];
            e.n = (e.n + n).min(db::MAX_STACK);
            e.n0 = e.n0.max(e.n);
            e.plus.life = e.plus.life.max(life);
            self.pop(q, &format!("+{n}"), rgb(0.8, 1.0, 0.7));
            return;
        }
        let Some(c) = self.free_near(cell) else { return };
        let i = self.muster(id.into(), n, c, side);
        self.stacks[i].plus.life = life;
        let p = self.c(c).pos;
        self.show_fx(|f| f.dust(p, 1.2, 14));
    }
    /// Початок раунду: виводки, мороз, жезл, вогонь під ногами.
    pub(super) fn omens(&mut self) {
        let round = self.round;
        for i in (0..self.traps.len()).rev() {
            self.traps[i].left -= 1;
            if self.traps[i].left <= 0 {
                kill(Some(self.traps.remove(i).node));
            }
        }
        let hot: Vec<(usize, i32)> = self.traps.iter().filter(|t| t.kind == Snare::Fire).filter_map(|t| self.at(t.cell).map(|q| (q, t.power))).filter(|q| self.how(q.0) != How::Fly && self.stacks[q.0].u.race.is_none_or(|r| r != "dm")).collect();
        for (q, p) in hot {
            self.hurt(q, p);
        }
        for q in 0..self.stacks.len() {
            let s = &mut self.stacks[q];
            if let Some((t, k)) = s.plus.duel {
                s.plus.duel = (k > 1).then_some((t, k - 1));
            }
            if s.n > 0 && s.plus.life > 0 && round > 1 {
                s.plus.life -= 1;
                if s.plus.life == 0 {
                    let p = s.pos();
                    s.n = 0;
                    s.top = 0;
                    for f in std::mem::take(&mut s.figs) {
                        kill(Some(f));
                    }
                    self.show_fx(|f| f.dust(p, 1.0, 12));
                }
            }
        }
        for s in self.alive(0).into_iter().chain(self.alive(1)) {
            let side = self.stacks[s].side;
            if self.has(s, "brood") && round > 1 {
                self.spawn(s, "dk_brood", 2, 0);
            }
            if self.has(s, "nest") && round % 2 == 0 {
                self.spawn(s, "gb_thieves", 3, 0);
            }
            if self.has(s, "winter") {
                let l: Vec<usize> = self.alive(1 - side).into_iter().filter(|q| !self.stacks[*q].slow && !self.stacks[*q].frozen).collect();
                if !l.is_empty() {
                    let q = l[(rnd() * l.len() as f32) as usize % l.len()];
                    let c = self.stacks[q].pos();
                    // кожен третій подих морозить наскрізь, решта лише сковує ноги
                    if round % 3 == 0 && !self.stacks[q].u.boss { self.stacks[q].frozen = true } else { self.stacks[q].slow = true }
                    self.pop(q, if self.stacks[q].frozen { "Крига по груди" } else { "Мерзнуть" }, BONE);
                    self.show_fx(|f| f.spell("frost", c, BONE));
                }
            }
            if self.has(s, "scepter") {
                let l: Vec<usize> = self.alive(side).into_iter().filter(|q| *q != s && *q != self.hs && !self.stacks[*q].plus.out()).collect();
                if !l.is_empty() {
                    let q = l[(rnd() * l.len() as f32) as usize % l.len()];
                    self.queue.push_back(q);
                    self.pop(q, "Король велить: ще раз!", rgb(1.0, 0.85, 0.35));
                }
            }
        }
    }
    /// Чи може загін укласти угоду: демон, має рису народу, ще не вклав.
    pub fn deal_open(&self, c: usize) -> bool {
        let s = &self.stacks[c];
        self.kin_of(c) == "dm" && !s.plus.deal && s.total() > (s.full() / 10).max(1)
    }
    pub(super) fn strike_deal(&mut self, c: usize) {
        let x = (self.stacks[c].full() / 10).max(1);
        self.stacks[c].plus.deal = true;
        self.pop(c, "Угода: шкода +30%", rgb(1.0, 0.35, 0.25));
        let p = self.stacks[c].pos();
        self.show_fx(|f| f.runes(p, 1.6, rgb(1.0, 0.25, 0.15), 1.0));
        snd::play("s_dark", 0.6);
        let s = &mut self.stacks[c];
        let t = s.total() - x;
        s.n = (t + s.u.hp - 1) / s.u.hp;
        s.top = t - (s.n - 1) * s.u.hp;
        s.flash = 1.0;
    }
    /// Кого обрати вмінням раси; `None` — зараз не варто.
    pub(super) fn wish(&self, c: usize, a: &Abil, foes: &[usize]) -> Option<usize> {
        let me = &self.stacks[c];
        let friends: Vec<usize> = self.alive(me.side).into_iter().filter(|q| *q != c && *q != self.hs).collect();
        let near = |r: i32| foes.iter().any(|q| dist(self.stacks[*q].cell, me.cell) <= r);
        let weight = |q: usize| db::might(self.stacks[q].u, 1) * self.stacks[q].total() as f32 / self.stacks[q].u.hp as f32;
        let best = |l: &[usize]| l.iter().copied().filter(|q| self.abil_ok(c, *q)).max_by(|p, q| weight(*p).total_cmp(&weight(*q)));
        let hurt = |q: &usize, k: i32| self.stacks[*q].total() * 100 < self.stacks[*q].full() * k;
        match a.id.s() {
            "owl" => (!me.plus.form && self.threatened(c)).then_some(c),
            "root" => (me.plus.root == 0 && hurt(&c, 60) && self.threatened(c)).then_some(c),
            "steam" | "wail" => near(if a.id == "steam" { 1 } else { 3 }).then_some(c),
            "beckon" => friends.iter().any(|q| self.stacks[*q].slow || self.stacks[*q].weak > 0 || self.stacks[*q].curse.0 > 0).then_some(c).or((self.round == 2).then_some(c)),
            "embezzle" => (foes.iter().any(|q| { let e = &self.stacks[*q]; e.fury.0 + e.rage + e.stone + e.wind.0 > 0 }) || self.round % 3 == 0).then_some(c),
            "murk" | "dazzle" => (self.round > 1 || near(6)).then_some(c),
            "ancestor" | "rift" => Some(c),
            "raise" => self.fallen(me.side).map(|_| c),
            "howlgear" => near(2).then_some(c),
            "mug" => friends.iter().copied().filter(|q| self.abil_ok(c, *q) && hurt(q, 85)).max_by(|p, q| weight(*p).total_cmp(&weight(*q))),
            "lift" => friends.iter().copied().filter(|q| self.abil_ok(c, *q)).max_by_key(|q| self.stacks[*q].u.hp),
            "contract" | "rune" => friends.iter().copied().filter(|q| self.abil_ok(c, *q) && self.stacks[*q].fury.0 == 0 && self.queue.contains(q)).max_by(|p, q| weight(*p).total_cmp(&weight(*q))),
            "aegis" => friends.iter().copied().filter(|q| self.abil_ok(c, *q)).max_by_key(|q| (self.threatened(*q), weight(*q) as i32)).filter(|_| near(5)),
            "carry" => friends.iter().copied().filter(|q| self.abil_ok(c, *q) && self.stacks[*q].u.shots == 0 && self.stacks[*q].u.spd <= 4 && self.queue.contains(q) && !self.threatened(*q)).max_by(|p, q| weight(*p).total_cmp(&weight(*q))).filter(|_| self.round < 4),
            "hunt" => best(foes).filter(|_| me.plus.prey.is_none_or(|p| self.stacks[p].n <= 0)),
            "barrel" | "silver" | "hellfire" | "jet" => foes.iter().copied().filter(|q| self.abil_ok(c, *q)).max_by_key(|q| (self.around(self.stacks[*q].cell, 1 - me.side).len(), weight(*q) as i32)),
            "delay" => best(&foes.iter().copied().filter(|q| self.queue.contains(q)).collect::<Vec<_>>()),
            "net" => foes.iter().copied().filter(|q| self.abil_ok(c, *q) && self.stacks[*q].plus.net == 0 && self.stacks[*q].u.shots == 0).max_by_key(|q| self.stacks[*q].u.spd),
            "grove" => best(&foes.iter().copied().filter(|q| self.stacks[*q].u.shots == 0 && !self.threatened(*q)).collect::<Vec<_>>()),
            "whip" => foes.iter().copied().filter(|q| self.abil_ok(c, *q)).max_by_key(|q| (self.stacks[*q].u.shots > 0, weight(*q) as i32)),
            "cocoon" | "maze" | "sleep" | "duel" | "clock" | "overfly" => best(foes),
            _ => None,
        }
    }
    /// Найсильніший полеглий загін сторони.
    fn fallen(&self, side: i32) -> Option<usize> {
        (0..self.stacks.len()).filter(|q| *q != self.hs && self.stacks[*q].side == side && self.stacks[*q].n <= 0 && !self.stacks[*q].guest).max_by(|p, q| db::might(self.stacks[*p].u, self.stacks[*p].n0).total_cmp(&db::might(self.stacks[*q].u, self.stacks[*q].n0)))
    }
    /// Вороги на прямій від загону крізь ціль; і свої, якщо `own`.
    fn along(&self, s: usize, t: usize, more: f32, own: bool) -> Vec<usize> {
        let (p, z) = (self.stacks[s].pos(), self.stacks[t].pos());
        let dir = flat(z - p).normalized_or_zero();
        let far = flat(z - p).length() + more;
        let side = self.stacks[s].side;
        let mut l: Vec<(f32, usize)> = (0..self.stacks.len())
            .filter(|q| *q != s && self.stacks[*q].n > 0 && (own || self.stacks[*q].side != side))
            .filter_map(|q| {
                let d = flat(self.stacks[q].pos() - p);
                let k = d.dot(dir);
                (q == t || (k > 0.0 && k <= far && (d - dir * k).length() < 1.15)).then_some((k, q))
            })
            .collect();
        l.sort_by(|a, b| a.0.total_cmp(&b.0));
        l.into_iter().map(|q| q.1).collect()
    }
}

/// Мисливець і його постать обертаються до цілі, б'ють, і мить чекають удару.
async fn swing(s: usize, t: usize, shot: bool) {
    {
        let mut x = bm();
        let z = x.stacks[t].pos();
        if t != s {
            x.turn_to(s, z);
        }
        let u = x.stacks[s].u;
        x.anim(s, if shot { u.shoot.unwrap_or(u.hit).s() } else { u.hit.s() }, 1.15);
    }
    wait(0.45).await;
}
async fn done(s: usize) {
    wait(0.4).await;
    b().idle(s);
}
fn wound(s: usize, t: usize, k: f32, far: bool) -> i32 {
    let d = b().damage(s, t, far, false);
    let mut x = bm();
    let n = ((roll(d) as f32 * k) as i32).max(1).min(x.stacks[t].total());
    x.hurt(t, n);
    n
}
/// Чари летять від загону до цілі.
async fn throw(s: usize, t: usize, c: Color, r: f32) {
    let far = {
        let mut x = bm();
        let (p, z) = (x.stacks[s].pos() + v3(0.0, 1.6, 0.0), x.stacks[t].pos() + v3(0.0, 1.0, 0.0));
        let far = 0.25 + p.distance_to(z) * 0.018;
        if x.fast <= 5.0 {
            x.missile(p, z, far, Shot::Magic(c, r));
        }
        far
    };
    wait(far).await;
}

/// Три ракети в кого влучить: перша завжди в обрану ціль.
pub async fn salvo(a: usize, d: usize, k: f32) {
    for i in 0..3 {
        let t = {
            let x = b();
            let l = x.alive(1 - x.stacks[a].side);
            if l.is_empty() || x.stacks[a].n <= 0 {
                break;
            }
            if i == 0 && x.stacks[d].n > 0 { d } else { l[(rnd() * l.len() as f32) as usize % l.len()] }
        };
        shot(a, t, k * 0.46).await;
        let mut x = bm();
        let p = x.stacks[t].pos();
        x.show_fx(|f| f.splash(p, EMBER, false));
        if i < 2 {
            x.stacks[a].shots += 1;
        }
    }
}
/// Після пострілу: стріла летить далі, стежкарі відходять, твердиня б'є вдруге.
pub async fn after_shot(a: usize, d: usize, k: f32) {
    if b().has(a, "lance") {
        let next = {
            let x = b();
            x.along(a, d, 6.0, false).into_iter().skip_while(|q| *q != d).nth(1)
        };
        if let Some(q) = next.filter(|_| b().stacks[a].n > 0) {
            bm().pop(q, "Стріла наскрізь", rgb(0.8, 0.9, 1.0));
            wound(a, q, k * 0.6, true);
            wait(0.25).await;
        }
    }
    let again = {
        let x = b();
        x.has(a, "double") && x.stacks[d].n > 0 && x.stacks[a].n > 0 && x.stacks[a].shots > 0
    };
    if again {
        shot(a, d, k).await;
    }
    let step = {
        let x = b();
        let s = &x.stacks[a];
        if !x.has(a, "retreat") || s.n <= 0 || s.plus.net > 0 {
            None
        } else {
            let foes = x.alive(1 - s.side);
            let gap = |c: i32| foes.iter().map(|q| dist(x.stacks[*q].cell, c)).min().unwrap_or(0);
            let here = gap(s.cell);
            x.near(s.cell).filter(|c| x.vacant(*c) && gap(*c) > here && x.traps.iter().all(|t| t.cell != *c)).max_by_key(|c| gap(*c)).map(|c| (s.cell, c))
        }
    };
    if let Some((from, to)) = step {
        walk(a, vec![from, to]).await;
    }
}
/// Двоє лучників на спині стріляють у випадкового ворога.
pub async fn crew(c: usize) {
    let t = {
        let x = b();
        let l: Vec<usize> = x.alive(1 - x.stacks[c].side).into_iter().filter(|q| dist(x.stacks[*q].cell, x.stacks[c].cell) <= 7 && !x.veiled(*q)).collect();
        if l.is_empty() {
            return;
        }
        l[(rnd() * l.len() as f32) as usize % l.len()]
    };
    for i in 0..2 {
        if b().stacks[t].n <= 0 {
            break;
        }
        {
            let mut x = bm();
            if x.fast <= 5.0 {
                let (p, z) = (x.stacks[c].pos(), x.stacks[t].pos());
                x.missile(p + v3(0.4 - 0.8 * i as f32, 4.0, 0.0), z + v3(0.0, 1.0, 0.0), 0.45, Shot::Arrow(false));
            }
        }
        snd::play("bow", 0.5);
        wait(0.45).await;
        wound(c, t, 0.14, false);
        wait(0.15).await;
    }
}
/// Гінці несуть союзника.
pub async fn carry(s: usize, q: usize, cell: i32) {
    let (from, to) = {
        let mut x = bm();
        let cd = x.stacks[s].abil().map_or(3, |a| x.stacks[s].cooldown(a));
        x.stacks[s].cd = cd;
        let (p, z) = (x.stacks[q].pos(), x.c(cell).pos);
        x.turn_to(s, z);
        x.anim(s, &x.stacks[s].u.walk, 1.4);
        x.pop(q, "У небо!", LIGHT);
        x.show_fx(|f| f.gust(p, LIGHT));
        (p, z)
    };
    snd::play("cloth", 0.8);
    let (mut n, fast) = { let x = b(); (x.stacks[q].node.clone(), x.fast) };
    if fast <= 5.0 {
        slide(&n, "position", from.lerp(to, 0.5) + v3(0.0, 2.6, 0.0), 0.35 / fast);
        wait(0.35).await;
        slide(&n, "position", to, 0.35 / fast);
        wait(0.4).await;
    }
    n.set_position(to);
    let mut x = bm();
    x.stacks[q].cell = cell;
    x.stacks[q].ran += 1;
    x.show_fx(|f| f.gust(to, LIGHT));
    x.settle_ground();
    x.idle(s);
}
/// Суперник несе бійця якнайближче до ворога.
pub async fn carry_ai(s: usize, q: usize) {
    let to = {
        let x = b();
        let foes = x.alive(1 - x.stacks[s].side);
        let at = x.stacks[q].cell;
        (0..x.cells.len() as i32).filter(|c| x.vacant(*c) && dist(*c, at) <= CARRY).min_by_key(|c| (foes.iter().map(|f| dist(x.stacks[*f].cell, *c)).min().unwrap_or(99), dist(*c, at)))
    };
    match to {
        Some(c) => carry(s, q, c).await,
        None => bm().stacks[s].guard = true,
    }
}

/// Вміння рас.
pub async fn cast(a: &'static Abil, s: usize, t: usize) {
    let k = a.n as f32 / 100.0;
    let (p, side, cell) = { let x = b(); (x.stacks[s].pos(), x.stacks[s].side, x.stacks[s].cell) };
    match a.id.s() {
        // ---------- ельфи ----------
        "owl" => {
            snd::pitched("v_screech", 0.7, 1.2);
            let mut x = bm();
            x.show_fx(|f| { f.gust(p, LEAF); f.dust(p, 1.2, 16); });
            let mut u = x.stacks[s].u.clone();
            for g in ["fly", "swift"] {
                if !u.is(g) {
                    u.tags.push(g.into());
                }
            }
            (u.shots, u.magic, u.beast) = (0, false, true);
            (u.idle, u.walk, u.hit) = ("Idle".into(), "Walk".into(), "Attack".into());
            u.react = Some("HitReact".into());
            u.spd += 2;
            u.dmg = u.dmg.map(|d| d * 6 / 5);
            let me = &mut x.stacks[s];
            me.u = Box::leak(Box::new(u));
            me.shots = 0;
            me.ap += 3;
            me.plus.form = true;
            for f in std::mem::take(&mut me.figs) {
                kill(Some(f));
            }
            fill_figs(me);
            x.settle_ground();
        }
        "root" => {
            snd::play("v_stone", 0.7);
            let mut x = bm();
            let q = &mut x.stacks[s];
            q.plus.root = 3;
            q.guard = true;
            (q.stone, q.stone_t) = (q.stone.max(25), 3);
            let h = q.full() * 15 / 100;
            x.show_fx(|f| { f.boughs(p); f.mend(p, LEAF, true); });
            x.restore(s, h.max(1));
        }
        "silver" => {
            swing(s, t, false).await;
            let l = b().along(s, t, 4.0, true);
            {
                let x = b();
                let z = x.stacks[t].pos();
                x.show_fx(|f| f.breath(p, z, (z - p).length() + 2.6, true));
            }
            snd::play("s_heal", 0.9);
            for q in l {
                if b().stacks[q].side == side {
                    let h = { let x = b(); x.stacks[s].n * x.stacks[s].u.hp / 5 };
                    bm().soothe(q, h.max(1));
                } else if b().stacks[q].n > 0 {
                    wound(s, q, k, false);
                }
                wait(0.12).await;
            }
            done(s).await;
        }
        "grove" => {
            swing(s, t, false).await;
            snd::play("s_leaves", 1.0);
            let mut x = bm();
            let c = x.stacks[t].cell;
            let mut l: Vec<i32> = nbrs(c).filter(|i| x.vacant(*i)).collect();
            l.sort_by_key(|i| dist(*i, cell));
            l.truncate(3);
            for (j, i) in l.into_iter().enumerate() {
                let at = x.c(i).pos;
                let (m, tr) = world::w().mesh_of(["CommonTree_1", "CommonTree_3", "CommonTree_2"][j % 3], 7.0, 0.1, rgb(0.85, 1.0, 0.9), 0.35);
                let mut n = node3();
                n.set_position(at);
                let mut o = mi(&m);
                o.set_transform(xform(turn(j as f32 * 77.0).scaled(Vector3::ONE * 0.42), Vector3::ZERO) * tr);
                n.add_child(&o);
                x.root.add_child(&n);
                x.cells[i as usize].ok = false;
                x.cells[i as usize].tall = 4.0;
                x.show_fx(|f| { f.sprout(&n, 0.5); f.dust(at, 1.0, 10); });
                x.walls.push((i, 3, n));
            }
            x.stacks[t].slow = true;
            x.pop(t, "Обплетено", LEAF);
            drop(x);
            wound(s, t, k, false);
            done(s).await;
        }
        // ---------- темні ельфи ----------
        "delay" => {
            swing(s, t, true).await;
            throw(s, t, VENOM, 0.12).await;
            wound(s, t, k, true);
            let mut x = bm();
            if x.stacks[t].n > 0 {
                if let Some(i) = x.queue.iter().position(|q| *q == t) {
                    x.queue.remove(i);
                    x.queue.push_back(t);
                    x.pop(t, "Останні в черзі", VENOM);
                } else {
                    x.stacks[t].slow = true;
                    x.pop(t, "Шепіт сплутав ноги", VENOM);
                }
            }
            drop(x);
            done(s).await;
        }
        "duel" => {
            leap(s, t, k, false).await;
            let mut x = bm();
            if x.stacks[t].n > 0 && x.stacks[s].n > 0 {
                x.stacks[s].plus.duel = Some((t, 2));
                x.stacks[t].plus.duel = Some((s, 2));
                let z = x.stacks[t].pos();
                x.pop(t, "Двобій!", VENOM);
                x.show_fx(|f| f.runes(z, 1.8, VENOM, 1.2));
            }
        }
        "cocoon" => {
            swing(s, t, false).await;
            throw(s, t, rgb(0.9, 0.9, 1.0), 0.14).await;
            snd::play("s_leaves", 0.7);
            let mut x = bm();
            x.stacks[t].plus.cocoon = 2;
            x.stacks[t].plus.duel = None;
            let z = x.stacks[t].pos();
            x.show_fx(|f| f.helix(z, 0.9, 2.4, 3.0, 3, rgb(0.9, 0.9, 1.0), 1.0));
            x.pop(t, "У коконі на 2 раунди", rgb(0.9, 0.9, 1.0));
            drop(x);
            done(s).await;
        }
        "embezzle" => {
            swing(s, s, true).await;
            snd::play("s_dark", 0.9);
            let mut x = bm();
            x.show_fx(|f| f.runes(p, 4.0, VENOM, 1.4));
            let (mut fury, mut stone) = (0, 0);
            for q in x.alive(1 - side) {
                let e = &mut x.stacks[q];
                let v = e.fury.0.max(e.rage).max(e.wind.0 * 10);
                if v + e.stone > 0 || e.plus.aegis {
                    (fury, stone) = (fury.max(v), stone.max(e.stone));
                    (e.fury, e.rage, e.wind, e.stone, e.stone_t, e.plus.aegis) = ((0, 0), 0, (0, 0), 0, 0, false);
                    x.pop(q, "Чари знято", VENOM);
                }
            }
            for q in x.alive(side) {
                let e = &mut x.stacks[q];
                e.fury = (e.fury.0.max(fury).max(15), e.fury.1.max(2));
                if stone > 0 {
                    (e.stone, e.stone_t) = (e.stone.max(stone), e.stone_t.max(2));
                }
                x.boon_fx(q, VENOM, stone > 0);
            }
            drop(x);
            done(s).await;
        }
        "murk" => {
            swing(s, s, false).await;
            snd::play("v_roar", 0.8);
            let mut x = bm();
            x.show_fx(|f| f.silence(p, 7.0, true));
            for q in x.alive(1 - side) {
                if x.stacks[q].u.shots > 0 {
                    x.stacks[q].plus.blind = 3;
                    x.pop(q, "Темрява: постріли -60%", VENOM);
                } else {
                    x.stacks[q].weak = x.stacks[q].weak.max(15);
                }
            }
            drop(x);
            done(s).await;
        }
        // ---------- гноми ----------
        "mug" => {
            swing(s, t, true).await;
            snd::play("wood", 0.7);
            let mut x = bm();
            let h = x.stacks[s].n * a.n;
            x.soothe(t, h);
            let e = &mut x.stacks[t];
            e.fury = (e.fury.0.max(15), e.fury.1.max(2));
            let z = e.pos();
            x.pop(t, "Кухоль: шкода +15%", rgb(1.0, 0.8, 0.35));
            x.show_fx(|f| f.mend(z, rgb(1.0, 0.8, 0.35), false));
            drop(x);
            done(s).await;
        }
        "rune" => {
            swing(s, t, true).await;
            snd::play("clank", 0.9);
            let mut x = bm();
            let e = &mut x.stacks[t];
            e.fury = (e.fury.0.max(a.n), e.fury.1.max(3));
            let z = e.pos();
            x.pop(t, &format!("Руна: шкода +{}%", a.n), rgb(0.5, 0.85, 1.0));
            x.show_fx(|f| { f.runes(z, 1.6, rgb(0.45, 0.8, 1.0), 1.2); f.boon(z, rgb(0.45, 0.8, 1.0), false); });
            drop(x);
            done(s).await;
        }
        "steam" => {
            swing(s, s, false).await;
            snd::pitched("s_burn", 0.9, 1.4);
            b().show_fx(|f| { f.silence(p, 2.8, false); f.dust(p, 2.6, 40); });
            for q in { let x = b(); x.around(cell, 1 - side) } {
                let n = wound(s, q, k, false);
                let mut x = bm();
                x.scorch(q, n / 4, 2);
                x.pop(q, "Обпечені", rgb(0.95, 0.95, 1.0));
            }
            done(s).await;
        }
        // ---------- орки ----------
        "net" => {
            swing(s, t, true).await;
            throw(s, t, rgb(0.8, 0.7, 0.5), 0.12).await;
            wound(s, t, k, true);
            let mut x = bm();
            if x.stacks[t].n > 0 {
                x.stacks[t].plus.net = 2;
                x.pop(t, "У сітці: ні ходу, ні польоту", rgb(1.0, 0.85, 0.55));
            }
            drop(x);
            done(s).await;
        }
        "ancestor" => {
            swing(s, s, true).await;
            snd::pitched("horn", 0.6, 0.7);
            let mut x = bm();
            x.show_fx(|f| f.cry(p, 3.0, rgb(0.5, 1.0, 0.8), false));
            let n = (x.stacks[s].n / 2).max(1);
            x.spawn(s, "or_ghost", n, 3);
            drop(x);
            done(s).await;
        }
        "overfly" => {
            let (l, to) = {
                let x = b();
                let l = x.along(s, t, 40.0, false);
                let z = x.stacks[t].pos();
                let dir = flat(z - p).normalized_or_zero();
                let to = (0..x.cells.len() as i32)
                    .filter(|c| x.vacant(*c))
                    .filter_map(|c| {
                        let d = flat(x.c(c).pos - p);
                        let k = d.dot(dir);
                        (k > flat(z - p).length() && (d - dir * k).length() < 1.6).then_some((k, c))
                    })
                    .max_by(|a, b| a.0.total_cmp(&b.0))
                    .map_or(cell, |q| q.1);
                (l, to)
            };
            let fast = b().fast;
            let z = {
                let mut x = bm();
                let z = x.c(to).pos;
                let look = if to == cell { x.stacks[t].pos() } else { z };
                x.turn_to(s, look);
                x.anim(s, &x.stacks[s].u.walk, 1.5);
                z
            };
            snd::play("s_zap", 0.9);
            let long = 0.3 + l.len() as f32 * 0.22;
            if fast <= 5.0 {
                slide(&b().stacks[s].node, "position", z, long / fast);
            }
            for q in l {
                wait(0.18).await;
                let c = b().stacks[q].pos();
                b().show_fx(|f| f.skysplit(c, 0.8));
                wound(s, q, k, false);
            }
            wait(0.2).await;
            {
                let mut x = bm();
                x.stacks[s].cell = to;
                x.stacks[s].ran += 1;
                x.stacks[s].node.set_position(z);
                x.settle_ground();
            }
            done(s).await;
        }
        // ---------- гобліни ----------
        "barrel" => {
            swing(s, t, true).await;
            let far = {
                let mut x = bm();
                let z = x.stacks[t].pos();
                let far = 0.4 + p.distance_to(z) * 0.03;
                if x.fast <= 5.0 {
                    let mut n = art::prop("Barrel");
                    x.root.add_child(&n);
                    n.set_position(p + v3(0.0, 0.5, 0.0));
                    n.set_rotation_degrees(v3(0.0, (z - p).x.atan2((z - p).z).to_degrees(), 90.0));
                    slide(&n, "position", z + v3(0.0, 0.5, 0.0), far / x.fast);
                    slide(&n, "rotation:x", TAU * 3.0, far / x.fast);
                    let sec = (far / x.fast) as f64;
                    rt::spawn(async move {
                        rt::sleep(sec).await;
                        kill(Some(n));
                    });
                }
                far
            };
            snd::play("wood", 0.8);
            wait(far).await;
            snd::play("fire", 1.0);
            let l = {
                let x = b();
                let q = &x.stacks[t];
                let z = q.pos();
                x.show_fx(|f| { f.splash(z, EMBER, true); f.rocks(z, 1.4, 10, 0.12, 2.6, rgb(0.35, 0.22, 0.12), false); f.tremble(0.3); });
                x.around(q.cell, 1 - side)
            };
            let n = wound(s, t, k, true);
            for q in l.into_iter().filter(|q| *q != t) {
                wound(s, q, k * 0.5, true);
            }
            let mut x = bm();
            let c = x.stacks[t].cell;
            x.lay(c, side, Snare::Fire, 3, (n / 5).max(1));
            drop(x);
            done(s).await;
        }
        "sleep" => {
            swing(s, t, true).await;
            throw(s, t, rgb(0.6, 0.5, 1.0), 0.13).await;
            let mut x = bm();
            x.stacks[t].plus.asleep = 2;
            let z = x.stacks[t].pos();
            x.show_fx(|f| f.helix(z, 0.8, 2.4, 1.5, 2, rgb(0.6, 0.5, 1.0), 1.1));
            x.pop(t, "Сплять, доки не вдарять", rgb(0.75, 0.65, 1.0));
            drop(x);
            snd::play("magic", 0.6);
            done(s).await;
        }
        id @ ("jet" | "hellfire") => {
            swing(s, t, false).await;
            let l = b().along(s, t, 3.5, false);
            {
                let x = b();
                let z = x.stacks[t].pos();
                x.show_fx(|f| f.breath(p, z, (z - p).length() + 2.6, false));
            }
            snd::play("s_burn", 1.0);
            let mut spots = vec![];
            for q in l {
                let n = wound(s, q, k, false);
                let mut x = bm();
                x.scorch(q, n / 5, if id == "hellfire" { 3 } else { 2 });
                spots.push((x.stacks[q].cell, (n / 6).max(1)));
                drop(x);
                wait(0.12).await;
            }
            let mut x = bm();
            if id == "hellfire" {
                for (c, n) in spots {
                    x.lay(c, side, Snare::Fire, 4, n);
                }
            } else {
                // гудок глушить тих, хто поруч
                snd::pitched("horn", 0.9, 0.5);
                for q in x.around(cell, 1 - side) {
                    x.stacks[q].slow = true;
                    x.pop(q, "Гудок оглушив", rgb(1.0, 0.9, 0.5));
                }
            }
            drop(x);
            done(s).await;
        }
        // ---------- демони ----------
        "whip" => {
            swing(s, t, false).await;
            snd::pitched("whoosh", 0.9, 1.5);
            let to = {
                let x = b();
                x.near(cell).filter(|c| x.vacant(*c)).min_by_key(|c| dist(*c, x.stacks[t].cell))
            };
            {
                let x = b();
                let z = x.stacks[t].pos();
                x.show_fx(|f| f.tube(p + v3(0.0, 1.6, 0.0), z + v3(0.0, 1.0, 0.0), [0.05, 0.03], rgb(1.0, 0.3, 0.15), 2.0, 0.5, false, 0.4));
            }
            wound(s, t, k, false);
            let pull = { let x = b(); x.stacks[t].n > 0 && !x.stacks[t].u.boss && x.stacks[t].u.big < 2 && x.stacks[t].plus.root == 0 };
            if let Some(c) = to.filter(|_| pull) {
                let mut x = bm();
                let z = x.c(c).pos;
                x.stacks[t].cell = c;
                if x.fast <= 5.0 {
                    slide(&x.stacks[t].node, "position", z, 0.3 / x.fast);
                } else {
                    x.stacks[t].node.set_position(z);
                }
                x.pop(t, "Підтягнуто", rgb(1.0, 0.5, 0.35));
                drop(x);
                wait(0.35).await;
                let mut x = bm();
                x.stacks[t].node.set_position(z);
                x.settle_ground();
            }
            done(s).await;
        }
        "contract" => {
            swing(s, t, true).await;
            snd::play("s_dark", 0.8);
            let mut x = bm();
            let e = &mut x.stacks[t];
            e.fury = (e.fury.0.max(a.n), e.fury.1.max(2));
            e.plus.debt = 2;
            let z = e.pos();
            x.show_fx(|f| f.runes(z, 1.6, rgb(1.0, 0.25, 0.15), 1.2));
            x.pop(t, &format!("Угода: шкода +{}%", a.n), rgb(1.0, 0.4, 0.3));
            drop(x);
            done(s).await;
        }
        "maze" => {
            swing(s, t, false).await;
            snd::play("v_stone", 0.9);
            let z = b().stacks[t].pos();
            b().show_fx(|f| { f.runes(z, 2.2, rgb(1.0, 0.45, 0.2), 1.6); f.crystals(&[z + v3(1.1, 0.0, 0.0), z + v3(-1.1, 0.0, 0.3), z + v3(0.2, 0.0, 1.1), z + v3(0.0, 0.0, -1.1)], 1.2, 0.0, 1.4); });
            wound(s, t, k, true);
            let mut x = bm();
            if x.stacks[t].n > 0 {
                x.stacks[t].frozen = true;
                x.pop(t, "Блукають лабіринтом", rgb(1.0, 0.6, 0.3));
            }
            drop(x);
            done(s).await;
        }
        "rift" => {
            swing(s, s, false).await;
            snd::play("s_dark", 1.0);
            let mut x = bm();
            x.show_fx(|f| { f.quake(p, p + v3(0.5, 0.0, 0.5), true); f.pillar(p, 1.2, 6.0, rgb(1.0, 0.3, 0.1), 0.9); });
            let n = a.n * x.stacks[s].n;
            x.spawn(s, "dm_imps", n, 0);
            drop(x);
            done(s).await;
        }
        // ---------- нежить ----------
        "wail" => {
            swing(s, s, true).await;
            snd::pitched("v_moan", 1.0, 1.5);
            let mut x = bm();
            x.show_fx(|f| f.cry(p, 5.5, BONE, false));
            for q in x.alive(1 - side) {
                if dist(x.stacks[q].cell, cell) <= 3 {
                    let e = &mut x.stacks[q];
                    e.slow = true;
                    if e.u.race.is_none_or(|r| r != "un") {
                        e.weak = e.weak.max(a.n);
                    }
                    x.pop(q, &format!("Крик: повільніші, шкода -{}%", a.n), BONE);
                }
            }
            drop(x);
            done(s).await;
        }
        "hunt" => {
            snd::pitched("horn", 0.6, 0.6);
            let mut x = bm();
            x.stacks[s].plus.prey = Some(t);
            let z = x.stacks[t].pos();
            x.show_fx(|f| f.pillar(z, 0.6, 4.0, rgb(1.0, 0.5, 0.15), 0.8));
            x.pop(t, "Жертва", rgb(1.0, 0.55, 0.3));
        }
        "clock" => {
            swing(s, t, true).await;
            snd::pitched("clank", 0.8, 0.5);
            let mut x = bm();
            x.stacks[t].plus.clock = 3;
            let z = x.stacks[t].pos();
            x.show_fx(|f| { f.runes(z, 2.0, BONE, 1.8); f.star(z + v3(0.0, 2.4, 0.0), BONE, 2.5, 0.7); });
            x.pop(t, "Годинник пішов: 3 ходи", BONE);
            drop(x);
            done(s).await;
        }
        // ---------- небожителі ----------
        "aegis" => {
            swing(s, t, true).await;
            snd::play("s_heal", 0.6);
            let mut x = bm();
            x.stacks[t].plus.aegis = true;
            x.boon_fx(t, LIGHT, true);
            x.pop(t, "Щит світла на один удар", LIGHT);
            drop(x);
            done(s).await;
        }
        "lift" => {
            swing(s, t, true).await;
            snd::play("s_heal", 0.9);
            let mut x = bm();
            let h = x.stacks[t].u.hp;
            let z = x.stacks[t].pos();
            x.show_fx(|f| { f.pillar(z, 0.8, 6.0, LIGHT, 1.0); f.mend(z, LIGHT, true); });
            x.soothe(t, h);
            drop(x);
            done(s).await;
        }
        "beckon" => {
            swing(s, s, false).await;
            snd::pitched("v_roar", 0.9, 1.1);
            let mut x = bm();
            x.show_fx(|f| f.cry(p, 6.0, LIGHT, false));
            for q in x.alive(side) {
                if dist(x.stacks[q].cell, cell) <= 4 {
                    let e = &mut x.stacks[q];
                    (e.weak, e.slow, e.curse, e.plus.blind) = (0, false, (0, 0), 0);
                    e.wind = (e.wind.0.max(a.n), e.wind.1.max(2));
                    x.boon_fx(q, LIGHT, false);
                    x.pop(q, "Страх минув, хід +1", LIGHT);
                }
            }
            drop(x);
            done(s).await;
        }
        "raise" => {
            swing(s, s, true).await;
            snd::play("s_heal", 1.0);
            let mut x = bm();
            if let Some(q) = x.fallen(side) {
                let at = x.stacks[q].cell;
                let c = if x.vacant(at) { Some(at) } else { x.free_near(at) };
                if let Some(c) = c {
                    let z = x.c(c).pos;
                    let e = &mut x.stacks[q];
                    let half = (e.full() / 2).max(1);
                    e.n = (half + e.u.hp - 1) / e.u.hp;
                    e.top = half - (e.n - 1) * e.u.hp;
                    e.cell = c;
                    e.node.set_position(z);
                    (e.poison, e.curse, e.slow, e.frozen, e.plus) = ((0, 0), (0, 0), false, false, Plus { once: true, oath: true, ..Default::default() });
                    fill_figs(e);
                    x.settle_ground();
                    x.show_fx(|f| { f.pillar(z, 1.4, 9.0, LIGHT, 1.4); f.star(z + v3(0.0, 2.0, 0.0), LIGHT, 5.0, 0.9); });
                    x.pop(q, "Повернулися!", LIGHT);
                    x.queue.push_back(q);
                }
            }
            drop(x);
            done(s).await;
        }
        "dazzle" => {
            swing(s, s, false).await;
            snd::play("s_zap", 0.8);
            let mut x = bm();
            x.show_fx(|f| { f.flash(p + v3(0.0, 3.0, 0.0), LIGHT, 9.0, 22.0, 1.0); f.star(p + v3(0.0, 3.4, 0.0), LIGHT, 9.0, 0.9); f.pool(p, 9.0, LIGHT, 0.9); });
            for q in x.alive(1 - side) {
                let e = &mut x.stacks[q];
                e.weak = e.weak.max(a.n);
                e.plus.blind = e.plus.blind.max(2);
                x.pop(q, "Засліплено", LIGHT);
            }
            drop(x);
            done(s).await;
        }
        _ => {}
    }
}

impl Battle {
    /// Рядки прогнозу про риси народів і стани цілі.
    pub(super) fn omen(&self, a: usize, d: usize, ranged: bool) -> Vec<String> {
        let mut l = vec![];
        let (x, q) = (&self.stacks[a], &self.stacks[d]);
        let (ka, kd) = (self.kin_of(a), self.kin_of(d));
        let mut add = |on: bool, t: &str| {
            if on {
                l.push(t.to_string());
            }
        };
        add(ka == "dk" && self.beside(q.cell, x.side, a), "З тіні: +25%");
        add(ka == "el" && ranged && !x.plus.fired, "Перший постріл: +20%");
        add(x.plus.deal, "Угода: +30%");
        add(kd == "gn" && q.ran == 0, "Кута стійкість: -20%");
        add(x.u.is("light") && kd == "un", "Світло палить мертвих: ×2");
        add(x.plus.prey == Some(d), "Жертва: +50%");
        add(q.plus.aegis, "Щит світла відіб'є удар");
        add(q.plus.duel.is_some_and(|q| q.0 != a), "Чужий двобій: шкода вдвічі менша");
        add(!ranged && q.u.is("cinder"), "Хто вдарить, загориться");
        add(q.u.is("mirror"), "Половина шкоди вернеться");
        l
    }
}
