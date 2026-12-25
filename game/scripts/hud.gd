class_name Hud extends Control
## Інтерфейс мандрівки: компас угорі, завдання праворуч, армія внизу.
var world: World
var player: Player
var _army: HBoxContainer
var _q1: Label
var _q2: Label
var _stats: Label
var _lead: Label
var _clock: Label
var _prompt: HBoxContainer
var _hints: HBoxContainer
var _toasts: VBoxContainer
var _compass: Control
var _horse_hint: Label

func setup(w: World, p: Player) -> void:
	world = w; player = p
	set_anchors_and_offsets_preset(PRESET_FULL_RECT); mouse_filter = MOUSE_FILTER_IGNORE
	_compass = Control.new(); _compass.custom_minimum_size = Vector2(620, 56); add_child(_compass)
	_compass.set_anchors_and_offsets_preset(PRESET_CENTER_TOP); _compass.offset_left = -310; _compass.offset_right = 310; _compass.offset_top = 12; _compass.offset_bottom = 68; _compass.mouse_filter = MOUSE_FILTER_IGNORE
	_compass.draw.connect(_draw_compass)
	var q := PanelContainer.new(); q.add_theme_stylebox_override("panel", UI.box(Color(0.06, 0.05, 0.05, 0.6), Color(0.6, 0.42, 0.2, 0.6), 0, 6, 14)); q.mouse_filter = MOUSE_FILTER_IGNORE
	var v := UI.vb(2); v.mouse_filter = MOUSE_FILTER_IGNORE; _q1 = UI.title("", 24); _q2 = UI.wrap("", 270, 20); v.add_child(_q1); v.add_child(_q2); q.add_child(v); add_child(q)
	q.set_anchors_and_offsets_preset(PRESET_TOP_RIGHT, PRESET_MODE_MINSIZE, 16); q.grow_horizontal = GROW_DIRECTION_BEGIN
	var st := UI.vb(0); st.position = Vector2(20, 16); st.mouse_filter = MOUSE_FILTER_IGNORE; add_child(st)
	_stats = UI.label("", 22, UI.GOLD, UI.bold); UI.outline(_stats); st.add_child(_stats)
	_lead = UI.label("", 19); UI.outline(_lead); st.add_child(_lead)
	_clock = UI.label("", 18, UI.DIM); UI.outline(_clock); st.add_child(_clock)
	var bot := UI.vb(8); bot.alignment = BoxContainer.ALIGNMENT_END; bot.mouse_filter = MOUSE_FILTER_IGNORE; add_child(bot)
	_army = UI.hb(8); _army.alignment = BoxContainer.ALIGNMENT_CENTER; _army.mouse_filter = MOUSE_FILTER_IGNORE; bot.add_child(_army)
	_hints = UI.hb(26); _hints.alignment = BoxContainer.ALIGNMENT_CENTER; _hints.mouse_filter = MOUSE_FILTER_IGNORE; bot.add_child(_hints)
	var hh := UI.hint("horse", "Осідлати коня", 18); _horse_hint = hh.get_meta("text"); _hints.add_child(hh)
	for h in [["sprint", "Швидше"], ["army", "Військо"], ["map", "Карта"], ["talents", "Таланти"], ["gear", "Речі"], ["pause", "Меню"]]: _hints.add_child(UI.hint(h[0], h[1], 18))
	bot.set_anchors_and_offsets_preset(PRESET_BOTTOM_WIDE, PRESET_MODE_MINSIZE, 12); bot.grow_vertical = GROW_DIRECTION_BEGIN
	_prompt = UI.hint("use", "", 25); add_child(_prompt); _prompt.visible = false
	_prompt.set_anchors_and_offsets_preset(PRESET_CENTER, PRESET_MODE_MINSIZE); _prompt.grow_horizontal = GROW_DIRECTION_BOTH; _prompt.offset_top = 130; _prompt.offset_bottom = 170
	_toasts = UI.vb(6); add_child(_toasts); _toasts.alignment = BoxContainer.ALIGNMENT_BEGIN; _toasts.mouse_filter = MOUSE_FILTER_IGNORE
	_toasts.set_anchors_and_offsets_preset(PRESET_CENTER_TOP); _toasts.offset_top = 92; _toasts.grow_horizontal = GROW_DIRECTION_BOTH
	G.changed.connect(refresh); G.toast.connect(toast)
	refresh()

func refresh() -> void:
	for c in _army.get_children(): c.queue_free()
	_army.add_child(UI.card("hero", G.s.level, 68))
	for a in G.s.army: _army.add_child(UI.card(a[0], a[1], 68 if G.s.army.size() < 8 else 58))
	var q := G.quest(); _q1.text = q[0]; _q2.text = q[1]
	_stats.text = "%d золота" % G.s.gold
	_lead.text = "Рівень %d     Лідерство %d на загін%s" % [G.s.level, G.stat("lead"), "     Є очко талантів!" if G.s.points > 0 else ""]

func prompt(t: String) -> void:
	_prompt.visible = t != ""
	if t != "": (_prompt.get_meta("text") as Label).text = t

func toast(t: String) -> void:
	var p := PanelContainer.new(); p.add_theme_stylebox_override("panel", UI.box(Color(0.06, 0.05, 0.05, 0.8), Color(0.7, 0.5, 0.25, 0.8), 1, 6, 10)); p.mouse_filter = MOUSE_FILTER_IGNORE
	var l := UI.label(t, 22); l.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER; p.add_child(l); p.size_flags_horizontal = SIZE_SHRINK_CENTER; _toasts.add_child(p)
	var tw := p.create_tween(); p.modulate.a = 0
	tw.tween_property(p, "modulate:a", 1.0, 0.25); tw.tween_interval(3.6); tw.tween_property(p, "modulate:a", 0.0, 0.6); tw.tween_callback(p.queue_free)

func _process(_d: float) -> void:
	if visible and player:
		_clock.text = "" if not world.cycle else "День %d, %02d:%02d%s" % [G.s.day, int(G.s.clock * 24.0), int(fmod(G.s.clock * 1440.0, 60.0) / 10.0) * 10, ", ніч" if G.night() else ""]
		_compass.queue_redraw(); (_horse_hint.get_parent() as Control).visible = world.riding
		_horse_hint.text = "Спішитися" if player.mounted else "Осідлати коня"

func marks() -> Array:
	var out := []
	for q in world.marks(): out.append([q, UI.GOLD, "!"])
	for id in world.sites:
		if world.sites[id].live: out.append([world.sites[id].pos, Color(1, 0.36, 0.16), "×"])
	if not player.mounted and world.riding: out.append([player.horse.position, Color(0.75, 0.6, 0.4), "к"])
	return out

func _draw_compass() -> void:
	var c := _compass; var w := c.size.x; var f := UI.bold
	var bg := StyleBoxFlat.new(); bg.bg_color = Color(0.05, 0.04, 0.04, 0.55); bg.set_corner_radius_all(16)
	c.draw_style_box(bg, Rect2(0, 6, w, 32))
	var hd := -player.yaw    # 0 — північ (-Z), за годинниковою
	var span := deg_to_rad(150)
	for i in 24:
		var a := i * TAU / 24.0
		var d := wrapf(a - hd, -PI, PI)
		if absf(d) > span * 0.5: continue
		var x := w * 0.5 + d / span * w; var fade := 1.0 - pow(absf(d) / (span * 0.5), 3.0)
		if i % 6 == 0:
			var n: String = ["Пн", "Сх", "Пд", "Зх"][i / 6]
			c.draw_string(f, Vector2(x - 20, 30), n, HORIZONTAL_ALIGNMENT_CENTER, 40, 22, Color(UI.TEXT, fade))
		else: c.draw_line(Vector2(x, 17), Vector2(x, 27 if i % 3 else 31), Color(UI.DIM, fade * 0.7), 1.5)
	for u in world.uses:
		if u.id != "find": continue
		var q: Vector3 = u.pos - player.position; q.y = 0
		if q.length() > 26.0: continue
		var e := wrapf(atan2(q.x, -q.z) - hd, -PI, PI)
		if absf(e) < span * 0.48: c.draw_circle(Vector2(w * 0.5 + e / span * w, 22), 4.5, Color(1, 0.88, 0.5, 0.95))
	var used := []
	var ms := marks(); ms.sort_custom(func(a, b): return a[0].distance_squared_to(player.position) < b[0].distance_squared_to(player.position))
	for m in ms:
		var o: Vector3 = m[0] - player.position
		var d := wrapf(atan2(o.x, -o.z) - hd, -PI, PI)
		var x := w * 0.5 + clampf(d / span, -0.485, 0.485) * w
		c.draw_circle(Vector2(x, 22), 12, Color(0.05, 0.04, 0.04, 0.9)); c.draw_arc(Vector2(x, 22), 12, 0, TAU, 24, m[1], 2.0, true)
		c.draw_string(f, Vector2(x - 12, 29), m[2], HORIZONTAL_ALIGNMENT_CENTER, 24, 20, m[1])
		if absf(d) < 0.35 and used.all(func(q): return absf(q - x) > 46.0):
			used.append(x)
			c.draw_string_outline(f, Vector2(x - 40, 54), "%d м" % int(Vector2(o.x, o.z).length()), HORIZONTAL_ALIGNMENT_CENTER, 80, 17, 6, Color(0, 0, 0, 0.8))
			c.draw_string(f, Vector2(x - 40, 54), "%d м" % int(Vector2(o.x, o.z).length()), HORIZONTAL_ALIGNMENT_CENTER, 80, 17, UI.TEXT)
	c.draw_colored_polygon(PackedVector2Array([Vector2(w * 0.5 - 6, 3), Vector2(w * 0.5 + 6, 3), Vector2(w * 0.5, 11)]), UI.GOLD)
