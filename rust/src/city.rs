//! Сутінь: зруйноване місто в нічному тумані, на трьох терасах.
use crate::art::{self, Part, merged, part};
use crate::db::{Look, Map};
use crate::g::{self, g};
use crate::sky::{Tone, v4};
use crate::terrain::{CITY_STEPS, on, y};
use crate::util::*;
use crate::world::{Act, Loader, World, folk, held, noble, particles, ramp};
use godot::classes::base_material_3d::{BillboardMode, Flags, TextureParam};
use godot::classes::environment::AmbientSource;
use godot::classes::light_3d::Param;
use godot::classes::particle_process_material::{EmissionShape, Parameter};
use godot::classes::*;
use godot::prelude::*;

const TONE: Color = Color::from_rgb(0.5, 0.55, 0.68);
fn dawn() -> bool {
    g::won("c_lady") || crate::wild::turn_of(crate::terrain::Land::City).is_some()
}

impl World {
    pub async fn build_city(&mut self, ld: &Loader) {
        ld.step(0.35, "Запалюю ліхтарі").await;
        self.light();
        self.city_light();
        self.buildings();
        ld.step(0.6, "Напускаю туману").await;
        self.city_trees();
        self.dress();
        ld.step(0.8, "Буджу тіні").await;
        self.city_people();
        self.stones();
        self.finds();
    }
    fn city_light(&mut self) {
        let (k, e, s) = (&mut self.sky, &mut self.env, &mut self.sun);
        if let Some(t) = crate::wild::turn_of(self.land) {
            // туман зник, і вперше видно все місто
            let c = t.sun.unwrap_or([1.0, 0.95, 0.88, 1.0]);
            let tone = Tone::day(self.land);
            let fog = t.fog.unwrap_or(0.0035);
            k.paint(&tone);
            e.set_fog_density(fog);
            e.set_fog_light_color(tone.haze);
            s.set_color(rgb(c[0], c[1], c[2]));
            s.set_param(Param::ENERGY, 1.35 * c[3]);
            s.set_rotation_degrees(v3(-30.0, 58.0, 0.0));
            k.sun = v4(-30.0, 58.0, 1.0);
            k.fog = fog;
            return;
        }
        if dawn() {
            k.paint(&Tone::free());
            e.set_fog_density(0.007);
            e.set_fog_light_color(rgb(0.85, 0.62, 0.5));
            s.set_rotation_degrees(v3(-14.0, 60.0, 0.0));
            k.sun = v4(-14.0, 60.0, 1.0);
            k.fog = 0.007;
            return;
        }
        k.paint(&Tone::dusk());
        e.set_ambient_source(AmbientSource::COLOR);
        e.set_ambient_light_color(rgb(0.32, 0.45, 0.65));
        e.set_ambient_light_energy(0.62);
        e.set_fog_density(0.017);
        e.set_fog_light_color(rgb(0.12, 0.2, 0.28));
        e.set_fog_sun_scatter(0.0);
        e.set_fog_aerial_perspective(0.0);
        e.set_fog_height(5.5);
        e.set_fog_height_density(0.09);
        e.set_adjustment_saturation(1.0);
        e.set_glow_intensity(0.8);
        s.set_color(rgb(0.55, 0.72, 1.0));
        s.set_param(Param::ENERGY, 0.75);
        s.set_rotation_degrees(v3(-38.0, 40.0, 0.0));
        k.sun = v4(-38.0, 40.0, 0.0);
        k.moon = v4(-24.0, 40.0, 0.7);
        k.fog = 0.017;
    }
    fn buildings(&mut self) {
        for (x, z, ry, w, d, f, open) in [
            (-19, 66, 90, 6, 8, 2, false), (20, 64, 270, 6, 8, 2, true), (-23, 46, 90, 6, 10, 2, true), (23, 43, 270, 6, 10, 2, false), (-15, 15, 90, 6, 8, 2, false), (16, 14, 270, 6, 6, 1, true), (-31, 38, 180, 6, 6, 1, true), (33, 38, 180, 6, 8, 2, false), (-30, 15, 0, 8, 8, 2, false), (32, 14, 0, 6, 6, 2, true),
            (-23, -20, 90, 6, 8, 2, false), (24, -19, 270, 6, 6, 2, true), (-36, -33, 0, 6, 6, 1, true), (40, -32, 0, 6, 6, 2, false), (-25, -50, 90, 6, 8, 2, true), (26, -57, 270, 6, 8, 2, false), (-27, -68, 90, 6, 6, 2, false), (-13, -86, 0, 8, 8, 2, false), (15, -86, 0, 6, 8, 2, true),
        ] {
            self.house(x as f32, z as f32, ry as f32, w, d, f, true, TONE, open);
        }
        // міська брама
        for x in [-9.0, 9.0] {
            self.tower(x, 57.0, 3, TONE, true, 0.1);
        }
        for s in [-1.0, 1.0] {
            self.city_wall(v3(s * 11.5, 0.0, 57.0), v3(s * 45.0, 0.0, 57.0), 2);
        }
        // вежа на верхній площі
        let mut t = merged(&World::tower_parts(5, 3, Some(1.5)), TONE);
        let p = v3(0.0, y(0.0, -84.0) - 0.1, -84.0);
        t.set_position(p);
        self.add(&t);
        self.wall_box(p + v3(0.0, 7.5, 0.0), v3(6.6, 15.0, 6.6), 0.0, true);
        self.terraces();
    }
    fn city_wall(&mut self, a: Vector3, b: Vector3, floors: i32) {
        let len = a.distance_to(b);
        let d = (b - a).normalized();
        let ry = (-d.z).atan2(d.x).to_degrees();
        let mut l: Vec<Part> = vec![];
        for i in 0..(len / 2.0) as i32 {
            let c = a + d * (i as f32 * 2.0 + 1.0);
            for f in 0..floors {
                for s in [0.0, 180.0] {
                    l.push(part("village/Wall_UnevenBrick_Straight", xf(c.x, y(c.x, c.z) + f as f32 * 3.0 - 0.1, c.z, ry + s, 1.0)));
                }
            }
        }
        self.add(&merged(&l, TONE));
        let m = (a + b) * 0.5;
        self.wall_box(on(m.x, m.z) + v3(0.0, floors as f32 * 1.5, 0.0), v3(len, floors as f32 * 3.0, 0.6), ry, true);
    }
    /// Підпірні мури терас і сходинки.
    fn terraces(&mut self) {
        let tri = |c: Color, rough: f32, t: &Gd<Texture2D>, s: f32| {
            let mut m = mat(c, rough, 0.0, 0.0);
            m.set_texture(TextureParam::ALBEDO, t);
            m.set_flag(Flags::UV1_USE_TRIPLANAR, true);
            m.set_flag(Flags::UV1_USE_WORLD_TRIPLANAR, true);
            m.set_uv1_scale(Vector3::ONE * s);
            m
        };
        let stone = tri(rgb(0.62, 0.62, 0.62), 0.95, &res("res://assets/village/T_UnevenBrick_BaseColor.jpg"), 0.4);
        let cap = tri(rgb(0.5, 0.48, 0.45), 0.9, &art::noise_tex(256, 0.03, 5, Some([rgb(0.45, 0.45, 0.47), rgb(1.0, 1.0, 0.98)])).upcast(), 0.5);
        for (z, up, stairs) in CITY_STEPS {
            let (z, up) = (*z, *up);
            for i in 0..60 {
                let x = -59.0 + i as f32 * 2.0;
                if stairs.iter().any(|c| (x - c[0]).abs() < c[1] + 0.6) {
                    continue;
                }
                let p = v3(x, y(x, z + 5.0) + up * 0.5 + 0.1, z + 0.1);
                self.add(&mi_at(&boxed(v3(2.02, up + 0.55, 0.9), &stone), p));
                self.add(&mi_at(&boxed(v3(2.02, 0.18, 1.15), &cap), p + v3(0.0, up * 0.5 + 0.35, 0.0)));
                self.wall_box(p + v3(0.0, 0.2, 0.0), v3(2.0, up + 0.9, 0.9), 0.0, false);
            }
            for c in *stairs {
                let step = 7.6 / 12.0;
                for i in 0..12 {
                    let zz = z + 3.8 - (i as f32 + 0.5) * step;
                    self.add(&mi_at(&boxed(v3(c[1] * 2.0 - 0.3, 0.34, step + 0.16), &cap), on(c[0], zz) - v3(0.0, 0.09, 0.0)));
                }
                for sd in [-1.0, 1.0] {
                    let mut m = mi_at(&boxed(v3(0.5, 0.5, 8.2), &cap), v3(c[0] + sd * (c[1] + 0.05), y(c[0], z) + 0.45, z));
                    m.set_rotation(v3(up.atan2(7.6), 0.0, 0.0));
                    self.add(&m);
                }
            }
        }
    }
    fn city_trees(&mut self) {
        let mut k: Map<Vec<Transform3D>> = Map::new();
        for _ in 0..420 {
            let (x, z) = (self.rr(-92.0, 92.0), self.rr(-108.0, 92.0));
            if x.abs() < 48.0 && z > -92.0 && z < 80.0 && self.rng.randf() < 0.93 {
                continue;
            }
            if self.t.open(x, z) > -0.6 || self.def.finds.iter().any(|f| dist2(f.x, f.z, x, z) < 1.6) || x.abs() < 10.0 || self.t.road(x, z) < 4.0 || self.t.normal(x, z).y < 0.75 || self.blockers.iter().any(|b| dist2(b[0], b[1], x, z) < b[2] + 2.2) {
                continue;
            }
            let n = ["DeadTree_1", "DeadTree_3", "DeadTree_2", "Pine_2"][self.rng.randi() as usize % 4];
            let n = crate::wild::breed(self.land, n);
            let s = self.rr(0.55, 0.95);
            let t = self.plant(x, z, s, 0.1, 0.1);
            k.entry(n.into()).or_default().push(t);
            self.solid(x, z, 0.4, 4.0);
        }
        for (n, l) in k {
            let leaf = crate::wild::turn_of(self.land).and_then(|t| t.leaf).map_or(rgb(0.5, 0.62, 0.72), |c| rgb(c[0], c[1], c[2]));
            let m = self.mesh_of(&n, 7.0, 0.05, leaf, 0.3);
            self.scatter(&m, &l, 96.0, 0.0, true, false);
        }
        self.quality();
    }
    fn lantern(&mut self, x: f32, z: f32, lit: bool) {
        let mut n = node3();
        let p = on(x, z);
        n.set_position(p);
        self.add(&n);
        let iron = mat(rgb(0.12, 0.13, 0.15), 0.6, 0.6, 0.0);
        cyl(&mut n, 0.09, 0.05, 3.1, 1.55, &iron);
        cyl(&mut n, 0.2, 0.14, 0.25, 0.12, &iron);
        cyl(&mut n, 0.05, 0.26, 0.2, 3.55, &iron);
        let m = if lit { mat(rgb(1.0, 0.72, 0.35), 0.4, 0.0, 3.2) } else { paint(rgb(0.2, 0.25, 0.3)) };
        n.add_child(&mi_at(&ball(0.17, &m), v3(0.0, 3.3, 0.0)));
        if lit {
            self.far_lamp(rgb(1.0, 0.68, 0.36), 2.4, 11.0, p + v3(0.0, 3.2, 0.0), 48.0);
            self.halo(p + v3(0.0, 3.3, 0.0), 1.5);
        }
        self.solid(x, z, 0.2, 3.0);
    }
    fn dress(&mut self) {
        for (x, z) in [(-6.2, 73.0), (6.2, 64.0), (-6.4, 31.0), (6.4, 22.0), (-6.2, 8.0), (6.2, -4.0), (-7.2, -19.0), (7.2, -30.0), (-7.0, -43.0), (18.0, -49.0), (-18.0, -66.0), (14.0, -74.0), (-29.0, 28.5), (31.0, 27.5), (-33.0, -20.0), (34.0, -26.0)] {
            self.lantern(x, z, (x * 3.0 + z) as i32 % 4 != 0);
        }
        self.props(
            &[("village/Prop_Wagon", 5.5, 32.0, 70.0, 1.0, 0.0), ("props/Stall_Empty", -8.5, 23.0, 100.0, 1.0, 0.0), ("props/Stall_Cart_Empty", 9.0, 19.0, 260.0, 1.0, 0.0), ("props/Barrel", 6.8, 68.0, 0.0, 1.0, 0.0), ("props/Barrel", 7.4, 67.2, 0.0, 1.0, 0.0), ("village/Prop_Crate", 11.0, 10.0, 30.0, 1.0, 0.0), ("props/Bench", -7.5, 12.0, 90.0, 1.0, 0.0), ("props/Barrel", -11.0, -30.0, 0.0, 1.0, 0.0), ("village/Prop_Crate", 12.0, -30.0, 20.0, 1.0, 0.0), ("village/Prop_Crate", 12.6, -31.4, 60.0, 0.8, 0.0), ("props/Bench", 9.0, -46.0, 0.0, 1.0, 0.0), ("village/Prop_Brick2", 6.0, 38.0, 40.0, 1.0, 0.0), ("village/Prop_Brick1", -9.0, 4.0, 10.0, 1.0, 0.0)],
            TONE,
        );
        for b in [[5.5, 32.0, 1.6], [-8.5, 23.0, 1.0], [9.0, 19.0, 1.2], [7.0, 67.6, 0.7], [11.0, 10.0, 0.8], [12.2, -30.6, 1.0]] {
            self.solid(b[0], b[1], b[2], 1.8);
        }
        self.fire(on(-5.5, 72.5), 0.8, false);
        if dawn() {
            return;
        }
        // пасма туману
        for (x, z) in [(0.0, 45.0), (0.0, 10.0), (0.0, -25.0), (0.0, -58.0), (-28.0, 26.0), (30.0, -25.0)] {
            let mut pm = ParticleProcessMaterial::new_gd();
            pm.set_emission_shape(EmissionShape::BOX);
            pm.set_emission_box_extents(v3(17.0, 0.5, 13.0));
            pm.set_gravity(Vector3::ZERO);
            pm.set_direction(v3(1.0, 0.0, 0.3));
            pm.set_spread(30.0);
            pm.set_param_min(Parameter::INITIAL_LINEAR_VELOCITY, 0.25);
            pm.set_param_max(Parameter::INITIAL_LINEAR_VELOCITY, 0.7);
            pm.set_param_max(Parameter::ANGLE, 360.0);
            let c = rgb(0.45, 0.6, 0.72);
            pm.set_color_ramp(&ramp(&[(0.0, c.with_alpha(0.0)), (0.5, c.with_alpha(0.13)), (1.0, c.with_alpha(0.0))]));
            let mut m = sprite_mat(Some(&art::blob()), Color::WHITE, false, BillboardMode::PARTICLES);
            m.set_flag(Flags::ALBEDO_FROM_VERTEX_COLOR, true);
            m.set_proximity_fade_enabled(true);
            m.set_proximity_fade_distance(1.5);
            let mut f = particles(&pm, &m, v2(11.0, 6.0), 12, 14.0, 20);
            f.set_position(on(x, z) + v3(0.0, 1.3, 0.0));
            f.set_visibility_aabb(Aabb::new(v3(-26.0, -4.0, -22.0), v3(52.0, 12.0, 44.0)));
            self.add(&f);
        }
    }
    fn city_people(&mut self) {
        let old = Look { tint: Some(rgb(0.6, 0.62, 0.75)), right: held("Torch_Metal", 1.2), ..noble("Hair_Beard Hair_Balding", rgb(0.75, 0.75, 0.78)) };
        self.npc(&old, -3.5, 71.0, 150.0, "Idle_Torch");
        self.spot(Act::Pylyp, -3.5, 71.0, 3.2, "Поговорити: Пилип-ліхтарник");
        if !dawn() {
            for (x, z, ry, a) in [(-9.0, 24.5, 100.0, "Idle"), (10.5, 26.0, 250.0, "Idle_Talking"), (-20.0, 27.0, 20.0, "Idle_No"), (24.0, 26.0, 200.0, "Idle"), (-12.0, -26.0, 90.0, "Idle_FoldArms"), (13.0, -24.0, 260.0, "Idle")] {
                let she = (x as i32).abs() % 2 == 1;
                let d = if she { folk("Female_Peasant", "Hair_Long", Color::WHITE) } else { folk("Male_Peasant", "Hair_Buzzed", Color::WHITE) };
                let mut n = art::human(&Look { fog: true, hair_col: None, ..d });
                n.set_position(on(x, z));
                n.set_rotation_degrees(v3(0.0, ry, 0.0));
                self.add(&n);
                art::play(&n, a, 0.0, 1.0);
            }
        }
        self.way_out("snow", rgb(0.75, 0.92, 1.0), g().city >= 6, "Увійти в портал: Білий Кряж");
        self.way_in("home", rgb(0.4, 0.95, 0.55), "Увійти в портал: Вільшанське прикордоння");
        // вхід у підземелля
        let c = on(31.0, -32.0);
        let wall = "village/Wall_UnevenBrick_Straight";
        let mut e = merged(&[part("village/Wall_UnevenBrick_Door_Round", Transform3D::IDENTITY), part("village/DoorFrame_Round_Brick", Transform3D::IDENTITY), part(wall, mv(-2.0, 0.0, 0.0)), part(wall, mv(2.0, 0.0, 0.0)), part("village/Roof_Front_Brick6", mv(0.0, 3.0, 0.0))], TONE);
        e.set_position(c - v3(0.0, 0.1, 1.2));
        self.add(&e);
        self.wall_box(c + v3(0.0, 1.5, -1.4), v3(6.0, 3.0, 0.5), 0.0, true);
        let mut q = QuadMesh::new_gd();
        q.set_size(v2(1.3, 2.3));
        q.set_material(&mat(rgb(0.02, 0.03, 0.05), 1.0, 0.0, 0.0));
        self.add(&mi_at(&q, c + v3(0.0, 1.1, -1.15)));
        self.lantern(28.0, -30.0, true);
        self.spot(Act::Gate("crypt"), 31.0, -32.0, 3.0, "Спуститися в підземелля під каплицею");
        self.story_box("city_chest", on(40.0, 29.0), -60.0, 2.8, 180, "", None);
    }
}
