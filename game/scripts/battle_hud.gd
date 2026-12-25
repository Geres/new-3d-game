class_name BattleHud extends Control
## Інтерфейс бою: черга, прапорці загонів, прогноз, книга заклять.
var b: Battle
var _order: HBoxContainer
var _round: Label
var _mana: Label
var _info: PanelContainer
var _iv: VBoxContainer
var _pops := []
var _book: Control
var _mode: Label
var _hints: HBoxContainer
var _ab: HBoxContainer

func setup(bt: Battle) -> void:
	b = bt
	set_anchors_and_offsets_preset(PRESET_FULL_RECT); mouse_filter = MOUSE_FILTER_IGNORE
	var top := UI.vb(4); top.mouse_filter = MOUSE_FILTER_IGNORE; add_child(top)
	_round = UI.title("", 24); UI.outline(_round); _round.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER; top.add_child(_round)
	_order = UI.hb(6); _order.alignment = BoxContainer.ALIGNMENT_CENTER; _order.mouse_filter = MOUSE_FILTER_IGNORE; top.add_child(_order)
	_mode = UI.label("", 24, UI.TEXT, UI.bold); UI.outline(_mode, 8); _mode.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER; top.add_child(_mode)
	top.set_anchors_and_offsets_preset(PRESET_TOP_WIDE, PRESET_MODE_MINSIZE, 8)
	var hp := PanelContainer.new(); hp.add_theme_stylebox_override("panel", UI.box(Color(0.06, 0.05, 0.05, 0.75), Color(0.52, 0.38, 0.2, 0.8), 1, 8, 8)); hp.mouse_filter = MOUSE_FILTER_IGNORE; add_child(hp)
	var hh := UI.hb(10); hh.mouse_filter = MOUSE_FILTER_IGNORE; hp.add_child(hh); hh.add_child(UI.pic("hero", 74)); var hv := UI.vb(0); hv.alignment = BoxContainer.ALIGNMENT_CENTER; hh.add_child(hv)
	hv.add_child(UI.label("Ярина", 22, UI.GOLD, UI.head)); _mana = UI.label("", 20, Color(0.6, 0.8, 1.0)); hv.add_child(_mana)
	hp.position = Vector2(16, 14)
	_info = PanelContainer.new(); _info.add_theme_stylebox_override("panel", UI.box(Color(0.06, 0.05, 0.05, 0.85), Color(0.52, 0.38, 0.2, 0.8), 1, 8, 12)); _info.mouse_filter = MOUSE_FILTER_IGNORE; add_child(_info)
	_iv = UI.vb(2); _info.add_child(_iv); _info.set_anchors_and_offsets_preset(PRESET_BOTTOM_LEFT, PRESET_MODE_MINSIZE, 16); _info.grow_vertical = GROW_DIRECTION_BEGIN; _info.visible = false
	_hints = UI.hb(22); _hints.alignment = BoxContainer.ALIGNMENT_END; _hints.mouse_filter = MOUSE_FILTER_IGNORE; add_child(_hints)
	for h in [["b_ok", "Дія"], ["b_abil", "Уміння"], ["b_book", "Закляття"], ["b_wait", "Чекати"], ["b_def", "Захист"], ["b_info", "Огляд"]]:
		var x := UI.hint(h[0], h[1], 18); _hints.add_child(x)
		if h[0] == "b_abil": _ab = x
	_hints.set_anchors_and_offsets_preset(PRESET_BOTTOM_RIGHT, PRESET_MODE_MINSIZE, 16); _hints.grow_horizontal = GROW_DIRECTION_BEGIN; _hints.grow_vertical = GROW_DIRECTION_BEGIN

func refresh() -> void:
	_round.text = "Раунд %d" % b.round_n
	_mana.text = "Мана %d/%d%s" % [b.mana, G.stat("mana_max"), "\nПоранена" if b.hs == null or b.hs.n <= 0 else ("\nЗдоров'я %d/%d" % [b.hs.top, b.hs.u.hp])]
	for c in _order.get_children(): c.queue_free()
	var l: Array = []
	if b.cur and b.cur.n > 0: l.append(b.cur)
	for s in b.queue:
		if s.n > 0: l.append(s)
	for i in mini(l.size(), 14):
		var c := UI.card(l[i].id, l[i].n, 52 if i == 0 else 36); c.size_flags_vertical = SIZE_SHRINK_CENTER
		if l[i].side == 1: c.modulate = Color(1, 0.82, 0.78)
		_order.add_child(c)
	if b.cur and b.cur.side == 0:
		var a: Dictionary = b._abil(b.cur)
		(_ab.get_meta("text") as Label).text = a.get("name", "Уміння") + ("" if b.cur.cd == 0 else " (%d)" % b.cur.cd)
		_ab.modulate.a = 1.0 if b.abil_ready(b.cur) else 0.45
	hover()

func hover() -> void:
	_mode.text = ""
	if b.player_turn and not b.busy:
		if b.mode == "@": _mode.text = "%s: обери ціль" % b._abil(b.cur).name; _mode.modulate = UI.GOLD
		elif b.mode != "": _mode.text = "%s: обери ціль" % Db.spells[b.mode].name; _mode.modulate = Db.spells[b.mode].col
	var s: Battle.Stack = b.at(b.cursor) if b.cursor >= 0 else null
	if s == null: s = b.cur
	_info.visible = s != null and s.n > 0
	if not _info.visible: return
	for c in _iv.get_children(): _iv.remove_child(c); c.queue_free()
	_iv.add_child(UI.label(s.u.name if s.n0 == 1 else "%s: %d" % [s.u.name, s.n], 25, UI.GOLD if s.side == 0 else Color(1, 0.55, 0.35), UI.head))
	var A: int = s.u.atk + (G.stat("atk") if s.side == 0 else 0); var D: int = s.u.def + (G.stat("def") if s.side == 0 else 0)
	_iv.add_child(UI.label("Здоров'я %d/%d   Атака %d   Захист %d" % [s.top, s.u.hp, A, D], 19))
	_iv.add_child(UI.label("Шкода %d-%d   Хід %d%s" % [s.u.dmg[0], s.u.dmg[1], s.u.spd, "   Пострілів %d" % s.shots if s.u.has("shots") else ""], 19))
	_iv.add_child(UI.wrap("%s: %s" % [s.u.trait_name, s.u.trait_text], 330, 18, UI.DIM))
	var ab: Dictionary = b._abil(s)
	if not ab.is_empty(): _iv.add_child(UI.label("%s%s" % [ab.name, "" if ab.kind == "passive" else (": готово" if s.cd == 0 else ": через %d р." % s.cd)], 18, UI.GOLD if s.cd == 0 else UI.DIM, UI.bold))
	var ef := []
	if s.guard: ef.append("захист")
	if s.spears: ef.append("стіна списів")
	if s.sweep: ef.append("готує замах")
	if s.weak > 0: ef.append("налякані виттям")
	if s.rage > 0: ef.append("натхнені наказом")
	if s.slow: ef.append("приголомшені")
	if s.stone > 0: ef.append("шкода -%d%%" % s.stone)
	if not s.retal: ef.append("уже відповідав")
	if ef.size(): _iv.add_child(UI.label("Стан: " + ", ".join(ef), 18, Color(0.7, 0.85, 1)))
	_info.set_anchors_and_offsets_preset(PRESET_BOTTOM_LEFT, PRESET_MODE_MINSIZE, 16)

func pop(s: Battle.Stack, t: String, c: Color) -> void: pop_at(s.node.position + Vector3(0, 2.3 * s.u.looks[0].get("scale", 1.0) if not s.u.get("beast", false) else {"yetis": 3.4, "ice_giant": 5.4}.get(s.id, 1.7), 0), t, c)
func pop_at(p: Vector3, t: String, c: Color) -> void: _pops.append([p, t, c, 0.0])

func _process(dt: float) -> void:
	for p in _pops: p[3] += dt * b.fast
	_pops = _pops.filter(func(p): return p[3] < 1.7)
	for s in b.stacks: s.flash = maxf(0.0, s.flash - dt * 3.0)
	queue_redraw()

func _text(p: Vector2, t: String, size: int, c: Color, f: Font = null) -> void:
	if f == null: f = UI.bold
	var ww := f.get_string_size(t, HORIZONTAL_ALIGNMENT_LEFT, -1, size).x
	p.x -= ww * 0.5
	draw_string_outline(f, p, t, HORIZONTAL_ALIGNMENT_LEFT, -1, size, 8, Color(0.03, 0.02, 0.02, c.a * 0.9)); draw_string(f, p, t, HORIZONTAL_ALIGNMENT_LEFT, -1, size, c)

func _draw() -> void:
	if not b or not b.cam: return
	var k := size / Vector2(b.get_viewport().get_visible_rect().size)
	var list := b.stacks.filter(func(s): return s.n > 0)
	list.sort_custom(func(x, y): return b.cam.global_position.distance_squared_to(x.node.position) > b.cam.global_position.distance_squared_to(y.node.position))
	for s in list:
		var hh: float = {"yetis": 3.2, "ice_giant": 5.2, "bulls": 2.2}.get(s.id, 1.25) if s.u.get("beast", false) else 2.0 * s.u.looks[0].get("scale", 1.0)
		var wp: Vector3 = s.node.position + Vector3(0, hh, 0)
		if b.cam.is_position_behind(wp): continue
		var p := b.cam.unproject_position(wp) * k
		var col := Color(0.16, 0.34, 0.6) if s.side == 0 else Color(0.62, 0.17, 0.08)
		col = col.lerp(Color.WHITE, s.flash * 0.7)
		var w := 46.0 if s.n < 100 else 56.0
		# прапорець на держаку
		draw_line(p + Vector2(-w * 0.5, 4), p + Vector2(-w * 0.5, -34), Color(0.12, 0.08, 0.05), 5.0); draw_line(p + Vector2(-w * 0.5, 4), p + Vector2(-w * 0.5, -34), Color(0.6, 0.45, 0.25), 2.5)
		var fl := PackedVector2Array([p + Vector2(-w * 0.5, -33), p + Vector2(w * 0.5 + 6, -33), p + Vector2(w * 0.5 - 1, -20), p + Vector2(w * 0.5 + 6, -7), p + Vector2(-w * 0.5, -7)])
		draw_colored_polygon(fl, col)
		fl.append(fl[0]); draw_polyline(fl, UI.GOLD if s == b.cur else Color(0.05, 0.03, 0.03, 0.9), 2.5 if s == b.cur else 1.5, true)
		if s == b.hs: draw_polyline(fl, UI.GOLD, 2.5, true)
		_text(p + Vector2(-1, -12), str(s.n) if s.n0 > 1 else str(s.top), 23 if s.n0 > 1 or s.top < 100 else 20, Color.WHITE)
		var hp: float = s.top / float(s.u.hp)
		draw_rect(Rect2(p + Vector2(-w * 0.5, -4), Vector2(w, 4)), Color(0, 0, 0, 0.7)); draw_rect(Rect2(p + Vector2(-w * 0.5, -4), Vector2(w * hp, 4)), Color(0.5, 0.85, 0.35) if s.side == 0 else Color(0.95, 0.45, 0.2))
		if s.guard or s.stone > 0: draw_circle(p + Vector2(w * 0.5 + 12, -20), 7, Color(0.6, 0.8, 1) if s.guard else Color(0.65, 0.75, 0.5))
	# прогноз
	var fc := b.forecast()
	if fc.size():
		var p := b.cam.unproject_position(b.at(b.cursor).node.position) * k + Vector2(0, 38)
		for i in fc.size(): _text(p + Vector2(0, i * 24), fc[i], 23 if i == 0 else 18, Color(1, 0.93, 0.8) if i == 0 else Color(1, 0.75, 0.5))
	for q in _pops:
		if b.cam.is_position_behind(q[0]): continue
		var p := b.cam.unproject_position(q[0]) * k - Vector2(0, 44 + q[3] * 34)
		_text(p, q[1], 28, Color(q[2], clampf((1.7 - q[3]) * 2.0, 0, 1)))

func book_open() -> bool: return is_instance_valid(_book) and not _book.is_queued_for_deletion()

func close_book() -> void:
	if book_open(): _book.queue_free(); Snd.play("close", 0.6)

func open_book() -> void:
	Snd.play("open", 0.8)
	_book = ColorRect.new(); _book.color = Color(0, 0, 0, 0.45); _book.set_anchors_and_offsets_preset(PRESET_FULL_RECT); add_child(_book)
	var cc := CenterContainer.new(); cc.set_anchors_and_offsets_preset(PRESET_FULL_RECT); _book.add_child(cc)
	var p := PanelContainer.new(); cc.add_child(p); var v := UI.vb(12); p.add_child(v)
	var h := UI.hb(); v.add_child(h); h.add_child(UI.title("Книга заклять")); var m := UI.label("Мана %d/%d" % [b.mana, G.stat("mana_max")], 22, Color(0.6, 0.8, 1)); m.size_flags_horizontal = SIZE_EXPAND_FILL; m.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT; h.add_child(m)
	if not b.casts_left(): v.add_child(UI.label("Цього раунду закляття вже використано.", 20, Color(1, 0.7, 0.5)))
	var row := UI.hb(14); v.add_child(row)
	var first: Button = null
	for s in Db.spells:
		var d: Dictionary = Db.spells[s]
		var bt := UI.button("", func(): close_book(); b.mode = s; _snap_target(); b._aim(); refresh(), 290); bt.custom_minimum_size.y = 236; row.add_child(bt)
		var c := UI.vb(6); c.set_anchors_and_offsets_preset(PRESET_FULL_RECT, PRESET_MODE_MINSIZE, 16); c.mouse_filter = MOUSE_FILTER_IGNORE; bt.add_child(c)
		var gem := Control.new(); gem.custom_minimum_size.y = 50; gem.mouse_filter = MOUSE_FILTER_IGNORE; gem.draw.connect(func():
			var o := Vector2(gem.size.x * 0.5, 25); gem.draw_circle(o, 24, Color(d.col, 0.25)); gem.draw_circle(o, 16, d.col); gem.draw_circle(o - Vector2(5, 5), 5, Color(1, 1, 1, 0.5)))
		c.add_child(gem)
		for q in [["%s %s" % [d.name, "I".repeat(G.s.spells[s])], 24, UI.TEXT, UI.head], ["Школа: %s. Мана: %d" % [d.school, b.spell_cost(s)], 18, d.col, UI.bold]]:
			var x := UI.label(q[0], q[1], q[2], q[3]); x.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER; c.add_child(x)
		var tx := UI.wrap(d.text % b.spell_power(s), 250, 19, UI.DIM); tx.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER; c.add_child(tx)
		bt.disabled = not b.can_cast(s)
		if bt.disabled: bt.modulate = Color(1, 1, 1, 0.5)
		elif first == null: first = bt
	v.add_child(UI.hint("b_back", "Закрити", 19))
	if first: first.grab_focus()

## Для геймпада: курсор одразу стає на перспективну ціль.
func _snap_target() -> void:
	if not Inp.pad: return
	var l := b.stacks.filter(func(s): return s.n > 0 and b.abil_ok(b.cur, s)) if b.mode == "@" else b.alive(1 if Db.spells[b.mode].target == "enemy" else 0)
	if l.size(): l.sort_custom(func(x, y): return x.total() > y.total()); b.cursor = l[0].cell
