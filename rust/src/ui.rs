//! Спільний вигляд інтерфейсу.
use crate::db::unit;
use crate::util::*;
use crate::{faces, inp, snd};
use godot::builtin::{Side, vdict};
use godot::classes::control::{LayoutPreset, LayoutPresetMode, MouseFilter, SizeFlags};
use godot::classes::text_server::AutowrapMode;
use godot::classes::texture_rect::{ExpandMode, StretchMode};
use godot::classes::*;
use godot::global::{HorizontalAlignment, VerticalAlignment};
use godot::prelude::*;
use std::cell::RefCell;
use std::collections::HashMap;

pub const GOLD: Color = Color::from_rgb(0.93, 0.76, 0.45);
pub const TEXT: Color = Color::from_rgb(0.93, 0.89, 0.82);
pub const DIM: Color = Color::from_rgb(0.72, 0.67, 0.6);
pub const NONE: Color = Color::from_rgba(0.0, 0.0, 0.0, 0.0);
pub const EDGE: Color = Color::from_rgb(0.42, 0.31, 0.18);

struct Look {
    theme: Gd<Theme>,
    head: Gd<Font>,
    bold: Gd<Font>,
}
struct Hint {
    panel: Gd<PanelContainer>,
    label: Gd<Label>,
    action: String,
}
thread_local! {
    static LOOK: RefCell<Option<Look>> = const { RefCell::new(None) };
    static HINTS: RefCell<Vec<Hint>> = const { RefCell::new(Vec::new()) };
    /// Матеріали вікон, уже пофарбовані в потрібні барви.
    static SKINS: RefCell<HashMap<(&'static str, u32, u32), Gd<Texture2D>>> = RefCell::new(HashMap::new());
}
pub fn drop_all() {
    LOOK.with(|l| *l.borrow_mut() = None);
    HINTS.with(|l| l.borrow_mut().clear());
    SKINS.with(|l| l.borrow_mut().clear());
}

// ---------- матеріали вікон (art/windows.py) ----------
fn code(c: Color) -> u32 {
    [c.r, c.g, c.b, c.a].into_iter().fold(0, |n, v| n << 8 | (v.clamp(0.0, 1.0) * 255.0) as u32)
}
/// Фарбує обідок картинки в `rim` і лягає барвою `wash` на її середину. Готове лишається в пам'яті.
fn dye(name: &'static str, rim: Color, wash: Color) -> Gd<Texture2D> {
    let key = (name, code(rim), code(wash));
    if let Some(t) = SKINS.with(|s| s.borrow().get(&key).cloned()) {
        return t;
    }
    let file = |n: &str| res::<Texture2D>(&format!("res://assets/ui/{n}.png"));
    let base = file(name);
    let pixels = |t: &Gd<Texture2D>| {
        let mut i = t.get_image()?;
        i.convert(image::Format::RGBA8);
        Some((i.get_width(), i.get_height(), i.get_data().to_vec()))
    };
    let rims = file(if name == "card" { "card_rim" } else { "btn_rim" });
    let made = pixels(&base).zip(pixels(&rims)).and_then(|((w, h, mut p), (_, _, r))| {
        for (q, e) in p.chunks_exact_mut(4).zip(r.chunks_exact(4)) {
            let k = e[3] as f32 / 255.0;
            for (i, (c, s)) in [(rim.r, wash.r), (rim.g, wash.g), (rim.b, wash.b)].into_iter().enumerate() {
                // яскравість волокон лишається й під барвою
                let v = q[i] as f32 / 255.0;
                let v = v + (s * (0.75 + v) - v) * wash.a;
                q[i] = ((v + (c * e[i] as f32 / 215.0 - v) * k * rim.a).clamp(0.0, 1.0) * 255.0) as u8;
            }
            q[3] = q[3].max((e[3] as f32 * rim.a) as u8);
        }
        Image::create_from_data(w, h, false, image::Format::RGBA8, &PackedByteArray::from(p.as_slice()))
    });
    let t = match made.and_then(|i| ImageTexture::create_from_image(&i)) {
        Some(t) => t.upcast(),
        None => base,
    };
    SKINS.with(|s| s.borrow_mut().insert(key, t.clone()));
    t
}
/// Картинка, що розтягується плитками: `m` — незмінний край, `out` — наскільки вона виступає за елемент.
fn nine(t: &Gd<Texture2D>, m: (f32, f32), out: f32, pad: f32) -> Gd<StyleBoxTexture> {
    use godot::classes::style_box_texture::AxisStretchMode;
    let mut b = StyleBoxTexture::new_gd();
    b.set_texture(t);
    for (s, v) in [(Side::LEFT, m.0), (Side::RIGHT, m.0), (Side::TOP, m.1), (Side::BOTTOM, m.1)] {
        b.set_texture_margin(s, v);
    }
    b.set_h_axis_stretch_mode(AxisStretchMode::TILE_FIT);
    b.set_v_axis_stretch_mode(AxisStretchMode::TILE_FIT);
    b.set_expand_margin_all(out);
    b.set_content_margin_all(pad);
    b
}
fn plain(name: &str, m: (f32, f32), out: f32, pad: f32) -> Gd<StyleBoxTexture> {
    nine(&res(&format!("res://assets/ui/{name}.png")), m, out, pad)
}
/// Заглиблена шкіряна картка з кованим обідком барви `edge`.
pub fn card_box(edge: Color, pad: f32) -> Gd<StyleBoxTexture> {
    nine(&dye("card", edge, NONE), (12.0, 12.0), 0.0, pad)
}
/// Дощечка кнопки: обідок і барва поверх дерева.
pub fn board(rim: Color, wash: Color, pad: f32) -> Gd<StyleBoxTexture> {
    nine(&dye("btn", rim, wash), (14.0, 14.0), 0.0, pad)
}
/// Рядок повідомлення з вишитими краями; краї виступають назовні й розміру не змінюють.
pub fn sash() -> Gd<StyleBoxTexture> {
    let mut b = plain("toast", (32.0, 12.0), 0.0, 10.0);
    b.set_expand_margin(Side::LEFT, 16.0);
    b.set_expand_margin(Side::RIGHT, 16.0);
    b
}
/// Чи обрано кнопку (вкладку, героїню, загін): бурштинове дерево й золотий обідок.
pub fn picked(b: &mut Gd<Button>, on: bool, pad: f32) {
    let n = if on { board(GOLD, rgba(0.5, 0.31, 0.1, 0.75), pad) } else { board(RIM, NONE, pad) };
    b.add_theme_stylebox_override("normal", &n);
    b.add_theme_stylebox_override("hover", &if on { n } else { board(GOLD, rgba(0.36, 0.23, 0.14, 0.7), pad) });
}
/// Обідок звичайної кнопки.
const RIM: Color = Color::from_rgb(0.55, 0.39, 0.22);

pub fn style(bg: Color, border: Color, w: i32, r: i32, pad: f32) -> Gd<StyleBoxFlat> {
    let mut b = StyleBoxFlat::new_gd();
    b.set_bg_color(bg);
    b.set_border_color(border);
    b.set_border_width_all(w);
    b.set_corner_radius_all(r);
    b.set_content_margin_all(pad);
    b
}
pub fn side_pad(b: &mut Gd<StyleBoxFlat>, p: f32) {
    b.set_content_margin(Side::LEFT, p);
    b.set_content_margin(Side::RIGHT, p);
}

pub fn theme() -> Gd<Theme> {
    LOOK.with(|l| l.borrow_mut().get_or_insert_with(make_theme).theme.clone())
}
pub fn head() -> Gd<Font> {
    LOOK.with(|l| l.borrow_mut().get_or_insert_with(make_theme).head.clone())
}
pub fn bold() -> Gd<Font> {
    LOOK.with(|l| l.borrow_mut().get_or_insert_with(make_theme).bold.clone())
}
fn make_theme() -> Look {
    let mut th = Theme::new_gd();
    let mut f = FontVariation::new_gd();
    f.set_base_font(&res::<Font>("res://assets/fonts/Alegreya.ttf"));
    f.set_variation_opentype(&vdict! { "wght" => 700 }.upcast_any_dictionary());
    let bold: Gd<Font> = res("res://assets/fonts/AlegreyaSans-Bold.ttf");
    th.set_default_font(&res::<Font>("res://assets/fonts/AlegreyaSans-Medium.ttf"));
    th.set_default_font_size(sz(22));
    th.set_color("font_color", "Label", TEXT);
    th.set_stylebox("panel", "PanelContainer", &plain("window", (62.0, 62.0), 14.0, 22.0));
    let b = |mut s: Gd<StyleBoxTexture>| {
        s.set_content_margin(Side::LEFT, 20.0);
        s.set_content_margin(Side::RIGHT, 20.0);
        s
    };
    th.set_stylebox("normal", "Button", &b(board(RIM, NONE, 10.0)));
    th.set_stylebox("hover", "Button", &b(board(GOLD, rgba(0.36, 0.23, 0.14, 0.7), 10.0)));
    // виділення лягає поверх стану: сяйво видно з дивана, а натиснуту дощечку під ним теж
    th.set_stylebox("focus", "Button", &b(plain("focus", (20.0, 20.0), 6.0, 10.0)));
    th.set_stylebox("pressed", "Button", &b(nine(&dye("btn_down", GOLD, rgba(0.42, 0.16, 0.05, 0.6)), (14.0, 14.0), 0.0, 10.0)));
    th.set_stylebox("disabled", "Button", &b(board(rgba(0.27, 0.25, 0.23, 1.0), rgba(0.085, 0.08, 0.08, 0.88), 10.0)));
    th.set_color("font_color", "Button", TEXT);
    th.set_color("font_hover_color", "Button", Color::WHITE);
    th.set_color("font_focus_color", "Button", Color::WHITE);
    th.set_color("font_disabled_color", "Button", rgb(0.5, 0.47, 0.44));
    th.set_font("font", "Button", &bold);
    th.set_font_size("font_size", "Button", sz(23));
    th.set_stylebox("slider", "HSlider", &style(rgb(0.2, 0.16, 0.13), rgb(0.4, 0.3, 0.2), 1, 5, 4.0));
    th.set_stylebox("grabber_area", "HSlider", &style(rgb(0.75, 0.45, 0.18), NONE, 0, 5, 4.0));
    th.set_stylebox("grabber_area_highlight", "HSlider", &style(GOLD, NONE, 0, 5, 4.0));
    th.set_stylebox("focus", "HSlider", &style(NONE, GOLD, 2, 5, 4.0));
    let knob = res::<Texture2D>("res://assets/ui/knob.png");
    for k in ["grabber", "grabber_highlight", "grabber_disabled"] {
        th.set_icon(k, "HSlider", &knob);
    }
    th.set_stylebox("scroll", "VScrollBar", &style(rgba(0.03, 0.02, 0.02, 0.6), rgba(0.42, 0.31, 0.18, 0.5), 1, 4, 4.0));
    th.set_stylebox("scroll_focus", "VScrollBar", &style(rgba(0.03, 0.02, 0.02, 0.6), GOLD, 1, 4, 4.0));
    for (k, c) in [("grabber", rgb(0.58, 0.4, 0.21)), ("grabber_highlight", GOLD), ("grabber_pressed", GOLD)] {
        th.set_stylebox(k, "VScrollBar", &style(c, rgb(0.16, 0.09, 0.05), 1, 4, 4.0));
    }
    // спливна підказка: чорнило на пергаменті
    th.set_stylebox("panel", "TooltipPanel", &plain("tip", (14.0, 14.0), 2.0, 11.0));
    th.set_color("font_color", "TooltipLabel", rgb(0.15, 0.075, 0.04));
    th.set_color("font_shadow_color", "TooltipLabel", NONE);
    th.set_font("font", "TooltipLabel", &bold);
    th.set_font_size("font_size", "TooltipLabel", sz(18));
    Look { theme: th, head: f.upcast(), bold }
}

pub fn ctl<T: Inherits<Control> + GodotClass>(c: &Gd<T>) -> Gd<Control> {
    c.clone().upcast()
}
pub fn pass<T: Inherits<Control> + GodotClass>(c: &Gd<T>) {
    ctl(c).set_mouse_filter(MouseFilter::IGNORE);
}
/// Розтягує на весь батьківський прямокутник.
pub fn fill<T: Inherits<Control> + GodotClass>(c: &Gd<T>) {
    ctl(c).set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT);
}
/// Притискає до краю або кута, з відступом; розмір бере за вмістом.
pub fn dock<T: Inherits<Control> + GodotClass>(c: &Gd<T>, p: LayoutPreset, margin: i32) {
    ctl(c).set_anchors_and_offsets_preset_ex(p).resize_mode(LayoutPresetMode::MINSIZE).margin(margin).done();
}
pub fn min_size<T: Inherits<Control> + GodotClass>(c: &Gd<T>, w: f32, h: f32) {
    ctl(c).set_custom_minimum_size(v2(w, h));
}
/// Не розтягувати по ширині: стояти на початку або посередині.
pub fn shrink<T: Inherits<Control> + GodotClass>(c: &Gd<T>, center: bool) {
    ctl(c).set_h_size_flags(if center { SizeFlags::SHRINK_CENTER } else { SizeFlags::SHRINK_BEGIN });
}
pub fn expand<T: Inherits<Control> + GodotClass>(c: &Gd<T>) {
    ctl(c).set_h_size_flags(SizeFlags::EXPAND_FILL);
}
pub fn gap(w: f32, h: f32) -> Gd<Control> {
    let c = Control::new_alloc();
    min_size(&c, w, h);
    pass(&c);
    c
}

/// Розмір літер з огляду на налаштування: дрібне росте сильніше, заголовки ледь.
pub fn sz(n: i32) -> i32 {
    let k = [1.0, 1.13, 1.26][crate::g::cfg().text.clamp(0, 2) as usize];
    let k = if n > 26 { 1.0 + (k - 1.0) * 0.35 } else { k };
    (n as f32 * k).round() as i32
}
/// Ставить розмір і запам'ятовує звичайний, щоб перемикач діяв одразу.
pub fn font_size<T: Inherits<Control> + GodotClass>(c: &Gd<T>, n: i32) {
    let mut c = ctl(c);
    c.set_meta("sz", &n.to_variant());
    c.add_theme_font_size_override("font_size", sz(n));
}
/// Розмір тексту змінено: тема й усі написи, що вже на екрані.
pub fn resize_all() {
    let mut th = theme();
    th.set_default_font_size(sz(22));
    th.set_font_size("font_size", "Button", sz(23));
    th.set_font_size("font_size", "TooltipLabel", sz(18));
    fn walk(n: &Gd<Node>) {
        if n.has_meta("sz")
            && let Ok(mut c) = n.clone().try_cast::<Control>()
        {
            let k = c.get_meta("sz").to::<i32>();
            c.add_theme_font_size_override("font_size", sz(k));
        }
        n.get_children().iter_shared().for_each(|c| walk(&c));
    }
    walk(&crate::game::ui_root().upcast());
}

pub fn label(t: &str, size: i32, col: Color) -> Gd<Label> {
    let mut l = Label::new_alloc();
    l.set_text(&crate::g::call(t));
    font_size(&l, size);
    l.add_theme_color_override("font_color", col);
    l
}
pub fn strong(t: &str, size: i32, col: Color) -> Gd<Label> {
    let mut l = label(t, size, col);
    l.add_theme_font_override("font", &bold());
    l
}
pub fn title(t: &str, size: i32, col: Color) -> Gd<Label> {
    let mut l = label(t, size, col);
    l.add_theme_font_override("font", &head());
    l
}
/// Текст, що переноситься на задану ширину.
pub fn wrap(t: &str, w: f32, size: i32, col: Color) -> Gd<Label> {
    let mut l = label(t, size, col);
    l.set_autowrap_mode(AutowrapMode::WORD_SMART);
    min_size(&l, w, 0.0);
    whole(&mut l, w, sz(size));
    l
}
/// Дрібнить напис, доки найдовше слово не вміститься в рядок цілим.
fn whole(l: &mut Gd<Label>, w: f32, size: i32) {
    if !(20.0..140.0).contains(&w) {
        return;
    }
    let t = l.get_text().to_string();
    let f = bold();
    let mut n = size;
    while n > 10 && t.split_whitespace().any(|q| f.get_string_size_ex(q).font_size(n).done().x > w - 1.0) {
        n -= 1;
    }
    if n < size {
        l.remove_meta("sz");
        l.add_theme_font_size_override("font_size", n);
    }
}
pub fn center(l: &mut Gd<Label>) {
    l.set_horizontal_alignment(HorizontalAlignment::CENTER);
}
pub fn outline(l: &mut Gd<Label>, n: i32) {
    l.add_theme_constant_override("outline_size", n);
    l.add_theme_color_override("font_outline_color", rgba(0.03, 0.02, 0.02, 0.85));
}
/// Фокус іде за мишею, а рух фокуса чути.
pub fn lively(b: &Gd<Button>) {
    now_on(b, "focus_entered", || snd::play("move", 0.25));
    let mut x = b.clone();
    now_on(b, "mouse_entered", move || {
        if !x.is_disabled() {
            x.grab_focus();
        }
    });
}
pub fn button(t: &str, w: f32, f: impl Fn() + 'static) -> Gd<Button> {
    let mut b = Button::new_alloc();
    b.set_text(&crate::g::call(t));
    min_size(&b, w, 46.0);
    on(&b, "pressed", move || {
        snd::play("click", 0.6);
        f();
    });
    lively(&b);
    b
}
pub fn vb(sep: i32) -> Gd<VBoxContainer> {
    let mut v = VBoxContainer::new_alloc();
    v.add_theme_constant_override("separation", sep);
    v
}
pub fn hb(sep: i32) -> Gd<HBoxContainer> {
    let mut v = HBoxContainer::new_alloc();
    v.add_theme_constant_override("separation", sep);
    v
}
pub fn grid(cols: i32, h: i32, v: i32) -> Gd<GridContainer> {
    let mut g = GridContainer::new_alloc();
    g.set_columns(cols);
    g.add_theme_constant_override("h_separation", h);
    g.add_theme_constant_override("v_separation", v);
    g
}
pub fn panel<T: Inherits<StyleBox> + GodotClass>(s: &Gd<T>) -> Gd<PanelContainer> {
    let mut p = PanelContainer::new_alloc();
    p.add_theme_stylebox_override("panel", &s.clone().upcast::<StyleBox>());
    p
}
pub fn bar(v: f32, max: f32, col: Color, w: f32, h: f32) -> Gd<ProgressBar> {
    let mut p = ProgressBar::new_alloc();
    p.set_max(max as f64);
    p.set_step(0.001);
    p.set_value(v as f64);
    p.set_show_percentage(false);
    min_size(&p, w, h);
    p.add_theme_stylebox_override("background", &style(rgba(0.12, 0.1, 0.1, 0.9), rgb(0.35, 0.28, 0.2), 1, 3, 0.0));
    p.add_theme_stylebox_override("fill", &style(col, NONE, 0, 3, 0.0));
    pass(&p);
    p
}
pub fn icon(name: &str, s: f32, col: Color) -> Gd<TextureRect> {
    let mut t = TextureRect::new_alloc();
    t.set_texture(&res::<Texture2D>(&format!("res://assets/icons/{name}.png")));
    t.set_expand_mode(ExpandMode::IGNORE_SIZE);
    t.set_stretch_mode(StretchMode::KEEP_ASPECT_CENTERED);
    min_size(&t, s, s);
    t.set_modulate(col);
    pass(&t);
    t
}

/// Мальована картинка з assets/skills; якщо її немає, значок.
pub fn painted(key: &str, ic: &str, s: f32, col: Color) -> Gd<TextureRect> {
    let p = format!("res://assets/skills/{key}.png");
    let own = ResourceLoader::singleton().exists(&p);
    let mut t = icon(ic, s, if own { Color::WHITE } else { col });
    if own {
        t.set_texture(&res::<Texture2D>(&p));
        t.set_texture_filter(canvas_item::TextureFilter::LINEAR_WITH_MIPMAPS);
    }
    t
}
pub fn skill_pic(id: &str, s: f32) -> Gd<TextureRect> {
    painted(id, &crate::db::db().m.skills[id].icon, s, Color::WHITE)
}
pub fn spell_pic(id: &str, s: f32) -> Gd<TextureRect> {
    let d = crate::db::spell(id);
    painted(&format!("sp_{id}"), &d.icon, s, d.col)
}
/// Бойова дія героїні має ту саму картинку, що й уміння, яке її дає.
pub fn act_pic(id: &str, s: f32, col: Color) -> Gd<TextureRect> {
    let m = &crate::db::db().m;
    let key = match id {
        // супутники й помічники мають власні картинки
        k if ["m_", "pj_", "pw_", "pc_", "pg_"].iter().any(|p| k.starts_with(p)) => return painted(&format!("ac_{id}"), &m.acts[id].icon, s, col),
        "rally" => "y2",
        "falcon" => "u1",
        "circle" => "z1",
        "roar" => "r1",
        _ => m.skills.iter().find(|q| q.1.abil.is_some_and(|a| a == *id)).map_or("", |q| q.0.s()),
    };
    painted(key, &m.acts[id].icon, s, col)
}

/// Уміння загону: одна картинка на кожну дію, хоч як її звуть.
pub fn abil_pic(a: &crate::db::Abil, s: f32, col: Color) -> Gd<TextureRect> {
    painted(&format!("ab_{}", a.id), &a.icon, s, col)
}
pub fn class_pic(id: &str, s: f32) -> Gd<TextureRect> {
    painted(&format!("cl_{id}"), &crate::db::db().m.classes[id].icon, s, TEXT)
}
/// Гілка вмінь: особиста показує обличчя героїні, класова — її клас.
pub fn branch_pic(b: usize, s: f32) -> Gd<TextureRect> {
    let q = &crate::db::db().m.branches[b];
    let (hero, class) = (crate::g::g().hero, crate::g::g().class);
    match b {
        3 => painted(&format!("hr_{hero}"), &q.icon, s, q.col),
        4 => act_pic(&crate::g::hero().act, s, q.col),
        5 => class_pic(&class, s),
        _ => painted(&format!("br_{b}"), &q.icon, s, q.col),
    }
}
/// Медаль у бронзовому, срібному чи золотому обіді; ще не здобута — темна й без обода.
pub fn medal_pic(id: &str, ic: &str, step: usize, s: f32) -> Gd<TextureRect> {
    let mut t = painted(&format!("md_{id}"), ic, s, DIM);
    if step == 0 {
        t.set_modulate(rgb(0.42, 0.4, 0.4));
    } else {
        let mut r = painted(&format!("ring{step}"), "star", s, GOLD);
        t.add_child(&r);
        r.set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT);
    }
    t
}
/// Картинка нагороди чи будівлі: чого ще немає, те тьмяне.
pub fn won_pic(key: &str, ic: &str, got: bool, s: f32) -> Gd<TextureRect> {
    let mut t = painted(key, ic, s, GOLD);
    if !got {
        t.set_modulate(rgb(0.4, 0.38, 0.38));
    }
    t
}

/// Картинка речі: зброя й одяг знімаються з моделей, решта — рельєф у кольорі свого матеріалу.
pub fn item_pic(id: &str, s: f32) -> Gd<TextureRect> {
    let it = crate::db::item(id);
    let mut t = icon(&it.icon, s, Color::WHITE);
    let key = format!("i:{id}");
    if let Some(f) = faces::get(&key) {
        t.set_texture(&f);
        return t;
    }
    let rare = crate::db::rarity(id).col;
    let gold = rgb(1.0, 0.76, 0.28);
    let c = it.col.unwrap_or(match it.icon.s() {
        "fire" | "campfire" => rgb(1.0, 0.46, 0.14),
        "frost" => rgb(0.6, 0.88, 1.0),
        "drop" => rgb(0.35, 0.62, 1.0),
        "leaf" | "frog" => rgb(0.42, 0.78, 0.3),
        "skull" | "horn" | "wing" => rgb(0.9, 0.84, 0.7),
        "eye" => rgb(0.55, 0.95, 0.65),
        "crown_a" | "crown_b" | "dollar" | "bell" | "star" | "scales" => gold,
        "belt" | "saddle" | "bridle" | "pouch" | "boot" => rgb(0.72, 0.46, 0.25),
        "scroll" => rgb(0.92, 0.82, 0.6),
        "cloth" => rare.lerp(rgb(0.8, 0.2, 0.2), 0.3),
        "shield" | "helm" | "horseshoe" | "structure_tower" | "wolf" => rgb(0.72, 0.78, 0.86),
        // персні й амулети: золото, срібло, бронза, червоне золото
        _ => [gold, rgb(0.82, 0.86, 0.94), rgb(0.86, 0.55, 0.32), rgb(1.0, 0.6, 0.45)][id.bytes().map(|b| b as usize).sum::<usize>() % 4],
    });
    let mut m = shader("relief");
    m.set_shader_parameter("col", &c.to_variant());
    m.set_shader_parameter("glow", &rare.to_variant());
    t.set_material(&m);
    if it.weapon.is_some() || it.wear.is_some() {
        faces::want(&key, &t);
    }
    t
}

fn paint_hint(h: &mut Hint) {
    let k = inp::key(&h.action);
    h.label.set_text(k);
    let grey = rgb(0.23, 0.21, 0.2);
    let c = match (inp::pad(), k) {
        (true, "A") => rgb(0.2, 0.55, 0.25),
        (true, "B") => rgb(0.68, 0.2, 0.17),
        (true, "X") => rgb(0.17, 0.38, 0.7),
        (true, "Y") => rgb(0.72, 0.55, 0.12),
        _ => grey,
    };
    let mut b = style(c, rgba(1.0, 1.0, 1.0, 0.45), 1, if inp::pad() { 18 } else { 5 }, 3.0);
    if k.chars().count() > 1 {
        side_pad(&mut b, 9.0);
    }
    h.panel.add_theme_stylebox_override("panel", &b);
}
/// Перемальовує підказки, коли гравець узяв інший пристрій.
pub fn refresh_hints() {
    HINTS.with(|l| {
        let mut l = l.borrow_mut();
        l.retain(|h| h.panel.is_instance_valid());
        l.iter_mut().for_each(paint_hint);
    });
}
/// Підказка з кнопкою: кругла для геймпада, квадратна для клавіатури. Повертає рядок і його текст.
pub fn hint(action: &str, text: &str, size: i32) -> (Gd<HBoxContainer>, Gd<Label>) {
    let mut row = hb(8);
    pass(&row);
    let mut p = PanelContainer::new_alloc();
    pass(&p);
    let mut l = strong("", size - 1, Color::WHITE);
    center(&mut l);
    l.set_vertical_alignment(VerticalAlignment::CENTER);
    min_size(&l, size as f32 + 6.0, size as f32 + 6.0);
    p.add_child(&l);
    row.add_child(&p);
    let mut t = label(text, size, TEXT);
    outline(&mut t, 6);
    row.add_child(&t);
    let mut h = Hint { panel: p, label: l, action: action.into() };
    paint_hint(&mut h);
    HINTS.with(|l| {
        let mut l = l.borrow_mut();
        l.retain(|h| h.panel.is_instance_valid());
        l.push(h);
    });
    (row, t)
}

pub fn pic(id: &str, s: f32) -> Gd<TextureRect> {
    let mut t = TextureRect::new_alloc();
    if let Some(f) = faces::get(id) {
        t.set_texture(&f);
    } else {
        faces::want(id, &t);
    }
    t.set_expand_mode(ExpandMode::IGNORE_SIZE);
    t.set_stretch_mode(StretchMode::KEEP_ASPECT_COVERED);
    min_size(&t, s, s);
    pass(&t);
    t
}
/// Картка загону: портрет, кількість, назва.
pub fn card(id: &str, n: i32, s: f32, name_on: bool) -> Gd<VBoxContainer> {
    card_r(id, n, 0, s, name_on)
}
/// Картка зі званням: зірки вгорі портрета.
pub fn card_r(id: &str, n: i32, rank: i32, s: f32, name_on: bool) -> Gd<VBoxContainer> {
    let mut v = vb(2);
    pass(&v);
    let mut p = panel(&style(rgba(0.12, 0.1, 0.1, 0.9), unit(id).col.with_alpha(0.9), 2, 6, 2.0));
    pass(&p);
    shrink(&p, true);
    p.add_child(&pic(id, s));
    let mut l = strong(&if id == "hero" { String::new() } else { n.to_string() }, 22, Color::WHITE);
    outline(&mut l, 8);
    l.set_horizontal_alignment(HorizontalAlignment::RIGHT);
    l.set_vertical_alignment(VerticalAlignment::BOTTOM);
    p.add_child(&l);
    if rank > 0 {
        let mut st = hb(0);
        pass(&st);
        let z = (s * 0.2).max(9.0);
        for _ in 0..rank {
            let mut i = icon("star", z, GOLD);
            i.set_v_size_flags(SizeFlags::SHRINK_BEGIN);
            st.add_child(&i);
        }
        p.add_child(&st);
    }
    // знак у кутку: меч у ближнього бою, лук у дальнього
    if id != "hero" && s >= 42.0 {
        let far = unit(id).shots > 0;
        let z = (s * 0.27).clamp(14.0, 21.0);
        let mut b = panel(&style(rgba(0.05, 0.04, 0.035, 0.85), NONE, 0, 4, 1.0));
        pass(&b);
        b.add_child(&icon(if far { "bow2" } else { "sword" }, z, if far { rgb(0.65, 0.88, 1.0) } else { rgb(1.0, 0.78, 0.5) }));
        b.set_h_size_flags(SizeFlags::SHRINK_END);
        b.set_v_size_flags(SizeFlags::SHRINK_BEGIN);
        p.add_child(&b);
    }
    let tier = unit(id).tier;
    if tier > 0 && s >= 42.0 {
        let mut t = tier_tag(tier, if s > 60.0 { 13 } else { 11 });
        t.set_h_size_flags(SizeFlags::SHRINK_BEGIN);
        t.set_v_size_flags(SizeFlags::SHRINK_END);
        p.add_child(&t);
    }
    v.add_child(&p);
    if name_on {
        let mut q = wrap(&unit(id).name, s + 26.0, 17, DIM);
        center(&mut q);
        v.add_child(&q);
    }
    v
}

/// Зірки й підпис поруч.
pub fn starred(n: i32, t: &str, size: i32, col: Color) -> Gd<HBoxContainer> {
    let mut h = hb(3);
    pass(&h);
    for _ in 0..n {
        h.add_child(&icon("star", size as f32 * 0.85, GOLD));
    }
    h.add_child(&strong(t, size, col));
    h
}
/// Кружечки рангу: заповнені — вивчені. Кількість питає щоразу, коли малює.
pub fn pips(max: usize, col: Color, now: impl Fn() -> usize + 'static) -> Gd<Control> {
    let c = gap(max as f32 * 14.0, 14.0);
    let mut me = c.clone();
    now_on(&c, "draw", move || {
        let n = now();
        for i in 0..max {
            let o = v2(6.0 + i as f32 * 14.0, 7.0);
            if i < n {
                me.draw_circle(o, 5.0, col);
            } else {
                me.draw_arc_ex(o, 4.2, 0.0, TAU, 18, DIM).width(1.6).antialiased(true).done();
            }
        }
    });
    c
}

/// Перша доступна кнопка всередині отримує фокус.
pub fn focus<T: Inherits<Node> + GodotClass>(n: &Gd<T>) -> bool {
    let n = n.clone().upcast::<Node>();
    if let Ok(mut b) = n.clone().try_cast::<Button>()
        && !b.is_disabled()
        && b.is_visible_in_tree()
    {
        b.grab_focus();
        return true;
    }
    if let Ok(mut b) = n.clone().try_cast::<HSlider>() {
        b.grab_focus();
        return true;
    }
    n.get_children().iter_shared().any(|c| focus(&c))
}

/// Смуга досвіду: рівень, скільки набрано й скільки треба до наступного.
pub fn xp_bar(w: f32) -> Gd<HBoxContainer> {
    use crate::g;
    let (l, x, need) = (g::g().level, g::g().xp, g::xp_need());
    let mut r = hb(10);
    pass(&r);
    let mut c = gap(54.0, 54.0);
    let mut me = c.clone();
    let k = (x as f32 / need as f32).clamp(0.0, 1.0);
    now_on(&c, "draw", move || {
        let o = v2(27.0, 27.0);
        me.draw_circle(o, 25.0, rgba(0.06, 0.05, 0.05, 0.85));
        me.draw_arc_ex(o, 23.0, 0.0, TAU, 48, rgb(0.35, 0.28, 0.2)).width(4.0).antialiased(true).done();
        me.draw_arc_ex(o, 23.0, -TAU * 0.25, TAU * (k - 0.25), 48, GOLD).width(4.0).antialiased(true).done();
    });
    let mut n = strong(&l.to_string(), 26, TEXT);
    n.set_horizontal_alignment(HorizontalAlignment::CENTER);
    n.set_vertical_alignment(VerticalAlignment::CENTER);
    c.add_child(&n);
    n.set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT);
    r.add_child(&c);
    let mut v = vb(3);
    v.set_v_size_flags(SizeFlags::SHRINK_CENTER);
    pass(&v);
    let mut t = strong(&format!("Рівень {l}     Досвід {x} / {need}"), 19, TEXT);
    outline(&mut t, 6);
    v.add_child(&t);
    v.add_child(&bar(x as f32, need as f32, rgb(0.86, 0.6, 0.2), w - 64.0, 13.0));
    let mut d = label(&format!("До рівня {}: ще {}", l + 1, need - x), 16, DIM);
    outline(&mut d, 5);
    v.add_child(&d);
    r.add_child(&v);
    r
}

/// Натиск на елемент діє так само, як названа кнопка.
pub fn press_on<T: Inherits<Control> + GodotClass>(c: &Gd<T>, action: &'static str) {
    ctl(c).signals().gui_input().connect(move |e| {
        let Ok(m) = e.try_cast::<InputEventMouseButton>() else { return };
        if m.is_pressed() && m.get_button_index() == godot::global::MouseButton::LEFT {
            for on in [true, false] {
                let mut a = InputEventAction::new_gd();
                a.set_action(action);
                a.set_pressed(on);
                Input::singleton().parse_input_event(&a);
            }
        }
    });
}

// ---------- нижня рамка ----------
/// Темне дерево з вишитою стрічкою вгорі. Повертає рамку й рядок для вмісту.
pub fn plank(h: f32) -> (Gd<Control>, Gd<HBoxContainer>) {
    let mut c = Control::new_alloc();
    c.set_mouse_filter(MouseFilter::STOP);
    c.set_anchors_and_offsets_preset(LayoutPreset::BOTTOM_WIDE);
    c.set_offset(Side::TOP, -h);
    let mut me = c.clone();
    let boards = res::<Texture2D>("res://assets/ui/wood.png");
    now_on(&c, "draw", move || {
        let z = me.get_size();
        me.draw_texture_rect(&boards, Rect2::new(v2(0.0, 14.0), v2(z.x, z.y - 14.0)), true);
        let (top, low) = (rgba(0.0, 0.0, 0.0, 0.0), rgba(0.02, 0.01, 0.01, 0.62));
        let pts = PackedVector2Array::from([v2(0.0, 14.0), v2(z.x, 14.0), v2(z.x, z.y), v2(0.0, z.y)]);
        me.draw_polygon(&pts, &PackedColorArray::from([top, top, low, low]));
        // стрічка: ромби й хрестики, що тліють
        me.draw_rect(Rect2::new(Vector2::ZERO, v2(z.x, 14.0)), rgb(0.3, 0.06, 0.05));
        let n = (z.x / 22.0).ceil() as i32;
        for i in 0..=n {
            let o = v2(i as f32 * 22.0, 7.0);
            let d = |r: f32| PackedVector2Array::from([o + v2(0.0, -r), o + v2(r, 0.0), o + v2(0.0, r), o + v2(-r, 0.0)]);
            me.draw_colored_polygon(&d(5.2), rgb(0.88, 0.62, 0.3));
            me.draw_colored_polygon(&d(2.6), rgb(0.3, 0.06, 0.05));
            let q = o + v2(11.0, 0.0);
            for s in [-1.0, 1.0] {
                me.draw_line_ex(q + v2(-2.6, -2.6 * s), q + v2(2.6, 2.6 * s), rgb(0.93, 0.86, 0.72)).width(1.6).done();
            }
        }
        for (y, w) in [(0.0, 2.0), (14.0, 2.0)] {
            me.draw_line_ex(v2(0.0, y), v2(z.x, y), rgb(0.72, 0.47, 0.24)).width(w).done();
        }
    });
    let r = hb(10);
    pass(&r);
    c.add_child(&r);
    fill(&r);
    let mut q = r.clone();
    for (s, v) in [(Side::LEFT, 12.0), (Side::RIGHT, -12.0), (Side::TOP, 20.0), (Side::BOTTOM, -6.0)] {
        q.set_offset(s, v);
    }
    (c, r)
}
/// Заглиблена комірка в рамці.
pub fn niche(edge: Color) -> Gd<StyleBoxTexture> {
    card_box(edge, 5.0)
}
pub const COPPER: Color = Color::from_rgba(0.6, 0.41, 0.22, 0.9);

/// Стискає кнопку рамки до ширини `w`; у зовсім вузької ховає підпис.
pub fn tight(t: &Gd<Control>, w: f32) {
    min_size(t, w, 0.0);
    if let Some(mut l) = t.get_child(1).and_then(|n| n.try_cast::<Control>().ok()) {
        l.set_visible(w > 60.0);
        l.add_theme_font_size_override("font_size", 13);
        min_size(&l, w, 0.0);
    }
    if let Some(c) = t.get_child(0).and_then(|n| n.get_child(0)).and_then(|n| n.try_cast::<Control>().ok()) {
        min_size(&c, (w - 14.0).min(66.0), (w - 14.0).min(52.0));
    }
}
/// Велика кнопка рамки: картинка, клавіша в кутку, підпис під нею.
pub struct Tile<'a> {
    pub key: &'a str,
    pub name: &'a str,
    pub tip: &'a str,
    pub edge: Color,
    pub on: bool,
    /// Скільки раундів чекати; 0 — нічого не показувати.
    pub wait: i32,
}
pub fn tile(look: &Gd<TextureRect>, d: Tile, f: impl Fn() + 'static) -> Gd<Control> {
    let mut v = vb(1);
    v.set_mouse_filter(MouseFilter::STOP);
    min_size(&v, 88.0, 0.0);
    let mut box_ = panel(&niche(if d.on { d.edge } else { rgba(0.35, 0.3, 0.26, 0.8) }));
    pass(&box_);
    shrink(&box_, true);
    let mut c = gap(66.0, 52.0);
    box_.add_child(&c);
    let mut q = look.clone();
    c.add_child(&q);
    pass(&q);
    q.set_anchors_and_offsets_preset(LayoutPreset::FULL_RECT);
    if !d.on {
        q.set_modulate(rgba(0.55, 0.55, 0.55, 0.7));
    }
    if !d.key.is_empty() {
        let k = hint(d.key, "", 14).0;
        c.add_child(&k);
        let mut k = k;
        k.set_position(v2(-9.0, -9.0));
    }
    if d.wait > 0 {
        let mut n = strong(&d.wait.to_string(), 30, Color::WHITE);
        outline(&mut n, 9);
        center(&mut n);
        n.set_vertical_alignment(VerticalAlignment::CENTER);
        c.add_child(&n);
        fill(&n);
    }
    v.add_child(&box_);
    let mut l = strong(d.name, 15, if d.on { TEXT } else { DIM });
    // кнопка вузька: її підпис не росте разом із рештою тексту, щоб слова не рвалися
    l.remove_meta("sz");
    l.add_theme_font_size_override("font_size", 15);
    whole(&mut l, 88.0, 15);
    l.set_autowrap_mode(AutowrapMode::WORD_SMART);
    l.add_theme_constant_override("line_spacing", -5);
    center(&mut l);
    min_size(&l, 88.0, 0.0);
    v.add_child(&l);
    if !d.tip.is_empty() {
        v.set_tooltip_text(&folded(&crate::g::call(d.tip), 44));
    }
    let f = std::rc::Rc::new(f);
    v.signals().gui_input().connect(move |e| {
        let Ok(m) = e.try_cast::<InputEventMouseButton>() else { return };
        if m.is_pressed() && m.get_button_index() == godot::global::MouseButton::LEFT {
            let f = f.clone();
            crate::rt::defer(move || f());
        }
    });
    let (mut a, mut z) = (v.clone(), v.clone());
    now_on(&v, "mouse_entered", move || a.set_modulate(rgb(1.18, 1.14, 1.08)));
    now_on(&v, "mouse_exited", move || z.set_modulate(Color::WHITE));
    v.upcast()
}
/// Ділить довгий підпис на рядки: спливна підказка сама не переносить.
pub fn folded(t: &str, w: usize) -> String {
    t.split('\n')
        .map(|p| {
            let (mut out, mut n) = (String::new(), 0);
            for q in p.split(' ') {
                let k = q.chars().count();
                if n > 0 && n + k > w {
                    out.push('\n');
                    n = 0;
                } else if n > 0 {
                    out.push(' ');
                }
                out.push_str(q);
                n += k + 1;
            }
            out
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Комірка сталого розміру й стовпчик у ній: вміст ніколи не розсуває сусідів.
pub fn fixed(w: f32, h: f32) -> (Gd<Control>, Gd<VBoxContainer>) {
    let mut cell = gap(w, h);
    cell.set_clip_contents(true);
    let mut col = vb(4);
    pass(&col);
    cell.add_child(&col);
    col.set_size(v2(w, h));
    (cell, col)
}
/// Скільки місця по висоті просить стовпчик, коли рядки перенесено на свою ширину.
fn asks(n: &Gd<Node>) {
    if let Ok(mut l) = n.clone().try_cast::<Label>()
        && l.get_autowrap_mode() != AutowrapMode::OFF
    {
        let w = l.get_custom_minimum_size().x;
        l.set_size(v2(w, 0.0));
        l.update_minimum_size();
    }
    n.get_children().iter_shared().for_each(|c| asks(&c));
}
/// Пише вміст щоразу дрібніше, доки він не вміститься в комірку.
pub fn fit(col: &Gd<VBoxContainer>, write: impl Fn(i32)) {
    let room = col.get_parent().and_then(|p| p.try_cast::<Control>().ok()).map_or(v2(9999.0, 9999.0), |p| p.get_custom_minimum_size());
    for k in 0..if crate::g::cfg().text > 0 { 9 } else { 5 } {
        write(k);
        asks(&col.clone().upcast());
        let q = col.get_combined_minimum_size();
        if q.y <= room.y && q.x <= room.x {
            break;
        }
    }
    col.clone().set_size(room);
}

/// Барва рангу: бронза, зелень, блакить, золото, зоряна заграва.
pub fn tier_col(t: i32) -> Color {
    match t {
        1 => rgb(0.82, 0.68, 0.52),
        2 => rgb(0.55, 0.85, 0.5),
        3 => rgb(0.5, 0.75, 1.0),
        4 => rgb(1.0, 0.8, 0.35),
        5 => rgb(1.0, 0.45, 0.85),
        _ => DIM,
    }
}
/// Римська цифра рангу в рамці.
pub fn tier_tag(t: i32, size: i32) -> Gd<PanelContainer> {
    let c = tier_col(t);
    let mut b = style(rgba(0.05, 0.04, 0.035, 0.92), c, 1, 4, 0.0);
    side_pad(&mut b, 6.0);
    let mut p = panel(&b);
    pass(&p);
    p.set_v_size_flags(SizeFlags::SHRINK_CENTER);
    p.add_child(&strong(crate::db::TIERS[t.clamp(0, 5) as usize].0, size, c));
    p
}
pub fn wrap_title(t: &str, w: f32, size: i32, c: Color) -> Gd<Label> {
    let mut l = wrap(t, w, size, c);
    l.add_theme_font_override("font", &head());
    l
}
