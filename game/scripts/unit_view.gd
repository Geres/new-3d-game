class_name UnitView extends PanelContainer
## Огляд загону: жива модель, що обертається, і всі характеристики.
var _vp: SubViewport
var _pivot: Node3D
var _cam: Camera3D
var _env: Environment
var _v: VBoxContainer
var _id := ""

func _init(h := 430.0) -> void:
	add_theme_stylebox_override("panel", UI.box(Color(0.1, 0.08, 0.075, 0.95), Color(0.42, 0.31, 0.18), 1, 6, 12))
	var row := UI.hb(14); add_child(row)
	var c := SubViewportContainer.new(); c.stretch = true; physics_interpolation_mode = Node.PHYSICS_INTERPOLATION_MODE_OFF; c.custom_minimum_size = Vector2(230, h); c.mouse_filter = MOUSE_FILTER_IGNORE; row.add_child(c)
	_vp = SubViewport.new(); _vp.own_world_3d = true; _vp.msaa_3d = Viewport.MSAA_2X; c.add_child(_vp)
	var we := WorldEnvironment.new(); _env = Environment.new(); _env.background_mode = Environment.BG_COLOR; _env.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR; _env.ambient_light_color = Color(0.7, 0.78, 1.0); _env.ambient_light_energy = 0.6; _env.tonemap_mode = Environment.TONE_MAPPER_ACES
	we.environment = _env; _vp.add_child(we)
	var l := DirectionalLight3D.new(); l.rotation_degrees = Vector3(-30, 40, 0); l.light_color = Color(1, 0.88, 0.7); l.light_energy = 1.8; _vp.add_child(l)
	_pivot = Node3D.new(); _vp.add_child(_pivot)
	_cam = Camera3D.new(); _cam.fov = 30; _vp.add_child(_cam)
	_v = UI.vb(5); _v.custom_minimum_size.x = 330; row.add_child(_v)

func show_unit(id: String, n: int, foe := false) -> void:
	for x in _v.get_children(): _v.remove_child(x); x.queue_free()
	var u: Dictionary = Db.units[id]
	_v.add_child(UI.label(u.name, 28, Color(1, 0.55, 0.35) if foe else UI.GOLD, UI.head))
	if id == "hero": _v.add_child(UI.label("Десятий слот, рівень %d" % G.s.level, 20, UI.DIM))
	elif foe: _v.add_child(UI.label("У загоні %d" % n, 20, UI.DIM))
	else: _v.add_child(UI.label("У загоні %d, найбільше %d" % [n, G.cap(id)], 20, UI.DIM))
	var g := GridContainer.new(); g.columns = 4; g.add_theme_constant_override("h_separation", 12); g.add_theme_constant_override("v_separation", 2); _v.add_child(g)
	var st := [["Здоров'я", str(u.hp)], ["Хід", str(u.spd)], ["Атака", str(u.atk)], ["Черга", str(u.init)], ["Захист", str(u.def)], ["Шкода", "%d-%d" % u.dmg]]
	if u.has("shots"): st += [["Постріли", str(u.shots)], ["Дальність", str(u.range)]]
	if not foe and id != "hero": st += [["Лідерство", str(u.lead)], ["Ціна", str(u.cost)]]
	for q in st: g.add_child(UI.label(q[0], 19, UI.DIM)); g.add_child(UI.label(q[1], 20, UI.TEXT, UI.bold))
	_v.add_child(UI.label(u.trait_name, 20, UI.TEXT, UI.bold)); _v.add_child(UI.wrap(u.trait_text, 330, 18, UI.DIM))
	if Db.abil.has(id):
		var a: Dictionary = Db.abil[id]
		var h := UI.hb(8); _v.add_child(h)
		var t := TextureRect.new(); t.texture = load("res://assets/icons/%s.png" % a.icon); t.expand_mode = TextureRect.EXPAND_IGNORE_SIZE; t.custom_minimum_size = Vector2(30, 30); t.modulate = UI.GOLD; h.add_child(t)
		h.add_child(UI.label("%s%s" % [a.name, "" if a.kind == "passive" else " (раз на %d раунди)" % a.cd], 20, UI.GOLD, UI.bold))
		_v.add_child(UI.wrap(a.text, 330, 18, UI.DIM))
	if id == _id and id != "hero": return
	_id = id
	for x in _pivot.get_children(): _pivot.remove_child(x); x.queue_free()
	var d: Dictionary = u.looks[0]
	var m: Node3D = Player.battle_hero() if id == "hero" else Art.animal(d) if d.has("file") else Art.human(d)
	_pivot.add_child(m); Art.play(m, u.idle, 0.0); _pivot.rotation.y = -0.5
	_env.background_color = Color(0.17, 0.085, 0.055) if foe else Color(0.09, 0.115, 0.135)
	var s: float = d.get("scale", 1.0)
	if d.get("file", "") == "Yeti.gltf": _cam.look_at_from_position(Vector3(0, 1.9, 8.2) * s, Vector3(0, 1.35, 0) * s)
	elif d.get("file", "") == "Bull.gltf": _cam.look_at_from_position(Vector3(0, 1.8, 7.0), Vector3(0, 0.9, 0))
	elif d.has("file"): _cam.position = Vector3(0, 0.95, 4.2); _cam.look_at_from_position(_cam.position, Vector3(0, 0.55, 0))
	else: _cam.look_at_from_position(Vector3(0, 1.25, 4.6) * s, Vector3(0, 0.95, 0) * s)

func _process(dt: float) -> void:
	_pivot.rotation.y += dt * 0.45
