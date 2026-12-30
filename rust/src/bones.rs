//! Кістяний кінь: повний скелет, виліплений кодом. Кожна кістка сидить на своїй кістці руху,
//! тож скелет ходить, скаче й пасеться тими самими рухами, що й живий кінь.
use crate::util::*;
use godot::classes::mesh::PrimitiveType;
use godot::classes::*;
use godot::prelude::*;

/// Переріз: центр, півширина вбік, піввисота впоперек.
type Cut = (Vector3, f32, f32);
const N: usize = 12;

/// Ліпить одну сітку з багатьох кісток.
struct Clay {
    st: Gd<SurfaceTool>,
    n: i32,
}
impl Clay {
    fn new() -> Clay {
        let mut st = SurfaceTool::new_gd();
        st.begin(PrimitiveType::TRIANGLES);
        Clay { st, n: 0 }
    }
    fn dot(&mut self, p: Vector3, k: f32) {
        self.st.set_color(rgb(k, k, k));
        self.st.add_vertex(p);
        self.n += 1;
    }
    /// Тіло вздовж лінії; `side` задає, куди дивиться ширина.
    fn loft(&mut self, l: &[Cut], side: Vector3) {
        let base = self.n;
        let e = l.len();
        for (i, c) in l.iter().enumerate() {
            let d = (l[(i + 1).min(e - 1)].0 - l[i.saturating_sub(1)].0).normalized();
            let s = (side - d * side.dot(d)).normalized();
            let u = s.cross(d);
            for k in 0..N {
                let a = TAU * k as f32 / N as f32;
                // тонші місця темніші: там збирається бруд
                self.dot(c.0 + s * (a.cos() * c.1) + u * (a.sin() * c.2), 0.8 + 0.2 * ss(0.0, 0.03, c.1.max(c.2)));
            }
        }
        let w = N as i32;
        for i in 0..e as i32 - 1 {
            for k in 0..w {
                let (a, b) = (base + i * w + k, base + i * w + (k + 1) % w);
                for q in [a, a + w, b, b, a + w, b + w] {
                    self.st.add_index(q);
                }
            }
        }
        // округлі кінці
        for (i, o) in [(0usize, 1usize), (e - 1, e - 2)] {
            let c = l[i];
            let d = (c.0 - l[o].0).normalized() * c.1.min(c.2) * 0.5;
            let tip = self.n;
            self.dot(c.0 + d, 0.95);
            for k in 0..w {
                let (a, b) = (base + i as i32 * w + k, base + i as i32 * w + (k + 1) % w);
                for q in if i == 0 { [a, b, tip] } else { [b, a, tip] } {
                    self.st.add_index(q);
                }
            }
        }
    }
    /// Горбок: сплюснута куля.
    fn knob(&mut self, p: Vector3, r: Vector3) {
        let l: Vec<Cut> = (0..=6)
            .map(|i| {
                let a = lerp(0.12, PI - 0.12, i as f32 / 6.0);
                (p + v3(0.0, -r.y * a.cos(), 0.0), r.x * a.sin(), r.z * a.sin())
            })
            .collect();
        self.loft(&l, Vector3::RIGHT);
    }
    /// Довга кістка: тонке тіло, широкі кінці з двома виростками.
    fn long(&mut self, a: Vector3, b: Vector3, r: f32, top: f32, low: f32, bow: Vector3) {
        let d = b - a;
        let cut: [(f32, f32); 10] = [(0.0, top * 0.8), (0.05, top), (0.12, top * 0.86), (0.22, r * 1.12), (0.4, r), (0.6, r * 0.97), (0.78, r * 1.1), (0.88, low * 0.86), (0.95, low), (1.0, low * 0.82)];
        let l: Vec<Cut> = cut.iter().map(|(t, r)| (a + d * *t + bow * (t * PI).sin(), *r, r * 0.84)).collect();
        self.loft(&l, Vector3::RIGHT);
        for (p, r) in [(a + d * 0.02, top), (b - d * 0.02, low)] {
            for s in [-1.0f32, 1.0] {
                self.knob(p + v3(s * r * 0.52, 0.0, -r * 0.12), v3(r * 0.52, r * 0.6, r * 0.82));
            }
        }
    }
    /// Рівна паличка, тонша до кінця.
    fn twig(&mut self, a: Vector3, b: Vector3, r: f32, z: f32) {
        self.loft(&[(a, r, r), (a.lerp(b, 0.5), (r + z) * 0.5, (r + z) * 0.5), (b, z, z)], if (b - a).normalized().x.abs() > 0.8 { Vector3::UP } else { Vector3::RIGHT });
    }
    /// Хребець на лінії хребта: тіло, остистий відросток угору, крила вбік.
    fn link(&mut self, p: Vector3, d: Vector3, long: f32, r: f32, crest: Vector3, wing: f32) {
        let h = d * (long * 0.46);
        self.loft(&[(p - h, r, r), (p - h * 0.75, r * 1.06, r * 1.02), (p, r * 0.76, r * 0.78), (p + h * 0.75, r * 1.02, r), (p + h, r * 0.9, r * 0.9)], Vector3::RIGHT);
        if crest.length() > 0.004 {
            let up = p + Vector3::UP * r * 0.6;
            // плаский збоку відросток, товщий на верхівці
            self.loft(&[(up, 0.007, long * 0.4), (up + crest * 0.55, 0.0055, long * 0.27), (up + crest * 0.9, 0.008, long * 0.31), (up + crest, 0.006, long * 0.2)], Vector3::RIGHT);
        }
        for s in [-1.0f32, 1.0] {
            let q = p + v3(s * r * 0.75, r * 0.3, 0.0);
            self.loft(&[(q, long * 0.3, 0.008), (q + v3(s * wing * 0.6, -wing * 0.08, 0.0), long * 0.24, 0.006), (q + v3(s * wing, -wing * 0.16, 0.0), long * 0.14, 0.004)], d);
            // суглобові відростки зверху тримаються за сусіда
            let t = p + v3(s * r * 0.5, r * 0.85, 0.0);
            self.twig(t - d * long * 0.5, t + d * long * 0.5, 0.008, 0.007);
        }
    }
    fn done(mut self, m: &Gd<StandardMaterial3D>) -> Gd<Node3D> {
        self.st.generate_normals();
        self.st.set_material(m);
        mi(&self.st.commit().unwrap()).upcast()
    }
}
fn bone_mat() -> Gd<StandardMaterial3D> {
    let mut m = mat(rgb(0.86, 0.84, 0.75), 0.62, 0.0, 0.0);
    m.set_flag(base_material_3d::Flags::ALBEDO_FROM_VERTEX_COLOR, true);
    // дрібні плями й пори, накладені з трьох боків, щоб не було швів
    let mut z = FastNoiseLite::new_gd();
    z.set_frequency(0.02);
    z.set_fractal_octaves(4);
    let mut t = NoiseTexture2D::new_gd();
    t.set_width(256);
    t.set_height(256);
    t.set_seamless(true);
    t.set_noise(&z);
    let mut g = Gradient::new_gd();
    g.set_color(0, rgb(0.8, 0.76, 0.66));
    g.set_color(1, rgb(1.0, 1.0, 0.98));
    t.set_color_ramp(&g);
    m.set_texture(base_material_3d::TextureParam::ALBEDO, &t);
    m.set_flag(base_material_3d::Flags::UV1_USE_TRIPLANAR, true);
    m.set_uv1_scale(Vector3::ONE * 3.2);
    m
}
/// Точка голови: уздовж черепа, вгору від його осі, вбік.
fn skull(t: f32, u: f32, x: f32) -> Vector3 {
    v3(0.0, 1.862, 1.15) + v3(0.0, -0.47, 0.883) * t + v3(0.0, 0.883, 0.47) * u + v3(x, 0.0, 0.0)
}
fn along(l: &[Vector3], t: f32) -> (Vector3, Vector3) {
    let k = t.clamp(0.0, 0.9999) * (l.len() - 1) as f32;
    let i = k as usize;
    let g = |j: i32| l[(i as i32 + j).clamp(0, l.len() as i32 - 1) as usize];
    let p = g(0).cubic_interpolate(g(1), g(-1), g(2), k.fract());
    let q = g(0).cubic_interpolate(g(1), g(-1), g(2), (k.fract() + 0.02).min(1.0)) - g(0).cubic_interpolate(g(1), g(-1), g(2), (k.fract() - 0.02).max(0.0));
    (p, q.normalized())
}

thread_local!(static DONE: std::cell::RefCell<Option<Vec<(&'static str, Gd<Node3D>)>>> = const { std::cell::RefCell::new(None) });
/// Усі частини скелета: кістка руху і сітка в тій самій поставі, що й шкіра коня.
pub fn parts() -> Vec<(&'static str, Gd<Node3D>)> {
    if let Some(l) = DONE.with(|d| d.borrow().as_ref().map(|l| l.iter().map(|(b, n)| (*b, n.duplicate_node())).collect())) {
        return l;
    }
    let l = sculpt();
    let copy = l.iter().map(|(b, n)| (*b, n.duplicate_node())).collect();
    DONE.with(|d| *d.borrow_mut() = Some(l));
    copy
}
fn sculpt() -> Vec<(&'static str, Gd<Node3D>)> {
    let m = bone_mat();
    let dark = mat(rgb(0.012, 0.014, 0.012), 1.0, 0.0, 0.0);
    let tooth = {
        let mut t = mat(rgb(0.93, 0.89, 0.74), 0.35, 0.0, 0.0);
        t.set_flag(base_material_3d::Flags::ALBEDO_FROM_VERTEX_COLOR, true);
        t
    };
    let horn = mat(rgb(0.2, 0.17, 0.13), 0.5, 0.0, 0.0);
    let fire = mat(rgb(0.16, 1.0, 0.12), 0.3, 0.0, 1.8);
    let side = [(-1.0f32, 0usize), (1.0, 1)];
    let mut out: Vec<(&'static str, Gd<Node3D>)> = vec![];

    // ---------- череп ----------
    let mut c = Clay::new();
    let top: Vec<Cut> = [
        (-0.055, 0.018, 0.026, 0.026), (-0.025, 0.02, 0.046, 0.042), (0.02, 0.022, 0.054, 0.05), (0.07, 0.022, 0.056, 0.05), (0.12, 0.016, 0.06, 0.048), (0.17, 0.01, 0.056, 0.047),
        (0.23, 0.002, 0.045, 0.043), (0.3, -0.004, 0.037, 0.037), (0.355, -0.013, 0.033, 0.028), (0.4, -0.026, 0.028, 0.017), (0.45, -0.036, 0.024, 0.012), (0.49, -0.046, 0.025, 0.012), (0.51, -0.054, 0.02, 0.01),
    ].iter().map(|(t, u, w, h)| (skull(*t, *u, 0.0), *w, *h)).collect();
    c.loft(&top, Vector3::RIGHT);
    // носова кістка нависає шпилем над отвором ніздрів
    c.loft(&[(skull(0.2, 0.042, 0.0), 0.03, 0.01), (skull(0.3, 0.027, 0.0), 0.024, 0.009), (skull(0.38, 0.011, 0.0), 0.014, 0.007), (skull(0.44, -0.002, 0.0), 0.004, 0.003)], Vector3::RIGHT);
    // потиличний гребінь і виростки
    c.loft(&[(skull(-0.05, 0.055, -0.035), 0.01, 0.012), (skull(-0.055, 0.068, 0.0), 0.012, 0.014), (skull(-0.05, 0.055, 0.035), 0.01, 0.012)], Vector3::UP);
    c.loft(&[(skull(-0.04, 0.064, 0.0), 0.006, 0.01), (skull(0.03, 0.074, 0.0), 0.005, 0.008), (skull(0.09, 0.066, 0.0), 0.012, 0.004)], Vector3::RIGHT);
    for (s, _) in side {
        c.knob(skull(-0.062, 0.0, s * 0.022), v3(0.016, 0.02, 0.018));
        // вилична дуга: від вуха попід оком до щоки
        c.loft(&[(skull(-0.015, 0.012, s * 0.05), 0.01, 0.007), (skull(0.03, 0.008, s * 0.073), 0.012, 0.006), (skull(0.09, -0.004, s * 0.078), 0.013, 0.006), (skull(0.15, -0.014, s * 0.066), 0.014, 0.008), (skull(0.24, -0.02, s * 0.043), 0.008, 0.006)], Vector3::UP);
        // очна орбіта: кільце кістки
        let eye = |a: f32, r: f32, o: f32| skull(0.108 + a.cos() * 0.034 * r, 0.026 + a.sin() * 0.029 * r, s * (0.056 + o));
        let ring: Vec<Cut> = (0..=16).map(|k| (eye(TAU * k as f32 / 16.0, 1.0, 0.004 - 0.006 * (TAU * k as f32 / 16.0).sin()), 0.008, 0.007)).collect();
        c.loft(&ring, v3(1.0, 0.0, 0.0));
        // паростки над вухом
        c.twig(skull(-0.01, 0.045, s * 0.045), skull(-0.03, 0.03, s * 0.056), 0.01, 0.007);
    }
    let mut n = c.done(&m);
    for (s, _) in side {
        // темрява в орбіті, у ніздрі й у скроневій ямі, та вогник ока
        let hole = |t: f32, u: f32, x: f32, a: f32, b: f32| {
            let mut q = mi_at(&ball(1.0, &dark), skull(t, u, x));
            q.set_basis(Basis::from_cols(v3(0.012, 0.0, 0.0), v3(0.0, 0.883, 0.47) * b, v3(0.0, -0.47, 0.883) * a));
            q
        };
        n.add_child(&hole(0.108, 0.026, s * 0.047, 0.031, 0.026));
        n.add_child(&hole(0.385, -0.006, s * 0.02, 0.05, 0.014));
        n.add_child(&mi_at(&ball(0.014, &fire), skull(0.11, 0.026, s * 0.062)));
    }
    let mut c = Clay::new();
    for (s, _) in side {
        for k in 0..6 {
            let t = 0.2 + 0.027 * k as f32;
            let x = s * lerp(0.036, 0.025, k as f32 / 5.0);
            let u = lerp(-0.036, -0.044, k as f32 / 5.0);
            c.loft(&[(skull(t, u, x), 0.011, 0.008), (skull(t, u - 0.012, x), 0.0125, 0.009), (skull(t, u - 0.024, x), 0.011, 0.0075)], v3(0.0, -0.47, 0.883));
        }
        for k in 0..3 {
            let x = s * (0.005 + 0.0085 * k as f32);
            c.loft(&[(skull(0.505 - 0.006 * k as f32, -0.052, x), 0.0045, 0.006), (skull(0.52 - 0.007 * k as f32, -0.08, x), 0.004, 0.003)], Vector3::RIGHT);
        }
    }
    n.add_child(&c.done(&tooth));
    // вуздечка просто на кістках
    let mut c = Clay::new();
    let hoop = |t: f32, u: f32, w: f32, h: f32, lean: f32| -> Vec<Cut> { (0..=24).map(|k| { let a = TAU * k as f32 / 24.0; (skull(t + lean * a.cos(), u + h * a.cos(), w * a.sin()), 0.011, 0.0035) }).collect() };
    for l in [hoop(0.245, -0.036, 0.05, 0.088, 0.02), hoop(0.0, -0.045, 0.079, 0.135, -0.03)] {
        c.loft(&l, v3(0.0, -0.47, 0.883));
    }
    for (s, _) in side {
        c.loft(&[(skull(0.0, 0.0, s * 0.08), 0.01, 0.0035), (skull(0.12, -0.03, s * 0.08), 0.01, 0.0035), (skull(0.245, -0.05, s * 0.052), 0.01, 0.0035), (skull(0.345, -0.055, s * 0.047), 0.009, 0.0035)], v3(0.0, 0.883, 0.47));
    }
    n.add_child(&c.done(&mat(rgb(0.2, 0.1, 0.055), 0.65, 0.0, 0.0)));
    let mut c = Clay::new();
    for (s, _) in side {
        let ring: Vec<Cut> = (0..=16).map(|k| { let a = TAU * k as f32 / 16.0; (skull(0.35 + 0.026 * a.cos(), -0.055 + 0.026 * a.sin(), s * 0.05), 0.005, 0.005) }).collect();
        c.loft(&ring, Vector3::RIGHT);
    }
    c.loft(&[(skull(0.35, -0.055, -0.05), 0.005, 0.005), (skull(0.35, -0.055, 0.0), 0.006, 0.006), (skull(0.35, -0.055, 0.05), 0.005, 0.005)], Vector3::UP);
    n.add_child(&c.done(&mat(rgb(0.65, 0.66, 0.7), 0.3, 0.85, 0.0)));
    out.push(("DEF-head", n));

    // ---------- нижня щелепа ----------
    let mut c = Clay::new();
    let mut e = Clay::new();
    for (s, _) in side {
        // гілка щелепи з широким кутом, далі звужене тіло до підборіддя
        c.loft(&[(skull(0.012, 0.006, s * 0.06), 0.012, 0.007), (skull(0.022, -0.04, s * 0.056), 0.028, 0.006), (skull(0.032, -0.09, s * 0.052), 0.042, 0.006), (skull(0.055, -0.135, s * 0.048), 0.048, 0.007), (skull(0.075, -0.165, s * 0.046), 0.032, 0.006)], v3(0.0, -0.47, 0.883));
        c.loft(&[(skull(0.05, -0.12, s * 0.049), 0.052, 0.007), (skull(0.11, -0.115, s * 0.045), 0.05, 0.008), (skull(0.18, -0.1, s * 0.038), 0.032, 0.009), (skull(0.26, -0.092, s * 0.031), 0.023, 0.009), (skull(0.34, -0.09, s * 0.023), 0.017, 0.009), (skull(0.42, -0.094, s * 0.014), 0.013, 0.01), (skull(0.485, -0.1, s * 0.011), 0.011, 0.012)], v3(0.0, 0.883, 0.47));
        for k in 0..6 {
            let t = 0.195 + 0.027 * k as f32;
            let x = s * lerp(0.036, 0.024, k as f32 / 5.0);
            e.loft(&[(skull(t, -0.08, x), 0.011, 0.007), (skull(t, -0.0625, x), 0.0115, 0.0075)], v3(0.0, -0.47, 0.883));
        }
        for k in 0..3 {
            let x = s * (0.005 + 0.008 * k as f32);
            e.loft(&[(skull(0.49 - 0.006 * k as f32, -0.098, x), 0.0045, 0.006), (skull(0.516 - 0.007 * k as f32, -0.084, x), 0.004, 0.003)], Vector3::RIGHT);
        }
    }
    let mut n = c.done(&m);
    n.add_child(&e.done(&tooth));
    out.push(("DEF-jaw", n));

    // ---------- шия: сім хребців ----------
    let neck = [v3(0.0, 1.85, 1.085), v3(0.0, 1.79, 1.0), v3(0.0, 1.69, 0.915), v3(0.0, 1.58, 0.835), v3(0.0, 1.475, 0.745), v3(0.0, 1.395, 0.64), v3(0.0, 1.36, 0.53)];
    let nb = ["DEF-neck.004", "DEF-neck.004", "DEF-neck.003", "DEF-neck.002", "DEF-neck.001", "DEF-neck.001", "DEF-spine.006"];
    for k in 0..7 {
        let (p, d) = along(&neck, (k as f32 + 0.35) / 7.0);
        let mut c = Clay::new();
        let long = 0.112;
        let up = v3(0.0, d.z, -d.y);
        match k {
            // атлант: широкі крила
            0 => {
                c.link(p, d, long * 0.75, 0.033, up * 0.012, 0.012);
                for (s, _) in side {
                    c.loft(&[(p + v3(s * 0.025, 0.0, 0.0), 0.034, 0.008), (p + v3(s * 0.055, 0.0, 0.0) - d * 0.008, 0.042, 0.006), (p + v3(s * 0.082, 0.0, 0.0) - d * 0.018, 0.03, 0.005)], d);
                }
            }
            // осьовий: високий гребінь
            1 => c.link(p, d, long * 1.1, 0.033, up * 0.045, 0.03),
            _ => {
                c.link(p, d, long, 0.034 + 0.0015 * k as f32, up * (0.012 + 0.004 * (k - 2) as f32), 0.042);
                for (s, _) in side {
                    c.twig(p + v3(s * 0.045, 0.0, 0.0) - up * 0.01, p + v3(s * 0.055, 0.0, 0.0) - up * 0.035 - d * 0.03, 0.01, 0.006);
                }
            }
        }
        out.push((nb[k], c.done(&m)));
    }

    // ---------- спина: хребці й ребра ----------
    let back = [v3(0.0, 1.355, 0.5), v3(0.0, 1.335, 0.36), v3(0.0, 1.335, 0.18), v3(0.0, 1.345, 0.0), v3(0.0, 1.365, -0.18), v3(0.0, 1.39, -0.36)];
    let on = |z: f32| if z > 0.3 { 0 } else if z > 0.1 { 1 } else if z > -0.09 { 2 } else if z > -0.26 { 3 } else { 4 };
    let sb = ["DEF-spine.006", "DEF-spine.005", "DEF-spine.004", "DEF-spine.003", "DEF-spine.002"];
    let mut cs: Vec<Clay> = sb.iter().map(|_| Clay::new()).collect();
    let mut ends = [vec![], vec![]];
    for k in 0..23 {
        let t = k as f32 / 22.5;
        let (p, d) = along(&back, t);
        let i = on(p.z);
        let loin = k >= 17;
        // холка: найвищі відростки над лопатками, назад вони нижчі
        let h = if loin { 0.05 } else { 0.055 + 0.075 * (1.0 - ((k as f32 - 5.0) / 6.5).abs()).max(0.0) };
        cs[i].link(p, d, 0.038, 0.021, v3(0.0, h, if loin { 0.012 } else { -0.3 * h }), if loin { 0.085 } else { 0.022 });
        if k < 17 {
            let r = k as f32 / 16.0;
            // широчінь і глибина грудної клітки
            let w = 0.105 + 0.13 * (r * 2.1).min(1.0).powf(0.8) - 0.03 * (r - 0.6).max(0.0) / 0.4;
            let low = lerp(168.0, 96.0, ss(0.3, 1.0, r));
            let (cy, hh) = (1.135 + 0.02 * r, 0.225);
            for (s, j) in side {
                let at = |q: f32| {
                    let a = rad(lerp(16.0, low, q));
                    v3(s * w * a.sin().max(0.0).powf(0.85), cy + hh * a.cos(), p.z + 0.012 - (0.06 + 0.09 * r) * (q * PI * 0.62).sin() + 0.05 * (1.0 - r) * q * q)
                };
                let l: Vec<Cut> = (0..=14)
                    .map(|q| {
                        let q = q as f32 / 14.0;
                        (at(q), 0.0115 * (1.0 - 0.25 * q) * if q < 0.05 { 0.8 } else { 1.0 }, 0.0065)
                    })
                    .collect();
                cs[i].loft(&l, Vector3::BACK);
                cs[i].knob(at(0.0), v3(0.013, 0.012, 0.012));
                ends[j].push((at(1.0), i));
            }
        }
    }
    // реброва дуга: хрящі збирають кінці задніх ребер до грудини
    let keel = [v3(0.0, 1.03, 0.6), v3(0.0, 0.95, 0.5), v3(0.0, 0.912, 0.34), v3(0.0, 0.902, 0.16), v3(0.0, 0.908, 0.08)];
    cs[0].loft(&[(keel[0], 0.01, 0.018), (keel[1], 0.014, 0.024), (keel[2], 0.02, 0.016)], Vector3::RIGHT);
    cs[1].loft(&[(keel[2], 0.02, 0.016), (keel[3], 0.024, 0.01), (keel[4], 0.012, 0.005)], Vector3::RIGHT);
    for l in &ends {
        for (k, (p, i)) in l.iter().enumerate() {
            if k < 8 {
                let q = along(&keel, 0.12 + 0.1 * k as f32).0;
                cs[*i].twig(*p, q + v3(p.x.signum() * 0.012, 0.0, 0.0), 0.0075, 0.007);
            } else {
                let q = l[k - 1].0;
                cs[*i].twig(*p, q, 0.006, 0.006);
            }
        }
    }
    for (c, b) in cs.into_iter().zip(sb) {
        out.push((b, c.done(&m)));
    }

    // ---------- крижі й таз ----------
    let mut c = Clay::new();
    for k in 0..5 {
        let p = v3(0.0, 1.4 + 0.006 * k as f32, -0.4 - 0.036 * k as f32);
        c.link(p, v3(0.0, 0.1, -1.0).normalized(), 0.042, 0.024 - 0.002 * k as f32, v3(0.0, 0.055 - 0.006 * k as f32, -0.02), 0.05 - 0.008 * k as f32);
    }
    for (s, _) in side {
        // клубова кістка: крило від крижів до маклака, далі шийка до кульшового суглоба
        c.loft(&[(v3(s * 0.045, 1.47, -0.4), 0.024, 0.01), (v3(s * 0.1, 1.462, -0.375), 0.046, 0.009), (v3(s * 0.16, 1.435, -0.34), 0.046, 0.01), (v3(s * 0.205, 1.4, -0.315), 0.03, 0.014)], Vector3::BACK);
        c.loft(&[(v3(s * 0.12, 1.45, -0.375), 0.045, 0.009), (v3(s * 0.13, 1.395, -0.42), 0.032, 0.011), (v3(s * 0.138, 1.345, -0.47), 0.026, 0.016), (v3(s * 0.142, 1.305, -0.515), 0.03, 0.026)], Vector3::RIGHT);
        // сіднична: назад до горба, і лобкова: всередину
        c.loft(&[(v3(s * 0.135, 1.3, -0.52), 0.026, 0.018), (v3(s * 0.115, 1.295, -0.6), 0.022, 0.011), (v3(s * 0.1, 1.3, -0.68), 0.028, 0.012), (v3(s * 0.098, 1.32, -0.735), 0.034, 0.018)], Vector3::RIGHT);
        c.loft(&[(v3(s * 0.13, 1.29, -0.5), 0.018, 0.013), (v3(s * 0.06, 1.255, -0.49), 0.016, 0.009), (v3(0.0, 1.245, -0.5), 0.022, 0.01)], Vector3::BACK);
        c.loft(&[(v3(s * 0.1, 1.29, -0.66), 0.02, 0.009), (v3(s * 0.05, 1.262, -0.62), 0.02, 0.008), (v3(0.0, 1.248, -0.57), 0.03, 0.009)], Vector3::BACK);
    }
    out.push(("DEF-spine.001", c.done(&m)));

    // ---------- хвіст ----------
    let tail = [v3(0.0, 1.425, -0.575), v3(0.0, 1.44, -0.66), v3(0.0, 1.4, -0.75), v3(0.0, 1.3, -0.83), v3(0.0, 1.16, -0.875), v3(0.0, 1.0, -0.9), v3(0.0, 0.84, -0.9)];
    let tb = ["DEF-tail.001", "DEF-tail.002", "DEF-tail.003", "DEF-tail.004", "DEF-tail.005"];
    let mut cs: Vec<Clay> = tb.iter().map(|_| Clay::new()).collect();
    for k in 0..17 {
        let t = k as f32 / 16.6;
        let (p, d) = along(&tail, t);
        let r = lerp(0.018, 0.005, t);
        let i = if p.y > 1.42 { 0 } else if p.y > 1.38 { 1 } else if p.y > 1.27 { 2 } else if p.y > 1.12 { 3 } else { 4 };
        let h = d * 0.0205;
        cs[i].loft(&[(p - h, r * 1.1, r * 1.1), (p - h * 0.5, r * 0.75, r * 0.75), (p + h * 0.5, r * 0.72, r * 0.72), (p + h, r, r)], Vector3::RIGHT);
        if k < 7 {
            for (s, _) in side {
                cs[i].twig(p, p + v3(s * (0.036 - 0.004 * k as f32), 0.0, 0.0), 0.007, 0.004);
            }
        }
    }
    for (c, b) in cs.into_iter().zip(tb) {
        out.push((b, c.done(&m)));
    }

    // ---------- ноги ----------
    const LEGS: [[&str; 9]; 2] = [
        ["DEF-shoulder.R", "DEF-upper_arm.R", "DEF-forearm.R", "DEF-forefoot.R", "DEF-f_toe.R", "DEF-thigh.R", "DEF-lower_leg.R", "DEF-hind_foot.R", "DEF-r_toe.R"],
        ["DEF-shoulder.L", "DEF-upper_arm.L", "DEF-forearm.L", "DEF-forefoot.L", "DEF-f_toe.L", "DEF-thigh.L", "DEF-lower_leg.L", "DEF-hind_foot.L", "DEF-r_toe.L"],
    ];
    const HOOF: [[&str; 2]; 2] = [["DEF-f_hoof.R", "DEF-r_hoof.R"], ["DEF-f_hoof.L", "DEF-r_hoof.L"]];
    for (s, j) in side {
        let b = LEGS[j];
        let p = |x: f32, y: f32, z: f32| v3(s * x, y, z);
        // лопатка: широка вгорі, з гребенем посередині
        let mut c = Clay::new();
        let blade = [(p(0.085, 1.46, 0.36), 0.085, 0.008), (p(0.107, 1.42, 0.4), 0.092, 0.007), (p(0.135, 1.35, 0.485), 0.066, 0.008), (p(0.155, 1.285, 0.575), 0.042, 0.011), (p(0.165, 1.235, 0.645), 0.026, 0.017), (p(0.167, 1.21, 0.68), 0.03, 0.024)];
        c.loft(&blade, v3(0.0, 0.62, 0.78));
        c.loft(&[(p(0.1, 1.45, 0.375), 0.006, 0.007), (p(0.134, 1.4, 0.43), 0.008, 0.014), (p(0.158, 1.33, 0.52), 0.007, 0.013), (p(0.168, 1.265, 0.61), 0.005, 0.006)], v3(0.0, 0.62, 0.78));
        c.knob(p(0.16, 1.225, 0.705), v3(0.016, 0.016, 0.016));
        out.push((b[0], c.done(&m)));
        // плечова
        let mut c = Clay::new();
        c.long(p(0.167, 1.195, 0.69), p(0.166, 0.985, 0.645), 0.026, 0.045, 0.037, v3(s * 0.006, 0.0, -0.01));
        c.knob(p(0.19, 1.19, 0.715), v3(0.02, 0.03, 0.022));
        c.loft(&[(p(0.19, 1.14, 0.68), 0.012, 0.014), (p(0.197, 1.1, 0.67), 0.014, 0.012), (p(0.186, 1.05, 0.66), 0.006, 0.008)], Vector3::BACK);
        out.push((b[1], c.done(&m)));
        // променева й ліктьова з відростком назад
        let mut c = Clay::new();
        c.long(p(0.168, 0.95, 0.655), p(0.156, 0.575, 0.637), 0.023, 0.037, 0.035, v3(0.0, 0.0, 0.012));
        c.loft(&[(p(0.168, 1.035, 0.565), 0.014, 0.02), (p(0.168, 1.015, 0.58), 0.013, 0.022), (p(0.168, 0.965, 0.61), 0.013, 0.02), (p(0.167, 0.88, 0.622), 0.01, 0.012), (p(0.165, 0.76, 0.622), 0.006, 0.006)], Vector3::RIGHT);
        out.push((b[2], c.done(&m)));
        // зап'ясток двома рядами, п'ясткова, грифельні, сесамоподібні
        let mut c = Clay::new();
        for (y, w) in [(0.552, 0.021), (0.526, 0.02)] {
            for x in [-1.0f32, 0.0, 1.0] {
                c.knob(p(0.156 + x * w * 0.95, y, 0.638 + 0.006 * (1.0 - x.abs())), v3(0.0135, 0.0145, 0.026));
            }
        }
        c.loft(&[(p(0.165, 0.555, 0.61), 0.007, 0.016), (p(0.17, 0.557, 0.585), 0.008, 0.02), (p(0.17, 0.556, 0.573), 0.006, 0.014)], Vector3::RIGHT);
        c.long(p(0.156, 0.505, 0.637), p(0.167, 0.205, 0.625), 0.0185, 0.031, 0.0275, Vector3::ZERO);
        for x in [-1.0f32, 1.0] {
            c.twig(p(0.157 + x * 0.018, 0.5, 0.618), p(0.163 + x * 0.013, 0.3, 0.612), 0.0085, 0.004);
            c.knob(p(0.167 + x * 0.013, 0.193, 0.597), v3(0.0105, 0.016, 0.0105));
        }
        out.push((b[3], c.done(&m)));
        // путова й вінцева
        let toe = |c: &mut Clay, a: Vector3, z: Vector3| {
            let k = a.lerp(z, 0.62);
            c.long(a, k, 0.018, 0.0265, 0.022, Vector3::ZERO);
            c.long(a.lerp(z, 0.7), z, 0.021, 0.0245, 0.0255, Vector3::ZERO);
        };
        let hoof = |a: Vector3| {
            // рогова капсула: вузька вгорі, розхилена донизу, зрізана рівно
            let mut c = Clay::new();
            let f = |t: f32| v3(a.x, lerp(a.y, 0.006, t), a.z + 0.036 * t);
            c.loft(&[(f(0.0), 0.031, 0.03), (f(0.12), 0.036, 0.037), (f(0.5), 0.043, 0.046), (f(1.0), 0.051, 0.056)], Vector3::RIGHT);
            c.done(&horn)
        };
        let mut c = Clay::new();
        toe(&mut c, p(0.167, 0.178, 0.628), p(0.162, 0.078, 0.673));
        out.push((b[4], c.done(&m)));
        out.push((HOOF[j][0], hoof(p(0.161, 0.075, 0.676))));
        // стегнова, великий вертлюг, колінна чашечка
        let mut c = Clay::new();
        c.knob(p(0.15, 1.3, -0.51), v3(0.028, 0.028, 0.028));
        c.long(p(0.172, 1.27, -0.505), p(0.18, 0.99, -0.44), 0.029, 0.045, 0.045, v3(0.0, 0.0, -0.008));
        c.loft(&[(p(0.198, 1.31, -0.54), 0.014, 0.018), (p(0.2, 1.27, -0.53), 0.018, 0.022), (p(0.196, 1.2, -0.505), 0.01, 0.014)], Vector3::RIGHT);
        c.knob(p(0.18, 1.0, -0.388), v3(0.021, 0.028, 0.014));
        out.push((b[5], c.done(&m)));
        // велика й мала гомілкові
        let mut c = Clay::new();
        c.long(p(0.18, 0.95, -0.455), p(0.187, 0.62, -0.742), 0.025, 0.046, 0.033, v3(0.0, 0.012, 0.012));
        c.loft(&[(p(0.18, 0.945, -0.42), 0.012, 0.014), (p(0.181, 0.89, -0.465), 0.009, 0.016), (p(0.183, 0.82, -0.54), 0.005, 0.008)], Vector3::RIGHT);
        c.twig(p(0.212, 0.93, -0.475), p(0.202, 0.77, -0.625), 0.0085, 0.004);
        out.push((b[6], c.done(&m)));
        // п'ятковий горб, заплесно, плеснова
        let mut c = Clay::new();
        c.loft(&[(p(0.188, 0.7, -0.835), 0.016, 0.018), (p(0.189, 0.675, -0.822), 0.013, 0.017), (p(0.19, 0.62, -0.795), 0.014, 0.021), (p(0.19, 0.57, -0.782), 0.018, 0.02)], Vector3::RIGHT);
        for x in [-1.0f32, 1.0] {
            c.knob(p(0.187 + x * 0.013, 0.602, -0.755), v3(0.014, 0.024, 0.026));
            c.knob(p(0.188 + x * 0.014, 0.563, -0.765), v3(0.0165, 0.0115, 0.026));
            c.knob(p(0.188 + x * 0.013, 0.543, -0.768), v3(0.0165, 0.0105, 0.025));
        }
        c.long(p(0.188, 0.525, -0.768), p(0.188, 0.205, -0.798), 0.0185, 0.031, 0.0275, Vector3::ZERO);
        for x in [-1.0f32, 1.0] {
            c.twig(p(0.188 + x * 0.018, 0.52, -0.788), p(0.188 + x * 0.013, 0.3, -0.808), 0.0085, 0.004);
            c.knob(p(0.188 + x * 0.013, 0.193, -0.826), v3(0.0105, 0.016, 0.0105));
        }
        out.push((b[7], c.done(&m)));
        let mut c = Clay::new();
        toe(&mut c, p(0.188, 0.178, -0.795), p(0.188, 0.078, -0.742));
        out.push((b[8], c.done(&m)));
        out.push((HOOF[j][1], hoof(p(0.188, 0.075, -0.738))));
    }
    out
}
