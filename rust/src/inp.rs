//! Керування: клавіатура з мишею та геймпад. Підказки змінюються під пристрій.
use godot::classes::*;
use godot::global::{JoyAxis, JoyButton, Key, MouseButton};
use godot::prelude::*;
use std::cell::Cell;

thread_local! {
    static PAD: Cell<bool> = const { Cell::new(false) };
    static REV: Cell<u32> = const { Cell::new(0) };
}
pub fn pad() -> bool {
    PAD.get()
}
/// Чи це Steam Deck: там мишею часто прикидається палець.
pub fn deck() -> bool {
    std::env::var("SteamDeck").is_ok_and(|v| v == "1") || std::env::var("DECK").is_ok()
}
pub fn set_pad(p: bool) {
    if PAD.get() != p {
        PAD.set(p);
        REV.set(REV.get() + 1);
        crate::ui::refresh_hints();
    }
}

struct Bind {
    key: &'static [Key],
    btn: Option<JoyButton>,
    axis: Option<(JoyAxis, f32)>,
    mouse: Option<MouseButton>,
}
fn bind(a: &str, b: Bind) {
    let mut m = InputMap::singleton();
    if !m.has_action(a) {
        m.add_action_ex(a).deadzone(0.25).done();
    }
    for k in b.key {
        let mut e = InputEventKey::new_gd();
        e.set_physical_keycode(*k);
        m.action_add_event(a, &e);
    }
    if let Some(x) = b.btn {
        let mut e = InputEventJoypadButton::new_gd();
        e.set_button_index(x);
        e.set_device(-1);
        m.action_add_event(a, &e);
    }
    if let Some((x, d)) = b.axis {
        let mut e = InputEventJoypadMotion::new_gd();
        e.set_axis(x);
        e.set_axis_value(d);
        e.set_device(-1);
        m.action_add_event(a, &e);
    }
    if let Some(x) = b.mouse {
        let mut e = InputEventMouseButton::new_gd();
        e.set_button_index(x);
        e.set_device(-1);
        m.action_add_event(a, &e);
    }
}

pub fn setup() {
    let k = |a: &str, key: &'static [Key], btn: Option<JoyButton>| bind(a, Bind { key, btn, axis: None, mouse: None });
    let ax = |a: &str, key: &'static [Key], x: JoyAxis, d: f32| bind(a, Bind { key, btn: None, axis: Some((x, d)), mouse: None });
    ax("fwd", &[Key::W, Key::UP], JoyAxis::LEFT_Y, -1.0);
    ax("back", &[Key::S, Key::DOWN], JoyAxis::LEFT_Y, 1.0);
    ax("left", &[Key::A, Key::LEFT], JoyAxis::LEFT_X, -1.0);
    ax("right", &[Key::D, Key::RIGHT], JoyAxis::LEFT_X, 1.0);
    ax("cam_l", &[], JoyAxis::RIGHT_X, -1.0);
    ax("cam_r", &[], JoyAxis::RIGHT_X, 1.0);
    ax("cam_u", &[], JoyAxis::RIGHT_Y, -1.0);
    ax("cam_d", &[], JoyAxis::RIGHT_Y, 1.0);
    k("use", &[Key::E], Some(JoyButton::A));
    bind("sprint", Bind { key: &[Key::SHIFT], btn: Some(JoyButton::LEFT_STICK), axis: Some((JoyAxis::TRIGGER_RIGHT, 1.0)), mouse: None });
    k("horse", &[Key::F], Some(JoyButton::Y));
    k("army", &[Key::TAB, Key::I], Some(JoyButton::X));
    k("pause", &[Key::ESCAPE], Some(JoyButton::START));
    bind("b_ok", Bind { key: &[Key::ENTER], btn: Some(JoyButton::A), axis: None, mouse: Some(MouseButton::LEFT) });
    bind("b_back", Bind { key: &[Key::ESCAPE], btn: Some(JoyButton::B), axis: None, mouse: Some(MouseButton::RIGHT) });
    k("b_book", &[Key::C], Some(JoyButton::X));
    k("b_wait", &[Key::SPACE], Some(JoyButton::Y));
    k("b_def", &[Key::F], Some(JoyButton::LEFT_SHOULDER));
    ax("b_side", &[Key::R], JoyAxis::TRIGGER_LEFT, 1.0);
    k("b_abil", &[Key::V], Some(JoyButton::RIGHT_SHOULDER));
    k("b_auto", &[Key::B], Some(JoyButton::RIGHT_STICK));
    k("b_speed", &[Key::X], Some(JoyButton::LEFT_STICK));
    ax("b_pet", &[Key::G], JoyAxis::TRIGGER_RIGHT, 1.0);
    k("b_info", &[Key::T], Some(JoyButton::BACK));
    ax("b_deal", &[Key::Z], JoyAxis::RIGHT_Y, -1.0);
    // задні кнопки, якщо Steam передає їх грі
    for p in [JoyButton::PADDLE1, JoyButton::PADDLE2, JoyButton::PADDLE3, JoyButton::PADDLE4] {
        k("b_info", &[], Some(p));
    }
    k("map", &[Key::M], Some(JoyButton::BACK));
    k("talents", &[Key::K], Some(JoyButton::DPAD_UP));
    k("deeds", &[Key::J], Some(JoyButton::DPAD_LEFT));
    k("gear", &[Key::U], Some(JoyButton::DPAD_DOWN));
    k("b_rl", &[Key::Q], None);
    k("b_rr", &[Key::E], None);
    k("b_up", &[], Some(JoyButton::DPAD_UP));
    k("b_dn", &[], Some(JoyButton::DPAD_DOWN));
    k("b_lf", &[], Some(JoyButton::DPAD_LEFT));
    k("b_rt", &[], Some(JoyButton::DPAD_RIGHT));
    for (a, b) in [("ui_accept", JoyButton::A), ("ui_cancel", JoyButton::B)] {
        let has = InputMap::singleton().action_get_events(a).iter_shared().any(|e| e.try_cast::<InputEventJoypadButton>().is_ok());
        if !has {
            k(a, &[], Some(b));
        }
    }
}

/// Стежить, чим грають: геймпадом чи мишею з клавіатурою.
pub fn watch(e: &Gd<InputEvent>) {
    if e.clone().try_cast::<InputEventJoypadButton>().is_ok() || e.clone().try_cast::<InputEventJoypadMotion>().is_ok_and(|m| m.get_axis_value().abs() > 0.4) {
        set_pad(true);
    } else if e.clone().try_cast::<InputEventScreenTouch>().is_ok() || e.clone().try_cast::<InputEventScreenDrag>().is_ok() || (e.get_device() == -1 || deck()) && e.clone().try_cast::<InputEventMouse>().is_ok() {
        // дотик не змінює підказок: у руках лишається геймпад
    } else if e.clone().try_cast::<InputEventKey>().is_ok() || e.clone().try_cast::<InputEventMouseButton>().is_ok() || e.clone().try_cast::<InputEventMouseMotion>().is_ok_and(|m| m.get_relative().length() > 3.0) {
        set_pad(false);
    }
}

/// Назва кнопки для підказки.
pub fn key(a: &str) -> &'static str {
    let (k, p) = match a {
        "use" => ("E", "A"),
        "sprint" => ("Shift", "RT"),
        "horse" => ("F", "Y"),
        "army" => ("Tab", "X"),
        "pause" => ("Esc", "≡"),
        "b_ok" => ("ЛКМ", "A"),
        "b_back" => ("ПКМ", "B"),
        "b_book" => ("C", "X"),
        "b_wait" => ("Пробіл", "Y"),
        "b_def" => ("F", "LB"),
        "b_side" => ("R", "LT"),
        "b_abil" => ("V", "RB"),
        "b_auto" => ("B", "R3"),
        "b_speed" => ("X", "L3"),
        "b_pet" => ("G", "RT"),
        "b_deal" => ("Z", "R↑"),
        "b_info" => ("T", "⧉"),
        "map" => ("M", "⧉"),
        "talents" => ("K", "↑"),
        "gear" => ("U", "↓"),
        "deeds" => ("J", "←"),
        "ui_accept" => ("Enter", "A"),
        "ui_cancel" => ("Esc", "B"),
        _ => ("?", "?"),
    };
    if pad() { p } else { k }
}

/// Вібрація геймпада: слабкий і сильний мотори, секунди. Мовчить, коли грають мишею або її вимкнено.
pub fn rumble(weak: f32, strong: f32, sec: f32) {
    if !pad() || !crate::g::cfg().rumble {
        return;
    }
    let mut i = Input::singleton();
    // слабший поштовх не перебиває сильнішого, що ще триває
    let now = crate::rt::now();
    let (end, was) = SHAKE.get();
    if now < end && weak.max(strong) < was {
        return;
    }
    SHAKE.set((now + sec as f64, weak.max(strong)));
    for d in i.get_connected_joypads().iter_shared() {
        i.start_joy_vibration_ex(d as i32, weak.clamp(0.0, 1.0), strong.clamp(0.0, 1.0)).duration(sec).done();
    }
}
thread_local!(static SHAKE: Cell<(f64, f32)> = const { Cell::new((0.0, 0.0)) });
