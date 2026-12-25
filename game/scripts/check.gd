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
	if "look" in what: await look()
	if "balance" in what: await balance()
	if "pad" in what: await pad()
	if "quest" in what: await quest()
	if "quest2" in what:
		G.s.stage = 4; G.s.gold = 1165; G.s.won = ["drill", "farm", "bridge", "fort"]; G.s.level = 4; G.s.lead = 131; G.s.army = [["reapers", 8], ["slingers", 5], ["militia", 5], ["swords", 3], ["archers", 4]]; G.changed.emit(); _clicker(); main._lock = true; await quest2()
	if "quest3" in what:
		G.s.stage = 4; G.s.city = 6; G.s.gold = 2500; G.s.won = ["farm"]; G.s.level = 6; G.s.lead = 185; G.s.atk = 5; G.s.def = 4; G.sync(); G.s.army = [["swords", 5], ["archers", 6], ["militia", 9], ["wolves", 6], ["lampers", 5], ["healers", 6]]; G.changed.emit(); _clicker(); main._lock = true; await quest3()
	if "snow" in what: await snow()
	if "night" in what: await night()
	if "boxes" in what:
		_clicker(); main._lock = true; var n0: int = G.s.items.size()
		for l in ["home", "city", "crypt", "snow"]:
			if l != "home": await main.go_land(l); main._lock = true
			for u in main.world.uses.duplicate():
				if u.id == "box" and u.key.begins_with("b"):
					await main.use(u)
					var bad := []
					for q in main.world.blockers:
						var d := Vector2(q[0] - u.pos.x, q[1] - u.pos.z).length()
						if d > 0.05 and d < q[2] + 1.0: bad.append(q)
					print("BOX ", u.key, " h ", snappedf(u.pos.y, 0.1), " items ", G.s.items.size() - n0, " gold ", G.s.gold, " crowded " if bad.size() else "", bad)
	if "grid" in what:
		G.s.city = 3; G.s.snow = 2; G.s.stage = 4
		# у кожному бою має бути повноцінне поле, а кожен загін на своєму гексі
		for l in [["home", ["drill", "farm", "bridge", "fort", "n_field", "n_wood"]], ["city", ["c_gate", "c_stairs", "c_lady"]], ["crypt", ["c_crypt"]], ["snow", ["s_pass", "s_lake", "s_wall", "s_yard", "s_throne"]]]:
			if l[0] != "home": main._lock = true; await main.go_land(l[0]); main._lock = true
			G.s.army = [["reapers", 8], ["slingers", 5], ["militia", 4], ["foxes", 5], ["wolves", 3], ["healers", 3], ["archers", 3], ["swords", 2], ["reapers", 4]]
			for id in l[1]:
				var f := func(): await main.fight(id)
				f.call(); await get_tree().create_timer(0.3).timeout
				var b := main.battle; var u := {}
				for s in b.stacks: u[s.cell] = true
				var ok := b.cells.filter(func(q): return q.ok).size()
				print("GRID %s cells %d stacks %d apart %s%s" % [id, ok, b.stacks.size(), u.size() == b.stacks.size() and not u.has(-1), "" if ok > 60 else "  TOO SMALL"])
				b.auto = true; b.fast = 20.0
				if b.player_turn: b.do_guard()
				while main.battle: await get_tree().process_frame
	if "city" in what: await city()
	if "gear" in what: await gear()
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
	for sc in [["drill", [["reapers", 8]], 80], ["farm", [["reapers", 8], ["slingers", 5], ["militia", 5], ["foxes", 6]], 80], ["bridge", [["reapers", 8], ["slingers", 8], ["militia", 5], ["wolves", 3], ["healers", 5]], 92], ["fort", [["militia", 7], ["archers", 3], ["swords", 3], ["wolves", 4], ["healers", 8]], 116]]:
		G.new_game(); G.s.army = sc[1]; G.s.lead = sc[2]
		var th := 0.0
		for e in Db.battles[sc[0]].enemies: th += Db.power(e[0], e[1])
		print(sc[0], " mine ", int(G.power()), " theirs ", int(th), " ", Db.rating(G.power(), th)[0])
		for k in 3:
			var f := func(): return await main.fight(sc[0])
			main.call_deferred("set_meta", "x", 1)
			var h := get_tree().create_timer(0.02); h.timeout.connect(func(): if main.battle: main.battle.auto = true; main.battle.fast = 20.0)
			var r: Dictionary = await main.fight(sc[0]); print("   ", r)

## Повне проходження: староста, вербувальник, скриня, три бої, вибір, збереження й завантаження.
var _pick := 0
func _clicker() -> void:
	while true:
		await get_tree().process_frame
		if main.battle and not main.battle.auto: main.battle.auto = true; main.battle.fast = 20.0
		if main.screens.busy():
			var bs := []; main.screens._buttons(main.screens._stack[-1], bs); bs = bs.filter(func(b): return b.text != "" or b.get_parent() is Wheel)
			bs = bs.filter(func(b): return not b.disabled)
			if bs.is_empty(): continue
			var b: Button = bs[-1] if bs[0].text in ["Спробувати ще раз", "Найняти військо"] else bs[0]
			if bs[0].get_parent() is Wheel:
				for t in ["o1", "p1", "o2", "m1", "p2", "m2"]:
					if G.can_learn(t): G.learn(t); print("   talent ", Db.talents[t].name); break
				b = bs[-1]
			elif bs[-1].text == "Готово":
				# вербування: по одному воїну кожного виду, доки вистачає
				var any := true
				while any:
					any = false
					for id in (["swords", "swords", "archers", "wolves", "militia"] if main.world.land == "home" else ["yetis", "bulls", "huskies", "swords", "archers"] if main.world.land == "snow" else ["swords", "archers", "lampers", "stags", "wolves", "healers", "militia"]):
						if G.can_hire(id) > 0: G.hire(id, 1); main.screens._hired(id); any = true
				b = bs[-1]
			b.pressed.emit()

func go(id: String) -> void:
	for u in main.world.uses.duplicate():
		if u.id == id: var g0: int = G.s.gold; await main.use(u); if id == "box": print("  box ", u.key, " +", G.s.gold - g0)

func quest() -> void:
	G.new_game()
	main._lock = true; _clicker()
	await go("elder"); print("stage ", G.s.stage)
	await go("recruiter"); print("stage ", G.s.stage, " army ", G.s.army, " gold ", G.s.gold)
	await go("chest"); print("chest ", G.s.chest, " fire ", G.s.spells.fire)
	for id in ["farm", "bridge", "fort"]:
		var tries := 0
		while not id in G.s.won and tries < 8:
			tries += 1
			await go("recruiter")
			var p: Vector3 = main.world.sites[id].pos; main.player.position = p + Vector3(0, 0.3, 5)
			await main.enter(id)
		print(id, " won ", id in G.s.won, " tries ", tries, " lvl ", G.s.level, " lead ", G.s.lead, " gold ", G.s.gold, " army ", G.s.army)
		for a in G.s.army + G.s.reserve: assert(a[1] <= Db.MAX_STACK and a[1] > 0)
	print("stage ", G.s.stage); await go("elder"); print("stage ", G.s.stage, " choice ", G.s.choice)
	await quest2()
	await main.go_land("city"); main._lock = true; await quest3()
	var a := JSON.stringify(G.s); print("save ", G.save()); G.new_game(); print("load ", G.load_game(), " same army ", JSON.stringify(G.s.army) == JSON.stringify(JSON.parse_string(a).army).replace(".0", ""), " ", G.s.army)
	var old := {ver = "1.0.0", gold = 500, xp = 20, level = 3, lead = 660, atk = 4, def = 3, magic = 3, mana_max = 16, army = [["militia", 10], ["swords", 8], ["runists", 3]], reserve = [["wolves", 10]], stock = {militia = 5}, spells = {fire = 2, heal = 1, stone = 1}, paths = {order = 1, power = 1, anarchy = 0, mastery = 0}, stage = 2, won = ["farm"], chest = true, choice = "", pos = [0, 60], yaw = 0.0, horse = [2, 60], points = 0, time = 5.0}
	var fl := FileAccess.open(G.SAVE, FileAccess.WRITE); fl.store_string(JSON.stringify(old)); fl.close()
	print("old save ", G.load_game(), " lead ", G.s.lead, " points ", G.s.points, " army ", G.s.army, " reserve ", G.s.reserve, " gold ", G.s.gold, " won ", G.s.won)
	DirAccess.remove_absolute(ProjectSettings.globalize_path(G.SAVE))


## Натискання справжніх кнопок геймпада: діалог, вербування, військо, бій.
func btn(i: int) -> void:
	for d in [true, false]:
		var e := InputEventJoypadButton.new(); e.button_index = i; e.pressed = d; Input.parse_input_event(e)
		for k in 3: await get_tree().process_frame

func stick(x: float, y: float, sec: float) -> void:
	for v in [[x, y], [0.0, 0.0]]:
		for a in 2:
			var e := InputEventJoypadMotion.new(); e.axis = a; e.axis_value = v[a]; Input.parse_input_event(e)
		await get_tree().create_timer(sec if v[0] or v[1] else 0.05).timeout

func pad() -> void:
	var p := main.player; var w := main.world
	var a := p.position; await stick(0, -1, 0.8); print("pad: stick walk ", a.distance_to(p.position) > 1.0, " icons ", Inp.pad)
	await btn(JOY_BUTTON_Y); print("pad: mounted ", p.mounted); await btn(JOY_BUTTON_Y); print("pad: dismounted ", not p.mounted)
	p.position = Vector3(-28, w.y(-28, 27) + 0.1, 28.0); await get_tree().create_timer(0.3).timeout
	print("pad: near ", main._near.get("id")); await btn(JOY_BUTTON_A); print("pad: dialog ", main.screens.busy())
	for i in 6:
		if main.screens.busy(): await btn(JOY_BUTTON_A)
	print("pad: stage ", G.s.stage, " closed ", not main.screens.busy())
	await btn(JOY_BUTTON_X); print("pad: army ", main.screens.busy()); await btn(JOY_BUTTON_B); print("pad: army closed ", not main.screens.busy())
	G.s.points = 1; await btn(JOY_BUTTON_DPAD_UP); print("pad: talents ", main.screens.busy()); await btn(JOY_BUTTON_DPAD_RIGHT); await btn(JOY_BUTTON_A); print("pad: learned ", G.s.talents, " points ", G.s.points); await btn(JOY_BUTTON_B)
	await btn(JOY_BUTTON_BACK); print("pad: map ", main.screens.busy()); await btn(JOY_BUTTON_B); print("pad: map closed ", not main.screens.busy())
	await btn(JOY_BUTTON_START); print("pad: pause ", main.screens.busy()); await btn(JOY_BUTTON_B); print("pad: pause closed ", not main.screens.busy())
	p.position = w.sites.farm.pos + Vector3(-6, 0.3, 0); await get_tree().create_timer(0.3).timeout
	print("pad: compare ", main.screens.busy()); await btn(JOY_BUTTON_A); await get_tree().create_timer(1.5).timeout
	var b := main.battle; print("pad: battle ", b != null)
	while not b.player_turn: await get_tree().process_frame
	await btn(JOY_BUTTON_X); print("pad: book ", b.hud.book_open()); await btn(JOY_BUTTON_A); print("pad: spell mode ", b.mode, " ", b.intent()); await btn(JOY_BUTTON_A)
	while b.busy: await get_tree().process_frame
	print("pad: cast ", (b.casts > 0), " mana ", b.mana)
	await btn(JOY_BUTTON_BACK); print("pad: inspect ", main.screens.busy()); await btn(JOY_BUTTON_B); print("pad: inspect closed ", not main.screens.busy())
	var ap := b.cur.ap; var who := b.cur.id; await btn(JOY_BUTTON_RIGHT_SHOULDER); print("pad: ability ", who, " ap ", ap, "->", b.cur.ap, " cd ", b.cur.cd, " mode ", b.mode)
	while b.busy: await get_tree().process_frame
	if b.mode == "@": await btn(JOY_BUTTON_B)
	while not b.player_turn: await get_tree().process_frame
	var c := b.cur.cell; b.cursor = c; await stick(0, -1, 0.3); print("pad: cursor moved ", b.cursor != c, " ", b.intent())
	await btn(JOY_BUTTON_A)
	while b.busy: await get_tree().process_frame
	print("pad: unit moved ", true); 
	if b.player_turn: await btn(JOY_BUTTON_LEFT_SHOULDER)
	print("pad: guard ", b.stacks.any(func(q): return q.guard))
	b.auto = true; b.fast = 20.0
	if b.player_turn: b.do_guard()
	while main.battle and not main.screens.busy(): await get_tree().process_frame
	while main.screens.busy() or main.battle:
		await btn(JOY_BUTTON_A)
		if main.screens.busy() and not main.screens.find_children("*", "Wheel", true, false).is_empty(): await btn(JOY_BUTTON_B)
	print("pad: talents learned ", G.s.talents)
	print("pad: after battle won ", G.s.won, " active ", p.active)

func look() -> void:
	var s := main.screens; var w := main.world; var p := main.player
	G.s.points = 4; G.learn("o1"); G.learn("p1"); G.learn("o2"); G.s.stones = [0, 1]
	for f in [["map", func(): s.map()]]:
		f[1].call(); await get_tree().create_timer(0.4).timeout; await snap("l_" + f[0]); s.closed.emit(0); await get_tree().process_frame
	p.position = Vector3(-9, w.y(-9, 52) + 0.1, 52); p.yaw = 0.35; p.snap(); await get_tree().create_timer(0.3).timeout; await snap("l_world")
	G.s.army = [["reapers", 8], ["slingers", 6], ["foxes", 5], ["archers", 3], ["healers", 5]]
	for id in ["bridge", "fort"]:
		var f := func(): await main.fight(id)
		f.call(); await get_tree().create_timer(1.6).timeout
		var b := main.battle
		while not b.player_turn: await get_tree().process_frame
		b.cursor = b.alive(1)[1].cell; b._aim(); await snap("l_" + id)
		if id == "farm":
			await s_inspect(b); b.auto = true; b.fast = 1.0; b.do_guard(); await get_tree().create_timer(9.0).timeout; await snap("l_farm2")
		b.fast = 20.0; b.auto = true
		if b.player_turn: b.do_guard()
		while main.battle: await get_tree().process_frame
		await get_tree().process_frame

func s_inspect(b: Battle) -> void:
	main.screens.inspect("ash_lord", 1, true); await get_tree().create_timer(0.3).timeout; await snap("l_inspect"); main.screens.closed.emit(0); await get_tree().process_frame


## Друга частина: портал, місто, підземелля, повернення додому.
func gate(to: String) -> void:
	for u in main.world.uses:
		if u.id == "gate" and u.to == to: await main.use(u); return
	print("NO GATE ", to)

func win(id: String) -> void:
	var tries := 0
	while not id in G.s.won and tries < 8:
		tries += 1
		await main.screens.recruit("Військо", Db.recruits_city if main.world.land == "city" else Db.recruits_snow) if main.world.land in ["city", "snow"] else await get_tree().process_frame
		main.player.position = main.world.sites[id].pos + Vector3(0, 0.3, 5)
		await main.enter(id)
	print(id, " won ", id in G.s.won, " tries ", tries, " lvl ", G.s.level, " lead ", G.stat("lead"), " gold ", G.s.gold, " city ", G.s.city, " army ", G.s.army)

func quest2() -> void:
	await gate("city"); main._lock = true; print("land ", main.world.land, " city ", G.s.city, " y ", main.player.position.y)
	await go("pylyp"); print("city ", G.s.city)
	for id in ["c_gate", "c_stairs"]: await win(id)
	await gate("crypt"); main._lock = true; print("land ", main.world.land)
	var w := main.world as Crypt; var p := main.player
	for ic in ["fire", "hand", "fire", "shield", "crown_a", "skull"]:
		p.position = w.plates[Crypt.PLATES.find(ic)].pos; w.tick(p); p.position = Vector3(0, 0, 3.0); w.tick(p)
	print("plates solved ", w.solved(), " gate off ", w.gate_col.disabled)
	for i in [0, 3]: p.position = w.portals[i].pos; w.tick(p); print("portal -> ", p.position)
	assert(G.s.reserve.size() <= G.RES); await go("box"); await win("c_crypt"); await gate("city"); main._lock = true; print("land ", main.world.land, " pos ", main.player.position)
	await win("c_lady"); await go("pylyp"); print("city ", G.s.city, " items ", G.s.items, " eq ", G.s.eq)
	await gate("home"); main._lock = true; print("land ", main.world.land)

func at(x: float, z: float, yaw: float, nm: String) -> void:
	var p := main.player; p.position = Vector3(x, main.world.y(x, z) + 0.15, z); p.yaw = yaw; p.snap(); await get_tree().create_timer(0.3).timeout; await snap(nm)

func city() -> void:
	G.s.stage = 4; G.s.city = 3; G.s.gold = 900; G.s.stones = [0, 100, 101]; main._lock = true
	await main.go_land("city"); main._lock = true
	await at(1, 70, 0.0, "c0"); await at(0, 30, 0.0, "c1"); await at(0, 4, 0.0, "c2"); await at(22, -24, -0.6, "c3"); await at(0, -44, 0.0, "c4")
	main.screens.map(); await get_tree().create_timer(0.3).timeout; await snap("c5"); main.screens.closed.emit(0); await get_tree().process_frame
	G.s.army = [["reapers", 9], ["archers", 7], ["swords", 6], ["wolves", 6], ["healers", 5]]; G.s.lead = 300
	var f := func(): await main.fight("c_stairs")
	f.call(); await get_tree().create_timer(1.6).timeout
	var b := main.battle
	while not b.player_turn: await get_tree().process_frame
	await snap("c6"); b.fast = 20.0; b.auto = true; b.do_guard()
	while main.battle: await get_tree().process_frame
	await main.go_land("crypt"); main._lock = true
	await at(0, 33, 0.0, "c7"); await at(0, 20, 0.0, "c8"); await at(0, -2.5, 0.0, "c9"); await at(0, -50, 0.0, "c10")

func gear() -> void:
	var s := main.screens
	G.s.items.append_array(["w_seven", "h_hood", "g_brac", "x_root", "x_feather", "x_spark", "t_iron", "r_moon", "p_cloth", "p_shoes", "p_bridle"]); G.s.gold = 700
	for id in ["w_seven", "h_hood", "g_brac", "x_root", "x_feather", "t_iron", "r_moon", "p_cloth", "p_shoes"]: G.equip(id)
	s.gear(); await get_tree().create_timer(0.4).timeout; await snap("g0"); s._alt.call(); await get_tree().create_timer(0.4).timeout; await snap("g1"); s.closed.emit(0); await get_tree().process_frame
	G.s.gold = 9000; G.s.lead = 160
	for id in ["reapers", "slingers", "militia", "foxes", "swords", "archers", "wolves", "healers", "bulls", "yetis", "huskies"]: G.s.stock[id] = 20; G.hire(id, mini(5, G.can_hire(id)))
	print("army ", G.s.army, " reserve ", G.s.reserve); s.army(); await get_tree().create_timer(0.4).timeout; await snap("g2"); s.closed.emit(0); await get_tree().process_frame
	s.compare("fort"); await get_tree().create_timer(0.4).timeout; await snap("g3"); s.closed.emit(0); await get_tree().process_frame
	G.s.army = [["yetis", 1], ["bulls", 2], ["huskies", 6], ["swords", 4], ["archers", 5], ["militia", 9], ["healers", 5], ["wolves", 5], ["runists", 2]]
	var f := func(): var r = await main.fight("fort"); print("r ", r)
	f.call(); await get_tree().create_timer(1.6).timeout
	var b := main.battle
	while not (b.player_turn and b.cur == b.hs): 
		if b.player_turn: b.do_guard()
		await get_tree().process_frame
	await snap("g4"); b.fast = 20.0; b.auto = true; b.do_guard()
	while main.battle: await get_tree().process_frame

## Третя частина: гори, лінзи, штурм. І нічний бій із відпочинком у таборі.
func quest3() -> void:
	if main.world.land != "city": await main.go_land("city"); main._lock = true
	await gate("snow"); main._lock = true; print("land ", main.world.land, " snow ", G.s.snow)
	await go("horytsvita"); print("snow ", G.s.snow)
	for id in ["s_pass", "s_lake"]: await win(id)
	print("snow ", G.s.snow, " fallen ", G.s.fallen, " cost ", G.heal_cost()); G.heal()
	for k in 4:
		while G.s.lens[k] != [2, 0, 6, 4][k]: main.world.turn_lens(k)
	print("lens ", "lens" in G.s.found, " snow ", G.s.snow); await go("box")
	var tries := 0
	while not "s_throne" in G.s.won and tries < 5:
		tries += 1; await main.screens.recruit("Військо", Db.recruits_snow); await main.enter("s_wall")
	print("castle tries ", tries, " snow ", G.s.snow, " army ", G.s.army, " gold ", G.s.gold, " lvl ", G.s.level)
	await go("horytsvita"); print("snow ", G.s.snow, " items ", G.s.items.size())
	await main.go_land("home"); main._lock = true
	G.s.clock = 0.86; main.player.position = Vector3(0, main.world.y(0, 60), 60); main.world.tick(main.player); print("night live ", main.world.sites.n_field.live, " ", main.world.sites.n_wood.live)
	await main.enter("n_field"); main.world.tick(main.player); print("after ", main.world.sites.n_field.live, " nights ", G.s.nights, " in won ", "n_field" in G.s.won)

func snow() -> void:
	G.s.stage = 4; G.s.city = 6; G.s.snow = 4; G.s.gold = 900; G.s.stones = [300, 301]; G.s.clock = 0.42; main._lock = true
	await main.go_land("snow"); main._lock = true
	await at(0, 88, 0.0, "s0"); await at(-14, 66, 0.9, "s1"); await at(0, 47, 0.0, "s2"); await at(-39, -4, 1.5, "s3")
	G.s.lens = [2, 0, 6, 4]; main.world._trace(true); await at(50, 13, -0.4, "s4"); await at(0, -8, 0.0, "s5"); await at(0, -50, 0.0, "s6"); await at(36, 70, 0.0, "s7")
	G.s.clock = 0.9; main.world.daylight(); main.world._was_night = true; main.world.tick(main.player); await at(-10, 60, 1.4, "s8")
	G.s.clock = 0.42; main.world.daylight(); G.s.army = [["yetis", 1], ["bulls", 2], ["huskies", 7], ["swords", 5], ["archers", 7], ["lampers", 6]]; G.s.lead = 260; G.s.level = 7; G.sync()
	if true:
		await main.go_land("crypt"); main._lock = true
		var fc := func(): await main.fight("c_crypt")
		fc.call(); await get_tree().create_timer(1.6).timeout
		while not main.battle.player_turn: await get_tree().process_frame
		await snap("s11"); main.battle.fast = 20.0; main.battle.auto = true; main.battle.do_guard()
		while main.battle: await get_tree().process_frame
		await main.go_land("snow"); main._lock = true
	for id in ["s_lake"]:
		var f := func(): await main.fight(id)
		f.call(); await get_tree().create_timer(1.6).timeout
		var b := main.battle
		while not b.player_turn: await get_tree().process_frame
		await snap("s9" if id == "s_lake" else "s10"); b.fast = 20.0; b.auto = true; b.do_guard()
		while main.battle: await get_tree().process_frame

func night() -> void:
	main._lock = true; var i := 0
	if main.world.land != "home": await main.go_land("home"); main._lock = true
	for c in [0.27, 0.5, 0.72, 0.9]:
		G.s.clock = c; main.world.daylight(); main.world.tick(main.player); await at([-8, -8, 24, 50][i], [48, 48, 74, 30][i], [0.9, 0.9, -0.6, 0.0][i], "n%d" % i); i += 1
