class_name World extends Node3D
## Наповнення землі: ліс, село, міст, застава, мешканці, місця боїв, скриня.

var t: Terrain
var rng := RandomNumberGenerator.new()
var uses: Array = []          # {pos, r, label, act, node}
var sites := {}               # id -> {pos, yaw, r, node, line, squads}
var env: Environment
var sun: DirectionalLight3D
var body: StaticBody3D
var grass_root: Node3D
var chest: Node3D
var blockers: Array = []      # [x, z, r] — перешкоди для гексів
var land := "home"
var title := "Вільшанське прикордоння"
var town := ["Вільшанка", -30.0, 4.0]
var riding := true
var cycle := true          # чи йде тут зміна дня й ночі
var _sky: ProceduralSkyMaterial
var _lt := 0.0
var _was_night := false
var music := "map1"
var stone_base := 0
var pref := "f"
var sites_def: Dictionary = SITES
var stones_def: Array = STONES
var finds_def: Array = FINDS
const SITES := {"farm": [56.0, 46.0, -90.0], "bridge": [18.0, -43.5, 0.0], "fort": [-22.0, -82.0, 0.0], "drill": [-64.0, 60.0, 0.0], "n_field": [50.0, 8.0, 0.0], "n_wood": [-66.0, -78.0, 0.0]}
# скрині зі спорядженням: [ключ, x, z, поворот, золото, речі]
const TEST_GOLD := 10       # тестова збірка: у скринях удесятеро більше золота
const BOXES := {
	home = [["b0", 9.0, 89.0, 200, 60, ["t_belt", "p_shoes", "x_tear"]], ["b1", -22.0, 40.0, 150, 80, ["w_axe", "r_hunter", "p_bridle"]], ["b2", 23.0, 70.0, 160, 100, ["b_mail", "p_saddle2"]], ["b3", 24.5, 1.0, 200, 100, ["w_spear", "x_coin", "a_ember"]],
		["b4", 66.0, 54.0, 250, 120, ["f_iron", "t_iron", "x_spark"]], ["b5", 57.0, 2.0, 220, 120, ["x_fang", "p_cloth"]], ["b6", -72.0, -72.0, 120, 160, ["x_glass", "r_blood", "p_bell"]], ["b7", 12.0, -80.0, 240, 150, ["w_staff", "r_moon", "p_saddle3"]]],
	city = [["b8", -13.0, 64.0, 90, 150, ["h_fog", "g_fog"]], ["b9", -41.0, 30.0, 90, 180, ["b_guard", "p_bridle2"]], ["b10", 11.0, 3.0, 250, 160, ["x_crown", "p_shoes2"]], ["b11", -36.0, -26.0, 90, 200, ["p_cloth2", "x_feather"]]],
	crypt = [["b12", -11.0, -46.0, 90, 150, ["t_frost", "w_seven"]]],
	snow = [["b13", 8.0, 98.0, 210, 200, ["r_frost", "p_mane"]], ["b14", -42.0, 70.0, 120, 200, ["w_fog", "b_seven"]], ["b15", 42.0, 57.0, 270, 220, ["x_root", "a_lamp"]], ["b16", 12.0, 38.0, 230, 220, ["g_seven", "a_oath"]]]}

func _boxes() -> void:
	for q in BOXES.get(land, []):
		var n := Art.inst("res://assets/props/Chest_Wood.gltf"); var p := Vector3(q[1], y(q[1], q[2]), q[2]); n.position = p; n.rotation_degrees.y = q[3]; add_child(n); solid(q[1], q[2], 0.7, 1.2)
		uses.append({id = "box", key = q[0], gold = q[4] * TEST_GOLD, items = q[5], node = n, pos = p, r = 2.8, label = "Відкрити скриню"})
		if q[0] in G.s.found: open_chest(true, n)
		else: _glow(p + Vector3(0, 0.9, 0), Color(1.0, 0.75, 0.35), 1.6).name = "glow_" + q[0]
const CAMPS := [[30.0, 66.0], [6.0, -76.0]]
const STONES := [[-13.0, 47.0, "Роздоріжжя"], [24.5, -5.0, "Берег Вільші"], [-30.0, -56.0, "Стежка до застави"], [-77.0, 4.0, "Червоне дерево"]]
var finds_total := 0
var find_nodes := {}
var _map: ImageTexture

func build(step: Callable) -> void:
	rng.seed = 77
	t = Terrain.new(); add_child(t); t.build()
	body = StaticBody3D.new(); add_child(body)
	await step.call(0.3, "Саджу ліс")
	_light()
	_trees()
	await step.call(0.5, "Сію траву")
	_grass()
	await step.call(0.65, "Будую Вільшанку")
	_village(); _bridge(); _fort(); _farm(); _start()
	await step.call(0.8, "Кличу людей")
	_people()
	_chest(); _stones(); _finds(); _gate()
	camp(30, 66, 200, Color(0.75, 0.16, 0.12), Color(0.92, 0.82, 0.6)); camp(6, -76, 150, Color(0.16, 0.3, 0.55), Color(0.9, 0.8, 0.55))
	_boxes()
	for id in sites_def: _site(id)
	await step.call(0.95, "Сідлаю коня")

func y(x: float, z: float) -> float: return t.height(x, z)

## Чи не можна сюди ступити (глибока вода, прірва).
func blocked(from: Vector3, to: Vector3) -> bool: return from.y < 1.2 and y(to.x, to.z) < Terrain.WATER - 0.55

## Куди відійти від межі бою.
func retreat(id: String, from: Vector3) -> Vector3:
	var s: Dictionary = sites[id]; var o: Vector3 = from - s.pos; o.y = 0
	var p: Vector3 = s.pos + o.normalized() * (s.r + 3.0)
	if id == "bridge" and p.z > -31.0 and absf(p.x - 18.0) < 9.0: return Vector3(18, 1.7, -27.0)
	p.y = y(p.x, p.z) + 0.2
	return p

## Позначки завдань для компаса й карти.
func marks() -> Array:
	match int(G.s.stage):
		0, 3: return [Vector3(-29, 0, 26)]
		1: return [Vector3(-18.6, 0, 26)]
		4: return [Vector3(-22, 0, -97)]
	return []

func tick(p: Player) -> void:
	if not cycle: p.lamp(1.0); return
	var dt := get_process_delta_time(); var was: float = G.s.clock
	G.s.clock = fmod(was + dt / 960.0, 1.0)
	if was < 0.25 and G.s.clock >= 0.25: G.s.day += 1
	_lt -= dt
	if _lt <= 0.0: _lt = 1.5; daylight()
	else: _sun_pos()
	p.lamp(dark())
	var n := G.night()
	if n != _was_night:
		_was_night = n; G.toast.emit("Сутеніє. Уночі на полях з'являються інші вороги" if n else "Світає. Нічні вороги розійшлися")
	_nights(p.position)

## 0 удень, 1 уночі.
func dark() -> float: return 1.0 if not cycle else 1.0 - smoothstep(-0.14, 0.12, sin((G.s.clock - 0.25) * TAU))

func _sun_pos() -> void:
	var e := sin((G.s.clock - 0.25) * TAU)
	if e > -0.05: sun.rotation_degrees = Vector3(-lerpf(8.0, 52.0, clampf(e, 0.0, 1.0)), lerpf(118.0, -58.0, clampf((G.s.clock - 0.25) / 0.5, 0.0, 1.0)), 0)
	else: sun.rotation_degrees = Vector3(-42, 28, 0)

## Кольори неба, сонця й туману для поточної години.
func daylight() -> void:
	var e := sin((G.s.clock - 0.25) * TAU); var d := dark(); var warm := smoothstep(0.62, 0.02, e) * (1.0 - d)
	_sun_pos()
	var c := _tones()
	sun.light_color = Color(1.0, 0.95, 0.88).lerp(Color(1.0, 0.62, 0.36), warm).lerp(Color(0.55, 0.7, 1.0), d)
	sun.light_energy = lerpf(1.7, 1.25, warm) * (1.0 - d) + 0.5 * d
	if absf(e) < 0.09: sun.light_energy *= 0.35 + absf(e) * 7.0
	_sky.sky_top_color = c[0].lerp(Color(0.2, 0.24, 0.45), warm).lerp(Color(0.012, 0.022, 0.06), d)
	_sky.sky_horizon_color = c[1].lerp(Color(0.98, 0.58, 0.36), warm).lerp(Color(0.07, 0.11, 0.19), d)
	_sky.ground_horizon_color = c[1].lerp(Color(0.6, 0.4, 0.33), warm).lerp(Color(0.04, 0.06, 0.1), d); _sky.ground_bottom_color = Color(0.2, 0.17, 0.15).lerp(Color(0.02, 0.025, 0.04), d)
	env.fog_light_color = c[2].lerp(Color(0.85, 0.55, 0.42), warm).lerp(Color(0.07, 0.11, 0.19), d)
	env.ambient_light_source = Environment.AMBIENT_SOURCE_SKY if d < 0.5 else Environment.AMBIENT_SOURCE_COLOR
	env.ambient_light_color = Color(0.36, 0.48, 0.72); env.ambient_light_energy = lerpf(0.85, 0.3, d * 2.0) if d < 0.5 else lerpf(0.3, 0.55, d * 2.0 - 1.0)

func _tones() -> Array: return [Color(0.2, 0.36, 0.62), Color(0.76, 0.72, 0.64), Color(0.76, 0.68, 0.58)]

## Нічні вороги: стоять лише поночі й один раз за ніч.
func _nights(p: Vector3) -> void:
	for id in sites:
		if not Db.battles[id].get("night", false): continue
		var s: Dictionary = sites[id]
		var on: bool = G.night() and int(G.s.nights.get(id, 0)) != _night_no()
		if on and not s.live and Vector2(p.x - s.pos.x, p.z - s.pos.z).length() < s.r + 5.0: on = false
		s.live = on; s.node.visible = on
func _night_no() -> int: return G.s.day + (1 if G.s.clock > 0.5 else 0)

func _light() -> void:
	var we := WorldEnvironment.new(); env = Environment.new(); we.environment = env
	var sky := Sky.new(); var sm := ProceduralSkyMaterial.new()
	sm.sky_top_color = Color(0.2, 0.33, 0.55); sm.sky_horizon_color = Color(0.86, 0.66, 0.48)
	sm.ground_horizon_color = Color(0.7, 0.55, 0.42); sm.ground_bottom_color = Color(0.2, 0.17, 0.15)
	sm.sky_curve = 0.11; sm.sun_angle_max = 12.0; sm.sun_curve = 0.08
	sky.sky_material = sm; sky.radiance_size = Sky.RADIANCE_SIZE_128
	env.background_mode = Environment.BG_SKY; env.sky = sky; _sky = sm
	env.ambient_light_source = Environment.AMBIENT_SOURCE_SKY; env.ambient_light_energy = 0.85
	env.tonemap_mode = Environment.TONE_MAPPER_ACES; env.tonemap_exposure = 1.12; env.tonemap_white = 5.0
	env.fog_enabled = true; env.fog_light_color = Color(0.78, 0.63, 0.5); env.fog_density = 0.0042; env.fog_sky_affect = 0.12
	env.fog_aerial_perspective = 0.35; env.fog_sun_scatter = 0.25
	env.glow_enabled = true; env.glow_intensity = 0.55; env.glow_bloom = 0.04; env.glow_hdr_threshold = 1.1
	env.adjustment_enabled = true; env.adjustment_saturation = 0.98; env.adjustment_contrast = 1.04
	add_child(we)
	sun = DirectionalLight3D.new()
	sun.rotation_degrees = Vector3(-33, 52, 0); sun.light_color = Color(1.0, 0.87, 0.7); sun.light_energy = 1.6
	sun.shadow_enabled = true; sun.directional_shadow_mode = DirectionalLight3D.SHADOW_PARALLEL_2_SPLITS
	sun.directional_shadow_max_distance = 75.0; sun.directional_shadow_split_1 = 0.22; sun.shadow_blur = 1.2
	sun.shadow_normal_bias = 1.4
	add_child(sun)
	quality()
	_was_night = G.night()
	if cycle: daylight()

func quality() -> void:
	var q: int = G.cfg.quality
	env.ssao_enabled = q >= 2
	env.ssao_radius = 1.4; env.ssao_intensity = 1.6
	sun.directional_shadow_max_distance = [40.0, 70.0, 100.0][q]
	get_viewport().msaa_3d = [Viewport.MSAA_DISABLED, Viewport.MSAA_2X, Viewport.MSAA_4X][q]
	get_viewport().scaling_3d_scale = [0.8, 1.0, 1.0][q]
	if grass_root:
		for g in grass_root.get_children(): g.visibility_range_end = [30.0, 46.0, 70.0][q]

func _free_spot(x: float, z: float, road_d: float, riv_d: float) -> bool:
	if t.at(t.road, x, z) < road_d or t.at(t.riv, x, z) < riv_d: return false
	if Vector2(x + 30, z - 22).length() < 27: return false
	if Vector2(x + 22, z + 84).length() < 27: return false
	if Vector2(x - 56, z - 46).length() < 20: return false
	if Vector2(x - 18, z + 43.5).length() < 17: return false
	if Vector2(x + 64, z - 60).length() < 19: return false
	for s in STONES:
		if Vector2(x - s[0], z - s[1]).length() < 4.0: return false
	if Vector2(x, z - 84).length() < 9: return false
	if Vector2(x - 50, z - 8).length() < 16 or Vector2(x + 66, z + 78).length() < 16: return false
	for q in BOXES.home:
		if Vector2(x - q[1], z - q[2]).length() < 3.2: return false
	for c in CAMPS:
		if Vector2(x - c[0], z - c[1]).length() < 9.0: return false
	if Vector2(x + 86, z + 4).length() < 9: return false
	return true

func foliage(m: Material, h: float, sway: float, tint := Color.WHITE, flat_n := 0.0) -> ShaderMaterial:
	var s := ShaderMaterial.new(); s.shader = preload("res://shaders/foliage.gdshader")
	s.set_shader_parameter("tex", m.albedo_texture)
	s.set_shader_parameter("height", h); s.set_shader_parameter("sway", sway); s.set_shader_parameter("tint", tint); s.set_shader_parameter("flat_n", flat_n)
	return s

func _mesh_of(path: String, h: float, sway: float, tint := Color.WHITE, flat_n := 0.0) -> Array:
	var n := Art.inst("res://assets/nature/%s.gltf" % path)
	var l := []; Art._flat(n, Transform3D(), l); n.free()
	var m: Mesh = l[0][0].duplicate()
	for i in m.get_surface_count():
		var mt: BaseMaterial3D = m.surface_get_material(i)
		if mt.resource_name.begins_with("Lea") or mt.resource_name in ["Grass", "Flowers"]:
			m.surface_set_material(i, foliage(mt, h, sway, tint if mt.resource_name != "Flowers" else Color.WHITE, flat_n))
		else:
			mt = mt.duplicate(); mt.transparency = BaseMaterial3D.TRANSPARENCY_DISABLED
			if mt.resource_name == "Bark_NormalTree": mt.albedo_color = Color(0.56, 0.66, 0.68)
			if mt.vertex_color_use_as_albedo: mt.vertex_color_use_as_albedo = false
			m.surface_set_material(i, mt)
	return [m, l[0][1]]

func _scatter(mesh: Array, xf: Array, cell: float, vis: float, shadow: bool, parent: Node3D) -> void:
	var cells := {}
	for x in xf:
		var k := Vector2i(floori(x.origin.x / cell), floori(x.origin.z / cell))
		if not cells.has(k): cells[k] = []
		cells[k].append(x)
	for k in cells:
		var c := Vector3((k.x + 0.5) * cell, 0, (k.y + 0.5) * cell)
		c.y = y(c.x, c.z)
		var mm := MultiMesh.new(); mm.transform_format = MultiMesh.TRANSFORM_3D; mm.mesh = mesh[0]
		mm.instance_count = cells[k].size()
		for i in cells[k].size():
			var x: Transform3D = cells[k][i]; x.origin -= c
			mm.set_instance_transform(i, x * mesh[1])
		var mi := MultiMeshInstance3D.new(); mi.multimesh = mm; mi.position = c
		mi.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_ON if shadow else GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		if vis > 0.0:
			mi.visibility_range_end = vis; mi.visibility_range_end_margin = 4.0
		parent.add_child(mi)

func _xf(x: float, z: float, s: float, sink := 0.0, lean := 0.0) -> Transform3D:
	var b := Basis(Vector3.UP, rng.randf() * TAU)
	if lean > 0.0: b = Basis(Vector3(rng.randf() - 0.5, 0, rng.randf() - 0.5).normalized(), rng.randf() * lean) * b
	return Transform3D(b.scaled(Vector3.ONE * s), Vector3(x, y(x, z) - sink, z))

func solid(x: float, z: float, r: float, h := 4.0) -> void:
	var c := CollisionShape3D.new(); var s := CylinderShape3D.new(); s.radius = r; s.height = h
	c.shape = s; c.position = Vector3(x, y(x, z) + h * 0.5 - 0.3, z); body.add_child(c)
	blockers.append([x, z, r])

func box(p: Vector3, size: Vector3, ry := 0.0, block := true) -> void:
	var c := CollisionShape3D.new(); var s := BoxShape3D.new(); s.size = size
	c.shape = s; c.position = p; c.rotation_degrees.y = ry; body.add_child(c)
	if block:
		var b := Basis(Vector3.UP, deg_to_rad(ry))
		var n := maxi(1, roundi(size.x / 1.5)); var m := maxi(1, roundi(size.z / 1.5))
		for i in n:
			for j in m:
				var o := b * Vector3((i + 0.5) / n * size.x - size.x * 0.5, 0, (j + 0.5) / m * size.z - size.z * 0.5)
				blockers.append([p.x + o.x, p.z + o.z, 0.7])

func _trees() -> void:
	var kinds := {}
	var add := func(k: String, x: Transform3D):
		if not kinds.has(k): kinds[k] = []
		kinds[k].append(x)
	var used := {}
	var dens := FastNoiseLite.new(); dens.seed = 5; dens.frequency = 0.022
	for i in 5200:
		var x := rng.randf_range(-124, 124); var z := rng.randf_range(-124, 124)
		if not _free_spot(x, z, 4.6, 10.5): continue
		var d := dens.get_noise_2d(x, z)
		var edge := maxf(absf(x), absf(z)) > 88
		if d < (0.0 if edge else 0.09): continue
		var k := Vector2i(floori(x / 3.4), floori(z / 3.4))
		if used.has(k) or used.has(k + Vector2i(1, 0)) or used.has(k + Vector2i(0, 1)): continue
		if t.normal(x, z).y < 0.72: continue
		used[k] = true
		var a := t.ash(x, z)
		var far := Vector2(x + 22, z + 84).length()
		if a > 0.12 or far < 48 and rng.randf() < 0.7:
			add.call(["DeadTree_1", "DeadTree_3"].pick_random() if rng.randf() < 0.0 else ("DeadTree_1" if rng.randf() < 0.5 else "DeadTree_3"), _xf(x, z, rng.randf_range(0.6, 0.95), 0.1, 0.1))
		elif y(x, z) > 7.5 or z < -20:
			add.call("Pine_1" if rng.randf() < 0.5 else "Pine_3", _xf(x, z, rng.randf_range(1.0, 1.7), 0.05))
		else:
			add.call(["CommonTree_1", "CommonTree_3", "CommonTree_5", "Pine_3"][rng.randi() % 4], _xf(x, z, rng.randf_range(0.85, 1.35), 0.05))
		solid(x, z, 0.38)
	add.call("TwistedTree_1", Transform3D(Basis().scaled(Vector3.ONE * 0.85), Vector3(-90, y(-90, -8) - 0.2, -8)))
	solid(-90, -8, 1.3)
	var tints := {CommonTree_1 = Color(0.95, 0.95, 0.75), CommonTree_3 = Color(1.0, 0.9, 0.6), CommonTree_5 = Color(0.85, 0.95, 0.7), TwistedTree_1 = Color(0.95, 0.62, 0.5), Pine_1 = Color(0.8, 0.9, 0.8), Pine_3 = Color(0.75, 0.9, 0.75)}
	for k in kinds: _scatter(_mesh_of(k, 7.0, 0.16, tints.get(k, Color.WHITE), 0.35), kinds[k], 64.0, 0.0, true, self)
	# каміння
	var rocks := {}
	for i in 190:
		var x := rng.randf_range(-120, 120); var z := rng.randf_range(-120, 120)
		if not _free_spot(x, z, 4.0, 5.5): continue
		var s := rng.randf_range(0.35, 1.0)
		if maxf(absf(x), absf(z)) > 92: s *= 2.6
		var k := "Rock_Medium_%d" % rng.randi_range(1, 3)
		if not rocks.has(k): rocks[k] = []
		rocks[k].append(_xf(x, z, s, 0.25 * s, 0.3))
		solid(x, z, 1.35 * s, 3.0)
	for r in [[-93, -1, 1.5], [-85, -12, 1.8], [-79, -9, 1.0], [-94, 3, 0.9]]:
		rocks["Rock_Medium_1"].append(_xf(r[0], r[1], r[2], 0.3)); solid(r[0], r[1], 1.3 * r[2], 3.0)
	for k in rocks: _scatter(_mesh_of(k, 1, 0), rocks[k], 64.0, 0.0, true, self)
	# кущі й папороть
	var low := {}
	for i in 1500:
		var x := rng.randf_range(-105, 105); var z := rng.randf_range(-105, 105)
		if not _free_spot(x, z, 3.0, 8.0) or t.ash(x, z) > 0.1: continue
		if dens.get_noise_2d(x, z) < -0.02: continue
		var k: String = ["Bush_Common", "Fern_1", "Fern_1", "Bush_Common_Flowers", "Mushroom_Common", "Plant_7"][rng.randi() % 6]
		if not low.has(k): low[k] = []
		low[k].append(_xf(x, z, rng.randf_range(0.45, 0.8) * (0.8 if k == "Mushroom_Common" else 1.0)))
	for k in low: _scatter(_mesh_of(k, 1.6, 0.06, Color(0.85, 0.95, 0.7), 0.5), low[k], 32.0, 65.0, false, self)

func _grass() -> void:
	grass_root = Node3D.new(); add_child(grass_root)
	var sets := {"Grass_Common_Short": [52000, 0.26, 0.5], "Grass_Wispy_Tall": [5000, 0.3, 0.5], "Flower_3_Group": [420, 0.35, 0.5], "Flower_4_Group": [320, 0.3, 0.42], "Clover_1": [900, 0.3, 0.5]}
	for k in sets:
		var xs := []
		for i in sets[k][0]:
			var x := rng.randf_range(-100, 100); var z := rng.randf_range(-100, 100)
			if t.at(t.road, x, z) < 2.4 or t.at(t.riv, x, z) < 9.0: continue
			if t.ash(x, z) > 0.15 or t.normal(x, z).y < 0.84: continue
			if Vector2(x + 30, z - 22).length() < 17: continue
			xs.append(_xf(x, z, rng.randf_range(sets[k][1], sets[k][2])))
		_scatter(_mesh_of(k, 1.4, 0.14, Color(1.5, 1.35, 0.75) if k.begins_with("Grass") else Color(0.9, 0.95, 0.6), 1.0), xs, 16.0, 46.0, false, grass_root)
	quality()

## Будинок із модулів по 2 м: стіни, вікна, двері, дах.
func house(x: float, z: float, ry: float, w: int, d: int, floors: int, brick := true, tone := Color.WHITE, roofless := false) -> void:
	var parts := []
	var gy := y(x, z)
	for q in [[-w / 2.0, -d / 2.0], [w / 2.0, -d / 2.0], [-w / 2.0, d / 2.0], [w / 2.0, d / 2.0]]:
		var p: Vector3 = Vector3(x, 0, z) + Basis(Vector3.UP, deg_to_rad(ry)) * Vector3(q[0], 0, q[1])
		gy = minf(gy, y(p.x, p.z))
	gy += 0.05
	for f in floors:
		var st := "village/Wall_UnevenBrick_" if (brick and f == 0) else "village/Wall_Plaster_"
		var fy := f * 3.0
		for side in 4:
			var ln: int = w if side % 2 == 0 else d
			var off: float = d / 2.0 if side % 2 == 0 else w / 2.0
			var n: int = ln / 2
			for i in n:
				var lx := -ln / 2.0 + 1.0 + 2.0 * i
				var wt := Transform3D(Basis(Vector3.UP, deg_to_rad(90.0 * side)), Vector3.ZERO) * Transform3D(Basis(), Vector3(lx, fy, off))
				var door := f == 0 and side == 0 and i == n / 2
				var win := not door and (i + side + f) % 2 == 0
				if door:
					parts.append([st + "Door_Flat", wt])
					parts.append(["village/DoorFrame_Flat_WoodDark", wt])
					parts.append(["village/Door_1_Flat", wt * Art.xf(-0.51, 0, 0)])
				elif win:
					parts.append([st + "Window_Wide_Flat", wt])
					parts.append(["village/Window_Wide_Flat1", wt])
					if f == 0 or side == 0: parts.append(["village/WindowShutters_Wide_Flat_Open", wt])
				else:
					parts.append([st + "Straight" if f == 0 and brick else "village/Wall_Plaster_WoodGrid", wt])
			var ct := Transform3D(Basis(Vector3.UP, deg_to_rad(90.0 * side)), Vector3.ZERO) * Transform3D(Basis(), Vector3(-ln / 2.0, fy, off))
			parts.append(["village/Corner_Exterior_Wood", ct])
	var top := floors * 3.0
	if roofless:
		parts = parts.filter(func(q): return not (q[1].origin.y > (floors - 1) * 3.0 - 0.1 and int(q[1].origin.x * 3.0 + q[1].origin.z * 5.0) % 3 == 0 and "Wall" in q[0]))
	else: parts.append(["village/Roof_RoundTiles_%dx%d" % [w, d], Art.xf(0, top, 0)])
	if not roofless:
		parts.append(["village/Roof_Front_Brick%d" % w, Art.xf(0, top, d / 2.0)])
		parts.append(["village/Roof_Front_Brick%d" % w, Art.xf(0, top, -d / 2.0, 180)])
	if not roofless: parts.append(["village/Prop_Chimney", Art.xf(w * 0.25, top + 0.6, -d * 0.2)])
	var m := Art.merged(parts, tone)
	m.position = Vector3(x, gy, z); m.rotation_degrees.y = ry
	add_child(m)
	box(Vector3(x, gy + top * 0.5, z), Vector3(w + 0.3, top, d + 0.3), ry)

func props(list: Array, tone := Color.WHITE) -> void:
	var parts := []
	for p in list:
		parts.append([p[0], Transform3D(Basis(Vector3.UP, deg_to_rad(p[3])).scaled(Vector3.ONE * (p[4] if p.size() > 4 else 1.0)), Vector3(p[1], y(p[1], p[2]) + (p[5] if p.size() > 5 else 0.0), p[2]))])
	add_child(Art.merged(parts, tone))

func _village() -> void:
	house(-42, 12, 40, 6, 8, 2)
	house(-28, 6, -5, 6, 6, 1, false)
	house(-46, 30, 95, 6, 8, 1)
	house(-34, 42, 165, 6, 6, 2)
	house(-15, 38, 215, 4, 6, 1, false)
	house(-10, 21, 270, 6, 8, 2)
	props([["props/Stall_Empty", -26, 17, 150], ["props/Stall_Cart_Empty", -33, 15, 200], ["props/FarmCrate_Apple", -25.2, 18.5, 20], ["props/FarmCrate_Carrot", -27, 18.9, 70],
		["props/Barrel_Apples", -23.8, 17, 0], ["props/Barrel", -38.5, 18.2, 0], ["props/Barrel", -39.3, 18.9, 40], ["village/Prop_Crate", -13.8, 15.2, 25, 0.8],
		["props/Bench", -31, 29.5, 20], ["props/Table_Large", -40, 26, 10], ["props/Bench", -40, 27.1, 10], ["props/WeaponStand", -17.2, 28.2, 240], ["props/Dummy", -20.5, 33.5, 30], ["props/Dummy", -18.4, 34.6, 10],
		["props/Cauldron", -35.5, 33.5, 0], ["village/Prop_Wagon", -21.5, 6.5, 60], ["props/Barrel", -14.4, 28.8, 0], ["props/Anvil_Log", -37.2, 10.6, 0], ["props/Workbench", -36, 8, 130]])
	for b in [[-26, 17, 1.0], [-33, 15, 1.2], [-40, 26.5, 1.2], [-17.2, 28.2, 0.7], [-20.5, 33.5, 0.4], [-18.4, 34.6, 0.4], [-35.5, 33.5, 0.6], [-21.5, 6.5, 1.6], [-23.8, 17, 0.45], [-38.9, 18.5, 0.7], [-13.8, 15.2, 0.7], [-36.4, 9, 1.0]]: solid(b[0], b[1], b[2], 1.6)
	# огорожа городу
	var f := []
	for i in 6: f.append(["village/Prop_WoodenFence_Single", -56 + i * 2, 20, 0])
	for i in 5: f.append(["village/Prop_WoodenFence_Single", -57, 21 + i * 2, 90])
	for i in 6: f.append(["village/Prop_WoodenFence_Single", -56 + i * 2, 30, 0])
	for i in 24: f.append(["nature/Clover_1", -55.5 + (i % 6) * 1.8, 22 + (i / 6) * 2.0, i * 50, 0.55])
	props(f)
	fire(Vector3(-35.5, y(-35.5, 33.5) + 0.1, 33.5), 0.5, false)

func _bridge() -> void:
	# настил через річку: дошки по 2 м
	var parts := []
	var deck := 1.5
	for i in 12:
		var z := -31.5 + i * 2.0
		for x in [-1.0, 1.0]: parts.append(["village/Floor_WoodDark", Transform3D(Basis(), Vector3(18 + x, deck, z))])
		for s in [-2.0, 2.0]:
			parts.append(["village/Prop_WoodenFence_Single", Art.xf(18 + s, deck, z, 90)])
			if i % 2 == 0: parts.append(["village/Corner_Exterior_Wood", Transform3D(Basis().scaled(Vector3(2.2, 1.5, 2.2)), Vector3(18 + s * 0.9, deck - 4.5, z))])
			parts.append(["village/Corner_Exterior_Wood", Transform3D(Basis(Vector3.RIGHT, PI / 2).scaled(Vector3(1, 1, 1)), Vector3(18 + s, deck - 0.12, z - 1.0))])
	add_child(Art.merged(parts))
	box(Vector3(18, deck - 0.2, -20.5), Vector3(4.2, 0.4, 24.0), 0, false)
	for s in [-2.1, 2.1]: box(Vector3(18 + s, deck + 0.6, -20.5), Vector3(0.15, 1.4, 24.0), 0, false)

func ruin(x: float, z: float, ry: float, n: int, seed_i: int, tone: Color) -> void:
	var parts := []
	for i in n:
		var k := (i * 7 + seed_i) % 5
		var o := Art.xf(i * 2.0 - n + 1.0, 0, 0)
		if k == 3: continue
		parts.append([["village/Wall_UnevenBrick_Straight", "village/Wall_UnevenBrick_Window_Wide_Flat", "village/Wall_UnevenBrick_Straight", "", "village/Wall_UnevenBrick_Straight"][k], o])
		if k in [0, 4]: parts.append(["village/Wall_UnevenBrick_Straight", o * Transform3D(Basis(Vector3.BACK, 0.0), Vector3(0, 3, 0))])
		var c: Vector3 = Vector3(x, 0, z) + Basis(Vector3.UP, deg_to_rad(ry)) * o.origin
		box(Vector3(c.x, y(c.x, c.z) + 1.5, c.z), Vector3(2, 3, 0.5), ry)
	var m := Art.merged(parts, tone)
	m.position = Vector3(x, y(x, z) - 0.25, z); m.rotation_degrees.y = ry
	add_child(m)

func _fort() -> void:
	var tone := Color(0.42, 0.39, 0.4)
	# мури довкола двору, брама з півдня
	ruin(-41, -84, 90, 12, 0, tone); ruin(-3, -84, -90, 12, 1, tone); ruin(-22, -104, 0, 16, 2, tone)
	ruin(-34, -64.5, 180, 5, 4, tone); ruin(-9.5, -64.5, 180, 5, 0, tone)
	for c in [[-41, -104], [-3, -104], [-41, -65], [-3, -65]]:
		var parts := []
		for f in 3:
			for s in 4:
				for i in 2: parts.append(["village/Wall_UnevenBrick_Straight" if (i + s + f) % 3 else "village/Wall_UnevenBrick_Window_Thin_Round", Transform3D(Basis(Vector3.UP, s * PI / 2), Vector3.ZERO) * Art.xf(-1.0 + 2.0 * i, f * 3.0, 2.0)])
				parts.append(["village/Corner_Exterior_Brick", Transform3D(Basis(Vector3.UP, s * PI / 2), Vector3(0, f * 3.0, 0)) * Art.xf(2.0, 0, 2.0)])
		if c[1] < -90: parts.append(["village/Roof_Tower_RoundTiles", Art.xf(0, 9, 0)])
		var m := Art.merged(parts, tone)
		m.position = Vector3(c[0], y(c[0], c[1]) - 0.4, c[1]); add_child(m)
		box(m.position + Vector3(0, 4.5, 0), Vector3(4.6, 9, 4.6))
	props([["village/Prop_Wagon", -33, -97, 30], ["props/WeaponStand", -10, -98, 200], ["props/Barrel", -8.5, -95, 0], ["village/Prop_Crate", -36.5, -90, 15], ["village/Prop_Crate", -37, -88.4, 50, 0.8], ["props/Dummy", -7.5, -90, 270], ["village/Prop_Brick1", -12, -69, 0], ["village/Prop_Brick2", -31, -69, 40]], Color(0.4, 0.36, 0.36))
	for f in [[-36, -96, 1.6], [-8, -76, 1.3], [-31, -66.5, 1.0], [-13, -66.5, 1.0], [-29, -101, 1.6]]:
		fire(Vector3(f[0], y(f[0], f[1]), f[1]), f[2], true)

func _farm() -> void:
	var tone := Color(0.36, 0.33, 0.33)
	ruin(66, 32, 160, 4, 1, tone); ruin(70, 37, 250, 3, 0, tone)
	props([["village/Prop_Wagon", 45, 33.5, 70], ["props/Barrel", 63, 34.5, 0], ["props/Barrel", 62, 34, 0], ["village/Prop_Crate", 64.5, 35.5, 30]], tone)
	solid(45, 33.5, 1.6, 1.6); solid(62.7, 34.4, 0.9, 1.5)
	var f := []
	for i in 7: f.append(["village/Prop_WoodenFence_Single", 44 + i * 2, 63, 0])
	props(f, Color(0.7, 0.65, 0.6))
	fire(Vector3(67, y(67, 34.5), 34.5), 1.4, true)

func _start() -> void:
	props([["village/Prop_Wagon", 6, 79.5, 120], ["props/Barrel", 3.6, 78.2, 0], ["props/Bag", 4.0, 80.4, 40], ["village/Prop_Crate", 7.6, 82.4, 15, 0.8]])
	solid(6, 79.5, 1.5, 1.6); solid(3.6, 78.2, 0.45, 1.2)
	fire(Vector3(-2.6, y(-2.6, 81.5), 81.5), 0.7, false)

func fire(p: Vector3, s: float, smoke: bool) -> void:
	var mk := func(col: Array, life: float, vel: float, size: float, n: int, add: bool) -> GPUParticles3D:
		var g := GPUParticles3D.new(); g.amount = n; g.lifetime = life; g.preprocess = life; g.fixed_fps = 24
		var pm := ParticleProcessMaterial.new(); pm.direction = Vector3.UP; pm.spread = 14.0
		pm.initial_velocity_min = vel * 0.6; pm.initial_velocity_max = vel; pm.gravity = Vector3(0.25, 0.4, 0)
		pm.emission_shape = ParticleProcessMaterial.EMISSION_SHAPE_SPHERE; pm.emission_sphere_radius = 0.28 * s
		pm.angle_min = 0; pm.angle_max = 360
		var cr := CurveTexture.new(); var cu := Curve.new()
		for q in ([[0, 0.5], [0.25, 1], [1, 0.1]] if add else [[0, 0.3], [1, 1]]): cu.add_point(Vector2(q[0], q[1]))
		cr.curve = cu; pm.scale_curve = cr
		var gt := GradientTexture1D.new(); var gr := Gradient.new(); gr.offsets = PackedFloat32Array([0.0, 0.3, 1.0]); gr.colors = PackedColorArray(col); gt.gradient = gr; pm.color_ramp = gt
		g.process_material = pm
		var qm := QuadMesh.new(); qm.size = Vector2.ONE * size; var m := StandardMaterial3D.new()
		m.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED; m.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA; m.billboard_mode = BaseMaterial3D.BILLBOARD_PARTICLES
		m.vertex_color_use_as_albedo = true; m.albedo_texture = blob()
		if add: m.blend_mode = BaseMaterial3D.BLEND_MODE_ADD
		qm.material = m; g.draw_pass_1 = qm; g.position = p
		g.visibility_aabb = AABB(Vector3(-6, -1, -6), Vector3(12, 26, 12))
		g.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		return g
	var a: GPUParticles3D = mk.call([Color(1, 0.75, 0.3, 0.0), Color(1, 0.45, 0.1, 0.75), Color(0.8, 0.1, 0.0, 0.0)], 0.9, 1.7 * s, 0.75 * s, 22, true)
	a.visibility_range_end = 90.0; add_child(a)
	if smoke: add_child(mk.call([Color(0.12, 0.11, 0.12, 0.0), Color(0.16, 0.15, 0.16, 0.36), Color(0.35, 0.32, 0.32, 0.0)], 7.0, 2.2, 3.6 * s, 16, false))
	var l := OmniLight3D.new(); l.light_color = Color(1, 0.5, 0.18); l.light_energy = 1.6 * s; l.omni_range = 6.0 * s + 2.0; l.position = p + Vector3(0, 0.9, 0)
	l.distance_fade_enabled = true; l.distance_fade_begin = 45.0; add_child(l)
	if not smoke:
		var log1 := CylinderMesh.new(); log1.top_radius = 0.07; log1.bottom_radius = 0.08; log1.height = 0.8; log1.material = Art.mat(Color(0.1, 0.07, 0.05))
		for i in 3:
			var mi := MeshInstance3D.new(); mi.mesh = log1; mi.position = p + Vector3(0, 0.07, 0); mi.rotation_degrees = Vector3(82, i * 60, 0); add_child(mi)

static var _blob: Texture2D
static func blob() -> Texture2D:
	if _blob == null:
		var g := GradientTexture2D.new(); g.width = 64; g.height = 64; g.fill = GradientTexture2D.FILL_RADIAL; g.fill_from = Vector2(0.5, 0.5); g.fill_to = Vector2(0.5, 0.02)
		var gr := Gradient.new(); gr.offsets = PackedFloat32Array([0.0, 0.5, 1.0]); gr.colors = PackedColorArray([Color.WHITE, Color(1, 1, 1, 0.45), Color(1, 1, 1, 0)])
		g.gradient = gr; _blob = g
	return _blob

func npc(d: Dictionary, x: float, z: float, ry: float, anim: String) -> Node3D:
	var n := Art.human(d); n.position = Vector3(x, y(x, z), z); n.rotation_degrees.y = ry
	add_child(n); Art.play(n, anim, 0.0)
	Art.player_of(n).seek(rng.randf() * 2.0)
	solid(x, z, 0.4, 2.0)
	return n

func _people() -> void:
	npc({body = "Male_Noble", parts = ["Male_Noble_Body", "Male_Noble_Arms", "Male_Noble_Legs", "Male_Noble_Feet"], hide = ["Guards"], hair = ["Hair_Beard", "Hair_SlickBack"], hair_col = Color(0.8, 0.79, 0.76)}, -29, 26, 160, "Idle_Talking")
	npc({body = "Male_Knight_Cloth", hide = ["Horns"], hair = ["Hair_Buzzed", "Hair_Moustache"], hair_col = Color(0.2, 0.13, 0.08), right = Db.SWORD}, -18.6, 26, 230, "Idle_FoldArms")
	npc({body = "Female_Peasant", hair = ["Hair_Long"], hair_col = Color(0.6, 0.38, 0.18)}, -26.3, 15.6, 30, "Idle")
	npc({body = "Male_Peasant", hair = ["Hair_SlickBack", "Hair_Beard"], hair_col = Color(0.3, 0.2, 0.12)}, -52, 25, 90, "Farm_Harvest")
	npc({body = "Female_Peasant", hair = ["Hair_Bob"], hair_col = Color(0.2, 0.13, 0.1)}, -36.5, 32.2, 40, "Fixing_Kneeling")
	npc({body = "Male_Peasant", hair = ["Hair_Buzzed"], hair_col = Color(0.4, 0.26, 0.14)}, -31.6, 18.4, 200, "Idle_Talking")
	npc({body = "Female_Ranger", left = Db.BOW}, -11, 9, 170, "Idle_FoldArms")
	uses.append({id = "elder", pos = Vector3(-29, y(-29, 26), 26), r = 3.2, label = "Поговорити: староста Маркіян"})
	uses.append({id = "recruiter", pos = Vector3(-18.6, y(-18.6, 26), 26), r = 3.2, label = "Найняти військо: Богдан Кремінь"})
	uses.append({id = "drill", pos = Vector3(-11, y(-11, 9), 9), r = 3.0, label = "Навчальний двір: Зоряна"})
	uses.append({id = "seller", pos = Vector3(-26.3, y(-26.3, 15.6), 15.6), r = 2.8, label = "Крамниця: Оляна"})

func _chest() -> void:
	chest = Art.inst("res://assets/props/Chest_Wood.gltf")
	chest.position = Vector3(-84.5, y(-84.5, -5), -5); chest.rotation_degrees.y = 60; add_child(chest)
	solid(-84.5, -5, 0.7, 1.2)
	uses.append({id = "chest", pos = chest.position, r = 2.8, label = "Відкрити скриню"})
	if G.s.chest: open_chest(true)

## Портал до Сутіні: відкривається, коли заставу звільнено й присягу вирішено.
func _gate() -> void:
	var p := Vector3(-22, y(-22, -97), -97)
	var g := Art.portal(Color(0.3, 0.75, 1.0), 1.25); g.position = p; add_child(g)
	g.get_node("Swirl").visible = G.s.stage >= 4
	uses.append({id = "gate", to = "city", pos = p, r = 3.0, label = "Увійти в портал: місто Сутінь"})

## Камені мандрів.
func _stones() -> void:
	for k in stones_def.size():
		var x: float = stones_def[k][0]; var z: float = stones_def[k][1]; var p := Vector3(x, y(x, z), z)
		var o := Art.monolith()
		o.position = p; o.rotation.y = k * 1.7; add_child(o); solid(x, z, 0.8, 3.0)
		var g := _glow(p + Vector3(0, 1.5, 0), Color(0.35, 0.8, 1.0), 1.5); g.name = "stone%d" % k; g.visible = (k + stone_base) in G.s.stones
		uses.append({id = "stone", k = k, pos = p, r = 2.8, label = stones_def[k][2] + ": камінь мандрів"})

func light_stone(k: int) -> void:
	get_node("stone%d" % k).visible = true

func _glow(p: Vector3, c: Color, s: float) -> MeshInstance3D:
	var q := QuadMesh.new(); q.size = Vector2.ONE * s; var m := StandardMaterial3D.new(); m.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED; m.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
	m.blend_mode = BaseMaterial3D.BLEND_MODE_ADD; m.billboard_mode = BaseMaterial3D.BILLBOARD_ENABLED; m.albedo_texture = blob(); m.albedo_color = Color(c, 0.55); m.disable_fog = true; q.material = m
	var mi := MeshInstance3D.new(); mi.mesh = q; mi.position = p; mi.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF; mi.visibility_range_end = 40.0; add_child(mi)
	return mi

# Знахідки: [вид, x, z]. Записки й сторінки стоять у вибраних місцях, решта — уздовж доріг.
const FINDS := [["note", 9.0, 82.5], ["note", -44.0, 21.5], ["note", 63.0, 38.5], ["note", 27.0, -30.0], ["note", -30.0, -70.0], ["note", -28.0, 13.5],
	["page", 14.5, 57.5], ["page", -82.0, 1.0], ["page", 21.5, -4.0], ["page", -12.0, -58.0], ["page", 70.0, 52.0], ["page", -52.0, 46.0],
	["sack", -40.5, 28.0], ["sack", -9.0, 27.5], ["sack", 48.0, 35.5], ["sack", 11.0, -10.0], ["sack", -36.0, -92.0], ["sack", 30.0, 51.5], ["sack", -22.0, 47.0], ["sack", -66.0, 12.0], ["sack", 5.0, -47.0], ["sack", -70.0, 47.0],
	["herb", -14.0, 60.0], ["herb", 5.0, 62.0], ["herb", 24.0, 46.0], ["herb", -60.0, 14.0], ["herb", -71.0, -6.0], ["herb", 33.0, 40.0], ["herb", -25.0, 52.0], ["herb", 2.0, 12.0], ["herb", 30.0, -8.0], ["herb", -48.0, 0.0], ["herb", 12.0, 30.0], ["herb", -80.0, 22.0]]
const FIND_NAMES := {note = "Прочитати записку", page = "Узяти сторінку закляття", sack = "Обшукати торбу", herb = "Зірвати трави"}

func _finds() -> void:
	finds_total = finds_def.size()
	var got: Array = G.s.found.map(func(v): return str(v))
	for i in finds_def.size():
		if pref + str(i) in got: continue
		var f: Array = finds_def[i]; var x: float = f[1]; var z: float = f[2]; var p := Vector3(x, y(x, z), z)
		var n: Node3D
		match f[0]:
			"note", "page": n = Art.merged([["props/Stool", Art.xf(0, 0, 0, i * 40)], ["props/Scroll_1", Art.xf(0, 0.5, 0, i * 70, 1.3)]])
			"sack": n = Art.merged([["props/Pouch_Large", Art.xf(0, 0, 0, i * 50, 1.7)], ["props/Coin_Pile", Art.xf(0.35, 0, 0.2, 0, 1.6)]])
			"herb": n = Art.merged([["nature/Flower_3_Group", Art.xf(0, 0, 0, i * 60, 0.45)], ["nature/Flower_4_Group", Art.xf(0.3, 0, 0.2, i * 90, 0.3)]])
		n.position = p; add_child(n)
		var g := _glow(p + Vector3(0, 0.6, 0), {note = Color(1, 0.9, 0.6), page = Color(0.45, 0.7, 1), sack = Color(1, 0.75, 0.3), herb = Color(0.6, 1, 0.5)}[f[0]], 1.1)
		find_nodes[i] = [n, g]
		uses.append({id = "find", k = i, kind = f[0], pos = p, r = 2.3, label = FIND_NAMES[f[0]]})

func take_find(i: int) -> void:
	for n in find_nodes[i]: n.queue_free()
	find_nodes.erase(i)
	uses = uses.filter(func(u): return not (u.id == "find" and u.k == i))

## Карта землі, намальована з рельєфу.
func map_texture() -> Texture2D:
	if _map: return _map
	var im := Image.create(236, 236, false, Image.FORMAT_RGB8)
	for j in 236:
		for i in 236:
			var x := i - 118.0; var z := j - 118.0; var h := y(x, z)
			var c := Color(0.56, 0.53, 0.34).lerp(Color(0.42, 0.43, 0.27), clampf(h / 10.0, 0, 1)).lerp(Color(0.62, 0.57, 0.48), smoothstep(12.0, 22.0, h))
			if land == "snow": c = Color(0.8, 0.84, 0.88).lerp(Color(0.52, 0.58, 0.68), smoothstep(12.0, 26.0, h))
			elif land != "home": c = Color(0.36, 0.4, 0.45).lerp(Color(0.24, 0.27, 0.33), smoothstep(12.0, 24.0, h))
			c = c.lerp(Color(0.32, 0.29, 0.27), t.ash(x, z) * 0.75)
			var s := clampf(1.0 + (y(x - 1.5, z - 1.5) - y(x + 1.5, z + 1.5)) * -0.13, 0.62, 1.35)
			c = Color(c.r * s, c.g * s, c.b * s)
			if t.at(t.road, x, z) < 1.7: c = Color(0.83, 0.72, 0.5)
			if h < Terrain.WATER: c = Color(0.23, 0.42, 0.47)
			elif h < Terrain.WATER + 0.35: c = Color(0.16, 0.26, 0.28)
			im.set_pixel(i, j, c)
	for b in blockers:
		if b[2] == 0.7:
			for k in 9: var px := int(b[0] + 118) + k % 3 - 1; var pz := int(b[1] + 118) + k / 3 - 1; if px > 0 and pz > 0 and px < 235 and pz < 235: im.set_pixel(px, pz, Color(0.55, 0.24, 0.16))
		elif b[2] == 0.38 and int(b[0] * 7) % 2 == 0:
			var px := int(b[0] + 118); var pz := int(b[1] + 118)
			if px > 1 and pz > 1 and px < 234 and pz < 234: im.set_pixel(px, pz, Color(0.22, 0.29, 0.16)); im.set_pixel(px, pz - 1, Color(0.27, 0.35, 0.2))
	im.resize(944, 944, Image.INTERPOLATE_CUBIC)
	_map = ImageTexture.create_from_image(im)
	return _map

func open_chest(instant := false, box: Node3D = null) -> void:
	if box == null: box = chest
	var lid: Node3D = null
	for m in Art.meshes(box):
		if "Lid" in m.name or "Top" in m.name: lid = m
	if lid:
		if instant: lid.rotation.x = -1.7
		else: create_tween().set_trans(Tween.TRANS_BACK).tween_property(lid, "rotation:x", -1.7, 0.8)
	if not instant:
		var l := OmniLight3D.new(); l.light_color = Color(1, 0.8, 0.4); l.light_energy = 3.0; l.position = box.position + Vector3(0, 0.9, 0); add_child(l)
		create_tween().tween_property(l, "light_energy", 0.0, 2.5)

func _site(id: String) -> void:
	var c: Array = sites_def[id]
	var root := Node3D.new(); add_child(root)
	var st := {id = id, pos = Vector3(c[0], y(c[0], c[1]), c[1]), yaw = deg_to_rad(c[2]), r = 15.0 if id != "bridge" else 12.0, node = root, live = true}
	sites[id] = st
	if id in G.s.won or id == "drill":
		st.live = false; return
	if Db.battles[id].get("night", false): st.live = false; root.visible = false; st.r = 13.0
	if id in ["s_yard", "s_throne"]: st.live = false
	root.add_child(ring(st.pos, st.r))
	# вороги чекають усередині межі
	var en: Array = Db.battles[id].enemies
	var fw := Vector3(0, 0, -1).rotated(Vector3.UP, st.yaw); var sd := Vector3(1, 0, 0).rotated(Vector3.UP, st.yaw)
	for i in en.size():
		var u: Dictionary = Db.units[en[i][0]]
		var n := 1 if u.get("boss", false) or en.size() > 5 and i % 2 else mini(4, ceili(en[i][1] / 2.0))
		for k in n:
			var o := sd * ((i - (en.size() - 1) * 0.5) * minf(3.6, 17.0 / en.size()) + rng.randf_range(-0.6, 0.6)) + fw * (4.0 + (k % 2) * 1.3 + rng.randf_range(-0.4, 0.4)) + sd * (k - 1) * 0.9
			var f := figure(en[i][0], k)
			var p: Vector3 = st.pos + o; p.y = y(p.x, p.z)
			f.position = p; f.rotation.y = st.yaw + rng.randf_range(-0.6, 0.6)
			root.add_child(f); Art.play(f, u.idle, 0.0); Art.player_of(f).seek(rng.randf() * 2.0)

func figure(id: String, k: int) -> Node3D:
	if id == "hero": return Player.battle_hero()
	var u: Dictionary = Db.units[id]
	var d: Dictionary = u.looks[k % u.looks.size()]
	return Art.animal(d) if d.has("file") else Art.human(d)

func ring(c: Vector3, r: float) -> MeshInstance3D:
	var st := SurfaceTool.new(); st.begin(Mesh.PRIMITIVE_TRIANGLE_STRIP)
	for i in 129:
		var a := TAU * i / 128.0
		for q in [0.0, 1.0]:
			var x: float = c.x + cos(a) * (r + q * 0.35); var z: float = c.z + sin(a) * (r + q * 0.35)
			st.set_uv(Vector2(i / 4.0, q)); st.add_vertex(Vector3(x, maxf(y(x, z), Terrain.WATER) + 0.07 + q * 0.02, z))
	var m := ShaderMaterial.new(); m.shader = preload("res://shaders/ring.gdshader")
	st.set_material(m)
	var mi := MeshInstance3D.new(); mi.mesh = st.commit(); mi.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	return mi

## Табір у полі: намети, вогнище, маркітант.
func camp(x: float, z: float, ry: float, c1: Color, c2: Color) -> void:
	var b := Basis(Vector3.UP, deg_to_rad(ry))
	for q in [[-3.6, -2.4, 1.0, c1, c2], [3.4, -2.8, 0.9, c2, c1], [0.2, -5.0, 1.15, c1, c2]]:
		var p: Vector3 = Vector3(x, 0, z) + b * Vector3(q[0], 0, q[1]); p.y = y(p.x, p.z) - 0.05
		var n := Art.tent(q[3], q[4], q[2]); n.position = p; n.rotation_degrees.y = ry + q[0] * 12.0; add_child(n); solid(p.x, p.z, 1.5 * q[2], 3.0)
	fire(Vector3(x, y(x, z), z), 0.8, false); solid(x, z, 0.5, 0.8)
	var m: Vector3 = Vector3(x, 0, z) + b * Vector3(1.9, 0, 0.6)
	npc({body = "Male_Ranger" if ResourceLoader.exists("res://assets/chars/Male_Ranger.gltf") else "Female_Ranger", hair = [], tint = Color(0.9, 0.75, 0.55)}, m.x, m.z, ry + 200, "Idle_FoldArms")
	var cp: Vector3 = Vector3(x, 0, z) + b * Vector3(-2.2, 0, 1.4)
	props([["village/Prop_Crate", cp.x, cp.z, 20, 0.8], ["props/Barrel", cp.x - 0.9, cp.z + 0.5, 0], ["props/Bag", cp.x + 0.8, cp.z + 0.3, 40]]); solid(cp.x, cp.z, 0.8, 1.2)
	uses.append({id = "camp", pos = Vector3(m.x, y(m.x, m.z), m.z), r = 3.2, label = "Табір: найм, крам, лікування, відпочинок"})

## Мур між двома точками, з обох боків.
func wall_line(a: Vector3, b: Vector3, floors: int, tone: Color) -> MeshInstance3D:
	var n := maxi(1, roundi(a.distance_to(b) / 2.0)); var d := (b - a).normalized(); var ry := rad_to_deg(atan2(-d.z, d.x)); var parts := []; var gy := minf(y(a.x, a.z), y(b.x, b.z)) - 0.4
	for i in n:
		var c := a + d * (i * 2.0 + 1.0)
		for f in floors:
			for s in [0.0, 180.0]: parts.append(["village/Wall_UnevenBrick_Straight", Transform3D(Basis(Vector3.UP, deg_to_rad(ry + s)), Vector3(c.x, gy + f * 3.0, c.z))])
		if i % 2 == 0: parts.append(["village/Corner_ExteriorWide_Brick", Transform3D(Basis().scaled(Vector3(1.4, 0.35, 1.4)), Vector3(c.x, gy + floors * 3.0, c.z))])
	var m := Art.merged(parts, tone); add_child(m)
	var o := (a + b) * 0.5; box(Vector3(o.x, gy + floors * 1.5, o.z), Vector3(a.distance_to(b), floors * 3.0, 0.7), ry)
	return m

func tower(x: float, z: float, floors: int, tone: Color) -> MeshInstance3D:
	var parts := []
	for f in floors:
		for s in 4:
			for i in 2: parts.append(["village/Wall_UnevenBrick_Straight" if (i + s + f) % 3 else "village/Wall_UnevenBrick_Window_Thin_Round", Transform3D(Basis(Vector3.UP, s * PI / 2), Vector3.ZERO) * Art.xf(-1.0 + 2.0 * i, f * 3.0, 2.0)])
			parts.append(["village/Corner_Exterior_Brick", Transform3D(Basis(Vector3.UP, s * PI / 2), Vector3(0, f * 3.0, 0)) * Art.xf(2.0, 0, 2.0)])
	parts.append(["village/Roof_Tower_RoundTiles", Art.xf(0, floors * 3.0, 0)])
	var m := Art.merged(parts, tone); m.position = Vector3(x, y(x, z) - 0.4, z); add_child(m); box(m.position + Vector3(0, floors * 1.5, 0), Vector3(4.6, floors * 3.0, 4.6))
	return m

func clear_site(id: String) -> void:
	sites[id].live = false
	if Db.battles[id].get("night", false):
		G.s.nights[id] = _night_no(); sites[id].node.visible = false; return
	for c in sites[id].node.get_children(): c.queue_free()
