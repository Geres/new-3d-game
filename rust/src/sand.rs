//! Вигорілі Піски: дюни, Сім Криниць, вартові вогні та Перша застава з вогнищем, що не гасне.
use crate::art;
use crate::db::{Look, Map};
use crate::g::{self, changed, g, gm, toast};
use crate::terrain::{SAND_FLATS, on, y};
use crate::util::*;
use crate::world::{Act, Loader, MeshPart, Puff, World, cell_free, cell_of, folk, held, noble, particles, puff};
use crate::{snd, world};
use godot::classes::base_material_3d::BillboardMode;
use godot::classes::particle_process_material::{EmissionShape, Parameter};
use godot::classes::*;
use godot::prelude::*;
use std::collections::HashSet;

const TONE: Color = Color::from_rgb(1.12, 0.94, 0.72);
const BURNT: Color = Color::from_rgb(0.62, 0.45, 0.36);
/// Середина кола вартових вогнів.
const O: Vector2 = Vector2::new(58.0, -4.0);
pub const BOWLS: usize = 5;

pub struct Sand {
    pub dust: Gd<GpuParticles3D>,
    bowls: Vec<(Gd<GpuParticles3D>, Gd<OmniLight3D>)>,
    /// Вогонь у брамі Першої застави.
    gate: Gd<Node3D>,
    gate_col: Option<Gd<CollisionShape3D>>,
    hearth: Gd<Node3D>,
}

/// Теплий відтінок каміння.
pub fn warm(m: &MeshPart) {
    for i in 0..m.0.get_surface_count() {
        if let Some(mut b) = m.0.surface_get_material(i).and_then(|x| x.try_cast::<BaseMaterial3D>().ok()) {
            b.set_albedo(rgb(1.35, 0.92, 0.62));
        }
    }
}
/// Складає одну модель із кількох: по поверхні на кожен матеріал.
fn weld(groups: &[(Gd<Material>, Vec<(Gd<Mesh>, i32, Transform3D)>)]) -> Gd<Mesh> {
    let mut am = ArrayMesh::new_gd();
    for (m, l) in groups {
        let mut st = SurfaceTool::new_gd();
        for (q, s, t) in l {
            st.append_from(q, *s, *t);
        }
        st.set_material(m);
        am = st.commit_ex().existing(&am).done().unwrap();
    }
    am.upcast()
}
fn tube(a: f32, b: f32, h: f32, seg: i32) -> Gd<Mesh> {
    let mut c = CylinderMesh::new_gd();
    c.set_bottom_radius(a);
    c.set_top_radius(b);
    c.set_height(h);
    c.set_radial_segments(seg);
    c.set_rings(1);
    c.upcast()
}
impl World {
    /// Рослини й скло, яких немає серед готових моделей.
    pub fn own_mesh(&self, n: &str) -> MeshPart {
        let id = Transform3D::IDENTITY;
        match n {
            "@Palm" => {
                let bark: Gd<Material> = paint(rgb(0.42, 0.29, 0.17)).upcast();
                let mut trunk = vec![];
                let mut top = Vector3::ZERO;
                for k in 0..7 {
                    let a = 0.05 + k as f32 * 0.035;
                    let b = Basis::from_axis_angle(v3(0.0, 0.0, 1.0), -a);
                    let step = b * v3(0.0, 0.72, 0.0);
                    trunk.push((tube(0.2 - k as f32 * 0.012, 0.15 - k as f32 * 0.01, 0.78, 7), 0, xform(b, top + step * 0.5)));
                    top += step;
                }
                let leaf = self.mesh_of("Fern_1", 6.0, 0.1, rgb(0.8, 1.0, 0.45), 0.5);
                let mut l = vec![(bark, trunk)];
                for i in 0..leaf.0.get_surface_count() {
                    let crown = (0..2)
                        .map(|k| {
                            let s = 3.9 - k as f32 * 1.1;
                            let b = Basis::from_axis_angle(v3(0.0, 1.0, 0.0), k as f32 * 0.5 + 0.2) * Basis::from_axis_angle(v3(0.0, 0.0, 1.0), -0.12);
                            (leaf.0.clone(), i, xform(b.scaled(Vector3::ONE * s), top - v3(0.0, 0.25 - k as f32 * 0.3, 0.0)) * leaf.1)
                        })
                        .collect();
                    l.push((leaf.0.surface_get_material(i).unwrap(), crown));
                }
                (weld(&l), id)
            }
            "@Cactus" => {
                let g: Gd<Material> = paint(rgb(0.2, 0.36, 0.17)).upcast();
                let up = |x: f32, y: f32, h: f32, r: f32| (tube(r, r * 0.86, h, 8), 0, mv(x, y + h * 0.5, 0.0));
                let tip = |x: f32, y: f32, r: f32| {
                    let mut b = SphereMesh::new_gd();
                    b.set_radius(r);
                    b.set_height(r * 1.6);
                    b.set_radial_segments(8);
                    b.set_rings(4);
                    (b.upcast::<Mesh>(), 0, mv(x, y, 0.0))
                };
                let side = |x: f32, y: f32, w: f32| (tube(0.13, 0.13, w, 7), 0, xform(Basis::from_axis_angle(v3(0.0, 0.0, 1.0), PI / 2.0), v3(x, y, 0.0)));
                let l = vec![up(0.0, -0.2, 2.6, 0.27), tip(0.0, 2.4, 0.235), side(0.36, 1.05, 0.55), up(0.6, 0.98, 0.95, 0.15), tip(0.6, 1.93, 0.13), side(-0.32, 1.45, 0.5), up(-0.54, 1.38, 0.6, 0.14), tip(-0.54, 1.98, 0.12)];
                (weld(&[(g, l)]), id)
            }
            _ => {
                let mut m = mat(rgba(0.55, 0.92, 0.92, 0.85), 0.05, 0.1, 0.12);
                see_through(&mut m);
                let l = [(0.0, 0.0, 2.4, 0.0), (0.4, 0.2, 1.5, 0.35), (-0.35, 0.25, 1.7, -0.3), (0.1, -0.4, 1.1, 0.2)]
                    .iter()
                    .map(|q| {
                        let mut p = PrismMesh::new_gd();
                        p.set_size(v3(0.42, q.2, 0.36));
                        (p.upcast::<Mesh>(), 0, xform(Basis::from_axis_angle(v3(0.0, 0.0, 1.0), -q.3) * Basis::from_axis_angle(Vector3::UP, q.0 * 5.0), v3(q.0, q.2 * 0.42, q.1)))
                    })
                    .collect();
                (weld(&[(m.upcast(), l)]), id)
            }
        }
    }
    pub async fn build_sand(&mut self, ld: &Loader) {
        let dust = dust();
        self.add(&dust);
        let (gate, hearth) = (node3(), node3());
        self.add(&gate);
        self.add(&hearth);
        self.sand = Some(Sand { dust, bowls: vec![], gate, gate_col: None, hearth });
        ld.step(0.35, "Насипаю дюни").await;
        self.light();
        self.sand_wood();
        ld.step(0.6, "Копаю криниці").await;
        self.sand_village();
        ld.step(0.75, "Розпалюю вогнище").await;
        self.first_outpost();
        self.fire_bowls();
        self.stones();
        self.finds();
        self.camp(36.0, 62.0, 215.0, rgb(0.72, 0.3, 0.12), rgb(0.95, 0.82, 0.55));
        self.portal(on(0.0, 97.0), rgb(1.0, 0.6, 0.25), 1.25, true);
        self.spot(Act::Gate("bog"), 0.0, 97.0, 3.0, "Увійти в портал: Тиха Драговина");
    }
    fn sand_clear(&self, x: f32, z: f32, road: f32) -> bool {
        SAND_FLATS.iter().all(|f| dist2(x, z, f[0], f[1]) >= f[2] + 1.0) && self.def.boxes.iter().all(|b| dist2(x, z, b.x, b.z) >= 3.5) && self.t.road(x, z) > road && self.quiet(x, z)
    }
    fn sand_wood(&mut self) {
        let mut k: Map<Vec<Transform3D>> = Map::new();
        let mut used = HashSet::new();
        for _ in 0..900 {
            let (x, z) = (self.rr(-120.0, 120.0), self.rr(-120.0, 120.0));
            if !self.sand_clear(x, z, 4.6) || self.t.normal(x, z).y < 0.75 || !cell_free(&used, x, z, 7.0) {
                continue;
            }
            used.insert(cell_of(x, z, 7.0));
            let n = ["@Cactus", "@Cactus", "@Cactus", "@Cactus", "@Cactus", "@Glass", "@Glass", "DeadTree_5"][self.rng.randi() as usize % 8];
            let s = self.rr(0.6, 1.25) * if n.starts_with('@') { 1.0 } else { 0.6 };
            let t = self.plant(x, z, s, 0.05, 0.08);
            k.entry(n.into()).or_default().push(t);
            self.solid(x, z, if n == "@Glass" { 0.5 * s } else { 0.32 }, 3.0);
        }
        // оазові пальми довкола криниць
        let palms = [[-44.0, 74.0], [-20.0, 77.0], [-10.5, 61.0], [-46.5, 53.0], [-33.0, 41.5], [-15.0, 46.5], [-50.0, 60.0], [-26.0, 80.5], [31.0, 70.0], [44.0, 66.0], [-7.0, 74.0], [84.0, 50.0], [75.0, 38.0], [88.0, 40.0]];
        for p in palms {
            let s = self.rr(0.85, 1.25);
            let t = self.plant(p[0], p[1], s, 0.1, 0.08);
            k.entry("@Palm".into()).or_default().push(t);
            self.solid(p[0], p[1], 0.35, 4.0);
        }
        for (n, l) in k {
            let m = if n.starts_with('@') { self.own_mesh(&n) } else { self.mesh_of(&n, 7.0, 0.0, Color::WHITE, 0.0) };
            self.scatter(&m, &l, 64.0, 0.0, true, false);
        }
        let mut rocks: Map<Vec<Transform3D>> = Map::new();
        for _ in 0..170 {
            let (x, z) = (self.rr(-116.0, 116.0), self.rr(-116.0, 116.0));
            if !self.sand_clear(x, z, 4.0) {
                continue;
            }
            let s = self.rr(0.35, 1.3) * if x.abs().max(z.abs()) > 92.0 { 2.2 } else { 1.0 };
            let n = format!("Rock_Medium_{}", self.rng.randi_range(1, 3));
            let t = self.plant(x, z, s, 0.25 * s, 0.3);
            rocks.entry(n.as_str().into()).or_default().push(t);
            self.solid(x, z, 1.35 * s, 3.0);
        }
        for (n, l) in rocks {
            let m = self.mesh_of(&n, 1.0, 0.0, Color::WHITE, 0.0);
            warm(&m);
            self.scatter(&m, &l, 64.0, 0.0, true, false);
        }
        for (n, cnt, a, b, tint, town) in [("Grass_Wispy_Short", 2600, 0.3, 0.55, rgb(1.6, 1.25, 0.6), false), ("Grass_Common_Short", 5200, 0.26, 0.5, rgb(1.0, 1.25, 0.5), true), ("Fern_1", 160, 0.5, 0.9, rgb(0.75, 1.0, 0.5), true)] {
            let mut l = vec![];
            for _ in 0..cnt {
                let (x, z) = if town {
                    let q = palms[self.rng.randi() as usize % palms.len()];
                    (q[0] + self.rr(-6.0, 6.0), q[1] + self.rr(-6.0, 6.0))
                } else {
                    (self.rr(-104.0, 104.0), self.rr(-104.0, 104.0))
                };
                if self.t.road(x, z) < 2.4 || self.t.normal(x, z).y < 0.82 || (town && dist2(x, z, -28.0, 59.0) < 9.0) {
                    continue;
                }
                let s = self.rr(a, b);
                l.push(self.plant(x, z, s, 0.02, 0.0));
            }
            let m = self.mesh_of(n, 1.6, 0.12, tint, 1.0);
            self.scatter(&m, &l, 16.0, 46.0, false, true);
        }
        self.quality();
    }
    fn sand_village(&mut self) {
        for (x, z, ry, w, d, f) in [(-40.0, 66.0, 70.0, 6, 8, 1), (-31.0, 73.0, 175.0, 6, 6, 2), (-42.0, 47.0, 100.0, 6, 6, 1), (-18.0, 71.0, 205.0, 4, 6, 1)] {
            self.house(x, z, ry, w, d, f, true, TONE, false);
        }
        self.props(
            &[("props/Stall_Empty", -34.5, 58.0, 90.0, 1.0, 0.0), ("props/Stall_Cart_Empty", -27.0, 49.5, 190.0, 1.0, 0.0), ("props/Barrel", -20.0, 66.6, 0.0, 1.0, 0.0), ("props/Barrel", -20.8, 67.3, 0.0, 1.0, 0.0), ("village/Prop_Crate", -36.0, 60.8, 20.0, 1.0, 0.0), ("props/Bag", -35.6, 62.2, 40.0, 1.0, 0.0), ("props/Bench", -24.0, 53.4, 10.0, 1.0, 0.0), ("village/Prop_Wagon", -13.5, 56.0, 60.0, 1.0, 0.0), ("props/FarmCrate_Apple", -33.0, 56.6, 40.0, 1.0, 0.0)],
            TONE,
        );
        for b in [[-34.5, 58.0, 1.1], [-27.0, 49.5, 1.2], [-20.4, 67.0, 0.8], [-36.0, 60.8, 0.8], [-13.5, 56.0, 1.6]] {
            self.solid(b[0], b[1], b[2], 1.8);
        }
        // шість із семи криниць стоять колом
        for i in 0..6 {
            let a = TAU * i as f32 / 6.0 + 0.3;
            self.well_at(-28.0 + a.cos() * 7.2, 60.0 + a.sin() * 7.2);
        }
        self.well_at(80.0, 44.0 - 19.0);
        self.fire(on(-28.0, 60.0) + v3(0.0, 0.08, 0.0), 0.8, false);
        self.solid(-28.0, 60.0, 0.5, 0.8);
        self.npc(&Look { tint: Some(rgb(1.2, 0.62, 0.4)), hide: world::wardrobe("Hood"), ..folk("Female_Ranger", "Hair_Long", rgb(0.13, 0.08, 0.06)) }, -22.0, 60.0, 200.0, "Idle_Talking");
        let mut m = noble("Hair_Beard Hair_Balding", rgb(0.6, 0.58, 0.55));
        m.tint = Some(rgb(0.95, 0.7, 0.4));
        self.npc(&m, -32.8, 59.0, 110.0, "Idle_FoldArms");
        self.npc(&Look { tint: Some(TONE), ..folk("Female_Peasant", "Hair_Bob", rgb(0.2, 0.12, 0.08)) }, -25.4, 51.4, 30.0, "Idle");
        self.npc(&Look { tint: Some(rgb(0.9, 0.85, 0.7)), right: held("@spear", 1.0), ..folk("Male_Peasant", "Hair_Buzzed Hair_Beard", rgb(0.1, 0.08, 0.06)) }, -14.5, 50.0, 230.0, "Idle_FoldArms");
        self.crowd(on(-26.0, 54.0), 14.0, 4, rgb(1.1, 0.95, 0.75));
        self.spot(Act::Solomia, -22.0, 60.0, 3.2, "Поговорити: караванниця Соломія");
        self.scroll(on(-13.0, 44.0), "Дорожній камінь", "«До Першої застави пів дня. Назад ніхто не питав.» Нижче свіжа крейда: «Не дивіться на вогонь довго. Він запам'ятовує.»", "Прочитати камінь");
    }
    fn well_at(&mut self, x: f32, z: f32) {
        let mut n = node3();
        n.set_position(on(x, z));
        self.add(&n);
        let s = mat(rgb(0.62, 0.48, 0.33), 0.95, 0.0, 0.0);
        cyl(&mut n, 0.85, 0.8, 0.8, 0.4, &s);
        cyl(&mut n, 0.64, 0.64, 0.04, 0.8, &mat(rgb(0.08, 0.3, 0.36), 0.08, 0.0, 0.1));
        self.solid(x, z, 0.85, 1.3);
    }

    // ---------- вартові вогні ----------
    fn fire_bowls(&mut self) {
        let stone = mat(rgb(0.45, 0.32, 0.24), 0.95, 0.0, 0.0);
        let iron = mat(rgb(0.16, 0.13, 0.12), 0.5, 0.7, 0.0);
        for i in 0..BOWLS {
            let a = TAU * i as f32 / BOWLS as f32 - PI / 2.0;
            let p = on(O.x + a.cos() * 7.0, O.y + a.sin() * 7.0);
            let mut n = node3();
            n.set_position(p);
            self.add(&n);
            cyl(&mut n, 0.55, 0.38, 1.2, 0.6, &stone);
            cyl(&mut n, 0.4, 0.95, 0.5, 1.4, &iron);
            // камінці на землі показують, які чаші пов'язані
            let b = TAU * (i as f32 + 0.5) / BOWLS as f32 - PI / 2.0;
            for k in -2..=2 {
                let (r, t) = (5.8, b + k as f32 * 0.16);
                self.add(&mi_at(&ball(0.13, &mat(rgb(1.0, 0.55, 0.2), 0.4, 0.0, 1.2)), on(O.x + t.cos() * r, O.y + t.sin() * r)));
            }
            let q = p + v3(0.0, 1.65, 0.0);
            let mut f = blaze(1.25, 26);
            f.set_position(q);
            self.add(&f);
            let l = lamp(rgb(1.0, 0.5, 0.18), 2.4, 9.0, q + v3(0.0, 0.7, 0.0));
            self.add(&l);
            self.sand.as_mut().unwrap().bowls.push((f, l));
            self.solid(p.x, p.z, 0.75, 2.2);
            self.spot(Act::Bowl(i), p.x, p.z, 2.6, "Торкнутися чаші");
        }
        self.bowl_state();
        let p = on(O.x, O.y);
        let mut m = art::monolith();
        m.set_position(p);
        m.set_scale(Vector3::ONE * 0.75);
        self.add(&m);
        self.solid(p.x, p.z, 0.7, 2.0);
        self.glow(p + v3(0.0, 1.4, 0.0), rgb(1.0, 0.7, 0.4), 1.6);
        self.spot(Act::Sign("Камінь п'яти вогнів", "«П'ятеро нас на варті. Торкнешся одного, озвуться й обидва сусіди: хто спав, той прокинеться, хто горів, той засне. Коли заснуть усі, брама відчиниться.»"), p.x, p.z, 2.6, "Прочитати камінь");
        self.story_box("bowl_chest", on(O.x + 11.5, O.y + 4.0), -110.0, 2.8, 420, "t_watch", Some("bowls"));
    }
    fn bowl_state(&mut self) {
        let on = g().bowls.clone();
        for (i, (f, l)) in self.sand.as_mut().unwrap().bowls.iter_mut().enumerate() {
            let b = on.get(i).copied().unwrap_or(false);
            f.set_visible(b);
            l.set_visible(b);
        }
    }

    // ---------- Перша застава ----------
    fn first_outpost(&mut self) {
        // мури: брама з півдня, двір, тераса з вогнищем
        for (x, z, ry, n, s) in [(-26.0, -78.0, 90.0, 17, 0), (26.0, -78.0, -90.0, 17, 1), (0.0, -113.0, 0.0, 26, 2), (-15.0, -45.0, 180.0, 10, 4), (15.0, -45.0, 180.0, 10, 0)] {
            self.ruin(x, z, ry, n, s, BURNT);
        }
        for (x, z, f) in [(-26.0, -45.0, 3), (26.0, -45.0, 3), (-26.0, -113.0, 4), (26.0, -113.0, 4)] {
            self.tower(x, z, f, BURNT, false, 0.4);
        }
        for x in [-5.6, 5.6] {
            self.tower(x, -45.0, 3, BURNT, true, 0.3);
        }
        self.props(&[("village/Prop_Wagon", -19.0, -52.0, 40.0, 1.0, 0.0), ("props/WeaponStand", 19.0, -66.0, 270.0, 1.0, 0.0), ("props/Barrel", 18.0, -52.5, 0.0, 1.0, 0.0), ("props/Dummy", -18.5, -68.0, 80.0, 1.0, 0.0), ("village/Prop_Brick1", -8.0, -49.0, 0.0, 1.4, 0.0), ("village/Prop_Brick2", 9.0, -50.0, 40.0, 1.4, 0.0), ("props/Banner_1", -9.0, -111.9, 0.0, 1.6, 4.0), ("props/Banner_1", 9.0, -111.9, 0.0, 1.6, 4.0)], BURNT);
        for f in [[-20.0, -58.0, 1.4], [20.0, -72.0, 1.3], [-20.0, -90.0, 1.5], [20.0, -100.0, 1.5]] {
            if g().fin == 0 {
                self.fire(on(f[0], f[1]), f[2], false);
            }
        }
        // вогняна завіса в брамі
        let gate = self.sand.as_ref().unwrap().gate.clone();
        for k in 0..5 {
            let mut f = blaze(2.0, 26);
            f.set_position(on(-2.4 + k as f32 * 1.2, -45.0) + v3(0.0, 0.2, 0.0));
            gate.clone().add_child(&f);
        }
        gate.clone().add_child(&lamp(rgb(1.0, 0.45, 0.15), 3.0, 12.0, on(0.0, -45.0) + v3(0.0, 2.0, 0.0)));
        let c = self.wall_box(v3(0.0, y(0.0, -45.0) + 3.0, -45.0), v3(7.0, 6.0, 1.4), 0.0, false);
        self.sand.as_mut().unwrap().gate_col = Some(c);
        // саме вогнище
        let p = on(0.0, -107.0);
        let mut n = node3();
        n.set_position(p);
        self.add(&n);
        let stone = mat(rgb(0.32, 0.22, 0.18), 0.95, 0.0, 0.0);
        cyl(&mut n, 3.4, 3.0, 0.7, 0.35, &stone);
        cyl(&mut n, 2.4, 2.8, 0.9, 1.1, &mat(rgb(0.15, 0.11, 0.1), 0.6, 0.5, 0.0));
        cyl(&mut n, 2.5, 2.5, 0.06, 1.5, &mat(rgb(0.7, 0.2, 0.05), 0.7, 0.0, 2.0));
        self.solid(p.x, p.z, 3.2, 3.0);
        let mut h = self.sand.as_ref().unwrap().hearth.clone();
        h.set_position(p + v3(0.0, 1.5, 0.0));
        let mut f = blaze(4.6, 60);
        f.set_visibility_range_end(400.0);
        h.add_child(&f);
        h.add_child(&lamp(rgb(1.0, 0.5, 0.18), 6.0, 34.0, v3(0.0, 3.4, 0.0)));
        self.spot(Act::Hearth, 0.0, -107.0, 5.2, "Підійти до вогнища Першої застави");
        self.fire_gate();
    }
    /// Завіса в брамі спадає, коли заставу взято; вогнище слухається останнього рішення.
    pub fn fire_gate(&mut self) {
        let (open, calm, out) = (g::won("d_queen"), g().sand >= 4, g().fin == 2);
        if let Some(s) = &mut self.sand {
            if let Some(c) = &mut s.gate_col {
                c.set_disabled(open);
            }
            s.gate.set_visible(!open && !calm);
            s.hearth.set_visible(!out);
        }
    }
}

/// Дотик до чаші: перемикає її й обох сусідів. `true` — усі погасли.
pub fn touch(i: usize) -> bool {
    if g::found("bowls") {
        toast("Вартові вогні сплять");
        return false;
    }
    {
        let mut s = gm();
        s.bowls.resize(BOWLS, false);
        for k in [i, (i + 1) % BOWLS, (i + BOWLS - 1) % BOWLS] {
            s.bowls[k] = !s.bowls[k];
        }
    }
    snd::play("fire", 0.8);
    world::wm().bowl_state();
    if g().bowls.iter().any(|b| *b) {
        return false;
    }
    {
        let mut s = gm();
        s.found.push("bowls".into());
        if s.sand == 3 {
            s.sand = 4;
        }
    }
    world::wm().fire_gate();
    snd::play("ok", 1.0);
    toast("П'ять вогнів заснули. Завіса в брамі Першої застави згасла");
    changed();
    true
}
/// Високе полум'я без диму.
fn blaze(s: f32, n: i32) -> Gd<GpuParticles3D> {
    let mut f = puff(&Puff { cols: [rgba(1.0, 0.8, 0.35, 0.0), rgba(1.0, 0.36, 0.06, 0.34), rgba(0.8, 0.08, 0.0, 0.0)], life: 1.0, vel: 1.7 * s, size: 0.75 * s, n, add: true, r: 0.32 * s });
    f.set_visibility_range_end(150.0);
    f
}
/// Пісок, що пливе за вітром.
fn dust() -> Gd<GpuParticles3D> {
    let mut pm = ParticleProcessMaterial::new_gd();
    pm.set_emission_shape(EmissionShape::BOX);
    pm.set_emission_box_extents(v3(26.0, 2.8, 26.0));
    pm.set_direction(v3(1.0, 0.05, 0.4));
    pm.set_spread(12.0);
    pm.set_param_min(Parameter::INITIAL_LINEAR_VELOCITY, 3.0);
    pm.set_param_max(Parameter::INITIAL_LINEAR_VELOCITY, 6.5);
    pm.set_gravity(Vector3::ZERO);
    pm.set_turbulence_enabled(true);
    pm.set_turbulence_noise_strength(1.2);
    let m = sprite_mat(Some(&art::blob()), rgba(1.0, 0.82, 0.55, 0.4), false, BillboardMode::ENABLED);
    let mut g = particles(&pm, &m, v2(0.09, 0.09), 240, 5.0, 30);
    g.set_use_local_coordinates(false);
    g.set_visibility_aabb(Aabb::new(v3(-34.0, -14.0, -34.0), v3(68.0, 28.0, 68.0)));
    g
}
