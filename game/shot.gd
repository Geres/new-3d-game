extends Node3D
func snap(n):
	for k in 4: await get_tree().process_frame
	await RenderingServer.frame_post_draw
	get_viewport().get_texture().get_image().save_png("/tmp/%s.png" % n)
func _ready():
	G.cfg.quality = 2
	var w := World.new(); add_child(w)
	await w.build(func(_a, _b): await get_tree().process_frame)
	w.sites.bridge.node.visible = false
	var p := Player.new(); add_child(p); p.setup(w)
	p.position = Vector3(6, w.y(6, -53), -53); 
	p.toggle_mount(); p.active = false; p.vis.rotation.y = 2.45 + 0.9
	var c := Camera3D.new(); c.fov = 46; c.far = 420; add_child(c); c.current = true
	for i in 6: await get_tree().process_frame
	var q := p.position + Vector3(0, 1.75, 0)
	c.position = p.position + Vector3(4.3, 1.55, 2.7); c.look_at(q + Vector3(-0.53, 0.12, 0.85) * 1.75); await snap("t1")
	get_tree().quit()
