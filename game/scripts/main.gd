class_name Main extends Node3D
## Хід гри: меню, завантаження, мандрівка, бої, завдання.
var ui: CanvasLayer
var root: Control
var screens: Screens
var hud: Hud
var world: World
var player: Player
var battle: Battle
var _menu: Control
var _lock := false
var _near := {}
static var auto := ""      # службова перевірка

static func apply_window() -> void:
	if DisplayServer.get_name() == "headless" or auto != "": return
	DisplayServer.window_set_mode(DisplayServer.WINDOW_MODE_FULLSCREEN if G.cfg.full else DisplayServer.WINDOW_MODE_WINDOWED)

func _ready() -> void:
	for a in OS.get_cmdline_user_args():
		if a.begins_with("--check"): auto = a
	physics_interpolation_mode = Node.PHYSICS_INTERPOLATION_MODE_OFF
	get_tree().auto_accept_quit = false
	apply_window()
	ui = CanvasLayer.new(); add_child(ui)
	root = Control.new(); root.theme = UI.theme(); root.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT); root.mouse_filter = Control.MOUSE_FILTER_IGNORE; ui.add_child(root)
	screens = Screens.new(); screens.z_index = 50
	root.add_child(screens)
	if auto != "":
		var c = load("res://scripts/check.gd").new(); c.main = self; add_child(c); return
	menu()

func _notification(w: int) -> void:
	if w == NOTIFICATION_WM_CLOSE_REQUEST:
		if world and not battle: player.store(); G.save()
		get_tree().quit()

func menu() -> void:
	Snd.music("menu"); Input.mouse_mode = Input.MOUSE_MODE_VISIBLE
	_menu = Control.new(); _menu.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT); root.add_child(_menu); root.move_child(_menu, 0)
	_menu.add_child(_backdrop())
	var v := UI.vb(12); _menu.add_child(v)
	var t := UI.title("Попіл\nі Присяга", 88); t.add_theme_constant_override("line_spacing", -26); UI.outline(t, 14); v.add_child(t)
	var s := UI.label("Сьома застава згоріла. Присяга лишилась.", 24, UI.TEXT); UI.outline(s, 8); v.add_child(s)
	var sp := Control.new(); sp.custom_minimum_size.y = 18; v.add_child(sp)
	var bs := []
	if G.has_save(): bs.append(["Продовжити", func(): if G.load_game(): start()])
	bs.append(["Нова гра", func(): new_game()])
	bs.append(["Налаштування", func(): await screens.settings(); screens._focus(v)])
	bs.append(["Керування", func(): await screens.help(); screens._focus(v)])
	bs.append(["Вийти з гри", func(): get_tree().quit()])
	for b in bs:
		var x := UI.button(b[0], b[1], 330); x.size_flags_horizontal = Control.SIZE_SHRINK_BEGIN; v.add_child(x)
	v.set_anchors_and_offsets_preset(Control.PRESET_CENTER_LEFT, Control.PRESET_MODE_MINSIZE); v.grow_vertical = Control.GROW_DIRECTION_BOTH; v.offset_left = 84; v.offset_right = 600
	var ver := UI.label("Версія " + Db.VERSION, 20, UI.DIM); UI.outline(ver); _menu.add_child(ver)
	ver.set_anchors_and_offsets_preset(Control.PRESET_BOTTOM_RIGHT, Control.PRESET_MODE_MINSIZE, 18); ver.grow_horizontal = Control.GROW_DIRECTION_BEGIN; ver.grow_vertical = Control.GROW_DIRECTION_BEGIN
	screens._focus(v)

func _backdrop() -> Control:
	var c := Control.new(); c.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT); c.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var bg := TextureRect.new(); bg.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT); bg.expand_mode = TextureRect.EXPAND_IGNORE_SIZE; bg.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_COVERED
	if ResourceLoader.exists("res://assets/title.jpg"): bg.texture = load("res://assets/title.jpg")
	c.add_child(bg)
	var g := TextureRect.new(); g.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT); g.expand_mode = TextureRect.EXPAND_IGNORE_SIZE; g.stretch_mode = TextureRect.STRETCH_SCALE
	var gt := GradientTexture2D.new(); var gr := Gradient.new(); gr.colors = PackedColorArray([Color(0.03, 0.02, 0.03, 0.88), Color(0.03, 0.02, 0.03, 0.0)]); gr.offsets = PackedFloat32Array([0.05, 0.65]); gt.gradient = gr; g.texture = gt
	c.add_child(g)
	return c

func new_game() -> void:
	if G.has_save() and auto == "":
		var a := await screens.talk("Нова гра", "Попереднє збереження буде замінено під час наступного запису. Почати спочатку?", ["Почати", "Відступити"])
		if a != 0: screens._focus(_menu); return
	G.new_game(); start()

func start() -> void:
	if _menu: _menu.queue_free(); _menu = null
	var ld := Control.new(); ld.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT); root.add_child(ld); ld.add_child(_backdrop())
	var v := UI.vb(10); ld.add_child(v); var l := UI.title("Готую портрети", 28); UI.outline(l); v.add_child(l)
	var b := UI.bar(0, 1, Color(0.85, 0.5, 0.2), Vector2(520, 14)); v.add_child(b)
	v.set_anchors_and_offsets_preset(Control.PRESET_BOTTOM_LEFT, Control.PRESET_MODE_MINSIZE, 60); v.grow_vertical = Control.GROW_DIRECTION_BEGIN
	await get_tree().process_frame; await get_tree().process_frame
	await Faces.make(self)
	b.value = 0.12; l.text = "Креслю землю"
	await get_tree().process_frame; await get_tree().process_frame
	world = World.new(); add_child(world)
	await world.build(func(p: float, t: String): b.value = p; l.text = t; await get_tree().process_frame; await get_tree().process_frame)
	player = Player.new(); player.active = false; add_child(player); player.setup(world); player.cam.current = true
	screens.world = world; screens.player = player; screens.travel = travel
	hud = Hud.new(); root.add_child(hud); root.move_child(hud, 0); hud.setup(world, player)
	await get_tree().process_frame; await get_tree().process_frame
	ld.queue_free()
	Snd.music("map1")
	_pts = G.s.points
	_resume()
	if G.s.stage == 0 and G.s.time < 1.0:
		G.s.time = 1.0
		if auto == "": _intro()

func _intro() -> void:
	player.active = false
	await screens.talk(Db.HERO, "Три ночі тому згоріла Сьома застава. Я вивела жменьку людей. Решта лишилася там... і вранці підвелася з попелу.")
	await screens.talk(Db.HERO, "До Вільшанки кілька хвилин дорогою. Староста Маркіян має знати, що сюди сунуть попільники. Кінь поруч, біля воза.")
	_resume()

func _resume() -> void:
	if screens.busy() or battle: return
	player.active = true
	if auto == "": Input.mouse_mode = Input.MOUSE_MODE_CAPTURED

func _wrap(c: Callable) -> void:
	if _lock: return
	_lock = true; player.active = false; player.halt(); hud.prompt("")
	await c.call()
	_lock = false; _resume()

func _process(dt: float) -> void:
	if not world or not player or battle or _lock or not player.active: return
	G.s.time += dt
	# найближча взаємодія
	_near = {}
	var best := 99.0
	for u in world.uses:
		if u.id == "chest" and G.s.chest: continue
		var d: float = Vector2(u.pos.x - player.position.x, u.pos.z - player.position.z).length()
		if d < u.r + (1.0 if player.mounted else 0.0) and d < best: best = d; _near = u
	hud.prompt(_near.get("label", ""))
	# межа бою
	for id in world.sites:
		var s: Dictionary = world.sites[id]
		if s.live and Vector2(s.pos.x - player.position.x, s.pos.z - player.position.z).length() < s.r:
			_wrap(func(): await enter(id)); return

func _unhandled_input(e: InputEvent) -> void:
	if not player or battle or _lock or not player.active: return
	if e.is_action_pressed("use") and not _near.is_empty():
		var n := _near; _wrap(func(): await use(n))
	elif e.is_action_pressed("horse"): player.toggle_mount()
	elif e.is_action_pressed("army"): Snd.play("open", 0.6); _wrap(screens.army)
	elif e.is_action_pressed("map"): Snd.play("page", 0.8); _wrap(screens.map)
	elif e.is_action_pressed("talents"): Snd.play("open", 0.6); _wrap(screens.talents)
	elif e.is_action_pressed("pause"): _wrap(func(): await pause(true))

func pause(can_save: bool) -> void:
	while true:
		match await screens.pause(can_save):
			"save": player.store(); G.toast.emit("Гру збережено" if G.save() else "Не вдалося зберегти гру: перевір вільне місце"); return
			"settings": await screens.settings(); world.quality(); Snd.apply()
			"help": await screens.help()
			"menu":
				if can_save: player.store(); G.save()
				to_menu(); return
			_: return

func to_menu() -> void:
	get_tree().reload_current_scene.call_deferred()

func use(n: Dictionary) -> void:
	match n.id:
		"elder": await elder()
		"recruiter":
			if G.s.stage == 0: await screens.talk("Богдан Кремінь", "Капітанко! Живі... Люди готові стати під твій стяг. Лідерство рахуй на кожен загін: що сильніший воїн, то менше їх за тобою піде.")
			await screens.recruit()
			G.save_soft(player)
		"seller": await screens.talk("Оляна", ["Кажуть, під червоним деревом на заході заставники ховали скриню. Я б сама сходила, та хто яблука стерегтиме?", "Знайшла скриню? То ж казали правду!"][1 if G.s.chest else 0], ["Бувай"])
		"chest": await open_chest()
		"find": await find(n)
		"drill": await drill()
		"stone":
			if not n.k in G.s.stones:
				G.s.stones.append(n.k); world.light_stone(n.k); Snd.play("magic"); G.toast.emit("Камінь мандрів прокинувся: %s" % World.STONES[n.k][2]); G.save_soft(player)
			else: await screens.map()

func travel(k: int) -> void:
	var s: Array = World.STONES[k]
	if player.mounted: player.toggle_mount()
	player.position = Vector3(s[0] + 1.8, world.y(s[0] + 1.8, s[1] + 1.8) + 0.2, s[1] + 1.8)
	player.horse.position = Vector3(s[0] + 4.0, world.y(s[0] + 4.0, s[1] + 3.0), s[1] + 3.0)
	player.snap(); Snd.play("magic", 0.9); G.save_soft(player)

func find(n: Dictionary) -> void:
	world.take_find(n.k); G.s.found.append("f%d" % n.k)
	match n.kind:
		"sack":
			var g: int = 12 + (int(n.k) * 7) % 19; G.s.gold += g; Snd.play("coins", 0.8); G.toast.emit("Знайдено: %d золота" % g)
		"herb": G.s.herbs += 1; Snd.play("cloth", 0.7); G.toast.emit("Цілющі трави: +3 мани в наступному бою (є %d)" % G.s.herbs)
		"note":
			Snd.play("page"); var t: Array = Db.notes[G.s.notes.size() % Db.notes.size()]; G.s.notes.append(t[0])
			await screens.talk(t[0], t[1], ["Далі"]); G.toast.emit("Досвід +10"); G.add_xp(10); await spend()
		"page":
			G.s.pages += 1; Snd.play("page")
			if G.s.pages < 3: G.toast.emit("Сторінка закляття: %d із 3" % G.s.pages)
			else:
				var can := Db.spells.keys().filter(func(q): return G.s.spells[q] < 3)
				if can.is_empty(): G.s.pages = 0; G.s.gold += 60; G.toast.emit("Сторінки продано за 60 золота")
				else:
					var i := await screens.talk("Три сторінки складено", "Записів досить, щоб посилити одне закляття. Яке?", can.map(func(q): return "%s: рівень %s" % [Db.spells[q].name, "I".repeat(G.s.spells[q] + 1)]))
					if i >= 0: G.s.pages = 0; G.s.spells[can[i]] += 1; Snd.play("magic")
	G.changed.emit(); G.save_soft(player)

func spend() -> void:
	if G.s.points > _pts: await screens.level_up()
	_pts = G.s.points
var _pts := 0

func drill() -> void:
	var a := await screens.talk("Зоряна", "Хочеш спробувати стрій без крові? У дворі стоять опудала, а військо для вправ я дам своє.", ["До навчального двору", "Іншим разом"])
	if a != 0 or not await screens.compare("drill"): return
	player.store()
	var r: Dictionary = await fight("drill")
	if not r.win: await screens.talk("Зоряна", "Опудала перемогли. Нікому не скажу. Спробуй ще.", ["Далі"]); return
	if "drill" in G.s.found: await screens.talk("Зоряна", "Рука твердішає. Приходь, коли схочеш.", ["Бувай"]); return
	G.s.found.append("drill"); G.s.gold += 60; G.add_xp(30)
	await screens.talk("Зоряна", "Добре! Тримай 60 золота і пораду: ховай стрільців за перешкодами, а ворожих виманюй на відкрите.", ["Далі"])
	await spend(); G.save_soft(player)
func open_chest() -> void:
	Snd.play("chest", 0.9); world.open_chest(); G.s.chest = true
	await get_tree().create_timer(0.9).timeout
	Snd.play("coins")
	G.s.gold += 300; G.s.spells.fire = maxi(G.s.spells.fire, 2); G.changed.emit()
	await screens.talk("Скриня заставників", "300 золота і сувій. Закляття «Вогняна стріла» тепер рівня II.", ["Далі"])
	G.save_soft(player)

func elder() -> void:
	match int(G.s.stage):
		0:
			await screens.talk("Маркіян", "Ярино? Ми бачили заграву над заставою і вже оплакали вас усіх.")
			var a := await screens.talk("Маркіян", "Попільники стоять на Старому хуторі, тримають міст через Вільшу й саму заставу. Якщо їх не спинити, до снігу від Вільшанки лишиться сажа.", ["Я присягала боронити ці землі.", "Спершу скажи, чим заплатите."])
			if a == 0: await screens.talk("Маркіян", "Тоді бери людей у Богдана Кременя, він на майдані біля стійки зі зброєю. Почни з хутора на сході, там їх найменше.")
			else: await screens.talk("Маркіян", "Громада дасть усе, що має. Богдан Кремінь на майдані збирає охочих. Ось сотня наперед. Почни з хутора на сході."); G.s.gold += 100
			G.s.stage = 1; G.toast.emit("Нове завдання: Присяга на попелі"); Snd.play("page"); G.changed.emit()
		1, 2: await screens.talk("Маркіян", "Хутір на сході, міст на півночі, а за ним застава. Повертайся живою, капітанко.", ["Бувай"])
		3:
			await screens.talk("Маркіян", "Дим над заставою розвіявся. Ти зробила те, на що ми вже й не сподівалися.")
			var a := await screens.talk("Маркіян", "Громада хоче, щоб ти склала присягу знову, на попелі застави, перед усіма. Або бери скарбницю й лишайся вільною. Що скажеш?", ["Скласти присягу (шлях Порядку)", "Взяти скарбницю, 400 золота (шлях Анархії)"])
			if a == 0:
				G.s.choice = "order"; G.s.paths.order += 1; G.s.lead += 20
				await screens.talk("Маркіян", "Чуєте, люди? Сьома застава стоїть! Лідерство +20.")
			else:
				G.s.choice = "anarchy"; G.s.paths.anarchy += 1; G.s.gold += 400
				await screens.talk("Маркіян", "Чесно. Вільна капітанка теж краще, ніж жодної.")
			G.s.stage = 4; Snd.play("ok"); G.changed.emit(); G.save_soft(player)
			await screens.talk("Кінець першої частини", "Дякую за гру! Це версія %s, далі буде більше земель, ворогів і таємниць. Можна й далі мандрувати Вільшанкою." % Db.VERSION)
		_: await screens.talk("Маркіян", "Вільшанка спить спокійно. Завдяки тобі." if G.s.choice == "order" else "Скарбниця порожня, зате двері цілі. Дякую, капітанко.", ["Бувай"])

func enter(id: String) -> void:
	var s: Dictionary = world.sites[id]
	if not await screens.compare(id):
		var o: Vector3 = player.position - s.pos; o.y = 0
		var p: Vector3 = s.pos + o.normalized() * (s.r + 2.5)
		if id == "bridge" and p.z > -31.0 and absf(p.x - 18.0) < 9.0: p = Vector3(18, 1.7, -27.0)
		else: p.y = world.y(p.x, p.z) + 0.2
		player.position = p; player.snap(); return
	player.store()
	while true:
		var r: Dictionary = await fight(id)
		if r.win:
			await won(id, r); return
		G.s.gold += 100; G.add_xp(40)
		var again := await screens.result(false, Db.battles[id], [], 0)
		await spend(); G.save_soft(player)
		if again == 0:
			var o: Vector3 = player.position - s.pos; o.y = 0
			var p: Vector3 = s.pos + o.normalized() * (s.r + 3.0)
			if id == "bridge" and p.z > -31.0 and absf(p.x - 18.0) < 9.0: p = Vector3(18, 1.7, -27.0)
			else: p.y = world.y(p.x, p.z) + 0.2
			player.position = p; player.snap(); return

func fight(id: String) -> Dictionary:
	if player.mounted: player.toggle_mount()
	hud.visible = false; player.visible = false; player.horse.visible = false; world.sites[id].node.visible = false
	battle = Battle.new(); add_child(battle)
	Snd.music("battle2" if id == "fort" else "battle1")
	battle.start(world, id, root, self)
	var r: Dictionary = await battle.finished
	battle.queue_free(); battle = null
	player.cam.current = true; hud.visible = true; player.visible = true; player.horse.visible = true; world.sites[id].node.visible = true
	Snd.music("map1")
	return r

func won(id: String, r: Dictionary) -> void:
	var b: Dictionary = Db.battles[id]
	var lost := []; var army := []
	for i in G.s.army.size():
		var a: Array = G.s.army[i]
		var left: int = r.left.get(i, 0)
		if left < a[1]: lost.append([a[0], a[1] - left])
		if left > 0: army.append([a[0], left])
	if army.is_empty(): army = [["reapers", 5]]
	G.s.army = army
	var gold: int = int(b.gold * (1.25 if G.has("a1") else 1.0))
	G.s.gold += gold; G.s.won.append(id); world.clear_site(id)
	for k in G.s.stock: G.s.stock[k] += {reapers = 8, slingers = 6, foxes = 5, healers = 3, militia = 6, swords = 3, archers = 4, wolves = 3, runists = 2}[k]
	Snd.play("ok")
	await screens.result(true, b, lost, gold)
	G.add_xp(b.xp)
	await spend()
	if G.s.won.size() >= 3 and G.s.stage in [1, 2]:
		G.s.stage = 3; G.toast.emit("Попільників розбито. Повернися до старости Маркіяна")
	elif G.s.stage == 2: G.toast.emit("Місце вільне: %d із 3" % G.s.won.size())
	G.changed.emit(); G.save_soft(player)
