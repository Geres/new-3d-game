//! Вбрання помічників і вигляди коня: що є, що вдягнено, як воно сидить на кожному звірі.
//! Смуги й плащі облягають саме ту модель, на яку їх одягають: форму знято з точок сітки.
use crate::art::{self, rod};
use crate::db::Id;
use crate::g::{self, State, g, gm};
use crate::util::*;
use godot::classes::mesh::{ArrayType, PrimitiveType};
use godot::classes::*;
use godot::obj::EngineEnum;
use godot::prelude::*;

type M = Gd<StandardMaterial3D>;

/// Одна річ: ключ, чия вона, куди вдягається, назва, опис, показник і скільки додає.
pub struct Piece(pub &'static str, pub &'static str, pub &'static str, pub &'static str, pub &'static str, pub &'static str, pub i32);
pub const PIECES: [Piece; 30] = [
    Piece("c_bell", "cat", "neck", "Нашийник із дзвіночком", "Дзеленчить, коли Кеп біжить. Миші образилися.", "init", 1),
    Piece("c_rune", "cat", "neck", "Рунний ошийник", "Руни світяться блакитним і тихо гудуть у такт муркотінню.", "mana_max", 10),
    Piece("c_fur", "cat", "neck", "Хутряний комірець", "Для снігових земель. Хутро не котяче, він перевірив.", "hp", 60),
    Piece("c_cape", "cat", "back", "Червоний плащик", "Такий самий, як у капітанки. Кеп вважає, що навпаки.", "atk", 2),
    Piece("c_bag", "cat", "back", "Торбинка через плече", "Туди влазить удвічі більше знахідок і одна ковбаса.", "find", 1),
    Piece("c_hood", "cat", "back", "Нічна накидка", "Темна, з каптуром. Уночі видно лише очі.", "magic", 2),
    Piece("c_helm", "cat", "head", "Шоломець із пір'ячком", "Кований на замовлення. Пір'їну вкрадено в гуски Матільди.", "def", 3),
    Piece("c_wreath", "cat", "head", "Вінок польових квітів", "Весна, яку можна з'їсти. Половину вже з'їдено.", "regen", 6),
    Piece("c_kuban", "cat", "head", "Кубанка й вусики", "Козацькі вуса поверх котячих. Подвійна поважність.", "dmg", 4),
    Piece("c_crown", "cat", "head", "Золота корона", "Нарешті всі бачать те, що він знав завжди.", "lead", 60),
    Piece("j_beads", "jay", "neck", "Намисто з жарин", "Дев'ять жаринок на нитці. Не пече, бо свої.", "magic", 2),
    Piece("j_scarf", "jay", "neck", "В'язаний шарф", "Плела чиясь бабуся, не знаючи, що птаха вогняна.", "hp", 50),
    Piece("j_tails", "jay", "back", "Стрічки комети", "Довгі шовкові стрічки тягнуться за нею вогняним слідом.", "init", 1),
    Piece("j_tiara", "jay", "head", "Діадема полум'я", "П'ять язичків вогню, що ніколи не гаснуть.", "mana_max", 12),
    Piece("j_gog", "jay", "head", "Окуляри літуна", "Мідні, гоблінської роботи. Одне скельце навіть справжнє.", "atk", 2),
    Piece("w_spike", "pup", "neck", "Шипований нашийник", "Щоб ніхто не вхопив за горло. Або не обійняв без дозволу.", "atk", 3),
    Piece("w_band", "pup", "neck", "Вишита хустка", "Червоні й чорні хрестики. Сірко робить вигляд, що це не він.", "lead", 50),
    Piece("w_bags", "pup", "back", "Сумки слідопита", "Дві шкіряні торби на ременях. Знахідок удвічі більше.", "find", 1),
    Piece("w_bone", "pup", "back", "Кістяний обладунок", "Ребра давнього звіра захищають новіші.", "hp", 70),
    Piece("w_helm", "pup", "head", "Шолом сторожа", "Сталь на чолі й отвори для вух.", "def", 3),
    Piece("k_ring", "chick", "neck", "Рунні кільця", "Три камінці кружляють довкола шиї й ніколи не стикаються.", "magic", 2),
    Piece("k_bell", "chick", "neck", "Мідний дзвін", "Той самий, із дзвіниці. Упали разом, лишилися разом.", "def", 2),
    Piece("k_tower", "chick", "head", "Корона зубців", "Справжні зубці справжньої вежі, тільки маленькі.", "lead", 60),
    Piece("k_ivy", "chick", "back", "Плющова мантія", "Плющ виріс сам. Кремінчик вдає, що так і задумав.", "regen", 8),
    Piece("k_spikes", "chick", "back", "Кришталеві шипи", "Проросли після ночі в Горні Глибин.", "atk", 3),
    Piece("s_bone", "horse", "skin", "Кістяний упир", "Зелений вогонь в очах, голі ребра. Їсть так само багато.", "", 0),
    Piece("s_demon", "horse", "skin", "Пекельний вороний", "Палаюча грива й жар з-під копит.", "", 0),
    Piece("s_ice", "horse", "skin", "Крижаний", "Увесь з інею. Лишає по собі морозний слід.", "", 0),
    Piece("s_sky", "horse", "skin", "Небесний", "Білий, із легкими крилами за сідлом.", "", 0),
    Piece("s_ash", "horse", "skin", "Попелястий", "Кінь Воєводи Попелу: тріщини ще тліють.", "", 0),
];
pub const SLOTS: [(&str, &str); 4] = [("neck", "шия"), ("back", "спина"), ("head", "голова"), ("skin", "вигляд")];
pub fn piece(id: &str) -> &'static Piece {
    PIECES.iter().find(|p| p.0 == id).unwrap()
}
fn key(p: &Piece) -> String {
    format!("{}_{}", p.1, p.2)
}
pub fn owned(id: &str) -> bool {
    g().wardrobe.iter().any(|q| *q == *id)
}
pub fn worn(id: &str) -> bool {
    g().outfit.get(key(piece(id)).as_str()).is_some_and(|q| *q == *id)
}
/// Вдягає річ або знімає, якщо вона вже на звірі.
pub fn toggle(id: &str) {
    let k = Id::new(&key(piece(id)));
    let on = worn(id);
    {
        let mut s = gm();
        if on {
            s.outfit.shift_remove(&k);
        } else {
            s.outfit.insert(k, id.into());
        }
    }
    REV.set(REV.get() + 1);
    g::sync();
    g::changed();
    g::dressed();
}
thread_local!(static REV: std::cell::Cell<i32> = const { std::cell::Cell::new(0) });
/// Зростає щоразу, як змінюється вбрання.
pub fn rev() -> i32 {
    REV.get()
}
pub fn give(id: &str) -> bool {
    if owned(id) {
        return false;
    }
    gm().wardrobe.push(id.into());
    true
}
/// Для проби все вбрання й усі коні відкриті одразу. Прибрати разом із тестовою скринею.
pub fn give_all() -> usize {
    PIECES.iter().filter(|p| give(p.0)).count()
}
/// Що зараз на цьому звірі.
fn on_pet(pet: &str) -> Vec<Id> {
    ["neck", "back", "head"].iter().filter_map(|s| g().outfit.get(format!("{pet}_{s}").as_str()).copied()).collect()
}
/// Прибавка героєві від убрання того, хто поруч.
pub fn stat(k: &str, s: &State) -> i32 {
    let Some(p) = s.pet else { return 0 };
    ["neck", "back", "head"].iter().filter_map(|q| s.outfit.get(format!("{p}_{q}").as_str())).map(|i| piece(i)).filter(|q| q.5 == k).map(|q| q.6).sum()
}
pub fn text(p: &Piece) -> String {
    match p.5 {
        "" => "Лише вигляд, на силу не впливає.".into(),
        "find" => "Поруч дає: знахідки вдвічі більші.".into(),
        k => format!("Поруч дає: {}", crate::db::stat_text(std::iter::once((&Id::new(k), &p.6)))),
    }
}
/// Обраний вигляд коня.
pub fn skin() -> Option<Id> {
    g().outfit.get("horse_skin").copied()
}

// ---------- мірка ----------
/// Точки моделі й куди кріпити речі.
struct Fit {
    pts: Vec<Vector3>,
    sk: Option<Gd<Skeleton3D>>,
    hold: Option<Gd<Node3D>>,
    /// Кістки шиї, спини й голови.
    bones: [&'static str; 3],
    neck: Vector3,
    axis: Vector3,
    /// Найбільший радіус шиї: далі вже крила або плечі.
    far: f32,
    /// Спина: від лопаток до крижів, вісь тулуба.
    back: (Vector3, Vector3),
    head: Vector3,
    /// Півширина голови: мірка для всього дрібного.
    s: f32,
    /// Скільки додає хутро.
    fur: f32,
    /// Куди повернуто голову, градуси.
    turn: f32,
}
fn points(n: &Gd<Node3D>, still: bool) -> Vec<Vector3> {
    let mut l = vec![];
    for m in art::meshes(n) {
        let q = m.get_mesh().unwrap();
        let t = if still { m.get_transform() } else { Transform3D::IDENTITY };
        for i in 0..q.get_surface_count() {
            let v = q.surface_get_arrays(i).at(ArrayType::VERTEX.ord() as usize).to::<PackedVector3Array>();
            let v: Vec<Vector3> = v.as_slice().iter().map(|p| t * *p).collect();
            // і середини трикутників: на грубих сітках самих вершин замало
            if let Ok(x) = q.surface_get_arrays(i).at(ArrayType::INDEX.ord() as usize).try_to::<PackedInt32Array>() {
                for c in x.as_slice().chunks_exact(3) {
                    let [a, b, c] = [v[c[0] as usize], v[c[1] as usize], v[c[2] as usize]];
                    l.extend([(a + b) * 0.5, (b + c) * 0.5, (c + a) * 0.5, (a + b + c) / 3.0]);
                }
            }
            l.extend(v);
        }
    }
    l
}
impl Fit {
    fn of(pet: &str, n: &Gd<Node3D>, fur: f32) -> Option<Fit> {
        let sk = crate::pet::find_kid::<Skeleton3D>(&n.clone().upcast::<Node>());
        let hold = n.get_node_or_null("M").and_then(|m| m.try_cast::<Node3D>().ok());
        let pts = points(n, sk.is_none());
        let h = pts.iter().map(|p| p.y).fold(0.0, f32::max);
        let f = Fit { pts, sk, hold, bones: ["neck", "chest", "head"], neck: v3(0.0, 0.302, 0.168), axis: v3(0.0, 0.57, 0.82), far: 0.072, back: (v3(0.0, 0.21, 0.1), v3(0.0, 0.21, -0.075)), head: v3(0.0, 0.383, 0.238), s: 0.055, fur, turn: 0.0 };
        Some(match pet {
            "cat" => f,
            "pup" => Fit { bones: ["Neck2", "Torso2", "Head"], neck: v3(0.0, 1.93, 1.5), axis: v3(0.0, 0.32, 0.95), far: 0.62, back: (v3(0.0, 1.75, 0.75), v3(0.0, 1.75, -0.65)), head: v3(0.0, 2.52, 1.98), s: 0.4, ..f },
            "jay" => Fit { neck: v3(-0.08, 0.655, 0.165) * h, axis: v3(0.0, 1.0, 0.05), far: 0.115 * h, back: (v3(-0.085, 0.56, 0.05) * h, v3(-0.1, 0.4, -0.05) * h), head: v3(-0.05, 0.84, 0.16) * h, s: 0.06 * h, turn: 72.0, ..f },
            "chick" => Fit { neck: v3(-0.095, 0.755, 0.24) * h, axis: v3(0.0, 0.88, 0.45), far: 0.24 * h, back: (v3(-0.1, 0.72, 0.06) * h, v3(-0.1, 0.5, -0.12) * h), head: v3(-0.09, 0.985, 0.3) * h, s: 0.095 * h, ..f },
            _ => return None,
        })
    }
    fn frame(&self, axis: Vector3) -> (Vector3, Vector3, Vector3) {
        let a = axis.normalized();
        let up = if a.y.abs() > 0.8 { Vector3::BACK } else { Vector3::UP };
        // «верх» смуги: для шиї птаха це груди, для лежачого тіла хребет
        let u = (up - a * up.dot(a)).normalized();
        (a, u, u.cross(a).normalized())
    }
    /// Радіуси тіла довкола осі в цьому перерізі.
    fn ring(&self, c: Vector3, axis: Vector3, thick: f32, far: f32) -> Vec<f32> {
        const N: usize = 36;
        let (a, u, s) = self.frame(axis);
        let mut r = vec![0.0f32; N];
        for p in &self.pts {
            let d = *p - c;
            if d.dot(a).abs() > thick {
                continue;
            }
            let (x, y) = (d.dot(s), d.dot(u));
            let q = x.hypot(y);
            if q > far {
                continue;
            }
            let k = ((x.atan2(y) / TAU).rem_euclid(1.0) * N as f32) as usize % N;
            r[k] = r[k].max(q);
        }
        let mean = r.iter().filter(|x| **x > 0.0).sum::<f32>() / r.iter().filter(|x| **x > 0.0).count().max(1) as f32;
        for _ in 0..N {
            for k in 0..N {
                if r[k] == 0.0 {
                    r[k] = r[(k + 1) % N].max(r[(k + N - 1) % N]);
                }
            }
        }
        let r: Vec<f32> = r.iter().map(|x| if *x == 0.0 { mean } else { *x }).collect();
        (0..N).map(|k| (0..5).map(|d| r[(k + N + d - 2) % N]).sum::<f32>() / 5.0).map(|x| x.max(mean * 0.75) + self.fur).collect()
    }
    fn at(&self, c: Vector3, axis: Vector3, r: &[f32], deg: f32, out: f32) -> Vector3 {
        let (_, u, s) = self.frame(axis);
        let n = r.len() as f32;
        let k = (deg / 360.0).rem_euclid(1.0) * n - 0.5;
        let q = |i: f32| r[i.rem_euclid(n) as usize];
        let d = lerp(q(k.floor()), q(k.floor() + 1.0), k - k.floor()) + out;
        c + u * (rad(deg).cos() * d) + s * (rad(deg).sin() * d)
    }
    /// Смуга довкола тіла: перерізи `(зсув уздовж осі, випин)`.
    fn band(&self, c: Vector3, axis: Vector3, r: &[f32], cut: &[(f32, f32)], m: &M) -> Gd<Node3D> {
        let a = axis.normalized();
        let mut st = SurfaceTool::new_gd();
        st.begin(PrimitiveType::TRIANGLES);
        const N: i32 = 72;
        for k in 0..=N {
            for (y, o) in cut {
                st.add_vertex(self.at(c, axis, r, k as f32 * 360.0 / N as f32, *o) + a * *y);
            }
        }
        net(&mut st, N, cut.len() as i32);
        done(st, m)
    }
    /// Тканина вздовж спини від `from` до `to`, звисає на `wide` градусів у кожен бік.
    fn cloth(&self, from: Vector3, to: Vector3, wide: (f32, f32), out: f32, hem: impl Fn(f32, f32) -> f32, m: &M) -> Gd<Node3D> {
        let axis = to - from;
        let (nz, nx) = (12, 24);
        let mut st = SurfaceTool::new_gd();
        st.begin(PrimitiveType::TRIANGLES);
        for z in 0..=nz {
            let f = z as f32 / nz as f32;
            let c = from.lerp(to, f);
            let r = self.ring(c, axis, axis.length() * 0.07, self.s * 4.0);
            let w = lerp(wide.0, wide.1, f);
            for x in 0..=nx {
                let a = (x as f32 / nx as f32 - 0.5) * 2.0;
                // до краю тканина трохи відстає від тіла й хвилюється
                let fold = out * (1.0 + 1.6 * a.abs() * f) + self.s * 0.05 * f * (a * 14.0).sin() * a.abs();
                st.add_vertex(self.at(c, axis, &r, a * w, fold) + axis * hem(a, f));
            }
        }
        net(&mut st, nz, nx + 1);
        done(st, m)
    }
    /// Кріпить вузол: 0 шия, 1 спина, 2 голова.
    fn hang(&mut self, part: usize, n: &Gd<Node3D>) {
        if part == 2 && self.turn != 0.0 {
            n.clone().rotate_y(rad(self.turn));
        }
        match (&mut self.sk, &mut self.hold) {
            (Some(sk), _) => {
                let (mut a, inv) = crate::tack::bind(sk, self.bones[part]);
                let t = inv * n.get_transform();
                n.clone().set_transform(t);
                a.add_child(n);
            },
            (_, Some(h)) => h.add_child(n),
            _ => n.clone().queue_free(),
        }
    }
}
fn net(st: &mut Gd<SurfaceTool>, rows: i32, w: i32) {
    for k in 0..rows {
        for c in 0..w - 1 {
            let i = k * w + c;
            for q in [i, i + 1, i + w, i + 1, i + w + 1, i + w] {
                st.add_index(q);
            }
        }
    }
}
fn done(mut st: Gd<SurfaceTool>, m: &M) -> Gd<Node3D> {
    st.generate_normals();
    let mut m = m.clone();
    m.set_cull_mode(base_material_3d::CullMode::DISABLED);
    st.set_material(&m);
    mi(&st.commit().unwrap()).upcast()
}
/// Осі, де z дивиться вздовж `d`.
fn aim(d: Vector3) -> Basis {
    let x = Vector3::UP.cross(d).normalized_or_zero();
    Basis::from_cols(x, d.cross(x), d)
}
fn torus(r: f32, t: f32, m: &M) -> Gd<Mesh> {
    let mut c = TorusMesh::new_gd();
    c.set_inner_radius(r - t);
    c.set_outer_radius(r + t);
    c.set_rings(28);
    c.set_ring_segments(10);
    c.set_material(m);
    c.upcast()
}
fn spike(a: Vector3, b: Vector3, r: f32, m: &M) -> Gd<MeshInstance3D> {
    let mut o = rod(a, b, r, m);
    let mut c: Gd<CylinderMesh> = o.get_mesh().unwrap().cast();
    c.set_top_radius(r * 0.06);
    o.set_mesh(&c);
    o
}
fn blob(p: Vector3, r: f32, s: Vector3, m: &M) -> Gd<MeshInstance3D> {
    let mut o = mi_at(&ball(r, m), p);
    o.set_scale(s);
    o
}
fn gold() -> M {
    mat(rgb(0.9, 0.66, 0.26), 0.28, 0.85, 0.0)
}
fn steel() -> M {
    mat(rgb(0.62, 0.65, 0.7), 0.32, 0.8, 0.0)
}
fn leather() -> M {
    mat(rgb(0.33, 0.17, 0.09), 0.7, 0.0, 0.0)
}
fn wool(c: Color) -> M {
    mat(c, 0.95, 0.0, 0.0)
}
/// Дзвіночок, що звисає з точки `p`.
fn bell(n: &mut Gd<Node3D>, p: Vector3, r: f32, m: &M) {
    let mut c = CylinderMesh::new_gd();
    c.set_top_radius(r * 0.42);
    c.set_bottom_radius(r);
    c.set_height(r * 1.5);
    c.set_material(m);
    n.add_child(&mi_at(&c, p - v3(0.0, r * 0.9, 0.0)));
    n.add_child(&blob(p - v3(0.0, r * 0.15, 0.0), r * 0.43, Vector3::ONE, m));
    n.add_child(&mi_at(&torus(r, r * 0.13, m), p - v3(0.0, r * 1.65, 0.0)));
    n.add_child(&blob(p - v3(0.0, r * 1.85, 0.0), r * 0.3, Vector3::ONE, &steel()));
}
/// Хутро: пасма від поверхні смуги.
fn fluff(f: &Fit, c: Vector3, axis: Vector3, r: &[f32], half: f32, long: f32, m: &M) -> Gd<Node3D> {
    let mut d = 77u32;
    let mut q = || {
        d = d.wrapping_mul(1664525).wrapping_add(1013904223);
        (d >> 8) as f32 / 16777216.0
    };
    let a = axis.normalized();
    let mut st = SurfaceTool::new_gd();
    st.begin(PrimitiveType::TRIANGLES);
    for _ in 0..3600 {
        let deg = q() * 360.0;
        let along = (q() - 0.5) * 2.0;
        let o = f.at(c, axis, r, deg, long * (0.35 - 1.1 * q() * q())) + a * (along * half);
        let out = (o - c - a * (o - c).dot(a)).normalized();
        let dir = (out + a * along * 0.9 + v3(0.0, -0.35, 0.0)).normalized();
        let tip = o + dir * long * (0.6 + 0.7 * q()) + v3(q() - 0.5, q() - 0.5, q() - 0.5) * long * 0.5;
        let side = dir.cross(a).normalized_or_zero() * long * 0.09;
        for v in [o - side, o + side, tip] {
            st.set_normal(out);
            st.add_vertex(v);
        }
    }
    let mut m = m.clone();
    m.set_cull_mode(base_material_3d::CullMode::DISABLED);
    st.set_material(&m);
    mi(&st.commit().unwrap()).upcast()
}
/// Іскри, іній або попіл, що здіймаються з вузла.
fn motes(c: Color, n: i32, size: f32, spread: Vector3, up: f32, life: f64, glow: f32) -> Gd<CpuParticles3D> {
    let mut x = CpuParticles3D::new_alloc();
    x.set_amount(n);
    x.set_lifetime(life);
    x.set_use_local_coordinates(false);
    x.set_emission_shape(cpu_particles_3d::EmissionShape::BOX);
    x.set_emission_box_extents(spread);
    x.set_direction(Vector3::UP);
    x.set_spread(35.0);
    x.set_gravity(v3(0.0, up * 0.6, 0.0));
    x.set_param_min(cpu_particles_3d::Parameter::INITIAL_LINEAR_VELOCITY, up.abs() * 0.4);
    x.set_param_max(cpu_particles_3d::Parameter::INITIAL_LINEAR_VELOCITY, up.abs());
    x.set_param_min(cpu_particles_3d::Parameter::SCALE, 0.4);
    x.set_param_max(cpu_particles_3d::Parameter::SCALE, 1.0);
    let mut fade = Curve::new_gd();
    fade.add_point(v2(0.0, 1.0));
    fade.add_point(v2(1.0, 0.0));
    x.set_param_curve(cpu_particles_3d::Parameter::SCALE, &fade);
    let mut b = ball(size, &mat(c, 0.6, 0.0, glow));
    b.set_radial_segments(6);
    b.set_rings(3);
    x.set_mesh(&b);
    x.set_cast_shadows_setting(geometry_instance_3d::ShadowCastingSetting::OFF);
    x
}

/// Одягає на готову постать усе, що обрано для цього звіра; `lv` додає те, що дає рівень.
pub fn dress(pet: &str, n: &Gd<Node3D>, lv: i32, fur: f32) {
    let l = on_pet(pet);
    if l.is_empty() && lv < 3 {
        return;
    }
    let Some(mut f) = Fit::of(pet, n, fur) else { return };
    let has = |k: &str| l.iter().any(|q| *q == *k);
    let neck = l.iter().any(|q| piece(q).2 == "neck");
    let head = l.iter().any(|q| piece(q).2 == "head");
    // простий нашийник за рівень, доки нема кращого; із золотом на двадцятому
    if !neck && lv >= 3 && pet != "jay" {
        let m = if lv >= 20 { gold() } else { leather() };
        collar(&mut f, 0.17, &m);
    }
    if !head && lv >= 28 {
        circlet(&mut f);
    }
    for i in &l {
        put(&mut f, i.s());
    }
    let _ = has;
}
/// Нашийник шириною `w` від півширини голови.
fn collar(f: &mut Fit, w: f32, m: &M) -> Vec<f32> {
    let (s, c, a) = (f.s, f.neck, f.axis);
    let r = f.ring(c, a, s * 0.3, f.far);
    let h = s * w;
    let n = f.band(c, a, &r, &[(-h, 0.0), (-h * 0.8, s * 0.07), (h * 0.8, s * 0.07), (h, 0.0)], m);
    f.hang(0, &n);
    r
}
fn circlet(f: &mut Fit) {
    let (s, h) = (f.s, f.head);
    let mut n = node3();
    n.set_position(h);
    let m = gold();
    for j in -3..=3 {
        let a = j as f32 * 0.42;
        let p = v3(a.sin() * s * 0.85, s * 0.02 - s * 0.28 * a.abs(), a.cos() * s * 0.5);
        n.add_child(&spike(p, p + v3(a.sin() * s * 0.15, s * (0.42 - 0.1 * a.abs()), 0.0), s * 0.055, &m));
    }
    f.hang(2, &n);
}
/// Де спереду на нашийнику висить оздоба.
fn front(f: &Fit, r: &[f32], out: f32) -> Vector3 {
    let deg = if f.axis.normalized().y > 0.8 { 0.0 } else { 180.0 };
    f.at(f.neck, f.axis, r, deg, out)
}
fn put(f: &mut Fit, id: &str) {
    let s = f.s;
    let one = Vector3::ONE;
    let (nc, ax) = (f.neck, f.axis);
    let mut n = node3();
    match id {
        // ---------- Кеп ----------
        "c_bell" => {
            let r = collar(f, 0.17, &mat(rgb(0.55, 0.1, 0.07), 0.65, 0.0, 0.0));
            let p = front(f, &r, s * 0.12);
            bell(&mut n, p, s * 0.27, &gold());
            f.hang(0, &n);
        }
        "c_rune" => {
            let r = collar(f, 0.24, &mat(rgb(0.16, 0.18, 0.24), 0.4, 0.6, 0.0));
            let glow = mat(rgb(0.3, 0.72, 1.0), 0.3, 0.0, 2.0);
            for k in 0..12 {
                let deg = k as f32 * 30.0;
                let (p, q) = (f.at(nc, ax, &r, deg, s * 0.085), f.at(nc, ax, &r, deg + 9.0, s * 0.085));
                let a = ax.normalized() * s * 0.13;
                n.add_child(&rod(p - a, p + a, s * 0.028, &glow));
                n.add_child(&rod(p + a * if k % 2 == 0 { 1.0 } else { -1.0 }, q, s * 0.028, &glow));
            }
            f.hang(0, &n);
        }
        "c_fur" => {
            let r = f.ring(nc, ax, s * 0.35, f.far * 0.85);
            let q = fluff(f, nc, ax, &r, s * 0.34, s * 0.42, &wool(rgb(0.9, 0.92, 0.96)));
            f.hang(0, &q);
            let p = front(f, &r, s * 0.42);
            n.add_child(&blob(p, s * 0.14, one, &mat(rgb(0.5, 0.8, 1.0), 0.15, 0.0, 0.5)));
            f.hang(0, &n);
        }
        "c_cape" => {
            let (a, b) = f.back;
            let a = a + v3(0.0, 0.0, s * 0.5);
            let q = f.cloth(a, b, (72.0, 96.0), s * 0.1, |x, z| 0.1 * z * (x * 9.0).cos(), &wool(rgb(0.62, 0.07, 0.06)));
            f.hang(1, &q);
            // золота облямівка по краю і застібка
            let r = f.ring(b, b - a, (b - a).length() * 0.07, s * 4.0);
            for k in -12..12 {
                let g = |k: i32| f.at(b, b - a, &r, k as f32 * 8.0, s * (0.1 + 0.16 * (k as f32 / 12.0).abs())) + (b - a) * (0.1 * (k as f32 / 12.0 * 9.0).cos());
                n.add_child(&rod(g(k), g(k + 1), s * 0.045, &gold()));
            }
            f.hang(1, &n);
            collar(f, 0.12, &gold());
        }
        "c_bag" => {
            let c = v3(0.0, f.back.0.y, 0.045);
            let tilt = v3(0.25, 0.35, 1.0);
            let r = f.ring(c, tilt, s * 0.28, s * 1.95);
            let q = f.band(c, tilt, &r, &[(-s * 0.13, 0.0), (-s * 0.1, s * 0.06), (s * 0.1, s * 0.06), (s * 0.13, 0.0)], &leather());
            f.hang(1, &q);
            let p = f.at(c, tilt, &r, 100.0, s * 0.32);
            n.add_child(&blob(p, s * 0.66, v3(0.55, 0.85, 1.05), &mat(rgb(0.5, 0.32, 0.17), 0.8, 0.0, 0.0)));
            n.add_child(&blob(p + v3(p.x.signum() * s * 0.08, s * 0.2, 0.0), s * 0.62, v3(0.57, 0.5, 1.1), &leather()));
            n.add_child(&blob(p + v3(p.x.signum() * s * 0.4, s * 0.02, 0.0), s * 0.1, one, &gold()));
            // хвіст риби стирчить
            n.add_child(&blob(p + v3(0.0, s * 0.55, s * 0.2), s * 0.16, v3(0.3, 1.5, 0.8), &steel()));
            f.hang(1, &n);
        }
        "c_hood" => {
            let dark = wool(rgb(0.07, 0.075, 0.13));
            let (a, b) = f.back;
            let a = a + v3(0.0, 0.0, s * 0.5);
            let q = f.cloth(a, b - v3(0.0, 0.0, s * 0.4), (80.0, 100.0), s * 0.1, |x, z| 0.12 * z * (x * 5.0).cos().abs(), &dark);
            f.hang(1, &q);
            let r = f.ring(nc, ax, s * 0.35, f.far);
            let q = f.band(nc, ax, &r, &[(-s * 0.55, s * 0.24), (-s * 0.2, s * 0.13), (s * 0.3, s * 0.1), (s * 0.45, s * 0.02)], &dark);
            f.hang(0, &q);
            // каптур: половина кулі за вухами з гострим кінчиком
            n.set_position(f.head);
            n.add_child(&blob(v3(0.0, -s * 0.42, -s * 0.62), s * 1.0, v3(1.12, 1.05, 0.85), &dark));
            n.add_child(&spike(v3(0.0, 0.0, -s * 1.0), v3(0.0, s * 0.25, -s * 1.95), s * 0.5, &dark));
            f.hang(2, &n);
            let mut k = node3();
            k.add_child(&blob(front(f, &r, s * 0.18), s * 0.15, one, &mat(rgb(0.6, 0.65, 0.95), 0.2, 0.3, 1.0)));
            f.hang(0, &k);
        }
        "c_helm" => {
            n.set_position(f.head);
            let m = steel();
            n.add_child(&blob(v3(0.0, -s * 0.2, -s * 0.02), s * 0.62, v3(1.05, 0.85, 1.05), &m));
            let mut t = mi_at(&torus(s * 0.62, s * 0.06, &gold()), v3(0.0, -s * 0.16, -s * 0.02));
            t.set_rotation_degrees(v3(8.0, 0.0, 0.0));
            n.add_child(&t);
            n.add_child(&rod(v3(0.0, s * 0.28, 0.0), v3(0.0, s * 0.5, 0.0), s * 0.07, &gold()));
            // пір'їна: плаский вигнутий лист із борідками
            let q = |t: f32| v3(0.0, s * (0.5 + 1.25 * t - 0.35 * t * t), -s * (0.05 + 1.0 * t * t));
            for k in 0..14 {
                let t = k as f32 / 13.0;
                let c = wool(rgb(0.95, 0.93 - 0.6 * t * t, 0.86 - 0.66 * t * t));
                let w = s * 0.36 * (t * 2.75 + 0.25).sin().max(0.12);
                for o in [-1.0f32, 1.0] {
                    n.add_child(&spike(q(t), q(t) + v3(o * w * 0.5, w * 0.55, -w * 0.9), s * 0.09, &c));
                    n.add_child(&spike(q(t), q(t) + v3(o * w * 0.25, w * 1.0, w * 0.1), s * 0.08, &c));
                }
                n.add_child(&rod(q(t), q((k + 1) as f32 / 13.0), s * 0.03, &wool(rgb(0.95, 0.9, 0.8))));
            }
            f.hang(2, &n);
        }
        "c_wreath" => {
            n.set_position(f.head + v3(0.0, -s * 0.32, -s * 0.02));
            n.set_scale(Vector3::ONE * 0.86);
            let leaf = wool(rgb(0.2, 0.42, 0.13));
            let cols = [rgb(0.95, 0.95, 0.92), rgb(0.9, 0.16, 0.12), rgb(0.25, 0.4, 0.95), rgb(0.98, 0.78, 0.15)];
            let mut t = mi_at(&torus(s * 0.86, s * 0.1, &leaf), Vector3::ZERO);
            t.set_scale(v3(1.0, 1.0, 0.8));
            n.add_child(&t);
            for k in 0..11 {
                let a = TAU * k as f32 / 11.0;
                let p = v3(a.sin() * s * 0.9, s * 0.08, a.cos() * s * 0.74);
                let c = wool(cols[k % 4]);
                for j in 0..5 {
                    let b = TAU * j as f32 / 5.0;
                    n.add_child(&blob(p + v3(b.sin() * s * 0.1, s * 0.05, b.cos() * s * 0.1), s * 0.09, v3(1.0, 0.6, 1.0), &c));
                }
                n.add_child(&blob(p + v3(0.0, s * 0.09, 0.0), s * 0.06, one, &wool(rgb(0.95, 0.7, 0.1))));
                let q = p * 1.08 + v3(0.0, -s * 0.04, 0.0);
                n.add_child(&blob(q, s * 0.16, v3(0.5, 0.25, 1.2), &leaf));
            }
            f.hang(2, &n);
        }
        "c_kuban" => {
            n.set_position(f.head);
            let mut hat = CylinderMesh::new_gd();
            hat.set_top_radius(s * 0.72);
            hat.set_bottom_radius(s * 0.62);
            hat.set_height(s * 0.62);
            hat.set_material(&wool(rgb(0.09, 0.08, 0.08)));
            n.add_child(&mi_at(&hat, v3(0.0, s * 0.18, -s * 0.05)));
            for k in 0..46 {
                let a = k as f32 * 2.4;
                n.add_child(&blob(v3(a.sin() * s * 0.68, s * (-0.08 + 0.5 * ((k * 7) % 10) as f32 / 9.0), a.cos() * s * 0.68 - s * 0.05), s * 0.12, one, &wool(rgb(0.11, 0.1, 0.1))));
            }
            n.add_child(&blob(v3(0.0, s * 0.5, -s * 0.05), s * 0.66, v3(1.0, 0.22, 1.0), &wool(rgb(0.68, 0.08, 0.07))));
            n.add_child(&rod(v3(-s * 0.5, s * 0.63, -s * 0.05), v3(s * 0.5, s * 0.63, -s * 0.05), s * 0.03, &gold()));
            n.add_child(&rod(v3(0.0, s * 0.63, -s * 0.55), v3(0.0, s * 0.63, s * 0.45), s * 0.03, &gold()));
            // вуса під носом
            let nose = v3(0.0, 0.314, 0.303) - f.head;
            for q in [-1.0f32, 1.0] {
                let p = |t: f32| nose + v3(q * s * t, -s * (0.1 + 0.26 * (t * 2.2).sin().max(0.0)) + s * 0.34 * (t - 0.55).max(0.0) * 1.6, -s * 0.3 * t);
                for k in 0..7 {
                    let t = k as f32 / 7.0;
                    n.add_child(&rod(p(t * 1.05), p((k + 1) as f32 / 7.0 * 1.05), s * 0.13 * (1.0 - t * 0.85), &wool(rgb(0.2, 0.11, 0.06))));
                }
            }
            f.hang(2, &n);
        }
        "c_crown" => {
            n.set_position(f.head + v3(0.0, s * 0.02, -s * 0.05));
            let m = gold();
            let mut b = CylinderMesh::new_gd();
            b.set_top_radius(s * 0.62);
            b.set_bottom_radius(s * 0.56);
            b.set_height(s * 0.26);
            b.set_cap_top(false);
            b.set_cap_bottom(false);
            let mut both = m.clone();
            both.set_cull_mode(base_material_3d::CullMode::DISABLED);
            b.set_material(&both);
            n.add_child(&mi(&b));
            for k in 0..7 {
                let a = TAU * k as f32 / 7.0;
                let p = v3(a.sin() * s * 0.6, s * 0.1, a.cos() * s * 0.6);
                n.add_child(&spike(p, p * 1.12 + v3(0.0, s * 0.42, 0.0), s * 0.13, &m));
                n.add_child(&blob(p * 1.12 + v3(0.0, s * 0.45, 0.0), s * 0.07, one, &m));
                n.add_child(&blob(v3(p.x * 1.03, 0.0, p.z * 1.03), s * 0.085, one, &mat(if k % 2 == 0 { rgb(0.8, 0.05, 0.1) } else { rgb(0.1, 0.3, 0.9) }, 0.15, 0.0, 0.4)));
            }
            f.hang(2, &n);
        }
        // ---------- Жарка ----------
        "j_beads" => {
            let r = f.ring(nc, ax, s * 0.3, f.far);
            for k in 0..15 {
                let big = 1.0 + 0.6 * (k as f32 * 24.0 / 57.3).cos().max(0.0);
                let p = f.at(nc, ax, &r, k as f32 * 24.0, s * (0.4 + 0.25 * big)) - v3(0.0, s * 0.2 * big, 0.0);
                n.add_child(&blob(p, s * 0.13 * big, one, &mat(rgb(1.0, 0.36 + 0.02 * k as f32, 0.07), 0.25, 0.0, 1.5)));
            }
            f.hang(0, &n);
        }
        "j_scarf" => {
            let r = f.ring(nc, ax, s * 0.4, f.far);
            let cols = [rgb(0.2, 0.42, 0.62), rgb(0.93, 0.9, 0.82), rgb(0.2, 0.42, 0.62)];
            for (k, c) in cols.iter().enumerate() {
                let o = s * (k as f32 - 1.0) * 0.27;
                let q = f.band(nc + ax.normalized() * o, ax, &r, &[(-s * 0.15, s * 0.02), (-s * 0.09, s * 0.17), (s * 0.09, s * 0.17), (s * 0.15, s * 0.02)], &wool(*c));
                f.hang(0, &q);
            }
            let p = front(f, &r, s * 0.2);
            for (dx, long) in [(-0.16, 1.5), (0.2, 1.15)] {
                for j in 0..5 {
                    n.add_child(&mi_at(&boxed(v3(s * 0.34, s * long / 5.0, s * 0.09), &wool(cols[j % 2])), p + v3(s * dx, -s * long * (j as f32 + 0.6) / 5.0, s * long * 0.13 * (j as f32 + 0.8))));
                }
                for j in -2..=2 {
                    let q = p + v3(s * (dx + 0.07 * j as f32), -s * long * 1.05, s * long * 0.75);
                    n.add_child(&rod(q, q - v3(0.0, s * 0.18, 0.0), s * 0.02, &wool(cols[0])));
                }
            }
            f.hang(0, &n);
        }
        "j_tails" => {
            let (a, _) = f.back;
            let r = f.ring(nc, ax, s * 0.3, f.far);
            let q = f.band(nc, ax, &r, &[(-s * 0.1, 0.0), (0.0, s * 0.1), (s * 0.1, 0.0)], &gold());
            f.hang(0, &q);
            for (k, c) in [rgb(0.95, 0.2, 0.08), rgb(1.0, 0.6, 0.12), rgb(0.98, 0.86, 0.4), rgb(1.0, 0.42, 0.1)].into_iter().enumerate() {
                let x = (k as f32 - 1.5) * 0.42;
                let mut st = SurfaceTool::new_gd();
                st.begin(PrimitiveType::TRIANGLES);
                let long = 7.0 + (k % 2) as f32 * 1.6;
                for z in 0..=20 {
                    let t = z as f32 / 20.0;
                    let p = a + v3(s * x * (1.0 + 1.5 * t), s * (0.9 - 3.2 * t * t + 0.35 * (t * 9.0 + k as f32).sin()), -s * long * t);
                    let w = s * 0.26 * (1.0 - t * 0.75);
                    st.add_vertex(p - v3(w, 0.0, 0.0));
                    st.add_vertex(p + v3(w, s * 0.08, 0.0));
                }
                net(&mut st, 20, 2);
                n.add_child(&done(st, &mat(c, 0.45, 0.0, 0.25)));
            }
            f.hang(1, &n);
        }
        "j_tiara" => {
            n.set_scale(Vector3::ONE * 1.25);
            n.set_position(f.head - v3(0.0, s * 0.1, 0.0));
            let mut t = mi(&torus(s * 0.62, s * 0.06, &gold()));
            t.set_rotation_degrees(v3(18.0, 0.0, 0.0));
            n.add_child(&t);
            for j in -2..=2 {
                let a = j as f32 * 0.5;
                let p = v3(a.sin() * s * 0.62, s * -0.12, a.cos() * s * 0.62);
                let h = 0.95 - 0.2 * (j as f32).abs();
                n.add_child(&spike(p, p + v3(a.sin() * s * 0.16, s * h, 0.0), s * 0.15, &mat(rgb(1.0, 0.45, 0.08), 0.3, 0.0, 1.4)));
                n.add_child(&spike(p + v3(0.0, 0.0, s * 0.06), p + v3(a.sin() * s * 0.1, s * h * 0.6, s * 0.06), s * 0.09, &mat(rgb(1.0, 0.88, 0.4), 0.3, 0.0, 2.0)));
            }
            f.hang(2, &n);
        }
        "j_gog" => {
            n.set_scale(Vector3::ONE * 1.15);
            n.set_position(f.head + v3(0.0, -s * 0.2, s * 0.12));
            let brass = mat(rgb(0.72, 0.48, 0.22), 0.3, 0.8, 0.0);
            let mut t = mi(&torus(s * 0.86, s * 0.09, &leather()));
            t.set_rotation_degrees(v3(6.0, 0.0, 0.0));
            n.add_child(&t);
            for q in [-1.0f32, 1.0] {
                let mut e = node3();
                e.set_position(v3(q * s * 0.42, s * 0.12, s * 0.78));
                e.set_rotation_degrees(v3(78.0, q * 24.0, 0.0));
                e.add_child(&mi(&torus(s * 0.31, s * 0.09, &brass)));
                e.add_child(&blob(Vector3::ZERO, s * 0.28, v3(1.0, 0.35, 1.0), &mat(if q > 0.0 { rgb(0.25, 0.75, 0.8) } else { rgb(0.95, 0.6, 0.2) }, 0.08, 0.2, 0.5)));
                n.add_child(&e);
            }
            f.hang(2, &n);
        }
        // ---------- Сірко ----------
        "w_spike" => {
            let r = collar(f, 0.3, &mat(rgb(0.1, 0.09, 0.09), 0.55, 0.1, 0.0));
            let a = ax.normalized();
            for k in 0..16 {
                let deg = k as f32 * 22.5;
                for o in [-1.0f32, 1.0] {
                    let p = f.at(nc, ax, &r, deg + o * 5.0, s * 0.05) + a * (o * s * 0.13);
                    let q = f.at(nc, ax, &r, deg + o * 5.0, s * 0.42) + a * (o * s * 0.17);
                    n.add_child(&spike(p, q, s * 0.085, &steel()));
                }
            }
            f.hang(0, &n);
        }
        "w_band" => {
            let r = f.ring(nc, ax, s * 0.35, f.far);
            let white = wool(rgb(0.93, 0.9, 0.84));
            let q = f.band(nc, ax, &r, &[(-s * 0.34, s * 0.02), (-s * 0.22, s * 0.12), (s * 0.22, s * 0.12), (s * 0.34, s * 0.02)], &white);
            f.hang(0, &q);
            // ріг хустки на грудях
            let a = ax.normalized();
            let mut st = SurfaceTool::new_gd();
            st.begin(PrimitiveType::TRIANGLES);
            let edge = |t: f32, k: f32| f.at(nc, ax, &r, 180.0 + k * 62.0 * (1.0 - t), s * 0.14) - a * (s * (0.2 + 1.15 * t)) - v3(0.0, s * 0.35 * t, 0.0);
            for z in 0..=10 {
                for x in 0..=10 {
                    st.add_vertex(edge(z as f32 / 10.0, x as f32 / 5.0 - 1.0));
                }
            }
            net(&mut st, 10, 11);
            n.add_child(&done(st, &white));
            // хрестики вишивки
            for k in 0..22 {
                let c = wool(if k % 3 == 0 { rgb(0.08, 0.07, 0.07) } else { rgb(0.75, 0.07, 0.07) });
                let p = f.at(nc, ax, &r, k as f32 * 360.0 / 22.0, s * 0.14);
                let q = f.at(nc, ax, &r, k as f32 * 360.0 / 22.0 + 7.0, s * 0.14);
                n.add_child(&rod(p - a * s * 0.09, q + a * s * 0.09, s * 0.03, &c));
                n.add_child(&rod(p + a * s * 0.09, q - a * s * 0.09, s * 0.03, &c));
            }
            for (t, x) in [(0.25, -0.5), (0.25, 0.0), (0.25, 0.5), (0.5, -0.4), (0.5, 0.4), (0.62, 0.0)] {
                let p = edge(t, x) + v3(0.0, 0.0, s * 0.03);
                for q in [-1.0f32, 1.0] {
                    n.add_child(&rod(p + v3(-s * 0.1, -s * 0.1 * q, 0.0), p + v3(s * 0.1, s * 0.1 * q, 0.0), s * 0.03, &wool(rgb(0.75, 0.07, 0.07))));
                }
            }
            f.hang(0, &n);
        }
        "w_bags" => {
            let (a, b) = f.back;
            let c = a.lerp(b, 0.42);
            for q in [-0.28f32, 0.28] {
                let k = c + v3(0.0, 0.0, q * s * 2.4);
                let r = f.ring(k, Vector3::BACK, s * 0.35, s * 4.0);
                let t = f.band(k, Vector3::BACK, &r, &[(-s * 0.13, 0.0), (-s * 0.1, s * 0.07), (s * 0.1, s * 0.07), (s * 0.13, 0.0)], &leather());
                f.hang(1, &t);
            }
            let q = f.cloth(c + v3(0.0, 0.0, s * 1.1), c - v3(0.0, 0.0, s * 1.1), (52.0, 52.0), s * 0.22, |_, _| 0.0, &wool(rgb(0.25, 0.3, 0.16)));
            f.hang(1, &q);
            let r = f.ring(c, Vector3::BACK, s * 0.4, s * 4.0);
            for deg in [82.0f32, -82.0] {
                let p = f.at(c, Vector3::BACK, &r, deg, s * 0.42);
                let o = p.x.signum();
                n.add_child(&mi_at(&boxed(v3(s * 0.55, s * 1.15, s * 1.5), &mat(rgb(0.48, 0.3, 0.16), 0.8, 0.0, 0.0)), p));
                n.add_child(&mi_at(&boxed(v3(s * 0.62, s * 0.5, s * 1.58), &leather()), p + v3(0.0, s * 0.38, 0.0)));
                for z in [-0.4f32, 0.4] {
                    n.add_child(&mi_at(&boxed(v3(s * 0.06, s * 0.6, s * 0.14), &leather()), p + v3(o * s * 0.33, s * 0.05, z * s)));
                    n.add_child(&blob(p + v3(o * s * 0.36, -s * 0.1, z * s), s * 0.09, one, &gold()));
                }
            }
            // згорнута ковдра зверху
            let top = f.at(c, Vector3::BACK, &r, 0.0, s * 0.42);
            n.add_child(&rod(top - v3(s * 0.75, 0.0, 0.0), top + v3(s * 0.75, 0.0, 0.0), s * 0.3, &wool(rgb(0.5, 0.16, 0.12))));
            f.hang(1, &n);
        }
        "w_bone" => {
            let (a, b) = f.back;
            let m = mat(rgb(0.88, 0.83, 0.7), 0.55, 0.0, 0.0);
            let mut top = vec![];
            for k in 0..6 {
                let c = a.lerp(b, k as f32 / 5.0);
                let r = f.ring(c, Vector3::BACK, s * 0.35, s * 4.0);
                top.push(f.at(c, Vector3::BACK, &r, 0.0, s * 0.12));
                let long = 118.0 - 7.0 * k as f32;
                for q in [-1.0f32, 1.0] {
                    let p = |t: f32| f.at(c, Vector3::BACK, &r, q * t * long, s * (0.1 + 0.07 * (t * PI).sin())) + v3(0.0, 0.0, s * 0.35 * t);
                    for j in 0..9 {
                        n.add_child(&rod(p(j as f32 / 9.0), p((j + 1) as f32 / 9.0), s * 0.1 * (1.0 - 0.6 * j as f32 / 9.0), &m));
                    }
                }
            }
            for (i, w) in top.windows(2).enumerate() {
                n.add_child(&rod(w[0], w[1], s * 0.12, &m));
                let c = (w[0] + w[1]) * 0.5;
                n.add_child(&spike(c, c + v3(0.0, s * (0.62 - 0.05 * i as f32), -s * 0.22), s * 0.13, &m));
            }
            f.hang(1, &n);
        }
        "w_helm" => {
            n.set_position(f.head);
            let m = steel();
            // налобник, що сходить на морду, і дужки повз вуха
            n.add_child(&blob(v3(0.0, -s * 0.42, s * 0.12), s * 0.78, v3(0.95, 0.72, 0.95), &m));
            let mut p = mi_at(&boxed(v3(s * 0.42, s * 0.1, s * 1.15), &m), v3(0.0, -s * 0.42, s * 0.95));
            p.set_rotation_degrees(v3(26.0, 0.0, 0.0));
            n.add_child(&p);
            n.add_child(&spike(v3(0.0, s * 0.02, s * 0.1), v3(0.0, s * 0.75, -s * 0.1), s * 0.14, &gold()));
            let mut t = mi_at(&torus(s * 0.82, s * 0.07, &gold()), v3(0.0, -s * 0.5, s * 0.1));
            t.set_rotation_degrees(v3(14.0, 0.0, 0.0));
            n.add_child(&t);
            f.hang(2, &n);
        }
        // ---------- Кремінчик ----------
        "k_ring" => {
            let r = f.ring(nc, ax, s * 0.3, f.far);
            let big = r.iter().sum::<f32>() / r.len() as f32 + s * 0.95;
            let mut spin = node3();
            spin.set_position(nc);
            spin.set_rotation_degrees(v3(14.0, 0.0, 0.0));
            let mut hub = node3();
            let glow = mat(rgb(0.45, 0.95, 0.75), 0.25, 0.0, 1.8);
            let stone = mat(rgb(0.4, 0.42, 0.44), 0.9, 0.0, 0.0);
            for k in 0..3 {
                let a = TAU * k as f32 / 3.0;
                let p = v3(a.sin() * big, s * 0.2 * (k as f32 - 1.0), a.cos() * big);
                let mut b = mi_at(&boxed(v3(s * 0.36, s * 0.6, s * 0.2), &stone), p);
                b.set_rotation(v3(0.2, a, 0.25 * k as f32));
                b.set_scale(Vector3::ONE * 1.5);
                b.add_child(&mi_at(&boxed(v3(s * 0.07, s * 0.38, s * 0.03), &glow), v3(0.0, 0.0, s * 0.1)));
                for (y, d) in [(0.12, 1.0), (-0.02, if k == 1 { -1.0 } else { 1.0 })] {
                    let y: f32 = y;
                    b.add_child(&rod(v3(0.0, s * y, s * 0.105), v3(s * 0.11 * d, s * (y - 0.1), s * 0.105), s * 0.028, &glow));
                }
                hub.add_child(&b);
            }
            hub.add_child(&mi(&torus(big, s * 0.025, &glow)));
            spin.add_child(&hub);
            // кружляє вічно
            now_on(&hub, "tree_entered", {
                let h = hub.clone();
                move || {
                    {
                        let mut t = h.clone().create_tween();
                        t.set_loops();
                        t.tween_property(&h, "rotation:y", &TAU.to_variant(), 7.0).from(&0.0f32.to_variant());
                    }
                }
            });
            f.hang(0, &spin);
            n.queue_free();
        }
        "k_bell" => {
            let r = collar(f, 0.22, &mat(rgb(0.3, 0.2, 0.12), 0.8, 0.0, 0.0));
            let p = front(f, &r, s * 0.3);
            bell(&mut n, p, s * 0.52, &mat(rgb(0.72, 0.42, 0.2), 0.32, 0.85, 0.0));
            f.hang(0, &n);
        }
        "k_tower" => {
            n.set_position(f.head - v3(0.0, s * 0.12, 0.0));
            let m = mat(rgb(0.56, 0.55, 0.52), 0.95, 0.0, 0.0);
            let mut b = CylinderMesh::new_gd();
            b.set_top_radius(s * 0.8);
            b.set_bottom_radius(s * 0.72);
            b.set_height(s * 0.42);
            b.set_material(&m);
            n.add_child(&mi(&b));
            for k in 0..8 {
                let a = TAU * k as f32 / 8.0;
                let mut q = mi_at(&boxed(v3(s * 0.34, s * 0.36, s * 0.24), &m), v3(a.sin() * s * 0.72, s * 0.36, a.cos() * s * 0.72));
                q.set_rotation(v3(0.0, a, 0.0));
                n.add_child(&q);
            }
            n.add_child(&rod(v3(0.0, s * 0.2, 0.0), v3(0.0, s * 1.35, 0.0), s * 0.04, &leather()));
            n.add_child(&mi_at(&boxed(v3(s * 0.02, s * 0.32, s * 0.55), &wool(rgb(0.62, 0.08, 0.07))), v3(0.0, s * 1.15, -s * 0.3)));
            f.hang(2, &n);
        }
        "k_ivy" => {
            let (a, b) = f.back;
            let vine = wool(rgb(0.24, 0.2, 0.1));
            let mut d = 5u32;
            let mut q = || {
                d = d.wrapping_mul(1664525).wrapping_add(1013904223);
                (d >> 8) as f32 / 16777216.0
            };
            let r = f.ring(nc, ax, s * 0.35, f.far);
            let leaf = |n: &mut Gd<Node3D>, p: Vector3, k: f32, t: f32| {
                let c = rgb(0.13 + 0.12 * k, 0.38 + 0.18 * k, 0.1);
                let mut l = blob(p, s * 0.2, v3(0.9, 0.18, 1.2), &wool(c));
                l.set_rotation(v3(t, k * 6.0, 0.4 - k * 0.8));
                n.add_child(&l);
            };
            for k in 0..46 {
                let p = f.at(nc, ax, &r, k as f32 * 7.9, s * (0.1 + 0.1 * q())) + ax * (s * 0.5 * (q() - 0.5));
                leaf(&mut n, p, q(), q());
            }
            for v in 0..6 {
                let x = (v as f32 - 2.5) * 0.42;
                let p = |t: f32| a.lerp(b, t * 1.25) + v3(s * x * (1.0 + 0.7 * t), s * (0.75 - 0.5 * t) + s * 0.12 * (t * 11.0 + v as f32).sin(), -s * (0.55 + 0.5 * t));
                for j in 0..8 {
                    let t = j as f32 / 8.0;
                    n.add_child(&rod(p(t), p(t + 0.125), s * 0.045, &vine));
                    for _ in 0..3 {
                        let o = v3(q() - 0.5, q() - 0.5, q() - 0.5) * s * 0.4;
                        leaf(&mut n, p(t) + o, q(), q());
                    }
                }
            }
            for _ in 0..5 {
                let p = f.at(nc, ax, &r, q() * 360.0, s * 0.24);
                n.add_child(&blob(p, s * 0.1, one, &wool(rgb(0.9, 0.85, 0.95))));
            }
            f.hang(1, &n);
        }
        "k_spikes" => {
            let (a, b) = f.back;
            let m = mat(rgb(0.45, 0.85, 1.0), 0.08, 0.2, 0.7);
            for j in 0..6 {
                let t = j as f32 / 5.0;
                for (x, k) in [(0.0f32, 1.0f32), (-0.5, 0.62), (0.5, 0.62)] {
                    let p = a.lerp(b, t) + v3(s * x, s * (0.15 - 0.2 * x.abs()), -s * 0.15);
                    let h = s * (1.55 - 0.55 * (t - 0.35).abs() * 2.0) * k;
                    n.add_child(&spike(p, p + v3(s * x * 0.9, h * 0.8, -h * 0.75), s * 0.2 * k.max(0.7), &m));
                }
            }
            f.hang(1, &n);
        }
        _ => n.queue_free(),
    }
}

// ---------- вигляди коня ----------
/// Сітка тріщин для світіння шкіри.
fn cracks() -> Gd<Texture2D> {
    thread_local!(static T: std::cell::RefCell<Option<Gd<Texture2D>>> = const { std::cell::RefCell::new(None) });
    if let Some(t) = T.with(|t| t.borrow().clone()) {
        return t;
    }
    let mut z = FastNoiseLite::new_gd();
    z.set_noise_type(fast_noise_lite::NoiseType::CELLULAR);
    z.set_cellular_return_type(fast_noise_lite::CellularReturnType::DISTANCE2_SUB);
    z.set_frequency(0.03);
    let mut w = FastNoiseLite::new_gd();
    w.set_frequency(0.012);
    let mut i = Image::create(512, 512, false, image::Format::RGB8).unwrap();
    for y in 0..512 {
        for x in 0..512 {
            let d = (z.get_noise_2d(x as f32, y as f32) + 1.0).max(0.0);
            let k = (1.0 - ss(0.02, 0.17, d)) * ss(-0.45, 0.1, w.get_noise_2d(x as f32, y as f32));
            i.set_pixel(x, y, rgb(k, k * k * 0.36, k * k * k * 0.05));
        }
    }
    i.generate_mipmaps();
    let t: Gd<Texture2D> = ImageTexture::create_from_image(&i).unwrap().upcast();
    T.with(|q| *q.borrow_mut() = Some(t.clone()));
    t
}
/// Масть для вигляду: шерсть, грива.
pub fn coat_of(id: Option<Id>) -> ([f32; 3], Color) {
    match id.as_ref().map(|i| i.s()) {
        Some("s_bone") => ([0.05, 0.055, 0.05], rgb(0.16, 0.3, 0.14)),
        Some("s_demon") => ([0.05, 0.018, 0.018], rgb(1.0, 0.32, 0.05)),
        Some("s_ice") => ([0.6, 0.78, 0.93], rgb(0.88, 0.96, 1.0)),
        Some("s_sky") => ([0.93, 0.92, 0.9], rgb(0.96, 0.82, 0.48)),
        Some("s_ash") => ([0.2, 0.185, 0.18], rgb(0.12, 0.1, 0.1)),
        _ => ([0.17, 0.1, 0.065], rgb(0.035, 0.026, 0.022)),
    }
}
/// Матеріал поверхні коня: світіння очей, гриви, тріщин.
pub fn glow(id: Option<Id>, name: &str, m: &mut Gd<BaseMaterial3D>) {
    let Some(id) = id else { return };
    let mut shine = |c: Color, k: f32| {
        m.set_feature(base_material_3d::Feature::EMISSION, true);
        m.set_emission(c);
        m.set_emission_energy_multiplier(k);
    };
    match (id.s(), name) {
        ("s_bone", "horse_eye") => shine(rgb(0.3, 1.0, 0.25), 4.0),
        ("s_bone", "horse_hair") => shine(rgb(0.12, 0.5, 0.1), 0.35),
        ("s_demon", "horse_eye") => shine(rgb(1.0, 0.12, 0.03), 4.0),
        ("s_demon", "horse_hair") => shine(rgb(1.0, 0.3, 0.04), 1.5),
        ("s_demon", "horse_hoof") => shine(rgb(1.0, 0.25, 0.04), 1.1),
        ("s_ice", "horse_eye") => shine(rgb(0.4, 0.85, 1.0), 3.0),
        ("s_ice", "horse_hair") => shine(rgb(0.5, 0.8, 1.0), 0.25),
        ("s_sky", "horse_eye") => shine(rgb(1.0, 0.85, 0.4), 2.2),
        ("s_sky", "horse_hair") => shine(rgb(1.0, 0.8, 0.4), 0.3),
        ("s_ash", "horse_eye") => shine(rgb(1.0, 0.45, 0.1), 3.5),
        ("s_demon" | "s_ash", "horse_coat") => {
            shine(Color::WHITE, if id == "s_ash" { 2.4 } else { 1.3 });
            m.set_texture(base_material_3d::TextureParam::EMISSION, &cracks());
            m.set_emission_operator(base_material_3d::EmissionOperator::MULTIPLY);
        }
        _ => {}
    }
    if id == "s_ice" && name == "horse_coat" {
        m.set_roughness(0.28);
        m.set_specular(0.7);
    }
}
/// Кістки коня в рушії пишуться з підкресленням замість крапки.
fn bone_of(sk: &Gd<Skeleton3D>, n: &str) -> Option<String> {
    [n.to_owned(), n.replace('.', "_"), n.replace('.', "")].into_iter().find(|q| sk.find_bone(q) >= 0)
}
/// Додає коневі ребра, роги, бурульки, крила або іскри.
pub fn adorn_horse(h: &Gd<Node3D>, id: Option<Id>) {
    let Some(mut sk) = crate::pet::find_kid::<Skeleton3D>(&h.clone().upcast::<Node>()) else { return };
    for c in sk.get_children().iter_shared().filter(|c| c.get_name().to_string().starts_with("Skin")) {
        sk.clone().remove_child(&c);
        c.clone().queue_free();
    }
    let bare = id.is_some_and(|i| i == "s_bone");
    if let Some(mut m) = art::meshes(h).into_iter().next() {
        m.set_visible(!bare);
    }
    let Some(id) = id else { return };
    let mut count = 0;
    let mut hang = |sk: &mut Gd<Skeleton3D>, bone: &str, n: &Gd<Node3D>| {
        let Some(b) = bone_of(sk, bone) else { return };
        let (mut a, inv) = crate::tack::bind(sk, &b);
        a.set_name(&format!("Skin{count}"));
        count += 1;
        let t = inv * n.get_transform();
        n.clone().set_transform(t);
        a.add_child(n);
    };
    let f = Fit { pts: points(h, false), sk: None, hold: None, bones: [""; 3], neck: v3(0.0, 1.55, 0.95), axis: v3(0.0, 0.62, 0.78), far: 0.45, back: (v3(0.0, 1.1, 0.42), v3(0.0, 1.1, -0.42)), head: v3(0.0, 1.98, 1.25), s: 0.11, fur: 0.0, turn: 0.0 };
    let feet = ["DEF-f_hoof.L", "DEF-f_hoof.R", "DEF-r_hoof.L", "DEF-r_hoof.R"];
    let at = |sk: &Gd<Skeleton3D>, b: &str| bone_of(sk, b).map_or(Vector3::ZERO, |b| {
        let (a, inv) = crate::tack::bind(&mut sk.clone(), &b);
        kill(Some(a));
        inv.affine_inverse().origin
    });
    // гребінь шиї: де росте грива
    let crest = |t: f32| v3(0.0, lerp(1.52, 1.97, t.powf(0.8)), lerp(0.5, 1.1, t));
    let spark = |sk: &mut Gd<Skeleton3D>, hang: &mut dyn FnMut(&mut Gd<Skeleton3D>, &str, &Gd<Node3D>), c: Color, up: f32, glow: f32| {
        for b in feet {
            let mut m = motes(c, 10, 0.016, v3(0.05, 0.02, 0.06), up, 0.9, glow);
            m.set_position(at(sk, b) + v3(0.0, 0.02, 0.0));
            hang(sk, b, &m.upcast());
        }
    };
    match id.s() {
        "s_bone" => {
            // шкіри немає зовсім: лише скелет, а в грудях і в очах зелений вогонь
            for (b, n) in crate::bones::parts() {
                hang(&mut sk, b, &n);
            }
            let green = rgb(0.35, 1.0, 0.3);
            for (b, p, k, e) in [("DEF-head", v3(0.0, 1.85, 1.26), 12, v3(0.06, 0.03, 0.03)), ("DEF-spine.005", v3(0.0, 1.1, 0.2), 16, v3(0.06, 0.05, 0.14))] {
                let mut q = motes(green, k, 0.011, e, 0.3, 1.2, 2.2);
                q.set_position(p);
                hang(&mut sk, b, &q.upcast());
            }
        }
        "s_demon" => {
            let m = mat(rgb(0.14, 0.1, 0.1), 0.45, 0.2, 0.0);
            let hot = mat(rgb(1.0, 0.35, 0.06), 0.4, 0.0, 1.6);
            let mut n = node3();
            for q in [-1.0f32, 1.0] {
                let p = |t: f32| v3(q * (0.055 + 0.17 * (t * 1.7).sin()), 1.97 + 0.3 * t * t + 0.03 * t, 1.16 - 0.2 * (t * 2.6).sin() + 0.12 * t);
                for j in 0..9 {
                    let t = j as f32 / 9.0;
                    n.add_child(&rod(p(t), p((j + 1) as f32 / 9.0), 0.036 * (1.0 - 0.88 * t), if j > 6 { &hot } else { &m }));
                }
            }
            hang(&mut sk, "DEF-head", &n);
            for (k, b) in ["DEF-neck.001", "DEF-neck.002", "DEF-neck.003", "DEF-neck.004"].into_iter().enumerate() {
                let c = crest(k as f32 / 3.4 + 0.08);
                // язики полум'я над гривою
                let mut n = node3();
                for j in 0..5 {
                    let o = c + v3(0.035 * ((j * 7 + k) as f32).sin(), -0.02, -0.07 + 0.035 * j as f32);
                    let h = 0.13 + 0.07 * ((j * 3 + k * 5) as f32).sin().abs();
                    n.add_child(&spike(o, o + v3(0.02 * (j as f32).cos(), h, -h * 0.8), 0.032, &hot));
                    n.add_child(&spike(o, o + v3(0.0, h * 0.62, -h * 0.45), 0.024, &mat(rgb(1.0, 0.78, 0.25), 0.4, 0.0, 2.2)));
                }
                hang(&mut sk, b, &n);
                let mut e = motes(rgb(1.0, 0.45, 0.08), 12, 0.014, v3(0.05, 0.05, 0.08), 0.9, 0.9, 2.4);
                e.set_position(c + v3(0.0, 0.08, -0.04));
                hang(&mut sk, b, &e.upcast());
            }
            spark(&mut sk, &mut hang, rgb(1.0, 0.4, 0.07), 0.6, 2.4);
        }
        "s_ice" => {
            let m = mat(rgb(0.7, 0.92, 1.0), 0.06, 0.1, 0.35);
            for (k, b) in ["DEF-neck.001", "DEF-neck.002", "DEF-neck.003", "DEF-neck.004"].into_iter().enumerate() {
                let mut n = node3();
                for j in 0..4 {
                    let p = crest((k as f32 + j as f32 * 0.25) / 4.2);
                    let h = 0.17 + 0.09 * ((j * 5 + k * 3) as f32).sin().abs();
                    n.add_child(&spike(p - v3(0.0, 0.03, 0.0), p + v3(0.03 * ((j + k) as f32).sin(), h, -h * 0.55), 0.026, &m));
                }
                hang(&mut sk, b, &n);
            }
            let mut n = node3();
            n.add_child(&spike(v3(0.0, 1.95, 1.24), v3(0.0, 2.32, 1.46), 0.035, &m));
            // бурульки під мордою
            for j in 0..5 {
                let p = v3(-0.05 + 0.025 * j as f32, 1.6, 1.42 + 0.012 * j as f32);
                n.add_child(&spike(p, p - v3(0.0, 0.1 + 0.05 * (j % 2) as f32, 0.0), 0.011, &m));
            }
            hang(&mut sk, "DEF-head", &n);
            // щітки з криги над копитами
            for b in ["DEF-f_toe.L", "DEF-f_toe.R", "DEF-r_toe.L", "DEF-r_toe.R"] {
                let mut n = node3();
                let p = at(&sk, b) + v3(0.0, 0.05, 0.0);
                for j in 0..8 {
                    let a = TAU * j as f32 / 8.0;
                    let q = p + v3(a.sin() * 0.05, 0.0, a.cos() * 0.055);
                    n.add_child(&spike(q, q + v3(a.sin() * 0.06, -0.075, a.cos() * 0.06), 0.017, &m));
                }
                hang(&mut sk, b, &n);
            }
            spark(&mut sk, &mut hang, rgb(0.85, 0.96, 1.0), 0.25, 0.6);
        }
        "s_sky" => {
            let white = mat(rgb(0.97, 0.96, 0.93), 0.7, 0.0, 0.12);
            let tip = mat(rgb(0.98, 0.86, 0.55), 0.6, 0.0, 0.3);
            for q in [-1.0f32, 1.0] {
                let mut hub = node3();
                hub.set_position(v3(q * 0.19, 1.36, 0.36));
                // три яруси пір'я: криюче, середнє, махове
                for (row, (cnt, long, w)) in [(13, 1.05f32, 0.058f32), (11, 0.72, 0.062), (8, 0.42, 0.06)].into_iter().enumerate() {
                    for k in 0..cnt {
                        let t = k as f32 / (cnt - 1) as f32;
                        // плече крила вигинається вгору й назад
                        let root = v3(q * (0.05 + 0.4 * t), 0.08 + 0.44 * (t * 1.9).sin(), 0.02 - 0.2 * t);
                        let a = rad(lerp(-62.0, 38.0, t));
                        let d = v3(q * (0.25 + 0.3 * t), a.sin() * 0.95, -a.cos() * 0.8).normalized();
                        let l = long * (0.62 + 0.5 * (t * 2.6).sin());
                        let mut fe = blob(root + d * l * 0.5 + v3(q * 0.012 * row as f32, 0.0, 0.0), 0.5, v3(0.022, w * 2.0, l), if row == 0 && k % 2 == 0 { &tip } else { &white });
                        let e = v3(0.024, w * 2.0, l);
                        let b = aim(d);
                        fe.set_basis(Basis::from_cols(b.col_a() * e.x, b.col_b() * e.y, b.col_c() * e.z));
                        hub.add_child(&fe);
                    }
                }
                for k in 0..8 {
                    let r = |t: f32| v3(q * (0.05 + 0.4 * t), 0.08 + 0.44 * (t * 1.9).sin(), 0.02 - 0.2 * t);
                    hub.add_child(&rod(r(k as f32 / 8.0), r((k + 1) as f32 / 8.0), 0.045 * (1.0 - 0.5 * k as f32 / 8.0), &white));
                }
                let mut n = node3();
                n.add_child(&hub);
                now_on(&hub, "tree_entered", {
                    let h = hub.clone();
                    move || {
                        {
                        let mut t = h.clone().create_tween();
                            t.set_loops();
                            t.set_trans(tween::TransitionType::SINE);
                            t.tween_property(&h, "rotation:z", &(q * 0.13).to_variant(), 1.3);
                            t.tween_property(&h, "rotation:z", &(q * -0.09).to_variant(), 1.6);
                        }
                    }
                });
                hang(&mut sk, "DEF-spine.003", &n);
            }
            let mut e = motes(rgb(1.0, 0.9, 0.6), 18, 0.012, v3(0.5, 0.35, 0.6), 0.2, 1.8, 1.6);
            e.set_position(v3(0.0, 1.4, 0.0));
            hang(&mut sk, "DEF-spine.003", &e.upcast());
        }
        _ => {
            // попіл сиплеться з гриви, жарини тліють на хребті
            for (k, b) in ["DEF-neck.001", "DEF-neck.003", "DEF-spine.004", "DEF-spine.002"].into_iter().enumerate() {
                let c = if k < 2 { crest(0.2 + 0.5 * k as f32) } else { v3(0.0, 1.45, 0.3 - 0.5 * (k - 2) as f32) };
                let mut e = motes(rgb(0.35, 0.33, 0.32), 14, 0.016, v3(0.1, 0.06, 0.14), 0.35, 1.8, 0.0);
                e.set_position(c);
                hang(&mut sk, b, &e.upcast());
                let mut e = motes(rgb(1.0, 0.42, 0.08), 7, 0.011, v3(0.1, 0.05, 0.14), 0.5, 1.3, 2.4);
                e.set_position(c);
                hang(&mut sk, b, &e.upcast());
            }
            // обгорілі пластини на чолі й грудях
            let iron = mat(rgb(0.13, 0.12, 0.12), 0.5, 0.6, 0.0);
            let mut n = node3();
            let ax = v3(0.0, -0.2, 0.38);
            let ax = ax.normalized();
            let q = f.cloth(v3(0.0, 1.85, 1.16) - ax * 0.02, v3(0.0, 1.85, 1.16) + ax * 0.3, (50.0, 32.0), 0.008, |a, z| -0.2 * a.abs() * z, &iron);
            hang(&mut sk, "DEF-head", &q);
            n.add_child(&spike(v3(0.0, 1.95, 1.27), v3(0.0, 2.15, 1.37), 0.03, &mat(rgb(1.0, 0.4, 0.08), 0.4, 0.0, 1.4)));
            hang(&mut sk, "DEF-head", &n);
            spark(&mut sk, &mut hang, rgb(1.0, 0.4, 0.08), 0.4, 2.2);
        }
    }
}
