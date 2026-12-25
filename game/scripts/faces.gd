class_name Faces extends RefCounted
## Портрети загонів: знімаються з моделей під час завантаження.
static var _t := {}

static func get_face(id: String) -> Texture2D:
	return _t.get(id)

static func make(host: Node, only := "") -> void:
	if (only == "" and not _t.is_empty()) or DisplayServer.get_name() == "headless": return
	var vp := SubViewport.new(); vp.size = Vector2i(192, 192); vp.own_world_3d = true; vp.msaa_3d = Viewport.MSAA_4X; vp.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	host.add_child(vp)
	var we := WorldEnvironment.new(); var e := Environment.new(); e.background_mode = Environment.BG_COLOR; e.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	e.ambient_light_color = Color(0.75, 0.8, 1.0); e.ambient_light_energy = 0.55; e.tonemap_mode = Environment.TONE_MAPPER_ACES; we.environment = e; vp.add_child(we)
	var l := DirectionalLight3D.new(); l.rotation_degrees = Vector3(-30, 40, 0); l.light_color = Color(1, 0.88, 0.7); l.light_energy = 1.8; vp.add_child(l)
	var c := Camera3D.new(); c.fov = 24; vp.add_child(c)
	var list := {"hero": {}}
	for id in Db.units:
		if id == "hero": continue
		list[id] = Db.units[id].looks[0]
	for id in list:
		if only != "" and id != only: continue
		var d: Dictionary = list[id]
		var n: Node3D = Player.make_hero() if id == "hero" else (Art.animal(d) if d.has("file") else Art.human(d))
		vp.add_child(n)
		n.rotation_degrees.y = -28
		Art.play(n, "Idle", 0.0)
		var big: bool = d.get("file", "") in ["Yeti.gltf", "Bull.gltf"]
		e.background_color = Color(0.2, 0.09, 0.05) if d.get("ash", false) else Color(0.05, 0.1, 0.14) if d.get("fog", false) or d.get("frost", false) else Color(0.13, 0.17, 0.2)
		if big: c.position = Vector3(0, 1.9, 9.0) * d.scale / 1.0 if d.file == "Yeti.gltf" else Vector3(0, 2.2, 7.0); c.look_at(Vector3(0, 1.75, 0) * d.scale if d.file == "Yeti.gltf" else Vector3(-0.6, 1.5, 0))
		elif d.has("file"):
			c.position = Vector3(0, 1.0, 4.4); c.look_at(Vector3(-0.3, 0.72, 0))
		else:
			var s: float = d.get("scale", 1.0)
			c.position = Vector3(0, 1.62, 2.1) * s; c.look_at(Vector3(0, 1.5, 0) * s)
		await host.get_tree().process_frame
		await RenderingServer.frame_post_draw
		_t[id] = ImageTexture.create_from_image(vp.get_texture().get_image())
		n.free()
	vp.queue_free()
