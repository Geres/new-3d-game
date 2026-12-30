//! Відкрита структура гри. Поруч із файлом запуску лежать теки:
//! `data` — таблиці, `packs` — моделі по розділах, `music` і `sounds` — звичайні ogg,
//! `mods` — зміни гравця з такими самими теками всередині; оновлення їх не чіпають.
use crate::util::*;
use godot::classes::*;
use godot::prelude::*;
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::cell::RefCell;
use std::path::PathBuf;

thread_local!(static BAD: RefCell<Vec<String>> = const { RefCell::new(vec![]) });

/// Тека гри. На Mac усе вбудовано в саму програму, а `mods` лежить у теці користувача: ~/Library/Application Support/PopilIPrysiaha.
pub fn home() -> PathBuf {
    if cfg!(any(target_os = "macos", target_os = "ios")) {
        return PathBuf::from(Os::singleton().get_user_data_dir().to_string());
    }
    std::env::current_exe().ok().and_then(|p| p.parent().map(|p| p.to_path_buf())).unwrap_or_default()
}
fn bad(t: String) {
    godot_warn!("{t}");
    BAD.with(|b| b.borrow_mut().push(t));
}
/// Помилки у файлах, про які треба сказати гравцеві.
pub fn take_bad() -> Vec<String> {
    BAD.with(|b| std::mem::take(&mut *b.borrow_mut()))
}

/// Під'єднує розділи моделей, а після них `mods/*.pck`: пізніші файли замінюють попередні.
pub fn open_packs() {
    for (dir, new) in [("packs", false), ("mods", true)] {
        let Ok(l) = std::fs::read_dir(home().join(dir)) else { continue };
        let mut l: Vec<PathBuf> = l.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "pck")).collect();
        l.sort();
        for p in l {
            if !ProjectSettings::singleton().load_resource_pack_ex(&*p.to_string_lossy()).replace_files(new).done() {
                bad(format!("Файл {dir}/{} пошкоджено. Онови гру", p.file_name().unwrap_or_default().to_string_lossy()));
            }
        }
    }
}
/// Чи на місці моделі та шрифти: без них грати неможливо.
pub fn whole() -> bool {
    let r = ["fonts/Alegreya.ttf", "chars", "animals", "nature", "village", "props", "icons"];
    r.iter().all(|p| if p.contains('.') { ResourceLoader::singleton().exists(&format!("res://assets/{p}")) } else { DirAccess::dir_exists_absolute(&format!("res://assets/{p}")) })
}

/// Накладає зміни: об'єкти зливаються за ключами, решта замінюється.
fn merge(a: &mut Value, b: Value) {
    match (a, b) {
        (Value::Object(a), Value::Object(b)) => {
            for (k, v) in b {
                match a.get_mut(&k) {
                    Some(x) if x.is_object() && v.is_object() => merge(x, v),
                    _ => {
                        a.insert(k, v);
                    }
                }
            }
        }
        (a, b) => *a = b,
    }
}
fn read(p: &str) -> Option<String> {
    let t = std::fs::read_to_string(home().join(p)).ok()?;
    Some(t.trim_start_matches('\u{feff}').into())
}
/// Таблиця: файл із `data`, поверх нього `mods/data`. Якщо файл зіпсовано, гра бере вбудовану копію.
pub fn table<T: DeserializeOwned>(n: &str, own: &str, open: bool) -> T {
    let inner = || serde_json::from_str::<T>(own).unwrap_or_else(|e| panic!("{n}.json: {e}"));
    if !open {
        return inner();
    }
    let (p, q) = (format!("data/{n}.json"), format!("mods/data/{n}.json"));
    let mut base = read(&p);
    if let Some(t) = &base
        && let Err(e) = serde_json::from_str::<T>(t)
    {
        bad(format!("{p}: {}", tell(&e)));
        base = None;
    }
    if let Some(m) = read(&q) {
        let mut v: Value = serde_json::from_str(base.as_deref().unwrap_or(own)).unwrap();
        match serde_json::from_str::<Value>(&m) {
            Err(e) => bad(format!("{q}: {}", tell(&e))),
            Ok(m) => {
                merge(&mut v, m);
                match serde_json::from_value::<T>(v) {
                    Ok(t) => return t,
                    Err(e) => bad(format!("{q}: {}", tell(&e))),
                }
            }
        }
    }
    base.map_or_else(inner, |t| serde_json::from_str(&t).unwrap())
}
/// Помилка читання людською мовою.
fn tell(e: &serde_json::Error) -> String {
    let at = if e.line() > 0 { format!("рядок {}, місце {}: ", e.line(), e.column()) } else { String::new() };
    let t = e.to_string();
    let t = t.split(" at line").next().unwrap_or_default();
    let why = match e.classify() {
        serde_json::error::Category::Eof => "файл обірвано, бракує дужки".into(),
        serde_json::error::Category::Syntax => format!("зайва або пропущена кома, лапка чи дужка ({t})"),
        _ => format!("не те значення ({t})"),
    };
    format!("{at}{why}")
}
/// Таблиці читаються, але не сходяться між собою.
pub fn mismatch(t: String) {
    bad(format!("Таблиці не узгоджено: {t}"));
}

/// Музика або звук: спершу `mods`, далі тека гри, далі вбудований.
pub fn sound(dir: &str, n: &str) -> Gd<AudioStreamOggVorbis> {
    for p in [format!("mods/{dir}/{n}.ogg"), format!("{dir}/{n}.ogg")] {
        let p = home().join(p);
        if p.exists() {
            match AudioStreamOggVorbis::load_from_file(&*p.to_string_lossy()) {
                Some(s) => return s,
                None => bad(format!("{dir}/{n}.ogg не читається")),
            }
        }
    }
    let inner = format!("res://assets/{}/{n}.ogg", if dir == "sounds" { "sfx" } else { dir });
    if ResourceLoader::singleton().exists(&inner) {
        return res(&inner);
    }
    bad(format!("Бракує файлу {dir}/{n}.ogg"));
    AudioStreamOggVorbis::new_gd()
}

/// На Windows меню саме питає, чи є новіша збірка; на Steam Deck це робить лаунчер.
pub fn ask_update(host: &Gd<Node>, found: impl FnOnce(String) + 'static) {
    let tool = home().join("Onovyty-hru.cmd");
    if !cfg!(target_os = "macos") && (!cfg!(windows) || !tool.exists()) {
        return;
    }
    let mut h = HttpRequest::new_alloc();
    h.set_timeout(6.0);
    host.clone().add_child(&h);
    let mut found = Some(found);
    let done = Callable::from_fn("found", move |a: &[&Variant]| {
        let body = a.get(3).and_then(|b| b.try_to::<PackedByteArray>().ok()).map(|b| b.to_vec()).unwrap_or_default();
        let Ok(v) = serde_json::from_slice::<Value>(&body) else { return };
        let new = v.get("ver").and_then(|v| v.as_str()).unwrap_or_default();
        if newer(new, crate::db::VERSION)
            && let Some(f) = found.take()
        {
            f(new.into());
        }
    });
    h.connect("request_completed", &done);
    h.request("https://github.com/Geres/new-3d-game/releases/download/latest/version.json");
}
fn newer(a: &str, b: &str) -> bool {
    let n = |s: &str| s.split('.').map(|x| x.parse::<i32>().unwrap_or(0)).collect::<Vec<_>>();
    n(a) > n(b)
}
/// Запускає оновлення окремим вікном; гра має після цього закритися.
pub fn start_update() {
    if cfg!(target_os = "macos") {
        // на Mac гра цілком в одному файлі: відкриваємо завантаження у браузері
        Os::singleton().shell_open("https://github.com/Geres/new-3d-game/releases/download/latest/PopilIPrysiaha-Mac.zip");
        return;
    }
    Os::singleton().shell_open(&*home().join("Onovyty-hru.cmd").to_string_lossy());
}

// ---------- розкладання на розділи ----------
/// До якого розділу належить файл.
fn part(p: &str) -> &'static str {
    match p.strip_prefix("res://assets/").and_then(|p| p.split('/').next()) {
        Some("chars" | "anims" | "weapons") => "characters",
        Some("animals" | "beasts") => "animals",
        Some("nature") => "nature",
        Some("village") => "village",
        Some("props") => "props",
        Some("voice" | "film") => "voice",
        Some("music" | "sfx") => "",
        Some(_) => "interface",
        None => "core",
    }
}
fn walk(dir: &str, out: &mut Vec<String>) {
    let Some(mut d) = DirAccess::open(dir) else { return };
    d.set_include_hidden(true);
    for f in d.get_files().as_slice() {
        out.push(format!("{}/{f}", dir.trim_end_matches('/')).replace("res:/", "res://").replace("res:///", "res://"));
    }
    for s in d.get_directories().as_slice() {
        walk(&if dir == "res://" { format!("res://{s}") } else { format!("{dir}/{s}") }, out);
    }
}
/// Розкладає повну збірку на `core.pck` і розділи. Викликається зі збірки: `--check=split`.
pub fn split(out: &str) {
    let mut all = vec![];
    walk("res://", &mut all);
    all.sort();
    // імпортований файл іде туди, де лежить його оригінал
    let mut home_of = std::collections::HashMap::new();
    for p in all.iter().filter(|p| p.ends_with(".import")) {
        let t = FileAccess::get_file_as_string(p.as_str()).to_string();
        for q in t.split('"').filter(|q| q.starts_with("res://.godot/")) {
            home_of.insert(q.to_string(), part(p));
        }
    }
    let _ = std::fs::create_dir_all(out);
    for name in ["core", "characters", "animals", "nature", "village", "props", "voice", "interface"] {
        let mut k = PckPacker::new_gd();
        k.pck_start(&format!("{out}/{name}.pck"));
        let mut n = 0;
        for p in &all {
            if home_of.get(p).copied().unwrap_or_else(|| part(p)) == name {
                k.add_file(p.as_str(), p.as_str());
                n += 1;
            }
        }
        k.flush();
        godot_print!("розділ {name}: файлів {n}");
    }
}
