//! Мета бою: вистояти, вберегти, зупинити обряд або здолати ватажка. І погода, що змінює бій.
use super::*;
use serde::Deserialize;

#[derive(Deserialize, Debug)]
pub struct Goal {
    /// hold — вистояти `n` раундів; guard — вберегти `who`; ritual — встигнути за `n` раундів, доки не прийшла підмога;
    /// head — досить здолати першого зі списку ворогів.
    pub kind: Id,
    #[serde(default)]
    pub n: i32,
    #[serde(default)]
    pub who: Option<(Id, i32)>,
    /// Що сказати гравцеві перед боєм.
    pub text: String,
    /// Підмога ворогові: раунд і загін. Ватажок, що веде обряд, поліг — і вона вже не прийде.
    #[serde(default)]
    pub waves: Vec<(i32, Id, i32)>,
}

/// Погода над полем: 0 ясно, 1 дощ, 2 хуртовина, 3 пилова буря, 4 туман.
pub fn weather(land: Land) -> i32 {
    if !g::cfg().weather || !world::ready() {
        return 0;
    }
    let (f, w) = world::w().sky.bad();
    match land {
        Land::City if f > 0.6 => 4,
        Land::Snow if f > 0.6 => 2,
        Land::Sand if f > 0.6 => 3,
        Land::Home | Land::Bog if w > 0.55 => 1,
        _ => 0,
    }
}
pub fn sky_text(k: i32) -> &'static str {
    ["", "Дощ: вогонь слабший на 25%, блискавка сильніша", "Хуртовина: стріли б'ють на 15% слабше", "Буря: стріли б'ють на 20% слабше", "Туман: стріли б'ють на 15% слабше"][k as usize]
}

impl Battle {
    pub(super) fn goal(&self) -> Option<&'static Goal> {
        self.def.goal.as_ref()
    }
    /// Кого треба вберегти: стає позаду строю й сам не ходить.
    pub(super) fn ward(&mut self) {
        let Some((id, n)) = self.goal().and_then(|q| q.who) else { return };
        let last = self.off + self.len - 1;
        let mid = COLS / 2 + last * COLS;
        let Some(cell) = (0..self.cells.len() as i32).filter(|i| self.c(*i).ok && self.at(*i).is_none()).min_by_key(|i| dist(*i, mid)) else { return };
        self.summon(id, n, cell);
        self.queue.clear();
<<<<<<< HEAD
        self.dear = Some(self.stacks.len() - 1);
=======
        self.charge = Some(self.stacks.len() - 1);
>>>>>>> 4c41c0c22c59c5f64f699903e7219df425e678fe
    }
    /// Раунд починається: приходить підмога.
    pub(super) fn wave(&mut self) {
        let Some(q) = self.goal() else { return };
        if q.kind == "ritual" && self.stacks.iter().find(|s| s.side == 1).is_some_and(|s| s.n <= 0) {
            return;
        }
        while let Some((at, id, n)) = q.waves.get(self.came).copied() {
            if at > self.round || self.alive(1).len() >= g::SLOTS {
                break;
            }
            self.came += 1;
            let far = self.off * COLS + COLS / 2;
            let Some(cell) = (0..self.cells.len() as i32).filter(|i| self.c(*i).ok && self.at(*i).is_none()).min_by_key(|i| dist(*i, far)) else { break };
            self.arrive(id, n, cell);
        }
    }
    fn arrive(&mut self, id: Id, n: i32, cell: i32) {
        let u = db::foe(id, g().diff, self.def.hard);
        let mut node = node3();
        self.root.add_child(&node);
        let p = self.c(cell).pos;
        node.set_position(p);
        let face = self.yaw;
        node.set_rotation(v3(0.0, face, 0.0));
        node.set_scale(Vector3::ONE * grow(u));
        let mut s = stack(id, u, 1, n.min(db::most(&id)), self.stacks.len() as i32, cell, node, face);
        fill_figs(&mut s);
        art::spot(&mut s.node, if u.big > 0 || u.boss { 1.0 } else { 0.55 });
        self.stacks.push(s);
        self.settle_ground();
        self.burst(p + v3(0.0, 0.8, 0.0), rgb(1.0, 0.5, 0.2), 20, 0.12, 3.0, 0.8);
        toast(format!("Підмога ворогові: {}", u.name.to_lowercase()));
        snd::play("horn", 0.7);
        crate::deeds::meet(id);
    }
    /// Чи скінчено бій і чи це перемога.
    pub(super) fn verdict(&self) -> Option<bool> {
<<<<<<< HEAD
        if self.alive(0).iter().all(|i| Some(*i) == self.dear) {
            return Some(false);
        }
        if self.dear.is_some_and(|i| self.stacks[i].n <= 0) {
=======
        if self.alive(0).iter().all(|i| Some(*i) == self.charge) {
            return Some(false);
        }
        if self.charge.is_some_and(|i| self.stacks[i].n <= 0) {
>>>>>>> 4c41c0c22c59c5f64f699903e7219df425e678fe
            return Some(false);
        }
        let q = self.goal();
        if q.is_some_and(|q| q.kind == "head") && self.stacks.iter().find(|s| s.side == 1).is_some_and(|s| s.n <= 0) {
            return Some(true);
        }
        // доки обряд триває, чекати нема кого: перемога, щойно поле порожнє
        if self.alive(1).is_empty() && q.is_none_or(|q| q.kind != "hold" || self.came >= q.waves.len()) {
            return Some(true);
        }
        None
    }
    /// Раунд скінчився: чи вистояли.
<<<<<<< HEAD
    pub(super) fn stood(&self) -> bool {
=======
    pub(super) fn endured(&self) -> bool {
>>>>>>> 4c41c0c22c59c5f64f699903e7219df425e678fe
        self.goal().is_some_and(|q| (q.kind == "hold" || q.kind == "guard") && q.n > 0 && self.round >= q.n)
    }
    /// Короткий напис угорі: що лишилося зробити.
    pub fn task(&self) -> String {
        let mut l = vec![];
        if let Some(q) = self.goal() {
            let left = q.n - self.round + 1;
            l.push(match q.kind.s() {
                "hold" => format!("вистояти ще {left}"),
                "guard" if q.n > 0 => format!("вберегти ще {left}"),
                "guard" => "вберегти своїх".into(),
                "ritual" if left > 0 && self.came == 0 => format!("обряд скінчиться за {left}"),
                "ritual" => "обряд завершено".into(),
                _ => format!("ціль: {}", self.stacks.iter().find(|s| s.side == 1).map_or(String::new(), |s| s.u.name.to_lowercase())),
            });
        }
        if self.sky > 0 {
            l.push(["", "дощ", "хуртовина", "буря", "туман"][self.sky as usize].into());
        }
        l.join(", ")
    }
}
