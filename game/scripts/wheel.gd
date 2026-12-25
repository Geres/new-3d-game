class_name Wheel extends Control
## Кругле дерево талантів: чотири шляхи, три кільця.
signal picked(t: String)
signal hovered(t: String)
const BASE := {order = 225.0, power = 315.0, anarchy = 135.0, mastery = 45.0}
const RAD := [0.0, 112.0, 192.0, 274.0]
var btns := {}

func _init() -> void:
	custom_minimum_size = Vector2(620, 620)

func at(t: String) -> Vector2:
	var d: Dictionary = Db.talents[t]; var same := []
	for k in Db.talents:
		if Db.talents[k].path == d.path and Db.talents[k].ring == d.ring: same.append(k)
	var i := same.find(t); var a: float = BASE[d.path] + (0.0 if same.size() == 1 else [-23.0, 23.0][i])
	return Vector2(310, 310) + Vector2.from_angle(deg_to_rad(a)) * RAD[d.ring]

func build() -> void:
	for t in Db.talents:
		var d: Dictionary = Db.talents[t]
		var b := Button.new(); b.size = Vector2(66, 66); b.position = at(t) - b.size * 0.5; add_child(b); btns[t] = b
		var i := TextureRect.new(); i.texture = load("res://assets/icons/%s.png" % d.icon); i.expand_mode = TextureRect.EXPAND_IGNORE_SIZE; i.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED; i.set_anchors_and_offsets_preset(PRESET_FULL_RECT, PRESET_MODE_MINSIZE, 14); i.mouse_filter = MOUSE_FILTER_IGNORE; b.add_child(i); b.set_meta("i", i)
		b.pressed.connect(func(): picked.emit(t)); b.mouse_entered.connect(b.grab_focus)
		b.focus_entered.connect(func(): Snd.play("move", 0.25); hovered.emit(t))
	# сусіди для хрестовини й стіка: найближчий талант у потрібному напрямку
	for t in btns:
		for q in [[SIDE_LEFT, Vector2.LEFT], [SIDE_RIGHT, Vector2.RIGHT], [SIDE_TOP, Vector2.UP], [SIDE_BOTTOM, Vector2.DOWN]]:
			var best := ""; var bs := 1e9
			for k in btns:
				if k == t: continue
				var v := at(k) - at(t); var c := v.normalized().dot(q[1])
				if c < 0.55: continue
				var s := v.length() / (c * c)
				if s < bs: bs = s; best = k
			if best != "": btns[t].set_focus_neighbor(q[0], btns[t].get_path_to(btns[best]))
	refresh()

func first() -> Button:
	for t in btns:
		if G.can_learn(t): return btns[t]
	return btns["o1"]

func refresh() -> void:
	for t in btns:
		var d: Dictionary = Db.talents[t]; var c: Color = Db.paths[d.path].col; var b: Button = btns[t]
		var own := G.has(t); var can := G.can_learn(t)
		var n := UI.box(c.darkened(0.55) if own else Color(0.11, 0.095, 0.09), c if own else (c.darkened(0.25) if can else Color(0.3, 0.27, 0.24)), 3 if own or can else 1, 33, 4)
		var f: StyleBoxFlat = n.duplicate(); f.border_color = Color.WHITE; f.set_border_width_all(4)
		b.add_theme_stylebox_override("normal", n); b.add_theme_stylebox_override("hover", f); b.add_theme_stylebox_override("focus", f); b.add_theme_stylebox_override("pressed", f)
		(b.get_meta("i") as TextureRect).modulate = Color.WHITE if own else (c.lightened(0.1) if can else Color(0.45, 0.42, 0.4))
	queue_redraw()

func _draw() -> void:
	var o := Vector2(310, 310)
	for r in [1, 2, 3]: draw_arc(o, RAD[r], 0, TAU, 96, Color(0.42, 0.31, 0.18, 0.55), 1.5, true)
	for i in 4: draw_line(o + Vector2.from_angle(i * PI / 2) * 46, o + Vector2.from_angle(i * PI / 2) * 306, Color(0.42, 0.31, 0.18, 0.4), 1.5, true)
	for t in Db.talents:
		var d: Dictionary = Db.talents[t]
		for k in Db.talents:
			if Db.talents[k].path == d.path and Db.talents[k].ring == d.ring + 1:
				if d.ring == 2 and at(t).distance_to(at(k)) > 130: continue
				draw_line(at(t), at(k), Color(Db.paths[d.path].col, 0.8 if G.has(t) and G.has(k) else 0.22), 3.0, true)
	draw_circle(o, 44, Color(0.13, 0.1, 0.085)); draw_arc(o, 44, 0, TAU, 48, UI.GOLD, 2.5, true)
	draw_string(UI.head, o + Vector2(-40, 14), str(G.s.points), HORIZONTAL_ALIGNMENT_CENTER, 80, 42, UI.GOLD)
	for p in Db.paths:
		var v := Vector2(150 if BASE[p] in [225.0, 135.0] else 470, 20 if BASE[p] > 180.0 else 612)
		draw_string(UI.head, v + Vector2(-150, 0), "%s %d" % [Db.paths[p].name, G.path_steps(p)], HORIZONTAL_ALIGNMENT_LEFT if v.x < 300 else HORIZONTAL_ALIGNMENT_RIGHT, 300, 26, Db.paths[p].col)
