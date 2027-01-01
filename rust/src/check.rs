//! Службова перевірка: проходить гру без людини, знімає кадри. Запуск: `-- --check=quest,pad`.
use crate::battle::{self, Intent, Mode, b, bm};
use crate::db::{self, Id, db};
use crate::game::{self, begin, fight, go_land};
use crate::player::{p, pm};
use crate::terrain::on;
use crate::util::*;
use crate::world::{Act, Use, w, wm};
use crate::{crypt, g as gs, inp, rt, screens, snd, story};
use godot::classes::*;
use godot::global::{JoyAxis, JoyButton};
use godot::prelude::*;
use gs::{Squad, g, gm};
use std::cell::Cell;
use std::future::Future;

thread_local!(static FAST: Cell<f32> = const { Cell::new(1.0) });
/// Швидкість боїв: у грі 1, у перевірках бій проходить миттєво й сам.
pub fn fast() -> f32 {
    FAST.get()
}

/// Куди лягають знімки: на сервері /tmp, на комп'ютері гравця тека зі змінної SHOTS.
fn out(n: &str) -> String {
    format!("{}/{n}", std::env::var("SHOTS").unwrap_or("/tmp".into()))
}
/// Поки сцена влягається, не малює нічого: програмне малювання рахує кадр секундами.
fn draw(on: bool) {
    if !headless() {
        RenderingServer::singleton().set_render_loop_enabled(on);
    }
}
async fn snap(n: &str) {
    if headless() {
        return;
    }
    draw(true);
    rt::frames(3).await;
    if let Some(i) = root().get_texture().and_then(|t| t.get_image()) {
        i.save_jpg_ex(&out(&format!("s_{n}.jpg"))).quality(0.9).done();
        let r = RenderingServer::singleton();
        use rendering_server::RenderingInfo as I;
        godot_print!("memory {} MB, video {} MB, textures {} MB", Os::singleton().get_static_memory_usage() / 1_000_000, r.get_rendering_info(I::VIDEO_MEM_USED) / 1_000_000, r.get_rendering_info(I::TEXTURE_MEM_USED) / 1_000_000);
        godot_print!("shot {n}: draws {} tris {}k objects {}", r.get_rendering_info(I::TOTAL_DRAW_CALLS_IN_FRAME), r.get_rendering_info(I::TOTAL_PRIMITIVES_IN_FRAME) / 1000, r.get_rendering_info(I::TOTAL_OBJECTS_IN_FRAME));
    }
}
/// Відкриває вікно, знімає його й закриває останньою кнопкою.
async fn window(f: impl Future<Output = ()> + 'static, n: &str) {
    rt::spawn(f);
    rt::sleep(0.4).await;
    snap(n).await;
    while screens::busy() {
        shut_top();
        rt::frames(3).await;
    }
}
fn shut_top() {
    let mut e = InputEventAction::new_gd();
    e.set_action("ui_cancel");
    e.set_pressed(true);
    screens::input(&e.upcast());
}
fn shut_key(k: &str) {
    let mut e = InputEventAction::new_gd();
    e.set_action(k);
    e.set_pressed(true);
    screens::input(&e.upcast());
}
fn act(e: Gd<InputEvent>) {
    Input::singleton().parse_input_event(&e);
}

pub async fn run() {
    let what: Vec<&str> = game::auto().unwrap_or("").split(',').collect();
    let has = |k: &str| what.contains(&k);
    // на комп'ютері гравця перевірка має право лише на власну теку даних, інакше зачепила б збереження
    if let Ok(d) = std::env::var("SHOTS") {
        let norm = |q: &str| q.replace('\\', "/").to_lowercase();
        let user = Os::singleton().get_user_data_dir().to_string();
        if !norm(&user).starts_with(&norm(&d)) {
            godot_error!("SHOTS: тека даних {user} не в {d}, зупиняюся");
            tree().quit_ex().exit_code(3).done();
            return;
        }
    }
    // вікна знімаємо без світу за ними: без відеокарти він малюється хвилинами. WORLD=1 повертає світ
    if has("looks") && std::env::var("WORLD").is_err() {
        draw(false);
        root().set_disable_3d(true);
    }
    // TEXT=2 HUES=1: вікна з великим текстом і зсувом барв
    let num = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<i32>().ok());
    if let Some(k) = num("TEXT") {
        gs::cfg_mut().text = k;
        crate::ui::resize_all();
    }
    if let Some(k) = num("HUES") {
        gs::cfg_mut().hues = k;
        game::apply_hues();
    }
    if has("menu") {
        game::show_menu();
        rt::sleep(0.5).await;
        snap("menu").await;
        if what.len() == 1 {
            tree().quit();
            return;
        }
    }
    if has("studio") {
        studio().await;
        tree().quit();
        return;
    }
    if has("troupe") {
        troupe().await;
        return;
    }
    if has("snaps") {
        snaps().await;
        tree().quit();
        return;
    }
    if has("mons") {
        mons().await;
        tree().quit();
        godot_print!("CHECK DONE");
        return;
    }
    if has("start") {
        start_windows().await;
        tree().quit();
        godot_print!("CHECK DONE");
        return;
    }
    gs::new_game();
    if has("loads") {
        // знімок картини завантаження
        rt::spawn(async {
            rt::frames(4).await;
            snap("load").await;
        });
    }
    begin().await;
    game::lock(true);
    if has("walk") {
        walk().await;
    }
    // велика історія: дані сходяться, люди стоять у досяжних місцях, землі проходяться від першого кроку до останнього
    if has("tale") {
        tale_data();
    }
    if has("tale_spots") {
        tale_spots().await;
    }
    if has("tale_play") {
        FAST.set(20.0);
        rt::spawn(clicker());
        tale_play().await;
    }
    if has("tale_look") {
        tale_look().await;
    }
    if has("kinds") {
        // розміри всіх видів: щоб розставляти їх у dev/lands.py
        for k in crate::monument::KINDS {
            let m = crate::monument::build(k, 1);
            let b = crate::monument::mesh(k, 1).get_aabb();
            godot_print!("KIND {k} x {:.1}..{:.1} z {:.1}..{:.1} y {:.1}..{:.1} solid {:.1} posts {} lights {}", b.position.x, b.position.x + b.size.x, b.position.z, b.position.z + b.size.z, b.position.y, b.position.y + b.size.y, m.solid, m.posts.len(), m.lights.len());
        }
    }
    if has("walk") || has("roads") {
        roads().await;
    }
    if has("ui") {
        uis().await;
    }
    if has("tree") {
        {
            let mut s = gm();
            (s.points, s.hpoints, s.kpoints, s.xp, s.level) = (30, 12, 9, 60, 3);
        }
        for _ in 0..4 {
            gs::learn("s_atk".into());
            gs::learn("s_cross".into());
        }
        gs::learn("y1".into());
        window(screens::skills(), "t0").await;
        window(screens::army(), "t1").await;
    }
    if has("gear") {
        gear().await;
    }
    if has("battle") {
        shots("bridge", &[("militia", 10), ("swords", 6), ("archers", 8), ("wolves", 5), ("healers", 6)], "b").await;
    }
    if has("look") {
        look().await;
    }
    if has("units") {
        lineup().await;
    }

    if has("far") {
        far().await;
    }
    if has("tidy") {
        tidy().await;
    }
    if has("first") {
        gs::start_as("ustyna", "general");
        godot_print!("Сойка: {:?} резерв {:?}", g().army, g().reserve);
        assert!(g().army.iter().any(|q| q.0 == "archers" && q.1 == 2) && g().army.len() >= 4);
        for q in &db().m.start {
            for h in db().m.heroes.keys() {
                gs::start_with(h, "warrior", &[*q]);
                assert!(g().army[0].1 == q.1 && g().reserve.is_empty(), "{h}: {} не вміщається", q.0);
            }
        }
        gs::start_as("ustyna", "mage");
        window(async { first_look().await; }, "f_army").await;
        // повний шлях кнопками: героїня, загони, гра
        rt::spawn(clicker());
        assert!(screens::choose().await);
        godot_print!("обрано {:?}", g().army);
        assert_eq!(g().army.len(), 3);
    }
    if has("files") {
        godot_print!("militia hp {}, bad {:#?}", db::unit("militia").hp, crate::files::take_bad());
    }
    if has("ride") {
        game::lock(false);
        pm().toggle_mount();
        for (n, k, yaw) in [("r0", 0.0f32, 0.6f32), ("r1", 1.0, 1.9)] {
            {
                let mut p = pm();
                p.active = true;
                p.yaw = yaw;
            }
            if k > 0.0 {
                Input::singleton().action_press("fwd");
                Input::singleton().action_press("sprint");
                rt::sleep(1.6).await;
                pm().yaw += 1.4;
                rt::sleep(0.5).await;
            }
            rt::sleep(0.8).await;
            snap(n).await;
            Input::singleton().action_release("fwd");
            Input::singleton().action_release("sprint");
        }
        game::lock(true);
    }
    if has("horse") {
        horse().await;
    }
    if has("aim") {
        aim().await;
    }
    if has("poster") {
        poster().await;
    }
    if has("arms") {
        arms().await;
    }
    if has("gait") {
        gait().await;
    }
    if has("looks") {
        looks().await;
    }
    if has("sizes") {
        sizes().await;
    }
    if has("curve") {
        curve().await;
    }
    if has("five") {
        five().await;
    }
    if has("arena") {
        arena().await;
    }
    if has("effects") {
        effects().await;
    }
    if has("field") {
        shots("bridge", &[("y_signal", 10), ("y_banner", 6), ("y_bells", 6), ("u_herbs", 8), ("z_stars", 6), ("z_guard", 6), ("r_bears", 6), ("r_axes", 8), ("monks", 8)], "fld").await;
    }
    if has("grow") {
        grow().await;
    }
    if has("line") {
        line().await;
    }
    if has("races") {
        races().await;
    }
    if has("troops") {
        troops().await;
    }
    if has("deeds") {
        deeds().await;
    }
    if has("camp") {
        FAST.set(20.0);
        rt::spawn(clicker());
        camp16().await;
    }
    if has("loot") {
        loot().await;
    }
    if has("altars") || has("altlook") {
        altars(has("altlook")).await;
    }
    if has("tips") {
        tips().await;
    }
    if has("hire") {
        hire_look().await;
    }
    if has("stall") {
        // скриня на старті, меню паузи і справжній кінь у кожному вигляді
        let q = w().uses.iter().find(|u| matches!(u.act, Act::Trial)).expect("немає тестової скрині").pos;
        at(q.x + 2.5, q.z + 4.0, 0.0, "st_chest").await;
        window(async { screens::pause(true).await; }, "st_pause").await;
        crate::kit::give_all();
        window(async { screens::wardrobe(Some("horse")).await; }, "st_ward").await;
        for (i, k) in ["s_bone", "s_demon", "s_ice", "s_sky", "s_ash"].into_iter().enumerate() {
            crate::kit::toggle(k);
            rt::sleep(0.4).await;
            let h = p().horse.clone();
            let n = crate::pet::find_kid::<Skeleton3D>(&h.clone().upcast::<Node>()).unwrap().get_children().iter_shared().filter(|c| c.get_name().to_string().starts_with("Skin")).count();
            let bare = !crate::art::meshes(&h)[0].is_visible();
            godot_print!("STALL {k}: частин {n}, шкіри немає: {bare}");
            assert!(n > 0 && bare == (k == "s_bone"), "{k}");
            let c = h.get_global_position();
            at(c.x + 3.0, c.z + 3.2, 0.75, &format!("st_h{i}")).await;
        }
        crate::kit::toggle("s_ash");
        rt::sleep(0.4).await;
        assert!(crate::art::meshes(&p().horse)[0].is_visible());
    }
    if has("petlook") {
        petlook().await;
    }
    if has("pet") {
        FAST.set(3.0);
        rt::spawn(clicker());
        pet().await;
    }
    if has("mates") {
        FAST.set(3.0);
        rt::spawn(clicker());
        mates().await;
    }
    if has("quest5") {
        FAST.set(20.0);
        rt::spawn(clicker());
        strong();
        {
            let mut s = gm();
            (s.stage, s.city, s.snow, s.bog, s.level, s.lead, s.gold, s.atk, s.def) = (4, 6, 6, 6, 12, 300, 9000, 14, 12);
        }
        gs::sync();
        quest5().await;
    }
    if has("look_sand") {
        look_sand().await;
    }
    if has("vista") {
        // QUEST=1: узяті завдання, щоб побачити їхні знаки
        if std::env::var("QUEST").is_ok() {
            let mut s = gm();
            s.stage = 2;
            for k in ["q_bell", "m_kvitka2", "q_dogs", "reg_home2"] {
                s.side.insert(k.into(), 1);
            }
        }
        if std::env::var("QUEST").is_ok() {
            wm().side_state();
            wm().beacons();
        }
        // DAWN=1,2: обличчя землі у фіналі
        if let Some(k) = std::env::var("DAWN").ok().and_then(|q| q.parse().ok()) {
            let mut s = gm();
            (s.dawn, s.stage, s.city, s.snow, s.bog, s.sand) = (k, 4, 6, 6, 6, 6);
            s.won.push("c_lady".into());
            // перші сцени чекали б на натиск
            for l in crate::wild::ORDER {
                s.tale.insert(l.into(), 0);
                s.tale.insert(Id::new(&format!("fin_{l}")), 0);
            }
            drop(s);
            game::load_land(false).await;
        }
        // Q=0..2: якість графіки
        if let Some(q) = std::env::var("Q").ok().and_then(|q| q.parse().ok()) {
            gs::cfg_mut().quality = q;
            wm().quality();
        }
        // краєвиди з /tmp/vista.json: земля, x, z, поворот, назва, година 0..1
        let l: Vec<(String, f32, f32, f32, String, f32)> = serde_json::from_str(&std::fs::read_to_string(out("vista.json")).unwrap()).unwrap();
        {
            // вступні репліки чекали б на натиск
            let mut s = gm();
            (s.city, s.snow, s.bog, s.sand) = (1, 1, 1, 1);
        }
        greeted();
        // V=salt,pale знімає лише ці землі: так їх ділять між серверами
        let only = std::env::var("V").unwrap_or_default();
        for (land, x, z, yaw, n, t) in l.into_iter().filter(|q| only.is_empty() || only.split(',').any(|v| v == q.0)) {
            if g().land != *land {
                go_land(Id::new(&land).s()).await;
            }
            gm().clock = t;
            {
                // мандрівка стоїть, тож годину, ліхтарі й живність підганяємо самі
                let mut w = wm();
                if w.def.cycle {
                    w.daylight();
                }
                for _ in 0..70 {
                    w.tick(0.05, on(x, z));
                }
            }
            gm().clock = t;
            let d = w().dark();
            pm().lamp(d);
            // «…_w7» вмикає погоду силою 7 з 9, «…_up» підводить погляд до неба
            crate::sky::force(n.split("_w").nth(1).and_then(|q| q[..1].parse::<f32>().ok()).map(|q| q / 9.0));
            // землі з даних знімаємо без рамки й рівніше: видно саму землю
            let bare = w().def.wild.is_some();
            game::show_hud(!bare);
            pm().pitch = if n.contains("_up") { 0.16 } else if bare { -0.07 } else { -0.22 };
            crate::sky::frame(0.0);
            rt::frames(10).await;
            godot_print!("{n}: світлячки, метелики, листя, дерева, квіти {:?}, горобців і ворон {:?}", w().critters.count(), w().critters.birds());
            at(x, z, yaw, &n).await;
        }
    }
    // з чого складається кадр: COST=snow,home; найдорожчі моделі в полі зору
    if has("cost") {
        {
            let mut s = gm();
            (s.city, s.snow, s.bog, s.sand) = (1, 1, 1, 1);
        }
        let l = std::env::var("COST").unwrap_or("snow".into());
        for q in l.split(',') {
            let (land, place) = q.split_once(':').unwrap_or((q, "0/72/0.2"));
            if g().land != land {
                go_land(Id::new(land).s()).await;
            }
            let k: Vec<f32> = place.split('/').map(|x| x.parse().unwrap()).collect();
            crate::sky::force(Some(0.0));
            at(k[0], k[1], k[2], &format!("cost_{land}_{}_{}", k[0], k[1])).await;
            cost();
        }
        crate::sky::force(None);
    }
    // негода в кожній землі: буря з грозою, вимикач, світанок, бій під дощем
    // знаки завдань: де взяти, де здати, куди вернутися
    if has("signs") {
        use crate::world::Aim;
        let l: Vec<&'static db::Side> = db().side.iter().filter(|d| d.land == "home" && d.folk() && !d.trail).collect();
        let sign = |d: &db::Side| w().goals().iter().filter(|q| dist2(q.pos.x, q.pos.z, d.x, d.z) < 1.0).map(|q| q.aim).find(|a| matches!(a, Aim::Take | Aim::Give | Aim::Later));
        for d in &l {
            assert_eq!(sign(d), Some(Aim::Take), "{}", d.name);
            gm().side.insert(d.id, 1);
            assert_eq!(sign(d), Some(Aim::Later), "{}", d.name);
            for k in 0..d.spots.len() {
                gm().found.push(Id::new(&format!("{}_{k}", d.id)));
            }
            if let Some(b) = d.battle {
                gm().won.push(b);
            }
            assert_eq!(sign(d), Some(Aim::Give), "{}", d.name);
            gm().side.insert(d.id, 2);
            // далі тут може чекати наступне завдання того самого ланцюжка
            assert!(sign(d).is_none_or(|a| a == Aim::Take), "{}", d.name);
        }
        // знімки: одне нове, одне готове, одне в роботі
        let (a, b, c) = (l[0], l[1], l[2]);
        for (d, k) in [(a, 0), (b, 1), (c, 1)] {
            gm().side.insert(d.id, k);
        }
        gm().found.retain(|f| !f.starts_with(c.id.s()));
        gm().won.retain(|x| Some(*x) != c.battle);
        for (d, n) in [(a, "take"), (b, "give")] {
            wm().beacons();
            at(d.x + 1.5, d.z + 7.0, 0.0, &format!("sign_{n}")).await;
        }
        if !headless() {
            draw(true);
            crate::rt::spawn(async { screens::map().await });
            rt::frames(20).await;
            snap("sign_map").await;
            screens::drop_all();
        }
        godot_print!("SIGNS завдань перевірено: {}", l.len());
    }
    // торба: пошук за назвою, властивістю й набором, порядок
    if has("bag") {
        let all: Vec<Id> = db().i.items.keys().copied().collect();
        for (q, least) in [("меч", 3), ("МЕЧ", 3), ("атака", 20), ("набір", 5), ("легендарне", 3), ("перстень захист", 2), ("здоровя", 5), ("", all.len())] {
            let n = all.iter().filter(|i| screens::found_by(i, q)).count();
            godot_print!("BAG «{q}»: {n}");
            assert!(n >= least, "пошук");
        }
        assert_eq!(all.iter().filter(|i| screens::found_by(i, "жжжж")).count(), 0);
        gm().items = all.clone();
        for k in 0..5 {
            let mut l = all.clone();
            screens::arrange(&mut l, k);
            godot_print!("BAG порядок {k}: {:?}", l.iter().take(4).map(|i| gs::call(&db::item(i).name)).collect::<Vec<_>>());
        }
    }
    // звуки: усі файли на місці, у кожній землі свій голос; автографіка сходить униз і вертається без гойдання
    if has("sounds") {
        for n in crate::snd::ALL {
            assert!(crate::snd::there(n), "немає звуку {n}");
        }
        {
            let mut s = gm();
            (s.city, s.snow, s.bog, s.sand) = (1, 1, 1, 1);
        }
        for l in ["home", "city", "snow", "bog", "sand"] {
            if g().land != l {
                go_land(Id::new(l).s()).await;
            }
            for (f, t) in [(0.0, 0.42), (1.0, 0.42), (0.0, 0.95)] {
                gm().clock = t;
                crate::sky::force(Some(f));
                for _ in 0..200 {
                    crate::sky::frame(0.1);
                    crate::amb::frame(0.1);
                }
                let h = crate::snd::heard();
                godot_print!("SOUND {l} негода {f} година {t}: {h:.2?}");
                assert!(!h.is_empty() && (l == "city" || f == 0.0 || h.iter().any(|q| (q.0 == "loop_rain" || q.0 == "loop_storm") && q.1 > 0.3)), "не чути негоди");
            }
        }
        crate::sky::force(None);
        let mute = db().u.units.values().filter(|u| u.beast && crate::amb::voice(u).is_none()).map(|u| u.name.as_str()).collect::<Vec<_>>();
        godot_print!("без голосу: {mute:?}");
        let (mut e, mut n, mut top) = (game::Ease::new(), 0, 0);
        let mut turns = 0;
        for i in 0..1200 {
            // важка сцена 5 хвилин, далі легка; найвища сходинка завжди заважка
            let gpu = if i < 300 { 1.3 - 0.25 * n as f32 } else if n == 0 { 1.1 } else { 0.4 };
            let was = n;
            n = e.tick(n, 3, gpu, 0.3, gpu > 0.92);
            turns += (n != was) as i32;
            top = top.max(n);
        }
        godot_print!("EASE найглибше {top}, наприкінці {n}, змін {turns}");
        assert!((1..=3).contains(&top) && turns < 16, "автографіка гойдається");
        for n in [3, 0] {
            game::ease_to(n);
            rt::frames(3).await;
        }
    }
    if has("weather") {
        {
            let mut s = gm();
            (s.city, s.snow, s.bog, s.sand) = (1, 1, 1, 1);
        }
        for l in ["home", "city", "snow", "bog", "sand"] {
            if g().land != l {
                go_land(Id::new(l).s()).await;
            }
            for (on, f, t) in [(true, 1.0, 0.42), (false, 1.0, 0.42), (true, 1.0, 0.95), (true, 0.0, 0.25)] {
                gs::cfg_mut().weather = on;
                gm().clock = t;
                crate::sky::force(Some(f));
                for _ in 0..600 {
                    crate::sky::frame(0.1);
                }
                rt::frames(4).await;
                let n = w().sky.now;
                godot_print!("WEATHER {l} {on} {f}: {n:.2}");
                assert!(if on && f > 0.5 { n > 0.5 } else { n < 0.05 }, "погода не змінилася");
            }
        }
        gs::cfg_mut().weather = true;
        crate::sky::force(None);
    }
    if has("cards") {
        cards().await;
    }
    if has("look_mate") {
        {
            let mut s = gm();
            s.mates = vec!["iskra".into()];
            s.mate = Some("iskra".into());
            s.clock = 0.42;
        }
        at(-8.0, 60.0, 0.9, "m_walk").await;
        shots("bridge", &[("militia", 10), ("swords", 6), ("archers", 8)], "m_fight").await;
    }
    if has("look20") {
        let p = w().uses.iter().find(|u| matches!(u.act, Act::Board)).unwrap().pos;
        let c = v3(w().def.town.x, 0.0, w().def.town.z);
        let k = (c - v3(p.x, 0.0, p.z)).normalized_or_zero() * 4.0;
        at(p.x + k.x, p.z + k.z, k.x.atan2(k.z), "v0").await;
        gm().side.insert("reg_home1".into(), 1);
        wm().side_state();
        at(-52.0, 27.0, PI, "v2").await;
        let lost = [Squad("swords".into(), 4, 0, 0)];
        window(async move { let _ = screens::result(true, "hunt_fang".into(), &lost, &[("swords".into(), 1)], &[("swords".into(), 2)], &[], 350, 150, true).await; }, "v3").await;
        gm().side.insert("h_fang".into(), 1);
        for k in 0..3 {
            gm().found.push(Id::new(&format!("h_fang_{k}")));
        }
        wm().side_state();
        shots("hunt_fang", &[("swords", 6), ("archers", 8), ("militia", 10)], "fld").await;
    }
    if has("look_keep") {
        look_keep().await;
    }
    if has("reach") {
        reach().await;
    }
    if has("lands") {
        for _ in 0..2 {
            for l in ["city", "snow", "bog", "sand", "home"] {
                {
                    let mut s = gm();
                    s.stage = 4;
                    s.city = 6;
                    s.snow = 6;
                    s.bog = 6;
                    s.sand = 6;
                }
                go_land(l).await;
                rt::frames(20).await;
                let m = std::fs::read_to_string("/proc/self/statm").unwrap_or_default();
                godot_print!("land {l}: {} MB", m.split(' ').nth(1).and_then(|x| x.parse::<usize>().ok()).unwrap_or(0) / 256);
            }
        }
    }
    if has("back") {
        FAST.set(20.0);
        rt::spawn(clicker());
        strong();
        back().await;
    }
    if has("bog") {
        bog().await;
    }
    if has("city") {
        city().await;
    }
    if has("snow") {
        snow().await;
    }
    if has("night") {
        night().await;
    }
    if has("pad") {
        pad().await;
    }
    if has("quest") || has("quest2") || has("quest3") || has("quest4") || has("side") || has("place") || has("boxes") || has("hunts") {
        FAST.set(20.0);
        rt::spawn(clicker());
    }
    if has("quest") {
        quest().await;
    }
    if has("quest3") {
        strong();
        quest3().await;
    }
    if has("quest4") {
        strong();
        gm().snow = 6;
        quest4().await;
    }
    if has("lead") {
        lead();
    }
    // кожне побічне завдання досяжне на кожному кроці історії, після неї та у фіналі
    if has("givers") {
        givers().await;
    }
    if has("goals") {
        goals().await;
    }
    if has("news") {
        news().await;
    }
    if has("fair") {
        fair().await;
    }
    if has("place") {
        place().await;
    }
    if has("side") {
        strong();
        sides().await;
    }
    if has("hunts") {
        strong();
        hunts().await;
    }
    if has("magic") {
        magic().await;
    }
    if has("saves") {
        saves();
    }
    if has("stuck") {
        stuck().await;
    }
    if has("folk34") {
        folk34().await;
    }
    if has("vill") {
        for (land, n) in [("home", "v_home"), ("steppe", "v_steppe"), ("dump", "v_dump")] {
            if g().land != land {
                gm().dawn = 3;
                go_land(land).await;
            }
            gm().won.push("farm".into());
            gm().clock = 0.45;
            let (q, t) = {
                let x = w();
                (x.uses.iter().find(|u| matches!(u.act, Act::Dice)).unwrap().pos, if land == "home" { v2(-31.0, 25.0) } else { v2(x.def.town.x, x.def.town.z) })
            };
            // камера дивиться з боку поселення на стіл
            let d = (t - v2(q.x, q.z)).normalized() * 3.4;
            at(q.x + d.x, q.z + d.y, d.x.atan2(d.y), n).await;
            let who = w().soul_near(on(t.x, t.y));
            if let Some(p) = who {
                pm().place(p + v3(0.0, 0.1, 2.2));
                {
                    let mut x = wm();
                    x.gab = 0.0;
                    for _ in 0..4 {
                        x.tick(0.05, p + v3(0.0, 0.0, 2.2));
                    }
                }
                at(p.x + 0.7, p.z + 2.6, 0.0, &format!("{n}_say")).await;
            }
        }
    }
    if has("reels") {
        reels().await;
    }
    if has("voices") {
        voices().await;
    }
    if has("boxes") {
        boxes().await;
    }
    if has("grid") {
        FAST.set(20.0);
        grid(!has("fights")).await;
    }
    godot_print!("CHECK DONE");
    tree().quit();
}

fn army(l: &[(&str, i32)]) {
    gm().army = l.iter().map(|q| Squad(Id::new(q.0), q.1, 0, 0)).collect();
}
/// Готовий стан для пізніх частин гри.
fn strong() {
    {
        let mut s = gm();
        s.stage = 4;
        s.city = 6;
        s.gold = 2500;
        s.level = 6;
        s.lead = 185;
        s.atk = 5;
        s.def = 4;
    }
    gs::sync();
    army(&[("swords", 5), ("archers", 6), ("militia", 9), ("wolves", 6), ("healers", 6)]);
}

// ---------- проходження ----------
fn all_buttons(n: &Gd<Node>, out: &mut Vec<Gd<Button>>) {
    if let Ok(b) = n.clone().try_cast::<Button>() {
        out.push(b);
    }
    n.get_children().iter_shared().for_each(|c| all_buttons(&c, out));
}
/// Натискає розумну кнопку в кожному вікні, що відкрилося.
async fn clicker() {
    loop {
        rt::frames(2).await;
        let Some(t) = screens::top() else { continue };
        let mut l = vec![];
        all_buttons(&t, &mut l);
        l.retain(|b| !b.is_disabled());
        // картки дарів без власного напису: беремо третю, вона лише для цього героя
        if l.iter().filter(|b| b.is_visible_in_tree()).count() == 3 && l.iter().all(|b| b.get_text().is_empty()) {
            l[2].clone().emit_signal("pressed", &[]);
            continue;
        }
        l.retain(|b| !b.get_text().is_empty());
        let texts: Vec<String> = l.iter().map(|b| b.get_text().to_string()).collect();
        let find = |s: &str| texts.iter().position(|t| t == s);
        let k = if let Some(k) = find("До бою!").or(find("Рушати")).or(find("Далі: військо")) {
            k
        } else if let Some(k) = find("Готово") {
            if texts.iter().any(|t| t.starts_with("Забути")) {
                spend_all();
            } else {
                buy();
            }
            k
        } else if find("Спробувати ще раз").is_some() || find("Найняти військо").is_some() {
            l.len() - 1
        } else {
            0
        };
        if let Some(b) = l.get_mut(k) {
            b.emit_signal("pressed", &[]);
        }
    }
}
/// Вивчає все, на що вистачає очок.
fn spend_all() {
    while let Some(t) = db().m.skills.keys().find(|t| gs::can_learn(t)) {
        gs::learn(*t);
    }
}
/// Вербування: по одному воїну кожного виду, доки вистачає золота.
fn buy() {
    let l: &[&str] = match g().land.s() {
        "home" => &["swords", "swords", "archers", "wolves", "militia"],
        "snow" => &["yetis", "drakes", "bulls", "huskies", "swords", "archers"],
        "sand" => &["drakes", "dawnguard", "firebirds", "dancers", "lancers", "crossbows", "molfars"],
        "bog" => &["treants", "dawnguard", "shrooms", "crossbows", "molfars", "frogs", "halberds"],
        _ => &["swords", "archers", "lampers", "stags", "wolves", "healers", "militia"],
    };
    let mut any = true;
    while any {
        any = false;
        for id in l {
            if gs::can_hire(id) > 0 {
                screens::hire((*id).into(), 1);
                any = true;
            }
        }
    }
}
async fn go(f: impl Fn(&Act) -> bool) {
    let l: Vec<Use> = w().uses.iter().filter(|u| f(&u.act)).cloned().collect();
    assert!(!l.is_empty(), "немає такого місця");
    for u in l {
        story::interact(u).await;
    }
}
async fn gate(to: &str) {
    go(|a| matches!(a, Act::Gate(t) if *t == to)).await;
    assert!(g().land == to, "портал не привів до {to}");
}
async fn win(id: &str) {
    let mut n = 0;
    while !gs::won(id) && n < 8 {
        n += 1;
        let ids = match g().land.s() {
            "home" => &db().u.recruits,
            "snow" => &db().u.recruits_snow,
            "bog" => &db().u.recruits_bog,
            "sand" => &db().u.recruits_sand,
            _ => &db().u.recruits_city,
        };
        screens::recruit("Військо", ids).await;
        let at = w().sites[id].pos + v3(0.0, 0.3, 5.0);
        pm().place(at);
        // тут перевіряється хід завдань, а не сила війська: ворогів лишається по одному
        battle::FEEBLE.set(true);
        story::enter(id.into()).await;
        battle::FEEBLE.set(false);
    }
    let s = g().clone();
    godot_print!("{id} won {} tries {n} lvl {} lead {} gold {} army {:?}", gs::won(id), s.level, gs::stat("lead"), s.gold, s.army);
    assert!(gs::won(id), "бій {id} не пройдено");
    assert!(s.army.iter().chain(&s.reserve).all(|a| a.1 > 0 && a.1 <= db::MAX_STACK) && s.army.len() <= gs::SLOTS && s.reserve.len() <= gs::RES);
}
async fn quest() {
    go(|a| matches!(a, Act::Elder)).await;
    go(|a| matches!(a, Act::Recruiter)).await;
    go(|a| matches!(a, Act::Chest)).await;
    assert!(g().stage == 2 && g().chest && g().spells["fire"] == 2);
    for id in ["farm", "bridge", "fort"] {
        win(id).await;
    }
    assert_eq!(g().stage, 3);
    go(|a| matches!(a, Act::Elder)).await;
    assert_eq!(g().stage, 4);
    godot_print!("part 1 choice {}", g().choice);
    quest2().await;
    quest3().await;
    quest4().await;
    quest5().await;
    saves();
}
async fn quest2() {
    go_land("city").await;
    go(|a| matches!(a, Act::Pylyp)).await;
    assert_eq!(g().city, 2);
    win("c_gate").await;
    win("c_stairs").await;
    assert_eq!(g().city, 3);
    gate("crypt").await;
    for ic in ["fire", "hand", "fire", "shield", "crown_a", "skull"] {
        let at = w().crypt.as_ref().unwrap().plates.iter().find(|q| q.1 == ic).unwrap().0;
        wm().tick(0.0, at);
        wm().tick(0.0, v3(0.0, 0.0, 3.0));
    }
    assert!(crypt::solved());
    let to = wm().tick(0.0, v3(-8.0, 0.0, -8.5));
    godot_print!("portal -> {to:?}");
    assert!(to.is_some());
    go(|a| matches!(a, Act::Box { .. })).await;
    win("c_crypt").await;
    gate_first("city").await;
    win("c_lady").await;
    go(|a| matches!(a, Act::Pylyp)).await;
    assert_eq!(g().city, 6);
    godot_print!("part 2 items {:?} eq {:?}", g().items, g().eq);
}
async fn gate_first(to: &str) {
    let u = w().uses.iter().find(|u| matches!(u.act, Act::Gate(t) if t == to)).cloned().unwrap();
    story::interact(u).await;
}
async fn quest3() {
    if g().land != "city" {
        go_land("city").await;
    }
    go_land("snow").await;
    go(|a| matches!(a, Act::Horytsvita)).await;
    assert_eq!(g().snow, 2);
    win("s_pass").await;
    win("s_lake").await;
    assert_eq!(g().snow, 3);
    godot_print!("fallen {:?} cost {}", g().fallen, gs::heal_cost());
    gs::heal();
    for (k, v) in [2, 0, 6, 4].into_iter().enumerate() {
        while g().lens[k] != v && !gs::found("lens") {
            wm().turn_lens(k);
        }
    }
    assert!(gs::found("lens") && g().snow == 4, "лінзи не склалися");
    let mut n = 0;
    while !gs::won("s_throne") && n < 6 {
        n += 1;
        spend_all();
        screens::recruit("Військо", &db().u.recruits_snow).await;
        battle::FEEBLE.set(true);
        story::enter("s_wall".into()).await;
        battle::FEEBLE.set(false);
    }
    godot_print!("castle tries {n} army {:?} gold {} lvl {}", g().army, g().gold, g().level);
    assert_eq!(g().snow, 5);
    go(|a| matches!(a, Act::Horytsvita)).await;
    assert_eq!(g().snow, 6);
    go_land("home").await;
    gm().clock = 0.86;
    wm().tick(0.0, on(0.0, 60.0));
    assert!(w().sites["n_field"].live, "нічних ворогів немає");
    story::enter("n_field".into()).await;
    wm().tick(0.0, on(0.0, 60.0));
    godot_print!("night fight: still there {} nights {:?}", w().sites["n_field"].live, g().nights);
}
async fn quest4() {
    if g().land != "snow" {
        go_land("snow").await;
    }
    go_land("bog").await;
    assert_eq!(g().bog, 1);
    go(|a| matches!(a, Act::Odarka)).await;
    assert_eq!(g().bog, 2);
    win("b_dam").await;
    win("b_nest").await;
    assert_eq!(g().bog, 3);
    go(|a| matches!(a, Act::Tune)).await;
    // хибна нота посередині скидає мелодію
    for i in [2, 0, 1].into_iter().chain(crate::bog::TUNE) {
        crate::bog::strike(i);
    }
    assert!(gs::found("bells") && g().bog == 4, "дзвони не склалися");
    win("b_heart").await;
    assert_eq!(g().bog, 5);
    go(|a| matches!(a, Act::Odarka)).await;
    assert_eq!(g().bog, 6);
    godot_print!("part 4 lead {} army {:?} skills {}", gs::stat("lead"), g().army, g().skills.len());
}
async fn quest5() {
    if g().land != "bog" {
        go_land("bog").await;
    }
    go_land("sand").await;
    assert_eq!(g().sand, 1);
    go(|a| matches!(a, Act::Solomia)).await;
    assert_eq!(g().sand, 2);
    win("d_salt").await;
    win("d_glass").await;
    assert_eq!(g().sand, 3);
    // чаші: перебираємо всі набори дотиків, доки не погаснуть
    let mut best = None;
    for m in 0..32u32 {
        let mut s = g().bowls.clone();
        for i in (0..5).filter(|i| m >> i & 1 == 1) {
            for k in [i, (i + 1) % 5, (i + 4) % 5] {
                s[k] = !s[k];
            }
        }
        if s.iter().all(|b| !b) && best.is_none_or(|b: u32| m.count_ones() < b.count_ones()) {
            best = Some(m);
        }
    }
    let m = best.expect("вогні не гасяться");
    godot_print!("вогні: дотиків {}", m.count_ones());
    for i in (0..5usize).filter(|i| m >> i & 1 == 1) {
        go(|a| matches!(a, Act::Bowl(k) if *k == i)).await;
    }
    assert!(gs::found("bowls") && g().sand == 4, "вогні не згасли");
    let mut n = 0;
    while !gs::won("d_queen") && n < 16 {
        n += 1;
        // гравець на цей час уже вклав свої очки вмінь
        spend_all();
        gs::heal();
        screens::recruit("Військо", &db().u.recruits_sand).await;
        battle::FEEBLE.set(true);
        story::enter("d_gate".into()).await;
        battle::FEEBLE.set(false);
        godot_print!("спроба {n}: ворота {} королева {}", gs::won("d_gate"), gs::won("d_queen"));
    }
    godot_print!("first outpost tries {n} army {:?} gold {} lvl {}", g().army, g().gold, g().level);
    assert_eq!(g().sand, 5);
    go(|a| matches!(a, Act::Hearth)).await;
    assert!(g().sand == 6);
}
/// Застава: усі будівлі до найвищого рівня, найм, комора; гілки гвардії; складність; набори.
async fn camp16() {
    {
        let mut s = gm();
        s.stage = 4;
        s.gold = 90000;
    }
    wm().keep_yard();
    let n = w().uses.iter().filter(|u| matches!(u.act, Act::Keeper)).count();
    assert_eq!(n, 1);
    let (lead, mana) = (gs::stat("lead"), gs::stat("mana_max"));
    for id in db().c.keep.keys() {
        for k in 1..=3 {
            assert!(gs::build(*id), "{id} не будується");
            wm().raise(*id);
            assert!(w().keep[id].0 == k);
        }
        assert!(!gs::build(*id));
    }
    assert!(gs::stat("lead") == lead + 70 && gs::stat("mana_max") == mana + 14 && gs::item_max() == 8);
    gm().day += 3;
    assert_eq!(gs::till(), 380 * 3);
    gs::take_till();
    assert_eq!(gs::till(), 0);
    assert!(gs::keep_hire().iter().any(|q| *q == "dawnspears"));
    // збудоване справді наймається, хоч би де була історія
    for u in gs::keep_hire() {
        assert!(crate::tale::hired(&u), "застава не дає {u}");
    }
    army(&[("swords", 5), ("archers", 5)]);
    gm().reserve = vec![];
    gm().lead = 900;
    gm().army[0].2 = 600;
    assert!(g().army[0].ripe() && !g().army[1].ripe());
    let hp = g().army[0].unit().hp;
    screens::ways().await;
    assert!(db::branch(g().army[0].3) == 1 && g().army[0].unit().hp > hp, "гілку не обрано");
    // гілка не губиться в резерві й не змішується з іншою
    gm().army.push(Squad("swords".into(), 3, 600, 2));
    assert!(gs::to_reserve(0) && db::branch(g().reserve[0].3) == 1);
    assert!(gs::to_reserve(1) && g().reserve.len() == 2 && db::branch(g().reserve[1].3) == 2, "{:?}", g().reserve);
    assert!(gs::from_reserve(0) && db::branch(g().army.last().unwrap().3) == 1);
    for (id, u) in &db().u.units {
        for k in 1..=u.ways.len() as i32 {
            let q = db::ranked(*id, 3, k);
            assert!(q.name == u.ways[k as usize - 1].name && !u.ways[k as usize - 1].tell().is_empty());
        }
    }
    let e = |d| db::foe("ash_knights".into(), d, 100).hp;
    assert!(e(0) < e(1) && e(1) < e(2));
    for (k, s) in &db().i.sets {
        let l: Vec<Id> = db().i.items.iter().filter(|(_, i)| i.set == Some(*k)).map(|q| *q.0).collect();
        let top: usize = s.bonus.keys().map(|k| k.parse().unwrap()).max().unwrap();
        gm().eq.clear();
        for i in &l {
            gs::gain(*i);
            gs::equip(*i);
        }
        godot_print!("набір {}: речей {}, вдягнено {}, треба {top}", s.name, l.len(), gs::set_count(k));
        assert!(gs::set_count(k) >= top as i32, "набір {k} не зібрати");
    }
    godot_print!("camp ok");
}
/// Супутники: взяти кожного, дія в бою, особиста справа.
async fn mates() {
    {
        let mut s = gm();
        (s.stage, s.city, s.snow, s.bog, s.sand) = (4, 6, 6, 6, 2);
        s.lead = 300;
        s.level = 8;
    }
    gs::sync();
    for (id, d) in &db().c.mates {
        for (n, q) in d.quests.iter().enumerate() {
            let (i, s) = db().side.iter().enumerate().find(|(_, s)| s.id == *q).unwrap();
            if g().land != s.land {
                go_land(s.land.s()).await;
            }
            let ask = |i: usize| story::side(i);
            ask(i).await;
            assert_eq!(gs::side_state(q), 1);
            for k in 0..s.spots.len() {
                go(|a| matches!(a, Act::Spot(a, b) if (*a, *b) == (i, k))).await;
            }
            ask(i).await;
            assert_eq!(gs::side_state(q), 2);
            if n == 0 {
                assert!(g().mates.contains(id));
                crate::keep::take(Some(*id));
                crate::keep::follow(0.1);
            }
            let p = gs::mate_power();
            army(&[("swords", 6), ("archers", 6), ("berserks", 4)]);
            battle::start(w().sites.keys().find(|k| !db::battle(k).drill).unwrap().s().into(), None, 5.0, false);
            my_turn().await;
            while !b().hero_turn() {
                battle::do_guard();
                rt::frames(2).await;
                my_turn().await;
            }
            assert!(gs::acts().contains(&d.act));
            let was = (b().stacks.len(), b().alive(1).iter().map(|q| b().stacks[*q].total()).sum::<i32>());
            battle::pick_act(d.act);
            if b().mode == Mode::Abil {
                let foe = db().m.acts[&d.act].kind == db::Kind::Enemy;
                let q = b().alive(if foe { 1 } else { 0 })[0];
                let c = b().stacks[q].cell;
                bm().cursor = c;
                bm().aim();
                assert!(b().intent() == Intent::Abil, "{id}: дію не застосувати");
                battle::confirm();
            }
            my_turn().await;
            let now = (b().stacks.len(), b().alive(1).iter().map(|q| b().stacks[*q].total()).sum::<i32>());
            godot_print!("{id} дія {}: сила {p}, загонів {}→{}, вороги {}→{}, знову через {}", db().m.acts[&d.act].name, was.0, now.0, was.1, now.1, battle::act_wait(&b(), &d.act));
            bm().fast = 20.0;
            if !b().auto {
                battle::toggle_auto();
            }
            battle::outcome().await;
            battle::close();
        }
        assert!(gs::mate_full(id));
    }
    godot_print!("mates ok");
}
/// Усі побічні завдання: взяти, виконати, обрати кінець.
async fn sides() {
    // L=salt,pale перевіряє завдання вказаних земель
    let only = std::env::var("L").unwrap_or("home,city,snow,bog,sand".into());
    for l in only.split(',') {
        if g().land != l {
            go_land(Id::new(l).s()).await;
        }
        for (i, d) in db().side.iter().enumerate().filter(|(_, d)| d.land == *l && d.mate.is_none() && d.by.is_none() && d.hunt.is_none() && !d.id.starts_with("reg_")) {
            let near = w().blockers.iter().filter(|q| dist2(q[0], q[1], d.x, d.z) < q[2] + 1.1).count();
            go(|a| matches!(a, Act::Side(k) if *k == i)).await;
            assert_eq!(gs::side_state(&d.id), 1);
            for (k, s) in d.spots.iter().enumerate() {
                let c = w().blockers.iter().filter(|q| dist2(q[0], q[1], s.x, s.z) < q[2] + 0.6).count();
                godot_print!("   spot {k} at {:.0},{:.0} y {:.1} crowded {c}", s.x, s.z, on(s.x, s.z).y);
                go(|a| matches!(a, Act::Spot(a, b) if (*a, *b) == (i, k))).await;
            }
            if let Some(b) = d.battle {
                assert!(w().sites[&b].live, "ворогів завдання немає");
                win(b.s()).await;
            }
            go(|a| matches!(a, Act::Side(k) if *k == i)).await;
            assert_eq!(gs::side_state(&d.id), 2);
            godot_print!("SIDE {} done, npc crowded {near}, gold {} lead {}", d.id, g().gold, gs::stat("lead"));
        }
    }
    assert!(g().skills.keys().all(|k| db().m.skills.contains_key(k)));
}
/// 2.0: скрині з єдиними речами, тестова броня, поранені, полювання й ланцюжки регалій.
async fn hunts() {
    // велику історію пройдено: люди стоять на своїх звичних місцях
    crate::tale::ORDER.iter().for_each(|l| pass_land(l));
    // скрині не дають речей: лише сувої, золото й кристали
    assert!(db().lands.values().flat_map(|l| &l.boxes).all(|b| b.items.iter().all(|i| i.starts_with('#'))), "у скрині річ");
    assert_eq!(gs::xp_need(), gs::xp_at(g().level));
    let (hp, atk) = (db::unit("hero").hp, gs::stat("atk"));
    gs::equip("b_test".into());
    assert!(db::unit("hero").hp >= hp + 700 && gs::stat("atk") == atk + 30 && db::unit("hero").regen >= 200);
    // «Сойчине око» і пораненні
    {
        let mut s = gm();
        s.hero = "ustyna".into();
        s.skills.insert("u5".into(), 1);
    }
    assert!(gs::troop(db::unit("archers")).crit >= 35 && gs::troop(db::unit("swords")).crit == 25 && gs::sk("u5") == 225);
    let n = g().army[0].1;
    let one = (g().army[0].0, 1, 0, g().army[0].3, gs::now() + 1.0);
    gm().hurt.push(one);
    gm().army[0].1 -= 1;
    assert!(gs::recover(false) == 0 && gs::recover(true) == 1 && g().army[0].1 >= n && g().hurt.is_empty());
    for l in ["home", "city", "snow", "bog", "sand"] {
        if g().land != l {
            go_land(Id::new(l).s()).await;
        }
        {
            let x = w();
            let u = x.uses.iter().find(|u| matches!(u.act, Act::Board)).expect("немає дошки");
            godot_print!("BOARD {l} {:.0},{:.0} y {:.1}", u.pos.x, u.pos.z, u.pos.y);
        }
        for (i, d) in db().side.iter().enumerate().filter(|(_, d)| d.land == l && (d.hunt.is_some() || d.id.starts_with("reg_"))) {
            let near = w().blockers.iter().filter(|q| dist2(q[0], q[1], d.x, d.z) < q[2] + 0.9).count();
            if d.hunt.is_some() {
                gm().side.insert(d.id, 1);
                wm().side_state();
            } else {
                assert!(gs::side_open(d), "{} закрите", d.id);
                go(|a| matches!(a, Act::Side(k) if *k == i)).await;
            }
            assert_eq!(gs::side_state(&d.id), 1);
            for (k, s) in d.spots.iter().enumerate() {
                let c = w().blockers.iter().filter(|q| dist2(q[0], q[1], s.x, s.z) < q[2] + 0.6).count();
                if c > 0 || on(s.x, s.z).y < 0.3 {
                    godot_print!("   {} місце {k} {:.0},{:.0} y {:.1} тісно {c}", d.id, s.x, s.z, on(s.x, s.z).y);
                    let dry = (0..900).map(|q| (q as f32 * 2.4, 1.2 * (q as f32).sqrt())).map(|(a, r)| (s.x + r * a.cos(), s.z + r * a.sin())).find(|q| on(q.0, q.1).y > 0.8 && w().blockers.iter().all(|b| dist2(b[0], b[1], q.0, q.1) > b[2] + 1.5));
                    godot_print!("   сухо: {dry:?}");
                }
                if d.trail {
                    assert!(gs::trail(d) == k && !w().sites[&d.battle.unwrap()].live);
                }
                go(|a| matches!(a, Act::Spot(a, b) if (*a, *b) == (i, k))).await;
            }
            if let Some(b) = d.battle {
                assert!(w().sites[&b].live && !gs::side_ready(d), "{b}: ворога немає");
                win(b.s()).await;
                crate::battle::PREP.set(false);
            }
            assert!(gs::side_ready(d));
            if d.hunt.is_none() {
                go(|a| matches!(a, Act::Side(k) if *k == i)).await;
                assert_eq!(gs::side_state(&d.id), 2);
            }
            godot_print!("HUNT {} ok, тісно {near}", d.id);
        }
    }
    let n = g().items.iter().filter(|i| db::item(i).slot == "regalia").count();
    assert_eq!(n, 5);
    let was = gs::sk("m_flow");
    gs::equip("q_orb".into());
    let u = gs::troop(db::unit("swords"));
    godot_print!("regalia: мана {} → {}, лікування {}%", was, gs::sk("m_flow"), u.mend);
    assert!(u.mend == 22 && gs::sk("m_flow") == was + 13);
}
/// Кожне закляття й кожна дія героїні в справжньому бою, автобій посеред ходу.
async fn magic() {
    {
        let mut s = gm();
        for k in db().m.spells.keys() {
            s.spells.insert(*k, 2);
        }
        s.mana_max = 200;
        s.hpoints = 60;
        s.points = 90;
        s.lead = 400;
        s.level = 9;
    }
    for h in ["yaryna", "ustyna", "zlata", "rohneda"] {
        gm().hero = h.into();
        spend_all();
        gs::sync();
        army(&[("swords", 6), ("archers", 6), ("frogs", 5), ("wasps", 6), ("berserks", 4), ("shrooms", 3), ("drakes", 2)]);
        FAST.set(3.0);
        battle::start("fort".into(), None, 5.0, false);
        my_turn().await;
        while !b().hero_turn() {
            battle::do_guard();
            rt::frames(2).await;
            my_turn().await;
        }
        for a in gs::acts() {
            if !battle::on_field() || !b().hero_turn() {
                break;
            }
            // дія, що закінчує хід, перевіряється в автобої
            if db().m.acts[&a].fin {
                continue;
            }
            battle::pick_act(a);
            if b().mode == Mode::Abil {
                let q = b().alive(1).into_iter().min_by_key(|q| battle::dist(b().stacks[*q].cell, b().stacks[b().hs].cell)).unwrap();
                let c = b().stacks[q].cell;
                bm().cursor = c;
                bm().aim();
                if b().intent() == Intent::Abil { battle::confirm() } else { bm().mode = Mode::Plain }
            }
            my_turn().await;
            godot_print!("{h} act {a}: next {}", battle::act_wait(&b(), &a));
        }
        for (id, d) in &db().m.spells {
            if !battle::on_field() || !b().hero_turn() || b().alive(1).is_empty() {
                break;
            }
            {
                let mut x = bm();
                x.renew();
                x.mode = Mode::Spell(*id);
                let t = match d.target {
                    db::Kind::Enemy => x.alive(1)[0],
                    _ => *x.alive(0).last().unwrap(),
                };
                let free = (0..x.cells.len() as i32).filter(|c| x.vacant(*c)).nth(40).unwrap();
                x.cursor = if d.target == db::Kind::Cell { free } else { x.stacks[t].cell };
                x.aim();
            }
            let was = b().mana;
            assert!(b().intent() == Intent::Cast, "{id} не цілиться");
            battle::confirm();
            my_turn().await;
            if *id == "hop" {
                let c = {
                    let x = b();
                    (0..x.cells.len() as i32).find(|c| x.vacant(*c) && matches!(x.mode, Mode::Hop(q) if battle::dist(x.stacks[q].cell, *c) <= 3)).unwrap()
                };
                bm().cursor = c;
                battle::confirm();
                my_turn().await;
            }
            godot_print!("{h} spell {id}: mana {was} -> {}, stacks {}", b().mana, b().stacks.len());
            assert!(b().mana < was || gs::sk("m_echo") > 0);
        }
        battle::toggle_auto();
        bm().fast = 20.0;
        let r = battle::outcome().await;
        godot_print!("{h}: win {} rounds {} left {:?}", r.win, r.rounds, r.left);
        battle::close();
    }
    for _ in 0..3 {
        let v = gs::cfg().bspeed;
        gs::cfg_mut().bspeed = match v { 1 => 2, 2 => 4, _ => 1 };
    }
    assert_eq!(gs::cfg().bspeed, 1);
}
/// Збереження: нове, від версії 1.3 (дроби) та від 1.0.
fn saves() {
    // до тридцятого рівня вистачає очок на всі вміння будь-якого героя й класу
    for h in db().m.heroes.keys() {
        for c in db().m.classes.keys() {
            gs::start_as(h, c);
            let need = |p: &str| (0..db().m.branches.len()).filter(|b| db().m.branches[*b].pool == *p).flat_map(crate::tree::of).map(|i| db().m.skills[&i].vals.len() as i32).sum::<i32>();
            let (a, b, k) = gs::points_at(30);
            assert!(need("army") <= a && need("hero") <= b && need("class") <= k, "{h} {c}: очок замало");
        }
    }
    gs::new_game();
    let a = g().clone();
    let t = serde_json::to_string(&a).unwrap();
    gs::new_game();
    let ok = gs::load_text(&t);
    godot_print!("load {ok} army {} eq {} shops {}", g().army == a.army, g().eq == a.eq, g().shops == a.shops);
    assert!(ok && g().army == a.army && g().lead == a.lead && g().skills == a.skills && g().hero == a.hero && g().eq == a.eq && g().shops == a.shops);
    // дев'ять загонів зі старої гри: п'ять у строю, решта в резерві, ніхто не зник
    {
        let mut v: serde_json::Value = serde_json::from_str(&t).unwrap();
        let l: Vec<&str> = vec!["swords", "archers", "healers", "militia", "foxes", "slingers", "reapers", "wolves", "monks"];
        v["army"] = serde_json::json!(l.iter().map(|q| serde_json::json!([q, 2, 0, 0])).collect::<Vec<_>>());
        v["reserve"] = serde_json::json!([]);
        assert!(gs::load_text(&v.to_string()));
        godot_print!("SLOTS у строю {}, у резерві {}", g().army.len(), g().reserve.len());
        assert!(g().army.len() == 5 && g().reserve.len() == 4);
    }
    // 2.9: понад десять у загоні розкладається на кілька загонів без втрат
    {
        let mut v: serde_json::Value = serde_json::from_str(&t).unwrap();
        v["army"] = serde_json::json!([["reapers", 34, 100, 0]]);
        v["reserve"] = serde_json::json!([["swords", 25, 70, 0]]);
        assert!(gs::load_text(&v.to_string()));
        let sum = |id: &str| g().army.iter().chain(&g().reserve).filter(|q| q.0 == *id).map(|q| q.1).sum::<i32>();
        assert!(sum("reapers") == 34 && sum("swords") == 25 && g().army.iter().chain(&g().reserve).all(|q| q.1 <= db::MAX_STACK), "{:?} {:?}", g().army, g().reserve);
    }
    // GDScript писав цілі числа з «.0»
    let old13 = r#"{"ver":"1.3.0","gold":812.0,"xp":15.0,"level":3.0,"lead":104.0,"atk":1.0,"def":1.0,"magic":2.0,"mana_max":14.0,"army":[["reapers",8.0],["wolves",3.0]],"reserve":[],"stock":{"militia":5.0},"spells":{"fire":2.0,"heal":1.0,"stone":1.0},"paths":{"order":0.0,"power":0.0,"anarchy":0.0,"mastery":0.0},"talents":["o1"],"stage":2.0,"won":["farm"],"chest":true,"choice":"","pos":[1.5,60.0],"yaw":0.0,"horse":[2.0,60.0],"points":1.0,"time":5.0,"found":["f3"],"stones":[0.0],"herbs":2.0,"pages":1.0,"notes":[],"items":["w_captain","p_saddle"],"eq":{"weapon":"w_captain","h_saddle":"p_saddle"},"shops":{"olana":["w_axe"]},"land":"home","city":0.0,"lit":0.0,"snow":0.0,"clock":0.5,"day":2.0,"fallen":{"militia":2.0},"nights":{},"lens":[5.0,3.0,1.0,0.0]}"#;
    assert!(gs::load_text(old13));
    let s = g().clone();
    assert!(s.gold == 812 && s.army[0].0 == "reapers" && s.army[0].1 > 0 && s.fallen["militia"] > 0 && s.stones == [0] && s.shops["olana"].len() == 1);
    let old10 = r#"{"ver":"1.0.0","gold":500,"xp":20,"level":3,"lead":660,"atk":4,"def":3,"magic":3,"mana_max":16,"army":[["militia",10],["swords",8],["runists",3]],"reserve":[["wolves",10]],"stock":{"militia":5},"spells":{"fire":2,"heal":1,"stone":1},"paths":{"order":1,"power":1,"anarchy":0,"mastery":0},"stage":2,"won":["farm"],"chest":true,"choice":"","pos":[0,60],"yaw":0.0,"horse":[2,60],"points":0,"time":5.0}"#;
    assert!(gs::load_text(old10));
    let s = g().clone();
    godot_print!("old save lead {} points {} army {:?} reserve {:?} gold {}", s.lead, s.points, s.army, s.reserve, s.gold);
    assert!((s.points, s.kpoints) == (gs::points_at(s.level).0, gs::points_at(s.level).2) && s.skills.is_empty() && gs::stat("lead") == 5 * (114 + 4 * (s.level - 1)) && s.gold > 500);
    let old14 = r#"{"ver":"1.4.0","gold":100,"xp":0,"level":4,"lead":131,"atk":3,"def":1,"magic":2,"mana_max":20,"army":[["reapers",8],["wolves",3]],"reserve":[],"stock":{},"spells":{"fire":2,"heal":1,"stone":1},"paths":{"order":0,"power":0,"anarchy":0,"mastery":0},"talents":["o1","p1","m1"],"snow":0,"shops":{}}"#;
    assert!(gs::load_text(old14));
    let s = g().clone();
    assert!(s.points == gs::points_at(4).0 && s.hpoints >= gs::points_at(4).1 && s.atk == 1 && s.mana_max == 14 && s.shops.contains_key("bog") && s.stock.contains_key("frogs"), "перехід із 1.4: {s:?}");
    assert!(!gs::load_text("{\"army\":5}") && !gs::load_text("зіпсовано"));
    assert!(gs::save() && gs::has_save());
    gs::new_game();
    assert!(gs::load_game() && g().gold == s.gold);
    gs::delete_save();
    // збереження 1.5: загони без гілок, без застави, супутників і складності
    let t = {
        gs::new_game();
        let mut s = gm();
        (s.stage, s.city, s.snow, s.bog) = (4, 6, 6, 6);
        s.army = vec![Squad("swords".into(), 4, 510, 0)];
        let mut v = serde_json::to_value(&*s).unwrap();
        let o = v.as_object_mut().unwrap();
        for k in ["diff", "sand", "bowls", "keep", "till", "mates", "mate", "fin"] {
            o.remove(k);
        }
        o["army"][0].as_array_mut().unwrap().pop();
        o["shops"].as_object_mut().unwrap().retain(|k, _| k != "sand" && k != "keep");
        o["stock"].as_object_mut().unwrap().retain(|k, _| k != "halberds" && k != "knights");
        v.to_string()
    };
    assert!(gs::load_text(&t), "збереження 1.5 не читається");
    {
        let s = g();
        assert!(s.diff == 1 && s.sand == 0 && s.bowls.len() == 5 && s.army[0].0 == "swords" && s.army[0].2 == 510 && s.army[0].ripe());
        assert!(s.shops.contains_key("sand") && s.shops.contains_key("keep") && s.stock["halberds"] > 0);
    }
    godot_print!("saves ok");
}
/// Портрети на повен зріст для друкованого довідника: `/tmp/units/<загін>.png`.
async fn cards() {
    // пам'яті програмного малювання на всіх одразу не вистачає: можна знімати частинами
    let num = |k: &str, d: usize| std::env::var(k).ok().and_then(|x| x.parse().ok()).unwrap_or(d);
    let _ = std::fs::create_dir_all(out("units"));
    // світ позаду не потрібен: без нього портрети знімаються швидко
    w().root.clone().set_visible(false);
    let mut vp = SubViewport::new_alloc();
    vp.set_size(Vector2i::new(440, 560));
    vp.set_use_own_world_3d(true);
    vp.set_msaa_3d(viewport::Msaa::MSAA_4X);
    vp.set_update_mode(sub_viewport::UpdateMode::ALWAYS);
    game::host().add_child(&vp);
    let mut e = crate::faces::studio(&mut vp, Color::BLACK, true);
    let mut c = Camera3D::new_alloc();
    c.set_fov(26.0);
    vp.add_child(&c);
    let only = game::auto().unwrap_or("").contains("birds");
    let new = game::auto().unwrap_or("").contains("new");
    for (id, u) in db().u.units.iter().skip_while(|q| new && *q.0 != "brigands").skip(num("FROM", 0)).take(num("COUNT", 999)).filter(|q| !game::auto().unwrap_or("").contains("riders") || q.1.looks[0].mount.is_some() || *q.0 == "iron_golems").filter(|q| !only || q.1.looks[0].file.is_some()) {
        let mut n = crate::art::figure(id, 0);
        vp.add_child(&n);
        n.set_rotation_degrees(v3(0.0, if game::auto().unwrap_or("").contains("front") { 0.0 } else { -30.0 }, 0.0));
        crate::art::play(&n, &u.idle, 0.0, 1.0);
        let d = &u.looks[0];
        e.set_bg_color(if d.ash || d.dark { rgb(0.16, 0.085, 0.06) } else if d.fog || d.frost { rgb(0.06, 0.1, 0.14) } else { rgb(0.1, 0.13, 0.15) });
        let s = d.size();
        let (h, m) = match d.file.map(|f| f.s()) {
            None if d.beast.is_some() => (u.height() * 1.4, u.height() * 0.5),
            None if d.mount.as_ref().is_some_and(|m| m.file == "mammoth") => (6.0, 2.0),
            None if d.mount.is_some() => (3.9, 1.4),
            None if d.build.is_some() => (2.5 * s, 1.0 * s),
            None => (2.2 * s, 0.98 * s),
            Some("forest_monster.glb") => (u.height() * 1.55, u.height() * 0.66),
            Some("Bull.gltf") => (10.5 * s, 2.7 * s),
            Some("Fox.gltf" | "Wolf.gltf" | "Husky.gltf") => (5.5 * s, 1.45 * s),
            Some(_) => {
                let q = crate::art::bounds(&n);
                let w = q.size.x.max(q.size.z * 0.8);
                ((q.size.y * if *id == "wasps" { 1.7 } else { 1.12 }).max(w * if d.lift > 0.0 { 1.5 } else { 1.25 }) * s, (q.position.y + q.size.y * 0.5) * s)
            }
        };
        let far = h * 0.5 / rad(13.0).tan();
        c.look_at_from_position(v3(0.0, m + h * 0.12, far), v3(0.0, m, 0.0));
        rt::frames(3).await;
        if let Some(i) = vp.get_texture().and_then(|t| t.get_image()) {
            i.save_png(&out(&format!("units/{id}.png")));
        }
        n.free();
        if std::env::var("MEM").is_ok() {
            let m = std::fs::read_to_string("/proc/self/statm").unwrap_or_default();
            godot_print!("mem {id} {} video {}", m.split(' ').nth(1).and_then(|x| x.parse::<usize>().ok()).unwrap_or(0) / 256, godot::classes::Performance::singleton().get_monitor(godot::classes::performance::Monitor::RENDER_VIDEO_MEM_USED) as i64 / 1048576);
        }
    }
    vp.queue_free();
}
async fn first_look() {
    screens::first_army().await;
}
async fn look_sand() {
    gs::cfg_mut().quality = 1;
    {
        let mut s = gm();
        (s.stage, s.city, s.snow, s.bog, s.sand) = (4, 6, 6, 6, 3);
        s.clock = 0.42;
        s.mates = vec!["iskra".into(), "taras".into(), "kvitka".into()];
        s.mate = Some("iskra".into());
        s.lead = 260;
        s.level = 12;
    }
    gs::sync();
    go_land("sand").await;
    for (x, z, yaw, n) in [(0.0, 90.0, 0.3, "gate"), (-17.0, 52.0, 0.9, "town"), (-34.0, 64.5, -2.0, "wells"), (58.0, 9.0, 0.0, "bowls"), (0.0, -20.0, 0.0, "fort"), (0.0, -88.0, 0.0, "hearth"), (30.0, 40.0, 2.4, "dunes"), (-19.0, 66.0, 1.0, "iskra")] {
        at(x, z, yaw, &format!("s_{n}")).await;
        crate::keep::follow(0.1);
    }
    for l in ["sand"] {
        let def = &db().lands[l];
        for k in ["oasis", "salt", "glass"] {
            let z = def.zones.iter().find(|z| z.kind == k).unwrap();
            wm().follow(v3(z.x, 0.0, z.z), true);
            at(z.x, z.z, 0.6, &format!("s_{k}")).await;
        }
    }
    for i in ["w_forge", "b_forge", "g_forge", "h_glass", "a_wolf"] {
        gs::gain(i.into());
        gs::equip(i.into());
    }
    rt::spawn(screens::gear());
    rt::sleep(0.5).await;
    shut_key("b_def");
    rt::sleep(0.5).await;
    snap("s_sets").await;
    while screens::busy() {
        shut_top();
        rt::frames(3).await;
    }
    army(&[("lancers", 7), ("dancers", 6), ("firebirds", 4), ("dune_spiders", 5), ("oathguard", 3)]);
    battle::start("d_queen".into(), None, 1.0, false);
    rt::sleep(1.5).await;
    bm().view(17.0, -0.62);
    rt::sleep(0.6).await;
    snap("s_battle").await;
}
async fn look_keep() {
    gs::cfg_mut().quality = 1;
    {
        let mut s = gm();
        s.stage = 4;
        s.clock = 0.42;
        s.gold = 50000;
        s.mates = vec!["taras".into(), "hnat".into(), "mriana".into()];
        s.mate = Some("taras".into());
        s.won.extend(["fort", "farm", "bridge"].map(Id::new));
    }
    wm().keep_yard();
    wm().clear_site("fort".into());
    for id in db().c.keep.keys() {
        for _ in 0..3 {
            gs::build(*id);
        }
        wm().raise(*id);
    }
    for (x, z, yaw, n) in [(-22.0, -58.0, 0.0, "yard"), (-22.0, -92.0, 2.6, "back"), (-20.0, -80.0, -1.6, "side")] {
        at(x, z, yaw, &format!("k_{n}")).await;
        crate::keep::follow(0.1);
        rt::frames(2).await;
    }
    gm().keep.insert("tower".into(), 1);
    window(async { screens::outpost().await; }, "k_win").await;
    window(async { screens::mates().await; }, "k_mates").await;
    gs::gain("h_glass".into());
    gs::gain("r_glass".into());
    gs::equip("h_glass".into());
    gs::equip("r_glass".into());
    army(&[("swords", 5), ("archers", 5)]);
    gm().army[0].2 = 700;
    gm().army[0].3 = 1;
    window(screens::army(), "k_army").await;
    window(async { screens::choose().await; }, "k_choose").await;
    window(screens::finale(), "k_end").await;
}
/// До кожного місця, скрині, знахідки й ворога можна дійти пішки.
async fn reach() {
    let mut all = 0;
    for l in ["home", "city", "snow", "bog", "sand"] {
        {
            let mut s = gm();
            s.stage = 4;
            s.city = 3;
            s.snow = 2;
            s.bog = 2;
            s.sand = 2;
        }
        if g().land != l {
            go_land(l).await;
        }
        let x = w();
        let start = if l == "home" { [0.0, 86.0] } else { x.def.wild.as_ref().unwrap().gate_in };
        let walk = crate::wild::Walk::new(&x, start);
        let mut bad = 0;
        for u in x.uses.iter() {
            if !walk.hits(u.pos.x, u.pos.z, u.r.max(1.5)) {
                bad += 1;
                godot_print!("REACH {l}: «{}» {:.0},{:.0} y {:.1}", u.label, u.pos.x, u.pos.z, u.pos.y);
            }
        }
        for (id, s) in x.sites.iter() {
            if !walk.hits(s.pos.x, s.pos.z, 4.0) {
                bad += 1;
                godot_print!("REACH {l}: ворог {id} {:.0},{:.0} y {:.1}", s.pos.x, s.pos.z, s.pos.y);
            }
        }
        // рукотворне має стояти на своїй землі, а не в стіні
        let h = x.def.wild.as_ref().unwrap().heart.unwrap();
        for q in x.blockers.iter().filter(|q| q[2] > 0.65 && q[0] > h[0] && q[0] < h[2] && q[1] > h[1] && q[1] < h[3] && x.t.open(q[0], q[1]) > 0.8 && x.t.open(q[0], q[1]) < 4.0).step_by(3) {
            godot_print!("REACH {l}: у стіні {:.0},{:.0} радіус {:.1}, край {:.1}", q[0], q[1], q[2], x.t.open(q[0], q[1]));
        }
        godot_print!("reach {l}: {} місць, недосяжних {bad}, відкрито {} тис. м²", x.uses.len() + x.sites.len(), walk.area() / 1000);
        all += bad;
    }
    assert!(all == 0, "недосяжних місць {all}");
}
async fn boxes() {
    for l in ["home", "city", "crypt", "snow", "bog", "sand"] {
        if g().land != l {
            go_land(Id::new(l).s()).await;
        }
        let l: Vec<Use> = w().uses.iter().filter(|u| matches!(&u.act, Act::Box { key, .. } if key.starts_with('b'))).cloned().collect();
        for u in l {
            let near = w().blockers.iter().filter(|q| (0.05..q[2] + 1.0).contains(&dist2(q[0], q[1], u.pos.x, u.pos.z))).count();
            let pos = u.pos;
            story::interact(u).await;
            godot_print!("BOX at {:.0},{:.0} items {} gold {} crowded {near}", pos.x, pos.z, g().items.len(), g().gold);
        }
    }
}
/// Стрілець проходить увесь свій хід і того ж ходу стріляє; крізь скелю не можна.
async fn aim() {
    game::show_hud(false);
    army(&[("archers", 8)]);
    battle::start("r_home1".into(), None, 1.0, false);
    loop {
        rt::until(|| b().player_turn && !b().busy).await;
        if b().stacks[b().me()].id == "archers" {
            break;
        }
        bm().acted = true;
        rt::frames(3).await;
    }
    // пальцем: перший дотик лише показує, другий діє, кнопка внизу теж
    {
        let touch = |p: Vector2, on: bool| {
            let mut t = InputEventScreenTouch::new_gd();
            t.set_index(0);
            // дотик приходить у точках вікна, а не гри
            t.set_position(game::host().get_viewport().unwrap().get_final_transform() * p);
            t.set_pressed(on);
            Input::singleton().parse_input_event(&t);
        };
        rt::sleep(1.6).await;
        let (cell, at) = {
            let x = b();
            let c = (0..x.cells.len() as i32).filter(|i| x.reach[*i as usize] == 1).min_by(|p, q| x.screen(*p).distance_to(v2(640.0, 420.0)).total_cmp(&x.screen(*q).distance_to(v2(640.0, 420.0)))).unwrap();
            (c, x.screen(c))
        };
        let me = b().me();
        let was = b().stacks[me].cell;
        touch(at, true);
        touch(at, false);
        rt::frames(3).await;
        assert!(b().cursor == cell && b().stacks[me].cell == was && !b().busy, "перший дотик не мав діяти: {} {} {at}", b().cursor, cell);
        snap("tap").await;
        let at = b().screen(cell);
        touch(at, true);
        touch(at, false);
        rt::frames(3).await;
        rt::until(|| !b().busy).await;
        assert!(b().stacks[me].cell == cell, "другий дотик не спрацював");
        let p = b().hint_at("b_info");
        touch(p, true);
        touch(p, false);
        rt::frames(6).await;
        assert!(screens::busy(), "кнопка «Огляд» не відчула пальця");
        for on in [true, false] {
            let mut e = InputEventAction::new_gd();
            e.set_action("ui_cancel");
            e.set_pressed(on);
            Input::singleton().parse_input_event(&e);
            rt::frames(2).await;
        }
        rt::frames(6).await;
        godot_print!("AIM: дотик працює");
        // решту перевірки веде свіжий хід
        bm().refill();
    }
    let (me, ap, shots) = {
        let mut x = bm();
        let me = x.me();
        // найдальший крок, з якого видно хоч когось
        let foes: Vec<i32> = x.alive(1).iter().map(|q| x.stacks[*q].cell).collect();
        let to = (0..x.cells.len() as i32).filter(|i| x.reach[*i as usize] == x.stacks[me].ap).max_by_key(|i| foes.iter().filter(|f| x.shade(*i, **f) == 0).count()).expect("нікуди вийти на постріл");
        x.cursor = to;
        x.aim();
        assert!(x.intent() == Intent::Move);
        (me, x.stacks[me].ap, x.stacks[me].shots)
    };
    snap("aim0").await;
    battle::confirm();
    rt::until(|| !b().busy).await;
    {
        let mut x = bm();
        assert!(x.player_turn && x.me() == me && x.stacks[me].ap == 0, "хід скінчився після кроку");
        let all = x.alive(1);
        let hid: Vec<i32> = all.iter().map(|q| x.shade(x.stacks[me].cell, x.stacks[*q].cell)).collect();
        godot_print!("AIM: прикриття цілей {hid:?}");
        assert!(hid.iter().all(|h| [0, 5, 15, 25].contains(h)));
        let t = all[0];
        x.cursor = x.stacks[t].cell;
        x.aim();
        assert!(x.intent() == Intent::Shoot, "після руху не стріляє");
    }
    snap("aim1").await;
    battle::confirm();
    rt::until(|| b().stacks[me].shots < shots).await;
    godot_print!("AIM: пройшли {ap}, вистрілили");
    bm().over = true;
    battle::outcome().await;
    // кілька коротких боїв зі стрільцями: ніхто не застрягає за каменем
    for id in ["bridge", "r_home1", "r_home12", "farm", "bridge", "r_home3", "bridge", "r_home5", "r_home7"] {
        army(&[("archers", 8), ("militia", 8), ("swords", 6), ("healers", 6), ("reapers", 8)]);
        battle::start(id.into(), None, 20.0, true);
        let r = battle::outcome().await;
        godot_print!("AIM {id}: перемога {} раундів {}", r.win, r.rounds);
        assert!(r.rounds < 25);
    }
}
async fn press_go(t: &str) {
    press(t).await;
}
/// Натискає кнопку, текст якої починається так.
async fn press(t: &str) {
    for _ in 0..300 {
        rt::frames(1).await;
        let Some(top) = screens::top() else { continue };
        let mut l = vec![];
        all_buttons(&top, &mut l);
        if let Some(b) = l.iter_mut().find(|b| b.get_text().to_string().starts_with(t)) {
            b.emit_signal("pressed", &[]);
            rt::frames(3).await;
            return;
        }
    }
    panic!("немає кнопки {t}");
}
/// Вівтарі: сторожа, загадка, дар на вибір, карта; у кожній землі ще й один бій зі сторожею.
async fn altars(quick: bool) {
    battle::FEEBLE.set(true);
    gs::cfg_mut().tips = false;
    // вікно дару не закрити, лише обрати: тут воно зайве
    for q in &db().gr.gifts {
        gm().gifts.insert(Id::new(&q.level.to_string()), 0);
    }
    for l in ["city", "snow", "bog", "sand", "home"] {
        {
            let mut s = gm();
            (s.stage, s.city, s.snow, s.bog, s.sand) = (4, 6, 6, 6, 6);
        }
        go_land(l).await;
        rt::frames(5).await;
        let spots: Vec<(usize, Use)> = w().uses.iter().filter_map(|u| if let Act::Altar(i) = u.act { Some((i, u.clone())) } else { None }).collect();
        assert!(spots.len() == 2, "{l}: вівтарів {}", spots.len());
        for (i, u) in spots {
            let def = w().def;
            let d = &def.pois[i];
            let guard = d.key.split('|').next().unwrap();
            let a = d.yaw.to_radians();
            at(d.x + a.sin() * 11.0, d.z + a.cos() * 11.0, a, &format!("altar_{l}_{}", (guard == "?") as i32)).await;
            wm().tick(0.1, on(d.x, d.z));
            let key = crate::far::poi_key(w().land, i);
            assert!(g().seen.contains(&key));
            if quick {
                continue;
            }
            let was = g().extra.clone();
            if guard == "?" {
                let q: Vec<&str> = d.text.split('|').collect();
                let ok: usize = q[5].parse().unwrap();
                for (n, k) in [(0, (ok + 1) % 3), (1, ok)] {
                    let u = u.clone();
                    rt::spawn(async move { story::interact(u).await });
                    press(q[2 + k]).await;
                    if n == 0 {
                        shut_top();
                        rt::frames(6).await;
                        assert!(g().nights.contains_key(&key) && !gs::found(&key), "{l}: хибна відповідь");
                        story::interact(u2(i)).await;
                        gm().nights.shift_remove(&key);
                    }
                }
            } else {
                story::interact(u.clone()).await;
                assert!(!screens::busy(), "{l}: сторожа ще жива");
                army(&[("halberds", 8), ("crossbows", 9), ("stags", 6), ("swords", 10), ("healers", 6)]);
                battle::start(guard.into(), None, 20.0, true);
                let r = battle::outcome().await;
                battle::close();
                godot_print!("ALTAR {guard}: перемога {} раундів {}", r.win, r.rounds);
                gm().won.push(guard.into());
                wm().clear_site(guard.into());
                rt::spawn(async move { story::interact(u).await });
                rt::frames(5).await;
                shut_top();
            }
            let gift = d.key.split('|').nth(1).unwrap().split_once(':').unwrap().0;
            press(&db().i.stat_names[gift]).await;
            for _ in 0..40 {
                rt::frames(2).await;
                shut_top();
            }
            assert!(gs::found(&key) && g().extra != was, "{l}: дару немає");
            story::interact(u2(i)).await;
            godot_print!("ALTAR {l} {}: {gift} {:?}", d.name, g().extra.get(gift));
        }
        let def = w().def;
        at(def.pois[0].x, def.pois[0].z + 14.0, 0.0, "ham").await;
        wm().tick(0.1, on(def.pois[0].x, def.pois[0].z));
        window(async { screens::map().await; }, &format!("map_{l}")).await;
    }
}
fn u2(i: usize) -> Use {
    w().uses.iter().find(|u| matches!(u.act, Act::Altar(k) if k == i)).unwrap().clone()
}
/// Помічники очима: гніздо зблизька, три віки поруч із героїнею, бій і вікно.
async fn petlook() {
    use crate::pet as pt;
    let q = w().uses.iter().find(|u| matches!(u.act, Act::Nest)).expect("немає гнізда").pos;
    at(q.x + 1.6, q.z + 1.2, 0.0, "nest").await;
    let ids: Vec<Id> = db().c.pets.keys().copied().collect();
    for id in ids.iter().filter(|q| std::env::var("PET").is_ok_and(|p| q.s() == p) || std::env::var("PET").is_err()) {
        pt::take(*id);
        let mut l = vec![];
        for (k, n) in [1, 8, 14, 22, 30].into_iter().enumerate() {
            gm().pets.insert(*id, (1..n).map(pt::need).sum());
            let mut f = pt::figure(id);
            w().root.clone().add_child(&f);
            f.set_position(on(q.x + 3.2 + 1.5 * k as f32, q.z + 6.0) + v3(0.0, pt::def(id).lift, 0.0));
            f.set_rotation(v3(0.0, 0.5, 0.0));
            crate::art::play(&f, &db::unit(&pt::unit_id(id)).idle, 0.0, 1.0);
            l.push(f);
        }
        pt::hide(true);
        at(q.x + 5.6, q.z + 7.5, 0.0, &format!("ages_{id}")).await;
        l.into_iter().for_each(|f| kill(Some(f)));
    }
    // герой стоїть, кіт на спині
    pt::take("cat".into());
    pt::hide(false);
    for (n, l) in [("hug_a", 1), ("hug_b", 12), ("hug_c", 30)] {
        gm().pets.insert("cat".into(), (1..l).map(pt::need).sum());
        pt::drop_all();
        for (k, yaw) in [(0, 0.0f32), (1, 2.2)] {
            at(q.x + 4.0, q.z + 8.0, yaw, &format!("{n}_z")).await;
            for _ in 0..260 {
                pt::follow(0.05);
            }
            // за плечима: камера з боку спини або обличчя
            snap(&format!("{n}{k}")).await;
        }
    }
    gm().petways.insert(ids[1], "nose".into());
    window(async { screens::pets().await; }, "pet_win").await;
}
/// Помічник: гніздо, ріст, усі бойові вміння, вдача, знахідки; заодно удар навздогін.
async fn pet() {
    use crate::pet as pt;
    let q = w().uses.iter().find(|u| matches!(u.act, Act::Nest)).expect("немає гнізда").pos;
    at(q.x + 0.4, q.z + 3.2, 0.0, "nest").await;
    assert!(w().side_marks().iter().any(|m| m.distance_to(q) < 0.5));
    go(|a| matches!(a, Act::Nest)).await;
    assert!(g().pet.is_some() && !w().uses.iter().any(|u| matches!(u.act, Act::Nest)));
    let xp: i32 = (1..28).map(pt::need).sum();
    let ids: Vec<Id> = db().c.pets.keys().copied().collect();
    for id in &ids {
        pt::take(*id);
        for (n, k) in [("a", 0), ("b", xp)] {
            gm().pets.insert(*id, k);
            pt::drop_all();
            pt::follow(0.1);
            at(q.x + 6.0, q.z + 8.0, PI * 0.8, &format!("pet_{id}_{n}")).await;
        }
        assert!(pt::level(id) == 28 && pt::acts().len() == pt::def(id).acts.len(), "{id}: рівень {}", pt::level(id));
        army(&[("swords", 6), ("archers", 6), ("berserks", 4)]);
        for (k, a) in pt::def(id).acts.iter().enumerate() {
            battle::start("farm".into(), None, 1.0, false);
            for s in bm().stacks.iter_mut().filter(|s| s.side == 1) {
                (s.n, s.n0) = (90, 90);
            }
            my_turn().await;
            assert!(!gs::acts().contains(a) && pt::acts().contains(a));
            let turn = b().me();
            let foe = db().m.acts[a].kind == db::Kind::Enemy;
            let sum = |s: i32| b().alive(s).iter().map(|q| b().stacks[*q].total()).sum::<i32>();
            let was = (b().alive(0).len(), sum(0), sum(1));
            battle::pick_pet(*a);
            if b().mode == Mode::Pet(*a) {
                let q = b().alive(foe as i32)[0];
                let c = b().stacks[q].cell;
                bm().cursor = c;
                bm().aim();
                assert!(b().intent() == Intent::Abil, "{a}: дію не застосувати");
                if k < 2 {
                    snap(&format!("act_{a}_aim")).await;
                }
                battle::confirm();
            }
            rt::sleep(0.75).await;
            snap(&format!("act_{a}")).await;
            my_turn().await;
            godot_print!("PET {a}: сила {}, загонів {}→{}, свої {}→{}, вороги {}→{}, знову через {}", pt::power(a), was.0, b().alive(0).len(), was.1, sum(0), was.2, sum(1), battle::act_wait(&b(), a));
            assert!(b().me() == turn, "{a}: помічник забрав чужий хід");
            if foe && !["pc_eyes", "pj_ring", "pg_stone"].contains(&a.s()) || *a == "pg_hail" || *a == "pj_rain" || *a == "pc_whirl" {
                assert!(sum(1) < was.2);
            }
            {
                let mut x = bm();
                x.over = true;
                x.acted = true;
            }
            battle::outcome().await;
            battle::close();
        }
    }
    // вміння міцнішає рівно від обіцяної кількості вжитків
    let act = pt::def("cat").acts[0];
    gm().petups.clear();
    let (r, _, need) = pt::rank_of(&act);
    let was = pt::power(&act);
    for k in 1..=need {
        pt::fresh();
        assert!(pt::used(act, 2) == (k == need).then_some(r + 1));
    }
    assert!(pt::power(&act) > was);
    godot_print!("РІСТ: {} вжитків, сила {was} -> {}, {}", need, pt::power(&act), pt::next_here(&act));
    // вдача, приріст і знахідка
    pt::take("chick".into());
    let was = gs::stat("def");
    story::pet_way().await;
    assert!(g().petways.len() == 1, "вдачу не обрано");
    gm().petways.insert("chick".into(), "loyal".into());
    gs::sync();
    assert!(gs::stat("def") > was, "вірний друг нічого не додав");
    let was = (g().gold, g().herbs);
    gm().petdig = 0.0;
    for i in 0..200 {
        pm().place(on(q.x + 6.0 + (i % 20) as f32, q.z + 8.0) + v3(0.0, 0.15, 0.0));
        for _ in 0..12 {
            pt::follow(0.05);
        }
    }
    assert!((g().gold, g().herbs) != was, "помічник нічого не знайшов");
    godot_print!("PET: вдача й знахідки працюють");
    // усі четверо туляться до героя, що стоїть, і зіскакують, коли він рушає
    for id in &ids {
        pt::take(*id);
        pt::drop_all();
        let here = on(q.x + 6.0, q.z + 8.0) + v3(0.0, 0.15, 0.0);
        pm().place(here);
        for _ in 0..400 {
            pt::follow(0.05);
        }
        for i in 0..80 {
            pm().place(here + v3(0.15 * i as f32, 0.0, 0.0));
            pt::follow(0.05);
        }
        godot_print!("PET {id}: тулиться й зіскакує");
    }
    // удар навздогін; без помічника, бо важка хода грифеняти сковує ворогів
    gm().pet = None;
    army(&[("militia", 8), ("swords", 8)]);
    battle::start("farm".into(), None, 1.0, false);
    my_turn().await;
    while b().hero_turn() {
        battle::do_guard();
        rt::frames(2).await;
        my_turn().await;
    }
    let me = b().me();
    let foe = {
        let mut x = bm();
        let f = x.alive(1).into_iter().find(|q| x.stacks[*q].u.shots == 0).unwrap();
        let c = x.near(x.stacks[me].cell).find(|c| x.vacant(*c)).unwrap();
        let p = x.c(c).pos;
        x.stacks[f].cell = c;
        x.stacks[f].node.set_position(p);
        x.stacks[f].snap = false;
        x.refill();
        let l: Vec<i32> = (0..x.cells.len() as i32).filter(|i| x.reach[*i as usize] > 0).collect();
        let to = l.iter().find(|i| {
            x.cursor = **i;
            x.aim();
            !x.stabs(me, &x.route()).is_empty()
        });
        assert!(to.is_some(), "нікуди відступити");
        f
    };
    let hp = b().stacks[me].total();
    snap("stab").await;
    battle::confirm();
    rt::sleep(0.6).await;
    snap("stab2").await;
    rt::until(|| !b().busy).await;
    assert!(b().stacks[me].total() < hp && b().stacks[foe].snap, "удару навздогін не було");
    godot_print!("STAB: {} → {}", hp, b().stacks[me].total());
    {
                let mut x = bm();
                x.over = true;
                x.acted = true;
            }
    battle::outcome().await;
    battle::close();
    window(async { screens::pets().await; }, "pet_win").await;
}
/// У кожному бою має бути повноцінне поле, а кожен загін на своєму гексі.
/// `quick` — лише розстановка, без самого бою.
async fn grid(quick: bool) {
    {
        let mut s = gm();
        s.city = 3;
        s.snow = 2;
        s.bog = 2;
        s.sand = 2;
        s.stage = 4;
    }
    for l in ["home", "city", "crypt", "snow", "bog", "sand"] {
        let ids: Vec<Id> = db().lands[l].sites.iter().map(|s| s.id).collect();
        if g().land != l {
            go_land(Id::new(l).s()).await;
        }
        for id in ids {
            army(&[("reapers", 8), ("slingers", 5), ("militia", 4), ("foxes", 5), ("wolves", 3), ("archers", 3)]);
            let t0 = std::time::Instant::now();
            battle::start(id, None, 20.0, true);
            let ms = t0.elapsed().as_millis();
            {
                let x = b();
                let ok = x.cells.iter().filter(|c| c.ok).count();
                let mut c: Vec<i32> = x.stacks.iter().map(|s| s.cell).collect();
                c.sort();
                c.dedup();
                // скільки пар «свій — ворог» бачать одне одного на початку й чи не заступить дорогу один загін
                let (a, z) = (x.alive(0), x.alive(1));
                let see = a.iter().flat_map(|p| z.iter().map(move |q| (*p, *q))).filter(|q| x.shade(x.stacks[q.0].cell, x.stacks[q.1].cell) == 0).count() * 100 / (a.len() * z.len()).max(1);
                godot_print!("GRID {id} {ms}ms cells {ok} stacks {} apart {} видно {see}% пробок {}", x.stacks.len(), c.len() == x.stacks.len(), x.chokes());
                assert!(ok > 45 && c.len() == x.stacks.len());
            }
            if quick {
                rt::frames(2).await;
                bm().over = true;
            }
            let r = battle::outcome().await;
            if !quick {
                godot_print!("     win {} rounds {}", r.win, r.rounds);
            }
            battle::close();
        }
    }
}

// ---------- геймпад ----------
/// Натискання справжньої кнопки геймпада.
async fn btn(k: JoyButton) {
    for d in [true, false] {
        let mut e = InputEventJoypadButton::new_gd();
        e.set_button_index(k);
        e.set_pressed(d);
        act(e.upcast());
        rt::frames(4).await;
    }
}
async fn stick(x: f32, y: f32, sec: f64) {
    for (a, b, t) in [(x, y, sec), (0.0, 0.0, 0.05)] {
        for (ax, v) in [(JoyAxis::LEFT_X, a), (JoyAxis::LEFT_Y, b)] {
            let mut e = InputEventJoypadMotion::new_gd();
            e.set_axis(ax);
            e.set_axis_value(v);
            act(e.upcast());
        }
        rt::sleep(t).await;
    }
}
fn say(t: &str, ok: bool) {
    godot_print!("pad: {t} {ok}");
    assert!(ok, "геймпад: {t}");
}
async fn my_turn() {
    rt::until(|| !battle::on_field() || (b().player_turn && !b().busy)).await;
}
async fn pad() {
    game::lock(false);
    pm().active = true;
    let a = p().pos();
    for _ in 0..8 {
        stick(0.0, -1.0, 0.8).await;
        if a.distance_to(p().pos()) > 1.0 {
            break;
        }
    }
    let act = pm().active;
    let z = p().pos();
    godot_print!("pad: вікно {} гра {act} від {a} до {z}", screens::busy());
    say("walk", a.distance_to(p().pos()) > 1.0 && inp::pad());
    btn(JoyButton::Y).await;
    say("mounted", p().mounted);
    btn(JoyButton::Y).await;
    say("dismounted", !p().mounted);
    pm().place(on(-28.0, 28.0) + v3(0.0, 0.1, 0.0));
    rt::sleep(0.3).await;
    btn(JoyButton::A).await;
    say("dialog", screens::busy());
    for _ in 0..6 {
        if screens::busy() {
            btn(JoyButton::A).await;
        }
    }
    say("stage 1", g().stage == 1 && !screens::busy());
    btn(JoyButton::X).await;
    say("army", screens::busy());
    btn(JoyButton::B).await;
    say("army closed", !screens::busy());
    {
        let mut s = gm();
        s.points = 1;
        s.hpoints = 0;
        s.kpoints = 0;
        s.skills.clear();
    }
    btn(JoyButton::DPAD_UP).await;
    say("talents", screens::busy());
    btn(JoyButton::DPAD_DOWN).await;
    btn(JoyButton::A).await;
    say("asks first", g().skills.is_empty());
    btn(JoyButton::B).await;
    say("can refuse", g().skills.is_empty() && screens::busy());
    btn(JoyButton::A).await;
    btn(JoyButton::A).await;
    say("learned", g().skills.len() == 1 && g().points == 0);
    btn(JoyButton::RIGHT_SHOULDER).await;
    say("branch", screens::busy());
    btn(JoyButton::B).await;
    btn(JoyButton::BACK).await;
    say("map", screens::busy());
    btn(JoyButton::B).await;
    btn(JoyButton::START).await;
    say("pause", screens::busy());
    btn(JoyButton::B).await;
    say("pause closed", !screens::busy());
    gm().items.retain(|i| *i != "b_test");
    btn(JoyButton::DPAD_DOWN).await;
    say("gear", screens::busy());
    btn(JoyButton::LEFT_STICK).await;
    btn(JoyButton::RIGHT_STICK).await;
    btn(JoyButton::A).await;
    btn(JoyButton::B).await;
    say("search closed", screens::busy());
    btn(JoyButton::RIGHT_STICK).await;
    btn(JoyButton::B).await;
    btn(JoyButton::BACK).await;
    btn(JoyButton::A).await;
    say("slot keeps saddle", g().eq.contains_key("h_saddle"));
    btn(JoyButton::A).await;
    say("saddle off", !g().eq.contains_key("h_saddle"));
    let n = g().gold;
    gm().gold = 5000;
    btn(JoyButton::A).await;
    say("saddle on", g().eq.contains_key("h_saddle"));
    gm().gold = n;
    btn(JoyButton::B).await;
    say("gear closed", !screens::busy());
    let f = w().sites["farm"].pos;
    pm().place(f + v3(-6.0, 0.3, 0.0));
    rt::sleep(0.3).await;
    say("compare", screens::busy());
    btn(JoyButton::A).await;
    rt::sleep(1.5).await;
    say("battle", battle::on_field());
    my_turn().await;
    while !b().hero_turn() {
        battle::do_guard();
        rt::frames(2).await;
        my_turn().await;
    }
    btn(JoyButton::X).await;
    say("book", b().book_open());
    btn(JoyButton::A).await;
    say("spell mode", matches!(b().mode, Mode::Spell(_)) && b().intent() == Intent::Cast);
    let m = b().mana;
    btn(JoyButton::A).await;
    my_turn().await;
    say("cast", b().mana < m);
    btn(JoyButton::BACK).await;
    say("inspect", screens::busy());
    btn(JoyButton::B).await;
    say("inspect closed", !screens::busy());
    let me = b().me();
    btn(JoyButton::RIGHT_SHOULDER).await;
    my_turn().await;
    say("ability", b().stacks[me].cd > 0 || b().mode == Mode::Abil);
    if b().mode == Mode::Abil {
        btn(JoyButton::B).await;
    }
    let v = b().fast;
    battle::next_speed();
    say("speed", b().fast != v);
    battle::next_speed();
    battle::next_speed();
    let c = b().stacks[b().me()].cell;
    bm().cursor = c;
    stick(0.0, -1.0, 0.3).await;
    say("cursor", b().cursor != c);
    btn(JoyButton::A).await;
    my_turn().await;
    btn(JoyButton::LEFT_SHOULDER).await;
    say("guard", b().stacks.iter().any(|s| s.guard));
    {
        let mut x = bm();
        x.auto = true;
        x.fast = 20.0;
        // тут перевіряються кнопки, а не сила війська
        x.weaken();
    }
    my_turn().await;
    if battle::on_field() {
        battle::do_guard();
    }
    rt::until(|| screens::busy()).await;
    for _ in 0..40 {
        if !screens::busy() {
            break;
        }
        btn(JoyButton::A).await;
        btn(JoyButton::B).await;
    }
    say("after battle", !screens::busy() && p().active);
    game::lock(true);
}

// ---------- знімки ----------
async fn at(x: f32, z: f32, yaw: f32, n: &str) {
    draw(false);
    {
        let mut p = pm();
        p.yaw = yaw;
        p.place(on(x, z) + v3(0.0, 0.15, 0.0));
    }
    // у грі земля й трава довантажуються щокадру, тут — одразу
    let t = std::time::Instant::now();
    wm().follow(on(x, z), true);
    godot_print!("довкола {n} за {} мс", t.elapsed().as_millis());
    if g().mate.is_some() {
        crate::keep::follow(0.1);
        crate::keep::follow(0.1);
    }
    rt::sleep(0.3).await;
    snap(n).await;
}
async fn walk() {
    game::lock(false);
    pm().active = true;
    snap("w0").await;
    let hold = |a: &'static str, on: bool| if on { Input::singleton().action_press(a) } else { Input::singleton().action_release(a) };
    let a = p().pos();
    hold("fwd", true);
    rt::sleep(1.2).await;
    godot_print!("foot moved {}", a.distance_to(p().pos()));
    pm().toggle_mount();
    let a = p().pos();
    hold("sprint", true);
    rt::sleep(1.6).await;
    godot_print!("horse moved {}", a.distance_to(p().pos()));
    pm().yaw += 1.1;
    snap("w1").await;
    hold("sprint", false);
    hold("fwd", false);
    pm().toggle_mount();
    at(-27.0, 29.0, 0.5, "w2").await;
    at(18.0, -4.0, 0.0, "w4").await;
    hold("fwd", true);
    rt::sleep(5.0).await;
    hold("fwd", false);
    godot_print!("bridge {:?}", p().pos());
    snap("w3").await;
    game::lock(true);
    pm().active = false;
}
/// Усі землі: від входу досяжне все, що має бути досяжне, і героїня справді проходить головну дорогу пішки.
/// L=salt,deep лише ці землі; RUN=0 без прогулянки.
/// Що стоїть поруч: перешкоди й мости біля точки.
fn around(x: f32, z: f32, r: f32) -> String {
    let w = w();
    let b: Vec<String> = w.blockers.iter().map(|q| (dist2(q[0], q[1], x, z) - q[2], q)).filter(|q| q.0 < r).map(|(d, q)| format!("{:.0},{:.0} r{:.1} за {d:.1}", q[0], q[1], q[2])).take(6).collect();
    let d: Vec<String> = w.t.decks.iter().filter(|d| d.open.get()).filter_map(|d| d.over(x, z, 3.0).map(|y| { let q = d.local(x, z); format!("{} {:.2}/{:.1} вис. {y:.1}", d.kind, q.0, q.1) })).collect();
    format!("нахил {:.2}, перешкоди {b:?}, мости {d:?}", w.t.normal(x, z).y)
}
async fn roads() {
    greeted();
    {
        // вступні репліки чекали б на натиск
        let mut s = gm();
        (s.city, s.snow, s.bog, s.sand) = (1, 1, 1, 1);
    }
    let only = std::env::var("L").unwrap_or_default();
    let mut bad = 0;
    for l in crate::wild::ORDER.into_iter().filter(|l| only.is_empty() || only.split(',').any(|q| q == *l)) {
        let t0 = std::time::Instant::now();
        go_land(l).await;
        let built = t0.elapsed().as_secs_f32();
        let def = w().def;
        let q = def.wild.as_ref().unwrap();
        let walk = crate::wild::Walk::new(&w(), q.gate_in);
        let mut miss = 0;
        // чи не вилізти за стіни
        let h = w().t.h;
        let out: Vec<(i32, i32)> = (-h..=h).flat_map(|j| (-h..=h).map(move |i| (i, j))).filter(|(i, j)| walk.seen[0][((j + h) * (h * 2 + 1) + i + h) as usize] && w().t.open(*i as f32, *j as f32) > 6.0).collect();
        if out.len() > 60 {
            // де саме стіна пускає
            let mut holes: Vec<String> = vec![];
            for q in out.iter().step_by(out.len() / 9) {
                let way = walk.way(q.0 as f32, q.1 as f32, 1.0);
                if let Some(e) = way.iter().rev().take_while(|p| w().t.open(p[0], p[1]) > 1.0).last() {
                    let t = format!("{:.0},{:.0} ({:.1})", e[0], e[1], w().t.height(e[0], e[1]));
                    if !holes.contains(&t) {
                        holes.push(t);
                    }
                }
            }
            godot_print!("ROAD {l}: за стіни вилазить {} м², крізь {holes:?}", out.len());
            bad += 1;
        }
        for (n, x, z, r) in crate::wild::wanted(def) {
            if !walk.hits(x, z, r) {
                miss += 1;
                if miss > 5 {
                    continue;
                }
                godot_print!("ROAD {l}: не дійти: {n} {x:.0},{z:.0} висота {:.1}, край {:.1}; {}", w().t.height(x, z), w().t.open(x, z), around(x, z, 6.0));
            }
        }
        // міст, до якого дійшли лише з одного боку, і є місцем розриву
        for (k, d) in w().t.decks.iter().enumerate().filter(|q| q.1.open.get()) {
            let e = [d.a, d.b].map(|p| walk.hits(p.x, p.z, 2.0));
            // зійти з мосту: на землю за обома кінцями теж має бути дорога
            let f = v2(d.b.x - d.a.x, d.b.z - d.a.z).normalized() * 3.0;
            let e = [e[0] && walk.hits(d.a.x - f.x, d.a.z - f.y, 1.6), e[1] && walk.hits(d.b.x + f.x, d.b.z + f.y, 1.6)];
            // причал кінчається над водою, і це не розрив
            let sea = |p: Vector3, k: f32| w().t.height(p.x + f.x * k, p.z + f.y * k) < crate::terrain::WATER;
            if !sea(d.a, -1.0) && !sea(d.b, 1.0) && (e[0] != e[1] || (!e[0] && miss == 0)) {
                let f = v2(d.b.x - d.a.x, d.b.z - d.a.z).normalized();
                let h = |p: Vector3, s: f32| [1.0, 0.0, -1.0, -2.0].map(|k| w().t.height(p.x + f.x * k * s, p.z + f.y * k * s));
                godot_print!("ROAD {l}: розрив на мосту {} {:?} → {:?} дійшли {e:?}; земля біля кінців {:.1?} {:.1?}", d.kind, d.a, d.b, h(d.a, 1.0), h(d.b, -1.0));
                let l: Vec<String> = (0..=16).map(|i| i as f32 / 16.0).map(|t| (d.a.lerp(d.b, t), t)).map(|(p, t)| format!("{:.1}/{:.1}{}", d.at(t), w().t.height(p.x, p.z), if walk.on_deck(k, p.x, p.z) { "+" } else { "-" })).collect();
                godot_print!("ROAD: міст/земля вздовж: {line}", line = l.join(" "));
            }
        }
        // місце бою має бути рівне й вільне: інакше поле вийде дірявим
        for s in &def.sites {
            let c = on(s.x, s.z);
            let rough = (0..12).map(|k| k as f32 * TAU / 12.0).filter(|a| (on(s.x + a.cos() * 9.0, s.z + a.sin() * 9.0).y - c.y).abs() > 1.6).count();
            let near = w().blockers.iter().filter(|q| dist2(q[0], q[1], s.x, s.z) < q[2] + 8.0).count();
            if rough > 2 || near > 6 {
                godot_print!("ROAD {l}: тісно в бою {} {:.0},{:.0}: нерівно {rough}, перешкод {near}", s.id, s.x, s.z);
            }
        }
        godot_print!("ROAD {l}: місць {}, недосяжних {miss}, відкрито {} тис. м², вузлів {}, збудовано за {built:.1} с", crate::wild::wanted(def).len(), walk.area() / 1000, w().root.get_child_count());
        bad += miss;
        if std::env::var("RUN").is_ok_and(|r| r == "0") {
            continue;
        }
        let way = walk.way(q.gate_out[0], q.gate_out[1], 3.0);
        if way.is_empty() {
            continue;
        }
        bad += stroll(l, &way).await;
    }
    assert!(bad == 0, "землі: {bad} негараздів");
}
/// Веде героїню тілом і фізикою вздовж шляху. Повертає, скільки разів вона застрягла чи випала.
async fn stroll(l: &str, way: &[[f32; 2]]) -> i32 {
    const K: i32 = 8;
    let mut e = Engine::singleton();
    let was = e.get_physics_ticks_per_second();
    e.set_time_scale(K as f64);
    e.set_physics_ticks_per_second(was * K);
    e.set_max_physics_steps_per_frame(8 * K);
    let hold = |on: bool| {
        for a in ["fwd", "sprint"] {
            if on { Input::singleton().action_press(a) } else { Input::singleton().action_release(a) }
        }
    };
    let start = on(way[0][0], way[0][1]);
    wm().follow(start, true);
    pm().place(start + v3(0.0, 0.3, 0.0));
    pm().active = true;
    hold(true);
    let (mut i, mut idle, mut bad, mut n) = (0usize, 0, 0, 0);
    while i + 2 < way.len() {
        let pos = p().pos();
        let was = i;
        // найдальша точка шляху, до якої вже дійшли
        for k in i..(i + 14).min(way.len()) {
            if dist2(way[k][0], way[k][1], pos.x, pos.z) < 1.9 {
                i = k;
            }
        }
        let t = way[(i + if w().t.deck(pos).is_some() { 3 } else { 2 }).min(way.len() - 1)];
        pm().yaw = (-(t[0] - pos.x)).atan2(-(t[1] - pos.z));
        idle = if i > was { 0 } else { idle + 1 };
        // уперлася в кут: як людина, бере то лівіше, то правіше
        if idle > 20 {
            pm().yaw += ((idle - 20) as f32 * 0.12).sin() * 1.3;
        }
        n += 1;
        if n % 6 == 0 {
            wm().follow(pos, false);
        }
        let floor = crate::terrain::footing(pos + v3(0.0, 0.6, 0.0));
        let fell = pos.y < floor - 1.5 || pos.y < crate::terrain::WATER - 1.2;
        if fell || idle > 150 {
            bad += 1;
            godot_print!("ROAD {l}: {} біля {:.1},{:.1} висота {:.1}, земля {:.1}; ціль {:.1},{:.1}; {}", if fell { "випала" } else { "застрягла" }, pos.x, pos.z, pos.y, floor, t[0], t[1], around(pos.x, pos.z, 1.5));
            i = (i + 12).min(way.len() - 1);
            idle = 0;
            let q = way[i];
            // наступна точка може бути на мосту
            let y = w().t.decks.iter().filter(|d| d.open.get()).filter_map(|d| d.over(q[0], q[1], 0.2)).fold(on(q[0], q[1]).y, f32::max);
            wm().follow(v3(q[0], y, q[1]), true);
            pm().place(v3(q[0], y + 0.3, q[1]));
            if bad > 12 {
                break;
            }
        }
        rt::next_frame().await;
    }
    hold(false);
    pm().active = false;
    e.set_time_scale(1.0);
    e.set_physics_ticks_per_second(was);
    e.set_max_physics_steps_per_frame(8);
    godot_print!("ROAD {l}: пройдено {i} м із {}, негараздів {bad}", way.len());
    bad
}
async fn uis() {
    window(async { let _ = screens::talk("Маркіян", "Попільники стоять на Старому хуторі, тримають міст через Вільшу й саму заставу. Якщо їх не спинити, до снігу від Вільшанки лишиться сажа.", &["Я присягала боронити ці землі.", "Спершу скажи, чим заплатите.", "Далі"]).await; }, "u0").await;
    window(screens::recruit("Вербувальник Богдан Кремінь", &db().u.recruits), "u1").await;
    screens::hire("swords".into(), 3);
    window(async { let _ = screens::compare("fort".into()).await; }, "u3").await;
    gm().points = 2;
    window(screens::skills(), "u4").await;
    window(screens::settings(), "u5").await;
    window(screens::shop("Оляна", "olana"), "u6").await;
    window(screens::help(), "u7").await;
    window(screens::map(), "u8").await;
    window(async { let _ = screens::pause(true).await; }, "u9").await;
}
async fn gear() {
    for i in ["q_crown", "q_mant", "b_mail", "b_guard", "w_axe", "w_spear", "w_staff", "g_seven", "f_iron", "h_seven", "r_blood", "r_frost", "r_hunter", "x_loaf", "w_storm", "w_seven", "h_hood", "g_brac", "x_root", "x_feather", "t_iron", "r_moon", "p_cloth", "p_shoes"] {
        gs::gain(i.into());
        gs::equip(i.into());
    }
    rt::sleep(1.0).await;
    rt::spawn(screens::gear());
    rt::sleep(0.6).await;
    snap("g0").await;
    // слот обирає, а не знімає; у торбі лишається тільки те, що пасує
    let size = || screens::top().unwrap().get_child(0).unwrap().get_child(0).unwrap().cast::<Control>().get_size();
    let was = size();
    godot_print!("GEAR вікно {was}");
    assert!(was.x <= 1280.0 && was.y <= 800.0);
    let all = || {
        let mut l = vec![];
        all_buttons(&screens::top().unwrap(), &mut l);
        l
    };
    for k in ["weapon", "body", "ring2", "relic2", "h_cloth"] {
        let worn = g().eq.clone();
        let name = &db().i.equip.iter().find(|q| q.key == k).unwrap().name;
        let mut b = all().into_iter().find(|b| b.get_tooltip_text().to_string() == *name).unwrap();
        b.emit_signal("pressed", &[]);
        rt::frames(4).await;
        assert!(g().eq == worn, "{k}: слот зняв річ");
        rt::sleep(0.6).await;
        assert!(size() == was, "{k}: вікно {}", size());
        snap(&format!("g_{k}")).await;
    }
    // перстень іде саме в обраний слот
    press("Показати все").await;
    let mut b = all().into_iter().find(|b| b.get_tooltip_text().to_string() == "Перстень II").unwrap();
    b.emit_signal("pressed", &[]);
    rt::frames(4).await;
    let (one, two) = (g().eq.get("ring").copied(), g().eq.get("ring2").copied());
    press("Вдягнути").await;
    assert!(g().eq.get("ring").copied() == one && g().eq.get("ring2").copied() != two && g().eq.contains_key("ring2"), "перстень не в той слот");
    press("Зняти").await;
    assert!(!g().eq.contains_key("ring2"));
    godot_print!("GEAR: слоти гаразд");
    let mut e = InputEventAction::new_gd();
    e.set_action("army");
    e.set_pressed(true);
    screens::input(&e.upcast());
    rt::sleep(0.5).await;
    snap("g1").await;
    shut_top();
    rt::frames(3).await;
    {
        let mut s = gm();
        s.gold = 9000;
        s.lead = 160;
    }
    for id in ["reapers", "slingers", "militia", "foxes", "swords", "archers", "wolves", "healers", "bulls", "yetis", "huskies"] {
        gm().stock.insert(id.into(), 20);
        gs::hire(id.into(), gs::can_hire(id).min(5));
    }
    window(screens::army(), "g2").await;
}
/// Нові загони в ряд: перевірка розмірів, зброї та рухів.
async fn lineup() {
    let l: Vec<&str> = db().u.units.keys().map(|k| k.s()).skip_while(|k| *k != "brigands").collect();
    gm().clock = 0.5;
    wm().daylight();
    for (part, ids) in l.chunks(8).enumerate() {
        let mut host = node3();
        w().root.clone().add_child(&host);
        for (i, id) in ids.iter().enumerate() {
            let u = db::unit(id);
            for (row, anim) in [&u.idle, &u.hit].into_iter().enumerate() {
                let f = crate::art::figure(id, row);
                host.add_child(&f);
                f.clone().set_position(on(-71.0 + i as f32 * 2.1, 58.0 - row as f32 * 3.2) + v3(0.0, 0.0, 0.0));
                crate::art::play(&f, anim, 0.0, if row == 0 { 1.0 } else { 0.35 });
            }
        }
        {
            let mut p = pm();
            p.yaw = 0.0;
            p.place(on(-63.5, 63.5) + v3(0.0, 0.1, 0.0));
            p.body.clone().set_visible(false);
        }
        rt::sleep(0.5).await;
        snap(&format!("f{part}")).await;
        kill(Some(host));
    }
    for h in ["yaryna", "ustyna", "zlata", "rohneda"] {
        gs::start_as(h, "warrior");
        rt::spawn(async {
            let _ = screens::choose().await;
        });
        rt::sleep(0.5).await;
        for _ in 0..["yaryna", "ustyna", "zlata", "rohneda"].iter().position(|x| *x == h).unwrap() {
            btn(JoyButton::DPAD_DOWN).await;
        }
        rt::sleep(0.4).await;
        snap(&format!("h_{h}")).await;
        shut_top();
        rt::frames(4).await;
    }
}
/// Бій до першого ходу людини, кілька знімків, потім швидкий кінець.
async fn shots(id: &'static str, l: &[(&str, i32)], n: &str) {
    army(l);
    gm().lead = 900;
    rt::spawn(async move {
        let r = fight(id.into()).await;
        godot_print!("fight {r:?}");
    });
    rt::sleep(1.8).await;
    inp::set_pad(true);
    my_turn().await;
    while !b().hero_turn() {
        battle::do_guard();
        rt::frames(2).await;
        my_turn().await;
    }
    {
        let mut x = bm();
        let t = x.alive(1)[0];
        x.cursor = x.stacks[t].cell;
        x.aim();
    }
    snap(&format!("{n}0")).await;
    if n == "fld" {
        // зблизька: ліва половина ряду
        let p = b().stacks.iter().find(|q| q.id == "treants").or(b().stacks.iter().find(|q| q.side == 1 && q.u.boss)).map(|q| q.pos()).unwrap();
        let mut c = Camera3D::new_alloc();
        b().root.clone().add_child(&c);
        c.set_fov(45.0);
        c.look_at_from_position(p + v3(3.0, 6.0, 10.0), p + v3(1.5, 1.2, 0.0));
        c.make_current();
        snap("near").await;
        c.queue_free();
    }
    if n == "b" {
        bm().open_book();
        snap("b1").await;
        bm().close_book();
        {
            let mut x = bm();
            x.mode = Mode::Spell("fire".into());
            x.snap_target();
            x.aim();
        }
        snap("b2").await;
        battle::confirm();
        rt::sleep(0.75).await;
        snap("b3").await;
        my_turn().await;
        {
            let mut x = bm();
            x.auto = true;
            x.view(16.0, -0.6);
        }
        battle::do_guard();
        rt::sleep(5.0).await;
        snap("b4").await;
        rt::sleep(4.0).await;
        snap("b5").await;
    }
    {
        let mut x = bm();
        x.auto = true;
        x.fast = 20.0;
    }
    if b().player_turn {
        battle::do_guard();
    }
    rt::until(|| !battle::on_field()).await;
    rt::frames(3).await;
}
async fn look() {
    let l = [("reapers", 8), ("slingers", 6), ("foxes", 5), ("archers", 3), ("healers", 5)];
    at(-9.0, 52.0, 0.35, "l0").await;
    at(28.0, 74.0, -0.2, "l1").await;
    at(-22.0, -58.0, 0.0, "l2").await;
    shots("farm", &l, "l_farm").await;
    shots("fort", &l, "l_fort").await;
}
async fn city() {
    {
        let mut s = gm();
        s.stage = 4;
        s.city = 3;
        s.stones = vec![0, 100, 101];
    }
    go_land("city").await;
    for (x, z, y, n) in [(1.0, 70.0, 0.0, "c0"), (0.0, 30.0, 0.0, "c1"), (0.0, 4.0, 0.0, "c2"), (22.0, -24.0, -0.6, "c3"), (0.0, -44.0, 0.0, "c4")] {
        at(x, z, y, n).await;
    }
    window(screens::map(), "c5").await;
    shots("c_stairs", &[("reapers", 9), ("archers", 7), ("swords", 6), ("wolves", 6), ("healers", 5)], "c_st").await;
    go_land("crypt").await;
    for (z, n) in [(33.0, "c7"), (20.0, "c8"), (-2.5, "c9"), (-50.0, "c10")] {
        at(0.0, z, 0.0, n).await;
    }
    shots("c_crypt", &[("reapers", 9), ("archers", 7)], "c_cr").await;
}
async fn snow() {
    {
        let mut s = gm();
        s.stage = 4;
        s.city = 6;
        s.snow = 4;
        s.stones = vec![300, 301];
        s.clock = 0.42;
        s.lens = vec![2, 0, 6, 4];
    }
    go_land("snow").await;
    for (x, z, y, n) in [(0.0, 88.0, 0.0, "s0"), (-14.0, 66.0, 0.9, "s1"), (0.0, 47.0, 0.0, "s2"), (-39.0, -4.0, 1.5, "s3"), (50.0, 13.0, -0.4, "s4"), (0.0, -8.0, 0.0, "s5"), (0.0, -50.0, 0.0, "s6")] {
        at(x, z, y, n).await;
    }
    shots("s_lake", &[("yetis", 1), ("bulls", 2), ("huskies", 7), ("swords", 5), ("archers", 7), ("lampers", 6)], "s_lk").await;
}
/// Далекі терени: по кілька краєвидів кожної землі та карта.
async fn far() {
    gs::cfg_mut().quality = 0;
    {
        let mut s = gm();
        s.stage = 4;
        s.city = 6;
        s.snow = 6;
        s.bog = 6;
        s.sand = 6;
        s.clock = 0.42;
    }
    let ask = game::auto().unwrap_or("");
    for l in ["home", "city", "snow", "bog", "sand"].into_iter().filter(|l| ask.contains(&format!("f_{l}"))) {
        if g().land != l {
            go_land(Id::new(l).s()).await;
        }
        let def = w().def;
        let mut n = 0;
        let mut kinds: Vec<&str> = vec![];
        let has_spring = ask.contains("only");
        for (i, z) in def.zones.iter().enumerate().skip(1) {
            if kinds.contains(&z.kind.s()) || (has_spring && z.kind != "spring") {
                continue;
            }
            kinds.push(z.kind.s());
            wm().follow(v3(z.x, 0.0, z.z), true);
            wm().quality();
            at(z.x, z.z, i as f32 * 0.9, &format!("x_{l}{n}_{}", z.kind)).await;
            n += 1;
        }
        if has_spring {
            return;
        }
        for k in ["hamlet", "shrine", "mark", "well"] {
            for p in def.pois.iter().filter(|p| p.kind == k).skip(2).take(if k == "mark" { 3 } else { 1 }) {
                wm().follow(v3(p.x, 0.0, p.z), true);
                at(p.x + 5.0, p.z + 13.0, 0.3, &format!("y_{l}_{k}{}", if k == "mark" { p.key.as_str() } else { "" })).await;
            }
        }
        for p in &def.pois {
            gm().seen.push(crate::far::poi_key(w().land, def.pois.iter().position(|q| std::ptr::eq(p, q)).unwrap()));
        }
        window(screens::map(), &format!("z_{l}")).await;
        use godot::classes::{RenderingServer, rendering_server::RenderingInfo as I};
        let r = RenderingServer::singleton();
        godot_print!("video {l}: {} MB, текстури {} MB, буфери {} MB", r.get_rendering_info(I::VIDEO_MEM_USED) >> 20, r.get_rendering_info(I::TEXTURE_MEM_USED) >> 20, r.get_rendering_info(I::BUFFER_MEM_USED) >> 20);
    }
}
/// Несюжетні вороги повертаються, сюжетні — ні; досвід росте лише у своїх.
async fn back() {
    let id = "r_home1";
    win(id).await;
    let n = g().won.len();
    assert!(!w().sites[id].live, "ворогів мало б не бути");
    wm().revive(v3(0.0, 0.0, 0.0));
    assert!(!w().sites[id].live, "вороги повернулися зарано");
    gm().day += 2;
    wm().revive(v3(0.0, 0.0, 0.0));
    assert!(w().sites[id].live, "вороги не повернулися");
    let at = w().sites[id].pos;
    pm().place(at + v3(0.0, 0.3, 5.0));
    story::enter(id.into()).await;
    assert!(!w().sites[id].live && g().won.len() == n);
    godot_print!("respawn ok, army {:?}", g().army);
    let total = w().def.pois.len();
    for i in 0..total {
        let u = w().uses.iter().find(|u| matches!(u.act, Act::Hamlet(k) | Act::Shrine(k) | Act::Well(k) if k == i)).cloned();
        if let Some(u) = u {
            story::interact(u).await;
        }
    }
    godot_print!("places ok: extra {:?} shops {} herbs {}", g().extra, g().shops.len(), g().herbs);
}
async fn bog() {
    {
        let mut s = gm();
        s.stage = 4;
        s.snow = 6;
        s.city = 6;
        s.bog = 3;
        s.sand = 3;
        s.clock = 0.42;
        s.stones = vec![400, 401];
    }
    go_land("bog").await;
    for (x, z, y, n) in [(0.0, 90.0, 0.0, "o0"), (-14.0, 62.0, 1.2, "o1"), (0.0, 46.0, 0.0, "o2"), (55.0, 6.0, 0.0, "o3"), (0.0, -46.0, 0.0, "o4"), (-40.0, -4.0, 1.5, "o5")] {
        at(x, z, y, n).await;
    }
    window(screens::map(), "o6").await;
    gm().bog = 4;
    shots("b_heart", &[("treants", 1), ("molfars", 5), ("frogs", 6), ("shrooms", 3), ("dawnguard", 3), ("wasps", 7), ("eagles", 5)], "o_ht").await;
}
async fn night() {
    for (i, c) in [0.27, 0.5, 0.72, 0.9].into_iter().enumerate() {
        gm().clock = c;
        wm().daylight();
        wm().tick(0.0, on(0.0, 60.0));
        let l = w().dark();
        pm().lamp(l);
        at([-8.0, -8.0, 24.0, 50.0][i], [48.0, 48.0, 74.0, 30.0][i], [0.9, 0.9, -0.6, 0.0][i], &format!("n{i}")).await;
    }
}

/// Вікно найму: порівняння, купівля по одному, п'ятеро, усі, загін у резерв.
async fn hire_look() {
    army(&[("militia", 4), ("slingers", 6)]);
    {
        let mut s = gm();
        s.gold = 900;
        s.level = 4;
    }
    gs::sync();
    rt::spawn(screens::recruit("Вербувальник Богдан Кремінь", &db().u.recruits));
    rt::sleep(1.2).await;
    let panel = || screens::top().unwrap().get_child(0).unwrap().get_child(0).unwrap().cast::<Control>().get_size();
    let size = panel();
    snap("hire_a").await;
    godot_print!("HIRE вікно {size}");
    assert!(size.x <= 1280.0 && size.y <= 800.0);
    let pick = |id: &str| {
        let mut l = vec![];
        all_buttons(&screens::top().unwrap(), &mut l);
        let n = gs::g().army.len() + (gs::SLOTS - gs::g().army.len());
        let mut m = crate::far::mine(&db().u.recruits);
        m.sort_by_key(|i| (db::unit(i).tier, db::unit(i).cost));
        let k = m.iter().position(|q| *q == *id).unwrap();
        l[n + k].grab_focus();
    };
    let count = |id: &str| g().army.iter().filter(|a| a.0 == *id).map(|a| a.1).sum::<i32>();
    let mine = crate::far::mine(&db().u.recruits);
    for id in &mine {
        pick(id);
        rt::frames(2).await;
        assert!(panel() == size, "{id}: вікно {} замість {size}", panel());
    }
    let id = mine.iter().find(|q| gs::can_hire(q) >= 2 && count(q) == 0).copied().unwrap();
    pick(&id);
    rt::sleep(0.8).await;
    snap("hire_b").await;
    press("Найняти 1").await;
    assert!(count(&id) == 1);
    press("Найняти 5").await;
    assert!(count(&id) > 1);
    press("Повний загін").await;
    rt::frames(3).await;
    snap("hire_c").await;
    let was = (g().army.len(), g().reserve.len());
    let mut l = vec![];
    all_buttons(&screens::top().unwrap(), &mut l);
    l[0].emit_signal("pressed", &[]);
    rt::frames(3).await;
    assert!(g().army.len() == was.0 - 1 && g().reserve.len() >= was.1, "загін не пішов у резерв");
    press("Готово").await;
    godot_print!("HIRE: гаразд, {:?} золото {}", g().army, g().gold);
}
/// Кожна знахідка лежить на сухому й вільному місці; інакше друкує, куди її посунути.
async fn tidy() {
    let mut bad = 0;
    for l in ["city", "snow", "bog", "sand", "home"] {
        {
            let mut s = gm();
            (s.stage, s.city, s.snow, s.bog, s.sand) = (4, 6, 6, 6, 6);
        }
        go_land(l).await;
        rt::frames(5).await;
        let w = w();
        for (i, f) in w.def.finds.iter().enumerate() {
            let free = |x: f32, z: f32, r: f32| on(x, z).y > 0.35 && w.blockers.iter().all(|q| dist2(q[0], q[1], x, z) > q[2] + r);
            if free(f.x, f.z, 0.45) {
                continue;
            }
            bad += 1;
            let to = (0..900).map(|q| (q as f32 * 2.4, 0.5 * (q as f32).sqrt())).map(|(a, r)| (f.x + r * a.cos(), f.z + r * a.sin())).find(|q| free(q.0, q.1, 1.3));
            godot_print!("TIDY {l} {i} {} {:.1} {:.1} -> {to:?}", f.kind, f.x, f.z);
        }
    }
    godot_print!("TIDY: тісно {bad}");
}
/// Торби й прапорці: нагорода за землею, повернення з часом, помічник підбирає сам.
async fn loot() {
    use crate::pet as pt;
    let mut was = (0, 0);
    for l in ["city", "snow", "bog", "sand", "home"] {
        {
            let mut s = gm();
            (s.stage, s.city, s.snow, s.bog, s.sand) = (4, 6, 6, 6, 6);
            s.pet = None;
        }
        go_land(l).await;
        rt::frames(5).await;
        let of = |k: &str| w().uses.iter().filter_map(|u| if let Act::Find(i, q) = u.act { (q == *k).then_some((i, u.pos)) } else { None }).collect::<Vec<_>>();
        let (s, f) = (of("sack"), of("flag"));
        assert!(s.len() >= 40 && f.len() >= 40, "{l}: торб {} прапорців {}", s.len(), f.len());
        let (g0, l0) = (g().gold, g().lead);
        story::grab(s[3].0, None);
        story::grab(f[3].0, None);
        let got = (g().gold - g0, g().lead - l0);
        godot_print!("LOOT {l}: торб {}, прапорців {}, золото {}, лідерство {}", s.len(), f.len(), got.0, got.1);
        if l == "home" {
            assert!(got.0 < was.0 && got.1 < was.1);
        } else {
            assert!(got.0 > was.0 && got.1 >= was.1, "{l}: нагорода не росте");
        }
        was = got;
        assert!(of("sack").len() == s.len() - 1 && of("flag").len() == f.len() - 1);
        gm().day += 4;
        wm().revive(s[3].1 + v3(0.0, 0.0, 60.0));
        wm().revive(f[3].1 + v3(0.0, 0.0, 60.0));
        assert!(of("sack").len() == s.len() && of("flag").len() == f.len() - 1, "{l}: не поновилося");
        // помічник підбирає сам
        pt::take(["cat", "pup", "jay", "chick"][l.len() % 4].into());
        let t = s[5].1;
        pm().place(t + v3(5.0, 0.2, 0.0));
        pt::drop_all();
        if l == "home" {
            pt::take("cat".into());
            pt::follow(0.02);
            for _ in 0..12 {
                pt::follow(0.05);
            }
            at(t.x + 4.0, t.z + 4.0, 0.8, "loot").await;
        }
        for _ in 0..400 {
            pt::follow(0.05);
        }
        assert!(!of("sack").iter().any(|q| q.0 == s[5].0), "{l}: помічник не підняв торбу");
    }
    godot_print!("LOOT: гаразд");
}
/// Студія для роботи над моделями: кадри описано у /tmp/studio.json, тож міняти їх можна без збірки.
async fn studio() {
    #[derive(serde::Deserialize, Default)]
    #[serde(default)]
    struct Thing {
        look: Option<db::Look>,
        hero: Option<String>,
        /// Помічник або «horse» на рівні `lv` у вбранні `eq`.
        pet: Option<String>,
        lv: i32,
        /// Кіт на спині героя, що стоїть у нулі.
        hug: bool,
        eq: Vec<String>,
        scene: Option<String>,
        unit: Option<String>,
        pos: [f32; 3],
        yaw: f32,
        scale: Option<f32>,
        anim: Option<String>,
        t: f64,
    }
    #[derive(serde::Deserialize)]
    struct Shot {
        out: String,
        w: i32,
        h: i32,
        cam: [f32; 3],
        at: [f32; 3],
        fov: f32,
        #[serde(default)]
        bg: Option<[f32; 3]>,
        #[serde(default)]
        dim: Option<f32>,
        things: Vec<Thing>,
    }
    crate::life::craft_moves();
    let l: Vec<Shot> = serde_json::from_str(&std::fs::read_to_string(out("studio.json")).unwrap()).unwrap();
    for q in l {
        let mut vp = SubViewport::new_alloc();
        vp.set_size(Vector2i::new(q.w, q.h));
        vp.set_use_own_world_3d(true);
        vp.set_msaa_3d(viewport::Msaa::MSAA_4X);
        vp.set_update_mode(sub_viewport::UpdateMode::ALWAYS);
        game::host().add_child(&vp);
        let mut e = crate::faces::studio(&mut vp, Color::BLACK, true);
        let b = q.bg.unwrap_or([0.32, 0.34, 0.37]);
        e.set_bg_color(rgb(b[0], b[1], b[2]));
        if let Some(k) = q.dim {
            e.set_tonemap_exposure(k);
        }
        let mut c = Camera3D::new_alloc();
        c.set_fov(q.fov);
        vp.add_child(&c);
        for t in q.things {
            let mut n = if let Some(k) = &t.look {
                crate::art::shape(k)
            } else if let Some(h) = &t.pet {
                gm().outfit.clear();
                for i in &t.eq {
                    crate::kit::toggle(i);
                }
                if h == "horse" {
                    crate::hero::make_horse()
                } else {
                    gm().pets.insert(Id::new(h), (1..t.lv.max(1)).map(crate::pet::need).sum());
                    crate::pet::figure(h)
                }
            } else if let Some(h) = &t.hero {
                gs::start_as(h, "warrior");
                for i in &t.eq {
                    let i = Id::new(i);
                    if gs::slot_of(&i).is_none() {
                        gs::gain(i);
                        gs::equip(i);
                    }
                }
                crate::hero::make_hero()
            } else if let Some(u) = t.unit.as_ref().filter(|u| u.starts_with('+')) {
                let n = crate::art::shape(&crate::world::folk("Male_Peasant", "Hair_Buzzed Hair_Beard", rgb(0.2, 0.12, 0.07)));
                crate::life::tool(&n, Box::leak(u[1..].to_owned().into_boxed_str())).set_visible(true);
                n
            } else if let Some(u) = &t.unit {
                crate::art::figure(u, 0)
            } else {
                crate::art::inst(t.scene.as_ref().unwrap())
            };
            vp.add_child(&n);
            n.set_position(v3(t.pos[0], t.pos[1], t.pos[2]));
            n.set_rotation_degrees(v3(0.0, t.yaw, 0.0));
            if let Some(k) = t.scale {
                n.set_scale(Vector3::ONE * k);
            } else if t.pet.is_some() && !t.hug {
                // звір будь-якого зросту рівно в кадрі
                let b = crate::art::bounds(&n);
                let k = 1.0 / b.size.length();
                let s = n.get_scale() * k;
                n.set_scale(s);
                n.set_position(v3(t.pos[0], t.pos[1], t.pos[2]) - Basis::from_axis_angle(Vector3::UP, t.yaw.to_radians()) * (b.center() * k));
            }
            if t.hug {
                let s = n.get_scale().x.min(0.62 * db::unit("pet_cat").looks[0].size());
                let (q, p) = crate::pet::on_back(Transform3D::IDENTITY, s);
                n.set_transform(Transform3D::new(Basis::from_quaternion(q).scaled(Vector3::ONE * s), p));
                crate::pet::cuddle(&n);
            }
            if let Some(a) = &t.anim {
                crate::art::play(&n, a, 0.0, 1.0);
                if let Some(mut p) = crate::art::player_of(&n) {
                    p.seek_ex(t.t).update(true).done();
                    p.pause();
                }
            }
        }
        c.look_at_from_position(v3(q.cam[0], q.cam[1], q.cam[2]), v3(q.at[0], q.at[1], q.at[2]));
        rt::frames(4).await;
        vp.get_texture().unwrap().get_image().unwrap().save_png(&out(&format!("st_{}.png", q.out)));
        kill(Some(vp));
        rt::frames(1).await;
    }
}
/// Нова гра з меню, до завантаження землі: портрети видно, вікно не міняє розміру.
async fn start_windows() {
    game::show_menu();
    rt::sleep(0.3).await;
    rt::spawn(async { screens::choose().await; });
    rt::sleep(1.0).await;
    let panel = || screens::top().unwrap().get_child(0).unwrap().get_child(0).unwrap().cast::<Control>().get_size();
    let press = |k: usize| {
        let mut l = vec![];
        all_buttons(&screens::top().unwrap(), &mut l);
        l[k].grab_focus();
    };
    let size = panel();
    godot_print!("START вікно {size}");
    assert!(size.y <= 790.0 && size.x <= 1270.0);
    for h in 0..4 {
        for c in 0..5 {
            press(h);
            rt::frames(2).await;
            press(4 + c);
            rt::frames(4).await;
            assert!(panel() == size, "героїня {h}, клас {c}: {} замість {size}", panel());
            if c == 1 {
                rt::sleep(1.0).await;
                snap(&format!("start_{h}")).await;
            }
        }
    }
    press_go("Далі: військо").await;
    rt::sleep(0.3).await;
    snap("start_sure").await;
    press_go("Так").await;
    rt::sleep(1.5).await;
    let size = panel();
    snap("start_army").await;
    for i in 0..10 {
        press(i);
        rt::frames(4).await;
        assert!(panel().x == size.x && panel().y <= 790.0, "загін {i}: {}", panel());
        if !crate::util::headless() {
            assert!(crate::faces::get(&db().m.start[i].0).is_some(), "немає портрета {}", db().m.start[i].0);
        }
    }
    godot_print!("START: вікна сталі");
}
/// Довгі підказки: порада в бою ховається натиском, а повідомлень угорі не більше чотирьох.
async fn tips() {
    crate::teach::test(true);
    battle::start("farm".into(), None, 1.0, false);
    rt::until(|| b().player_turn).await;
    let tip = || game::ui_root().get_children().iter_shared().filter_map(|c| c.try_cast::<PanelContainer>().ok()).find(|c| c.get_position() == v2(16.0, 132.0));
    rt::until(|| tip().is_some()).await;
    rt::sleep(0.5).await;
    snap("tip_battle").await;
    // натиск ховає підказку
    let old = tip().expect("підказки немає");
    let mut m = InputEventMouseButton::new_gd();
    m.set_button_index(godot::global::MouseButton::LEFT);
    m.set_pressed(true);
    old.clone().emit_signal("gui_input", &[m.to_variant()]);
    rt::frames(3).await;
    assert!(!old.is_instance_valid(), "підказка не сховалася");
    for i in 0..8 {
        gs::toast(format!("повідомлення {i}"));
    }
    rt::sleep(9.0).await;
    assert!(game::toasts() == 4, "повідомлень {}", game::toasts());
    snap("toasts").await;
    rt::sleep(4.5).await;
    assert!(game::toasts() == 0, "повідомлення не зникли");
    crate::teach::test(false);
}
/// 1.7: літопис, підказки, режими екрана, знахарки на відстані.
async fn deeds() {
    use crate::{annals, deeds as dd, teach};
    // підказки в мандрівці
    teach::test(true);
    game::lock(false);
    pm().active = true;
    rt::until(|| g().tips.iter().any(|t| *t == "move")).await;
    rt::sleep(0.5).await;
    snap("tip_world").await;
    assert!(teach::words("{use} {fwd}").contains("[E] W, A"));
    teach::test(false);
    teach::drop_all();
    game::lock(true);
    // лічильники, досягнення, медалі
    assert!(dd::foes().len() > 30, "мало ворогів");
    let atk = gs::stat("atk");
    let gold = g().gold;
    for i in dd::foes().into_iter().take(9) {
        dd::meet(i);
    }
    let one = dd::foes()[0];
    dd::slay(one, dd::need(&one), true);
    assert!(dd::studied(&one));
    dd::slay(dd::foes()[2], 95, false);
    dd::add("wins", 41);
    dd::add("casts", 30);
    gs::changed();
    dd::check();
    assert!(g().medals["patrol"] == 2 && g().medals["cross"] == 1, "{:?}", g().medals);
    assert_eq!(gs::stat("atk"), atk + 1);
    assert!(g().gold > gold && g().feats.len() >= 3);
    let n = g().feats.len();
    gs::changed();
    dd::check();
    assert_eq!(g().feats.len(), n);
    for i in 0..4 {
        window(annals::open(i), &format!("an{i}")).await;
    }
    window(annals::guide(), "an_guide").await;
    window(screens::settings(), "an_set").await;
    assert!(game::next_scale(1.0, 1.0, 1.2) < 1.0 && game::next_scale(0.7, 1.0, 0.4) > 0.7 && game::next_scale(0.8, 1.0, 0.75) == 0.8 && game::next_scale(1.0, 1.0, 0.0) == 1.0);
    for (f, want) in [(30, 30), (40, 40), (60, 61), (0, 61)] {
        gs::cfg_mut().fps = f;
        game::apply_fps();
        assert_eq!(Engine::singleton().get_max_fps(), want);
        let (t, n) = (Time::singleton().get_ticks_msec(), Engine::singleton().get_process_frames());
        rt::sleep(3.0).await;
        let real = (Engine::singleton().get_process_frames() - n) as f64 * 1000.0 / (Time::singleton().get_ticks_msec() - t) as f64;
        godot_print!("fps {f}: {real:.1}");
        assert!(real < want as f64 + 4.0);
    }
    // знахарки лікують через усе поле й стріляють
    army(&[("healers", 6), ("swords", 5)]);
    teach::test(true);
    battle::start("farm".into(), None, 1.0, false);
    rt::until(|| b().player_turn).await;
    rt::sleep(0.6).await;
    snap("tip_battle").await;
    {
        let mut x = bm();
        let h = x.stacks.iter().position(|s| s.id == "healers").unwrap();
        let s = x.stacks.iter().position(|s| s.id == "swords").unwrap();
        x.stacks[s].n = 2;
        x.stacks[s].poison = (3, 2);
        let far = (0..x.cells.len() as i32).filter(|c| x.vacant(*c)).max_by_key(|c| battle::dist(*c, x.stacks[h].cell)).unwrap();
        x.stacks[s].cell = far;
        assert!(x.can_shoot(h) && x.abil_ok(h, s), "знахарки не дістають");
        godot_print!("healers reach {} hexes", battle::dist(x.stacks[h].cell, far));
    }
    rt::until(|| b().stacks[b().me()].id == "healers" || { battle::do_guard(); false }).await;
    let (h, s) = {
        let x = b();
        (x.me(), x.stacks.iter().position(|s| s.id == "swords").unwrap())
    };
    battle::abil_test(h, s).await;
    assert!(b().stacks[s].n > 2 && b().stacks[s].poison.1 == 0, "не вилікувано");
    teach::test(false);
    // збереження зберігає літопис
    gs::save();
    assert!(gs::load_game() && g().medals["patrol"] == 2 && g().tips.len() > 1);
    gs::delete_save();
    godot_print!("deeds ok: feats {n}, foes {}", dd::foes().len());
}

/// 1.8: кожне вміння нових загонів спрацьовує.
async fn troops() {
    let l: Vec<Id> = db().u.units.keys().copied().skip_while(|k| *k != "brigands").filter(|k| db::unit(k).race.is_none() && !db::unit(k).retired).collect();
    assert!(l.len() >= 20);
    gm().lead = 9000;
    gs::sync();
    for part in l.chunks(6) {
        army(&part.iter().map(|i| (i.s(), 4)).collect::<Vec<_>>());
        FAST.set(3.0);
        battle::start("fort".into(), None, 5.0, false);
        my_turn().await;
        for id in part {
            let Some(a) = db::abil(id) else { continue };
            if a.kind == db::Kind::Passive {
                continue;
            }
            let (s, t, was, own) = {
                let mut x = bm();
                let s = x.stacks.iter().position(|s| s.id == *id && s.side == 0).unwrap();
                // щоб було кого лікувати, кому відновлюватися й кого діставати
                let foe = x.alive(1).into_iter().max_by_key(|q| x.stacks[*q].total()).unwrap();
                x.stacks[foe].n = x.stacks[foe].n0;
                x.stacks[foe].top = x.stacks[foe].u.hp;
                if a.id == "renew" {
                    x.stacks[s].n = 1;
                }
                let t = match a.kind {
                    db::Kind::Enemy => foe,
                    db::Kind::Ally => {
                        x.stacks[0].top = 5;
                        x.stacks[0].poison = (3, 2);
                        0
                    }
                    _ => s,
                };
                (s, t, x.stacks[t].total(), x.stacks[s].total())
            };
            battle::abil_test(s, t).await;
            let x = b();
            let (q, me) = (&x.stacks[t], &x.stacks[s]);
            let ok = match a.id.s() {
                "dash" | "march" => me.ap > 0 || me.stone > 0,
                "brace" => me.stone > 0,
                "provoke" => me.lure > 0 && me.guard,
                "frenzy" | "warcry" => me.rage > 0,
                "howl" | "coldwave" | "flash" => true,
                "wall" | "spears" => me.guard,
                "ward" => q.stone > 0,
                "sweep" => me.sweep,
                "renew" => me.total() > own,
                "mend" => q.total() > was && q.poison.1 == 0,
                "madness" => x.alive(1).len() < 5 || x.stacks.iter().any(|s| s.side == 1 && s.total() < s.full()),
                "hush" => q.hush > 0 || q.n == 0,
                _ => q.total() < was,
            };
            assert!(ok, "{id}: вміння {} не подіяло, було {was}, стало {}", a.id, q.total());
            godot_print!("{id}: {} {was} -> {}", a.id, q.total());
        }
        battle::toggle_auto();
        // бій догравають самі: перевіряємо й рішення автобою
        bm().fast = 20.0;
        rt::until(|| b().done.is_some()).await;
        godot_print!("бій: перемога {}", b().done.as_ref().unwrap().win);
        battle::close();
        rt::frames(3).await;
    }
    godot_print!("troops ok");
}

/// Кінь і вершниця з трьох боків у студії.
async fn horse() {
    w().root.clone().set_visible(false);
    let mut vp = SubViewport::new_alloc();
    vp.set_size(Vector2i::new(700, 560));
    vp.set_use_own_world_3d(true);
    vp.set_msaa_3d(viewport::Msaa::MSAA_4X);
    vp.set_update_mode(sub_viewport::UpdateMode::ALWAYS);
    game::host().add_child(&vp);
    let mut e = crate::faces::studio(&mut vp, Color::BLACK, true);
    e.set_bg_color(rgb(0.3, 0.33, 0.36));
    let mut c = Camera3D::new_alloc();
    c.set_fov(26.0);
    vp.add_child(&c);
    for (n, id) in std::env::var("UNITS").unwrap_or("horse+raiders+cavalry+treants+lava_giant+mire_lord+wolves+bulls".into()).split("+").into_iter().enumerate() {
        let f = if id == "horse" {
            let root = node3();
            let h = crate::hero::make_horse();
            root.clone().add_child(&h);
            let mut r = crate::hero::make_hero();
            crate::hero::mount(&h, &mut r, "Ride");
            crate::art::play(&h, "Idle", 0.0, 1.0);
            root
        } else {
            let f = crate::art::figure(id, 0);
            crate::art::play(&f, &db::unit(id).idle, 0.0, 1.0);
            f
        };
        vp.add_child(&f);
        let h = if id == "horse" { 2.8 } else { db::unit(id).height().max(1.3) * 1.15 };
        for (k, a) in [-90.0f32, -35.0, -50.0].into_iter().enumerate() {
            // третій знімок — удар
            if k == 2 && id != "horse" {
                crate::art::play(&f, &db::unit(id).hit, 0.0, 1.0);
                rt::sleep(0.42).await;
            }
            f.clone().set_rotation_degrees(v3(0.0, a, 0.0));
            c.look_at_from_position(v3(0.0, h * 0.55, h * 2.3), v3(0.0, h * 0.42, 0.0));
            rt::frames(3).await;
            if let Some(i) = vp.get_texture().and_then(|t| t.get_image()) {
                i.save_png(&out(&format!("hz_{n}{k}.png")));
            }
        }
        f.free();
    }
    vp.queue_free();
}

/// Хто як тримає зброю: зріст, кисть зблизька, спина, мить удару. /tmp/ar_<n><k>.png
async fn arms() {
    let mut vp = SubViewport::new_alloc();
    vp.set_size(Vector2i::new(400, 460));
    vp.set_use_own_world_3d(true);
    vp.set_msaa_3d(viewport::Msaa::MSAA_4X);
    vp.set_update_mode(sub_viewport::UpdateMode::ALWAYS);
    w().root.clone().set_visible(false);
    game::host().add_child(&vp);
    let mut e = crate::faces::studio(&mut vp, Color::BLACK, true);
    e.set_bg_color(rgb(0.3, 0.33, 0.36));
    let mut c = Camera3D::new_alloc();
    c.set_fov(26.0);
    vp.add_child(&c);
    let list: Vec<(String, usize)> = std::env::var("UNITS").unwrap_or_default().split('+').map(|q| q.split_once(':').map_or((q.to_string(), 0), |(a, b)| (a.to_string(), b.parse().unwrap_or(0)))).collect();
    for (n, (id, k)) in list.iter().enumerate() {
        let hero = db().m.heroes.contains_key(id.as_str());
        let (idle, hit) = if hero {
            gs::start_as(id, "warrior");
            let u = db::unit("hero");
            (u.idle, u.hit)
        } else {
            let u = db::unit(id);
            (u.idle, u.shoot.unwrap_or(u.hit))
        };
        let mut f = if hero && *k == 1 { crate::hero::make_hero() } else { crate::art::figure(if hero { "hero" } else { id }, *k) };
        let h = f.get_scale().y;
        vp.add_child(&f);
        for (p, yaw) in [30.0f32, 30.0, -150.0, 60.0].into_iter().enumerate() {
            f.set_rotation_degrees(v3(0.0, yaw, 0.0));
            if p == 0 || p == 3 {
                crate::art::play(&f, if p == 3 { &hit } else { &idle }, 0.0, 1.0);
                if let Some(mut a) = crate::art::player_of(&f) {
                    let t = a.get_current_animation_length() * if p == 3 { 0.4 } else { 0.1 };
                    a.seek_ex(t).update(true).done();
                    a.pause();
                }
            }
            rt::frames(1).await;
            let sk = crate::art::find::<Skeleton3D>(&f.clone().upcast());
            let hand = sk.map(|s| s.get_global_transform() * s.get_bone_global_pose(s.find_bone(if db().u.units.get(id.as_str()).is_some_and(|u| u.looks[*k % u.looks.len()].right.is_none()) { "hand_l" } else { "hand_r" })).origin);
            match (p, hand) {
                (1, Some(o)) => c.look_at_from_position(o + v3(-0.5, 0.35, 1.5) * h, o),
                (3, _) => c.look_at_from_position(v3(0.0, 1.2, 6.2) * h, v3(0.0, 1.05, 0.0) * h),
                _ => c.look_at_from_position(v3(0.0, 1.3, 5.0) * h, v3(0.0, 1.0, 0.0) * h),
            }
            rt::frames(3).await;
            if let Some(i) = vp.get_texture().and_then(|t| t.get_image()) {
                i.save_jpg(&out(&format!("ar_{n:02}{p}.jpg")));
            }
        }
        f.free();
    }
    vp.queue_free();
    tree().quit();
}

/// Заготовки для заставки: героїні зі спини, велетні й мечі на прозорому тлі. Далі їх зводить tools/art.
async fn poster() {
    let mut vp = SubViewport::new_alloc();
    vp.set_size(Vector2i::new(1500, 1800));
    vp.set_use_own_world_3d(true);
    vp.set_transparent_background(true);
    vp.set_msaa_3d(viewport::Msaa::MSAA_4X);
    vp.set_update_mode(sub_viewport::UpdateMode::ALWAYS);
    w().root.clone().set_visible(false);
    game::host().add_child(&vp);
    let mut we = WorldEnvironment::new_alloc();
    let mut e = Environment::new_gd();
    e.set_background(environment::BgMode::COLOR);
    e.set_bg_color(Color::BLACK);
    e.set_ambient_source(environment::AmbientSource::COLOR);
    e.set_ambient_light_color(rgb(0.75, 0.62, 0.66));
    e.set_ambient_light_energy(0.32);
    e.set_tonemapper(environment::ToneMapper::FILMIC);
    we.set_environment(&e);
    vp.add_child(&we);
    // сонце світить назустріч глядачеві, збоку заповнює холодне небо
    for (r, c, n) in [(v3(-22.0, 150.0, 0.0), rgb(1.0, 0.62, 0.3), 3.4), (v3(-28.0, -130.0, 0.0), rgb(1.0, 0.5, 0.28), 1.6), (v3(-38.0, 28.0, 0.0), rgb(0.62, 0.7, 0.95), 0.75)] {
        let mut l = DirectionalLight3D::new_alloc();
        l.set_rotation_degrees(r);
        l.set_color(c);
        l.set_param(light_3d::Param::ENERGY, n);
        vp.add_child(&l);
    }
    let mut c = Camera3D::new_alloc();
    c.set_fov(22.0);
    vp.add_child(&c);
    let only = std::env::var("PART").unwrap_or_default();
    let shot = |vp: &Gd<SubViewport>, n: &str| {
        if let Some(i) = vp.get_texture().and_then(|t| t.get_image()) {
            i.save_png(&out(&format!("part_{n}.png")));
        }
    };
    let pose = |f: &Gd<Node3D>, a: &str, k: f64| {
        crate::art::play(f, a, 0.0, 1.0);
        if let Some(mut p) = crate::art::player_of(f) {
            let t = p.get_current_animation_length() * k;
            p.seek_ex(t).update(true).done();
            p.pause();
        }
    };
    if only.is_empty() || only.contains("hero") {
        for (id, yaw) in [("yaryna", 188.0f32), ("ustyna", 205.0), ("zlata", 172.0), ("rohneda", 160.0)] {
            gs::start_as(id, "warrior");
            let u = db::unit("hero");
            let mut f = crate::art::figure("hero", 0);
            vp.add_child(&f);
            pose(&f, &u.idle, 0.2);
            crate::trim::drape(&f, Some(0.75), Some(0.0), false);
            f.set_rotation_degrees(v3(0.0, yaw, 0.0));
            c.look_at_from_position(v3(-0.1, 0.8, 6.0), v3(-0.1, 1.08, 0.0));
            rt::frames(9).await;
            shot(&vp, id);
            f.free();
        }
    }
    if only.is_empty() || only.contains("boss") {
        for id in ["ash_lord", "burnt_oath", "fog_lady", "frost_prince", "mire_lord", "first_captain", "king_door", "king_fire", "wyrm", "king_snow", "ghoul_king"] {
            let u = db::unit(id);
            let mut f = crate::art::figure(id, 0);
            vp.add_child(&f);
            let sk = crate::art::find::<Skeleton3D>(&f.clone().upcast()).filter(|s| s.find_bone("Head") >= 0 && s.find_bone("hand_r") >= 0);
            pose(&f, if sk.is_some() { "Idle" } else { &u.idle }, 0.1);
            f.set_rotation_degrees(v3(0.0, -12.0, 0.0));
            rt::frames(2).await;
            if let Some(s) = sk {
                let h = f.get_scale().y;
                let o = s.get_global_transform() * s.get_bone_global_pose(s.find_bone("Head")).origin;
                c.look_at_from_position(o + v3(0.0, -0.5, 3.9) * h, o + v3(-0.12, -0.24, 0.0) * h);
            } else {
                let mut bx: Option<Aabb> = None;
                for m in crate::art::meshes(&f) {
                    let q = m.get_global_transform() * m.get_aabb();
                    bx = Some(bx.map_or(q, |b| b.merge(q)));
                }
                let q = bx.unwrap_or_default();
                let o = q.position + q.size * 0.5;
                godot_print!("{id} {q:?}");
                c.look_at_from_position(o + v3(0.0, -q.size.y * 0.3, q.size.y.max(q.size.x) * 3.1), o);
            }
            rt::frames(5).await;
            shot(&vp, id);
            f.free();
        }
    }
    if only.is_empty() || only.contains("arms") {
        for (n, m) in ["!Sword_Golden", "Sword_Bronze", "!Axe", "Shield_Wooden", "@spear"].iter().enumerate() {
            let f = crate::art::weapon(m);
            vp.add_child(&f);
            c.look_at_from_position(v3(0.0, 0.4, 4.4), v3(0.0, 0.4, 0.0));
            rt::frames(4).await;
            shot(&vp, &format!("arm{n}"));
            f.free();
        }
    }
    vp.queue_free();
    tree().quit();
}

/// Хода коня кадр за кадром: /tmp/gt_<хода><кадр>.png.
async fn gait() {
    let mut vp = SubViewport::new_alloc();
    vp.set_size(Vector2i::new(480, 400));
    vp.set_use_own_world_3d(true);
    vp.set_msaa_3d(viewport::Msaa::MSAA_4X);
    vp.set_update_mode(sub_viewport::UpdateMode::ALWAYS);
    game::host().add_child(&vp);
    let mut e = crate::faces::studio(&mut vp, Color::BLACK, true);
    e.set_bg_color(rgb(0.3, 0.33, 0.36));
    let mut c = Camera3D::new_alloc();
    c.set_fov(26.0);
    vp.add_child(&c);
    c.look_at_from_position(v3(0.0, 1.4, 7.6), v3(0.0, 1.3, 0.0));
    let mut h = crate::hero::make_horse();
    vp.add_child(&h);
    let mut r = crate::hero::make_hero();
    crate::hero::mount(&h, &mut r, "Ride");
    h.set_rotation_degrees(v3(0.0, 78.0, 0.0));
    for (n, k) in ["Walk", "Trot", "Canter", "Gallop", "Attack"].into_iter().enumerate() {
        crate::art::play(&h, k, 0.0, 1.0);
        let mut ap = crate::art::player_of(&h).unwrap();
        let l = ap.get_current_animation_length();
        ap.set_speed_scale(0.0);
        for f in 0..8 {
            ap.seek_ex(l * f as f64 / 8.0).update(true).done();
            rt::frames(3).await;
            if let Some(i) = vp.get_texture().and_then(|t| t.get_image()) {
                i.save_png(&out(&format!("gt_{n}{f}.png")));
            }
        }
        ap.set_speed_scale(1.0);
    }
    vp.queue_free();
}

/// 1.9: дерева класів, риси загонів і руни.
async fn grow() {
    let classes: Vec<Id> = db().m.classes.keys().copied().collect();
    assert_eq!(classes.len(), 5);
    for c in classes.iter().filter(|_| headless()) {
        gs::start_as("yaryna", c);
        army(&[("swords", 5), ("archers", 5), ("healers", 5), ("cavalry", 2), ("molfars", 2)]);
        {
            let mut s = gm();
            s.kpoints = 60;
            s.lead = 400;
        }
        gs::sync();
        let base: Vec<db::Unit> = g().army.iter().map(|q| gs::troop(q.unit())).collect();
        let ids: Vec<Id> = db().m.skills.iter().filter(|(_, d)| d.class == Some(*c)).map(|q| *q.0).collect();
        assert_eq!(ids.len(), 4, "{c}");
        for _ in 0..9 {
            for i in &ids {
                gs::learn(*i);
            }
        }
        assert!(ids.iter().all(|i| gs::rank_of(i) == db().m.skills[i].vals.len()), "{c}: не все вивчено");
        let l: Vec<String> = g().army.iter().zip(&base).filter_map(|(q, b)| {
            let u = gs::troop(q.unit());
            let gain = u.hp > b.hp || u.dmg != b.dmg || u.crit > 0 || u.block > 0 || u.heal > 0;
            gain.then(|| format!("{} {}→{} шк {:?}→{:?} крит {} блок {} ліки {}", u.name, b.hp, u.hp, b.dmg, u.dmg, u.crit, u.block, u.heal))
        }).collect();
        godot_print!("{c}: {}", l.join("; "));
        assert!(!l.is_empty());
        let act = gs::acts().into_iter().find(|a| a.starts_with("c_")).expect("немає дії класу");
        FAST.set(3.0);
        battle::start("fort".into(), None, 5.0, false);
        my_turn().await;
        while !b().hero_turn() {
            battle::do_guard();
            rt::frames(2).await;
            my_turn().await;
        }
        let (s, t) = {
            let mut x = bm();
            x.mana = 1;
            (x.hs, x.alive(1).into_iter().max_by_key(|q| x.stacks[*q].total()).unwrap())
        };
        bm().take_act(act);
        let was = b().stacks[t].total();
        battle::abil_test(s, if act == "c_scout" { t } else { s }).await;
        let x = b();
        assert!(match act.s() {
            "c_scout" => x.stacks[t].total() < was,
            "c_mage" => x.mana > 1,
            "c_guard" => x.alive(0).iter().all(|q| x.stacks[*q].stone > 0),
            _ => x.stacks.iter().any(|q| q.side == 0 && q.rage > 0),
        }, "{act} не подіяла");
        drop(x);
        battle::toggle_auto();
        rt::until(|| b().done.is_some()).await;
        battle::close();
        rt::frames(3).await;
    }
    // риси й гілка разом, збереження їх пам'ятає
    army(&[("swords", 5), ("archers", 5), ("healers", 5), ("wolves", 5)]);
    for i in 0..4 {
        gm().army[i].2 = 600;
        for tier in [1, 2] {
            let q = g().army[i];
            assert_eq!(q.eager(), Some(tier));
            let of = q.offers(tier);
            assert_eq!(of.len(), 3, "{}: {of:?}", q.0);
            gs::set_trait(gs::List::Army, i, tier, of[0]);
        }
        assert!(g().army[i].eager().is_none() && g().army[i].ripe());
        gs::set_way(gs::List::Army, i, 2);
        let q = g().army[i];
        assert!(db::branch(q.3) == 2 && !q.ripe());
        let u = q.unit();
        godot_print!("{}: {:?} hp {} dmg {:?} crit {} block {} heal {}", u.name, db::traits_of(q.3), u.hp, u.dmg, u.crit, u.block, u.heal);
        assert_eq!(u.name, db::unit(&q.0).ways[1].name);
    }
    // руни
    gm().gold = 90000;
    let w: Id = "w_captain".into();
    assert!(!gs::rune_free(&w));
    for _ in 0..3 {
        assert!(gs::upgrade(w));
    }
    assert!(gs::rune_free(&w));
    let hp = gs::stat("hp");
    let of = gs::rune_offers(&w, 3);
    assert_eq!(of.len(), 3);
    gs::set_rune(w, "stone".into());
    assert!(!gs::rune_free(&w) && gs::stat("hp") == hp + 25);
    let c = g().class;
    let k = g().kpoints;
    assert!(gs::change_class(classes[0]) && g().class != c && g().kpoints >= k);
    let keep = g().clone();
    gs::save();
    assert!(gs::load_game() && g().army == keep.army && g().runes == keep.runes);
    gs::delete_save();
    gm().kpoints = 9;
    for i in ["kwa2", "kwa2", "kwa4", "kwh2", "kwb3"] {
        gs::learn(i.into());
    }
    window(screens::skills(), "gr_skills").await;
    window(screens::gear(), "gr_gear").await;
    window(screens::army(), "gr_army").await;
    rt::spawn(async {
        let _ = screens::choose().await;
    });
    rt::sleep(0.6).await;
    snap("gr_choose").await;
    while screens::busy() {
        shut_top();
        rt::frames(3).await;
    }
    godot_print!("grow ok");
}

/// Поле й рамка: нічого не заступає клітинок, книга й помічник працюють у чужий хід.
/// Кожне видовище бою, спинене на півдорозі. SHOW=sun,spells: лише названі; ARENA — місце.
async fn effects() {
    gs::cfg_mut().tips = false;
    if let Ok(q) = std::env::var("QUALITY") {
        gs::cfg_mut().quality = q.parse().unwrap();
    }
    gm().stage = 4;
    army(&[("t_sun", 1), ("t_titan", 1), ("t_phoenix", 1), ("t_glass", 1), ("t_heart", 1)]);
    gs::sync();
    let place = std::env::var("ARENA").unwrap_or("fort".into());
    if let Some(l) = ["home", "city", "crypt", "snow", "bog", "sand"].into_iter().find(|l| db().lands[*l].sites.iter().any(|s| s.id == *place)).filter(|l| g().land != **l) {
        go_land(Id::new(l).s()).await;
    }
    game::show_hud(false);
    battle::start(Id::new(&place), None, 1.0, false);
    my_turn().await;
    let mut e = Engine::singleton();
    // місце на полі: ряд від свого краю 0..1 і поперек 0..1
    let spot = |a: f32, c: f32| {
        let x = b();
        let l: Vec<Vector3> = x.cells.iter().filter(|q| q.ok).map(|q| q.pos).collect();
        let me = x.stacks[x.hs].pos();
        let foe = x.stacks[x.alive(1)[0]].pos();
        let f = (foe - me).normalized();
        let (lo, hi) = l.iter().map(|p| (*p - me).dot(f)).fold((99.0f32, -99.0f32), |q, v| (q.0.min(v), q.1.max(v)));
        let s = f.cross(Vector3::UP).normalized();
        let (lo2, hi2) = l.iter().map(|p| (*p - me).dot(s)).fold((99.0f32, -99.0f32), |q, v| (q.0.min(v), q.1.max(v)));
        let w = me + f * (lo + (hi - lo) * a) + s * (lo2 + (hi2 - lo2) * c);
        l.into_iter().min_by(|p, q| dist2(p.x, p.z, w.x, w.z).total_cmp(&dist2(q.x, q.z, w.x, w.z))).unwrap()
    };
    let of = |id: &str| b().stacks.iter().find(|s| s.id == *id).map(|s| (s.pos(), s.figs[0].clone())).unwrap();
    let blue = rgb(0.6, 0.8, 1.0);
    let show = std::env::var("SHOW").ok();
    for (name, at) in [("sun", 0.62), ("titan", 0.3), ("burn", 0.22), ("rise", 0.85), ("glass", 0.42), ("night", 0.74), ("tusk", 0.72), ("storm", 0.1), ("heart", 0.26), ("spells", 0.36), ("spells2", 0.4), ("skills", 0.34), ("skills2", 0.3), ("hits", 0.14), ("scars", 3.0)] {
        if show.as_ref().is_some_and(|s| !s.split(',').any(|q| q == name)) {
            continue;
        }
        e.set_time_scale(0.3);
        let t0 = rt::now();
        {
            let f = b().fx().unwrap();
            match name {
                "sun" => f.dawn(of("t_sun").0, spot(0.75, 0.3), 15.0),
                "titan" => f.quake(of("t_titan").0, spot(0.45, 0.5), true),
                "burn" | "rise" => {
                    let (p, n) = of("t_phoenix");
                    f.rebirth(p, Some(n));
                }
                "glass" => f.silence(spot(0.45, 0.5), 5.4, true),
                "night" => f.doom(spot(0.25, 0.3), spot(0.7, 0.5)),
                "tusk" => f.stampede(spot(0.2, 0.3), spot(0.7, 0.5)),
                "storm" => {
                    f.skysplit(spot(0.6, 0.45), 1.35);
                    f.skysplit(spot(0.85, 0.7), 0.85);
                }
                "heart" => f.boughs(of("t_heart").0),
                "spells" => {
                    for (i, s) in ["fire", "heal", "stone", "frost", "curse"].into_iter().enumerate() {
                        f.spell(s, spot(0.34 + 0.13 * i as f32, if i % 2 == 0 { 0.25 } else { 0.75 }), blue);
                    }
                    let z = spot(0.62, 0.0);
                    f.later(0.2, move |f| f.spell("bolt", z, blue));
                }
                "spells2" => {
                    for (i, s) in ["fury", "wind", "wolfcall", "hop", "icewall"].into_iter().enumerate() {
                        f.spell(s, spot(0.34 + 0.13 * i as f32, if i % 2 == 0 { 0.25 } else { 0.75 }), blue);
                    }
                }
                "skills" => {
                    f.whirl(spot(0.25, 0.3), 2.7, true);
                    f.banner(spot(0.45, 0.75), 6.0);
                    f.gust(spot(0.55, 0.2), rgb(1.0, 0.85, 0.5));
                    f.boon(spot(0.7, 0.7), blue, true);
                    f.boon(spot(0.85, 0.3), rgb(1.0, 0.5, 0.2), false);
                    f.bird(spot(0.1, 0.8) + v3(0.0, 1.5, 0.0), spot(0.95, 0.8) + v3(0.0, 1.0, 0.0), 0.65);
                }
                "skills2" => {
                    f.cry(spot(0.25, 0.4), 6.0, rgb(1.0, 0.5, 0.25), true);
                    f.runes(spot(0.75, 0.5), 4.2, rgb(0.4, 0.65, 1.0), 1.6);
                }
                "hits" => {
                    let d = v3(0.0, 0.0, 1.5);
                    for (i, (claws, heavy, shield)) in [(false, false, false), (true, false, false), (false, true, true), (true, true, false)].into_iter().enumerate() {
                        let z = spot(0.2 + 0.2 * i as f32, if i % 2 == 0 { 0.3 } else { 0.7 });
                        f.swing(z - d, z, claws, heavy, None);
                        f.later(0.06, move |f| f.clash(z, z - d, shield, heavy, None));
                    }
                    f.splash(spot(0.95, 0.4), rgb(0.4, 0.8, 1.0), true);
                }
                _ => {
                    for i in 0..7 {
                        let z = spot(0.2 + 0.1 * i as f32, if i % 2 == 0 { 0.2 } else { 0.8 });
                        f.stuck(z, z - v3(3.0, 0.0, 3.0), i % 2 == 0);
                        f.fallen(z);
                    }
                }
            }
        }
        if name == "scars" {
            e.set_time_scale(4.0);
        }
        // поки видовище йде до потрібної миті, кадри не малюємо: так знімки втричі швидші
        let mut draw = RenderingServer::singleton();
        draw.set_render_loop_enabled(false);
        rt::until(move || rt::now() - t0 >= at).await;
        e.set_time_scale(0.0005);
        draw.set_render_loop_enabled(true);
        snap(&format!("e_{name}")).await;
        godot_print!("EFFECT {name}");
        e.set_time_scale(5.0);
        rt::sleep(2.5).await;
        e.set_time_scale(1.0);
    }
    if show.is_none_or(|s| s.contains("cine")) {
        {
            let mut x = bm();
            for q in x.alive(1) {
                x.fell_now(q);
            }
        }
        let (mut low, t0) = (1.0f64, rt::frame());
        while rt::frame() < t0 + 9 {
            rt::next_frame().await;
            low = low.min(Engine::singleton().get_time_scale());
        }
        snap("e_cine").await;
        rt::until(|| Engine::singleton().get_time_scale() > 0.99).await;
        godot_print!("EFFECT cine {low:.2}");
        assert!(low < 0.6, "кіно не ввімкнулося");
    }
    {
        let mut x = bm();
        x.over = true;
        x.acted = true;
    }
    battle::outcome().await;
    battle::close();
}
async fn arena() {
    gs::cfg_mut().tips = false;
    {
        let mut s = gm();
        (s.stage, s.city, s.snow, s.bog, s.sand) = (4, 3, 2, 2, 2);
    }
    crate::pet::take("cat".into());
    let xp: i32 = (1..7).map(crate::pet::need).sum();
    gm().pets.insert("cat".into(), xp);
    crate::pet::follow(0.1);
    army(&[("swords", 6), ("archers", 6), ("berserks", 4), ("healers", 5), ("wolves", 5)]);
    // ARMY=вид,вид: інше військо для знімка
    if let Ok(v) = std::env::var("ARMY") {
        gm().army = v.split(',').map(|q| Squad(q.into(), 1, 0, 0)).collect();
    }
    gs::sync();
    at(-20.0, 34.0, 0.4, "hud").await;
    if std::env::var("WIN").is_ok() {
        window(screens::army(), "w_army").await;
        window(screens::recruit("Вербувальник Богдан Кремінь", &db().u.recruits), "w_hire").await;
        window(async { let _ = screens::compare("fort".into()).await; }, "w_compare").await;
    }
    for (l, ids) in [("home", vec!["fort", "farm", "r_home1", "bridge"]), ("city", vec!["c_gate", "c_stairs"]), ("snow", vec!["s_pass", "s_throne"]), ("bog", vec!["b_dam"]), ("sand", vec!["r_sand13"])] {
        if std::env::var("ARENA").is_ok_and(|v| !ids.iter().any(|i| v.split(',').any(|q| q == *i))) {
            continue;
        }
        if g().land != l {
            if ONLY_HOME.get() {
                break;
            }
            go_land(Id::new(l).s()).await;
        }
        for id in ids {
            if std::env::var("ARENA").is_ok_and(|v| !v.split(',').any(|q| q == id)) {
                continue;
            }
            game::show_hud(false);
            battle::start(id.into(), None, 1.0, false);
            my_turn().await;
            rt::sleep(0.4).await;
            {
                let x = b();
                let z = root().get_visible_rect().size;
                let out: Vec<Vector2> = (0..x.cells.len() as i32).filter(|i| x.c(*i).inb).map(|i| x.screen(i)).filter(|q| q.x < 25.0 || q.x > z.x - 25.0 || q.y < 90.0 || q.y > z.y - battle::BAR - 8.0).collect();
                let mine: f32 = x.alive(0).iter().map(|q| x.screen(x.stacks[*q].cell).x).fold(0.0, f32::max);
                let foe: f32 = x.alive(1).iter().map(|q| x.screen(x.stacks[*q].cell).x).fold(9999.0, f32::min);
                godot_print!("ARENA {id}: клітинок {}, за межами {}, своє до {mine:.0}, вороже від {foe:.0}, пробок {}", x.cells.iter().filter(|c| c.ok).count(), out.len(), x.chokes());
                assert!(out.is_empty() && mine < foe, "{id}: поле заступає рамку");
            }
            snap(&format!("ar_{id}")).await;
            if id == "fort" {
                while b().hero_turn() {
                    battle::do_guard();
                    rt::frames(2).await;
                    my_turn().await;
                }
                let me = b().me();
                assert!(b().can_cast("fire"), "книга закрита в хід загону");
                battle::do_book();
                rt::frames(3).await;
                snap("ar_book").await;
                bm().close_book();
                let was = (b().mana, b().stacks[me].ap);
                {
                    let mut x = bm();
                    x.mode = Mode::Spell("fire".into());
                    let t = x.alive(1)[0];
                    x.cursor = x.stacks[t].cell;
                    x.aim();
                }
                snap("ar_cast").await;
                battle::confirm();
                my_turn().await;
                assert!(b().me() == me && b().mana < was.0 && b().stacks[me].ap == was.1 && !b().can_cast("fire"), "закляття зачепило хід загону");
                battle::do_pet();
                rt::frames(3).await;
                assert!(b().book_open(), "вміння помічника не показано");
                snap("ar_pet").await;
                bm().close_book();
                battle::pick_pet("pc_shade".into());
                rt::frames(3).await;
                my_turn().await;
                assert!(b().me() == me && battle::act_wait(&b(), "pc_shade") > 0, "помічник зачепив хід загону");
                while !b().hero_turn() {
                    battle::do_guard();
                    rt::frames(2).await;
                    my_turn().await;
                }
                rt::sleep(0.5).await;
                snap("ar_hero").await;
                godot_print!("ARENA: книга й помічник окремо від ходів");
            }
            {
                let mut x = bm();
                x.over = true;
                x.acted = true;
            }
            battle::outcome().await;
            battle::close();
            rt::frames(3).await;
        }
    }
}
thread_local! {
    static ONLY_HOME: std::cell::Cell<bool> = std::cell::Cell::new(std::env::var("HOME_ONLY").is_ok());
}

/// Короткий прогін: чи по силах сюжетні бої п'яти загонам без жодного вивченого вміння.
/// Крива складності: у кожній землі військо, яке там справді можна зібрати, на рівні цієї землі, і сюжетні та дорожні бої автобоєм.
/// Автобій грає гірше за людину, тож середній бій він має вигравати частіше, ніж ватажків.
async fn curve() {
    FAST.set(20.0);
    gs::cfg_mut().tips = false;
    let only = std::env::var("L").unwrap_or_default();
    let lands = [("home", 3), ("salt", 5), ("city", 7), ("pale", 8), ("snow", 10), ("deep", 12), ("drown", 13), ("bog", 15), ("silver", 17), ("under", 18), ("steppe", 20), ("dump", 21), ("sand", 23), ("ashsea", 24), ("cloud", 26), ("rift", 27)];
    for (land, level) in lands {
        if !only.is_empty() && !only.split(',').any(|q| q == land) {
            continue;
        }
        gs::start_as("yaryna", "general");
        greeted();
        go_land(Id::new(land).s()).await;
        {
            let mut s = gm();
            s.level = level;
            s.lead = 98 + 8 * (level - 1);
            // звичні речі й дари цього часу
            (s.atk, s.def, s.magic, s.mana_max) = (level / 2, level / 2, 2 + level / 3, 14 + level);
            s.army.clear();
            // помічник і супутник, які на цей час уже поруч
            if level > 4 {
                s.pet = db().c.pets.keys().next().copied();
                s.mate = db().c.mates.keys().next().copied();
                s.mates = s.mate.into_iter().collect();
                if let Some(p) = s.pet {
                    s.pets.insert(p, 100 * level);
                }
            }
        }
        gs::sync();
        spend_all();
        let u = &db().u;
        let list: Vec<Id> = match land {
            "home" => u.recruits.clone(),
            "city" => u.recruits_city.clone(),
            "snow" => u.recruits_snow.clone(),
            "bog" => u.recruits_bog.clone(),
            "sand" => u.recruits_sand.clone(),
            _ => u.recruits_far[&Id::new(land)].clone(),
        };
        let mut l: Vec<Id> = list.into_iter().filter(|q| !db::unit(q).retired).collect();
        l.sort_by_key(|q| -db::unit(q).tier);
        l.dedup();
        // цілителі, двоє стрільців і двоє в першу лаву, найкращі з тих, на кого стає лідерства
        let all = gs::stat("lead");
        let mut team: Vec<Id> = vec![];
        for ranged in [false, true, false, true, false] {
            let fit = |q: &&Id| !team.contains(q) && (db::unit(q).shots > 0) == ranged && gs::need(q) * db::most(q).min(4) <= all / 4;
            if let Some(q) = l.iter().find(fit).copied().or_else(|| l.iter().find(|q| !team.contains(q)).copied()) {
                team.push(q);
            }
        }
        let xp = if level >= 12 { 500 } else { 30 * level };
        let way = if level >= 12 { 1 } else { 0 };
        let mut army: Vec<Squad> = team.iter().map(|q| Squad(*q, (all / 5 / gs::need(q).max(1)).clamp(1, db::most(q)), xp, way)).collect();
        // решту лідерства добираємо по воїну
        while let Some(k) = (0..army.len()).filter(|k| army[*k].1 < db::most(&army[*k].0)).find(|k| gs::weigh(army.iter().enumerate().map(|(j, q)| (q.0, q.1 + (j == *k) as i32))) <= all) {
            army[k].1 += 1;
        }
        let text = army.iter().map(|q| format!("{} {}", db::unit(&q.0).name, q.1)).collect::<Vec<_>>().join(", ");
        gm().army = army;
        gs::sync();
        let a = gs::power();
        let mut ids: Vec<(f32, Id)> = db().lands[land].sites.iter().filter_map(|q| db().battles.get(&q.id).map(|d| (d.enemies.iter().map(|e| db::might(db::unit(&e.0), e.1)).sum::<f32>() / a, q.id))).filter(|q| q.0 > 0.1).collect();
        ids.sort_by(|a, b| a.0.total_cmp(&b.0));
        let row = |r: bool| ids.iter().filter(|q| q.1.starts_with("r_") == r).map(|q| format!("{} {:.2}", q.1, q.0)).collect::<Vec<_>>().join(", ");
        godot_print!("CURVE {land} рівень {level}, лідерство {all}, сила {a:.0}; {text}\n  історія: {}\n  околиці: {}", row(false), row(true));
        // кілька боїв рівномірно за силою, решту видно з чисел
        let mut out = vec![];
        for k in 0..7 {
            let want = [0.6, 0.8, 0.95, 1.1, 1.25, 1.4, 1.6][k];
            let (z, id) = *ids.iter().min_by(|a, b| (a.0 - want).abs().total_cmp(&(b.0 - want).abs())).unwrap();
            battle::start(id, None, 20.0, true);
            let r = battle::outcome().await;
            battle::close();
            out.push(format!("{id} {z:.2} {} за {} р.", if r.win { "перемога" } else { "поразка" }, r.rounds));
            rt::frames(2).await;
        }
        godot_print!("CURVE {land}: {}", out.join("; "));
    }
}
async fn five() {
    gs::cfg_mut().tips = false;
    {
        let mut s = gm();
        (s.stage, s.city, s.snow, s.bog, s.sand) = (4, 3, 2, 2, 2);
    }
    for (land, id, level, l) in [
        ("home", "farm", 1, ["militia", "reapers", "healers", "", ""]),
        ("home", "bridge", 2, ["militia", "archers", "healers", "reapers", ""]),
        ("home", "fort", 4, ["swords", "archers", "healers", "reapers", "wolves"]),
        ("city", "c_gate", 5, ["swords", "archers", "healers", "halberds", "ember_archers"]),
        ("city", "c_lady", 7, ["swords", "ember_archers", "healers", "halberds", "clay_golems"]),
        ("snow", "s_wall", 9, ["knights", "molfars", "halberds", "great_eagles", "yetis"]),
        ("snow", "s_throne", 10, ["knights", "molfars", "aurochs_riders", "elder_wolves", "yetis"]),
        ("bog", "b_nest", 11, ["knights", "bronze_guards", "molfars", "ice_elementals", "elder_wolves"]),
        ("bog", "b_heart", 12, ["knights", "bronze_guards", "molfars", "ice_elementals", "elder_wolves"]),
        ("sand", "d_salt", 13, ["bronze_guards", "dawnspears", "molfars", "great_fire", "cavalry"]),
        ("sand", "d_queen", 15, ["black_knight", "siege_bows", "dawnspears", "great_fire", "t_glass"]),
    ] {
        if g().land != land {
            go_land(Id::new(land).s()).await;
        }
        {
            let mut s = gm();
            s.level = level;
            s.lead = 98 + 12 * (level - 1);
            s.army.clear();
        }
        gs::sync();
        let a: Vec<Squad> = l.iter().filter(|q| !q.is_empty()).map(|q| Squad(Id::new(q), gs::cap(q), 0, 0)).collect();
        let n: i32 = a.iter().map(|q| q.1).sum();
        gm().army = a;
        let mut won = 0;
        let mut left = vec![];
        for _ in 0..3 {
            battle::start(id.into(), None, 20.0, true);
            let r = battle::outcome().await;
            battle::close();
            won += r.win as i32;
            left.push(format!("{} за {} р.", r.left.iter().map(|q| q.1).sum::<i32>(), r.rounds));
        }
        godot_print!("FIVE {id} рівень {level}: перемог {won}/3, воїнів {n}, лишилося {}", left.join(", "));
    }
}

/// Розміри частин вікна: (номер вузла, вид, прямокутник, чи лежить у прокрутці).
fn parts(n: &Gd<Node>, deep: bool, clip: bool, out: &mut Vec<(InstanceId, String, Rect2, bool, bool)>) {
    let mut inner = deep;
    let mut cut = clip;
    if let Ok(c) = n.clone().try_cast::<Control>() {
        if !c.is_visible_in_tree() {
            return;
        }
        let k = c.get_class().to_string();
        let t = c.clone().try_cast::<Label>().map(|l| l.get_text().to_string().chars().take(40).collect::<String>()).or_else(|_| c.clone().try_cast::<Button>().map(|b| b.get_text().to_string())).unwrap_or_default();
        out.push((c.instance_id(), format!("{k} {t}"), c.get_global_rect(), deep, clip));
        inner |= k == "ScrollContainer";
        cut |= k == "ScrollContainer" || c.is_clipping_contents();
    }
    n.get_children().iter_shared().for_each(|c| parts(&c, inner, cut, out));
}
/// Проходить усі кнопки верхнього вікна: жодна частина не змінює розміру, ніщо не вилазить за край.
async fn probe(name: &str) -> usize {
    rt::frames(5).await;
    let Some(top) = screens::top() else {
        godot_print!("SIZE {name}: ВІКНА НЕМАЄ");
        return 1;
    };
    let see = |t: &Gd<Node>| {
        let mut l = vec![];
        parts(t, false, false, &mut l);
        l
    };
    let top: Gd<Node> = top.upcast();
    let first = see(&top);
    let frame = first.iter().find(|q| q.1.starts_with("PanelContainer")).map(|q| q.2).unwrap_or_default();
    let mut bad: indexmap::IndexSet<String> = Default::default();
    let n = { let mut l = vec![]; all_buttons(&top, &mut l); l.len() };
    for i in 0..n.min(70) + 1 {
        if i > 0 {
            let mut l = vec![];
            all_buttons(&top, &mut l);
            let Some(b) = l.get_mut(i - 1).filter(|b| !b.is_disabled() && b.is_visible_in_tree() && b.get_focus_mode() != godot::classes::control::FocusMode::NONE) else { continue };
            b.grab_focus();
            rt::frames(3).await;
        }
        if !top.is_instance_valid() {
            break;
        }
        let now = see(&top);
        let outer = now.iter().find(|q| q.1.starts_with("PanelContainer")).map(|q| q.2).unwrap_or_default();
        if outer.size.x > 1280.5 || outer.size.y > 800.5 {
            bad.insert(format!("вікно більше за екран: {}", outer.size));
        }
        if outer != frame {
            bad.insert(format!("вікно змінилося: {} -> {}", frame.size, outer.size));
        }
        for q in &now {
            let part = ["Panel", "Scroll", "Button", "Grid", "SubViewport", "VBox"].iter().any(|k| q.1.starts_with(k));
            if part && let Some(w) = first.iter().find(|w| w.0 == q.0) {
                let same = (w.2.size - q.2.size).length() < 1.0 && (q.3 || (w.2.position - q.2.position).length() < 1.0);
                if !same && (!q.1.starts_with("VBox") || (w.2.size.x - q.2.size.x).abs() > 1.0) && !q.3 {
                    bad.insert(format!("{} {:?}: {} -> {}", q.1, w.2.position, w.2.size, q.2.size));
                }
            }
            if !q.4 && q.2.size.x > 0.0 && (q.2.position.x < outer.position.x - 1.0 || q.2.position.y < outer.position.y - 1.0 || q.2.end().x > outer.end().x + 1.0 || q.2.end().y > outer.end().y + 1.0) && !q.1.starts_with("ColorRect") && !q.1.starts_with("CenterContainer") {
                bad.insert(format!("за краєм: {} {} {}", q.1, q.2.position, q.2.size));
            }
        }
        // комірка сталого розміру не ховає обрізаного тексту
        let mut l = vec![];
        cells(&top, &mut l);
        for c in l {
            let need = c.get_child(0).and_then(|k| k.try_cast::<Control>().ok()).map_or(Vector2::ZERO, |k| k.get_combined_minimum_size());
            if need.x > c.get_size().x + 1.0 || need.y > c.get_size().y + 1.0 {
                let t = c.get_child(0).and_then(|k| k.get_child(0)).and_then(|k| k.try_cast::<Label>().ok()).map_or(String::new(), |l| l.get_text().to_string());
                bad.insert(format!("не вмістилося: {t} просить {need}, є {}", c.get_size()));
            }
        }
        // вміст кнопки більший за саму кнопку
        let mut l = vec![];
        all_buttons(&top, &mut l);
        for b in l.iter().filter(|b| b.is_visible_in_tree()) {
            let r = b.get_global_rect();
            let mut k = vec![];
            parts(&b.clone().upcast(), false, false, &mut k);
            for q in k.iter().filter(|q| q.1.starts_with("Label")) {
                if q.2.end().x > r.end().x + 2.0 || q.2.end().y > r.end().y + 3.0 {
                    bad.insert(format!("текст ширший за кнопку: {} {} у {}", q.1, q.2.size, r.size));
                }
            }
        }
    }
    godot_print!("SIZE {name}: вікно {} {}", frame.size, if bad.is_empty() { "рівне".to_string() } else { format!("НЕРІВНЕ {}", bad.len()) });
    bad.iter().take(9).for_each(|b| godot_print!("     {b}"));
    bad.len()
}
/// Комірки сталого розміру зі стовпчиком усередині.
fn cells(n: &Gd<Node>, out: &mut Vec<Gd<Control>>) {
    if let Ok(c) = n.clone().try_cast::<Control>()
        && c.get_class().to_string() == "Control"
        && c.is_clipping_contents()
        && c.is_visible_in_tree()
        && c.get_child(0).is_some_and(|k| k.try_cast::<VBoxContainer>().is_ok())
    {
        out.push(c);
    }
    n.get_children().iter_shared().for_each(|c| cells(&c, out));
}
async fn sized(f: impl Future<Output = ()> + 'static, n: &str, turn: usize) -> usize {
    rt::spawn(f);
    rt::sleep(0.3).await;
    let mut bad = 0;
    for i in 0..=turn {
        if i > 0 {
            shut_key("b_abil");
            rt::frames(4).await;
        }
        bad += probe(&if turn > 0 { format!("{n} {i}") } else { n.to_string() }).await;
    }
    for _ in 0..40 {
        if !screens::busy() {
            break;
        }
        shut_top();
        rt::frames(3).await;
    }
    if screens::busy() {
        godot_print!("SIZE {n}: не закривається клавішею");
        screens::drop_all();
        rt::frames(3).await;
    }
    bad
}
/// Найгірший випадок для кожного вікна: пізня гра, гвардія з рисами, повні торби й довгі назви.
async fn sizes() {
    late().await;
    let mut n = 0;
    // картки всіх загонів гри: з найдовшими рисами, ворожі й для найму
    for (w, h) in [(552.0, 500.0), (608.0, 430.0), (660.0, 480.0), (610.0, 430.0)] {
        let mut v = crate::views::UnitView::new(w, h);
        crate::game::ui_root().add_child(&v.node);
        let mut worst = (0.0f32, String::new());
        for id in db().u.units.keys() {
            for (xp, way, foe) in [(9000, 13051, false), (9000, 14052, false), (0, 0, true)] {
                v.show_as(*id, 10, xp, way, foe);
                rt::frames(1).await;
                let mut l = vec![];
                cells(&v.node.clone().upcast(), &mut l);
                let need = l[0].get_child(0).unwrap().cast::<Control>().get_combined_minimum_size();
                let over = (need.y - l[0].get_size().y).max(need.x - l[0].get_size().x);
                if over > 0.5 {
                    n += 1;
                }
                if over > worst.0 {
                    worst = (over, id.to_string());
                }
                assert!((v.node.get_size() - v2(w, h)).length() < 1.0, "{id}: картка {}", v.node.get_size());
            }
        }
        godot_print!("CARD {w}x{h}: найбільше зайвого {worst:?}, зауважень {n}");
        kill(Some(v.node.clone()));
    }
    {
        let mut v = crate::views::HireCard::new(Color::WHITE);
        crate::game::ui_root().add_child(&v.node);
        let mut worst = (0.0f32, String::new());
        for id in db().u.units.keys() {
            v.show((*id, 9000, 13051), "воїнів 10 із 10", Some(("swords".into(), 0, 0)));
            rt::frames(1).await;
            let mut l = vec![];
            cells(&v.node.clone().upcast(), &mut l);
            let need = l[0].get_child(0).unwrap().cast::<Control>().get_combined_minimum_size();
            let over = (need.y - l[0].get_size().y).max(need.x - l[0].get_size().x);
            if over > worst.0 {
                worst = (over, id.to_string());
                n += 1;
            }
        }
        godot_print!("CARD найм: {} найбільше зайвого {worst:?}", v.node.get_size());
        kill(Some(v.node.clone()));
    }
    n += sized(screens::army(), "військо", 0).await;
    n += sized(screens::gear(), "речі", 2).await;
    n += sized(screens::skills(), "вміння", 6).await;
    n += sized(crate::annals::open(0), "літопис", 3).await;
    for (k, l) in [("home", &db().u.recruits), ("snow", &db().u.recruits_snow), ("sand", &db().u.recruits_sand)] {
        n += sized(screens::recruit("Вербувальник Богдан Кремінь", l), &format!("найм {k}"), 0).await;
    }
    for id in ["fort", "s_throne", "d_queen"] {
        n += sized(async move { let _ = screens::compare(id.into()).await; }, &format!("перед боєм {id}"), 0).await;
    }
    for id in ["molfars", "siege_bows", "s_throne"] {
        if db().u.units.contains_key(id) {
            n += sized(screens::inspect(id.into(), 10, false), &format!("огляд {id}"), 0).await;
        }
    }
    n += sized(screens::shop("Оляна", "olana"), "крамниця", 0).await;
    n += sized(screens::map(), "карта", 1).await;
    n += sized(screens::settings(), "налаштування", 0).await;
    n += sized(async { let _ = screens::pause(true).await; }, "пауза", 0).await;
    n += sized(screens::help(), "довідка", 0).await;
    n += sized(async { screens::outpost().await; }, "застава", 0).await;
    n += sized(async { screens::mates().await; }, "супутники", 0).await;
    n += sized(async { screens::pets().await; }, "помічники", 0).await;
    n += sized(async { let _ = screens::result(true, "fort".into(), &gs::squads(&[("siege_bows".into(), 9), ("molfars".into(), 8), ("wolves".into(), 7)]), &[("swords".into(), 3)], &[("siege_bows".into(), 4)], &[("molfars".into(), 2)], 12350, 1400, true).await; }, "підсумок", 0).await;
    n += sized(async { screens::level_up().await; }, "рівень", 0).await;
    n += sized(screens::finale(), "фінал", 0).await;
    n += sized(async { screens::choose().await; }, "вибір героя", 3).await;
    n += sized(async { screens::first_army().await; }, "перші загони", 0).await;
    godot_print!("SIZES: зауважень {n}");
}

/// Пізня гра з повними торбами: найдовші числа й описи.
async fn late() {
    gs::cfg_mut().tips = false;
    {
        let mut s = gm();
        (s.stage, s.city, s.snow, s.bog, s.sand) = (4, 6, 6, 6, 6);
        s.level = 42;
        s.lead = 900;
        s.gold = 999_999;
        s.points = 5;
        s.hpoints = 5;
        s.kpoints = 5;
        s.army = vec![Squad("molfars".into(), 10, 9000, 13051), Squad("siege_bows".into(), 10, 9000, 16081), Squad("healers".into(), 10, 9000, 14051), Squad("y_sisters".into(), 10, 9000, 11012), Squad("wolves".into(), 10, 9000, 11011)];
        let all: Vec<Id> = db().u.recruits.iter().chain(&db().u.recruits_snow).chain(&db().u.recruits_sand).copied().collect();
        s.reserve = all.iter().take(38).map(|q| Squad(*q, 10, 9000, 14052)).collect();
        for k in db().m.spells.keys() {
            s.spells.insert(*k, 3);
        }
        s.items = db().i.items.keys().copied().collect();
        s.mates = db().c.mates.keys().copied().collect();
        s.mate = s.mates.first().copied();
        for k in db().c.keep.keys() {
            s.keep.insert(*k, 2);
        }
        for k in db().u.units.keys() {
            s.stock.insert(*k, 30);
            s.beasts.insert(*k, 40);
        }
        for k in db().c.pets.keys() {
            s.pets.insert(*k, 9000);
        }
        s.pet = db().c.pets.keys().next().copied();
        s.stones = (0..40).collect();
    }
    for k in ["b_guard", "w_seven", "g_seven", "h_seven", "p_saddle"] {
        gs::equip(k.into());
    }
    gs::sync();
    rt::frames(3).await;
}
/// Знімки всіх вікон у пізній грі.
async fn looks() {
    late().await;
    game::lock(true);
    let only = std::env::var("LOOK").unwrap_or_default();
    let on = |k: &str| only.is_empty() || only.split(',').any(|q| q == k);
    if on("hud") || root().is_3d_disabled() { at(-20.0, 34.0, 0.4, "l_hud").await; }
    if on("army") { window(screens::army(), "l_army").await; }
    if on("kin") {
        // троє орків у строю будять рису народу, двом ельфам бракує третього
        let was = std::mem::replace(&mut gm().army, ["or_ogre", "or_wolves", "or_shamans", "el_dancers", "el_oaks"].iter().map(|q| Squad(Id::new(q), 3, 0, 0)).collect());
        window(screens::army(), "l_kin").await;
        gm().army = was;
    }
    if on("hire") { window(screens::recruit("Вербувальник Богдан Кремінь", &db().u.recruits_snow), "l_hire").await; }
    if on("compare") { window(async { let _ = screens::compare("d_queen".into()).await; }, "l_compare").await; }
    if on("gear") { window(screens::gear(), "l_gear").await; }
    if on("lore") {
        crate::views::ASKED.set(Some(crate::views::Shown { id: "swords".into(), n: 12, xp: 510, way: 0, foe: false }));
        window(screens::lore(), "l_lore").await;
    }
    if on("skills") { window(screens::skills(), "l_skills").await; }
    if on("annals") { window(crate::annals::open(0), "l_annals").await; }
    if on("medals") {
        for (i, m) in db().aw.medals.values().enumerate() {
            if let Some(n) = (i % 4).checked_sub(1) {
                gm().tally.insert(m.stat, m.steps[n]);
            }
        }
        window(crate::annals::open(1), "l_medals").await;
    }
    if on("feats") {
        for k in db().aw.feats.keys().step_by(3) {
            gm().feats.push(*k);
        }
        window(crate::annals::open(2), "l_feats").await;
    }
    if on("talk") {
        // розмова з картинками, повідомлення й спливна підказка разом
        gs::toast("Загін пішов у резерв");
        let mut p = PanelContainer::new_alloc();
        p.set_theme_type_variation("TooltipPanel");
        let mut l = Label::new_alloc();
        l.set_theme_type_variation("TooltipLabel");
        l.set_text("Книга магії\nЗакляття раз на раунд, у хід будь-якого твого загону.\nХоду не забирає.");
        p.add_child(&l);
        crate::game::ui_root().add_child(&p);
        p.set_position(v2(60.0, 220.0));
        let d = &db().gr.runes;
        let o: Vec<String> = ["blood", "oak", "spring"].iter().map(|k| format!("{}: {}", d[*k].name, d[*k].text)).chain(["Назад".to_string()]).collect();
        window(async move {
            let o: Vec<&str> = o.iter().map(|s| s.as_str()).collect();
            screens::talk_pics("Меч Сьомої застави: місце для руни", "Метал ще гарячий. Яку руну вибити? Вона діє, поки річ на тобі.", &o, &["ru_blood", "ru_oak", "ru_spring"].map(String::from)).await;
        }, "l_talk").await;
        kill(Some(p));
    }
    if on("dice") {
        rt::spawn(crate::dice::table_only());
        rt::sleep(2.6).await;
        snap("l_dice").await;
        press("Здатися").await;
        rt::sleep(6.0).await;
        while screens::busy() {
            rt::frames(3).await;
        }
    }
    if on("shop") { window(screens::shop("Оляна", "olana"), "l_shop").await; }
    if on("map") { window(screens::map(), "l_map").await; }
    if on("settings") {
        gs::cfg_mut().meter = true;
        rt::sleep(1.5).await;
        snap("l_meter").await; window(screens::settings(), "l_settings").await; }
    if on("find") {
        inp::set_pad(true);
        window(async { screens::find_in_bag("захист").await; }, "l_find").await;
    }
    if on("learn") {
        let t = db().m.skills.keys().copied().find(|t| gs::can_learn(t)).unwrap();
        window(async move { screens::sure_learn(t).await; }, "l_learn").await;
    }
    if on("outpost") { window(async { screens::outpost().await; }, "l_outpost").await; }
    if on("mates") { window(async { screens::mates().await; }, "l_mates").await; }
    if on("pets") { window(async { screens::pets().await; }, "l_pets").await; }
    if on("wardrobe") {
        for i in ["c_cape", "c_helm", "c_bell", "s_bone"] {
            crate::kit::give(i);
            crate::kit::toggle(i);
        }
        crate::kit::PIECES.iter().for_each(|p| { crate::kit::give(p.0); });
        window(async { screens::wardrobe(None).await; }, "l_wardrobe").await;
        for (n, i) in [("pup", "w_bone"), ("jay", "j_scarf"), ("chick", "k_tower"), ("horse", "s_bone"), ("horse2", "s_sky")] {
            let k = crate::kit::PIECES.iter().position(|p| p.0 == i).unwrap();
            rt::spawn(async { screens::wardrobe(None).await; });
            rt::sleep(0.4).await;
            let mut l = vec![];
            all_buttons(&screens::top().unwrap(), &mut l);
            // перші п'ять кнопок ведуть до розділів
            l[k + 5].grab_focus();
            rt::sleep(0.5).await;
            snap(&format!("wear_{n}")).await;
            l.last_mut().unwrap().emit_signal("pressed", &[]);
            rt::sleep(0.4).await;
        }
    }
    if on("choose") { window(async { screens::choose().await; }, "l_choose").await; }
    if on("first") { window(async { screens::first_army().await; }, "l_first").await; }
    if on("battle") {
        // найбільше, що буває в грі: своя дія, дві навички, клас і супутник
        for k in ["h_knife", "h_charge", "kwh2"].map(Id::new) {
            gm().skills.insert(k, 1);
        }
        game::show_hud(false);
        battle::start("farm".into(), None, 1.0, false);
        my_turn().await;
        rt::sleep(1.0).await;
        snap("l_troop").await;
        while !b().hero_turn() {
            battle::do_guard();
            rt::frames(2).await;
            my_turn().await;
        }
        godot_print!("LOOK дій героїні {}", gs::acts().len());
        snap("l_battle").await;
    }
}

/// Знімки постатей і речей для картинок умінь (art/skills.py): /tmp/snaps.json → /tmp/snaps/*.png.
async fn snaps() {
    let l: Vec<(String, String, String, f32, f32, f32, f32, f32)> = serde_json::from_str(&std::fs::read_to_string(out("snaps.json")).unwrap()).unwrap();
    let _ = std::fs::create_dir_all(out("snaps"));
    let mut vp = SubViewport::new_alloc();
    vp.set_size(Vector2i::new(512, 512));
    vp.set_use_own_world_3d(true);
    vp.set_msaa_3d(viewport::Msaa::MSAA_4X);
    vp.set_transparent_background(true);
    vp.set_update_mode(sub_viewport::UpdateMode::DISABLED);
    root().set_disable_3d(true);
    crate::game::host().add_child(&vp);
    let mut e = crate::faces::studio(&mut vp, Color::BLACK, true);
    e.set_background(environment::BgMode::CLEAR_COLOR);
    e.set_ambient_light_energy(0.7);
    let mut c = Camera3D::new_alloc();
    vp.add_child(&c);
    for (id, src, anim, t, yaw, cy, size, roll) in l {
        if std::path::Path::new(&out(&format!("snaps/{id}.png"))).exists() {
            continue;
        }
        let mut n = match src.split_once(':') {
            Some(("u", k)) => crate::art::figure(k, 0),
            Some(("h", k)) => {
                gs::start_as(k, "general");
                crate::hero::make_hero()
            }
            Some(("t", k)) => crate::art::merged(&crate::world::World::tower_parts(k.parse().unwrap(), 2, Some(1.0)), Color::WHITE).upcast(),
            Some(("p", k)) => crate::art::prop(k),
            Some((_, k)) => crate::art::weapon(k),
            None => crate::hero::make_horse(),
        };
        let mut o = node3();
        o.add_child(&n);
        vp.add_child(&o);
        let bare = src.starts_with("w:") || src.starts_with("p:");
        crate::trim::spread(&n);
        if !anim.is_empty() {
            crate::art::play(&n, &anim, 0.0, 1.0);
            if let Some(mut p) = crate::art::player_of(&n) {
                let len = p.get_current_animation_length();
                p.seek_ex(len * t as f64).update(true).done();
                p.pause();
            }
        }
        rt::frames(2).await;
        let b = crate::art::bounds(&n);
        let k = n.get_scale().y;
        let mut mid = v3(0.0, cy, 0.0);
        let mut s = size;
        if size == 0.0 {
            let long = b.size.x.max(b.size.y).max(b.size.z);
            mid = (b.position + b.size * 0.5) * k;
            s = if bare { long * k * 1.12 } else { b.size.y.max(b.size.x * 0.8).max(b.size.z * 0.75) * k * 1.12 };
        }
        n.set_position(-mid);
        let turn = if src.starts_with("w:") && b.size.z > b.size.x { yaw + 90.0 } else { yaw };
        n.rotate_y(0.0);
        let mut q = node3();
        o.remove_child(&n);
        q.add_child(&n);
        q.set_rotation_degrees(v3(0.0, turn, 0.0));
        o.add_child(&q);
        o.set_rotation_degrees(v3(0.0, 0.0, roll));
        c.set_orthogonal(s, 0.05, 40.0);
        c.look_at_from_position(v3(0.0, s * 0.12, 12.0), Vector3::ZERO);
        vp.set_update_mode(sub_viewport::UpdateMode::ALWAYS);
        rt::frames(3).await;
        vp.set_update_mode(sub_viewport::UpdateMode::DISABLED);
        if let Some(i) = vp.get_texture().and_then(|t| t.get_image()) {
            i.save_png(&out(&format!("snaps/{id}.png")));
        }
        godot_print!("SNAP {id}");
        o.queue_free();
        rt::frames(1).await;
        crate::beast::drop_all();
        crate::art::drop_cache();
    }
    vp.queue_free();
}
/// Друкує, скільки викликів і трикутників дає кожна модель у полі зору (без рівнів деталізації).
fn cost() {
    let cam = root().get_camera_3d().unwrap();
    let planes = cam.get_frustum();
    let eye = cam.get_global_position();
    let mut m: std::collections::HashMap<String, [i64; 5]> = Default::default();
    let mut todo: Vec<Gd<Node>> = root().get_children().iter_shared().collect();
    while let Some(n) = todo.pop() {
        todo.extend(n.get_children().iter_shared());
        let Ok(i) = n.clone().try_cast::<GeometryInstance3D>() else { continue };
        if !i.is_visible_in_tree() {
            continue;
        }
        let (mesh, k) = if let Ok(q) = n.clone().try_cast::<MultiMeshInstance3D>() {
            let Some(mm) = q.get_multimesh() else { continue };
            (mm.get_mesh(), mm.get_instance_count() as i64)
        } else if let Ok(q) = n.clone().try_cast::<MeshInstance3D>() {
            (q.get_mesh(), 1)
        } else {
            continue;
        };
        let Some(mesh) = mesh else { continue };
        let b = i.get_global_transform() * i.get_aabb();
        let c = b.center();
        let d = c.distance_to(eye);
        let r = b.size.length() * 0.5;
        let end = i.get_visibility_range_end();
        if planes.iter_shared().any(|p| p.distance_to(c) > r) || (end > 0.0 && d > end) || d < i.get_visibility_range_begin() {
            continue;
        }
        let over = i.get_material_overlay().is_some();
        let sh = i.get_cast_shadows_setting() != geometry_instance_3d::ShadowCastingSetting::OFF;
        for s in 0..mesh.get_surface_count() {
            let mt = mesh.surface_get_material(s);
            let nm = mt.as_ref().map_or("-".into(), |q| if let Ok(q) = q.clone().try_cast::<ShaderMaterial>() { q.get_shader().map_or("?".into(), |x| x.get_path().to_string().rsplit('/').next().unwrap().to_string()) } else { q.get_name().to_string() });
            let a = mesh.surface_get_arrays(s);
            let idx = a.at(12).try_to::<PackedInt32Array>().map_or(0, |x| x.len()) as i64;
            let v = a.at(0).try_to::<PackedVector3Array>().map_or(0, |x| x.len()) as i64;
            let t = if idx > 0 { idx / 3 } else { v / 3 };
            // безіменні деталі підписуємо їхнім місцем у дереві: чиї вони
            if nm.is_empty() && mesh.get_class() == "BoxMesh" && std::env::var("BOXES").is_ok() {
                let q = mesh.clone().cast::<BoxMesh>();
                godot_print!("BOX {:?} {:?} {:?}", q.get_size(), c, i.get_parent().map(|p| p.get_children().len()));
            }
            let nm = if nm.is_empty() {
                let mut up = n.clone();
                let mut path = mesh.get_class().to_string();
                for _ in 0..4 {
                    let Some(q) = up.get_parent() else { break };
                    path = format!("{}:{}/{path}", q.get_name(), q.get_child_count());
                    up = q;
                }
                path.chars().filter(|c| !c.is_ascii_digit() || *c == '3').collect::<String>()
            } else {
                nm
            };
            let e = m.entry(format!("{}|{}{}", n.get_class(), nm, if over { "|СНІГ" } else { "" })).or_default();
            e[0] += 1;
            e[1] += t * k;
            e[2] += over as i64;
            e[3] += sh as i64;
            e[4] += k;
        }
    }
    let mut l: Vec<_> = m.into_iter().collect();
    l.sort_by_key(|q| -(q.1[1] * (1 + q.1[2].min(1))));
    l.sort_by_key(|q| -(q.1[0] * 1000 + q.1[1] / 4));
    for (k, v) in l.iter().take(40) {
        godot_print!("COST {k}: викликів {} трикутників {} шар снігу {} тінь {} штук {}", v[0], v[1], v[2], v[3], v[4]);
    }
    let sum = |i: usize| l.iter().map(|q| q.1[i]).sum::<i64>();
    godot_print!("COST рівні деталізації будівель: {} мс", crate::art::LODS.get());
    godot_print!("COST разом: викликів {} + снігу {}, трикутників {}", sum(0), sum(2), sum(1));
}

/// Шукає вільні сухі місця для нових мешканців, слідів і шкіл. Друкує рядки «PLACE назва x z».
async fn place() {
    for l in ["home", "city", "crypt", "snow", "bog", "sand"] {
        if g().land != l {
            go_land(Id::new(l).s()).await;
        }
        rt::frames(3).await;
        let mut want: Vec<(String, f32, f32, f32)> = vec![];
        for d in db().side.iter().filter(|d| d.land == l && d.id.starts_with("e_")) {
            want.push((d.id.to_string(), d.x, d.z, 0.9));
            want.extend(d.spots.iter().enumerate().map(|(k, s)| (format!("{}_{k}", d.id), s.x, s.z, 0.9)));
        }
        want.extend(w().def.pois.iter().filter(|p| p.kind == "school").map(|p| (format!("school_{l}"), p.x, p.z, 5.4)));
        let x = w();
        let mut took: Vec<(f32, f32)> = vec![];
        for (n, a, b, r) in want {
            let own = |q: &[f32; 3]| dist2(q[0], q[1], a, b) < r + 0.8 && r > 2.0 || dist2(q[0], q[1], a, b) < 0.6;
            let ok = |x0: f32, z0: f32| {
                let ys: Vec<f32> = (0..8).map(|k| k as f32 * TAU / 8.0).map(|t| on(x0 + t.cos() * r, z0 + t.sin() * r).y).collect();
                let y = on(x0, z0).y;
                (y > 0.8 || l == "crypt") && ys.iter().all(|v| (v - y).abs() < 0.35 + r * 0.12)
                    && x.blockers.iter().filter(|q| !own(q)).all(|q| dist2(q[0], q[1], x0, z0) > q[2] + r + 0.7)
                    && x.sites.values().all(|s| dist2(s.pos.x, s.pos.z, x0, z0) > if l == "crypt" { 13.0 } else { 19.0 })
                    && x.def.boxes.iter().all(|q| dist2(q.x, q.z, x0, z0) > r + 3.0)
                    && x.def.finds.iter().all(|q| dist2(q.x, q.z, x0, z0) > r + 1.5)
                    && x.uses.iter().filter(|u| dist2(u.pos.x, u.pos.z, a, b) > 2.5).all(|u| dist2(u.pos.x, u.pos.z, x0, z0) > r + 2.5)
                    && took.iter().all(|q| dist2(q.0, q.1, x0, z0) > r + 3.0)
            };
            let hit = (0..6000).map(|q| (q as f32 * 2.4, 0.45 * (q as f32).sqrt())).map(|(t, d)| (a + d * t.cos(), b + d * t.sin())).find(|q| ok(q.0, q.1));
            if let Some(q) = hit {
                took.push(q);
                godot_print!("PLACE {n} {:.1} {:.1} зсув {:.0}", q.0, q.1, dist2(q.0, q.1, a, b));
            } else {
                godot_print!("NOPLACE {n} {a:.0} {b:.0}");
            }
        }
    }
}
/// Коротка перевірка складності: типове військо свого рівня проти ключових боїв, автобоєм. Друкує «FAIR …».
async fn fair() {
    rt::spawn(clicker());
    game::show_hud(false);
    let only = std::env::var("FAIR").unwrap_or_default();
    let l: [(&str, &str, i32, i32); 22] = [
        ("home", "r_home9", 1, 0), ("home", "farm", 3, 4), ("home", "bridge", 6, 12), ("home", "r_home7", 6, 12), ("home", "x_watch", 9, 22), ("home", "fort", 9, 22), ("home", "hunt_fang", 7, 14),
        ("city", "r_city5", 11, 34), ("city", "c_stairs", 13, 46), ("city", "c_lady", 16, 62), ("city", "r_city13", 17, 66),
        ("snow", "r_snow6", 16, 66), ("snow", "s_lake", 18, 80), ("snow", "s_throne", 21, 98), ("snow", "r_snow5", 22, 100),
        ("bog", "r_bog5", 21, 100), ("bog", "b_nest", 23, 120), ("bog", "b_heart", 25, 138),
        ("sand", "r_sand2", 25, 150), ("sand", "d_glass", 27, 170), ("sand", "d_queen", 30, 200), ("sand", "reg_sand3", 31, 215),
    ];
    for (land, id, level, extra) in l.into_iter().filter(|q| only.is_empty() || q.0 == only) {
        gs::start_as("yaryna", "general");
        if g().land != land {
            go_land(Id::new(land).s()).await;
        }
        {
            let mut s = gm();
            s.level = level;
            s.lead = 80 + 8 * (level - 1) + extra;
            let (a, h, k) = gs::points_at(level);
            (s.points, s.hpoints, s.kpoints) = (a, h, k);
            s.extra.insert("atk".into(), level / 8);
            s.extra.insert("def".into(), level / 8);
            s.extra.insert("hp".into(), level * 5);
            for q in &db().gr.gifts {
                if q.level <= level {
                    s.gifts.insert(Id::new(&q.level.to_string()), 2);
                }
            }
            if level > 12 {
                s.spells.insert("bolt".into(), 2);
                s.spells.insert("fire".into(), 2);
            }
        }
        for _ in 0..9 {
            for t in db().m.skills.keys() {
                gs::learn(*t);
            }
        }
        gs::sync();
        let u = &db().u;
        let pool: Vec<Id> = match land {
            "home" => u.recruits.iter().chain(&u.recruits_camp).copied().collect(),
            "city" => u.recruits_city.iter().chain(&u.recruits_camp).copied().collect(),
            "snow" => u.recruits_snow.iter().chain(&u.recruits_camp).copied().collect(),
            "bog" => u.recruits_bog.clone(),
            _ => u.recruits_sand.clone(),
        };
        // не найсильніше можливе військо, а те, що стоїть перед очима: найсильніші загони рангів, які вже по лідерству
        let mut c: Vec<(f32, Id, i32)> = pool.iter().filter(|i| db::unit(i).tier < 5 && db::unit(i).only.is_none_or(|h| h == "yaryna")).map(|i| (*i, (gs::stat("lead") / 5 / gs::need(i)).min(db::most(i)))).filter(|q| q.1 > 0).map(|(i, n)| (db::power(&i, n), i, n)).collect();
        c.sort_by(|a, b| b.0.total_cmp(&a.0));
        c.dedup_by_key(|q| q.1);
        c.truncate(if level < 3 { 3 } else { 5 });
        gm().army = c.iter().map(|q| Squad(q.1, q.2, if level > 8 { 100 } else { 0 }, 0)).collect();
        let (mine, theirs) = (gs::power(), db::battle(id).might(1));
        let word = db::rating(mine, theirs).0;
        let mut out = vec![];
        for _ in 0..3 {
            let all: i32 = g().army.iter().map(|q| q.1).sum();
            battle::start(id.into(), None, 20.0, true);
            let r = battle::outcome().await;
            out.push(format!("{} р{} лиш {}%", if r.win { "ПЕРЕМОГА" } else { "поразка" }, r.rounds, r.left.iter().map(|q| q.1).sum::<i32>() * 100 / all.max(1)));
            battle::close();
        }
        godot_print!("FAIR {id} рів {level} лід {} {word} {:.2}: {}", gs::stat("lead"), theirs / mine, out.join(" | "));
    }
}
/// Знімки нового у 2.12: школа, вікно школи, дар присяги, написи над ворогами, новий мешканець.
/// Спільне лідерство: межа, знижки вмінь і зайві в резерв.
fn lead() {
    gs::start_as("ustyna", "scout");
    let all = gs::stat("lead");
    army(&[("archers", 10)]);
    gm().reserve = vec![Squad("swords".into(), 10, 0, 0)];
    let one = db::unit("archers").lead;
    assert!(gs::need("archers") == one && gs::used() == one * 10 && gs::cap("swords") == ((all - gs::used()) / db::unit("swords").lead).min(10));
    let fits = gs::cap("swords");
    assert!(gs::from_reserve(0) && g().army[1].1 == fits && gs::used() <= all, "у стрій стало {:?}", g().army);
    gm().skills.insert("uh_kin".into(), 3);
    assert!(gs::need("archers") < one && gs::need("swords") == db::unit("swords").lead);
    let was = gs::used();
    gm().skills.insert("d_elite".into(), 3);
    assert!(gs::used() < was);
    // вміння забуто: зайві йдуть у резерв, а не зникають
    army(&[("archers", 10), ("swords", 10), ("wolves", 10)]);
    gm().reserve.clear();
    gs::refit();
    let n: i32 = g().army.iter().chain(&g().reserve).map(|q| q.1).sum();
    assert!(gs::used() <= all && n == 30, "{:?} {:?}", g().army, g().reserve);
    assert!(gs::few());
    // усі вміння кожного героя вивчаються до 30 рівня
    for h in ["yaryna", "ustyna", "zlata", "rohneda"] {
        for c in db().m.classes.keys() {
            gs::start_as(h, c);
            let (a, b, k) = gs::points_at(30);
            (gm().level, gm().points, gm().hpoints, gm().kpoints) = (30, a, b, k);
            for _ in 0..12 {
                for t in db().m.skills.keys() {
                    gs::learn(*t);
                }
            }
            let mine = |d: &db::Skill| d.hero.is_none_or(|q| q == *h) && d.class.is_none_or(|q| q == *c);
            let miss: Vec<_> = db().m.skills.iter().filter(|(i, d)| mine(d) && gs::rank_of(i) < d.vals.len()).map(|q| *q.0).collect();
            assert!(miss.is_empty(), "{h} {c}: не вивчити {miss:?}");
        }
    }
    godot_print!("LEAD ok, запас {all}, вмінь {}", db().m.skills.len());
}
/// Бої з метою: вистояти, вберегти, зупинити обряд, здолати ватажка. Перемога й поразка справді залежать від мети.
async fn goals() {
    let l: Vec<Id> = db().battles.iter().filter(|(k, b)| b.goal.is_some() && ["home", "city", "snow", "bog", "sand", "crypt"].iter().any(|l| db().lands[*l].sites.iter().any(|s| s.id == **k))).map(|q| *q.0).collect();
    assert!(l.len() >= 8);
    // без вступних розмов про нову землю
    {
        let mut s = gm();
        (s.stage, s.city, s.snow, s.bog, s.sand) = (4, 6, 6, 6, 6);
    }
    for id in l {
        let q = db::battle(&id).goal.as_ref().unwrap();
        let land = db().lands.iter().find(|(_, l)| l.sites.iter().any(|s| s.id == id)).map(|q| *q.0).expect("місце бою");
        if g().land != land {
            go_land(land.s()).await;
        }
        for easy in [true, false] {
            {
                let mut s = gm();
                s.level = if easy { 20 } else { 1 };
                s.lead = 400;
            }
            gs::sync();
            army(&if easy { vec![("yetis", 6), ("bronze_guards", 6), ("knights", 9), ("molfars", 9)] } else { vec![("reapers", 1)] });
            battle::start(id, None, 20.0, true);
            let r = battle::outcome().await;
            let t = b().task();
            battle::close();
            godot_print!("GOAL {id} {} сильні {easy}: {} за {} р., {t}", q.kind, r.win, r.rounds);
            if q.kind == "hold" && r.win {
                assert!(r.rounds <= q.n + 1);
            }
            assert!(easy || !r.win, "{id}: виграли без війська");
        }
    }
}
async fn news() {
    gm().gems = 23;
    gm().gold = 5200;
    let s = w().def.pois.iter().find(|p| p.kind == "school").map(|p| (p.x, p.z)).unwrap();
    at(s.0 + 3.0, s.1 + 11.0, 0.25, "n_school").await;
    godot_print!("news: школа");
    window(screens::school("Відунка Мирослава"), "n_window").await;
    godot_print!("news: дар");
    gm().level = 5;
    rt::spawn(screens::level_up());
    rt::sleep(0.6).await;
    shut_top();
    rt::sleep(0.6).await;
    snap("n_gift").await;
    godot_print!("news: обрати");
    // дар не закрити, лише обрати; далі відкривається дерево вмінь, його закриваємо
    btn(JoyButton::A).await;
    while screens::busy() {
        shut_top();
        rt::frames(3).await;
    }
    for (id, n) in [("r_home9", "n_easy"), ("a_home", "n_hard")] {
        let p = w().sites[&Id::new(id)].pos;
        at(p.x + 4.0, p.z + 27.0, 0.12, n).await;
    }
    let d = db().side.iter().find(|d| d.id == "e_core").unwrap();
    at(d.x + 2.0, d.z + 7.0, 0.2, "n_core").await;
    gs::gain("x_core".into());
    gs::gain("t_miller".into());
    window(screens::gear(), "n_gear").await;
    window(screens::map(), "n_map").await;
    window(screens::army(), "n_army").await;
    window(screens::skills(), "n_skills").await;
    window(async { screens::recruit("Вербувальник Богдан Кремінь", &db().u.recruits).await }, "n_hire").await;
}

// ---------- велика історія ----------
fn tale_data() {
    let e = crate::tale::faults();
    for q in &e {
        godot_print!("TALE {q}");
    }
    let t = &db().tale;
    let steps: usize = t.lands.values().chain(t.finale.values()).map(|l| l.steps.len()).sum::<usize>() + t.last.steps.len();
    let side = db().side.len();
    godot_print!("TALE кроків {steps}, побічних завдань {side}, помилок {}", e.len());
    // порядок земель: відкривається рівно одна наступна
    let was = g().clone();
    for (i, l) in crate::tale::ORDER.iter().enumerate() {
        assert!(!db().lands.contains_key(*l) || crate::tale::open(l), "{l} не відкрилася");
        if let Some(n) = crate::tale::ORDER.get(i + 1) {
            assert!(!crate::tale::open(n), "{n} відкрита зарано");
        }
        pass_land(l);
        assert!(crate::tale::done(l), "{l} не вважається пройденою");
    }
    *gm() = was;
    assert!(e.is_empty(), "велика історія: {} помилок", e.len());
}
/// Вважає землю пройденою.
fn pass_land(l: &str) {
    let mut s = gm();
    match l {
        "home" => s.stage = 4,
        "city" => s.city = 6,
        "snow" => s.snow = 6,
        "bog" => s.bog = 6,
        "sand" => s.sand = 6,
        _ => {}
    }
    s.tale.insert(Id::new(l), db().tale.lands[l].steps.len() as i32);
}
/// Усі землі вже вітали героїню: перевірка не чекає на вступну розмову, а історія стоїть на першому кроці.
fn greeted() {
    let mut s = gm();
    crate::tale::ORDER.iter().for_each(|l| {
        s.tale.entry(Id::new(l)).or_insert(0);
    });
}
fn picked_lands() -> Vec<&'static str> {
    let only = std::env::var("L").unwrap_or_default();
    crate::tale::ORDER.into_iter().filter(|l| db().lands.contains_key(*l) && (only.is_empty() || only.split(',').any(|q| q == *l))).collect()
}
/// Чи можна дійти до кожної людини, знахідки й цілі тоді, коли до них доходить історія. `FIX земля ...` друкує, що треба пересунути.
async fn tale_spots() {
    let mut bad = 0;
    for l in picked_lands() {
        {
            // землю вже бачено: перших слів ніхто тут не прогортає
            let mut s = gm();
            (s.city, s.snow, s.bog, s.sand) = (1, 1, 1, 1);
            s.tale.insert(Id::new(l), 0);
        }
        go_land(l).await;
        let Some(q) = w().def.wild.as_ref() else { continue };
        // у Вільшанку приходять дорогою з півдня
        let from = if l == "home" { [0.0, 86.0] } else { q.gate_in };
        let open = || w().t.decks.iter().for_each(|d| d.open.set(d.need.is_none_or(|b| gs::won(&b))));
        open();
        let mut walk = crate::wild::Walk::new(&w(), from);
        let steps = &db().tale.lands[l].steps;
        let places = crate::tale::places(l);
        let mut seen = vec![];
        let mut look = |walk: &crate::wild::Walk, n: &str, bad: &mut i32| {
            let Some((_, x, z)) = places.iter().find(|q| q.0 == n) else { return };
            if seen.contains(&n.to_string()) {
                return;
            }
            seen.push(n.to_string());
            if walk.hits(*x, *z, 2.6) {
                return;
            }
            *bad += 1;
            let wall: Vec<String> = w().blockers.iter().filter(|q| dist2(q[0], q[1], *x, *z) < q[2] + 4.0).map(|q| format!("{:.1},{:.1} r{:.1}", q[0], q[1], q[2])).collect();
            let far = (3..30).find(|r| walk.hits(*x, *z, *r as f32));
            godot_print!("WHY {l} {n}: найближча стежка за {far:?} м, висота {:.1}, схил {:.2}, край {:.1}, перешкоди {wall:?}", w().t.height(*x, *z), w().t.normal(*x, *z).y, w().t.open(*x, *z));
            // найближче досяжне й вільне місце
            let q = (1..6000).map(|k| (k as f32 * 2.4, 1.1 * (k as f32).sqrt())).map(|(a, r)| (x + r * a.cos(), z + r * a.sin())).find(|q| {
                walk.hits(q.0, q.1, 1.2) && w().def.sites.iter().all(|s| dist2(s.x, s.z, q.0, q.1) > 17.5) && w().uses.iter().all(|u| dist2(u.pos.x, u.pos.z, q.0, q.1) > 4.0)
            });
            match q {
                Some(q) => godot_print!("FIX {l} {n} {:.1} {:.1} (було {x:.0},{z:.0})", q.0, q.1),
                None => godot_print!("LOST {l} {n} {x:.1},{z:.1}"),
            }
        };
        for (i, s) in steps.iter().enumerate() {
            match s.kind {
                crate::tale::Kind::Talk => look(&walk, &format!("npc:{}", crate::tale::foe_of(s)), &mut bad),
                crate::tale::Kind::Battle => {
                    let id = crate::tale::foe_of(s);
                    let p = w().def.sites.iter().find(|q| q.id == id).map(|q| (q.x, q.z));
                    if let Some((x, z)) = p
                        && !walk.hits(x, z, 14.0)
                    {
                        bad += 1;
                        godot_print!("BLOCK {l} крок {i} бій {id}: туди ще не дійти");
                    }
                    gm().won.push(id);
                    // чи відчинив цей бій якусь дорогу
                    if q.decks.iter().any(|d| d.need == Some(id)) || q.seals.iter().any(|s| s.need == id) {
                        open();
                        walk = crate::wild::Walk::new(&w(), from);
                    }
                }
                _ => {
                    look(&walk, &format!("step:{}", s.id), &mut bad);
                    for k in 0..s.n.len() {
                        look(&walk, &format!("step:{}:{k}", s.id), &mut bad);
                    }
                }
            }
        }
        for n in &places {
            look(&walk, &n.0, &mut bad);
        }
        godot_print!("SPOTS {l}: місць {}, лихих разом {bad}", places.len());
    }
    assert!(bad == 0, "історія: {bad} місць, куди не дійти");
}
/// Проходить головну історію вибраних земель (L=salt,pale; L=fin лише фінал) від першого кроку до останнього.
async fn tale_play() {
    let only = std::env::var("L").unwrap_or("salt".into());
    strong();
    for l in only.split(',') {
        if l == "fin" {
            crate::tale::ORDER.iter().for_each(|l| pass_land(l));
            gm().dawn = 1;
            for f in crate::tale::TURNED.into_iter().chain(["home"]) {
                go_land(f).await;
                steps_of(f).await;
            }
            assert!(g().dawn == 2, "кінець не настав");
            continue;
        }
        let l = Id::new(l).s();
        let i = crate::tale::ORDER.iter().position(|q| *q == l).expect("немає такої землі");
        crate::tale::ORDER[..i].iter().for_each(|q| pass_land(q));
        match l {
            "home" => gm().stage = 4,
            "city" => gm().city = 6,
            "snow" => gm().snow = 6,
            "bog" => gm().bog = 6,
            "sand" => gm().sand = 6,
            _ => {}
        }
        go_land(l).await;
        steps_of(l).await;
        assert!(crate::tale::done(l), "{l} не пройдено");
        if let Some(n) = crate::tale::next(l) {
            assert!(crate::tale::open(n), "{n} не відкрилася");
        }
    }
    saves();
}
async fn steps_of(l: &str) {
    let mut last = (Id::new(""), 99);
    let mut same = 0;
    while let Some((key, i, s)) = crate::tale::now().filter(|_| g().land == l) {
        same = if last == (key, i) { same + 1 } else { 0 };
        assert!(same < 4, "історія застрягла: {key} крок {i} «{}»", s.goal);
        last = (key, i);
        let goals = crate::tale::goals(&w()).len();
        godot_print!("STEP {key} {i} {:?} «{}» позначок {goals}, у грі {}", s.kind, s.goal, crate::tale::quest().map_or(String::new(), |q| q.1));
        assert!(goals > 0 || same > 0, "{key} крок {i}: компас мовчить");
        match s.kind {
            crate::tale::Kind::Talk => {
                let k = crate::tale::npc_of(s).expect("людини немає на землі");
                go(|a| matches!(a, Act::Tale(n) if *n == k) || crate::tale::stand_in(a) == Some(k)).await;
            }
            crate::tale::Kind::Gather => {
                let l: Vec<Use> = w().uses.iter().filter(|u| matches!(u.act, Act::Pick(_))).cloned().collect();
                assert!(!l.is_empty(), "нічого збирати");
                for u in l {
                    story::interact(u).await;
                }
            }
            crate::tale::Kind::Reach => {
                let q = crate::tale::goals(&w())[0].pos;
                pm().place(on(q.x, q.z) + v3(0.0, 0.3, 0.0));
                assert!(crate::tale::arrived(p().pos()), "місце не спрацювало");
                crate::tale::reach().await;
            }
            crate::tale::Kind::Battle => {
                let id = crate::tale::foe_of(s);
                assert!(w().sites.contains_key(&id), "бою {id} немає на землі");
                let at = w().sites[&id].pos + v3(0.0, 0.3, 5.0);
                pm().place(at);
                gs::heal();
                battle::FEEBLE.set(true);
                story::enter(id).await;
                battle::FEEBLE.set(false);
                assert!(gs::won(&id), "бій {id} не пройдено");
            }
        }
    }
}
/// Знімки: розмова з камерою, «Новий загін!», вікно найму з наступним загоном, темна картка.
async fn tale_look() {
    pass_land("home");
    gm().stage = 4;
    // перші слова землі чекали б на гравця: їх тут ніхто не прогортає
    gm().tale.insert("salt".into(), 0);
    go_land("salt").await;
    let u = w().uses.iter().find(|u| matches!(u.act, Act::Tale(0))).cloned().unwrap();
    pm().place(u.pos + v3(0.0, 0.3, 2.4));
    rt::frames(20).await;
    rt::spawn(story::interact(u));
    rt::sleep(1.2).await;
    snap("tale_talk").await;
    draw(false);
    shut_top();
    rt::sleep(1.0).await;
    snap("tale_hero").await;
    draw(false);
    let t0 = std::time::Instant::now();
    while screens::busy() && t0.elapsed().as_secs() < 60 {
        shut_top();
        rt::frames(4).await;
    }
    window(screens::new_unit("archers".into()), "tale_unit").await;
    window(screens::recruit("Табір: військо", crate::tale::market("salt")), "tale_hire").await;
    window(screens::dark("Дев'яносто третій удар. Перший, що дзвонить по живих."), "tale_dark").await;
}

/// Бій двох військ без героя; з боку 0 і з боку 1 ті самі картки.
fn clash(a: &[(Id, i32)], z: &[(Id, i32)], fast: f32) {
    let map = ["  .......", "  ........", " .........", " ..........", "....r......", ".......t...", "...r.......", "...........", "..........", "..........", "........."];
    let v = serde_json::json!({"name": "Проба рас", "intro": "", "enemies": z, "army": a, "gold": 0, "xp": 0, "drill": true, "map": map});
    let d: db::BattleDef = serde_json::from_value(v).unwrap();
    battle::start_as("fort".into(), Box::leak(Box::new(d)), None, fast, true);
    let mut x = bm();
    x.alone();
    x.unite();
}
/// Раси: кожен новий загін ходить, б'є й уживає силу; народи рівної сили перемагають один одного однаково часто.
/// RACE=el,un — лише ці раси; FIGHTS=10 — боїв на пару.
async fn races() {
    FAST.set(20.0);
    gs::start_as("zlata", "general");
    let only = std::env::var("RACE").unwrap_or_default();
    let keep = |r: &str| only.is_empty() || only.split(',').any(|q| q == r);
    // SKIP=1 — лише бої між расами
    let skip = std::env::var("SKIP").is_ok();
    let all: Vec<Id> = db().u.races.keys().copied().filter(|r| keep(r)).collect();
    let folk = |r: Id| -> Vec<Id> { db().u.units.iter().filter(|(_, u)| u.race == Some(r) && !u.ways.is_empty()).map(|q| *q.0).collect() };
    let mut n = 0;
    for r in &all {
        let l = folk(*r);
        assert!(l.len() == 10, "{r}: загонів {}", l.len());
        for t in 1..=5 {
            assert!(l.iter().filter(|i| db::unit(i).tier == t).count() == 2, "{r}: ранг {t}");
        }
        for id in l {
            let u = db::unit(&id);
            assert!(u.ways.len() == 2 && db::about(&id).is_some() && db::abil(&id).is_some(), "{id}: бракує опису");
            if !skip {
                force(id).await;
            }
            n += 1;
        }
    }
    godot_print!("RACES загонів перевірено {n}");
    battle::BARE.set(true);
    let runs: i32 = std::env::var("FIGHTS").ok().and_then(|v| v.parse().ok()).unwrap_or(6);
    let mut score: std::collections::HashMap<Id, (i32, i32)> = Default::default();
    let mut far = vec![];
    for (i, a) in all.iter().enumerate() {
        for z in &all[i + 1..] {
            let mut row = vec![];
            for (k, l) in [("молодші", vec![[1, 1, 2, 2, 3], [1, 2, 2, 3, 3]]), ("середні", vec![[2, 2, 3, 3, 4], [2, 3, 3, 4, 4], [1, 2, 3, 4, 4]]), ("старші", vec![[3, 3, 4, 4, 5], [3, 4, 4, 5, 5], [1, 2, 3, 4, 5]])] {
                // обидва війська мають ті самі ранги й стільки ж воїнів, а хто саме стане, вирішує жереб
                let team = |r: Id, tiers: &[i32; 5]| -> Vec<(Id, i32)> {
                    let l = folk(r);
                    let mut out: Vec<(Id, i32)> = vec![];
                    for t in tiers {
                        let pair: Vec<Id> = l.iter().copied().filter(|i| db::unit(i).tier == *t && out.iter().all(|q| q.0 != *i)).collect();
                        out.push((pick(&pair), [0, 9, 7, 5, 3, 1][*t as usize]));
                    }
                    out
                };
                let mut won = 0;
                for q in 0..runs {
                    let (x, y) = if q % 2 == 0 { (a, z) } else { (z, a) };
                    let tiers = pick(&l);
                    clash(&team(*x, &tiers), &team(*y, &tiers), 20.0);
                    let o = battle::outcome().await;
                    battle::close();
                    won += (o.win == (q % 2 == 0)) as i32;
                }
                for (r, w) in [(a, won), (z, runs - won)] {
                    let e = score.entry(*r).or_default();
                    (e.0, e.1) = (e.0 + w, e.1 + runs);
                }
                row.push(format!("{k} {won}/{runs}"));
                rt::frames(2).await;
            }
            godot_print!("RACES {a} проти {z}: {}", row.join(", "));
        }
    }
    for r in &all {
        let (w, t) = score.get(r).copied().unwrap_or((0, 0));
        if t > 0 {
            let k = w * 100 / t;
            godot_print!("RACES {r}: перемог {k}%");
            if !(35..=65).contains(&k) {
                far.push(format!("{r} {k}%"));
            }
        }
    }
    assert!(far.is_empty(), "раси нерівні: {far:?}");
}
/// Два народи в строю: RACE=el-dk TIERS=12345 SET=0; знімок s_line_<а>_<б><набір>.jpg.
async fn line() {
    gs::start_as("zlata", "general");
    let p = std::env::var("RACE").unwrap_or("el-dk".into());
    let t = std::env::var("TIERS").unwrap_or("12345".into());
    let k: usize = std::env::var("SET").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    let (x, z) = p.split_once('-').unwrap();
    let team = |r: &str| -> Vec<(Id, i32)> {
        let mut out: Vec<(Id, i32)> = vec![];
        for c in t.chars() {
            let l: Vec<Id> = db().u.units.iter().filter(|(i, u)| u.race.is_some_and(|q| q == r) && !u.ways.is_empty() && u.tier == c as i32 - 48 && out.iter().all(|o| o.0 != **i)).map(|q| *q.0).collect();
            // SET=1: інші загони того самого рангу
            out.push((l[k % l.len()], [0, 9, 7, 5, 3, 1][c as usize - 48]));
        }
        out
    };
    clash(&team(x), &team(z), 1.0);
    bm().auto = false;
    my_turn().await;
    rt::sleep(0.6).await;
    snap(&format!("line_{x}_{z}{k}")).await;
}
/// Один загін: крок, удар, постріл, особлива сила й бій до кінця.
async fn force(id: Id) {
    let u = db::unit(&id);
    let most = db::most(&id);
    let kin: Vec<(Id, i32)> = db().u.units.iter().filter(|(k, v)| v.race == u.race && !v.ways.is_empty() && **k != id && v.tier <= 2).map(|q| (*q.0, 5)).take(2).collect();
    let mut mine = vec![(id, most)];
    mine.extend(kin);
    clash(&mine, &[("knights".into(), 9), ("archers".into(), 9), ("swords".into(), 10)], 20.0);
    {
        let mut x = bm();
        x.auto = false;
    }
    my_turn().await;
    let a = db::abil(&id).unwrap();
    if a.kind != db::Kind::Passive {
        let (s, t, was) = {
            let mut x = bm();
            let s = x.stacks.iter().position(|s| s.id == id && s.side == 0).unwrap();
            let foe = x.stacks.iter().position(|s| s.id == "swords").unwrap();
            let pal = x.stacks.iter().rposition(|s| s.side == 0).unwrap();
            if a.id == "renew" || a.id == "root" {
                x.stacks[s].top = 1;
            }
            if a.kind == db::Kind::Ally {
                let q = &mut x.stacks[pal];
                (q.n, q.top, q.poison) = (2, 1, (3, 2));
            }
            if a.id == "raise" {
                x.fell_now(pal);
            }
            if a.id == "embezzle" {
                x.stacks[foe].fury = (30, 3);
            }
            if a.id == "beckon" {
                (x.stacks[pal].slow, x.stacks[pal].curse) = (true, (20, 3));
            }
            // стати поруч, щоб сила дістала
            let who = if a.id == "steam" { foe } else { pal };
            if ["steam", "beckon"].contains(&a.id.s()) && who != s {
                let c = x.stacks[who].cell;
                let near = x.near(x.stacks[s].cell).find(|c| x.vacant(*c)).unwrap_or(c);
                x.stacks[who].cell = near;
            }
            let t = match a.kind {
                db::Kind::Enemy => foe,
                db::Kind::Ally => pal,
                _ => s,
            };
            (s, t, (x.stacks[t].total(), x.stacks[s].total(), x.stacks.len(), x.stacks[foe].total()))
        };
        if a.id == "carry" {
            let c = { let x = b(); (0..x.cells.len() as i32).filter(|c| x.vacant(*c) && battle::dist(*c, x.stacks[t].cell) <= 4).max_by_key(|c| battle::dist(*c, x.stacks[t].cell)).unwrap() };
            battle::carry_test(s, t, c).await;
            assert!(b().stacks[t].cell == c, "{id}: не перенесли");
        } else {
            battle::abil_test(s, t).await;
        }
        let x = b();
        let (q, me) = (&x.stacks[t], &x.stacks[s]);
        let foe = x.stacks.iter().find(|s| s.id == "swords").unwrap();
        let ok = match a.id.s() {
            "mend" | "lift" | "mug" => q.total() > was.0,
            "owl" => me.u.is("fly") && me.plus.form,
            "root" => me.plus.root > 0 && me.total() > was.1,
            "renew" => me.total() > was.1,
            "steam" => foe.total() < was.3,
            "duel" => q.n == 0 || q.plus.duel.is_some(),
            "cocoon" => q.plus.cocoon > 0,
            "sleep" => q.plus.asleep > 0,
            "clock" => q.plus.clock > 0,
            "hunt" => me.plus.prey == Some(t),
            "net" => q.n == 0 || q.plus.net > 0,
            "maze" => q.n == 0 || q.frozen,
            "rune" | "contract" => q.fury.0 > 0,
            "aegis" => q.plus.aegis,
            "embezzle" => foe.fury.0 == 0 && me.fury.0 >= 30,
            "murk" | "dazzle" => x.stacks.iter().any(|s| s.id == "archers" && s.plus.blind > 0),
            "ancestor" | "rift" => x.stacks.len() > was.2,
            "raise" => x.stacks.iter().rfind(|s| s.side == 0).is_some_and(|s| s.n > 0),
            "wail" | "carry" => true,
            "beckon" => me.wind.0 > 0 && x.stacks.iter().filter(|s| s.side == 0 && s.n > 0).all(|s| s.curse.0 == 0),
            _ => q.total() < was.0,
        };
        assert!(ok, "{id}: вміння {} не подіяло", a.id);
    }
    if b().player_turn {
        battle::toggle_auto();
    } else {
        bm().auto = true;
    }
    let o = battle::outcome().await;
    godot_print!("RACES {id}: сила діє, бій {} за {} р.", if o.win { "виграно" } else { "програно" }, o.rounds);
    battle::close();
    rt::frames(1).await;
}
/// Аркуш постатей за один кадр: /tmp/troupe.json = {"cols":6,"cell":300,"out":"x.png","list":[["id","Idle",0.3,30],…]}.
async fn troupe() {
    #[derive(serde::Deserialize)]
    struct Plan {
        cols: i32,
        cell: i32,
        out: String,
        list: Vec<(String, String, f32, f32)>,
        #[serde(default)]
        same: f32,
        #[serde(default)]
        open: bool,
    }
    let raw = std::env::var("TROUPE").unwrap_or("/tmp/troupe.json".into());
    let p: Plan = serde_json::from_str(&std::fs::read_to_string(raw).unwrap()).unwrap();
    let rows = (p.list.len() as i32 + p.cols - 1) / p.cols;
    let mut vp = SubViewport::new_alloc();
    vp.set_size(Vector2i::new(p.cols * p.cell, rows * p.cell));
    vp.set_use_own_world_3d(true);
    vp.set_msaa_3d(viewport::Msaa::MSAA_4X);
    vp.set_update_mode(sub_viewport::UpdateMode::DISABLED);
    root().set_disable_3d(true);
    crate::game::host().add_child(&vp);
    let mut e = crate::faces::studio(&mut vp, rgb(0.16, 0.18, 0.16), true);
    e.set_ambient_light_energy(0.85);
    let mut c = Camera3D::new_alloc();
    vp.add_child(&c);
    for (i, (id, anim, t, yaw)) in p.list.iter().enumerate() {
        let (id, form) = id.split_once('#').map_or((id.as_str(), 0), |q| (q.0, q.1.parse().unwrap()));
        let since = std::time::Instant::now();
        let mut n = crate::art::figure(id, form);
        let took = since.elapsed().as_secs_f32() * 1000.0;
        if p.open {
            crate::trim::spread(&n);
        }
        let u = db::unit(id);
        let mut o = node3();
        let mut turn = node3();
        turn.add_child(&n);
        o.add_child(&turn);
        vp.add_child(&o);
        let nm = match anim.as_str() { "idle" => u.idle.s(), "walk" => u.walk.s(), "hit" => u.hit.s(), "shoot" => u.shoot.unwrap_or(u.hit).s(), a => a };
        crate::art::play(&n, nm, 0.0, 1.0);
        if let Some(mut p) = crate::art::player_of(&n) {
            let len = p.get_current_animation_length();
            p.seek_ex(len * *t as f64).update(true).done();
            p.pause();
        }
        let b = crate::art::bounds(&n);
        let k = n.get_scale().y;
        let tall = u.tall.unwrap_or(2.0 * u.looks[0].size());
        // `same` — спільний масштаб у метрах на клітинку, інакше кожен на всю свою
        let s = if p.same > 0.0 { 1.0 / p.same } else { 1.0 / (tall * 1.16).max(b.size.x * k * 0.72).max(b.size.z * k * 0.6) };
        n.set_position(v3(0.0, 0.0, 0.0));
        turn.set_rotation_degrees(v3(0.0, *yaw, 0.0));
        o.set_scale(Vector3::ONE * s);
        let (cx, cy) = ((i as i32 % p.cols) as f32, (i as i32 / p.cols) as f32);
        o.set_position(v3(cx + 0.5 - p.cols as f32 * 0.5, rows as f32 * 0.5 - cy - 0.94, 0.0));
        godot_print!("TROUPE {id} {took:.0} мс {tall:.2} {:.2}x{:.2}x{:.2}", b.size.x * k, b.size.y * k, b.size.z * k);
    }
    c.set_orthogonal(rows as f32, 0.05, 40.0);
    c.look_at_from_position(v3(0.0, 1.4, 12.0), Vector3::ZERO);
    vp.set_update_mode(sub_viewport::UpdateMode::ALWAYS);
    rt::frames(4).await;
    vp.set_update_mode(sub_viewport::UpdateMode::DISABLED);
    if let Some(i) = vp.get_texture().and_then(|t| t.get_image()) {
        i.save_png(&p.out);
    }
    vp.queue_free();
    tree().quit();
}
/// Пам'ятники всіх рас: будуються, мають розумні розміри й вкладаються в бюджет. З вікном знімає кожен вид і вуличку раси.
/// `MONS=el,dk_m1` обмежує види, `SIDE=30` повертає камеру.
async fn mons() {
    use crate::{art, monument};
    let only = std::env::var("MONS").unwrap_or_default();
    let kinds: Vec<&str> = monument::KINDS.iter().copied().filter(|k| only.is_empty() || only.split(',').any(|o| *k == o || k.split('_').next() == Some(o))).collect();
    let mut bad = 0;
    for k in &kinds {
        let t = std::time::Instant::now();
        for seed in 0..if k.contains("_m") || k.ends_with("big") { 1 } else { 4 } {
            let m = monument::build(k, seed);
            let mesh = monument::mesh(k, seed);
            let (n, b) = (monument::count(&mesh), mesh.get_aabb());
            let mut why = vec![];
            if n > monument::budget(k) {
                why.push(format!("{n} трикутників, а можна {}", monument::budget(k)));
            }
            if !(0.4..30.0).contains(&m.tall) && !k.ends_with("rail") || !b.size.is_finite() {
                why.push(format!("висота {:.1}", m.tall));
            }
            if k.ends_with("_big") && !(12.0..26.0).contains(&m.tall) {
                why.push(format!("головний пам'ятник {:.1} м", m.tall));
            }
            if b.size.x.max(b.size.z) > 36.0 || m.lights.len() > 8 || mesh.get_surface_count() > 3 {
                why.push(format!("розмах {:?}, світил {}", b.size, m.lights.len()));
            }
            if !why.is_empty() {
                bad += 1;
                godot_print!("MONS {k}#{seed}: {}", why.join("; "));
            }
            if seed == 0 {
                godot_print!("mon {k:13} {n:6} трик {:5.1}x{:4.1}x{:4.1} м, перешкода {:.1}, {} мс", b.size.x, m.tall, b.size.z, m.solid, t.elapsed().as_millis());
            }
        }
    }
    // злиті разом усі види однієї раси мають лишитися однією-двома поверхнями
    if let Some(p) = kinds.first().and_then(|k| k.split('_').next()) {
        let l: Vec<art::Part> = kinds.iter().filter(|k| k.starts_with(p)).flat_map(|k| monument::build(k, 0).parts).collect();
        let mut m = art::merged(&l, Color::WHITE);
        let n = m.get_mesh().unwrap().get_surface_count();
        assert!(n <= 2, "замість двох поверхонь {n}");
        m.queue_free();
    }
    assert!(bad == 0 || !headless(), "види поза межами: {bad}");
    godot_print!("MONS видів {}", kinds.len());
    if headless() {
        art::drop_cache();
        return;
    }
    // студія просто неба: те саме світло й тон, що й у землях
    let mut w = node3();
    crate::game::host().add_child(&w);
    let mut we = WorldEnvironment::new_alloc();
    let mut e = Environment::new_gd();
    let mut sm = ProceduralSkyMaterial::new_gd();
    sm.set_sky_top_color(rgb(0.3, 0.46, 0.7));
    sm.set_sky_horizon_color(rgb(0.72, 0.74, 0.76));
    sm.set_ground_horizon_color(rgb(0.5, 0.5, 0.45));
    sm.set_ground_bottom_color(rgb(0.2, 0.2, 0.16));
    let mut sky = Sky::new_gd();
    sky.set_material(&sm);
    e.set_sky(&sky);
    e.set_background(environment::BgMode::SKY);
    e.set_ambient_source(environment::AmbientSource::SKY);
    e.set_ambient_light_energy(0.85);
    e.set_tonemapper(environment::ToneMapper::ACES);
    e.set_tonemap_exposure(1.02);
    e.set_tonemap_white(5.0);
    e.set_glow_enabled(true);
    e.set_glow_intensity(0.55);
    e.set_glow_bloom(0.04);
    e.set_adjustment_enabled(true);
    e.set_adjustment_saturation(0.78);
    e.set_adjustment_contrast(1.07);
    e.set_ssao_enabled(true);
    e.set_ssao_radius(1.4);
    e.set_ssao_intensity(2.2);
    we.set_environment(&e);
    w.add_child(&we);
    let mut sun = DirectionalLight3D::new_alloc();
    sun.set_rotation_degrees(v3(-36.0, -38.0, 0.0));
    sun.set_color(rgb(1.0, 0.87, 0.7));
    sun.set_param(light_3d::Param::ENERGY, 1.6);
    sun.set_shadow(true);
    sun.set_param(light_3d::Param::SHADOW_MAX_DISTANCE, 90.0);
    w.add_child(&sun);
    let mut g = PlaneMesh::new_gd();
    g.set_size(v2(400.0, 400.0));
    let mut gm = mat(rgb(0.2, 0.25, 0.11), 0.95, 0.0, 0.0);
    gm.set_texture(base_material_3d::TextureParam::ALBEDO, &art::noise_tex(512, 0.02, 4, Some([rgb(0.55, 0.55, 0.5), rgb(1.3, 1.3, 1.2)])));
    gm.set_uv1_scale(v3(60.0, 60.0, 60.0));
    g.set_material(&gm);
    w.add_child(&mi(&g));
    let mut cam = Camera3D::new_alloc();
    w.add_child(&cam);
    cam.set_fov(42.0);
    cam.make_current();
    root().set_msaa_3d(viewport::Msaa::MSAA_4X);
    let side: f32 = std::env::var("SIDE").ok().and_then(|q| q.parse().ok()).unwrap_or(27.0);
    let place = |o: &mut Gd<Node3D>, k: &str, seed: u64, at: Transform3D, dim: bool| {
        let m = monument::build(k, seed);
        let mut n = art::merged(&m.parts, Color::WHITE);
        n.set_transform(at);
        o.add_child(&n);
        for (p, c, r) in &m.lights {
            o.add_child(&lamp(*c, if dim { 2.4 } else { 1.2 }, *r, at * *p));
        }
    };
    let mut man = art::figure("swords", 0);
    w.add_child(&man);
    art::play(&man, "Idle", 0.0, 1.0);
    for k in &kinds {
        let mut o = node3();
        w.add_child(&o);
        // темним расам показуємо сутінь
        let dim = k.starts_with("dk_") || k.starts_with("drown_");
        sun.set_param(light_3d::Param::ENERGY, if dim { 0.7 } else { 1.6 });
        e.set_ambient_light_energy(if dim { 0.45 } else { 0.85 });
        place(&mut o, k, 0, Transform3D::IDENTITY, dim);
        let b = monument::mesh(k, 0).get_aabb();
        let hi = b.position + b.size;
        man.set_position(v3(hi.x.max(0.6) * if hi.y > 9.0 { 0.45 } else { 0.8 } + 0.5, 0.0, hi.z.max(0.4) + 0.6));
        let (lo, hi) = (v3(b.position.x, 0.0, b.position.z), v3(hi.x + 0.6, hi.y.max(1.9), hi.z + 0.8));
        let c = (lo + hi) * 0.5;
        let r = ((hi - lo).length() * 0.5).max(1.3);
        let (s, q) = rad(side).sin_cos();
        let mut p = c + v3(s, if hi.y > 9.0 { 0.04 } else { 0.24 }, q).normalized() * (r * if hi.y > 16.0 { 2.45 } else { 2.15 });
        p.y = p.y.max(1.5);
        cam.look_at_from_position(p, c);
        rt::frames(2).await;
        snap(&format!("m_{k}")).await;
        o.queue_free();
        rt::frames(1).await;
    }
    // вуличка: дрібне обабіч, головні позаду
    let mut races: Vec<&str> = kinds.iter().map(|k| k.split('_').next().unwrap()).collect();
    races.dedup();
    for r in races.into_iter().filter(|r| only.split(',').any(|o| o == *r) || only.is_empty()) {
        let mut o = node3();
        w.add_child(&o);
        let dim = r == "dk" || r == "drown";
        sun.set_param(light_3d::Param::ENERGY, if dim { 0.7 } else { 1.6 });
        e.set_ambient_light_energy(if dim { 0.45 } else { 0.85 });
        let mut z = [0.0f32, 0.0];
        let main = |k: &str| k.contains("_m") || k.ends_with("big") || k.ends_with("ship");
        for (i, k) in kinds.iter().filter(|k| k.starts_with(r) && !main(k)).enumerate() {
            let s = i % 2;
            let b = monument::mesh(k, i as u64).get_aabb();
            let x = 4.5 + b.size.z * 0.5;
            place(&mut o, k, i as u64, xform(turn(if s == 0 { 90.0 } else { -90.0 }), v3(if s == 0 { -x } else { x }, 0.0, z[s] - b.size.x * 0.5)), dim);
            z[s] -= b.size.x + 1.0;
        }
        let end = z[0].min(z[1]) - 14.0;
        for (i, k) in kinds.iter().filter(|k| k.starts_with(r) && main(k)).enumerate() {
            let (x, d, a) = [(0.0, 0.0, 0.0), (-25.0, 12.0, 30.0), (25.0, 12.0, -30.0), (-38.0, 40.0, 50.0), (38.0, 40.0, -50.0)][i % 5];
            place(&mut o, k, 0, xform(turn(a), v3(x, 0.0, end + d)), dim);
        }
        man.set_position(v3(1.2, 0.0, -4.0));
        for (n, p, to) in [("a", v3(0.0, 2.6, 9.0), v3(0.0, 5.0, end)), ("b", v3(16.0, 15.0, 14.0), v3(-2.0, 2.0, end * 0.6)), ("c", v3(0.0, 2.4, end + 34.0), v3(0.0, 7.5, end))] {
            cam.look_at_from_position(p, to);
            rt::frames(2).await;
            snap(&format!("m_{r}_street_{n}")).await;
        }
        o.queue_free();
        rt::frames(1).await;
    }
    w.queue_free();
    rt::frames(2).await;
    art::drop_cache();
}
async fn givers() {
    let mut bad = 0;
    strong();
    for l in picked_lands() {
        for q in crate::tale::ORDER {
            pass_land(q);
        }
        go_land(l).await;
        let n = db().tale.lands[l].steps.len() as i32;
        let fin = db().tale.finale.get(l).map_or(0, |t| t.steps.len() as i32);
        // (правда відкрита, крок): уся глава, стан після неї, фінал і світ після кінця
        let all = (0..=n).map(|i| (0, i)).chain((0..=fin).map(|i| (1, i))).chain([(2, 0)]);
        for (dawn, i) in all {
            {
                let mut s = gm();
                s.dawn = dawn;
                s.tale.insert(Id::new(&if dawn == 1 { format!("fin_{l}") } else { l.to_string() }), if dawn == 2 { n } else { i });
            }
            wm().cast();
            let turn = crate::tale::now().filter(|q| q.2.kind == crate::tale::Kind::Talk).map(|q| crate::tale::foe_of(q.2));
            let cast = crate::tale::chapter(l).map(|c| &c.1.npcs);
            for (k, d) in db().side.iter().enumerate().filter(|(_, d)| d.land == l && d.by.is_none() && d.hunt.is_none()) {
                let w = w();
                if w.uses.iter().any(|u| matches!(u.act, Act::Side(q) if q == k)) {
                    continue;
                }
                // історія саме зараз говорить із цією людиною або поставила супутника деінде
                let told = cast.is_some_and(|c| c.iter().any(|n| turn == Some(n.id) && n.name == d.who)) || d.mate.is_some_and(|m| w.tale.who(&m).is_some());
                if !told {
                    bad += 1;
                    godot_print!("GIVER {l} {} недоступне: dawn {dawn}, крок {i}", d.id);
                }
            }
        }
        godot_print!("GIVERS {l}: кроків {n}+{fin}, лихих разом {bad}");
        gm().dawn = 0;
    }
    assert!(bad == 0, "{bad} завдань недоступні");
}

/// Чи має кожна репліка сюжету свій голос для кожного героя. `VOICES=home,salt` звужує список земель.
async fn voices() {
    let only = std::env::var("VOICES").unwrap_or_default();
    let on = |l: &str| only.is_empty() || only.split(',').any(|q| q == l);
    let t = &db().tale;
    let mut keys: Vec<String> = vec![];
    let mut talk = |k: String, l: &[(String, String)]| keys.extend(l.iter().enumerate().filter(|(_, q)| !q.0.starts_with('*') || q.0 == "*card").map(|(i, _)| format!("{k}.{i}")));
    let all = t.lands.iter().map(|(k, l)| (k.to_string(), l)).chain(t.finale.iter().map(|(k, l)| (format!("fin_{k}"), l))).chain([("last".to_string(), &t.last)]).filter(|(k, _)| on(k)).collect::<Vec<_>>();
    for (k, l) in &all {
        talk(format!("{k}.arrive"), &l.arrive);
        talk(format!("{k}.{}", if k == "last" || k.starts_with("fin_") { "end" } else { "fin" }), &l.end);
        for s in &l.steps {
            talk(format!("{k}.{}.pre", s.id), &s.before);
            talk(format!("{k}.{}", s.id), &s.lines);
        }
    }
    if on("scene") {
        for (k, l) in &t.scenes {
            talk(format!("scene.{k}"), l);
        }
    }
    for (k, l) in &all {
        keys.extend(l.steps.iter().flat_map(|s| (0..s.bits.len()).map(move |i| format!("{k}.{}.bit{i}", s.id))));
        keys.extend(l.npcs.iter().flat_map(|n| (0..n.idle.len()).map(move |i| format!("{k}.{}.idle{i}", n.id))));
        keys.extend((0..l.road.len()).map(|i| format!("{k}.way.{i}")));
    }
    if on("titles") {
        keys.extend((0..t.titles.len()).map(|i| format!("titles.{i}")));
    }
    let was = g().hero;
    for h in db().m.heroes.keys() {
        gm().hero = *h;
        let no = keys.iter().filter(|k| snd::said(k).is_none()).collect::<Vec<_>>();
        godot_print!("ГОЛОСИ {h}: реплік {}, без голосу {} {:?}", keys.len(), no.len(), &no[..no.len().min(12)]);
    }
    gm().hero = was;
    // музика тихішає, доки хтось говорить, і вертається сама
    let Some(k) = keys.iter().filter(|k| snd::said(k).is_some()).min_by_key(|k| k.len()) else { return };
    snd::apply();
    let a = snd::talking();
    snd::speak(k);
    let b = snd::talking();
    snd::hush();
    let c = snd::talking();
    godot_print!("ГОЛОСИ гучність музики: {a:?} -> {b:?} -> {c:?}");
    assert!(b.0 && !c.0 && b.1 < a.1 && (c.1 - a.1).abs() < 0.1, "музика не тихішає під голос");
}

/// Кнопка «Я застряг»: на кожній землі вертає на пройдене, а без слідів до входу.
async fn stuck() {
    for l in ["home", "salt", "city", "snow", "bog", "cloud", "rift"] {
        let here = g().land.s();
        if here != l {
            let (x, z, yaw) = crate::wild::arrive(l, "").unwrap_or((30.0, -28.0, 0.0));
            let id = Id::new(l);
            {
                let mut s = gm();
                s.land = id;
                s.pos = [x + 20.0, z];
                s.yaw = yaw;
            }
            game::load_land(false).await;
        }
        let a = p().pos();
        pm().unstick();
        rt::sleep(0.6).await;
        let b = p().pos();
        assert!(b.is_finite() && b.y > crate::terrain::WATER - 0.5, "{l}: опинилися у воді {b}");
        // три сліди: кожне натискання веде далі назад
        let mut far = vec![];
        for i in 1..=3 {
            pm().mark(b + v3(0.0, 0.0, -9.0 * (4 - i) as f32));
        }
        for _ in 0..3 {
            pm().unstick();
            far.push(dist2(p().pos().x, p().pos().z, b.x, b.z).round());
        }
        godot_print!("STUCK {l}: {a} -> вхід {b}, сліди {far:?}");
        assert_eq!(far, [9.0, 18.0, 27.0], "{l}: не ті сліди");
    }
}

/// Вступні ролики: усі три відкриваються, перемикаються кнопками, вікно закривається.
async fn reels() {
    for i in 1..=3 {
        let v = load::<VideoStream>(&format!("res://assets/film/intro{i}.ogv"));
        let mut p = VideoStreamPlayer::new_alloc();
        p.set_stream(&v);
        godot_print!("РОЛИК {i}: {:.1} с", p.get_stream_length());
        p.free();
    }
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let d = done.clone();
    rt::spawn(async move {
        screens::reels().await;
        d.set(true);
    });
    for (n, t) in [("reel1", 7.0), ("reel2", 6.0), ("reel3", 5.0)] {
        rt::sleep(t).await;
        snap(n).await;
        press(if n == "reel3" { "Пропустити" } else { "Далі" }).await;
    }
    rt::frames(5).await;
    assert!(done.get(), "ролики не закрилися");
    godot_print!("РОЛИКИ гаразд");
}

/// 3.4: очки й суперники «Жару», репліки мешканців, поміст за столом у кожній землі, вбрання з кожної речі.
async fn folk34() {
    use crate::dice::{duel, score};
    for (l, s) in [(&[1][..], Some(100)), (&[5, 5], Some(100)), (&[1, 1, 1], Some(1000)), (&[2, 2, 2, 2], Some(400)), (&[1, 2, 3, 4, 5, 6], Some(1500)), (&[3, 3, 4, 4, 6, 6], Some(750)), (&[2, 5], None), (&[6, 6, 6, 1, 5], Some(750))] {
        assert_eq!(score(l), s, "{l:?}");
    }
    let r: Vec<String> = [0.35f32, 0.5, 0.65, 0.8, 0.95].iter().map(|b| format!("{b}: {}", (0..400).filter(|_| duel(*b, 0.5) == 0).count() / 4)).collect();
    godot_print!("ЖАР: перший виграє з 0.5, % за сміливістю: {}", r.join(", "));
    // кожна річ голови, рук, пояса, амулета й регалії одягається без помилок
    for h in db().m.heroes.keys().copied().collect::<Vec<_>>() {
        gs::start_as(h.s(), "warrior");
        for (id, i) in &db().i.items {
            if ["head", "hands", "feet", "belt", "amulet", "regalia", "relic"].contains(&i.slot.s()) {
                let k = if i.slot == "relic" { "relic1" } else { i.slot.s() };
                gm().eq.insert(k.into(), *id);
                crate::hero::make_hero().free();
            }
        }
    }
    godot_print!("ВБРАННЯ гаразд");
    late().await;
    // розмови прибуття гортає окрема рука
    let hand = std::rc::Rc::new(std::cell::Cell::new(true));
    let h2 = hand.clone();
    rt::spawn(async move {
        while h2.get() {
            rt::frames(1).await;
            if let Some(top) = screens::top() {
                let mut l = vec![];
                all_buttons(&top, &mut l);
                if let Some(b) = l.first_mut() {
                    b.emit_signal("pressed", &[]);
                }
            }
        }
    });
    for land in crate::tale::ORDER {
        if g().land != land {
            crate::game::go_land(land).await;
            rt::frames(2).await;
        }
        assert!(w().uses.iter().any(|u| matches!(u.act, Act::Dice)), "{land}: немає столу");
        let l: Vec<String> = (0..40).filter_map(|k| crate::gossip::line(land, k % 2 == 0, 0.0)).collect();
        assert!(l.len() > 25 && l.iter().all(|t| !t.contains('{') && !t.contains(':') || !t.starts_with("f:")), "{land}: {l:?}");
        godot_print!("ЛЮДИ {land}: {} | {}", l[0], l[1]);
    }
    // подяку дають один раз
    crate::game::go_land("home").await;
    hand.set(false);
    rt::frames(3).await;
    let was = g().gold;
    if crate::gossip::thanks("home").is_some() {
        assert!(g().gold > was && crate::gossip::thanks("home").is_none());
        godot_print!("ПОДЯКА гаразд");
    }
    // партія у вікні: беремо перше, що дає очки, доки хтось не виграє
    gm().gold = 5000;
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let d = done.clone();
    rt::spawn(async move {
        crate::dice::sit("home").await;
        d.set(true);
    });
    press("Ставлю").await;
    let t = rt::now();
    while screens::top().is_some_and(|w| { let mut l = vec![]; all_buttons(&w, &mut l); l.iter().any(|b| b.get_text().to_string().starts_with("Забрати")) }) && rt::now() - t < 240.0 {
        crate::dice::auto();
        rt::sleep(0.15).await;
    }
    godot_print!("ПАРТІЯ за {:.0} с, золото {}", rt::now() - t, g().gold);
    press("Відійти").await;
    rt::frames(5).await;
    assert!(done.get());
}
