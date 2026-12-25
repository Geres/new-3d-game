class_name HeroView extends SubViewportContainer
## Ярина в повний зріст: видно кожну зміну спорядження.
var _p: Node3D
func _init(sz := Vector2(330, 520)) -> void:
	stretch = true; physics_interpolation_mode = Node.PHYSICS_INTERPOLATION_MODE_OFF; custom_minimum_size = sz; mouse_filter = MOUSE_FILTER_IGNORE
	var vp := SubViewport.new(); vp.own_world_3d = true; vp.msaa_3d = Viewport.MSAA_4X; add_child(vp)
	var we := WorldEnvironment.new(); var e := Environment.new(); e.background_mode = Environment.BG_COLOR; e.background_color = Color(0.075, 0.07, 0.08); e.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR; e.ambient_light_color = Color(0.7, 0.78, 1.0); e.ambient_light_energy = 0.6; e.tonemap_mode = Environment.TONE_MAPPER_ACES; we.environment = e; vp.add_child(we)
	for q in [[Vector3(-30, 40, 0), Color(1, 0.88, 0.7), 1.8], [Vector3(-10, 200, 0), Color(0.5, 0.7, 1.0), 0.9]]:
		var l := DirectionalLight3D.new(); l.rotation_degrees = q[0]; l.light_color = q[1]; l.light_energy = q[2]; vp.add_child(l)
	_p = Node3D.new(); vp.add_child(_p); _p.rotation.y = 0.4
	var c := Camera3D.new(); c.fov = 28; vp.add_child(c, true); c.look_at_from_position(Vector3(0, 1.15, 4.6), Vector3(0, 0.95, 0))
func redress(horse := false) -> void:
	for x in _p.get_children(): _p.remove_child(x); x.queue_free()
	var h := Player.make_horse() if horse else Player.make_hero(); _p.add_child(h); Art.play(h, "Idle", 0.0)
	var c: Camera3D = _p.get_parent().find_children("*", "Camera3D", false, false)[0]
	if horse: c.look_at_from_position(Vector3(0, 1.9, 8.6), Vector3(0, 1.1, 0))
	else: c.look_at_from_position(Vector3(0, 1.15, 5.0), Vector3(0, 0.95, 0))
func _process(dt: float) -> void: _p.rotation.y += dt * 0.5
