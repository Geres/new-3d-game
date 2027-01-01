//! Хід гри: меню, завантаження земель, мандрівка, бої.
use crate::battle::{self, Outcome};
use crate::db::{self, Id};
use crate::g::{self, changed, g, gm, toast};
use crate::hud::Hud;
use crate::player::{self, Player, p, pm, save_soft};
use crate::screens::{self, Pause, say, talk};
use crate::ui::*;
use crate::util::*;
use crate::world::{self, Act, Loader, Use, World, w, wm};
use crate::{art, check, crypt, faces, inp, rt, snd, story, views};
use godot::classes::control::{GrowDirection, LayoutPreset};
use godot::classes::node::PhysicsInterpolationMode;
use godot::classes::texture_rect::{ExpandMode, StretchMode};
use godot::classes::*;
use godot::prelude::*;
use std::cell::{Cell, RefCell};
use std::future::Future;

thread_local! {
    static PACE: Cell<(u64, u64)> = const { Cell::new((0, 0)) };
    static REAL: Cell<i32> = const { Cell::new(0) };
    static EASE: Cell<Ease> = const { Cell::new(Ease::new()) };
    static METER: RefCell<Option<Gd<Label>>> = const { RefCell::new(None) };
    static HOST: RefCell<Option<Gd<Node3D>>> = const { RefCell::new(None) };
    static UI: RefCell<Option<Gd<Control>>> = const { RefCell::new(None) };
    static HUD: RefCell<Option<Hud>> = const { RefCell::new(None) };
    static MENU: RefCell<Option<Gd<Control>>> = const { RefCell::new(None) };
    static NEAR: RefCell<Option<Use>> = const { RefCell::new(None) };
    static LOCK: Cell<bool> = const { Cell::new(false) };
    static AUTO: Cell<Option<&'static str>> = const { Cell::new(None) };
    static WEAR: Cell<u64> = const { Cell::new(0) };
    /// Мана, що лишилася від попереднього бою штурму.
    pub static SIEGE: Cell<Option<i32>> = const { Cell::new(None) };
    static HZ: Cell<f32> = const { Cell::new(0.0) };
    static PTS: Cell<i32> = const { Cell::new(0) };
}
/// Назва службової перевірки, якщо гру запущено з `--check`.
pub fn auto() -> Option<&'static str> {
    AUTO.get()
}
pub fn host() -> Gd<Node3D> {
    HOST.with(|h| h.borrow().clone()).unwrap()
}
pub fn ui_root() -> Gd<Control> {
    UI.with(|h| h.borrow().clone()).unwrap()
}
/// Додає елемент під усі вікна.
pub fn under(c: &Gd<Control>) {
    let mut r = ui_root();
    r.add_child(c);
    r.move_child(c, 0);
}
pub fn apply_window() {
    if headless() || auto().is_some() {
        return;
    }
    use display_server::WindowMode as M;
    DisplayServer::singleton().window_set_mode(if g::cfg().full { M::FULLSCREEN } else { M::WINDOWED });
}

/// Частота екрана.
pub fn hertz() -> i32 {
    match DisplayServer::singleton().screen_get_refresh_rate() {
        r if r > 1.0 => r.round() as i32,
        _ => 60,
    }
}
/// Бажана частота кадрів: вибрана в налаштуваннях або частота екрана.
fn aim() -> i32 {
    match g::cfg().fps {
        0 => hertz(),
        n => n,
    }
}
/// Межа кадрів. Коли вона збігається з частотою екрана, лишаємо один кадр запасу: рівний крок тримає сам екран.
pub fn apply_fps() {
    let want = aim();
    Engine::singleton().set_max_fps(if (hertz() - want).abs() <= 1 { want + 1 } else { want });
    PACE.set((Time::singleton().get_ticks_msec(), Engine::singleton().get_process_frames()));
}
/// Скільки кадрів за секунду справді виходить.
pub fn real_fps() -> i32 {
    REAL.get()
}
/// Раз на секунду рахує кадри. Якщо відеоядро не встигає за вибраною частотою, трохи зменшує чіткість світу, а коли має запас, повертає.
fn pace() {
    let (t, n) = PACE.get();
    let (now, frames) = (Time::singleton().get_ticks_msec(), Engine::singleton().get_process_frames());
    if now < t + 1000 {
        return;
    }
    REAL.set(((frames - n) as f64 * 1000.0 / (now - t) as f64).round() as i32);
    PACE.set((now, frames));
    meter();
    if auto().is_some() || !player::ready() || !g::cfg().auto {
        return;
    }
    let mut v = root();
    let mut r = RenderingServer::singleton();
    let id = v.get_viewport_rid();
    r.viewport_set_measure_render_time(id, true);
    let busy = r.viewport_get_measured_render_time_gpu(id) as f32 * aim() as f32 / 1000.0;
    let best = world::sharpness();
    let have = v.get_scaling_3d_scale();
    let next = next_scale(have, best, busy);
    if next != have {
        v.set_scaling_3d_mode(if next < 0.99 { viewport::Scaling3DMode::FSR } else { viewport::Scaling3DMode::BILINEAR });
        v.set_scaling_3d_scale(next);
    }
    // процесор: тіні, трава й частки теж коштують йому часу. Частоту понад 60 заради цього не женемо
    let goal = aim().min(60) as f64;
    let cpu = (Performance::singleton().get_monitor(performance::Monitor::TIME_PROCESS) + r.viewport_get_measured_render_time_cpu(id) / 1000.0) * goal;
    let gpu = busy as f64 * goal / aim().max(1) as f64;
    let mut e = EASE.get();
    let was = g::ease();
    let now = e.tick(was, g::cfg().quality + g::cfg().shadows, gpu as f32, cpu as f32, next <= 0.75);
    EASE.set(e);
    if now != was {
        ease_to(now);
    }
}
/// Вмикає вказану сходинку автографіки.
pub fn ease_to(n: i32) {
    g::set_ease(n);
    if crate::world::ready() {
        let have = root().get_scaling_3d_scale();
        crate::world::wm().quality();
        // чіткість уже підібрано: не скидаємо її, щоб кадри не просіли знову
        root().set_scaling_3d_scale(have.min(world::sharpness()));
    }
}
/// Пам'ять автографіки: скільки секунд поспіль важко чи легко і як довго не пробувати вищу сходинку.
#[derive(Clone, Copy)]
pub struct Ease {
    hard: i32,
    light: i32,
    rest: i32,
    raised: i32,
}
impl Ease {
    pub const fn new() -> Ease {
        Ease { hard: 0, light: 0, rest: 25, raised: 9999 }
    }
    /// Раз на секунду. `gpu`, `cpu`: частка часу кадру; `soft`: чіткість уже зменшено. Повертає сходинку.
    pub fn tick(&mut self, now: i32, most: i32, gpu: f32, cpu: f32, soft: bool) -> i32 {
        self.raised = self.raised.saturating_add(1);
        let hard = (gpu > 0.92 && soft) || cpu > 0.95;
        let light = gpu > 0.0 && gpu < 0.55 && cpu < 0.6 && !soft;
        self.hard = if hard { self.hard + 1 } else { 0 };
        self.light = if light { self.light + 1 } else { 0 };
        if self.hard >= 4 && now < most {
            // щойно піднята сходинка виявилася зависокою: наступна спроба вдвічі пізніше
            if self.raised < 60 {
                self.rest = (self.rest * 2).min(600);
            }
            self.hard = 0;
            return now + 1;
        }
        if now > most {
            return most;
        }
        if self.light >= self.rest && now > 0 {
            (self.light, self.raised) = (0, 0);
            return now - 1;
        }
        now
    }
}
/// Кадри, чіткість і сходинка автографіки в кутку екрана.
fn meter() {
    METER.with(|m| {
        let mut m = m.borrow_mut();
        if !g::cfg().meter {
            if let Some(l) = m.take() {
                kill(Some(l));
            }
            return;
        }
        let l = m.get_or_insert_with(|| {
            let mut l = strong("", 16, TEXT);
            outline(&mut l, 6);
            l.set_mouse_filter(control::MouseFilter::IGNORE);
            l.set_z_index(90);
            l.set_position(v2(10.0, 636.0));
            ui_root().add_child(&l);
            l
        });
        let k = (root().get_scaling_3d_scale() * 100.0).round() as i32;
        let e = g::ease();
        l.set_text(&format!("{} к/с, чіткість {k}%{}", real_fps(), if e > 0 { format!(", спрощено на {e}") } else { String::new() }));
    });
}
/// `busy`: яку частку відведеного на кадр часу займає малювання.
pub fn next_scale(have: f32, best: f32, busy: f32) -> f32 {
    match busy {
        b if b <= 0.0 => have,
        b if b > 0.92 => (have - 0.1).max(0.55).min(best),
        // після збільшення картинки малювання зросте разом із площею: повертаємо, лише якщо точно вистачить
        b if have < best && b * ((have + 0.1) / have).powi(2) < 0.8 => (have + 0.1).min(best),
        _ => have,
    }
}

/// Єдиний вузол сцени: передає грі кадри та натискання.
#[derive(GodotClass)]
#[class(base = Node3D, init)]
pub struct PopilMain {
    base: Base<Node3D>,
}
/// На телефоні кнопки й написи не заходять під виріз екрана та заокруглені кути; світ лишається на весь екран.
fn keep_safe(ui: &Gd<Control>) {
    let fake = std::env::var("SAFE").ok().and_then(|v| v.parse::<f32>().ok());
    if !cfg!(target_os = "ios") && fake.is_none() {
        return;
    }
    let fit = {
        let ui = ui.clone();
        move || {
            let mut ui = ui.clone();
            let d = DisplayServer::singleton();
            let (s, w) = (d.get_display_safe_area(), d.window_get_size());
            let v = ui.get_viewport_rect().size;
            // виріз може бути з будь-якого боку: телефон обертають, а розкладка має лишатися рівною
            let side = fake.unwrap_or_else(|| s.position.x.max(w.x - s.position.x - s.size.x).max(0) as f32 * v.x / w.x.max(1) as f32);
            ui.set_offset(Side::LEFT, side);
            ui.set_offset(Side::RIGHT, -side);
        }
    };
    fit();
    on(&root(), "size_changed", fit);
}
#[godot_api]
impl INode3D for PopilMain {
    fn ready(&mut self) {
        for a in Os::singleton().get_cmdline_user_args().as_slice() {
            if let Some(c) = a.to_string().strip_prefix("--check") {
                AUTO.set(Some(Id::new(c.trim_start_matches('=')).s()));
            }
        }
        if let Some(o) = auto().and_then(|a| a.strip_prefix("split=")) {
            crate::files::split(o);
            tree().quit();
            return;
        }
        crate::files::open_packs();
        if !crate::files::whole() {
            Os::singleton().alert_ex("Бракує файлів у теці packs. Завантаж гру повністю ще раз.").title("Попіл і Присяга").done();
            tree().quit_ex().exit_code(2).done();
            return;
        }
        g::load_cfg();
        inp::setup();
        self.base_mut().set_physics_interpolation_mode(PhysicsInterpolationMode::OFF);
        tree().set_auto_accept_quit(false);
        let host = node3();
        self.base_mut().add_child(&host);
        let mut layer = CanvasLayer::new_alloc();
        self.base_mut().add_child(&layer);
        let mut ui = Control::new_alloc();
        ui.set_theme(&theme());
        layer.add_child(&ui);
        fill(&ui);
        pass(&ui);
        keep_safe(&ui);
        // поверх усього: зсув барв для тих, хто погано розрізняє кольори
        let mut top = CanvasLayer::new_alloc();
        top.set_layer(100);
        self.base_mut().add_child(&top);
        let mut veil = ColorRect::new_alloc();
        veil.set_name("Hues");
        veil.set_material(&shader("hues"));
        top.add_child(&veil);
        fill(&veil);
        pass(&veil);
        VEIL.with(|h| *h.borrow_mut() = Some(veil));
        apply_hues();
        snd::setup(&mut host.clone().upcast());
        HOST.with(|h| *h.borrow_mut() = Some(host));
        UI.with(|h| *h.borrow_mut() = Some(ui));
        on(&root(), "close_requested", quit);
        g::sync();
        if auto().is_some() {
            rt::spawn(check::run());
            return;
        }
        apply_window();
        apply_fps();
        menu();
        complain();
    }
    fn process(&mut self, dt: f64) {
        rt::tick(dt);
        pace();
        if rt::failed() && auto().is_some() {
            godot_error!("перевірку зупинила помилка");
            tree().quit_ex().exit_code(1).done();
        }
        frame(dt as f32);
    }
    fn physics_process(&mut self, dt: f64) {
        if player::ready() && !battle::on_field() {
            pm().physics(dt as f32);
        }
    }
    fn input(&mut self, e: Gd<InputEvent>) {
        inp::watch(&e);
        if screens::input(&e) {
            root().set_input_as_handled();
        }
    }
    fn unhandled_input(&mut self, e: Gd<InputEvent>) {
        keys(&e);
    }
    fn exit_tree(&mut self) {
        rt::clear();
        shut();
        MENU.with(|m| *m.borrow_mut() = None);
        METER.with(|m| *m.borrow_mut() = None);
        faces::drop_all();
        art::drop_cache();
        snd::drop_all();
        crate::rig::drop_all();
        crate::beast::drop_all();
        crate::tack::drop_all();
        crate::hero::drop_all();
        crate::world::drop_all();
        crate::terrain::drop_all();
        crate::ui::drop_all();
        HOST.with(|h| *h.borrow_mut() = None);
        UI.with(|h| *h.borrow_mut() = None);
    }
}

pub fn quit() {
    if player::ready() && !battle::on_field() && auto().is_none() {
        p().store();
        g::save();
    }
    tree().quit();
}
/// Прибирає землю, бій і вікна.
fn shut() {
    battle::close();
    screens::drop_all();
    crate::teach::drop_all();
    views::drop_all();
    crate::keep::drop_all();
    crate::pet::drop_all();
    HUD.with(|h| *h.borrow_mut() = None);
    player::put(None);
    world::put(None);
    crate::wild::drop_all();
    NEAR.with(|n| *n.borrow_mut() = None);
    SIEGE.set(None);
    LOCK.set(false);
}

/// Розповідає про зіпсовані файли, поки гравець у меню.
fn complain() {
    db::db();
    let l = crate::files::take_bad();
    if !l.is_empty() {
        menu_do(async move {
            say("Файли гри", &format!("{}\n\nЗамість них узято запасні копії, грати можна.", l.join("\n"))).await;
        });
    }
}

fn frame(dt: f32) {
    if !battle::calm() {
        return;
    }
    // меню Steam Deck міняє частоту екрана просто під час гри
    HZ.set(HZ.get() + dt);
    if HZ.get() > 2.0 {
        HZ.set(0.0);
        apply_fps();
    }
    if world::ready() && player::ready() {
        crate::teach::tick(dt);
        crate::critters::breathe(dt);
    }
    views::tick(dt);
    if battle::on_field() {
        battle::bm().process(dt);
    } else if player::ready() {
        pm().process(dt);
        roam(dt);
    }
    crate::sky::frame(dt);
    crate::amb::frame(dt);
    if world::ready() && player::ready() {
        with_hud(|h| h.process());
    }
    if WEAR.get() != g::wear_rev() {
        WEAR.set(g::wear_rev());
        if player::ready() {
            pm().redress();
            rt::spawn(async {
                faces::make(host().upcast(), Some("hero")).await;
                changed();
            });
        }
    }
}
fn with_hud(f: impl FnOnce(&mut Hud)) {
    HUD.with(|h| {
        if let Some(h) = h.borrow_mut().as_mut() {
            f(h)
        }
    });
}
/// Чи вільно ходить Ярина.
pub fn free() -> bool {
    player::ready() && world::ready() && !battle::on_field() && !LOCK.get() && p().active
}
/// Чи доступне місце зараз.
fn usable(u: &Use) -> bool {
    let s = g();
    match &u.act {
        Act::Chest => !s.chest,
        Act::Box { key, need, .. } => !g::found(key) && need.is_none_or(g::found),
        Act::Gate(to) => {
            drop(s);
            crate::tale::open(to)
        }
        Act::Tale(_) | Act::Pick(_) => true,
        Act::Hearth => s.sand == 5,
        Act::Side(i) => g::side_state(&db::db().side[*i].id) < 2 && g::side_open(&db::db().side[*i]),
        Act::Spot(i, k) => {
            let d = &db::db().side[*i];
            g::side_state(&d.id) == 1 && (!d.trail || g::trail(d) == *k)
        }
        _ => true,
    }
}
fn roam(dt: f32) {
    if !free() {
        return;
    }
    gm().time += dt as f64;
    crate::deeds::check();
    if !g().hurt.is_empty() {
        let n = g::recover(false);
        if n > 0 {
            toast(format!("Поранені одужали й повернулися: {n}"));
        }
    }
    let (pos, more) = {
        let p = p();
        (p.pos(), if p.mounted { 1.0 } else { 0.0 })
    };
    let far = |u: &Use| dist2(u.pos.x, u.pos.z, pos.x, pos.z);
    let near = w().uses.iter().filter(|u| far(u) < u.r + more && usable(u)).min_by(|a, b| far(a).total_cmp(&far(b))).cloned();
    with_hud(|h| h.say(near.as_ref().map_or("", |u| &u.label)));
    NEAR.with(|n| *n.borrow_mut() = near);
    crate::keep::follow(dt);
    crate::pet::follow(dt);
    let moved = wm().tick(dt, pos);
    if let Some(to) = moved {
        pm().place(to);
    }
    let lamp = w().dark();
    pm().lamp(lamp);
    if wm().crypt.as_mut().is_some_and(|c: &mut crypt::Crypt| std::mem::take(&mut c.save)) {
        save_soft();
    }
    // межа бою
    let hit = w().sites.iter().find(|(_, s)| s.live && dist2(s.pos.x, s.pos.z, pos.x, pos.z) < s.r).map(|q| *q.0);
    if let Some(id) = hit {
        scene(story::enter(id));
        return;
    }
    if crate::tale::arrived(pos) {
        scene(crate::tale::reach());
        return;
    }
    crate::tale::chatter(dt);
}
thread_local!(static VEIL: RefCell<Option<Gd<ColorRect>>> = const { RefCell::new(None) });
/// Вмикає обраний зсув барв або прибирає його зовсім.
pub fn apply_hues() {
    let k = g::cfg().hues;
    let Some(mut v) = VEIL.with(|v| v.borrow().clone()) else { return };
    v.set_visible(k > 0);
    if let Some(mut m) = v.get_material().and_then(|m| m.try_cast::<ShaderMaterial>().ok()) {
        m.set_shader_parameter("kind", &k.to_variant());
    }
}
/// Зупиняє мандрівку, доки триває сцена.
pub fn scene(f: impl Future<Output = ()> + 'static) {
    if LOCK.replace(true) {
        return;
    }
    {
        let mut p = pm();
        p.active = false;
        p.halt();
    }
    with_hud(|h| h.say(""));
    /// Відпускає гравця, навіть якщо сцену обірвала помилка.
    struct Free;
    impl Drop for Free {
        fn drop(&mut self) {
            LOCK.set(false);
            resume();
        }
    }
    rt::spawn(async move {
        let _free = Free;
        f.await;
    });
}
fn resume() {
    if screens::busy() || battle::on_field() || !player::ready() {
        return;
    }
    pm().active = true;
    if auto().is_none() {
        Input::singleton().set_mouse_mode(input::MouseMode::CAPTURED);
    }
}

fn keys(e: &Gd<InputEvent>) {
    if !battle::calm() {
        return;
    }
    if battle::on_field() {
        battle::input(e);
        return;
    }
    if !free() {
        return;
    }
    if let Ok(m) = e.clone().try_cast::<InputEventMouseMotion>() {
        if Input::singleton().get_mouse_mode() == input::MouseMode::CAPTURED {
            pm().mouse(m.get_relative());
        }
        return;
    }
    let hit = |a: &str| e.is_action_pressed(a);
    if hit("use") {
        if let Some(u) = NEAR.with(|n| n.borrow().clone()) {
            scene(story::interact(u));
        }
    } else if hit("horse") {
        pm().toggle_mount();
    } else if hit("army") {
        snd::play("open", 0.6);
        scene(screens::army());
    } else if hit("map") {
        snd::play("page", 0.8);
        scene(screens::map());
    } else if hit("gear") {
        snd::play("cloth", 0.7);
        scene(screens::gear());
    } else if hit("talents") {
        snd::play("open", 0.6);
        scene(screens::skills());
    } else if hit("deeds") {
        snd::play("page", 0.8);
        scene(crate::annals::open(0));
    } else if hit("pause") {
        scene(pause(true));
    }
}
pub async fn pause(can_save: bool) {
    let was = Input::singleton().get_mouse_mode();
    loop {
        match screens::pause(can_save).await {
            Pause::Save => {
                p().store();
                toast(if g::save() { "Гру збережено" } else { "Не вдалося зберегти гру: перевір вільне місце" });
                break;
            }
            Pause::Settings => {
                let free = screens::settings_free().await;
                wm().quality();
                snd::apply();
                if free {
                    break;
                }
            }
            Pause::Help => screens::help().await,
            Pause::Deeds => crate::annals::open(0).await,
            Pause::Pet => {
                if screens::pets().await {
                    story::pet_way().await;
                    story::pet_path().await;
                }
                save_soft();
                break;
            }
            Pause::Dress => {
                crate::kit::give_all();
                screens::wardrobe(Some("horse")).await;
                save_soft();
                break;
            }
            Pause::Mates => {
                story::mates().await;
                break;
            }
            Pause::Menu => {
                if can_save {
                    p().store();
                    g::save();
                }
                rt::defer(|| {
                    rt::clear();
                    shut();
                    menu();
                });
                // сцену буде зупинено разом із рештою
                std::future::pending::<()>().await;
            }
            Pause::Back => break,
        }
    }
    Input::singleton().set_mouse_mode(was);
}

// ---------- меню ----------
fn menu_do(f: impl Future<Output = ()> + 'static) {
    rt::spawn(async move {
        f.await;
        if let Some(m) = MENU.with(|m| m.borrow().clone()) {
            focus(&m);
        }
    });
}
fn menu() {
    snd::music("menu");
    Input::singleton().set_mouse_mode(input::MouseMode::VISIBLE);
    let mut m = Control::new_alloc();
    under(&m);
    fill(&m);
    m.add_child(&backdrop("res://assets/title.jpg"));
    let mut v = vb(12);
    m.add_child(&v);
    let mut t = TextureRect::new_alloc();
    t.set_texture(&res::<Texture2D>("res://assets/logo.png"));
    t.set_expand_mode(ExpandMode::IGNORE_SIZE);
    t.set_stretch_mode(StretchMode::KEEP_ASPECT_CENTERED);
    min_size(&t, 410.0, 205.0);
    shrink(&t, false);
    pass(&t);
    v.add_child(&t);
    let mut s = label("Сьома застава згоріла. Присяга лишилась.", 24, TEXT);
    outline(&mut s, 8);
    v.add_child(&s);
    v.add_child(&gap(0.0, 18.0));
    let mut add = |t: &str, f: Box<dyn Fn()>| {
        let b = button(t, 330.0, f);
        shrink(&b, false);
        v.add_child(&b);
    };
    if g::has_save() {
        add("Продовжити", Box::new(|| {
            if g::load_game() {
                rt::spawn(begin());
            } else {
                menu_do(async { say("Збереження", "Файл збереження пошкоджено, прочитати його не вдалося. Можна почати нову гру.").await });
            }
        }));
    }
    add("Нова гра", Box::new(|| menu_do(fresh())));
    add("Налаштування", Box::new(|| menu_do(screens::settings())));
    add("Порадник", Box::new(|| menu_do(crate::annals::guide())));
    add(
        "Вступні ролики",
        Box::new(|| {
            menu_do(async {
                screens::reels().await;
                snd::music("menu");
            })
        }),
    );
    add("Керування", Box::new(|| menu_do(screens::help())));
    add("Вийти з гри", Box::new(quit));
    dock(&v, LayoutPreset::CENTER_LEFT, 0);
    v.set_v_grow_direction(GrowDirection::BOTH);
    v.set_offset(Side::LEFT, 84.0);
    v.set_offset(Side::RIGHT, 600.0);
    let mut ver = label(&format!("Built with Fish Audio  ·  Версія {}", db::VERSION), 20, DIM);
    outline(&mut ver, 6);
    m.add_child(&ver);
    dock(&ver, LayoutPreset::BOTTOM_RIGHT, 18);
    ver.set_h_grow_direction(GrowDirection::BEGIN);
    ver.set_v_grow_direction(GrowDirection::BEGIN);
    let mut foot = vb(6);
    m.add_child(&foot);
    dock(&foot, LayoutPreset::TOP_RIGHT, 24);
    foot.set_h_grow_direction(GrowDirection::BEGIN);
    if auto().is_none() {
        crate::files::ask_update(&m.clone().upcast(), move |ver| {
            if foot.is_instance_valid() {
                foot.add_child(&button(&format!("Оновити гру до {ver}"), 300.0, || {
                    crate::files::start_update();
                    quit();
                }));
            }
        });
    }
    focus(&v);
    MENU.with(|x| *x.borrow_mut() = Some(m));
}
/// Меню для знімків перевірки.
pub fn show_menu() {
    menu();
}
async fn fresh() {
    if g::has_save() && talk("Нова гра", "Попереднє збереження буде замінено під час наступного запису. Почати спочатку?", &["Почати", "Відступити"]).await != 0 {
        return;
    }
    if screens::choose().await {
        if auto().is_none() {
            screens::reels().await;
        }
        begin().await;
    }
}
/// Картина для завантаження: володар землі й обрана героїня.
fn omen() -> String {
    let s = g();
    let p = format!("res://assets/loads/{}_{}.jpg", s.land, s.hero);
    if ResourceLoader::singleton().exists(&p) { p } else { "res://assets/title.jpg".into() }
}
fn backdrop(art: &str) -> Gd<Control> {
    let mut c = Control::new_alloc();
    fill(&c);
    pass(&c);
    let mut layer = |t: Gd<Texture2D>, m: StretchMode| {
        let mut r = TextureRect::new_alloc();
        r.set_expand_mode(ExpandMode::IGNORE_SIZE);
        r.set_stretch_mode(m);
        r.set_texture(&t);
        c.add_child(&r);
        fill(&r);
        pass(&r);
    };
    layer(res(art), StretchMode::KEEP_ASPECT_COVERED);
    let mut gt = GradientTexture2D::new_gd();
    gt.set_gradient(&art::gradient(&[(0.0, rgba(0.03, 0.02, 0.03, 0.72)), (0.5, rgba(0.03, 0.02, 0.03, 0.0))]));
    layer(gt.upcast(), StretchMode::SCALE);
    c
}

/// Починає або продовжує гру з поточного стану.
pub async fn begin() {
    kill(MENU.with(|m| m.borrow_mut().take()));
    load_land(true).await;
    let first = {
        let mut s = gm();
        let f = s.stage == 0 && s.time < 1.0;
        if f {
            s.time = 1.0;
        }
        f
    };
    if first && auto().is_none() {
        scene(async {
            say(&g::hero_name(), "Три ночі тому згоріла Сьома застава. Я {вивела~вивів} жменьку людей. Решта лишилася там... і вранці підвелася з попелу.").await;
            say(&g::hero_name(), "До Вільшанки кілька хвилин дорогою. Староста Маркіян має знати, що сюди сунуть попільники. Кінь поруч, біля воза.").await;
        });
    }
}
/// Завантажує землю зі стану гри. Попередня звільняється.
pub async fn load_land(first: bool) {
    LOCK.set(true);
    if player::ready() {
        pm().active = false;
    }
    let mut c = Control::new_alloc();
    ui_root().add_child(&c);
    fill(&c);
    c.add_child(&backdrop(&omen()));
    let ld = Loader::new(c, if first { "Готую портрети" } else { "Дорога між землями" });
    rt::frames(2).await;
    HUD.with(|h| *h.borrow_mut() = None);
    crate::keep::drop_all();
    crate::pet::drop_all();
    player::put(None);
    world::put(None);
    rt::next_frame().await;
    if first {
        faces::make(host().upcast(), None).await;
    }
    ld.step(0.12, "Креслю землю").await;
    let land = g().land;
    let x = World::build(land, host().upcast(), &ld).await;
    let (r, def) = (x.root.clone(), x.def);
    // земля могла змінитися відтоді, як гру збережено: тоді стаємо біля каменя мандрів
    let at = g().pos;
    if let Some(q) = x.shelter_from(at) {
        let mut s = gm();
        s.pos = q;
        s.horse = [q[0] + 2.2, q[1] + 1.2];
    }
    world::put(Some(x));
    player::put(Some(Player::new(&r, def.riding)));
    if g().land != "crypt" {
        // кругла мапа внизу бере готову карту землі
        let t0 = std::time::Instant::now();
        wm().map();
        if auto().is_some() {
            godot_print!("MAP {} мс", t0.elapsed().as_millis());
        }
    }
    WEAR.set(g::wear_rev());
    p().cam.clone().make_current();
    HUD.with(|h| *h.borrow_mut() = Some(Hud::new()));
    rt::frames(2).await;
    ld.done();
    snd::music(&def.music);
    PTS.set(g::free_points());
    LOCK.set(false);
    resume();
    if !first {
        toast(def.title.clone());
    }
}
/// Перехід порталом.
pub async fn go_land(to: &'static str) {
    snd::play("magic", 0.9);
    let from = g().land;
    let (x, z, yaw) = match (to, from.s()) {
        ("city", "crypt") => (30.0, -28.0, PI),
        ("crypt", _) => (0.0, 31.0, 0.0),
        _ => crate::wild::arrive(to, &from).unwrap(),
    };
    {
        let mut s = gm();
        s.land = to.into();
        s.pos = [x, z];
        s.yaw = yaw;
        s.horse = [x + 3.0, z - 1.0];
    }
    load_land(false).await;
    // далі ще триває сцена переходу
    LOCK.set(true);
    pm().active = false;
    if to == "city" && g().city == 0 {
        gm().city = 1;
        changed();
        say(&g::hero_name(), "Туман такий густий, що чути, як він дихає. І десь угорі горить один ліхтар. Отже, хтось живий.").await;
    }
    if to == "snow" && g().snow == 0 {
        gm().snow = 1;
        changed();
        say(&g::hero_name(), "Холод такий чистий, що дзвенить. Унизу дим із коминів, а вгорі замок, якого в жодній мапі немає. Почну з диму.").await;
    }
    if to == "bog" && g().bog == 0 {
        gm().bog = 1;
        changed();
        say(&g::hero_name(), "Тихо. Навіть жаби мовчать, ніби хтось підняв руку й попросив зачекати. На заході видно ліхтарі. Піду стежкою, і тільки стежкою.").await;
    }
    if to == "sand" && g().sand == 0 {
        gm().sand = 1;
        changed();
        say(&g::hero_name(), "Повітря б'є в обличчя, як із печі. На обрії стоїть дим, рівний, мов щогла. Той самий запах, що й тієї ночі. Отже, сюди.").await;
    }
    crate::tale::hello().await;
    save_soft();
}
pub fn travel(k: usize) {
    let s = &w().def.stones[k];
    let mut p = pm();
    if p.mounted {
        p.toggle_mount();
    }
    p.place(crate::terrain::on(s.x + 1.8, s.z + 1.8) + v3(0.0, 0.2, 0.0));
    p.horse.set_position(crate::terrain::on(s.x + 4.0, s.z + 3.0));
    let at = p.pos();
    drop(p);
    wm().follow(at, true);
    snd::play("magic", 0.9);
    save_soft();
}
/// Якщо з'явилося нове очко талантів, показує вікно рівня.
pub async fn spend() {
    if g::free_points() > PTS.get() {
        screens::level_up().await;
    }
    PTS.set(g::free_points());
}

/// Проводить бій і повертає гравця до мандрівки.
pub async fn fight(id: Id) -> Outcome {
    if p().mounted {
        pm().toggle_mount();
    }
    let show = |on: bool| {
        crate::keep::hide(!on);
        crate::pet::hide(!on);
        with_hud(|h| h.root.set_visible(on));
        let p = p();
        p.body.clone().set_visible(on);
        p.horse.clone().set_visible(on && p.riding);
        w().sites[&id].node.clone().set_visible(on);
    };
    show(false);
    snd::music(match id.s() {
        "c_lady" | "s_throne" | "s_lake" | "b_heart" | "d_wyrm" | "d_queen" => "boss",
        q if q.ends_with("_boss") || q == "last" => "boss",
        "fort" | "c_crypt" | "s_wall" | "s_yard" | "b_dam" | "b_nest" | "d_salt" | "d_glass" | "d_gate" => "battle2",
        _ => "battle1",
    });
    let fast = check::fast();
    battle::start(id, SIEGE.get(), if fast > 1.0 { fast } else { g::cfg().bspeed as f32 }, fast > 1.0);
    let r = battle::outcome().await;
    battle::close();
    p().cam.clone().make_current();
    show(true);
    snd::music(&w().def.music);
    r
}
use godot::builtin::Side;
/// Для перевірок: зупиняє або відпускає мандрівку.
pub fn lock(on: bool) {
    LOCK.set(on);
}
/// Скільки повідомлень зараз угорі.
pub fn toasts() -> i32 {
    HUD.with(|h| h.borrow().as_ref().map_or(0, |h| h.toasts()))
}
/// Для перевірок: сховати або показати рамку мандрівки.
pub fn show_hud(on: bool) {
    with_hud(|h| h.root.set_visible(on));
}
