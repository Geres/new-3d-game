extends Node
## Службова перевірка: проходить гру без людини, знімає кадри. Запуск: -- --check=...
var main: Main
var n := 0
func snap(nm: String) -> void:
	if DisplayServer.get_name() == "headless": return
	for i in 3: await get_tree().process_frame
	await RenderingServer.frame_post_draw
	get_viewport().get_texture().get_image().save_jpg("/tmp/s_%s.jpg" % nm, 0.9)
	print("shot ", nm)
func press(a: String) -> void:
	for d in [true, false]:
		var e := InputEventAction.new(); e.action = a; e.pressed = d; Input.parse_input_event(e)
		await get_tree().process_frame
func _ready() -> void:
	var what := Main.auto.get_slice("=", 1).split(",")
	seed(11)
	if "menu" in what:
		main.menu(); await get_tree().create_timer(0.5).timeout; await snap("menu")
		if what.size() == 1: get_tree().quit(); return
		main._menu.queue_free(); main._menu = null
	G.new_game()
	await main.start()
	var p := main.player
	if "walk" in what: await walk(p)
	if "ui" in what: await uis()
	if "battle" in what: await bt("bridge", false)
	if "balance" in what: await balance()
	print("CHECK DONE"); get_tree().quit()

func hold(a: String, sec: float) -> void:
	Input.action_press(a, 1.0); await get_tree().create_timer(sec).timeout; Input.action_release(a)

func walk(p: Player) -> void:
	await snap("w0")
	var a := p.position; await hold("fwd", 1.2); print("foot moved ", a.distance_to(p.position))
	p.toggle_mount(); a = p.position; Input.action_press("sprint"); await hold("fwd", 1.6); print("horse moved ", a.distance_to(p.position), " mounted ", p.mounted)
	Input.action_press("fwd"); await get_tree().create_timer(0.5).timeout; p.yaw += 1.1; await snap("w1"); Input.action_release("fwd"); Input.action_release("sprint")
	p.yaw -= 1.1; p.toggle_mount()
	p.position = Vector3(-27, main.world.y(-27, 28) + 0.1, 29); p.yaw = 0.5; p.snap(); await get_tree().create_timer(0.3).timeout; print("near ", main._near.get("id", "-")); await snap("w2")
	# міст: пройти з півдня на північ
	p.position = Vector3(18, main.world.y(18, -4) + 0.2, -4); p.yaw = 0; p.snap(); await hold("fwd", 5.0); print("bridge z ", p.position.z, " y ", p.position.y); await snap("w3")

func uis() -> void:
	var s := main.screens
	s.talk("Маркіян", "Попільники стоять на Старому хуторі, тримають міст через Вільшу й саму заставу. Якщо їх не спинити, до снігу від Вільшанки лишиться сажа.", ["Я присягала боронити ці землі.", "Спершу скажи, чим заплатите."]); await snap("u0"); s.closed.emit(0); await get_tree().process_frame
	s.recruit(); await snap("u1"); s.closed.emit(0); await get_tree().process_frame
	G.hire("swords", 3); G.hire("archers", 5)
	s.army(); await snap("u2"); s.closed.emit(0); await get_tree().process_frame
	s.compare("fort"); await snap("u3"); s.closed.emit(0); await get_tree().process_frame
	s.level_up(); await snap("u4"); s.closed.emit(0); await get_tree().process_frame
	s.settings(); await snap("u5"); s.closed.emit(0); await get_tree().process_frame

func bt(id: String, _x: bool) -> void:
	G.s.army = [["militia", 10], ["swords", 6], ["archers", 8], ["wolves", 5], ["runists", 4]]; G.s.lead = 900
	main.battle = null
	var done := [false]
	var f := func(): var r = await main.fight(id); print("fight result ", r); done[0] = true
	f.call()
	await get_tree().create_timer(2.5).timeout
	var b := main.battle
	while not b.player_turn: await get_tree().process_frame
	Inp.pad = true; Inp.device_changed.emit(); await snap("b0")
	b.hud.open_book(); await snap("b1"); b.hud.close_book(); await get_tree().process_frame
	b.mode = "fire"; b.hud._snap_target(); b._aim(); await snap("b2"); b.confirm(); await get_tree().create_timer(0.8).timeout; await snap("b3")
	while b.busy: await get_tree().process_frame
	for i in 40:
		while not b.over and (not b.player_turn or b.busy): await get_tree().process_frame
		if b.over: break
		if b.can_shoot(b.cur): b.cursor = b.alive(1)[0].cell; b._aim(); print("shoot ", b.intent()); b.confirm(); await get_tree().create_timer(0.62).timeout; await snap("b4"); break
		var best := -1
		for e in b.alive(1):
			if b.melee_from(b.cur, e).size(): best = e.cell
		if best < 0:
			var m := 0
			for c in b.reach: if b.reach[c] == b.cur.ap: best = c
		b.cursor = best; b._aim(); print(b.cur.id, " ", b.intent()); b.confirm()
	b.auto = true; b.fast = 2.0
	while b.busy: await get_tree().process_frame
	if b.player_turn: b.do_guard()
	var t := 0
	while not done[0]:
		await get_tree().create_timer(4.0).timeout
		if t < 2 and main.battle: t += 1; await snap("b%d" % (4 + t))
		if main.battle: b.fast = 10.0

func balance() -> void:
	# кілька швидких боїв для грубої оцінки
	for sc in [["farm", [["militia", 10], ["archers", 5]], 1], ["bridge", [["militia", 10], ["archers", 6], ["swords", 3]], 2], ["fort", [["militia", 10], ["archers", 8], ["swords", 5], ["wolves", 4]], 3]]:
		G.new_game(); G.s.army = sc[1]; G.s.atk += sc[2]; G.s.mana_max += sc[2] * 2; G.s.spells.fire = 2
		var th := 0.0
		for e in Db.battles[sc[0]].enemies: th += Db.power(e[0], e[1])
		print(sc[0], " lead ", G.used_lead(), " mine ", int(G.power()), " theirs ", int(th), " ", Db.rating(G.power(), th)[0])
		for k in 3:
			var f := func(): return await main.fight(sc[0])
			main.call_deferred("set_meta", "x", 1)
			var h := get_tree().create_timer(0.02); h.timeout.connect(func(): if main.battle: main.battle.auto = true; main.battle.fast = 20.0)
			var r: Dictionary = await main.fight(sc[0]); print("   ", r)
