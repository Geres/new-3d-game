class_name City extends World
## Сутінь: зруйноване місто в нічному тумані, на трьох терасах.
const TONE := Color(0.5, 0.55, 0.68)

func _init() -> void:
	land = "city"; title = "Місто Сутінь"; town = ["Нижнє місто", 0.0, 30.0]; music = "dark"; cycle = false; stone_base = 100; pref = "c"
	sites_def = {"c_gate": [0.0, 45.0, 0.0], "c_stairs": [0.0, -14.0, 0.0], "c_lady": [0.0, -59.0, 0.0]}
	stones_def = [[-7.0, 68.0, "Табір ліхтарника"], [9.0, 27.0, "Перехрестя"], [-8.5, -26.0, "Середня тераса"]]
	finds_def = [["note", -7.0, 60.5], ["note", 25.0, 28.5], ["note", -30.0, -24.0], ["note", 11.0, -47.0], ["page", -34.0, 29.0], ["page", 33.0, -22.0], ["page", -13.0, -72.0],
		["sack", 12.0, 63.0], ["sack", -10.0, 26.0], ["sack", 38.0, 27.0], ["sack", 10.5, 6.0], ["sack", -9.5, 1.0], ["sack", 17.0, -33.0], ["sack", -38.0, -25.0], ["sack", 16.0, -70.0],
		["herb", -12.0, 72.0], ["herb", -40.0, 26.0], ["herb", 8.0, 14.0], ["herb", 40.0, -26.0], ["herb", -25.0, -34.0], ["herb", -18.0, -48.0], ["herb", 20.0, -62.0]]

func build(step: Callable) -> void:
	rng.seed = 31
	t = Terrain.new(); t.kind = "city"; add_child(t); t.build()
	body = StaticBody3D.new(); add_child(body)
	await step.call(0.35, "Запалюю ліхтарі")
	_light(); _buildings()
	await step.call(0.6, "Напускаю туману")
	_trees(); _dress()
	await step.call(0.8, "Буджу тіні")
	_people(); _stones(); _finds()
	_boxes()
	for id in sites_def: _site(id)
	await step.call(0.95, "Сідлаю коня")

func blocked(_a: Vector3, _b: Vector3) -> bool: return false

func dawn() -> bool: return "c_lady" in G.s.won

func marks() -> Array:
	match int(G.s.city):
		0, 1, 5: return [Vector3(-3.5, 0, 71)]
		3: return [Vector3(31, 0, -32)]
		6: return [Vector3(10, 0, -74)]
	return []

func _light() -> void:
	super()
	var d := dawn(); var sm: ProceduralSkyMaterial = env.sky.sky_material
	if d:
		sm.sky_top_color = Color(0.25, 0.32, 0.5); sm.sky_horizon_color = Color(1.0, 0.68, 0.5); sm.ground_horizon_color = Color(0.7, 0.5, 0.45)
		env.fog_density = 0.007; env.fog_light_color = Color(0.85, 0.62, 0.5); sun.rotation_degrees = Vector3(-14, 60, 0)
	else:
		sm.sky_top_color = Color(0.012, 0.025, 0.065); sm.sky_horizon_color = Color(0.09, 0.16, 0.24); sm.ground_horizon_color = Color(0.06, 0.1, 0.15); sm.ground_bottom_color = Color(0.02, 0.03, 0.05)
		sm.sun_angle_max = 4.0; sm.sky_energy_multiplier = 1.4
		env.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR; env.ambient_light_color = Color(0.32, 0.45, 0.65); env.ambient_light_energy = 0.62
		env.fog_density = 0.017; env.fog_light_color = Color(0.12, 0.2, 0.28); env.fog_sky_affect = 0.55; env.fog_sun_scatter = 0.0; env.fog_aerial_perspective = 0.0
		env.fog_height = 5.5; env.fog_height_density = 0.09
		env.adjustment_saturation = 1.0; env.glow_intensity = 0.8
		sun.light_color = Color(0.55, 0.72, 1.0); sun.light_energy = 0.75; sun.rotation_degrees = Vector3(-38, 40, 0)

func _buildings() -> void:
	for h in [[-19, 66, 90, 6, 8, 2, 0], [20, 64, 270, 6, 8, 2, 1], [-23, 46, 90, 6, 10, 2, 1], [23, 43, 270, 6, 10, 2, 0], [-15, 15, 90, 6, 8, 2, 0], [16, 14, 270, 6, 6, 1, 1], [-31, 38, 180, 6, 6, 1, 1], [33, 38, 180, 6, 8, 2, 0], [-30, 15, 0, 8, 8, 2, 0], [32, 14, 0, 6, 6, 2, 1],
			[-23, -20, 90, 6, 8, 2, 0], [24, -19, 270, 6, 6, 2, 1], [-36, -33, 0, 6, 6, 1, 1], [40, -32, 0, 6, 6, 2, 0],
			[-25, -50, 90, 6, 8, 2, 1], [26, -57, 270, 6, 8, 2, 0], [-27, -68, 90, 6, 6, 2, 0], [-13, -86, 0, 8, 8, 2, 0], [15, -86, 0, 6, 8, 2, 1]]:
		house(h[0], h[1], h[2], h[3], h[4], h[5], true, TONE, h[6] == 1)
	# міська брама
	for x in [-9.0, 9.0]:
		var parts := []
		for f in 3:
			for s in 4:
				for i in 2: parts.append(["village/Wall_UnevenBrick_Straight" if (i + s + f) % 3 else "village/Wall_UnevenBrick_Window_Thin_Round", Transform3D(Basis(Vector3.UP, s * PI / 2), Vector3.ZERO) * Art.xf(-1.0 + 2.0 * i, f * 3.0, 2.0)])
				parts.append(["village/Corner_Exterior_Brick", Transform3D(Basis(Vector3.UP, s * PI / 2), Vector3(0, f * 3.0, 0)) * Art.xf(2.0, 0, 2.0)])
		parts.append(["village/Roof_Tower_RoundTiles", Art.xf(0, 9, 0)])
		var m := Art.merged(parts, TONE); m.position = Vector3(x, y(x, 57) - 0.1, 57); add_child(m); box(m.position + Vector3(0, 4.5, 0), Vector3(4.6, 9, 4.6))
	for s in [-1, 1]: _wall(Vector3(s * 11.5, 0, 57), Vector3(s * 45.0, 0, 57), 2)
	# вежа на верхній площі
	var tp := []
	for f in 5:
		for s in 4:
			for i in 3: tp.append(["village/Wall_UnevenBrick_Straight" if (i + s + f) % 4 else "village/Wall_UnevenBrick_Window_Thin_Round", Transform3D(Basis(Vector3.UP, s * PI / 2), Vector3.ZERO) * Art.xf(-2.0 + 2.0 * i, f * 3.0, 3.0)])
			tp.append(["village/Corner_Exterior_Brick", Transform3D(Basis(Vector3.UP, s * PI / 2), Vector3(0, f * 3.0, 0)) * Art.xf(3.0, 0, 3.0)])
	tp.append(["village/Roof_Tower_RoundTiles", Art.xf(0, 15, 0, 0, 1.5)])
	var tw := Art.merged(tp, TONE); tw.position = Vector3(0, y(0, -84) - 0.1, -84); add_child(tw); box(tw.position + Vector3(0, 7.5, 0), Vector3(6.6, 15, 6.6))
	_terraces()

## Стіна вздовж відрізка, у два боки.
func _wall(a: Vector3, b: Vector3, floors := 1, gap := false) -> void:
	var n := int(a.distance_to(b) / 2.0); var d := (b - a).normalized(); var ry := rad_to_deg(atan2(-d.z, d.x)); var parts := []
	for i in n:
		var c := a + d * (i * 2.0 + 1.0)
		for f in floors:
			if gap and f == floors - 1 and (i * 7) % 3 == 0: continue
			parts.append(["village/Wall_UnevenBrick_Straight", Transform3D(Basis(Vector3.UP, deg_to_rad(ry)), Vector3(c.x, y(c.x, c.z) + f * 3.0 - 0.1, c.z))])
			parts.append(["village/Wall_UnevenBrick_Straight", Transform3D(Basis(Vector3.UP, deg_to_rad(ry + 180)), Vector3(c.x, y(c.x, c.z) + f * 3.0 - 0.1, c.z))])
	add_child(Art.merged(parts, TONE))
	var m := (a + b) * 0.5
	box(Vector3(m.x, y(m.x, m.z) + floors * 1.5, m.z), Vector3(a.distance_to(b), floors * 3.0, 0.6), ry)

## Підпірні мури терас і сходинки.
func _terraces() -> void:
	var stone := Art.mat(Color(0.62, 0.62, 0.62), 0.95); var cap := Art.mat(Color(0.5, 0.48, 0.45), 0.9)
	stone.albedo_texture = load("res://assets/village/T_UnevenBrick_BaseColor.png"); stone.uv1_triplanar = true; stone.uv1_world_triplanar = true; stone.uv1_scale = Vector3.ONE * 0.4
	var nt := NoiseTexture2D.new(); nt.seamless = true; nt.width = 256; nt.height = 256; var fn := FastNoiseLite.new(); fn.frequency = 0.03; fn.fractal_octaves = 5; nt.noise = fn
	var gr := Gradient.new(); gr.colors = PackedColorArray([Color(0.45, 0.45, 0.47), Color(1, 1, 0.98)]); nt.color_ramp = gr
	cap.albedo_texture = nt; cap.uv1_triplanar = true; cap.uv1_world_triplanar = true; cap.uv1_scale = Vector3.ONE * 0.5
	for s in Terrain.CITY_STEPS:
		var z: float = s[0]; var low := y(60, z + 6); var x := -60.0
		while x < 60.0:
			var on := false
			for c in s[2]:
				if absf(x + 1.0 - c[0]) < c[1] + 0.6: on = true
			if not on:
				var b := BoxMesh.new(); b.size = Vector3(2.02, s[1] + 0.55, 0.9); b.material = stone
				var mi := MeshInstance3D.new(); mi.mesh = b; mi.position = Vector3(x + 1.0, y(x + 1.0, z + 5.0) + s[1] * 0.5 + 0.1, z + 0.1); add_child(mi)
				var t2 := BoxMesh.new(); t2.size = Vector3(2.02, 0.18, 1.15); t2.material = cap
				var m2 := MeshInstance3D.new(); m2.mesh = t2; m2.position = mi.position + Vector3(0, s[1] * 0.5 + 0.35, 0); add_child(m2)
				var cs := CollisionShape3D.new(); var sh := BoxShape3D.new(); sh.size = Vector3(2.0, s[1] + 0.9, 0.9); cs.shape = sh; cs.position = mi.position + Vector3(0, 0.2, 0); body.add_child(cs)
			x += 2.0
		for c in s[2]:
			var n := 12; var wd: float = c[1] * 2.0 - 0.3
			for i in n:
				var zz := z + 3.8 - (i + 0.5) * 7.6 / n
				var b := BoxMesh.new(); b.size = Vector3(wd, 0.34, 7.6 / n + 0.16); b.material = cap
				var mi := MeshInstance3D.new(); mi.mesh = b; mi.position = Vector3(c[0], y(c[0], zz) - 0.09, zz); add_child(mi)
			for sd in [-1, 1]:
				var b := BoxMesh.new(); b.size = Vector3(0.5, 0.5, 8.2); b.material = cap
				var mi := MeshInstance3D.new(); mi.mesh = b; mi.position = Vector3(c[0] + sd * (c[1] + 0.05), y(c[0], z) + 0.45, z); mi.rotation.x = atan2(s[1], 7.6); add_child(mi)

func _trees() -> void:
	var k := {}
	for i in 420:
		var x := rng.randf_range(-92, 92); var z := rng.randf_range(-108, 92)
		if absf(x) < 48 and z > -92 and z < 80 and rng.randf() < 0.93: continue
		if absf(x) < 10 or t.at(t.road, x, z) < 4.0 or t.normal(x, z).y < 0.75: continue
		var bad := false
		for b in blockers:
			if Vector2(b[0] - x, b[1] - z).length() < b[2] + 2.2: bad = true; break
		if bad: continue
		var nm: String = ["DeadTree_1", "DeadTree_3", "DeadTree_2", "Pine_2"][rng.randi() % 4]
		if not k.has(nm): k[nm] = []
		k[nm].append(_xf(x, z, rng.randf_range(0.55, 0.95), 0.1, 0.1)); solid(x, z, 0.4)
	for nm in k: _scatter(_mesh_of(nm, 7.0, 0.05, Color(0.5, 0.62, 0.72), 0.3), k[nm], 64.0, 0.0, true, self)
	grass_root = Node3D.new(); add_child(grass_root); var g := []
	for i in 9000:
		var x := rng.randf_range(-70, 70); var z := rng.randf_range(-90, 86)
		if t.at(t.road, x, z) < 3.2 or t.normal(x, z).y < 0.9: continue
		g.append(_xf(x, z, rng.randf_range(0.25, 0.5)))
	_scatter(_mesh_of("Grass_Wispy_Short", 1.4, 0.1, Color(0.55, 0.7, 0.75), 1.0), g, 16.0, 40.0, false, grass_root)
	quality()

func lantern(x: float, z: float, lit := true) -> void:
	var n := Node3D.new(); n.position = Vector3(x, y(x, z), z); add_child(n); var iron := Art.mat(Color(0.12, 0.13, 0.15), 0.6, 0.6)
	Art._cyl(n, 0.09, 0.05, 3.1, 1.55, iron); Art._cyl(n, 0.2, 0.14, 0.25, 0.12, iron); Art._cyl(n, 0.05, 0.26, 0.2, 3.55, iron)
	var s := SphereMesh.new(); s.radius = 0.17; s.height = 0.34; s.material = Art.mat(Color(1.0, 0.72, 0.35), 0.4, 0.0, 3.2) if lit else Art.mat(Color(0.2, 0.25, 0.3)); var m := MeshInstance3D.new(); m.mesh = s; m.position.y = 3.3; n.add_child(m)
	if lit:
		var l := OmniLight3D.new(); l.light_color = Color(1.0, 0.68, 0.36); l.light_energy = 2.4; l.omni_range = 11.0; l.position.y = 3.2; l.distance_fade_enabled = true; l.distance_fade_begin = 48.0; n.add_child(l); _glow(n.position + Vector3(0, 3.3, 0), Color(1, 0.6, 0.25), 2.4)
	solid(x, z, 0.2, 3.0)

func _dress() -> void:
	for q in [[-6.2, 73], [6.2, 64], [-6.4, 31], [6.4, 22], [-6.2, 8], [6.2, -4], [-7.2, -19], [7.2, -30], [-7.0, -43], [18, -49], [-18, -66], [14, -74], [-29, 28.5], [31, 27.5], [-33, -20], [34, -26]]: lantern(q[0], q[1], int(q[0] * 3 + q[1]) % 4 != 0)
	props([["village/Prop_Wagon", 5.5, 32, 70], ["props/Stall_Empty", -8.5, 23, 100], ["props/Stall_Cart_Empty", 9, 19, 260], ["props/Barrel", 6.8, 68, 0], ["props/Barrel", 7.4, 67.2, 0], ["village/Prop_Crate", 11, 10, 30], ["props/Bench", -7.5, 12, 90], ["props/Barrel", -11, -30, 0], ["village/Prop_Crate", 12, -30, 20], ["village/Prop_Crate", 12.6, -31.4, 60, 0.8], ["props/Bench", 9, -46, 0], ["village/Prop_Brick2", 6, 38, 40], ["village/Prop_Brick1", -9, 4, 10]], TONE)
	for b in [[5.5, 32, 1.6], [-8.5, 23, 1.0], [9, 19, 1.2], [7, 67.6, 0.7], [11, 10, 0.8], [12.2, -30.6, 1.0]]: solid(b[0], b[1], b[2], 1.8)
	fire(Vector3(-5.5, y(-5.5, 72.5), 72.5), 0.8, false)
	# пасма туману
	if not dawn():
		for q in [[0, 45], [0, 10], [0, -25], [0, -58], [-28, 26], [30, -25]]:
			var g := GPUParticles3D.new(); g.amount = 12; g.lifetime = 14.0; g.preprocess = 14.0; g.fixed_fps = 20
			var pm := ParticleProcessMaterial.new(); pm.emission_shape = ParticleProcessMaterial.EMISSION_SHAPE_BOX; pm.emission_box_extents = Vector3(17, 0.5, 13); pm.gravity = Vector3.ZERO; pm.direction = Vector3(1, 0, 0.3); pm.spread = 30; pm.initial_velocity_min = 0.25; pm.initial_velocity_max = 0.7; pm.angle_min = 0; pm.angle_max = 360
			var gt := GradientTexture1D.new(); var gr := Gradient.new(); gr.offsets = PackedFloat32Array([0.0, 0.5, 1.0]); gr.colors = PackedColorArray([Color(0.45, 0.6, 0.72, 0), Color(0.45, 0.6, 0.72, 0.13), Color(0.45, 0.6, 0.72, 0)]); gt.gradient = gr; pm.color_ramp = gt; g.process_material = pm
			var qm := QuadMesh.new(); qm.size = Vector2(11, 6); var m := StandardMaterial3D.new(); m.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED; m.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA; m.billboard_mode = BaseMaterial3D.BILLBOARD_PARTICLES; m.vertex_color_use_as_albedo = true; m.albedo_texture = blob(); m.proximity_fade_enabled = true; m.proximity_fade_distance = 1.5; qm.material = m
			g.draw_pass_1 = qm; g.position = Vector3(q[0], y(q[0], q[1]) + 1.3, q[1]); g.visibility_aabb = AABB(Vector3(-26, -4, -22), Vector3(52, 12, 44)); g.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF; add_child(g)

func _people() -> void:
	npc({body = "Male_Noble", parts = ["Male_Noble_Body", "Male_Noble_Arms", "Male_Noble_Legs", "Male_Noble_Feet"], hide = ["Guards"], hair = ["Hair_Beard", "Hair_Balding"], hair_col = Color(0.75, 0.75, 0.78), tint = Color(0.6, 0.62, 0.75), right = ["Torch_Metal", Db.HAND, Db.G90, 1.2]}, -3.5, 71, 150, "Idle_Torch")
	uses.append({id = "pylyp", pos = Vector3(-3.5, y(-3.5, 71), 71), r = 3.2, label = "Поговорити: Пилип-ліхтарник"})
	if not dawn():
		for g in [[-9, 24.5, 100, "Idle"], [10.5, 26, 250, "Idle_Talking"], [-20, 27, 20, "Idle_No"], [24, 26, 200, "Idle"], [-12, -26, 90, "Idle_FoldArms"], [13, -24, 260, "Idle"]]:
			var n := Art.human({body = ["Male_Peasant", "Female_Peasant"][int(absf(g[0])) % 2], fog = true, hair = ["Hair_Long" if int(absf(g[0])) % 2 else "Hair_Buzzed"]}); n.position = Vector3(g[0], y(g[0], g[1]), g[1]); n.rotation_degrees.y = g[2]; add_child(n); Art.play(n, g[3], 0.0)
	var ps := Vector3(10, y(10, -74), -74); var os := Art.portal(Color(0.75, 0.92, 1.0), 1.25); os.position = ps; add_child(os); os.get_node("Swirl").visible = G.s.city >= 6
	uses.append({id = "gate", to = "snow", pos = ps, r = 3.0, label = "Увійти в портал: Білий Кряж"})
	# портал додому та вхід у підземелля
	var p := Vector3(3, y(3, 77), 77); var o := Art.portal(Color(0.4, 0.95, 0.55), 1.2); o.position = p; add_child(o)
	uses.append({id = "gate", to = "home", pos = p, r = 3.0, label = "Увійти в портал: Вільшанське прикордоння"})
	var c := Vector3(31, y(31, -32), -32); var e := Art.merged([["village/Wall_UnevenBrick_Door_Round", Art.xf(0, 0, 0)], ["village/DoorFrame_Round_Brick", Art.xf(0, 0, 0)], ["village/Wall_UnevenBrick_Straight", Art.xf(-2, 0, 0)], ["village/Wall_UnevenBrick_Straight", Art.xf(2, 0, 0)], ["village/Roof_Front_Brick6", Art.xf(0, 3, 0)]], TONE)
	e.position = c - Vector3(0, 0.1, 1.2); add_child(e); box(c + Vector3(0, 1.5, -1.4), Vector3(6, 3, 0.5))
	var dk := QuadMesh.new(); dk.size = Vector2(1.3, 2.3); dk.material = Art.mat(Color(0.02, 0.03, 0.05), 1.0); var dm := MeshInstance3D.new(); dm.mesh = dk; dm.position = c + Vector3(0, 1.1, -1.15); add_child(dm)
	lantern(28, -30, true)
	uses.append({id = "gate", to = "crypt", pos = c, r = 3.0, label = "Спуститися в підземелля під каплицею"})
	chest = Art.inst("res://assets/props/Chest_Wood.gltf"); chest.position = Vector3(40, y(40, 29), 29); chest.rotation_degrees.y = -60; add_child(chest); solid(40, 29, 0.7, 1.2)
	uses.append({id = "box", key = "city_chest", gold = 180, item = "r_blood", pos = chest.position, r = 2.8, label = "Відкрити скриню"})
	if "city_chest" in G.s.found: open_chest(true)
