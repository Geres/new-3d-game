class_name Snow extends World
## Білий Кряж: засніжені гори, замерзле озеро, обсерваторія лінз і замок Білий Іклан.
const TONE := Color(0.72, 0.78, 0.9)
const KEEP := Color(0.5, 0.58, 0.72)
const O := Vector3(58, 0, -4)              # середина обсерваторії
const DIRS := [Vector3(1, 0, 0), Vector3(1, 0, 1), Vector3(0, 0, 1), Vector3(-1, 0, 1), Vector3(-1, 0, 0), Vector3(-1, 0, -1), Vector3(0, 0, -1), Vector3(1, 0, -1)]
# лінзи: місце та чи фарбує промінь; кристали-цілі: місце й колір
const LENS := [[0.0, -5.0, false], [0.0, 5.0, false], [5.0, 8.0, false], [5.0, -10.0, true]]
const SRC := [[-10.0, -5.0, "red"], [-10.0, 8.0, "blue"]]
const GOAL := [[10.0, 5.0, "red"], [-5.0, -10.0, "violet"]]
const COL := {red = Color(1.0, 0.25, 0.15), blue = Color(0.25, 0.5, 1.0), violet = Color(0.8, 0.35, 1.0)}
var _lens := []
var _goals := []
var _beams: Node3D
var _ice: Node3D
var _ice_col: CollisionShape3D
var _flakes: GPUParticles3D
var _cap: ShaderMaterial

func _init() -> void:
	land = "snow"; title = "Білий Кряж"; town = ["Зимівник", -28.0, 60.0]; music = "map2"; stone_base = 300; pref = "w"
	sites_def = {"s_pass": [0.0, 28.0, 0.0], "s_lake": [-60.0, -4.0, 90.0], "s_wall": [0.0, -28.0, 0.0], "s_yard": [0.0, -60.0, 0.0], "s_throne": [0.0, -92.0, 0.0]}
	stones_def = [[6.0, 90.0, "Портал у гори"], [-9.0, 52.0, "Зимівник"], [8.0, 4.0, "Розвилка"], [40.0, 4.0, "Обсерваторія"]]
	finds_def = [["note", -36.0, 66.0], ["note", 48.0, 6.0], ["note", 13.0, -11.0], ["page", -20.0, 70.0], ["page", -34.0, 2.0], ["page", 66.0, 8.0], ["page", 24.0, 10.0],
		["sack", 12.0, 84.0], ["sack", 40.0, 68.0], ["sack", -42.0, 10.0], ["sack", 14.0, 48.0], ["sack", 44.0, -14.0], ["sack", -14.0, -8.0], ["sack", -46.0, 56.0], ["sack", 20.0, 70.0],
		["herb", -8.0, 84.0], ["herb", 28.0, 56.0], ["herb", -30.0, -8.0], ["herb", 32.0, 10.0], ["herb", -16.0, 40.0], ["herb", 70.0, -14.0]]

func build(step: Callable) -> void:
	rng.seed = 53
	_cap = ShaderMaterial.new(); _cap.shader = preload("res://shaders/snow_cap.gdshader")
	t = Terrain.new(); t.kind = "snow"; add_child(t); t.build()
	body = StaticBody3D.new(); add_child(body)
	await step.call(0.35, "Засипаю дороги снігом")
	_light(); _forest()
	await step.call(0.55, "Топлю печі в Зимівнику")
	_village2(); _castle()
	await step.call(0.75, "Шліфую лінзи")
	_observatory(); _folk(); _stones(); _finds()
	camp(36, 62, 215, Color(0.2, 0.42, 0.45), Color(0.92, 0.88, 0.75))
	_boxes()
	for id in sites_def: _site(id)
	_snowfall()
	await step.call(0.95, "Сідлаю коня")

func blocked(_a: Vector3, _b: Vector3) -> bool: return false

func _tones() -> Array: return [Color(0.3, 0.46, 0.72), Color(0.78, 0.84, 0.92), Color(0.78, 0.84, 0.92)]

func marks() -> Array:
	match int(G.s.snow):
		0, 1, 5: return [Vector3(-22, 0, 58)]
		3: return [O]
	return []

func tick(p: Player) -> void:
	super(p)
	_flakes.position = p.position + Vector3(0, 9, 0)

func daylight() -> void:
	super(); env.fog_density = 0.0062; sun.light_energy *= 0.8; env.ambient_light_energy *= 0.72; env.fog_aerial_perspective = 0.25

func _snowfall() -> void:
	var g := GPUParticles3D.new(); g.amount = 700; g.lifetime = 7.0; g.preprocess = 7.0; g.local_coords = false; g.fixed_fps = 30
	var pm := ParticleProcessMaterial.new(); pm.emission_shape = ParticleProcessMaterial.EMISSION_SHAPE_BOX; pm.emission_box_extents = Vector3(22, 3, 22); pm.direction = Vector3(0.4, -1, 0.1); pm.spread = 12; pm.initial_velocity_min = 1.1; pm.initial_velocity_max = 2.2; pm.gravity = Vector3.ZERO; pm.turbulence_enabled = true; pm.turbulence_noise_strength = 0.5
	g.process_material = pm
	var q := QuadMesh.new(); q.size = Vector2.ONE * 0.07; var m := StandardMaterial3D.new(); m.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED; m.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA; m.billboard_mode = BaseMaterial3D.BILLBOARD_ENABLED; m.albedo_texture = blob(); m.albedo_color = Color(0.92, 0.95, 1.0, 0.85); q.material = m
	g.draw_pass_1 = q; g.visibility_aabb = AABB(Vector3(-30, -22, -30), Vector3(60, 30, 60)); g.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF; add_child(g); _flakes = g

func _snowy(n: Node) -> void:
	for m in Art.meshes(n): m.material_overlay = _cap

func _clear(x: float, z: float) -> bool:
	for f in Terrain.SNOW_FLATS:
		if Vector2(x - f[0], z - f[1]).length() < f[2] + 1.0: return false
	for q in BOXES.snow:
		if Vector2(x - q[1], z - q[2]).length() < 3.5: return false
	return not (absf(x) < 26.0 and z < -8.0) and t.at(t.road, x, z) > 4.5

func _forest() -> void:
	var k := {}; var used := {}; var dens := FastNoiseLite.new(); dens.seed = 11; dens.frequency = 0.024
	for i in 4200:
		var x := rng.randf_range(-122, 122); var z := rng.randf_range(-122, 122)
		if not _clear(x, z) or dens.get_noise_2d(x, z) < 0.03 or t.normal(x, z).y < 0.72: continue
		var c := Vector2i(floori(x / 3.6), floori(z / 3.6))
		if used.has(c) or used.has(c + Vector2i(1, 0)) or used.has(c + Vector2i(0, 1)): continue
		used[c] = true
		var nm: String = ["Pine_1", "Pine_3", "Pine_1", "Pine_2", "DeadTree_1"][rng.randi() % 5]
		if not k.has(nm): k[nm] = []
		k[nm].append(_xf(x, z, rng.randf_range(0.9, 1.7) * (0.6 if nm == "DeadTree_1" else 1.0), 0.1)); solid(x, z, 0.38)
	for nm in k:
		var ms := _mesh_of(nm, 7.0, 0.05, Color(0.75, 0.9, 0.95), 0.3)
		for i in ms[0].get_surface_count():
			var mt: Material = ms[0].surface_get_material(i)
			if mt is ShaderMaterial: mt.set_shader_parameter("snow", 0.85)
		_scatter(ms, k[nm], 64.0, 0.0, true, self)
	var rocks := {}
	for i in 230:
		var x := rng.randf_range(-118, 118); var z := rng.randf_range(-118, 118)
		if not _clear(x, z): continue
		var s := rng.randf_range(0.4, 1.3) * (2.4 if maxf(absf(x), absf(z)) > 92 else 1.0); var nm := "Rock_Medium_%d" % rng.randi_range(1, 3)
		if not rocks.has(nm): rocks[nm] = []
		rocks[nm].append(_xf(x, z, s, 0.25 * s, 0.3)); solid(x, z, 1.35 * s, 3.0)
	for nm in rocks:
		_scatter(_mesh_of(nm, 1, 0), rocks[nm], 64.0, 0.0, true, self)
	for c in get_children():
		if c is MultiMeshInstance3D and c.multimesh.mesh.get_surface_count() == 1: c.material_overlay = _cap
	grass_root = Node3D.new(); add_child(grass_root)

## Крижані скалки, що світяться зсередини.
func shard(p: Vector3, h: float, n := 5, c := Color(0.45, 0.78, 1.0)) -> Node3D:
	var r := Node3D.new(); r.position = p; add_child(r); var m := Art.mat(Color(c, 0.85), 0.06, 0.0, 0.12); m.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA; m.rim_enabled = true
	for i in n:
		var pm := PrismMesh.new(); pm.size = Vector3(0.35, 1.0, 0.32) * h * rng.randf_range(0.5, 1.0); pm.material = m; var mi := MeshInstance3D.new(); mi.mesh = pm
		mi.position = Vector3(rng.randf_range(-0.3, 0.3) * h, pm.size.y * 0.42, rng.randf_range(-0.3, 0.3) * h); mi.rotation = Vector3(rng.randf_range(-0.35, 0.35), rng.randf() * TAU, rng.randf_range(-0.35, 0.35)); r.add_child(mi)
	return r

func _village2() -> void:
	var from := get_child_count()
	house(-38, 64, 60, 6, 8, 2, true, TONE); house(-30, 74, 170, 6, 6, 1, true, TONE); house(-40, 52, 95, 6, 8, 1, true, TONE); house(-20, 72, 215, 6, 6, 2, true, TONE)
	props([["village/Prop_Wagon", -31, 50, 40], ["props/Barrel", -25.5, 62.5, 0], ["props/Barrel", -26.3, 63.2, 0], ["village/Prop_Crate", -33.5, 57, 20], ["props/Bench", -26, 54, 15], ["props/Anvil_Log", -34, 68, 0], ["props/Stall_Empty", -18.5, 63.5, 235]], TONE)
	for b in [[-31, 50, 1.6], [-26, 62.8, 0.7], [-33.5, 57, 0.8], [-18.5, 63.5, 1.1]]: solid(b[0], b[1], b[2], 1.8)
	for i in range(from, get_child_count()): _snowy(get_child(i))
	fire(Vector3(-27, y(-27, 58), 58), 0.9, false)
	var f := []
	for i in 6: f.append(["village/Prop_WoodenFence_Single", -48, 48 + i * 2, 90])
	props(f, TONE)
	for q in [[9, 78, 2.2], [-12, 38, 1.8], [19, 20, 2.6], [-20, 18, 2.4], [18, -10, 2.8], [-18, -14, 3.0], [-44, 8, 2.0], [-74, 6, 3.2], [-72, -16, 2.6]]: shard(Vector3(q[0], y(q[0], q[1]), q[1]), q[2]); solid(q[0], q[1], q[2] * 0.4, 2.0)

## Замок: брама, двір, тронна тераса.
func _castle() -> void:
	var from := get_child_count()
	for s in [-1, 1]:
		wall_line(Vector3(s * 4.0, 0, -45), Vector3(s * 22.0, 0, -45), 2, KEEP); tower(s * 6.0, -45, 4, KEEP); tower(s * 23.0, -45, 3, KEEP)
		wall_line(Vector3(s * 23.0, 0, -47), Vector3(s * 23.0, 0, -75), 2, KEEP); tower(s * 23.0, -76, 4, KEEP)
		wall_line(Vector3(s * 23.0, 0, -78), Vector3(s * 23.0, 0, -108), 2, KEEP); tower(s * 23.0, -109, 3, KEEP)
		wall_line(Vector3(s * 7.0, 0, -76), Vector3(s * 21.0, 0, -76), 1, KEEP)
	wall_line(Vector3(-21, 0, -110), Vector3(21, 0, -110), 3, KEEP); tower(0, -111, 6, KEEP)
	# трон
	props([["props/Banner_1", -9, -108.4, 0, 1.6, 5.0], ["props/Banner_1", 9, -108.4, 0, 1.6, 5.0], ["props/Barrel", -19, -52, 0], ["village/Prop_Crate", 18.5, -53, 20], ["props/WeaponStand", 19, -66, 270], ["props/Dummy", -18, -66, 80]], KEEP)
	for i in range(from, get_child_count()): _snowy(get_child(i))
	shard(Vector3(0, y(0, -106), -106.3), 5.0, 9)
	for q in [[-12, -100, 2.6], [12, -100, 2.6], [-17, -60, 2.0], [17, -60, 2.0]]: shard(Vector3(q[0], y(q[0], q[1]), q[1]), q[2], 6)
	# крига в брамі
	_ice = Node3D.new(); add_child(_ice)
	for x in [-2.6, -0.9, 0.9, 2.6]: shard(Vector3(x, y(x, -45) - 0.2, -45), 3.6, 5).reparent(_ice)
	_ice_col = CollisionShape3D.new(); var s := BoxShape3D.new(); s.size = Vector3(8.4, 6, 1.4); _ice_col.shape = s; _ice_col.position = Vector3(0, y(0, -45) + 3.0, -45); body.add_child(_ice_col)
	_gate_state()

## Брама відкрита, лише коли замок уже взято.
func _gate_state() -> void:
	var open: bool = "s_throne" in G.s.won
	_ice_col.disabled = open; _ice.visible = not open and G.s.snow < 4

func _folk() -> void:
	npc({body = "Female_Peasant", hair = ["Hair_Bob"], hair_col = Color(0.82, 0.82, 0.85), tint = Color(0.75, 0.85, 1.05), right = Db.STAFF}, -22, 58, 130, "Idle_Talking")
	npc({body = "Male_Peasant", hair = ["Hair_Beard", "Hair_Buzzed"], hair_col = Color(0.45, 0.3, 0.18), tint = Color(0.8, 0.8, 0.9)}, -29, 60, 60, "Idle_FoldArms")
	npc({body = "Male_Peasant", hair = ["Hair_SlickBack", "Hair_Moustache"], hair_col = Color(0.2, 0.15, 0.1)}, -34.5, 69.2, 200, "Fixing_Kneeling")
	uses.append({id = "horytsvita", pos = Vector3(-22, y(-22, 58), 58), r = 3.2, label = "Поговорити: Горицвіта, старша Зимівника"})
	var p := Vector3(0, y(0, 97), 97); var o := Art.portal(Color(0.45, 0.75, 1.0), 1.25); o.position = p; add_child(o)
	uses.append({id = "gate", to = "city", pos = p, r = 3.0, label = "Увійти в портал: місто Сутінь"})
	chest = Art.inst("res://assets/props/Chest_Wood.gltf"); chest.position = Vector3(70, y(70, -6), -6); chest.rotation_degrees.y = -90; add_child(chest); solid(70, -6, 0.7, 1.2)
	uses.append({id = "box", key = "lens_chest", need = "lens", gold = 250, item = "x_lens", pos = chest.position, r = 2.8, label = "Відкрити скриню"})
	if "lens_chest" in G.s.found: open_chest(true)

# ---------- обсерваторія ----------
func at(q: Array, h := 0.0) -> Vector3:
	return Vector3(O.x + q[0], y(O.x, O.z) + h, O.z + q[1])

func gem(p: Vector3, c: Color, s: float, lit: bool) -> MeshInstance3D:
	var b := PrismMesh.new(); b.size = Vector3(0.5, 0.9, 0.5) * s; b.material = Art.mat(c if lit else c.darkened(0.55), 0.1, 0.0, 2.6 if lit else 0.05); var m := MeshInstance3D.new(); m.mesh = b; m.position = p; add_child(m); return m

func _observatory() -> void:
	var stone := Art.mat(Color(0.42, 0.46, 0.55), 0.9); var brass := Art.mat(Color(0.8, 0.6, 0.28), 0.35, 0.8)
	for i in 10:
		var a := TAU * i / 10.0 + 0.3; var q := [cos(a) * 14.5, sin(a) * 14.5]; var p := at(q); p.y = y(p.x, p.z)
		var n := Node3D.new(); n.position = p; add_child(n); Art._cyl(n, 0.55, 0.45, 3.4 if i % 3 else 1.7, 1.6 if i % 3 else 0.8, stone); Art._cyl(n, 0.75, 0.75, 0.3, 0.15, stone); solid(p.x, p.z, 0.7, 3.0); _snowy(n)
	for i in LENS.size():
		var n := Node3D.new(); n.position = at(LENS[i]); add_child(n); Art._cyl(n, 0.6, 0.42, 1.15, 0.55, stone)
		var h := Node3D.new(); h.position.y = 1.65; n.add_child(h)
		var tr := TorusMesh.new(); tr.inner_radius = 0.42; tr.outer_radius = 0.55; tr.material = brass; var mi := MeshInstance3D.new(); mi.mesh = tr; mi.rotation = Vector3(0, 0, PI / 2); h.add_child(mi)
		var gl := SphereMesh.new(); gl.radius = 0.42; gl.height = 0.84; var gm := Art.mat(Color(0.8, 0.45, 1.0, 0.6) if LENS[i][2] else Color(0.7, 0.9, 1.0, 0.45), 0.02, 0.0, 0.25); gm.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA; gl.material = gm
		var g2 := MeshInstance3D.new(); g2.mesh = gl; g2.scale.x = 0.35; h.add_child(g2)
		var ar := PrismMesh.new(); ar.size = Vector3(0.28, 0.4, 0.12); ar.material = brass; var a2 := MeshInstance3D.new(); a2.mesh = ar; a2.position.x = 0.8; a2.rotation.z = -PI / 2; h.add_child(a2)
		_lens.append(h); solid(n.position.x, n.position.z, 0.6, 2.0)
		uses.append({id = "lens", k = i, pos = n.position, r = 2.2, label = "Повернути лінзу"})
	for s in SRC:
		var n := Node3D.new(); n.position = at(s); add_child(n); Art._cyl(n, 0.7, 0.5, 1.1, 0.55, stone); gem(at(s, 1.65), COL[s[2]], 1.2, true); solid(n.position.x, n.position.z, 0.7, 2.0)
	for g in GOAL:
		var n := Node3D.new(); n.position = at(g); add_child(n); Art._cyl(n, 0.7, 0.55, 1.1, 0.55, stone); _goals.append(gem(at(g, 1.65), COL[g[2]], 1.5, false)); solid(n.position.x, n.position.z, 0.7, 2.0)
	var sp := at([-13.0, 1.5]); var o := Art.merged([["props/Stool", Art.xf(0, 0, 0)], ["props/Scroll_1", Art.xf(0, 0.5, 0, 20, 1.4)]]); o.position = Vector3(sp.x, y(sp.x, sp.z), sp.z); add_child(o); _glow(o.position + Vector3(0, 0.8, 0), Color(0.6, 0.85, 1.0), 1.4)
	uses.append({id = "sign", title = "Запис зоряра", text = "«Лінза приймає промінь звідусіль, а віддає лише туди, куди дивиться стрілка. Червоне світло має дійти до червоного кристала на сході. Синє спершу йде на північ, у фіалковій лінзі змінює колір і повертає на захід.»", pos = o.position, r = 2.4, label = "Прочитати запис"})
	_trace(true)

func turn_lens(k: int) -> void:
	if "lens" in G.s.found: G.toast.emit("Промені вже на місці"); return
	G.s.lens[k] = (int(G.s.lens[k]) + 1) % 8; Snd.play("wood", 0.7, 1.3); _trace()

## Веде обидва промені від лінзи до лінзи й перевіряє цілі.
func _trace(quiet := false) -> void:
	if _beams: _beams.queue_free()
	_beams = Node3D.new(); add_child(_beams)
	for i in _lens.size():
		var d: Vector3 = DIRS[int(G.s.lens[i])]; _lens[i].rotation.y = atan2(-d.z, d.x)
	var hit := [false, false]
	for s in SRC:
		var p := Vector2(s[0], s[1]); var d := Vector2(1, 0); var c: String = s[2]; var seen := {}
		for n in 8:
			var best := 26.0; var what := []
			for i in LENS.size():
				var v := Vector2(LENS[i][0], LENS[i][1]) - p; var a := v.dot(d)
				if a > 0.6 and absf(v.cross(d)) < 0.7 and a < best: best = a; what = ["lens", i]
			for i in GOAL.size():
				var v := Vector2(GOAL[i][0], GOAL[i][1]) - p; var a := v.dot(d)
				if a > 0.6 and absf(v.cross(d)) < 0.7 and a < best: best = a; what = ["goal", i]
			_beam(p, p + d * best, COL[c])
			if what.is_empty(): break
			if what[0] == "goal":
				if GOAL[what[1]][2] == c: hit[what[1]] = true
				break
			if seen.has(what[1]): break
			seen[what[1]] = true
			p = Vector2(LENS[what[1]][0], LENS[what[1]][1]); var q: Vector3 = DIRS[int(G.s.lens[what[1]])].normalized(); d = Vector2(q.x, q.z)
			if LENS[what[1]][2] and c == "blue": c = "violet"
	for i in 2:
		var col: Color = COL[GOAL[i][2]]; (_goals[i].mesh as PrismMesh).material = Art.mat(col if hit[i] else col.darkened(0.55), 0.1, 0.0, 3.0 if hit[i] else 0.05)
	if hit[0] and hit[1] and not "lens" in G.s.found and not quiet: solved()

func solved() -> void:
	G.s.found.append("lens"); Snd.play("ok"); G.toast.emit("Кристали спалахнули. Крига в брамі замку тріснула")
	if G.s.snow == 3: G.s.snow = 4
	_gate_state(); G.changed.emit()

func _beam(a: Vector2, b: Vector2, c: Color) -> void:
	var h := y(O.x, O.z) + 1.65; var p := Vector3(O.x + a.x, h, O.z + a.y); var q := Vector3(O.x + b.x, h, O.z + b.y)
	for w in [[0.05, Color(1, 1, 1), 3.0, 1.0], [0.16, c, 2.0, 0.4]]:
		var bx := BoxMesh.new(); bx.size = Vector3(w[0], w[0], p.distance_to(q)); var m := Art.mat(Color(w[1], w[3]), 0.5, 0.0, w[2]); m.emission = c.lerp(Color.WHITE, 0.5) if w[3] > 0.9 else c; m.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED; m.albedo_color = Color(m.emission * 1.6, w[3]); m.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA; m.blend_mode = BaseMaterial3D.BLEND_MODE_ADD; bx.material = m
		var mi := MeshInstance3D.new(); mi.mesh = bx; mi.position = (p + q) * 0.5; mi.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF; _beams.add_child(mi); mi.look_at(q, Vector3.UP)
