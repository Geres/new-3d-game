class_name Crypt extends World
## Підземелля під каплицею: рунні плити, портали над прірвою, зала Ліхтаря.
const TONE := Color(0.46, 0.5, 0.6)
const PLATES := ["hourglass", "fire", "hand", "crown_a", "book_open", "shield", "sword", "skull", "flask_full"]
const ORDER := ["fire", "shield", "crown_a", "skull"]
var plates := []       # {pos, icon, mesh}
var done := 0
var on := -1
var gate: Node3D
var gate_col: CollisionShape3D
var portals := []      # {pos, to, yaw}
var _in := -1

func _init() -> void:
	land = "crypt"; title = "Підземелля під каплицею"; music = "dark"; cycle = false; riding = false; stone_base = 200; pref = "k"
	sites_def = {"c_crypt": [0.0, -70.0, 0.0]}; stones_def = []
	finds_def = [["sack", -5.0, 24.5], ["herb", 9.0, 3.0], ["page", -11.5, -40.0], ["sack", 11.5, -47.0]]

func blocked(_a: Vector3, b: Vector3) -> bool: return y(b.x, b.z) < -1.5

func marks() -> Array: return []

func build(step: Callable) -> void:
	rng.seed = 9
	t = Terrain.new(); t.kind = "crypt"; add_child(t); t.build()
	body = StaticBody3D.new(); add_child(body)
	await step.call(0.4, "Спускаюся сходами")
	_light(); grass_root = Node3D.new(); add_child(grass_root)
	_walls()
	await step.call(0.7, "Вирізаю руни")
	_plates(); _portals(); _dress(); _finds()
	_boxes()
	for id in sites_def: _site(id)
	await step.call(0.95, "Гашу смолоскипи")

func _light() -> void:
	super()
	env.background_mode = Environment.BG_COLOR; env.background_color = Color(0.008, 0.01, 0.016)
	env.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR; env.ambient_light_color = Color(0.35, 0.45, 0.62); env.ambient_light_energy = 0.85
	env.fog_density = 0.014; env.fog_light_color = Color(0.03, 0.05, 0.075); env.fog_aerial_perspective = 0.0; env.fog_sun_scatter = 0.0; env.fog_sky_affect = 0.0; env.glow_intensity = 0.8
	sun.light_energy = 0.3; sun.light_color = Color(0.5, 0.65, 1.0); sun.rotation_degrees = Vector3(-70, 25, 0)

## Стіна кімнати, лицем усередину: (x0,z0)-(x1,z1), отвір по центру.
func _side(x0: float, z0: float, x1: float, z1: float, ry: float, hole := false) -> void:
	var n := int(Vector2(x1 - x0, z1 - z0).length() / 2.0); var parts := []
	for i in n:
		var k := (i + 0.5) / n; var c := Vector3(lerpf(x0, x1, k), 0, lerpf(z0, z1, k)); var off := absf((k - 0.5) * n * 2.0)
		for f in 2:
			if hole and off < 2.0 and f == 0: continue
			for s in ([0.0, 180.0] if hole else [0.0]): parts.append(["village/Wall_UnevenBrick_Straight", Transform3D(Basis(Vector3.UP, deg_to_rad(ry + s)), Vector3(c.x, f * 3.0 - 0.05, c.z))])
		if not (hole and off < 2.0): box(Vector3(c.x, 3, c.z), Vector3(2, 6, 0.7), ry)
	add_child(Art.merged(parts, TONE))

func _room(x: float, z0: float, z1: float, south := true) -> void:
	_side(-x, z0, -x, z1, 90); _side(x, z0, x, z1, -90)
	if south: _side(-x, z1, x, z1, 180)

func _walls() -> void:
	_room(8, 22, 36); _room(12, 0, 22, false); _room(14, -52, 0, false); _room(18, -90, -52, false)
	for q in [[-12, 22, 12], [-14, 0, 14], [-18, -52, 18]]: _side(q[0], q[1], q[2], q[1], 0, true)
	_side(-18, -90, 18, -90, 0)
	for q in [[-7.4, 31], [7.4, 27], [-11.4, 17], [11.4, 6], [-13.4, -5], [13.4, -8], [-13.4, -42], [13.4, -42], [-17.4, -58], [17.4, -58], [-17.4, -80], [17.4, -80]]: _torch(q[0], q[1])

func _torch(x: float, z: float) -> void:
	var p := Vector3(x, 2.2, z); var o := Art.inst("res://assets/props/Torch_Metal.gltf"); o.position = p; o.rotation.y = PI / 2 * (1 if x < 0 else -1); add_child(o)
	var l := OmniLight3D.new(); l.light_color = Color(1.0, 0.62, 0.3); l.light_energy = 4.5; l.omni_range = 15.0; l.position = p + Vector3(0.5 if x < 0 else -0.5, 0.6, 0); l.distance_fade_enabled = true; l.distance_fade_begin = 45.0; add_child(l)
	_glow(p + Vector3(0.35 if x < 0 else -0.35, 0.45, 0), Color(1, 0.55, 0.2), 1.5)

func _icon(p: Vector3, icon: String, c: Color, s: float, flat: bool) -> Sprite3D:
	var i := Sprite3D.new(); i.texture = load("res://assets/icons/%s.png" % icon); i.pixel_size = s / 128.0; i.modulate = c; i.shaded = false; i.position = p; i.double_sided = true
	if flat: i.rotation.x = -PI / 2
	add_child(i); return i

func solved() -> bool: return "crypt_plates" in G.s.found

func _plates() -> void:
	for i in 9:
		var p := Vector3((i % 3 - 1) * 3.4, 0, 7.6 + (i / 3) * 3.4)
		var b := BoxMesh.new(); b.size = Vector3(2.2, 0.14, 2.2); b.material = Art.mat(Color(0.25, 0.28, 0.34), 0.9)
		var m := MeshInstance3D.new(); m.mesh = b; m.position = p + Vector3(0, 0.03, 0); add_child(m)
		plates.append({pos = p, icon = PLATES[i], mesh = m, sign = _icon(p + Vector3(0, 0.115, 0), PLATES[i], Color(0.45, 0.6, 0.75), 1.5, true)})
	gate = Art.merged([["village/Wall_UnevenBrick_Door_Flat", Art.xf(-1, 0, 0)], ["village/Wall_UnevenBrick_Straight", Art.xf(1, 0, 0)]], Color(0.32, 0.36, 0.46)); gate.position = Vector3(0, 0, 0); add_child(gate)
	gate_col = CollisionShape3D.new(); var s := BoxShape3D.new(); s.size = Vector3(4, 3, 0.7); gate_col.shape = s; gate_col.position = Vector3(0, 1.5, 0); body.add_child(gate_col)
	_sign(-6.5, 23.2, "Напис на стіні", "«Плити пам'ятають порядок, у якому ми гасили світло: вогонь, щит, корона, череп. Хто помилиться, той почне спочатку.»")
	_sign(6, -2.0, "Напис біля порталів", "«Синій веде до фіалкового. Червоний веде до скарбу. Зелений веде до лайки.»")
	if solved():
		for q in plates:
			if q.icon in ORDER: q.sign.modulate = Color(0.5, 1.0, 0.7)
		_open(true)

func _sign(x: float, z: float, ti: String, tx: String) -> void:
	var o := Art.merged([["props/Stool", Art.xf(0, 0, 0)], ["props/Scroll_1", Art.xf(0, 0.5, 0, 20, 1.4)]]); o.position = Vector3(x, 0, z); add_child(o); _glow(Vector3(x, 0.8, z), Color(0.6, 0.85, 1.0), 1.4)
	uses.append({id = "sign", title = ti, text = tx, pos = o.position, r = 2.4, label = "Прочитати напис"})

func _open(instant := false) -> void:
	gate_col.disabled = true
	if instant: gate.position.y = -3.4
	else: create_tween().set_trans(Tween.TRANS_SINE).tween_property(gate, "position:y", -3.4, 2.2)

func _portals() -> void:
	var c := {blue = Color(0.25, 0.5, 1.0), red = Color(1.0, 0.28, 0.2), green = Color(0.3, 1.0, 0.4), violet = Color(0.75, 0.35, 1.0), white = Color(0.85, 0.9, 1.0)}
	for q in [["blue", -8.0, -8.5, Vector3(-9, 0, -20.6)], ["red", 0.0, -8.5, Vector3(9, 0, -22.4)], ["green", 8.0, -8.5, Vector3(0, 0, 32)], ["violet", -9.0, -24.2, Vector3(0, 0, -37.5)], ["white", 7.0, -25.4, Vector3(0, 0, -4)], ["white", -11.0, -37.0, Vector3(0, 0, -4)]]:
		var o := Art.portal(c[q[0]], 0.9); o.position = Vector3(q[1], 0, q[2]); add_child(o); portals.append({pos = o.position, to = q[3]})
	chest = Art.inst("res://assets/props/Chest_Wood.gltf"); chest.position = Vector3(10.6, 0, -25.4); chest.rotation_degrees.y = -30; add_child(chest); solid(10.6, -25.4, 0.6, 1.2)
	uses.append({id = "box", key = "crypt_chest", gold = 150, item = "h_seven", pos = chest.position, r = 2.4, label = "Відкрити скриню"})
	if "crypt_chest" in G.s.found: open_chest(true)

func _dress() -> void:
	props([["props/Barrel", 5.5, 34, 0], ["props/Barrel", 6.3, 33.2, 0], ["village/Prop_Crate", -6, 34, 20], ["props/Bench", 10, 12, 90], ["village/Prop_Brick1", -10, 4, 0], ["village/Prop_Brick3", 12, -46, 0], ["props/Banner_1", -2.4, -89.4, 0, 1.4, 5.0], ["props/Banner_1", 3.4, -89.4, 0, 1.4, 5.0]], TONE)
	fire(Vector3(0, 1.1, -86), 0.9, false); var a := Node3D.new(); a.position = Vector3(0, 0, -86); add_child(a); Art._cyl(a, 0.9, 0.75, 1.1, 0.55, Art.mat(Color(0.3, 0.33, 0.4), 0.9)); solid(0, -86, 1.0, 1.5)
	uses.append({id = "gate", to = "city", pos = Vector3(0, 0, 34.6), r = 2.4, label = "Піднятися в місто"})
	var o := Art.portal(Color(1.0, 0.8, 0.4), 1.0); o.position = Vector3(12, 0, -86); add_child(o)
	uses.append({id = "gate", to = "city", pos = o.position, r = 2.6, label = "Вийти порталом у місто"})

## Щокадру: на якій плиті стоїть Ярина і чи не зайшла вона в портал.
func tick(p: Player) -> void:
	p.lamp(1.0)
	var w := -1
	for i in portals.size():
		if Vector2(portals[i].pos.x - p.position.x, portals[i].pos.z - p.position.z).length() < 1.0: w = i
	if w >= 0 and _in < 0:
		p.position = portals[w].to + Vector3(0, 0.2, 0); p.velocity = Vector3.ZERO; p.snap(); Snd.play("magic", 0.9); _in = -1; return
	_in = w
	if solved(): return
	var n := -1
	for i in 9:
		if absf(plates[i].pos.x - p.position.x) < 1.0 and absf(plates[i].pos.z - p.position.z) < 1.0: n = i
	if n == on: return
	on = n
	if n < 0: return
	if plates[n].icon == ORDER[done]:
		done += 1; plates[n].sign.modulate = Color(0.5, 1.0, 0.7); Snd.play("wood", 0.8, 0.8 + done * 0.15)
		if done == ORDER.size():
			G.s.found.append("crypt_plates"); _open(); Snd.play("ok"); G.toast.emit("Плити згадали порядок. Прохід відчинено"); G.save_soft(p)
	elif not (plates[n].icon in ORDER.slice(0, done)):
		if done > 0: G.toast.emit("Плити погасли. Спочатку")
		done = 0; Snd.play("error", 0.6)
		for q in plates: q.sign.modulate = Color(0.45, 0.6, 0.75)
