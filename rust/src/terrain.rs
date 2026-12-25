//! Рельєф чотирьох земель: висоти, дороги, річка, поверхня.
use crate::util::*;
use godot::classes::mesh::PrimitiveType;
use godot::classes::*;
use godot::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

const H: i32 = 128;
const N: usize = 257;
pub const WATER: f32 = -0.15;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Land {
    Home,
    City,
    Crypt,
    Snow,
}
impl Land {
    pub fn of(id: &str) -> Land {
        match id {
            "city" => Land::City,
            "crypt" => Land::Crypt,
            "snow" => Land::Snow,
            _ => Land::Home,
        }
    }
}

/// Рівні майданчики: x, z, радіус, спад, висота.
const FLATS: &[[f32; 5]] = &[[-30.0, 22.0, 25.0, 16.0, 3.4], [0.0, 84.0, 9.0, 12.0, 4.0], [56.0, 46.0, 17.0, 15.0, 4.2], [-22.0, -84.0, 24.0, 24.0, 9.5], [18.0, -43.0, 13.0, 12.0, 2.0], [-86.0, -4.0, 8.0, 12.0, 6.0], [-64.0, 60.0, 17.0, 14.0, 4.4], [50.0, 8.0, 13.0, 11.0, 4.0], [-66.0, -78.0, 13.0, 12.0, 6.5], [30.0, 66.0, 7.0, 8.0, 4.2]];
pub const SNOW_FLATS: &[[f32; 5]] = &[[0.0, 94.0, 12.0, 12.0, 4.0], [-28.0, 60.0, 21.0, 14.0, 4.5], [36.0, 62.0, 8.0, 9.0, 5.0], [0.0, 28.0, 17.0, 10.0, 5.5], [-60.0, -4.0, 20.0, 12.0, 2.5], [58.0, -4.0, 17.0, 10.0, 8.0], [0.0, -28.0, 18.0, 10.0, 7.0], [0.0, -60.0, 24.0, 12.0, 8.0], [0.0, -92.0, 22.0, 9.0, 10.2]];
type Line = &'static [[f32; 2]];
const SNOW_ROADS: &[Line] = &[&[[0.0, 96.0], [-4.0, 76.0], [-14.0, 62.0], [-8.0, 46.0], [0.0, 28.0], [0.0, 4.0], [0.0, -14.0], [0.0, -44.0], [0.0, -90.0]], &[[-14.0, 62.0], [10.0, 66.0], [34.0, 62.0]], &[[0.0, 8.0], [-18.0, 2.0], [-42.0, -4.0]], &[[0.0, 8.0], [22.0, 4.0], [44.0, -4.0]]];
const ROADS: &[Line] = &[&[[2.0, 88.0], [-3.0, 66.0], [-8.0, 48.0], [-22.0, 32.0], [-18.0, 14.0], [2.0, -2.0], [18.0, -10.0], [18.0, -31.0], [8.0, -52.0], [-14.0, -64.0], [-22.0, -80.0]], &[[-8.0, 48.0], [16.0, 54.0], [38.0, 48.0], [54.0, 46.0]], &[[-22.0, 32.0], [-36.0, 24.0], [-48.0, 18.0]]];
const RIVER: Line = &[[-140.0, -66.0], [-92.0, -44.0], [-46.0, -30.0], [-6.0, -25.0], [18.0, -21.0], [46.0, -14.0], [86.0, -20.0], [140.0, -36.0]];
/// Уступи міста: z, висота, сходи (x, півширина).
pub const CITY_STEPS: &[(f32, f32, &[[f32; 2]])] = &[(-12.0, 2.1, &[[0.0, 5.0], [12.5, 1.9], [-27.0, 3.0]]), (-38.0, 2.1, &[[0.0, 5.0], [27.0, 3.0]])];

pub struct Terrain {
    pub land: Land,
    hm: Vec<f32>,
    road: Vec<f32>,
    riv: Vec<f32>,
}
thread_local!(static CUR: RefCell<Option<Rc<Terrain>>> = const { RefCell::new(None) });
/// Земля, на якій зараз стоїть гра.
pub fn ground() -> Rc<Terrain> {
    CUR.with(|c| c.borrow().clone()).expect("землю ще не створено")
}
/// Висота поверхні.
pub fn y(x: f32, z: f32) -> f32 {
    ground().height(x, z)
}
pub fn on(x: f32, z: f32) -> Vector3 {
    v3(x, y(x, z), z)
}

/// Відстань до найближчої з ліній для кожної клітинки (у межах `reach`).
fn near(lines: &[Line], reach: i32) -> Vec<f32> {
    let mut out = vec![99.0; N * N];
    for l in lines {
        let mut c = Curve2D::new_gd();
        for i in 0..l.len() {
            let p = |i: usize| v2(l[i][0], l[i][1]);
            let t = (p((i + 1).min(l.len() - 1)) - p(i.saturating_sub(1))) / 6.0;
            c.add_point_ex(p(i)).in_(-t).out(t).done();
        }
        c.set_bake_interval(1.5);
        for q in c.get_baked_points().as_slice() {
            let (cx, cz) = (q.x.round() as i32 + H, q.y.round() as i32 + H);
            for z in (cz - reach).max(0)..=(cz + reach).min(N as i32 - 1) {
                for x in (cx - reach).max(0)..=(cx + reach).min(N as i32 - 1) {
                    let d = v2((x - H) as f32, (z - H) as f32).distance_to(*q);
                    let i = z as usize * N + x as usize;
                    out[i] = d.min(out[i]);
                }
            }
        }
    }
    out
}
fn noise(seed: i32, freq: f32, oct: i32) -> impl Fn(f32, f32) -> f32 {
    let mut n = FastNoiseLite::new_gd();
    n.set_seed(seed);
    n.set_frequency(freq);
    n.set_fractal_octaves(oct);
    move |x, z| n.get_noise_2d(x, z)
}

impl Terrain {
    /// Рахує висоти, додає поверхню й тіло для зіткнень у `root` і робить цю землю поточною.
    pub fn build(land: Land, root: &mut Gd<Node3D>) -> Rc<Terrain> {
        let mut t = Terrain { land, hm: vec![0.0; N * N], road: vec![99.0; N * N], riv: vec![99.0; N * N] };
        let (n1, n2) = match land {
            Land::Home => (noise(7, 0.011, 3), noise(21, 0.06, 2)),
            Land::Snow => (noise(19, 0.012, 4), noise(5, 0.07, 5)),
            _ => (noise(19, 0.014, 5), noise(5, 0.07, 5)),
        };
        match land {
            Land::Home => {
                t.road = near(ROADS, 12);
                t.riv = near(&[RIVER], 26);
            }
            Land::Snow => t.road = near(SNOW_ROADS, 12),
            _ => {}
        }
        for z in 0..N {
            for x in 0..N {
                let (wx, wz) = ((x as i32 - H) as f32, (z as i32 - H) as f32);
                let i = z * N + x;
                let fine = n2(wx, wz);
                t.hm[i] = match land {
                    Land::Home => t.home(wx, wz, i, fine, &n1),
                    Land::Snow => t.snow(wx, wz, i, fine, &n1),
                    Land::City => t.city(wx, wz, i, fine, &n1),
                    Land::Crypt => t.crypt(wx, wz, i),
                };
            }
        }
        let t = Rc::new(t);
        CUR.with(|c| *c.borrow_mut() = Some(t.clone()));
        t.surface(root);
        t
    }

    fn home(&self, wx: f32, wz: f32, i: usize, fine: f32, n1: &impl Fn(f32, f32) -> f32) -> f32 {
        let mut h = (4.2 + n1(wx, wz) * 7.0 + fine * 0.9).max(1.0 + fine * 0.3);
        let r = ss(98.0, 128.0, wx.abs().max(wz.abs()) + n1(wx * 2.0, wz * 2.0) * 10.0);
        h += r * 30.0 + r * fine * 14.0;
        for f in FLATS {
            h = lerp(h, f[4] + fine * 0.35, ss(f[2] + f[3], f[2] * 0.8, dist2(wx, wz, f[0], f[1])));
        }
        h -= ss(2.6, 0.8, self.road[i]) * 0.16;
        let rd = self.riv[i] + fine * 1.5;
        h = lerp(h, 0.75 + fine * 0.3, ss(24.0, 8.5, rd));
        h = lerp(h, -2.2, ss(7.0, 3.0, rd));
        // насипи, що ведуть на міст
        let bx = ss(6.5, 2.8, (wx - 18.0).abs());
        let over = if wz > -20.5 { wz + 9.0 } else { -32.0 - wz };
        if bx > 0.0 && over > 0.0 {
            h = lerp(h, h.max(1.42), bx * ss(11.0, 2.0, over));
        }
        h
    }
    fn snow(&mut self, wx: f32, wz: f32, i: usize, fine: f32, n1: &impl Fn(f32, f32) -> f32) -> f32 {
        let mut h = (6.0 + n1(wx, wz) * 13.0 + fine).max(1.8 + fine * 0.4);
        h += ss(100.0, 124.0, wx.abs().max(wz.abs()) + n1(wx * 2.0, wz * 2.0) * 8.0) * 34.0 * (1.0 + fine);
        if wx.abs() > 24.0 && wz < -40.0 {
            h += ss(24.0, 40.0, wx.abs()) * 9.0;
        }
        for f in SNOW_FLATS {
            h = lerp(h, f[4] + fine * 0.22, ss(f[2] + f[3], f[2] * 0.85, dist2(wx, wz, f[0], f[1])));
        }
        // підйом на тронну терасу
        if wx.abs() < 24.0 && wz < -70.0 && wz > -106.0 {
            h = lerp(8.0, 10.2, ss(-74.0, -80.0, wz)) + fine * 0.1;
        }
        self.riv[i] = dist2(wx, wz, -60.0, -4.0) - 9.0 + fine * 2.0;
        h - 0.12 * ss(2.6, 0.8, self.road[i])
    }
    fn city(&mut self, wx: f32, wz: f32, i: usize, fine: f32, n1: &impl Fn(f32, f32) -> f32) -> f32 {
        let mut h = 3.0 + fine * 0.12;
        for (z, up, stairs) in CITY_STEPS {
            let w = stairs.iter().map(|c| ss(c[1] + 0.7, c[1] - 0.3, (wx - c[0]).abs())).fold(0.0, f32::max);
            let hw = lerp(0.55, 3.8, w);
            h += up * ((z + hw - wz) / (2.0 * hw)).clamp(0.0, 1.0);
        }
        let d = (wx.abs() * 1.25).max(wz.abs()) + n1(wx, wz) * 14.0;
        h += ss(86.0, 116.0, d) * 28.0 + ss(80.0, 100.0, d) * fine * 5.0;
        let mut st = wx.abs() - 5.0;
        if wz < -46.0 {
            st = st.min(v2(wx, wz + 58.0).length() - 17.0);
        }
        if wx.abs() < 44.0 {
            st = st.min((wz - 28.0).abs() - 3.5).min((wz + 24.0).abs() - 4.0);
        }
        if wz > 82.0 {
            st = 9.0;
        }
        self.road[i] = (st + 1.6 + fine * 0.8).clamp(0.0, 99.0);
        h
    }
    fn crypt(&mut self, wx: f32, wz: f32, i: usize) -> f32 {
        self.road[i] = 0.0;
        let isle = [[-9.0, -22.0], [9.0, -24.0]].iter().any(|c| dist2(wx, wz, c[0], c[1]) < 3.6);
        if wz < -12.0 && wz > -34.0 && !isle { -7.0 } else { 0.0 }
    }

    pub fn height(&self, x: f32, z: f32) -> f32 {
        let lim = N as f32 - 1.001;
        let (fx, fz) = ((x + H as f32).clamp(0.0, lim), (z + H as f32).clamp(0.0, lim));
        let i = fz as usize * N + fx as usize;
        let (fx, fz) = (fx.fract(), fz.fract());
        let h = &self.hm;
        // та сама діагональ, що й у сітці
        if fx + fz <= 1.0 {
            return h[i] + (h[i + 1] - h[i]) * fx + (h[i + N] - h[i]) * fz;
        }
        h[i + N + 1] + (h[i + N] - h[i + N + 1]) * (1.0 - fx) + (h[i + 1] - h[i + N + 1]) * (1.0 - fz)
    }
    fn at(a: &[f32], x: f32, z: f32) -> f32 {
        let c = |v: f32| (v.round() as i32 + H).clamp(0, N as i32 - 1) as usize;
        a[c(z) * N + c(x)]
    }
    /// Відстань до дороги.
    pub fn road(&self, x: f32, z: f32) -> f32 {
        Self::at(&self.road, x, z)
    }
    /// Відстань до річки або озера.
    pub fn river(&self, x: f32, z: f32) -> f32 {
        Self::at(&self.riv, x, z)
    }
    pub fn normal(&self, x: f32, z: f32) -> Vector3 {
        v3(self.height(x - 0.7, z) - self.height(x + 0.7, z), 1.4, self.height(x, z - 0.7) - self.height(x, z + 0.7)).normalized()
    }
    /// Наскільки земля випалена, 0–1.
    pub fn ash(&self, x: f32, z: f32) -> f32 {
        if self.land != Land::Home {
            return 0.0;
        }
        ss(52.0, 26.0, dist2(x, z, -22.0, -84.0)).max(ss(17.0, 8.0, dist2(x, z, 56.0, 46.0)) * 0.85).max(ss(14.0, 5.0, dist2(x, z, 18.0, -43.0)) * 0.7)
    }
    /// Чи не можна сюди ступити: глибока вода або прірва.
    pub fn blocked(&self, from: Vector3, to: Vector3) -> bool {
        match self.land {
            Land::Home => from.y < 1.2 && self.height(to.x, to.z) < WATER - 0.55,
            Land::Crypt => self.height(to.x, to.z) < -1.5,
            _ => false,
        }
    }

    fn surface(&self, root: &mut Gd<Node3D>) {
        let nt = crate::art::noise_tex(512, 0.02, 5, None);
        let mut m = shader("ground");
        m.set_shader_parameter("noise", &nt.to_variant());
        m.set_shader_parameter("paved", &(if matches!(self.land, Land::City | Land::Crypt) { 1.0 } else { 0.0 }).to_variant());
        m.set_shader_parameter("snow", &(if self.land == Land::Snow { 1.0 } else { 0.0 }).to_variant());
        const C: usize = 32;
        for chunk in 0..64 {
            let (cx, cz) = (chunk % 8, chunk / 8);
            let (mut v, mut nn, mut col, mut idx) = (vec![], vec![], vec![], vec![]);
            for z in 0..=C {
                for x in 0..=C {
                    let i = (cz * C + z) * N + cx * C + x;
                    let (wx, wz) = (((cx * C + x) as i32 - H) as f32, ((cz * C + z) as i32 - H) as f32);
                    v.push(v3(wx, self.hm[i], wz));
                    nn.push(self.normal(wx, wz));
                    let dry = if self.land == Land::Home { ss(30.0, 14.0, dist2(wx, wz, -30.0, 22.0)) * 0.35 } else { 0.45 };
                    col.push(rgba(ss(3.0, 1.2, self.road[i]), self.ash(wx, wz), ss(9.5, 6.0, self.riv[i]), dry));
                }
            }
            for z in 0..C {
                for x in 0..C {
                    let a = (z * (C + 1) + x) as i32;
                    let c = C as i32;
                    idx.extend([a, a + 1, a + c + 1, a + 1, a + c + 2, a + c + 1]);
                }
            }
            let mut arr = VarArray::new();
            arr.resize(mesh::ArrayType::MAX.ord() as usize, &Variant::nil());
            arr.set(mesh::ArrayType::VERTEX.ord() as usize, &PackedVector3Array::from(v).to_variant());
            arr.set(mesh::ArrayType::NORMAL.ord() as usize, &PackedVector3Array::from(nn).to_variant());
            arr.set(mesh::ArrayType::COLOR.ord() as usize, &PackedColorArray::from(col).to_variant());
            arr.set(mesh::ArrayType::INDEX.ord() as usize, &PackedInt32Array::from(idx).to_variant());
            let mut am = ArrayMesh::new_gd();
            am.add_surface_from_arrays(PrimitiveType::TRIANGLES, &arr);
            am.surface_set_material(0, &m);
            root.add_child(&mi(&am));
        }
        let mut sh = HeightMapShape3D::new_gd();
        sh.set_map_width(N as i32);
        sh.set_map_depth(N as i32);
        sh.set_map_data(&PackedFloat32Array::from(self.hm.clone()));
        let mut b = StaticBody3D::new_alloc();
        let mut cs = CollisionShape3D::new_alloc();
        cs.set_shape(&sh);
        b.add_child(&cs);
        root.add_child(&b);
        if self.land == Land::Home {
            let mut p = PlaneMesh::new_gd();
            p.set_size(v2(256.0, 90.0));
            p.set_subdivide_width(1);
            let mut w = shader("water");
            w.set_shader_parameter("noise", &nt.to_variant());
            p.set_material(&w);
            let mut i = mi_at(&p, v3(0.0, WATER, -40.0));
            no_shadow(&mut i);
            root.add_child(&i);
        }
    }

    /// Карта землі, намальована з рельєфу й перешкод.
    pub fn map(&self, blockers: &[[f32; 3]]) -> Gd<Texture2D> {
        const S: i32 = 236;
        let mut im = Image::create(S, S, false, image::Format::RGB8).unwrap();
        for j in 0..S {
            for i in 0..S {
                let (x, z) = (i as f32 - 118.0, j as f32 - 118.0);
                let h = self.height(x, z);
                let hi = ss(12.0, 26.0, h) as f64;
                let mut c = match self.land {
                    Land::Snow => rgb(0.8, 0.84, 0.88).lerp(rgb(0.52, 0.58, 0.68), hi),
                    Land::Home => rgb(0.56, 0.53, 0.34).lerp(rgb(0.42, 0.43, 0.27), (h / 10.0).clamp(0.0, 1.0) as f64).lerp(rgb(0.62, 0.57, 0.48), ss(12.0, 22.0, h) as f64),
                    _ => rgb(0.36, 0.4, 0.45).lerp(rgb(0.24, 0.27, 0.33), ss(12.0, 24.0, h) as f64),
                };
                c = c.lerp(rgb(0.32, 0.29, 0.27), (self.ash(x, z) * 0.75) as f64);
                c = times(c, (1.0 + (self.height(x - 1.5, z - 1.5) - self.height(x + 1.5, z + 1.5)) * -0.13).clamp(0.62, 1.35));
                if self.road(x, z) < 1.7 {
                    c = rgb(0.83, 0.72, 0.5);
                }
                if h < WATER {
                    c = rgb(0.23, 0.42, 0.47);
                } else if h < WATER + 0.35 {
                    c = rgb(0.16, 0.26, 0.28);
                }
                im.set_pixel(i, j, c.with_alpha(1.0));
            }
        }
        let mut dot = |x: i32, z: i32, c: Color| {
            if x > 0 && z > 0 && x < S - 1 && z < S - 1 {
                im.set_pixel(x, z, c);
            }
        };
        for b in blockers {
            let (px, pz) = ((b[0] + 118.0) as i32, (b[1] + 118.0) as i32);
            if b[2] == 0.7 {
                (0..9).for_each(|k| dot(px + k % 3 - 1, pz + k / 3 - 1, rgb(0.55, 0.24, 0.16)));
            } else if b[2] == 0.38 && (b[0] * 7.0) as i32 % 2 == 0 {
                dot(px, pz, rgb(0.22, 0.29, 0.16));
                dot(px, pz - 1, rgb(0.27, 0.35, 0.2));
            }
        }
        im.resize_ex(944, 944).interpolation(image::Interpolation::CUBIC).done();
        ImageTexture::create_from_image(&im).unwrap().upcast()
    }
}
