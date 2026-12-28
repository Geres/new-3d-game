//! Кузня форм: складає великі речі земель із брусів, труб, брил і готових частин в одну модель.
use crate::art;
use crate::util::*;
use godot::classes::base_material_3d::{Feature, Flags, ShadingMode, TextureParam};
use godot::classes::mesh::PrimitiveType;
use godot::classes::*;
use godot::prelude::*;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

thread_local!(static MATS: RefCell<HashMap<&'static str, Gd<Material>>> = RefCell::new(HashMap::new()));
pub fn drop_all() {
    MATS.with(|m| m.borrow_mut().clear());
}

/// Дошки: верхня смуга карти дерева, вирізана в окрему текстуру.
fn planks() -> Gd<Texture2D> {
    let t = res::<Texture2D>("res://assets/village/T_WoodTrim_BaseColor.jpg");
    let Some(mut im) = t.get_image() else { return t };
    if im.is_compressed() {
        im.decompress();
    }
    let w = im.get_width();
    let mut im = im.get_region(Rect2i::new(Vector2i::new(0, 0), Vector2i::new(w, w * 30 / 100))).unwrap();
    im.resize(1024, 512);
    im.generate_mipmaps();
    ImageTexture::create_from_image(&im).map_or(t, |t| t.upcast())
}
/// Спільні матеріали; барву дає вершина.
pub fn stuff(k: &'static str) -> Gd<Material> {
    if let Some(m) = MATS.with(|m| m.borrow().get(k).cloned()) {
        return m;
    }
    let mut m = StandardMaterial3D::new_gd();
    m.set_flag(Flags::ALBEDO_FROM_VERTEX_COLOR, true);
    m.set_albedo(rgb(2.0, 2.0, 2.0));
    m.set_roughness(0.92);
    m.set_specular(0.2);
    let mut skin = |tex: Gd<Texture2D>, bump: Option<&str>, scale: f32| {
        m.set_texture(TextureParam::ALBEDO, &tex);
        if let Some(b) = bump {
            m.set_feature(Feature::NORMAL_MAPPING, true);
            m.set_texture(TextureParam::NORMAL, &res::<Texture2D>(b));
        }
        m.set_flag(Flags::UV1_USE_TRIPLANAR, true);
        m.set_flag(Flags::UV1_USE_WORLD_TRIPLANAR, true);
        m.set_uv1_scale(Vector3::ONE * scale);
        m.set_uv1_triplanar_blend_sharpness(4.0);
    };
    let t = |p: &str| res::<Texture2D>(&format!("res://assets/{p}"));
    match k {
        "rock" => skin(t("nature/Rocks_Diffuse.jpg"), Some("res://assets/nature/Rocks_Normal.jpg"), 0.16),
        "stone" => skin(t("village/T_Brick_BaseColor.jpg"), Some("res://assets/village/T_Brick_Normal.jpg"), 0.3),
        "cobble" => skin(t("village/T_UnevenBrick_BaseColor.jpg"), Some("res://assets/village/T_UnevenBrick_Normal.jpg"), 0.34),
        "wood" => skin(planks(), None, 0.55),
        "bark" => skin(t("nature/Bark_TwistedTree.jpg"), Some("res://assets/nature/Bark_TwistedTree_Normal.jpg"), 0.14),
        "pale" => skin(t("nature/Bark_DeadTree.jpg"), Some("res://assets/nature/Bark_DeadTree_Normal.jpg"), 0.1),
        "plaster" => skin(t("village/T_Plaster_BaseColor.jpg"), Some("res://assets/village/T_Plaster_Normal.jpg"), 0.3),
        "tile" => skin(t("village/T_RoundTiles_BaseColor.jpg"), Some("res://assets/village/T_RoundTiles_Normal.jpg"), 0.35),
        "cloth" => {
            skin(t("props/Canvas_BaseColor.jpg"), Some("res://assets/props/Canvas_Normal.jpg"), 0.6);
            m.set_cull_mode(base_material_3d::CullMode::DISABLED);
        }
        "metal" => {
            skin(art::noise_tex(256, 0.02, 5, Some([rgb(0.55, 0.5, 0.47), rgb(1.0, 1.0, 1.0)])).upcast(), None, 0.22);
            m.set_metallic(0.55);
            m.set_roughness(0.52);
            m.set_specular(0.5);
        }
        "glass" => {
            m.set_roughness(0.06);
            m.set_specular(0.7);
            m.set_metallic(0.1);
        }
        "glow" => {
            m.set_shading_mode(ShadingMode::UNSHADED);
            m.set_albedo(rgb(2.9, 2.9, 2.9));
        }
        _ => {}
    }
    let m: Gd<Material> = m.upcast();
    MATS.with(|q| q.borrow_mut().insert(k, m.clone()));
    m
}

/// Випадок із сталим насінням, який можна кидати просто в аргументах.
pub struct Rand(Cell<u64>);
impl Rand {
    pub fn next(&self) -> f32 {
        let mut x = self.0.get();
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0.set(x);
        (x >> 40) as f32 / 16777216.0
    }
    pub fn range(&self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.next()
    }
    pub fn pick<T: Copy>(&self, l: &[T]) -> T {
        l[(self.next() * l.len() as f32) as usize % l.len()]
    }
}

/// Барва вершини не буває ясніша за одиницю: матеріали вдвічі світліші, а барви вдвічі темніші.
fn half(c: Color) -> Color {
    rgba(c.r * 0.5, c.g * 0.5, c.b * 0.5, c.a)
}

pub struct Forge {
    tools: indexmap::IndexMap<&'static str, Gd<SurfaceTool>>,
    parts: Vec<(art::Part, Color)>,
    pub d: Rand,
}
impl Forge {
    pub fn new(seed: u64) -> Forge {
        let d = Rand(Cell::new(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x51_7C_C1B7_2722_0A95));
        (0..5).for_each(|_| {
            d.next();
        });
        Forge { tools: Default::default(), parts: vec![], d }
    }
    fn tool(&mut self, k: &'static str) -> &mut Gd<SurfaceTool> {
        self.tools.entry(k).or_insert_with(|| {
            let mut s = SurfaceTool::new_gd();
            s.begin(PrimitiveType::TRIANGLES);
            s
        })
    }
    /// Готова модель із наборів, забарвлена.
    pub fn asset(&mut self, key: &str, t: Transform3D, tone: Color) {
        self.parts.push(((key.into(), t), tone));
    }
    /// Чотирикутник за годинниковою стрілкою, якщо дивитися спереду.
    pub fn quad(&mut self, k: &'static str, q: [Vector3; 4], c: Color) {
        let n = (q[2] - q[0]).cross(q[1] - q[0]).normalized_or_zero();
        let s = self.tool(k);
        for i in [0, 1, 2, 0, 2, 3] {
            s.set_color(half(c));
            s.set_normal(n);
            s.add_vertex(q[i]);
        }
    }
    pub fn tri(&mut self, k: &'static str, q: [Vector3; 3], c: Color) {
        let n = (q[2] - q[0]).cross(q[1] - q[0]).normalized_or_zero();
        let s = self.tool(k);
        for v in q {
            s.set_color(half(c));
            s.set_normal(n);
            s.add_vertex(v);
        }
    }
    /// Брус із середини `t`, звужений догори в `top` разів.
    pub fn wedge(&mut self, k: &'static str, t: Transform3D, size: Vector3, top: f32, c: Color) {
        let h = size * 0.5;
        let p = |x: f32, y: f32, z: f32| {
            let w = if y > 0.0 { top } else { 1.0 };
            t * v3(x * h.x * w, y * h.y, z * h.z * w)
        };
        let f = [
            [p(-1.0, 1.0, 1.0), p(1.0, 1.0, 1.0), p(1.0, -1.0, 1.0), p(-1.0, -1.0, 1.0)],
            [p(1.0, 1.0, -1.0), p(-1.0, 1.0, -1.0), p(-1.0, -1.0, -1.0), p(1.0, -1.0, -1.0)],
            [p(1.0, 1.0, 1.0), p(1.0, 1.0, -1.0), p(1.0, -1.0, -1.0), p(1.0, -1.0, 1.0)],
            [p(-1.0, 1.0, -1.0), p(-1.0, 1.0, 1.0), p(-1.0, -1.0, 1.0), p(-1.0, -1.0, -1.0)],
            [p(-1.0, 1.0, -1.0), p(1.0, 1.0, -1.0), p(1.0, 1.0, 1.0), p(-1.0, 1.0, 1.0)],
            [p(-1.0, -1.0, 1.0), p(1.0, -1.0, 1.0), p(1.0, -1.0, -1.0), p(-1.0, -1.0, -1.0)],
        ];
        for q in f {
            self.quad(k, q, c);
        }
    }
    pub fn block(&mut self, k: &'static str, t: Transform3D, size: Vector3, c: Color) {
        self.wedge(k, t, size, 1.0, c);
    }
    /// Брус від точки до точки.
    pub fn beam(&mut self, k: &'static str, a: Vector3, b: Vector3, w: f32, h: f32, c: Color) {
        let d = b - a;
        self.block(k, xform(aim(d), (a + b) * 0.5), v3(w, h, d.length()), c);
    }
    /// Труба вздовж ламаної: у кожній точці свій радіус. `rough` робить обвід нерівним.
    pub fn tube(&mut self, k: &'static str, p: &[(Vector3, f32)], seg: usize, rough: f32, c: Color) {
        if p.len() < 2 {
            return;
        }
        let ph = self.d.next() * TAU;
        let mut rows: Vec<Vec<(Vector3, Vector3)>> = vec![];
        let mut side = v3(1.0, 0.0, 0.0);
        for (i, (o, r)) in p.iter().enumerate() {
            let d = (p[(i + 1).min(p.len() - 1)].0 - p[i.saturating_sub(1)].0).normalized_or_zero();
            let s = side - d * side.dot(d);
            side = if s.length() < 0.05 { d.cross(v3(0.3, 0.2, 0.9)).normalized_or_zero() } else { s.normalized() };
            let up = d.cross(side);
            rows.push((0..=seg).map(|j| {
                let a = TAU * (j % seg) as f32 / seg as f32;
                let w = 1.0 + rough * ((a * 3.0 + ph + i as f32 * 0.7).sin() * 0.6 + (a * 5.0 - ph * 2.0 + i as f32 * 1.3).sin() * 0.4);
                let n = side * a.cos() + up * a.sin();
                (*o + n * (*r * w), n)
            }).collect());
        }
        let s = self.tool(k);
        for q in rows.windows(2) {
            for j in 0..seg {
                for (u, v) in [(0, 0), (1, 0), (1, 1), (0, 0), (1, 1), (0, 1)] {
                    let (a, n) = q[u][j + v];
                    s.set_color(half(c));
                    s.set_normal(n);
                    s.add_vertex(a);
                }
            }
        }
        // торці
        for (e, back) in [(0usize, true), (p.len() - 1, false)] {
            if p[e].1 < 0.02 {
                continue;
            }
            for j in 0..seg {
                let (a, b) = (rows[e][j].0, rows[e][j + 1].0);
                let q = if back { [p[e].0, a, b] } else { [p[e].0, b, a] };
                self.tri(k, q, c);
            }
        }
    }
    /// Стовп або диск: радіуси низу й верху.
    pub fn drum(&mut self, k: &'static str, base: Vector3, r0: f32, r1: f32, h: f32, seg: usize, c: Color) {
        self.tube(k, &[(base, r0), (base + v3(0.0, h, 0.0), r1)], seg, 0.0, c);
    }
    /// Брила: куля, пом'ята випадком; `flat` стесує низ і верх.
    pub fn lump(&mut self, k: &'static str, t: Transform3D, r: Vector3, rough: f32, seg: usize, c: Color) {
        let (n, m) = (seg.max(5), (seg / 2 + 1).max(3));
        let ph: [f32; 6] = std::array::from_fn(|_| self.d.next() * TAU);
        let at = |i: usize, j: usize| {
            let (a, b) = (TAU * (i % n) as f32 / n as f32, PI * j as f32 / m as f32);
            let d = v3(a.cos() * b.sin(), b.cos(), a.sin() * b.sin());
            let w = 1.0 + rough * ((d.x * 3.1 + ph[0]).sin() * (d.z * 2.7 + ph[1]).cos() + 0.6 * (d.y * 5.3 + ph[2] + d.x * 2.0).sin() + 0.45 * (d.z * 7.1 + ph[3]).sin() * (d.x * 6.3 + ph[4]).cos() + 0.3 * (d.y * 9.0 + ph[5]).cos());
            t * v3(d.x * r.x * w, d.y * r.y * w, d.z * r.z * w)
        };
        for j in 0..m {
            for i in 0..n {
                let (a, b, e, f) = (at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1));
                if j > 0 {
                    self.tri(k, [a, e, b], c);
                }
                if j + 1 < m {
                    self.tri(k, [a, f, e], c);
                }
            }
        }
    }
    /// Гострий кристал чи уламок: шестигранний стрижень із косим верхом.
    pub fn shard(&mut self, k: &'static str, t: Transform3D, r: f32, h: f32, c: Color) {
        let tip = t * v3(r * 0.25, h, r * 0.15);
        let ring = |y: f32, w: f32| -> Vec<Vector3> { (0..6).map(|i| { let a = TAU * i as f32 / 6.0; t * v3(a.cos() * r * w, y, a.sin() * r * w) }).collect() };
        let (lo, hi) = (ring(0.0, 0.75), ring(h * 0.68, 1.0));
        for i in 0..6 {
            let j = (i + 1) % 6;
            let k2 = if i % 2 == 0 { c } else { times(c, 0.82).with_alpha(c.a) };
            self.quad(k, [hi[j], hi[i], lo[i], lo[j]], k2);
            self.tri(k, [tip, hi[i], hi[j]], k2);
        }
    }
    pub fn mesh(self) -> Gd<ArrayMesh> {
        let mut am = ArrayMesh::new_gd();
        let mut tones: Vec<(Color, Vec<art::Part>)> = vec![];
        for (p, c) in self.parts {
            match tones.iter_mut().find(|q| q.0 == c) {
                Some(q) => q.1.push(p),
                None => tones.push((c, vec![p])),
            }
        }
        for (c, l) in tones {
            let n = art::merged(&l, c);
            if let Some(m) = n.get_mesh() {
                for i in 0..m.get_surface_count() {
                    let mut st = SurfaceTool::new_gd();
                    st.create_from(&m, i);
                    st.commit_ex().existing(&am).done();
                    let k = am.get_surface_count() - 1;
                    am.surface_set_material(k, m.surface_get_material(i).as_ref());
                }
            }
            n.free();
        }
        for (k, mut s) in self.tools {
            s.index();
            // дотичні потрібні рельєфу на рівних гранях
            s.commit_ex().existing(&am).done();
            let i = am.get_surface_count() - 1;
            am.surface_set_material(i, &stuff(k));
        }
        am
    }
}
/// Поворот, за якого вісь z дивиться вздовж `d`.
pub fn aim(d: Vector3) -> Basis {
    let z = d.normalized_or_zero();
    let up = if z.y.abs() > 0.98 { v3(1.0, 0.0, 0.0) } else { Vector3::UP };
    let x = up.cross(z).normalized_or_zero();
    Basis::from_cols(x, z.cross(x), z)
}
