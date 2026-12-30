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
    beds: Vec<Bed>,
}
/// Довгий звук світу: дощ, вітер, птахи.
struct Bed {
    id: &'static str,
    p: Gd<AudioStreamPlayer>,
    v: f32,
}
thread_local!(static S: RefCell<Option<Snd>> = const { RefCell::new(None) });

pub fn setup(host: &mut Gd<Node>) {
    let mut add = || {
        let p = AudioStreamPlayer::new_alloc();
        host.add_child(&p);
        p
    };
    let s = Snd { music: add(), pool: (0..16).map(|_| add()).collect(), now: String::new(), cache: HashMap::new(), beds: vec![] };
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
    // поки хтось говорить, музика тихіша
    let talk = VOICE.with(|v| v.borrow().is_some());
    let to = cfg().music * if talk { 0.27 } else { 0.6 };
    if talk {
        VOICE.with(|v| {
            if let Some(v) = v.borrow_mut().as_mut().filter(|v| v.is_instance_valid()) {
                v.set_volume_db(db(cfg().voice));
            }
        });
    }
    with(|s| s.music.set_volume_db(db(to)));
}
pub fn music(n: &str) {
    apply();
    with(|s| {
        if s.now == n {
            return;
        }
        s.now = n.into();
        // земля без музики: чути лише світ довкола
        if n.is_empty() {
            s.music.stop();
            return;
        }
        let mut st = crate::files::sound("music", n);
        st.set_loop(n != "victory");
        s.music.set_stream(&st);
        s.music.play();
    });
}
/// Плавно веде довгі звуки до бажаної гучності; чого немає в списку, те стихає.
pub fn beds(dt: f32, want: &[(&'static str, f32)]) {
    let own = cfg().sfx;
    with(|s| {
        for (id, v) in want {
            if *v > 0.004 && !s.beds.iter().any(|b| b.id == *id) {
                let mut st = crate::files::sound("sounds", id);
                st.set_loop(true);
                let mut p = AudioStreamPlayer::new_alloc();
                s.music.get_parent().unwrap().add_child(&p);
                p.set_stream(&st);
                p.set_volume_db(-80.0);
                p.play_ex().from_position(rr(0.0, st.get_length() as f32 * 0.9)).done();
                s.beds.push(Bed { id, p, v: 0.0 });
            }
        }
        s.beds.retain_mut(|b| {
            let to = want.iter().find(|q| q.0 == b.id).map_or(0.0, |q| q.1);
            b.v += (to - b.v) * (1.0 - (-dt / 1.3).exp());
            b.p.set_volume_db(db(b.v * own));
            let on = b.v > 0.003 || to > 0.004;
            if !on {
                b.p.queue_free();
            }
            on
        });
    });
}
/// Які довгі звуки зараз чути.
pub fn heard() -> Vec<(&'static str, f32)> {
    let mut l = vec![];
    with(|s| l = s.beds.iter().map(|b| (b.id, b.v)).collect());
    l
}
/// Усі назви груп: для перевірки, що кожен файл на місці.
pub const ALL: [&str; 46] = [
    "step", "hoof", "blade", "hurt", "fall", "bow", "arrow", "coins", "page", "click", "error", "ok", "magic", "fire", "chest", "thunder", "horn", "cloth", "wood", "step_snow", "step_stone", "step_sand", "step_wood", "step_water",
    "hoof_stone", "v_growl", "v_roar", "v_beast", "v_screech", "v_hiss", "v_moan", "v_croak", "v_stone", "v_buzz", "v_ghost", "heavy", "whoosh", "xbow", "clank", "v_crow", "v_sparrow", "purr", "s_ice", "s_zap", "s_burn", "s_leaves",
];
pub fn there(n: &str) -> bool {
    !set(n).is_empty() && set(n).iter().all(|f| ResourceLoader::singleton().exists(&format!("res://assets/sfx/{f}.ogg")) || crate::files::home().join(format!("sounds/{f}.ogg")).exists())
}
/// Група звуків: щоразу грає випадковий із варіантів.
fn set(n: &str) -> &[&str] {
    match n {
        "step" => &["footstep_grass_000", "footstep_grass_001", "footstep_grass_002", "footstep_grass_003", "footstep_grass_004"],
        "hoof" => &["impactSoft_medium_000", "impactSoft_medium_001", "impactSoft_medium_002"],
        "blade" => &["knifeSlice", "knifeSlice2", "impactMetal_medium_000", "impactMetal_medium_001", "impactMetal_medium_002"],
        "hurt" => &["impactPunch_medium_000", "impactPunch_medium_001", "impactPunch_medium_002"],
        "fall" => &["impactSoft_heavy_000", "impactSoft_heavy_001"],
        "bow" => &["bowshot0", "bowshot1"],
        "draw" => &["drawKnife1", "drawKnife2"],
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
        "thunder" => &["thunder"],
        "horn" => &["impactBell_heavy_000"],
        "turn" => &["pluck_001"],
        "cloth" => &["cloth1", "cloth2"],
        "wood" => &["impactPlank_medium_000"],
        "step_snow" => &["step_snow0", "step_snow1", "step_snow2", "step_snow3"],
        "step_stone" => &["step_stone0", "step_stone1", "step_stone2", "step_stone3"],
        "step_sand" => &["step_sand0", "step_sand1", "step_sand2", "step_sand3"],
        "step_wood" => &["step_wood0", "step_wood1", "step_wood2", "step_wood3"],
        "step_water" => &["step_water0", "step_water1", "step_water2", "step_water3"],
        "hoof_stone" => &["hoof_stone0", "hoof_stone1", "hoof_stone2", "hoof_stone3"],
        "v_growl" => &["v_growl0", "v_growl1"],
        "v_roar" => &["v_roar0", "v_roar1"],
        "v_beast" => &["v_beast0", "v_beast1"],
        "v_screech" => &["v_screech0", "v_screech1"],
        "v_moan" => &["v_moan0", "v_moan1"],
        "v_stone" => &["v_stone0", "v_stone1"],
        "v_hiss" => &["v_hiss"],
        "v_croak" => &["v_croak"],
        "v_buzz" => &["v_buzz"],
        "v_ghost" => &["v_ghost"],
        "v_crow" => &["v_crow0", "v_crow1", "v_crow2"],
        "v_sparrow" => &["v_sparrow0", "v_sparrow1", "v_sparrow2"],
        "heavy" => &["heavy0", "heavy1"],
        "whoosh" => &["whoosh0", "whoosh1"],
        "xbow" => &["xbow0", "xbow1"],
        "clank" => &["clank0", "clank1"],
        "s_heal" => &["s_heal"],
        "s_holy" => &["s_holy"],
        "s_ice" => &["s_ice"],
        "s_dark" => &["s_dark"],
        "s_burn" => &["s_burn"],
        "s_zap" => &["s_zap"],
        "s_leaves" => &["s_leaves"],
        "purr" => &["purr"],
        _ => &[],
    }
}
/// Файл голосу для репліки з огляду на обраного героя.
pub fn said(key: &str) -> Option<String> {
    let kind = if crate::g::hero().man { "m" } else { "f" };
    let who = crate::g::g().hero;
    [format!("{key}.{}", who.s()), format!("{key}.{kind}"), key.to_string()].into_iter().map(|k| format!("res://assets/voice/{k}.ogg")).find(|p| ResourceLoader::singleton().exists(p))
}
/// Чи хтось зараз говорить і яка гучність музики: для перевірки.
pub fn talking() -> (bool, f32) {
    let mut v = 0.0;
    with(|s| v = s.music.get_volume_db());
    (VOICE.with(|v| v.borrow().is_some()), v)
}
/// Голос репліки, якщо її вже озвучено: `voice/<ключ>.ogg`. Коли слова залежать від героя, `<ключ>.f.ogg` для жінок, `<ключ>.m.ogg` для чоловіків, `<ключ>.<герой>.ogg` там, де звучить ім'я.
pub fn speak(key: &str) {
    hush();
    let Some(p) = said(key) else { return };
    with(|s| {
        let mut a = AudioStreamPlayer::new_alloc();
        s.music.get_parent().unwrap().add_child(&a);
        a.set_stream(&res::<AudioStream>(&p));
        // повз `hush`: гравець не спиняє себе сам, лише повертає музиці гучність
        let me = a.instance_id();
        a.connect("finished", &Callable::from_fn("said", move |_: &[&Variant]| {
            if VOICE.with(|v| v.borrow().as_ref().is_some_and(|v| v.instance_id_unchecked() == me)) {
                hush();
            }
        }));
        a.play();
        VOICE.with(|v| *v.borrow_mut() = Some(a));
    });
    apply();
}
/// Спиняє голос.
pub fn hush() {
    let old = VOICE.with(|v| v.borrow_mut().take());
    if old.is_some() {
        kill(old.filter(|v| v.is_instance_valid()));
        apply();
    }
}
thread_local!(static VOICE: std::cell::RefCell<Option<Gd<AudioStreamPlayer>>> = const { std::cell::RefCell::new(None) });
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
        let st = s.cache.entry(nm.into()).or_insert_with(|| crate::files::sound("sounds", nm).upcast()).clone();
        if let Some(p) = s.pool.iter_mut().find(|p| !p.is_playing()) {
            p.set_stream(&st);
            p.set_volume_db(db(vol * cfg().sfx));
            p.set_pitch_scale(pitch * rr(0.94, 1.06));
            p.play();
        }
    });
}
