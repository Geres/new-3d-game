class_name Player extends CharacterBody3D
## Героїня: ходьба, їзда верхи, камера за спиною.

var world: World
var cam: Camera3D
var yaw := 0.0
var pitch := -0.22
var mounted := false
var active := true
var vis: Node3D          # поворотна частина
var hero: Node3D
var horse: Node3D
var _anim := ""
var _hanim := ""
var _face := 0.0
var _step := 0.0
var _speed := 0.0
var _cam_pos := Vector3.ZERO
var _dist := 4.0
var _col: CollisionShape3D

func setup(w: World) -> void:
	world = w
	physics_interpolation_mode = Node.PHYSICS_INTERPOLATION_MODE_ON
	_col = CollisionShape3D.new(); var c := CapsuleShape3D.new(); c.radius = 0.36; c.height = 1.75
	_col.shape = c; _col.position.y = 0.9; add_child(_col)
	floor_max_angle = deg_to_rad(48); floor_snap_length = 0.6
	vis = Node3D.new(); add_child(vis)
	hero = make_hero(); vis.add_child(hero)
	var md := RiderPose.new(); md.name = "Rider"; md.active = false
	hero.get_node("Skeleton3D").add_child(md)
	horse = make_horse(); w.add_child(horse)
	if true:
		# ліхтарик на поясі: тепле світло навколо Ярини вночі й під землею
		var l := OmniLight3D.new(); l.light_color = Color(1.0, 0.8, 0.55); l.light_energy = 1.5; l.omni_range = 8.0; l.position = Vector3(0.7, 2.1, 1.3); vis.add_child(l); l.rotation = Vector3.ZERO
		var k := OmniLight3D.new(); k.light_color = Color(0.7, 0.8, 1.0); k.light_energy = 0.9; k.omni_range = 5.0; k.position = Vector3(-0.8, 2.3, -1.6); vis.add_child(k)
		_lamps = [[l, 1.5], [k, 0.9]]
	cam = Camera3D.new(); cam.fov = 62; cam.far = 420; cam.near = 0.15
	cam.physics_interpolation_mode = Node.PHYSICS_INTERPOLATION_MODE_OFF
	w.add_child(cam)
	position = Vector3(G.s.pos[0], w.y(G.s.pos[0], G.s.pos[1]) + 0.1, G.s.pos[1])
	if world.land == "home" and absf(position.x - 18) < 2.5 and position.z > -33 and position.z < -8: position.y = 1.7
	horse.visible = world.riding
	yaw = G.s.yaw; _face = yaw + PI; vis.rotation.y = _face
	horse.position = Vector3(G.s.horse[0], w.y(G.s.horse[0], G.s.horse[1]), G.s.horse[1]); horse.rotation.y = 0.6
	_play("Idle"); _hplay("Graze")
	snap()

## Ярина в поточному спорядженні. Чого немає на ній, те замінює проста сорочка.
static func make_hero(extra := {}) -> Node3D:
	var eq: Dictionary = G.s.eq; var l := []
	for q in [["body", ["Female_Peasant", ["_Body", "_Legs"], Color(0.9, 0.85, 0.8), false]], ["hands", ["Female_Peasant", ["_Arms"], Color(0.9, 0.85, 0.8), false]], ["feet", ["Female_Peasant", ["_Feet"], Color.WHITE, false]], ["head", null]]:
		var lk = Db.items[eq[q[0]]].get("look") if eq.has(q[0]) else q[1]
		if lk != null: l.append(lk)
	var hood: bool = eq.has("head")
	var n := Art.dressed(l, [] if hood else ["Hair_Long"], Color(0.62, 0.24, 0.11), extra)
	if eq.has("weapon") and not extra.has("right"):
		var w: Array = Db.items[eq.weapon].look
		var at := Vector3(0.16, 0.22, -0.2); var rot := Vector3(0, 0, 148)
		if w[0] in ["@spear", "@staff"]: at = Vector3(-0.1, 0.05, -0.2); rot = Vector3(0, 0, -28)
		elif "Axe" in w[0]: at = Vector3(0.0, 0.05, -0.2); rot = Vector3(0, 0, 58)
		var b := BoneAttachment3D.new(); n.get_node("Skeleton3D").add_child(b); b.bone_name = "spine_03"
		var o: Node3D = Art.call(w[0].substr(1)) if w[0].begins_with("@") else Art.inst("res://assets/props/" + w[0] + ".gltf")
		b.add_child(o); o.position = at; o.rotation_degrees = rot; o.scale = Vector3.ONE * w[2]
		if w[1] != Color.WHITE:
			for m in Art.meshes(o): Art.tint(m, w[1])
	return n

## Ярина в бою: зброя в руці.
static func battle_hero() -> Node3D:
	if not G.s.eq.has("weapon"): return make_hero({right = ["Sword_Bronze", Db.HAND, Db.G90, 0.7]})
	var w: Array = Db.items[G.s.eq.weapon].look
	var n := make_hero({right = [w[0], Db.HAND, Vector3(0, -90, 0) if "Axe" in w[0] else Db.G90, w[2]]})
	if w[1] != Color.WHITE:
		for b in n.get_node("Skeleton3D").get_children():
			if b is BoneAttachment3D:
				for m in Art.meshes(b): Art.tint(m, w[1])
	return n

var _lamps := []
func lamp(d: float) -> void:
	for q in _lamps: q[0].light_energy = q[1] * d; q[0].visible = d > 0.02

func redress() -> void:
	var par := hero.get_parent(); var tr := hero.transform; hero.queue_free()
	hero = make_hero(); par.add_child(hero); hero.transform = tr
	var md := RiderPose.new(); md.name = "Rider"; md.active = mounted; hero.get_node("Skeleton3D").add_child(md)
	_anim = ""; _play("Driving" if mounted else "Idle")
	_tack(horse)

static func make_horse() -> Node3D:
	var h := Art.animal({file = "horse.glb"})
	for m in Art.meshes(h):
		for i in m.mesh.get_surface_count():
			var mt: Material = m.get_active_material(i)
			if mt.resource_name == "horse_coat":
				mt = mt.duplicate(); mt.albedo_texture = load("res://assets/animals/horse_coat.jpg"); m.set_surface_override_material(i, mt)
	_tack(h); return h

## Сідло, попона, підкови: видно те, що вдягнено на коня.
static func _tack(h: Node3D) -> void:
	var old := h.get_node_or_null("Tack")
	if old: h.remove_child(old); old.free()
	var root := Node3D.new(); root.name = "Tack"; h.add_child(root); var eq: Dictionary = G.s.eq; var list := []
	if eq.has("h_cloth"):
		var c: Color = Db.items[eq.h_cloth].col
		for q in [[Vector3(0.66, 0.03, 1.15), Vector3(0, 1.46, 0.1)], [Vector3(0.03, 0.5, 1.15), Vector3(0.335, 1.22, 0.1)], [Vector3(0.03, 0.5, 1.15), Vector3(-0.335, 1.22, 0.1)]]: list.append([q[0], q[1], Art.mat(c)])
		for x in [0.342, -0.342]: list.append([Vector3(0.03, 0.05, 1.17), Vector3(x, 0.99, 0.1), Art.mat(Color(0.85, 0.65, 0.3), 0.4, 0.6)])
	if eq.has("h_saddle"):
		var c: Color = Db.items[eq.h_saddle].col
		list.append([Vector3(0.56, 0.03, 0.62), Vector3(0, 1.485, 0.16), Art.mat(Color(0.5, 0.12, 0.1))]); list.append([Vector3(0.44, 0.07, 0.5), Vector3(0, 1.52, 0.16), Art.mat(c)])
		for z in [-0.08, 0.42]: list.append([Vector3(0.36, 0.12, 0.06), Vector3(0, 1.58, z), Art.mat(c.lightened(0.12))])
	for q in list:
		var b := BoxMesh.new(); b.size = q[0]; b.material = q[2]; var m := MeshInstance3D.new(); m.mesh = b; m.position = q[1]; root.add_child(m)

func snap() -> void:
	reset_physics_interpolation()
	_cam_pos = position + Vector3(0, 1.6, 0)
	_camera(1.0)

func _play(n: String, sp := 1.0, bl := 0.22) -> void:
	if _anim != n: Art.play(hero, n, bl, sp); _anim = n
	else: Art.player_of(hero).speed_scale = 1.0

func _hplay(n: String, sp := 1.0) -> void:
	if _hanim != n: Art.play(horse, n, 0.25, sp); _hanim = n

func _unhandled_input(e: InputEvent) -> void:
	if not active: return
	if e is InputEventMouseMotion and Input.mouse_mode == Input.MOUSE_MODE_CAPTURED:
		_look(-e.relative.x * 0.0028, -e.relative.y * 0.0024)

func _look(dx: float, dy: float) -> void:
	yaw = wrapf(yaw + dx * G.cfg.sens, -PI, PI)
	pitch = clampf(pitch + dy * G.cfg.sens * (-1.0 if G.cfg.invert else 1.0), -1.15, 0.45)

func toggle_mount() -> void:
	if not mounted and not world.riding: Snd.play("error", 0.4); G.toast.emit("Тут верхи не проїхати"); return
	if mounted:
		mounted = false
		hero.reparent(vis, false); hero.transform = Transform3D()
		hero.get_node("Skeleton3D/Rider").active = false
		horse.reparent(world)
		var side := Vector3(1.3, 0, 0).rotated(Vector3.UP, vis.rotation.y)
		horse.position = position; horse.rotation = Vector3(0, vis.rotation.y, 0); horse.position.y = world.y(position.x, position.z) if position.y < 1.4 or absf(position.x - 18) > 2.4 else position.y
		var old := position
		position += side
		if move_and_collide(Vector3.ZERO, true): position = old - side
		_anim = ""; _play("Idle"); _hplay("Idle")
		Snd.play("cloth")
		reset_physics_interpolation()
	else:
		# кінь прибігає на свист
		if horse.position.distance_to(position) > 3.0:
			Snd.play("horn", 0.25, 1.8)
		position.y = maxf(position.y, world.y(position.x, position.z))
		_face = vis.rotation.y
		horse.reparent(vis, false); horse.transform = Transform3D()
		hero.reparent(horse, false); hero.position = Vector3(0, 1.02, 0.28); hero.rotation = Vector3.ZERO
		mounted = true
		hero.get_node("Skeleton3D/Rider").active = true
		_anim = ""; _play("Driving"); _hplay("Idle")
		Snd.play("cloth")
	(_col.shape as CapsuleShape3D).radius = 0.6 if mounted else 0.36

func _physics_process(dt: float) -> void:
	if not active:
		velocity = Vector3.ZERO
		return
	var iv := Input.get_vector("left", "right", "fwd", "back", 0.2)
	var dir := Vector3(iv.x, 0, iv.y).rotated(Vector3.UP, yaw)
	var run := Input.is_action_pressed("sprint")
	var top := (13.0 if run else 7.0) * (1.0 + G.stat("ride") / 100.0) if mounted else (7.2 if run else 4.4)
	var want := dir * top
	var hv := Vector3(velocity.x, 0, velocity.z).move_toward(want, dt * (14.0 if mounted else 26.0))
	# глибока вода
	var nx := position + hv.normalized() * 0.9
	if hv.length() > 0.1 and world.blocked(position, nx):
		hv = Vector3.ZERO
	if maxf(absf(nx.x), absf(nx.z)) > 118: hv = Vector3.ZERO
	velocity.x = hv.x; velocity.z = hv.z
	velocity.y = velocity.y - 22.0 * dt if not is_on_floor() else -1.0
	move_and_slide()
	if position.y < world.y(position.x, position.z) - 1.0: position.y = world.y(position.x, position.z) + 0.2
	_speed = Vector2(velocity.x, velocity.z).length()
	if dir.length() > 0.1:
		_face = lerp_angle(_face, atan2(dir.x, dir.z), 1.0 - exp(-dt * (6.0 if mounted else 11.0)))
	vis.rotation.y = _face
	if mounted:
		var nrm := get_floor_normal() if is_on_floor() else Vector3.UP
		var fwd := Vector3(sin(_face), 0, cos(_face))
		horse.rotation.x = lerp_angle(horse.rotation.x, asin(clampf(nrm.dot(fwd), -0.5, 0.5)), dt * 6.0)
		if _speed > 9.0: _hplay("Gallop", 1.0)
		elif _speed > 5.2: _hplay("Canter", 1.0)
		elif _speed > 0.5: _hplay("Trot", 0.8)
		else: _hplay("Idle")
	else:
		if _speed > 5.6: _play("Sprint", 1.1)
		elif _speed > 2.2: _play("Jog_Fwd", 1.05)
		elif _speed > 0.4: _play("Walk", 1.2)
		else: _play("Idle")
	_step += _speed * dt
	if _step > (2.4 if mounted else 1.9) and is_on_floor():
		_step = 0.0
		Snd.play("hoof" if mounted else "step", 0.35 if mounted else 0.28)

func halt() -> void:
	velocity = Vector3.ZERO
	_play("Driving" if mounted else "Idle"); _hplay("Idle")

func _process(dt: float) -> void:
	if not cam or not cam.current: return
	if active:
		var r := Input.get_vector("cam_l", "cam_r", "cam_u", "cam_d", 0.15)
		_look(-r.x * absf(r.x) * 3.2 * dt, -r.y * absf(r.y) * 2.2 * dt)
	_camera(1.0 - exp(-dt * 14.0))

func _camera(k: float) -> void:
	var base := get_global_transform_interpolated().origin if is_inside_tree() else position
	var tgt := base + Vector3(0, 2.35 if mounted else 1.55, 0)
	_cam_pos = _cam_pos.lerp(tgt, k)
	var want := (6.2 if mounted else 3.7) + clampf(_speed * 0.09, 0, 1.3)
	var rot := Basis(Vector3.UP, yaw) * Basis(Vector3.RIGHT, pitch)
	var side := rot * Vector3(0.42 if not mounted else 0.0, 0, 0)
	var from := _cam_pos + side
	var off := rot * Vector3(0, 0, 1)
	var q := PhysicsRayQueryParameters3D.create(from, from + off * (want + 0.3)); q.exclude = [get_rid()]
	var hit := get_world_3d().direct_space_state.intersect_ray(q)
	var lim := want
	if hit: lim = maxf(0.7, from.distance_to(hit.position) - 0.3)
	_dist = lim if lim < _dist else lerpf(_dist, lim, k * 0.4)
	var p := from + off * _dist
	p.y = maxf(p.y, world.y(p.x, p.z) + 0.3)
	cam.global_transform = Transform3D(rot, p)

func store() -> void:
	G.s.pos = [position.x, position.z]; G.s.yaw = yaw
	var h := position if mounted else horse.position
	G.s.horse = [h.x + (1.5 if mounted else 0.0), h.z]
