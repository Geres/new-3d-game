//! Музика та звуки.
use crate::g::cfg;
use crate::util::*;
use godot::classes::*;
use godot::global::linear_to_db;
use godot::prelude::*;
use std::cell::RefCell;
use std::collections::HashMap;

struct Snd {
    music: Gd<AudioStreamPlayer>,
    now: String,
    pool: Vec<Gd<AudioStreamPlayer>>,
    cache: HashMap<String, Gd<AudioStream>>,
}
thread_local!(static S: RefCell<Option<Snd>> = const { RefCell::new(None) });

pub fn setup(host: &mut Gd<Node>) {
    let mut add = || {
        let p = AudioStreamPlayer::new_alloc();
        host.add_child(&p);
        p
    };
    let s = Snd { music: add(), pool: (0..10).map(|_| add()).collect(), now: String::new(), cache: HashMap::new() };
    S.with(|x| *x.borrow_mut() = Some(s));
}
pub fn drop_all() {
    S.with(|x| *x.borrow_mut() = None);
}
fn with(f: impl FnOnce(&mut Snd)) {
    S.with(|x| {
        if let Some(s) = x.borrow_mut().as_mut() {
            f(s)
        }
    });
}
fn db(v: f32) -> f32 {
    linear_to_db(v.max(0.0001) as f64) as f32
}
/// Застосовує гучність музики з налаштувань.
pub fn apply() {
    with(|s| s.music.set_volume_db(db(cfg().music * 0.6)));
}
pub fn music(n: &str) {
    apply();
    with(|s| {
        if s.now == n {
            return;
        }
        s.now = n.into();
        let mut st: Gd<AudioStreamOggVorbis> = res(&format!("res://assets/music/{n}.ogg"));
        st.set_loop(n != "victory");
        s.music.set_stream(&st);
        s.music.play();
    });
}
/// Група звуків: щоразу грає випадковий із варіантів.
fn set(n: &str) -> &[&str] {
    match n {
        "step" => &["footstep_grass_000", "footstep_grass_001", "footstep_grass_002", "footstep_grass_003", "footstep_grass_004"],
        "hoof" => &["impactSoft_medium_000", "impactSoft_medium_001", "impactSoft_medium_002"],
        "blade" => &["knifeSlice", "knifeSlice2", "impactMetal_medium_000", "impactMetal_medium_001", "impactMetal_medium_002"],
        "hurt" => &["impactPunch_medium_000", "impactPunch_medium_001", "impactPunch_medium_002"],
        "fall" => &["impactSoft_heavy_000", "impactSoft_heavy_001"],
        "bow" => &["drawKnife1", "drawKnife2"],
        "arrow" => &["impactWood_light_000", "impactWood_light_001"],
        "coins" => &["handleCoins", "handleCoins2"],
        "page" => &["bookFlip1", "bookFlip2", "bookFlip3"],
        "click" => &["click_001", "click_002"],
        "move" => &["select_001"],
        "error" => &["error_004"],
        "ok" => &["confirmation_001"],
        "magic" => &["glass_001", "glass_002"],
        "fire" => &["impactMining_000", "impactMining_001"],
        "chest" => &["creak1"],
        "open" => &["bookOpen"],
        "close" => &["bookClose"],
        "horn" => &["impactBell_heavy_000"],
        "turn" => &["pluck_001"],
        "cloth" => &["cloth1", "cloth2"],
        "wood" => &["impactPlank_medium_000"],
        _ => &[],
    }
}
pub fn play(n: &str, vol: f32) {
    pitched(n, vol, 1.0);
}
pub fn pitched(n: &str, vol: f32, pitch: f32) {
    let l = set(n);
    if l.is_empty() {
        godot_error!("немає звуку {n}");
        return;
    }
    let nm = pick(l);
    with(|s| {
        let st = s.cache.entry(nm.into()).or_insert_with(|| res(&format!("res://assets/sfx/{nm}.ogg"))).clone();
        if let Some(p) = s.pool.iter_mut().find(|p| !p.is_playing()) {
            p.set_stream(&st);
            p.set_volume_db(db(vol * cfg().sfx));
            p.set_pitch_scale(pitch * rr(0.94, 1.06));
            p.play();
        }
    });
}
