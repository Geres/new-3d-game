extends Node
## Моделі: складання персонажів із частин, анімації, матеріали.

const CH := "res://assets/chars/"
var _lib: AnimationLibrary
var _scenes := {}
var _ash_cache := {}
var _tint_cache := {}
var ash_shader: Shader = preload("res://shaders/ash.gdshader")

func scene(path: String) -> PackedScene:
	if not _scenes.has(path):
		_scenes[path] = load(path)
	return _scenes[path]

func inst(path: String) -> Node3D:
	return scene(path).instantiate()

func find(n: Node, cls: String) -> Node:
	if n.is_class(cls): return n
	for c in n.get_children():
		var r := find(c, cls)
		if r: return r
	return null

func meshes(n: Node, out: Array = []) -> Array:
	if n is MeshInstance3D: out.append(n)
	for c in n.get_children(): meshes(c, out)
	return out

## Спільна бібліотека рухів (Universal Animation Library), зведена до наших скелетів.
func lib() -> AnimationLibrary:
	if _lib: return _lib
	_lib = AnimationLibrary.new()
	for f in ["UAL1", "UAL2"]:
		var s := inst("res://assets/anims/%s.glb" % f)
		var ap: AnimationPlayer = find(s, "AnimationPlayer")
		for nm in ap.get_animation_list():
			if nm == "RESET" or "Pistol" in nm or "Swim" in nm or _lib.has_animation(nm): continue
			var a: Animation = ap.get_animation(nm).duplicate(true)
			for t in range(a.get_track_count() - 1, -1, -1):
				var bone := String(a.track_get_path(t).get_concatenated_subnames())
				var ty := a.track_get_type(t)
				var keep := ty == Animation.TYPE_ROTATION_3D or (ty == Animation.TYPE_POSITION_3D and bone == "pelvis")
				if not keep:
					a.remove_track(t)
				else:
					a.track_set_path(t, NodePath("Skeleton3D:" + bone))
			a.loop_mode = Animation.LOOP_LINEAR if (a.loop_mode != Animation.LOOP_NONE or "Idle" in nm) else Animation.LOOP_NONE
			_lib.add_animation(nm, a)
		s.free()
	return _lib

## d: {body, parts?, hide?, head, hair?, hair_col?, scale?, ash?, tint?, right?, left?, back?}
func human(d: Dictionary) -> Node3D:
	var root := Node3D.new()
	var src := inst(CH + d.body + ".gltf")
	var sk: Skeleton3D = find(src, "Skeleton3D")
	sk.get_parent().remove_child(sk)
	sk.owner = null
	for m in sk.get_children(): m.owner = null
	src.free()
	sk.name = "Skeleton3D"
	root.add_child(sk)
	for m in sk.get_children():
		if not (m is MeshInstance3D): continue
		var nm := String(m.name)
		var show := true
		if d.has("parts"):
			show = false
			for p in d.parts:
				if p in nm: show = true
		for h in d.get("hide", []):
			if h in nm: show = false
		if not show:
			sk.remove_child(m); m.free()
	var female: bool = String(d.body).begins_with("Female")
	var extra := []
	if d.get("head", true): extra.append("Regular_Female_OnlyHead" if female else "Regular_Male_OnlyHead")
	for h in d.get("hair", []): extra.append(h)
	for e in extra:
		var es := inst(CH + e + ".gltf")
		for m in meshes(es):
			m.get_parent().remove_child(m)
			m.owner = null
			sk.add_child(m)
			m.skeleton = NodePath("..")
			if "Hair" in e and d.has("hair_col"):
				tint(m, d.hair_col)
		es.free()
	var ap := AnimationPlayer.new()
	ap.name = "AP"
	root.add_child(ap)
	ap.add_animation_library("", lib())
	if d.has("right"): hold(sk, "hand_r", d.right)
	if d.has("left"): hold(sk, "hand_l", d.left)
	if d.has("back"): hold(sk, "spine_03", d.back)
	if d.has("tint"):
		for m in sk.get_children():
			if m is MeshInstance3D: tint(m, d.tint, true)
	if d.get("ash", false):
		for m in meshes(root): ashen(m)
	if d.get("fog", false):
		for m in meshes(root): foggy(m)
	if d.get("frost", false):
		for m in meshes(root): frosty(m)
	root.scale = Vector3.ONE * d.get("scale", 1.0)
	return root

## Одяг із шарів: [набір, частини, колір, метал] на одному скелеті.
func dressed(layers: Array, hair: Array, hair_col: Color, extra: Dictionary) -> Node3D:
	var d := {body = "Female_Ranger", parts = ["@none"], hair = hair, hair_col = hair_col}
	d.merge(extra)
	var root := human(d); var sk: Skeleton3D = root.get_node("Skeleton3D")
	for l in layers:
		var src := inst(CH + l[0] + ".gltf")
		for m in meshes(src):
			var ok := false
			for p in l[1]:
				if p in String(m.name): ok = true
			if not ok: continue
			m.get_parent().remove_child(m); m.owner = null; sk.add_child(m); m.skeleton = NodePath("..")
			tint(m, l[2], true, l[3])
		src.free()
	return root

func hold(sk: Skeleton3D, bone: String, w: Array) -> void:
	# w: [модель або Mesh-функція, позиція, кути, масштаб]
	var b := BoneAttachment3D.new()
	sk.add_child(b)
	b.bone_name = bone
	var o: Node3D = call(w[0].substr(1)) if String(w[0]).begins_with("@") else inst("res://assets/props/" + w[0] + ".gltf")
	b.add_child(o)
	o.position = w[1]
	o.rotation_degrees = w[2]
	o.scale = Vector3.ONE * (w[3] if w.size() > 3 else 1.0)

func tint(m: MeshInstance3D, c: Color, cloth := false, metal := false) -> void:
	for i in m.mesh.get_surface_count():
		var mt := m.get_active_material(i)
		if cloth and not mt.resource_name in ["MI_Ranger", "MI_Peasant", "MI_Knight", "MI_Wizard", "MI_Noble"]: continue
		var k := [mt, c, metal]
		if not _tint_cache.has(k):
			var n: BaseMaterial3D = mt.duplicate()
			n.albedo_color = c
			if metal:
				n.metallic = 0.75; n.roughness = 0.38; n.metallic_texture = null; n.roughness_texture = null; n.orm_texture = null
			_tint_cache[k] = n
		m.set_surface_override_material(i, _tint_cache[k])

func ashen(m: MeshInstance3D) -> void:
	for i in m.mesh.get_surface_count():
		var mt := m.get_active_material(i)
		if not _ash_cache.has(mt):
			var s := ShaderMaterial.new()
			s.shader = ash_shader
			if mt is BaseMaterial3D:
				s.set_shader_parameter("tex", mt.albedo_texture)
				s.set_shader_parameter("base", mt.albedo_color)
				s.set_shader_parameter("nrm", mt.normal_texture)
				s.set_shader_parameter("cut", mt.transparency != BaseMaterial3D.TRANSPARENCY_DISABLED)
			_ash_cache[mt] = s
		m.set_surface_override_material(i, _ash_cache[mt])

var _overs := {}
func _over(c: Color, rim: float) -> ShaderMaterial:
	if not _overs.has([c, rim]):
		var s := ShaderMaterial.new(); s.shader = preload("res://shaders/frost.gdshader"); s.set_shader_parameter("col", c); s.set_shader_parameter("rim", rim); _overs[[c, rim]] = s
	return _overs[[c, rim]]
## Крижана кірка поверх моделі.
func frosty(m: MeshInstance3D) -> void: m.material_overlay = _over(Color(0.42, 0.72, 0.95, 0.62), 1.0)

var _fog_cache := {}
func foggy(m: MeshInstance3D) -> void:
	for i in m.mesh.get_surface_count():
		var mt := m.get_active_material(i)
		if not _fog_cache.has(mt):
			var s := ShaderMaterial.new(); s.shader = preload("res://shaders/fog_unit.gdshader")
			if mt is BaseMaterial3D: s.set_shader_parameter("tex", mt.albedo_texture); s.set_shader_parameter("cut", mt.transparency != BaseMaterial3D.TRANSPARENCY_DISABLED)
			_fog_cache[mt] = s
		m.set_surface_override_material(i, _fog_cache[mt])
	m.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF

static func mat(c: Color, rough := 0.8, metal := 0.0, emit := 0.0) -> StandardMaterial3D:
	var m := StandardMaterial3D.new()
	m.albedo_color = c
	m.roughness = rough
	m.metallic = metal
	if emit > 0.0:
		m.emission_enabled = true
		m.emission = c
		m.emission_energy_multiplier = emit
	return m

func _cyl(p: Node3D, r0: float, r1: float, h: float, y: float, m: Material) -> void:
	var c := CylinderMesh.new()
	c.bottom_radius = r0; c.top_radius = r1; c.height = h; c.radial_segments = 8; c.rings = 1
	c.material = m
	var mi := MeshInstance3D.new()
	mi.mesh = c
	mi.position.y = y
	p.add_child(mi)

func spear() -> Node3D:
	var n := Node3D.new()
	_cyl(n, 0.018, 0.018, 2.0, 0.3, mat(Color(0.35, 0.22, 0.12)))
	_cyl(n, 0.045, 0.0, 0.28, 1.44, mat(Color(0.7, 0.72, 0.75), 0.35, 0.8))
	_cyl(n, 0.03, 0.03, 0.08, 1.28, mat(Color(0.45, 0.3, 0.12), 0.5, 0.6))
	return n

func scythe() -> Node3D:
	var n := Node3D.new()
	_cyl(n, 0.018, 0.022, 1.75, 0.25, mat(Color(0.42, 0.3, 0.18)))
	var st := SurfaceTool.new(); st.begin(Mesh.PRIMITIVE_TRIANGLES)
	var last := []
	for i in 9:
		var t := i / 8.0
		var p := Vector3(0, 1.1 - 0.22 * t * t, 0.72 * t)
		var w := 0.085 * (1.0 - t * 0.9)
		var cur := [p, p + Vector3(0, -w, 0)]
		if last.size():
			for q in [[last[0], cur[0], last[1]], [cur[0], cur[1], last[1]], [last[0], last[1], cur[0]], [cur[0], last[1], cur[1]]]:
				for v in q: st.add_vertex(v)
		last = cur
	st.generate_normals(); st.set_material(mat(Color(0.7, 0.72, 0.74), 0.35, 0.8))
	var mi := MeshInstance3D.new(); mi.mesh = st.commit(); n.add_child(mi)
	return n

## Намет у смужку: шатро з невисокими стінками та прапорцем.
func tent(c1: Color, c2: Color, s := 1.0) -> Node3D:
	var n := Node3D.new(); var st := SurfaceTool.new(); st.begin(Mesh.PRIMITIVE_TRIANGLES); var K := 12
	for i in K:
		var c := c1 if i % 2 else c2
		if i == 0: c = Color(0.06, 0.04, 0.03)
		var a := TAU * (i - 0.5) / K; var b := TAU * (i + 0.5) / K; var p := []
		for q in [[1.75, 0.0], [1.7, 1.25], [1.95, 1.2], [0.75, 2.1], [0.0, 2.9]]: p.append([Vector3(sin(a) * q[0], q[1], cos(a) * q[0]), Vector3(sin(b) * q[0], q[1], cos(b) * q[0])])
		for k in [0, 2, 3]:
			st.set_color(c if k == 0 or i != 0 else c2)
			for v in [p[k][0], p[k + 1][0], p[k][1], p[k][1], p[k + 1][0], p[k + 1][1]]: st.add_vertex(v)
	st.generate_normals(); var m := mat(Color.WHITE, 0.9); m.vertex_color_use_as_albedo = true; m.vertex_color_is_srgb = true; m.cull_mode = BaseMaterial3D.CULL_DISABLED; st.set_material(m)
	var mi := MeshInstance3D.new(); mi.mesh = st.commit(); n.add_child(mi)
	_cyl(n, 0.03, 0.03, 0.9, 3.2, mat(Color(0.35, 0.22, 0.12)))
	var fl := PrismMesh.new(); fl.size = Vector3(0.3, 0.6, 0.02); fl.material = mat(c1); var f := MeshInstance3D.new(); f.mesh = fl; f.position = Vector3(0.32, 3.5, 0); f.rotation.z = -PI / 2; n.add_child(f)
	n.scale = Vector3.ONE * s
	return n

## Портал: кам'яне кільце з вихором.
func portal(c: Color, s := 1.0) -> Node3D:
	var n := Node3D.new(); var t := TorusMesh.new(); t.inner_radius = 1.15; t.outer_radius = 1.5; t.rings = 20; t.ring_segments = 6; t.material = mat(Color(0.27, 0.29, 0.34), 0.95)
	var mi := MeshInstance3D.new(); mi.mesh = t; mi.rotation.x = PI / 2; mi.position.y = 1.45; n.add_child(mi)
	var q := QuadMesh.new(); q.size = Vector2(2.4, 2.4); var m := ShaderMaterial.new(); m.shader = preload("res://shaders/portal.gdshader"); m.set_shader_parameter("col", c); q.material = m
	var d := MeshInstance3D.new(); d.mesh = q; d.position.y = 1.45; d.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF; d.name = "Swirl"; n.add_child(d)
	var l := OmniLight3D.new(); l.light_color = c; l.light_energy = 1.6; l.omni_range = 6.0; l.position = Vector3(0, 1.5, 0.6); l.distance_fade_enabled = true; l.distance_fade_begin = 40.0; n.add_child(l)
	n.scale = Vector3.ONE * s
	return n

## Камінь мандрів: гранений стовп із рунами.
func monolith() -> Node3D:
	var n := Node3D.new(); var g := mat(Color(0.36, 0.38, 0.42), 0.95)
	for q in [[0.62, 0.5, 0.45, 0.2], [0.42, 0.3, 2.3, 1.4], [0.3, 0.1, 0.25, 2.67]]:
		var c := CylinderMesh.new(); c.bottom_radius = q[0]; c.top_radius = q[1]; c.height = q[2]; c.radial_segments = 5; c.rings = 1; c.material = g
		var mi := MeshInstance3D.new(); mi.mesh = c; mi.position.y = q[3]; n.add_child(mi)
	var rune := mat(Color(0.35, 0.8, 1.0), 0.4, 0.0, 1.8)
	for i in 5:
		for j in 3:
			var b := BoxMesh.new(); b.size = Vector3([0.18, 0.05, 0.13][(i + j) % 3], [0.04, 0.2, 0.04][(i + j) % 3], 0.05); b.material = rune
			var h := Node3D.new(); h.rotation.y = TAU * (i + 0.5) / 5.0; n.add_child(h)
			var mi := MeshInstance3D.new(); mi.mesh = b; mi.position = Vector3(0, 0.85 + j * 0.45, 0.325 - j * 0.02); mi.rotation.z = 0.4 * (j - 1); h.add_child(mi)
	return n

## Скирта сіна.
func hay() -> Node3D:
	var n := Node3D.new(); var st := SurfaceTool.new(); st.begin(Mesh.PRIMITIVE_TRIANGLES)
	var pr := [[0.95, 0.0], [1.05, 0.45], [0.92, 0.95], [0.55, 1.4], [0.12, 1.68]]
	var nz := FastNoiseLite.new(); nz.frequency = 0.9
	var pt := func(i: int, k: int) -> Vector3:
		var a := TAU * (k % 14) / 14.0; var q: Array = pr[i]
		var rr: float = q[0] * (1.0 + nz.get_noise_3d(cos(a) * 2.0, i * 1.7, sin(a) * 2.0) * 0.28)
		return Vector3(cos(a) * rr, q[1], sin(a) * rr)
	for i in 4:
		for k in 14:
			for v in [pt.call(i, k), pt.call(i + 1, k), pt.call(i, k + 1), pt.call(i, k + 1), pt.call(i + 1, k), pt.call(i + 1, k + 1)]: st.add_vertex(v)
	st.generate_normals()
	var m := mat(Color(0.78, 0.58, 0.24), 1.0); var tx := NoiseTexture2D.new(); tx.width = 128; tx.height = 128; tx.seamless = true
	var fn := FastNoiseLite.new(); fn.frequency = 0.09; tx.noise = fn; var gr := Gradient.new(); gr.colors = PackedColorArray([Color(0.55, 0.5, 0.42), Color(1, 1, 0.95)]); tx.color_ramp = gr
	m.albedo_texture = tx; m.uv1_triplanar = true; m.uv1_scale = Vector3(1.6, 0.5, 1.6); m.cull_mode = BaseMaterial3D.CULL_DISABLED
	st.set_material(m)
	var mi := MeshInstance3D.new(); mi.mesh = st.commit(); n.add_child(mi)
	return n

func staff() -> Node3D:
	var n := Node3D.new()
	_cyl(n, 0.02, 0.026, 1.7, 0.1, mat(Color(0.28, 0.18, 0.12)))
	var s := SphereMesh.new()
	s.radius = 0.075; s.height = 0.15; s.radial_segments = 12; s.rings = 6
	s.material = mat(Color(0.35, 0.8, 1.0), 0.2, 0.0, 2.5)
	var mi := MeshInstance3D.new()
	mi.mesh = s; mi.position.y = 1.02
	n.add_child(mi)
	return n

func bow() -> Node3D:
	var n := Node3D.new()
	var wood := mat(Color(0.42, 0.25, 0.12))
	var st := SurfaceTool.new()
	st.begin(Mesh.PRIMITIVE_TRIANGLES)
	var pts := []
	for i in 13:
		var t := lerpf(-1.0, 1.0, i / 12.0)
		pts.append(Vector3(0.0, t * 0.62, 0.16 - 0.2 * t * t + (0.05 * pow(absf(t), 6.0))))
	for i in 12:
		for k in 6:
			var a0 := TAU * k / 6.0; var a1 := TAU * (k + 1) / 6.0
			var r0 := 0.02 * (1.15 - absf(i - 6.0) / 8.0); var r1 := 0.02 * (1.15 - absf(i - 5.0) / 8.0)
			var q := [pts[i] + Vector3(cos(a0), 0, sin(a0)) * r0, pts[i] + Vector3(cos(a1), 0, sin(a1)) * r0, pts[i + 1] + Vector3(cos(a1), 0, sin(a1)) * r1, pts[i + 1] + Vector3(cos(a0), 0, sin(a0)) * r1]
			for j in [0, 2, 1, 0, 3, 2]:
				st.add_vertex(q[j])
	st.generate_normals()
	st.set_material(wood)
	var mi := MeshInstance3D.new()
	mi.mesh = st.commit()
	n.add_child(mi)
	_cyl(n, 0.004, 0.004, 1.24, 0.0, mat(Color(0.9, 0.88, 0.8)))
	n.get_child(1).position.z = 0.01
	return n

func animal(d: Dictionary) -> Node3D:
	var root := Node3D.new()
	var s := inst("res://assets/animals/" + d.file)
	s.name = "M"
	root.add_child(s)
	var ap: AnimationPlayer = find(s, "AnimationPlayer")
	for nm in ap.get_animation_list():
		if nm.get_slice("|", nm.get_slice_count("|") - 1) in ["Idle", "Idle_2", "Walk", "Gallop", "Canter", "Trot", "Graze", "Eating", "Run"]:
			ap.get_animation(nm).loop_mode = Animation.LOOP_LINEAR
	if d.get("ash", false):
		for m in meshes(s): ashen(m)
	if d.get("fog", false):
		for m in meshes(s): foggy(m)
	if d.get("frost", false):
		for m in meshes(s): frosty(m)
	if d.get("dark", false):
		for m in meshes(s): m.material_overlay = _over(Color(0.03, 0.02, 0.05, 0.72), 0.0)
	root.scale = Vector3.ONE * d.get("scale", 1.0)
	return root

func player_of(n: Node) -> AnimationPlayer:
	return find(n, "AnimationPlayer")

func play(n: Node, nm: String, blend := 0.2, speed := 1.0) -> float:
	var ap := player_of(n)
	if ap == null: return 0.0
	if not ap.has_animation(nm):
		for x in ap.get_animation_list():
			if x.ends_with("|" + nm): nm = x
	if not ap.has_animation(nm): return 0.0
	ap.play(nm, blend, speed)
	return ap.get_animation(nm).length / speed

## Зливає багато статичних деталей в одну модель (менше викликів малювання).
var _mats := {}
func merged(parts: Array, tone := Color.WHITE) -> MeshInstance3D:
	var by := {}
	for p in parts:
		var s := scene("res://assets/" + p[0] + ".gltf")
		var key: String = p[0]
		if not _parts.has(key):
			var n := s.instantiate()
			var l := []
			_flat(n, Transform3D(), l)
			_parts[key] = l
			n.free()
		for q in _parts[key]:
			for i in q[0].get_surface_count():
				var m: Material = q[0].surface_get_material(i)
				var k := "%s|%s|%s" % [key.get_slice("/", 0), m.resource_name, tone.to_html()]
				if not by.has(k):
					var st := SurfaceTool.new(); st.begin(Mesh.PRIMITIVE_TRIANGLES)
					by[k] = st
					if not _mats.has(k):
						if tone != Color.WHITE and m is BaseMaterial3D:
							m = m.duplicate(); m.albedo_color = m.albedo_color * tone
						_mats[k] = m
				by[k].append_from(q[0], i, p[1] * q[1])
	var am := ArrayMesh.new()
	for k in by:
		by[k].commit(am)
		am.surface_set_material(am.get_surface_count() - 1, _mats[k])
	var mi := MeshInstance3D.new()
	mi.mesh = am
	return mi

var _parts := {}
func _flat(n: Node, t: Transform3D, out: Array) -> void:
	var tt: Transform3D = t * n.transform if n is Node3D else t
	if n is MeshInstance3D: out.append([n.mesh, tt])
	for c in n.get_children(): _flat(c, tt, out)

static func xf(x: float, y: float, z: float, ry := 0.0, sc := 1.0) -> Transform3D:
	return Transform3D(Basis(Vector3.UP, deg_to_rad(ry)).scaled(Vector3.ONE * sc), Vector3(x, y, z))
