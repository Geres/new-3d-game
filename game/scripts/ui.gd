class_name UI extends RefCounted
## Спільний вигляд інтерфейсу.
const GOLD := Color(0.93, 0.76, 0.45)
const TEXT := Color(0.93, 0.89, 0.82)
const DIM := Color(0.72, 0.67, 0.6)
const BG := Color(0.075, 0.06, 0.06, 0.94)
static var _th: Theme
static var head: Font
static var body: Font
static var bold: Font

static func box(bg: Color, border := Color(0, 0, 0, 0), w := 0, r := 6, pad := 14) -> StyleBoxFlat:
	var b := StyleBoxFlat.new(); b.bg_color = bg; b.border_color = border
	b.set_border_width_all(w); b.set_corner_radius_all(r); b.set_content_margin_all(pad)
	return b

static func theme() -> Theme:
	if _th: return _th
	var th := Theme.new()
	var f := FontVariation.new(); f.base_font = load("res://assets/fonts/Alegreya.ttf"); f.variation_opentype = {"wght": 700}
	head = f; body = load("res://assets/fonts/AlegreyaSans-Medium.ttf"); bold = load("res://assets/fonts/AlegreyaSans-Bold.ttf")
	th.default_font = body; th.default_font_size = 22
	th.set_color("font_color", "Label", TEXT)
	th.set_stylebox("panel", "PanelContainer", box(BG, Color(0.52, 0.38, 0.2, 0.9), 2, 8, 22))
	var bn := box(Color(0.17, 0.125, 0.1, 0.95), Color(0.42, 0.31, 0.18), 1, 5, 10)
	bn.content_margin_left = 20; bn.content_margin_right = 20
	var hv := bn.duplicate(); hv.bg_color = Color(0.3, 0.19, 0.12); hv.border_color = GOLD; hv.set_border_width_all(2)
	var pr := hv.duplicate(); pr.bg_color = Color(0.45, 0.22, 0.1)
	var ds := bn.duplicate(); ds.bg_color = Color(0.11, 0.1, 0.1, 0.8); ds.border_color = Color(0.25, 0.23, 0.2)
	th.set_stylebox("normal", "Button", bn); th.set_stylebox("hover", "Button", hv); th.set_stylebox("focus", "Button", hv)
	th.set_stylebox("pressed", "Button", pr); th.set_stylebox("disabled", "Button", ds)
	th.set_color("font_color", "Button", TEXT); th.set_color("font_hover_color", "Button", Color.WHITE); th.set_color("font_focus_color", "Button", Color.WHITE)
	th.set_color("font_disabled_color", "Button", Color(0.5, 0.47, 0.44))
	th.set_font("font", "Button", bold); th.set_font_size("font_size", "Button", 23)
	var tr := box(Color(0.2, 0.16, 0.13), Color(0.4, 0.3, 0.2), 1, 5, 4)
	th.set_stylebox("slider", "HSlider", tr); th.set_stylebox("grabber_area", "HSlider", box(Color(0.75, 0.45, 0.18), Color(), 0, 5, 4)); th.set_stylebox("grabber_area_highlight", "HSlider", box(GOLD, Color(), 0, 5, 4))
	th.set_stylebox("focus", "HSlider", box(Color(0, 0, 0, 0), GOLD, 2, 5, 4))
	_th = th
	return th

static func label(t: String, size := 22, col := TEXT, font: Font = null) -> Label:
	var l := Label.new(); l.text = t
	l.add_theme_font_size_override("font_size", size); l.add_theme_color_override("font_color", col)
	if font: l.add_theme_font_override("font", font)
	return l

static func title(t: String, size := 34, col := GOLD) -> Label:
	return label(t, size, col, head)

static func wrap(t: String, w: float, size := 22, col := TEXT) -> Label:
	var l := label(t, size, col); l.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART; l.custom_minimum_size.x = w
	return l

static func button(t: String, cb: Callable, w := 0.0) -> Button:
	var b := Button.new(); b.text = t; b.custom_minimum_size = Vector2(w, 46)
	b.pressed.connect(func(): Snd.play("click", 0.6); cb.call())
	b.focus_entered.connect(func(): Snd.play("move", 0.25))
	b.mouse_entered.connect(func(): if not b.disabled: b.grab_focus())
	return b

static func vb(sep := 10) -> VBoxContainer:
	var v := VBoxContainer.new(); v.add_theme_constant_override("separation", sep); return v

static func hb(sep := 10) -> HBoxContainer:
	var v := HBoxContainer.new(); v.add_theme_constant_override("separation", sep); return v

static func bar(v: float, mx: float, col: Color, size: Vector2) -> ProgressBar:
	var p := ProgressBar.new(); p.max_value = mx; p.value = v; p.show_percentage = false; p.custom_minimum_size = size
	p.add_theme_stylebox_override("background", box(Color(0.12, 0.1, 0.1, 0.9), Color(0.35, 0.28, 0.2), 1, 3, 0))
	p.add_theme_stylebox_override("fill", box(col, Color(), 0, 3, 0))
	p.mouse_filter = Control.MOUSE_FILTER_IGNORE
	return p

## Підказка з кнопкою: кругла для геймпада, квадратна для клавіатури.
static func hint(action: String, text: String, size := 20) -> HBoxContainer:
	var h := hb(8); h.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var p := PanelContainer.new(); var l := label("", size - 1, Color.WHITE, bold)
	l.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER; l.custom_minimum_size = Vector2(size + 6, size + 6); l.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	p.add_child(l); h.add_child(p)
	var t := label(text, size); outline(t); h.add_child(t); h.set_meta("text", t)
	var upd := func():
		var k: String = Inp.key(action)
		l.text = k
		var c: Color = {"A": Color(0.2, 0.55, 0.25), "B": Color(0.68, 0.2, 0.17), "X": Color(0.17, 0.38, 0.7), "Y": Color(0.72, 0.55, 0.12)}.get(k, Color(0.23, 0.21, 0.2)) if Inp.pad else Color(0.23, 0.21, 0.2)
		var b := box(c, Color(1, 1, 1, 0.45), 1, 18 if Inp.pad else 5, 3)
		if k.length() > 1: b.content_margin_left = 9; b.content_margin_right = 9
		p.add_theme_stylebox_override("panel", b)
	upd.call()
	Inp.device_changed.connect(upd)
	h.tree_exiting.connect(func(): if Inp.device_changed.is_connected(upd): Inp.device_changed.disconnect(upd))
	return h

static func outline(l: Label, n := 6) -> void:
	l.add_theme_constant_override("outline_size", n); l.add_theme_color_override("font_outline_color", Color(0.03, 0.02, 0.02, 0.85))

static func pic(id: String, s := 84) -> TextureRect:
	var t := TextureRect.new(); t.texture = Faces.get_face(id); t.expand_mode = TextureRect.EXPAND_IGNORE_SIZE; t.custom_minimum_size = Vector2(s, s)
	t.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_COVERED; t.mouse_filter = Control.MOUSE_FILTER_IGNORE
	return t

## Картка загону: портрет, кількість, назва.
static func card(id: String, n: int, s := 84, name_on := false) -> Control:
	var v := vb(2); v.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var p := PanelContainer.new(); p.add_theme_stylebox_override("panel", box(Color(0.12, 0.1, 0.1, 0.9), Color(Db.units[id].col, 0.9), 2, 6, 2)); p.mouse_filter = Control.MOUSE_FILTER_IGNORE
	p.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	p.add_child(pic(id, s))
	var l := label("" if id == "hero" else str(n), 22, Color.WHITE, bold); outline(l, 8); l.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT; l.vertical_alignment = VERTICAL_ALIGNMENT_BOTTOM
	p.add_child(l); v.add_child(p)
	if name_on:
		var q := label(Db.units[id].name, 17, DIM); q.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER; q.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART; q.custom_minimum_size.x = s + 26; v.add_child(q)
	return v
