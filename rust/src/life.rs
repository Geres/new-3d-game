//! Живі мешканці: хто кує, хто рубає й пиляє, хто носить мішки, а хто просто ходить і балакає.
use crate::art;
use crate::beast;
use crate::db::Look;
use crate::util::*;
use crate::terrain::on;
use crate::world::{World, folk, held};
use godot::classes::*;
use godot::prelude::*;

/// Місце, де людина щось робить: рух, інструмент у руках, скільки секунд.
#[derive(Clone)]
struct Job {
    p: Vector3,
    yaw: f32,
    anim: &'static str,
    /// Що видно в руках: порожньо — нічого.
    tool: &'static str,
    secs: f32,
}
/// Мешканець, що переходить між своїми місцями.
pub struct Soul {
    node: Gd<Node3D>,
    jobs: Vec<Job>,
    /// Шляхи від кожного місця до наступного.
    ways: Vec<Vec<Vector3>>,
    at: usize,
    left: f32,
    leg: Option<usize>,
    tools: Vec<(&'static str, Gd<Node3D>)>,
    pace: f32,
    awake: bool,
    /// Шлях від першого місця до найближчих дверей і де саме людина на ньому.
    door: Vec<Vector3>,
    inn: Inn,
    /// Нічний сторож: удень спить, уночі ходить.
    owl: bool,
    man: bool,
    /// Скільки ще ця людина мовчатиме й скільки кивати після сказаного.
    hush: f32,
    nod: f32,
    /// Коли лягає спати, 0 полудень, 0.5 північ.
    bed: f32,
}
/// Удень люди надворі, на ніч розходяться по хатах.
#[derive(Clone, Copy, PartialEq)]
enum Inn {
    Out,
    Home(usize),
    In,
    Back(usize),
}
/// Той, з ким розмовляють: лишається на місці, але жестикулює, переступає й дивиться на героя.
pub struct Host {
    node: Gd<Node3D>,
    wall: Gd<CollisionShape3D>,
    base: Id,
    home: Vector3,
    yaw: f32,
    left: f32,
    goal: Option<Vector3>,
    awake: bool,
    roam: bool,
}
use crate::db::Id;

/// Рухи, яких немає в готовому наборі: ковалів, пилярів, замітальниць.
pub fn craft_moves() {
    let mut lib = art::lib();
    if lib.has_animation("Forge") {
        return;
    }
    let src = art::human(&Look { body: Some("Male_Peasant".into()), ..Look::default() });
    let sk = src.get_node_as::<Skeleton3D>("Skeleton3D");
    // пальці стиснуто, як на руків'ї меча
    let fist: Vec<(i32, Quaternion)> = {
        let a = lib.get_animation("Sword_Idle").unwrap();
        (0..a.get_track_count())
            .filter_map(|t| {
                let p = a.track_get_path(t).to_string();
                let b = p.rsplit(':').next()?.to_owned();
                (["index", "middle", "ring", "pinky", "thumb"].iter().any(|f| b.starts_with(f)) && a.track_get_type(t) == animation::TrackType::ROTATION_3D).then(|| {
                    // ліва рука стискається так само, як права
                    let q = a.rotation_track_interpolate(t, 0.0);
                    (sk.find_bone(&b), q)
                })
            })
            .filter(|q| q.0 >= 0)
            .collect()
    };
    let grab = |mut l: Vec<(i32, Quaternion)>| {
        l.extend(fist.iter().copied());
        l
    };
    let legs = |l: &mut Vec<beast::Aim<'static>>, wide: f32, fwd: f32| {
        l.push(("thigh_l", "calf_l", v3(wide, -1.0, fwd)));
        l.push(("calf_l", "foot_l", v3(0.03, -1.0, -0.12 - fwd * 0.3)));
        l.push(("foot_l", "ball_l", v3(0.2, -0.45, 1.0)));
        l.push(("thigh_r", "calf_r", v3(-wide, -1.0, -fwd * 0.6)));
        l.push(("calf_r", "foot_r", v3(-0.03, -1.0, -0.14)));
        l.push(("foot_r", "ball_r", v3(-0.3, -0.45, 1.0)));
    };
    // молот: замах над плечем і удар по ковадлу, ліва тримає заготовку
    let forge = |k: f32| {
        let mut l = vec![];
        legs(&mut l, 0.2, 0.18);
        l.push(("upperarm_l", "lowerarm_l", v3(0.28, -0.85, 0.5)));
        l.push(("lowerarm_l", "hand_l", v3(-0.35, -0.12, 1.0)));
        l.push(("upperarm_r", "lowerarm_r", v3(-0.35, -0.75 + 1.25 * k, 0.62 - 0.2 * k)));
        l.push(("lowerarm_r", "hand_r", v3(0.22, -0.30 + 1.25 * k, 1.0 - 1.15 * k)));
        grab(beast::pose(&sk, &l, &[("spine_01", Vector3::RIGHT, 0.26 - 0.22 * k), ("spine_02", Vector3::UP, -0.12 - 0.22 * k), ("neck_01", Vector3::RIGHT, 0.22)]))
    };
    // пила: руки тягнуть від себе й до себе, спина допомагає
    let saw = |k: f32| {
        let mut l = vec![];
        legs(&mut l, 0.16, 0.42);
        l.push(("upperarm_l", "lowerarm_l", v3(0.34, -0.9, 0.45)));
        l.push(("lowerarm_l", "hand_l", v3(-0.25, -0.45, 1.0)));
        l.push(("upperarm_r", "lowerarm_r", v3(-0.25, -0.85, -0.55 + 1.25 * k)));
        l.push(("lowerarm_r", "hand_r", v3(0.18, -0.32, 1.0)));
        grab(beast::pose(&sk, &l, &[("spine_01", Vector3::RIGHT, 0.42 + 0.14 * k), ("spine_02", Vector3::UP, 0.22 * k - 0.1), ("neck_01", Vector3::RIGHT, 0.1)]))
    };
    // мітла: замах праворуч-ліворуч усім станом
    let sweep = |k: f32| {
        let mut l = vec![];
        legs(&mut l, 0.12, 0.1);
        l.push(("upperarm_l", "lowerarm_l", v3(0.35 - 0.35 * k, -0.8, 0.6)));
        l.push(("lowerarm_l", "hand_l", v3(-0.45 - 0.2 * k, 0.1, 0.9)));
        l.push(("upperarm_r", "lowerarm_r", v3(-0.3 - 0.35 * k, -1.0, 0.4)));
        l.push(("lowerarm_r", "hand_r", v3(0.2 - 0.3 * k, -0.45, 0.9)));
        grab(beast::pose(&sk, &l, &[("spine_01", Vector3::RIGHT, 0.2), ("spine_02", Vector3::UP, -0.32 * k), ("neck_01", Vector3::RIGHT, 0.2)]))
    };
    for (n, len, keys) in [
        ("Forge", 1.15, vec![(0.0, forge(0.0)), (0.12, forge(0.12)), (0.55, forge(1.0)), (0.75, forge(1.0)), (0.93, forge(0.0)), (0.99, forge(0.1)), (1.15, forge(0.0))]),
        ("Saw", 1.3, vec![(0.0, saw(0.0)), (0.6, saw(1.0)), (0.7, saw(1.0)), (1.3, saw(0.0))]),
        ("Sweep", 1.7, vec![(0.0, sweep(-1.0)), (0.7, sweep(1.0)), (0.95, sweep(1.0)), (1.7, sweep(-1.0))]),
    ] {
        let _ = lib.add_animation(n, &beast::motion(&sk, "Skeleton3D", len, true, &keys));
    }
    src.free();
}

/// Інструмент у руці; повертає вузол, щоб ховати його на час прогулянки.
pub fn tool(n: &Gd<Node3D>, name: &'static str) -> Gd<Node3D> {
    let sk = n.get_node_as::<Skeleton3D>("Skeleton3D");
    let mut b = BoneAttachment3D::new_alloc();
    sk.clone().add_child(&b);
    b.set_bone_name("hand_r");
    let mut o = node3();
    b.add_child(&o);
    let steel = mat(rgb(0.55, 0.56, 0.58), 0.4, 0.7, 0.0);
    let wood = mat(rgb(0.3, 0.19, 0.1), 0.85, 0.0, 0.0);
    match name {
        "axe" | "hammer" => {
            let h = held(if name == "axe" { "!Axe" } else { "!Hammer_Small" }, if name == "axe" { 1.05 } else { 0.62 }).unwrap();
            let mut w = art::weapon(&h.model);
            o.add_child(&w);
            w.set_position(h.pos);
            w.set_rotation_degrees(if name == "axe" { h.rot } else { v3(22.0, 0.0, 0.0) });
            w.set_scale(Vector3::ONE * h.scale);
        }
        "saw" => {
            let mut m = BoxMesh::new_gd();
            m.set_size(v3(0.006, 0.72, 0.13));
            m.set_material(&steel);
            o.add_child(&mi_at(&m, v3(0.0, 0.5, 0.02)));
            let mut h = BoxMesh::new_gd();
            h.set_size(v3(0.035, 0.1, 0.15));
            h.set_material(&wood);
            o.add_child(&mi_at(&h, v3(0.0, 0.09, 0.05)));
        }
        "broom" => {
            // держак косо вниз і віник із пруття
            let mut p = node3();
            o.add_child(&p);
            p.set_position(v3(0.0, 0.09, 0.02));
            p.set_rotation_degrees(v3(-24.0, 0.0, 0.0));
            cyl(&mut p, 0.014, 0.014, 1.35, 0.3, &wood);
            let straw = mat(rgb(0.55, 0.42, 0.18), 0.95, 0.0, 0.0);
            let mut q = node3();
            p.add_child(&q);
            q.set_position(v3(0.0, 0.98, 0.0));
            cyl(&mut q, 0.035, 0.13, 0.42, 0.08, &straw);
        }
        "sack" => {
            let mut w = art::prop("Bag");
            o.add_child(&w);
            w.set_position(v3(0.16, 0.1, 0.12));
            w.set_scale(Vector3::ONE * 0.75);
        }
        _ => {}
    }
    o.set_visible(false);
    o
}

impl World {
    /// Чи пройде людина прямо від `a` до `b`, не зачепивши хат, возів і води.
    fn open(&self, a: Vector3, b: Vector3) -> bool {
        let d = b - a;
        let l = v2(d.x, d.z).length().max(0.01);
        let n = (l / 0.7).ceil() as i32;
        (0..=n).all(|i| {
            let p = a + d * (i as f32 / n as f32);
            // перші кроки від робочого місця впритул до ковадла чи колоди дозволено
            let ends = (i as f32 / n as f32 * l).min(l - i as f32 / n as f32 * l) < 1.5;
            on(p.x, p.z).y > 0.35 && self.t.normal(p.x, p.z).y > 0.86 && self.blockers.iter().all(|q| dist2(q[0], q[1], p.x, p.z) > if ends { (q[2] - 0.1).max(0.1) } else { q[2] + 0.4 })
        })
    }
    /// Шлях прямий або через одну-дві випадкові точки.
    fn way(&mut self, a: Vector3, b: Vector3) -> Option<Vec<Vector3>> {
        if self.open(a, b) {
            return Some(vec![b]);
        }
        let r = v2(b.x - a.x, b.z - a.z).length() * 0.6 + 5.0;
        for _ in 0..90 {
            let m = (a + b) * 0.5;
            let c = on(m.x + self.rr(-r, r), m.z + self.rr(-r, r));
            if self.open(a, c) && self.open(c, b) {
                return Some(vec![c, b]);
            }
        }
        for _ in 0..90 {
            let (c, d) = (on(a.x + self.rr(-r, r), a.z + self.rr(-r, r)), on(b.x + self.rr(-r, r), b.z + self.rr(-r, r)));
            if self.open(a, c) && self.open(c, d) && self.open(d, b) {
                return Some(vec![c, d, b]);
            }
        }
        None
    }
    fn soul(&mut self, look: &Look, jobs: Vec<Job>, pace: f32) {
        craft_moves();
        // місця, до яких не дійти, відпадають
        let mut l: Vec<Job> = vec![];
        let mut ways = vec![];
        for j in jobs {
            match l.last().map(|q| q.p) {
                None => l.push(j),
                Some(a) => {
                    if let Some(w) = self.way(a, j.p) {
                        ways.push(w);
                        l.push(j);
                    }
                }
            }
        }
        if l.is_empty() {
            return;
        }
        // назад на початок: прямо або тим самим шляхом
        let (a, b) = (l.last().unwrap().p, l[0].p);
        match self.way(a, b) {
            Some(w) => ways.push(w),
            None => {
                l.truncate(1);
                ways = vec![vec![]];
            }
        }
        let n = art::human(&self.shade_of(look));
        let mut tools: Vec<(&'static str, Gd<Node3D>)> = vec![];
        for j in &l {
            if !j.tool.is_empty() && !tools.iter().any(|t| t.0 == j.tool) {
                tools.push((j.tool, tool(&n, j.tool)));
            }
        }
        self.add(&n);
        let left = self.rr(2.0, l[0].secs);
        // пошук дверей не має зсувати решту світу, тож лічильник випадку повертаємо
        let (dice, first) = (self.rng.get_state(), l[0].p);
        let mut near: Vec<Vector3> = self.night.doors.iter().copied().filter(|d| d.distance_to(first) < 45.0).collect();
        near.sort_by(|a, b| a.distance_to(first).total_cmp(&b.distance_to(first)));
        let door = near.into_iter().take(3).find_map(|d| self.way(first, d)).unwrap_or_default();
        self.rng.set_state(dice);
        let bed = 0.285 + (self.souls.len() as f32 * 0.618).fract() * 0.075;
        let mut s = Soul { node: n, jobs: l, ways, at: 0, left, leg: None, tools, pace, awake: true, door, inn: Inn::Out, owl: false, man: look.body.is_none_or(|b| b.starts_with("Male")), hush: 0.0, nod: 0.0, bed };
        s.node.set_position(s.jobs[0].p);
        s.settle(0.0);
        art::shuffle(&s.node, self.rr(0.0, 1.0));
        self.souls.push(s);
    }
    /// Люди без імен довкола `c`: ходять, балакають, прибирають, носять.
    pub fn crowd(&mut self, c: Vector3, r: f32, n: i32, tone: Color) {
        if self.land != crate::terrain::Land::Home || c.x.abs().max(c.z.abs()) > 100.0 {
            self.plaza(c, r, if r > 10.0 { 4 } else { 2 });
        }
        let heads = [("Female_Peasant", "Hair_Long"), ("Male_Peasant", "Hair_SlickBack Hair_Moustache"), ("Female_Peasant", "Hair_Bob"), ("Male_Peasant", "Hair_Buzzed Hair_Beard"), ("Male_Peasant", "Hair_Balding"), ("Female_Peasant", "Hair_Long")];
        let hues = [rgb(0.42, 0.24, 0.11), rgb(0.16, 0.1, 0.07), rgb(0.62, 0.45, 0.22), rgb(0.6, 0.6, 0.58), rgb(0.3, 0.14, 0.07)];
        let cloth = [rgb(0.8, 0.62, 0.5), rgb(0.62, 0.72, 0.85), rgb(0.7, 0.8, 0.56), rgb(0.85, 0.78, 0.6), rgb(0.72, 0.56, 0.7)];
        for k in 0..n {
            let mut jobs = vec![];
            for _ in 0..60 {
                if jobs.len() >= 4 {
                    break;
                }
                let (a, d) = (self.rr(0.0, TAU), self.rr(r * 0.25, r));
                let p = on(c.x + a.sin() * d, c.z + a.cos() * d);
                let free = p.y > 0.4 && self.blockers.iter().all(|q| dist2(q[0], q[1], p.x, p.z) > q[2] + 0.7) && self.uses.iter().all(|u| dist2(u.pos.x, u.pos.z, p.x, p.z) > 2.6);
                if !free {
                    continue;
                }
                let (anim, tool, secs) = [("Sweep", "broom", 14.0), ("Idle_Talking", "", 9.0), ("Fixing_Kneeling", "", 12.0), ("Idle_FoldArms", "", 7.0), ("Farm_PlantSeed", "", 8.0), ("PickUp_Table", "sack", 4.0), ("Farm_Harvest", "", 11.0)][((k + self.rng.randi_range(0, 6)) % 7) as usize];
                jobs.push(Job { p, yaw: self.rr(0.0, TAU), anim, tool, secs });
            }
            let (b, h) = heads[(k + self.rng.randi_range(0, 5)) as usize % heads.len()];
            let t = cloth[self.rng.randi_range(0, 4) as usize];
            let look = Look { tint: Some(rgb(t.r * tone.r, t.g * tone.g, t.b * tone.b)), ..folk(b, h, hues[self.rng.randi_range(0, 4) as usize]) };
            let pace = self.rr(0.9, 1.1);
            self.soul(&look, jobs, pace);
        }
    }
    /// Вільшанка: коваль, лісоруб із пилярем, носій, замітальниця й ті, хто ходить у гості.
    pub fn villagers(&mut self) {
        let j = |x: f32, z: f32, yaw: f32, anim: &'static str, tool: &'static str, secs: f32| Job { p: on(x, z), yaw: rad(yaw), anim, tool, secs };
        // ліхтарі ставимо першими, щоб мешканці обходили стовпи
        self.posts(&[(-31.6, 21.6, 120.0), (-20.6, 20.0, 230.0), (-24.6, 30.6, 200.0), (-40.6, 21.4, 60.0), (-19.6, 11.6, 200.0), (-37.0, 29.0, 100.0)]);
        // ковадло стоїть на (-37.2, 10.6), верстак поруч
        self.soul(&Look { tint: Some(rgb(0.5, 0.42, 0.36)), ..folk("Male_Peasant", "Hair_Buzzed Hair_Beard", rgb(0.17, 0.1, 0.06)) }, vec![j(-37.2, 11.5, 180.0, "Forge", "hammer", 22.0), j(-35.2, 9.2, 130.0, "Fixing_Kneeling", "", 7.0), j(-34.6, 12.6, 60.0, "Idle_FoldArms", "", 5.0)], 1.0);
        let (x, z) = (-55.5, 40.5);
        self.woodyard(x, z);
        self.soul(&Look { tint: Some(rgb(0.72, 0.45, 0.36)), ..folk("Male_Peasant", "Hair_SlickBack Hair_Beard", rgb(0.45, 0.2, 0.08)) }, vec![j(x + 2.6, z - 1.0, 180.0, "TreeChopping", "axe", 20.0), j(x + 4.4, z + 1.2, 40.0, "Idle", "", 5.0), j(x + 1.0, z + 2.6, 300.0, "Fixing_Kneeling", "", 7.0)], 1.0);
        self.soul(&Look { tint: Some(rgb(0.6, 0.66, 0.5)), ..folk("Male_Peasant", "Hair_Buzzed Hair_Moustache", rgb(0.3, 0.2, 0.11)) }, vec![j(x - 1.4, z + 0.95, 180.0, "Saw", "saw", 18.0), j(x - 3.0, z + 3.0, 200.0, "Idle_FoldArms", "", 6.0)], 1.0);
        self.soul(&Look { tint: Some(rgb(0.85, 0.75, 0.58)), ..folk("Male_Peasant", "Hair_SlickBack", rgb(0.24, 0.15, 0.08)) }, vec![j(-31.5, 13.4, 200.0, "PickUp_Table", "sack", 3.0), j(-28.6, 19.8, 100.0, "Interact", "sack", 4.0), j(-24.0, 23.0, 40.0, "Idle", "", 6.0)], 0.95);
        self.soul(&Look { tint: Some(rgb(0.72, 0.58, 0.68)), ..folk("Female_Peasant", "Hair_Long", rgb(0.2, 0.12, 0.08)) }, vec![j(-33.0, 23.5, 20.0, "Sweep", "broom", 16.0), j(-36.0, 21.0, 300.0, "Sweep", "broom", 14.0), j(-31.0, 27.5, 200.0, "Idle_Talking", "", 8.0)], 1.0);
        self.soul(&Look { tint: Some(rgb(0.6, 0.72, 0.85)), ..folk("Female_Peasant", "Hair_Bob", rgb(0.5, 0.3, 0.14)) }, vec![j(-24.5, 28.5, 210.0, "Idle_Talking", "", 10.0), j(-22.0, 20.0, 90.0, "Idle_FoldArms", "", 6.0), j(-27.5, 34.0, 10.0, "Farm_Watering", "", 9.0)], 1.0);
        // городник між грядками, мандрівець на шляху до Косарівки та нічний сторож зі смолоскипом
        self.soul(&Look { tint: Some(rgb(0.78, 0.7, 0.5)), ..folk("Female_Peasant", "Hair_Long", rgb(0.42, 0.24, 0.11)) }, vec![j(-49.0, 27.0, 250.0, "Farm_Watering", "", 10.0), j(-51.0, 23.0, 200.0, "Farm_PlantSeed", "", 9.0), j(-54.0, 27.5, 90.0, "Farm_Harvest", "", 12.0)], 1.0);
        self.soul(&Look { tint: Some(rgb(0.62, 0.55, 0.45)), ..folk("Male_Peasant", "Hair_Balding", rgb(0.4, 0.36, 0.3)) }, vec![j(-47.0, 18.6, 100.0, "PickUp_Table", "sack", 4.0), j(-74.0, 23.4, 280.0, "Idle_FoldArms", "", 5.0), j(-98.0, 29.4, 280.0, "Idle", "sack", 6.0)], 1.05);
        let n = self.souls.len();
        self.soul(&Look { hide: crate::world::wardrobe("Horns"), right: held("Torch_Metal", 1.2), ..folk("Male_Knight_Cloth", "Hair_Buzzed Hair_Beard", rgb(0.3, 0.2, 0.12)) }, vec![j(-23.0, 24.5, 60.0, "Idle_Torch", "", 9.0), j(-30.0, 17.5, 200.0, "Idle_Torch", "", 8.0), j(-39.0, 21.5, 280.0, "Idle_Torch", "", 9.0), j(-33.0, 27.0, 30.0, "Idle_Torch", "", 7.0)], 0.9);
        if let Some(s) = self.souls.get_mut(n) {
            s.owl = true;
            s.bed = 0.27;
            let mut l = lamp(rgb(1.0, 0.6, 0.28), 1.7, 8.0, v3(-0.35, 1.9, 0.5));
            l.set_enable_distance_fade(true);
            l.set_distance_fade_begin(34.0);
            s.node.add_child(&l);
        }
    }
    /// Дровітня: стовбур на пень, колода на козлах і купа дров.
    fn woodyard(&mut self, x: f32, z: f32) {
        let bark = mat(rgb(0.27, 0.18, 0.11), 0.95, 0.0, 0.0);
        let cut = mat(rgb(0.62, 0.45, 0.26), 0.85, 0.0, 0.0);
        let log = |w: &mut World, p: Vector3, r: f32, l: f32, rot: Vector3| {
            let mut n = node3();
            w.add(&n);
            n.set_position(p);
            n.set_rotation_degrees(rot);
            cyl(&mut n, r, r * 1.06, l, 0.0, &bark);
            cyl(&mut n, r * 0.93, r * 0.93, l + 0.012, 0.0, &cut);
        };
        // дерево, яке саме рубають
        let p = on(x + 2.6, z - 1.95);
        log(self, p + v3(0.0, 1.3, 0.0), 0.2, 2.9, v3(0.0, 0.0, 2.0));
        self.solid(p.x, p.z, 0.3, 2.0);
        // колода на козлах
        let p = on(x - 1.4, z);
        log(self, p + v3(0.0, 0.72, 0.0), 0.15, 2.4, v3(0.0, 0.0, 90.0));
        for s in [-0.7f32, 0.7] {
            for t in [-1.0f32, 1.0] {
                log(self, p + v3(s, 0.38, 0.0), 0.035, 1.0, v3(32.0 * t, 0.0, 0.0));
            }
        }
        self.solid(p.x, p.z, 0.8, 1.0);
        for k in 0..9 {
            let (row, i) = if k < 4 { (0, k) } else if k < 7 { (1, k - 4) } else { (2, k - 7) };
            let q = on(x - 4.6, z - 1.0);
            log(self, q + v3((i as f32 + row as f32 * 0.5 - 1.5) * 0.3, 0.13 + row as f32 * 0.25, 0.0), 0.14, 1.1, v3(90.0, 0.0, 0.0));
        }
        self.solid(x - 4.6, z - 1.0, 0.8, 1.0);
    }
    /// Той, з ким можна говорити: оживляємо, не зсуваючи далеко від місця розмови.
    pub fn host(&mut self, n: &Gd<Node3D>, wall: Gd<CollisionShape3D>, anim: &str) {
        let left = self.rr(3.0, 9.0);
        self.hosts.push(Host { node: n.clone(), wall, base: Id::new(anim), home: n.get_position(), yaw: n.get_rotation().y, left, goal: None, awake: true, roam: anim.starts_with("Idle") && anim != "Idle_Torch" });
    }
    /// Мешканець пішов: на його місці знову можна стояти.
    pub fn evict(&mut self, n: &Gd<Node3D>) {
        let at = n.get_position();
        self.hosts.retain(|h| {
            if !h.node.is_instance_valid() {
                return false;
            }
            if h.node != *n {
                return true;
            }
            if h.wall.is_instance_valid() {
                h.wall.clone().queue_free();
            }
            false
        });
        self.blockers.retain(|b| b[2] != 0.4 || dist2(b[0], b[1], at.x, at.z) > 1.6);
    }
    /// Найближчий перехожий надворі: для перевірки.
    pub fn soul_near(&self, c: Vector3) -> Option<Vector3> {
        self.souls.iter().filter(|s| s.inn == Inn::Out).map(|s| s.node.get_position()).min_by(|a, b| a.distance_to(c).total_cmp(&b.distance_to(c)))
    }
    /// Щокадру; далеких мешканців зупинено, щоб не гаяти сили.
    pub fn live(&mut self, dt: f32, p: Vector3) {
        let dice = {
            let a = self.rng.randf();
            let b = self.rng.randf();
            move |k: usize| ((a * 7.0 + b * 3.0 + k as f32 * 0.618) % 1.0, (b * 9.0 + a + k as f32 * 0.317) % 1.0)
        };
        // після відпочинку чи мандрів година стрибає, і всі одразу там, де мають бути
        let h = crate::night::hour();
        let jump = (h - self.hour + 0.5).rem_euclid(1.0) - 0.5;
        let jump = jump.abs() > 0.01;
        self.hour = h;
        let cycle = self.def.cycle;
        for (k, s) in self.souls.iter_mut().enumerate() {
            let late = cycle && (h > s.bed && h < 0.72 + s.bed * 0.1) != s.owl;
            if s.rest(late, jump, dt, p) {
                continue;
            }
            s.step(dt, p, dice(k), late);
        }
        // хто близько, той може щось сказати вслід
        self.gab -= dt;
        for s in &mut self.souls {
            s.hush -= dt;
            if s.nod > 0.0 {
                s.nod -= dt;
                if s.nod <= 0.0 && s.leg.is_none() && s.inn == Inn::Out {
                    s.settle(0.35);
                }
            }
        }
        if self.gab <= 0.0 {
            self.gab = 0.6;
            let land = self.land.id();
            let near = |s: &Soul| {
                let q = s.node.get_position();
                dist2(q.x, q.z, p.x, p.z)
            };
            let who = self.souls.iter().enumerate().filter(|(_, s)| s.inn == Inn::Out && s.awake && s.hush <= 0.0 && near(s) < 5.0).min_by(|a, b| near(a.1).total_cmp(&near(b.1))).map(|q| q.0);
            if let Some(k) = who.filter(|_| land != "crypt") {
                let rain = self.sky.now;
                let gift = crate::gossip::thanks(land);
                if let Some(t) = gift.clone().or_else(|| crate::gossip::line(land, self.souls[k].man, rain)) {
                    let s = &mut self.souls[k];
                    crate::gossip::bubble(&s.node, &t);
                    s.hush = 100.0;
                    self.gab = 13.0;
                    // хто не зайнятий ділом, ще й кивне
                    if s.leg.is_none() && s.jobs[s.at].tool.is_empty() {
                        s.nod = 2.6;
                        art::play(&s.node, if gift.is_some() { "Yes" } else { "Idle_Talking" }, 0.3, 1.0);
                    }
                }
            }
        }
        for (k, h) in self.hosts.iter_mut().enumerate() {
            h.step(dt, p, dice(k + 40));
        }
    }
}
/// Плавний поворот до `to`.
fn turn_yaw(n: &mut Gd<Node3D>, to: f32, k: f32) {
    let mut r = n.get_rotation();
    r.y += (to - r.y + PI).rem_euclid(TAU).min(TAU) * k - PI * k;
    n.set_rotation(r);
}
/// Спить чи ні: далі 55 метрів рухів не видно, а далі 80 не видно й самої людини.
fn wake(n: &Gd<Node3D>, awake: &mut bool, near: bool, far: f32) -> bool {
    if far > 0.0 && n.is_visible() == (far > 80.0) {
        n.clone().set_visible(far <= 80.0);
    }
    if near != *awake {
        *awake = near;
        if let Some(mut a) = art::player_of(n) {
            a.set_active(near);
        }
    }
    near
}
impl Soul {
    fn settle(&mut self, blend: f32) {
        let j = self.jobs[self.at].clone();
        art::play(&self.node, j.anim, blend, 1.0);
        for (k, t) in &self.tools {
            t.clone().set_visible(*k == j.tool);
        }
        let mut r = self.node.get_rotation();
        if blend == 0.0 {
            r.y = j.yaw;
            self.node.set_rotation(r);
        }
    }
    /// Нічліг: дорога додому, сон за дверима й дорога назад. Правда, якщо цього кадру більше робити нічого.
    fn rest(&mut self, late: bool, jump: bool, dt: f32, p: Vector3) -> bool {
        let at = self.node.get_position();
        let far = dist2(at.x, at.z, p.x, p.z);
        if late && self.inn != Inn::In && (jump || far > 60.0 || (self.door.is_empty() && far > 30.0)) {
            self.hide();
            return true;
        }
        match self.inn {
            Inn::Out => {
                if !late || self.at != 0 || self.leg.is_some() || self.door.is_empty() {
                    return false;
                }
                self.inn = Inn::Home(0);
                self.stroll();
                true
            }
            Inn::In => {
                if late {
                    return true;
                }
                let door = self.door.last().copied().filter(|d| !jump && dist2(d.x, d.z, p.x, p.z) < 60.0);
                self.node.set_visible(true);
                self.at = 0;
                self.leg = None;
                if let Some(d) = door {
                    self.node.set_position(d);
                    self.inn = Inn::Back(self.door.len() - 1);
                    self.stroll();
                } else {
                    self.node.set_position(self.jobs[0].p);
                    self.inn = Inn::Out;
                    self.settle(0.0);
                }
                true
            }
            Inn::Home(k) => {
                wake(&self.node, &mut self.awake, far < 55.0, 0.0);
                if self.walk(dt, p, self.door[k]) {
                    if k + 1 < self.door.len() {
                        self.inn = Inn::Home(k + 1);
                    } else {
                        self.hide();
                    }
                }
                true
            }
            Inn::Back(k) => {
                wake(&self.node, &mut self.awake, far < 55.0, 0.0);
                let to = if k == 0 { self.jobs[0].p } else { self.door[k - 1] };
                if self.walk(dt, p, to) {
                    if k > 0 {
                        self.inn = Inn::Back(k - 1);
                    } else {
                        self.inn = Inn::Out;
                        self.settle(0.35);
                    }
                }
                true
            }
        }
    }
    fn hide(&mut self) {
        self.inn = Inn::In;
        self.node.set_visible(false);
        wake(&self.node, &mut self.awake, false, 0.0);
    }
    fn stroll(&mut self) {
        for (_, t) in &self.tools {
            t.clone().set_visible(false);
        }
        art::play(&self.node, "Walk", 0.35, self.pace);
    }
    /// Крок до `to`; правда, коли дійшли.
    fn walk(&mut self, dt: f32, p: Vector3, to: Vector3) -> bool {
        let at = self.node.get_position();
        let d = v3(to.x - at.x, 0.0, to.z - at.z);
        let l = d.length();
        let block = v3(p.x - at.x, 0.0, p.z - at.z);
        let idle = art::player_of(&self.node).is_some_and(|a| a.get_current_animation() == "Idle");
        if block.length() < 1.3 && block.dot(d) > 0.0 {
            if !idle {
                art::play(&self.node, "Idle", 0.25, 1.0);
            }
            return false;
        } else if idle {
            art::play(&self.node, "Walk", 0.25, self.pace);
        }
        turn_yaw(&mut self.node, d.x.atan2(d.z), (dt * 6.0).min(1.0));
        let s = 1.35 * self.pace * dt;
        if l <= s {
            return true;
        }
        let q = at + d / l * s;
        self.node.set_position(on(q.x, q.z));
        false
    }
    fn step(&mut self, dt: f32, p: Vector3, dice: (f32, f32), late: bool) {
        let at = self.node.get_position();
        let far = dist2(at.x, at.z, p.x, p.z);
        if !wake(&self.node, &mut self.awake, far < 55.0, far) {
            return;
        }
        let Some(leg) = self.leg else {
            let j = &self.jobs[self.at];
            // хто не зайнятий ділом, той обертається до героя
            let look = if self.nod > 0.0 || far < 4.5 && j.tool.is_empty() && j.anim.starts_with("Idle") { (p.x - at.x).atan2(p.z - at.z) } else { j.yaw };
            turn_yaw(&mut self.node, look, (dt * 5.0).min(1.0));
            if late {
                self.left = self.left.min(1.5);
            }
            self.left -= dt;
            if self.left <= 0.0 && self.jobs.len() > 1 {
                self.leg = Some(0);
                // мішок несуть, решту інструментів лишають
                let j = &self.jobs[self.at];
                let carry = j.tool == "sack";
                for (k, t) in &self.tools {
                    t.clone().set_visible(carry && *k == "sack");
                }
                art::play(&self.node, if carry { "Walk_Carry" } else { "Walk" }, 0.35, self.pace);
            }
            return;
        };
        let way = &self.ways[self.at];
        let to = way[leg];
        let d = v3(to.x - at.x, 0.0, to.z - at.z);
        let l = d.length();
        // герой на дорозі: чемно чекає
        let block = v3(p.x - at.x, 0.0, p.z - at.z);
        if block.length() < 1.3 && block.dot(d) > 0.0 {
            art::play(&self.node, "Idle", 0.25, 1.0);
            return;
        } else if art::player_of(&self.node).is_some_and(|a| a.get_current_animation() == "Idle") {
            art::play(&self.node, "Walk", 0.25, self.pace);
        }
        turn_yaw(&mut self.node, d.x.atan2(d.z), (dt * 6.0).min(1.0));
        let s = 1.35 * self.pace * dt;
        if l > s {
            let q = at + d / l * s;
            self.node.set_position(on(q.x, q.z));
            return;
        }
        if leg + 1 < way.len() {
            self.leg = Some(leg + 1);
        } else {
            self.at = (self.at + 1) % self.jobs.len();
            self.leg = None;
            self.left = self.jobs[self.at].secs * (0.7 + dice.0 * 0.7);
            self.settle(0.35);
        }
    }
}
impl Host {
    fn step(&mut self, dt: f32, p: Vector3, dice: (f32, f32)) {
        if !self.node.is_instance_valid() {
            return;
        }
        let at = self.node.get_position();
        let far = dist2(at.x, at.z, p.x, p.z);
        if !wake(&self.node, &mut self.awake, far < 55.0 && self.node.is_visible(), 0.0) || !self.roam {
            return;
        }
        if let Some(g) = self.goal {
            let d = v3(g.x - at.x, 0.0, g.z - at.z);
            let l = d.length();
            // хтось підійшов поговорити: стає
            if l > 0.05 && far > 3.4 {
                turn_yaw(&mut self.node, d.x.atan2(d.z), (dt * 6.0).min(1.0));
                let q = at + d / l * (1.1 * dt).min(l);
                let q = on(q.x, q.z);
                self.node.set_position(q);
                if self.wall.is_instance_valid() {
                    let y = self.wall.get_position().y;
                    self.wall.set_position(v3(q.x, y, q.z));
                }
                return;
            }
            self.goal = None;
            art::play(&self.node, self.base.s(), 0.35, 1.0);
            self.left = 5.0 + dice.0 * 7.0;
            return;
        }
        let look = if far < 4.5 { (p.x - at.x).atan2(p.z - at.z) } else { self.yaw };
        turn_yaw(&mut self.node, look, (dt * 3.5).min(1.0));
        self.left -= dt;
        if self.left > 0.0 {
            return;
        }
        self.left = 5.0 + dice.1 * 8.0;
        if far > 6.0 && dice.0 < 0.4 {
            // кілька кроків у межах того самого місця
            let a = dice.1 * TAU;
            let home = dist2(at.x, at.z, self.home.x, self.home.z) > 0.6;
            self.goal = Some(if home { self.home } else { self.home + v3(a.sin(), 0.0, a.cos()) * 1.3 });
            art::play(&self.node, "Walk", 0.35, 0.85);
        } else {
            let l = ["Idle_Talking", "Idle_FoldArms", "Idle", "Yes", "Idle_No"];
            let n = if far < 5.0 { "Idle_Talking" } else { l[(dice.0 * 4.99) as usize] };
            art::play(&self.node, n, 0.5, 1.0);
        }
    }
}
