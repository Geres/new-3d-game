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
	await _load_land(true)
	if G.s.stage == 0 and G.s.time < 1.0:
		G.s.time = 1.0
		if auto == "": _intro()

## Завантажує землю G.s.land. Попередня звільняється.
func _load_land(first := false) -> void:
	_lock = true
	if player: player.active = false
	var ld := Control.new(); ld.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT); root.add_child(ld); ld.add_child(_backdrop())
	var v := UI.vb(10); ld.add_child(v); var l := UI.title("Готую портрети" if first else "Дорога між землями", 28); UI.outline(l); v.add_child(l)
	var b := UI.bar(0, 1, Color(0.85, 0.5, 0.2), Vector2(520, 14)); v.add_child(b)
	v.set_anchors_and_offsets_preset(Control.PRESET_BOTTOM_LEFT, Control.PRESET_MODE_MINSIZE, 60); v.grow_vertical = Control.GROW_DIRECTION_BEGIN
	await get_tree().process_frame; await get_tree().process_frame
	if hud: hud.queue_free(); hud = null
	if player: player.queue_free(); player = null
	if world: world.queue_free(); world = null
	await get_tree().process_frame
	if first: await Faces.make(self)
	b.value = 0.12; l.text = "Креслю землю"
	await get_tree().process_frame; await get_tree().process_frame
	world = City.new() if G.s.land == "city" else Snow.new() if G.s.land == "snow" else (Crypt.new() if G.s.land == "crypt" else World.new()); add_child(world)
	await world.build(func(p: float, t: String): b.value = p; l.text = t; await get_tree().process_frame; await get_tree().process_frame)
	player = Player.new(); player.active = false; add_child(player); player.setup(world); player.cam.current = true
	screens.world = world; screens.player = player; screens.travel = travel
	hud = Hud.new(); root.add_child(hud); root.move_child(hud, 0); hud.setup(world, player)
	await get_tree().process_frame; await get_tree().process_frame
	ld.queue_free()
	Snd.music(world.music)
	_pts = G.s.points; _near = {}
	if not G.dressed.is_connected(_redress): G.dressed.connect(_redress)
	_lock = false; _resume()
	if not first: G.toast.emit(world.title)

func _redress() -> void:
	if player: player.redress()
	await Faces.make(self, "hero")

const SPAWNS := {home = [-22.0, -92.5, 0.0], city = [1.0, 73.0, 0.0], crypt = [0.0, 31.0, 0.0], snow = [0.0, 92.0, 0.0]}
func go_land(to: String, from := "") -> void:
	Snd.play("magic", 0.9)
	var sp: Array = SPAWNS[to]
	if to == "city" and from == "crypt": sp = [30.0, -28.0, PI]
	if to == "city" and from == "snow": sp = [10.0, -69.0, PI]
	G.s.land = to; G.s.pos = [sp[0], sp[1]]; G.s.yaw = sp[2]; G.s.horse = [sp[0] + 3.0, sp[1] - 1.0]
	await _load_land()
	if to == "city" and G.s.city == 0:
		G.s.city = 1; G.changed.emit()
		_lock = true; player.active = false
		await screens.talk(Db.HERO, "Туман такий густий, що чути, як він дихає. І десь угорі горить один ліхтар. Отже, хтось живий.")
		_lock = false; _resume()
	if to == "snow" and G.s.snow == 0:
		G.s.snow = 1; G.changed.emit()
		_lock = true; player.active = false
		await screens.talk(Db.HERO, "Холод такий чистий, що дзвенить. Унизу дим із коминів, а вгорі замок, якого в жодній мапі немає. Почну з диму.")
		_lock = false; _resume()
	G.save_soft(player)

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
		if (u.id == "chest" and G.s.chest) or (u.id == "box" and u.key in G.s.found) or (u.id == "gate" and u.to == "city" and world.land == "home" and G.s.stage < 4) or (u.id == "gate" and u.to == "snow" and G.s.city < 6) or (u.get("need", "") != "" and not u.need in G.s.found): continue
		var d: float = Vector2(u.pos.x - player.position.x, u.pos.z - player.position.z).length()
		if d < u.r + (1.0 if player.mounted else 0.0) and d < best: best = d; _near = u
	hud.prompt(_near.get("label", ""))
	world.tick(player)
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
	elif e.is_action_pressed("gear"): Snd.play("cloth", 0.7); _wrap(screens.gear)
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
		"seller":
			await screens.talk("Оляна", ["Кажуть, під червоним деревом на заході заставники ховали скриню. А доки не знайшла, глянь, що є в мене.", "Знайшла скриню? То ж казали правду! Ось крам, вибирай."][1 if G.s.chest else 0], ["Показуй"])
			await screens.shop("Оляна", "olana"); G.save_soft(player)
		"pylyp": await pylyp()
		"horytsvita": await horytsvita()
		"camp": await camp()
		"lens": world.turn_lens(n.k); G.save_soft(player)
		"gate":
			if n.to == "crypt" and G.s.city < 3: await screens.talk(Db.HERO, "Двері під каплицею тримає туман. Спершу треба звільнити браму й сходи.", ["Далі"]); return
			await go_land(n.to, world.land)
		"sign": Snd.play("page"); await screens.talk(n.title, n.text, ["Далі"])
		"box":
			Snd.play("chest", 0.9); world.open_chest(false, n.get("node")); G.s.found.append(n.key)
			var gl: Node = world.get_node_or_null("glow_" + n.key)
			if gl: gl.queue_free()
			await get_tree().create_timer(0.9).timeout
			Snd.play("coins"); G.s.gold += n.gold; var names := []
			for it in n.get("items", [n.get("item", "")]): G.gain(it); names.append("%s (%s, %s)" % [Db.items[it].name, Db.SLOTS[Db.items[it].slot].to_lower(), Db.stat_text(Db.items[it].stats)])
			await screens.talk("Скриня", "%d золота. Речі: %s. Вдягни їх у вікні спорядження." % [n.gold, "; ".join(names)], ["Далі"]); G.save_soft(player)
		"chest": await open_chest()
		"find": await find(n)
		"drill": await drill()
		"stone":
			if not (n.k + world.stone_base) in G.s.stones:
				G.s.stones.append(n.k + world.stone_base); world.light_stone(n.k); Snd.play("magic"); G.toast.emit("Камінь мандрів прокинувся: %s" % world.stones_def[n.k][2]); G.save_soft(player)
			else: await screens.map()

func travel(k: int) -> void:
	var s: Array = world.stones_def[k]
	if player.mounted: player.toggle_mount()
	player.position = Vector3(s[0] + 1.8, world.y(s[0] + 1.8, s[1] + 1.8) + 0.2, s[1] + 1.8)
	player.horse.position = Vector3(s[0] + 4.0, world.y(s[0] + 4.0, s[1] + 3.0), s[1] + 3.0)
	player.snap(); Snd.play("magic", 0.9); G.save_soft(player)

func find(n: Dictionary) -> void:
	world.take_find(n.k); G.s.found.append(world.pref + str(n.k))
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
var siege_mana := -1      # мана, що лишилася від попереднього бою штурму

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

func pylyp() -> void:
	match int(G.s.city):
		0, 1:
			await screens.talk("Пилип-ліхтарник", "Жива? Дай руку... тепла. Вибач, капітанко, тут треба перевіряти.")
			var a := await screens.talk("Пилип-ліхтарник", "Коли вогонь ішов на місто, Пані Сутінь зіткала туман, щоб нас сховати. Вогонь минув, а туман лишився, і люди в ньому розтанули. Я запалюю ліхтарі, вона гасить. Допоможеш?", ["Розкажи, з чого почати.", "Ліхтарями туман не проженеш."])
			await screens.talk("Пилип-ліхтарник", ("Звільни" if a == 0 else "Твоя правда. Тому й треба Ліхтар сходу, він у підземеллі під каплицею. Але спершу звільни") + " Південну браму та Сходи ткачів. Ткалі стріляють згори, тож шукай другі сходи збоку. Я маю людей і крам.")
			G.s.city = 2; G.toast.emit("Нове завдання: Ліхтар Сутіні"); Snd.play("page"); G.changed.emit()
		5:
			await screens.talk("Пилип-ліхтарник", "Світає. Я вже й забув, якого воно кольору.")
			var a := await screens.talk("Пилип-ліхтарник", "Її веретено ще тепле. Його можна зламати, щоб туман не повернувся ніколи. Або забрати із собою й навчитися ткати самій. Вирішуй.", ["Зламати веретено (шлях Сили)", "Забрати веретено (шлях Майстерності)"])
			if a == 0: G.s.paths.power += 1; G.s.atk += 2; await screens.talk("Пилип-ліхтарник", "Тріснуло, як суха гілка. Атака +2.")
			else: G.s.paths.mastery += 1; G.s.magic += 2; G.s.mana_max += 4; await screens.talk("Пилип-ліхтарник", "Тримай його подалі від вікон. Магія +2, мана +4.")
			G.s.city = 6; Snd.play("ok")
			for q in world.find_children("Swirl", "", true, false): q.visible = true
			G.changed.emit(); G.save_soft(player)
			await screens.talk("Кінець другої частини", "Сутінь дихає вільно. А на верхній площі, де стояла Пані, холодом віє з нового порталу: він веде в гори.")
	while true:
		match await screens.talk("Пилип-ліхтарник", "Чим допомогти?" if G.s.city < 6 else "Гарного ранку, капітанко.", ["Найняти військо", "Подивитися крам", "Бувай"]):
			0: await screens.recruit("Військо Пилипа-ліхтарника", Db.recruits_city)
			1: await screens.shop("Пилип-ліхтарник", "pylyp")
			_: break
	G.save_soft(player)

## Маркітант у польовому таборі.
func camp() -> void:
	while true:
		var c := G.heal_cost(); var n := 0
		for id in G.s.fallen: n += G.s.fallen[id]
		var to_day := G.night()
		match await screens.talk("Маркітант", "Сідай до вогню, капітанко. %s" % ("Полеглих з останнього бою: %d. За %d золота поставлю їх на ноги." % [n, c] if n > 0 else "Усі твої цілі, то й мені легше."), ["Найняти військо", "Подивитися крам", "Повернути полеглих (%d зол.)" % c if n > 0 else "Лікувати нікого", "Відпочити до ранку" if to_day else "Відпочити до ночі", "Бувай"]):
			0: await screens.recruit("Табір: військо", Db.recruits_camp if world.land != "snow" else Db.recruits_snow)
			1: await screens.shop("Маркітант", "camp")
			2:
				if n == 0: Snd.play("error", 0.4)
				elif G.s.gold < c: Snd.play("error", 0.6); G.toast.emit("Замало золота")
				else: G.heal(); Snd.play("ok"); G.toast.emit("Полеглі знову в строю")
			3:
				if to_day:
					if G.s.clock > 0.5: G.s.day += 1
					G.s.clock = 0.3
				else: G.s.clock = 0.86
				world.daylight(); Snd.play("cloth"); G.toast.emit("Ранок" if to_day else "Настала ніч"); G.save_soft(player); return
			_: break
	G.save_soft(player)

func horytsvita() -> void:
	var who := "Горицвіта"
	match int(G.s.snow):
		0, 1:
			await screens.talk(who, "Із порталу? Тепла в тебе повні очі, отже, своя. Я Горицвіта, старша Зимівника. Того, що від нього лишилося.")
			var a := await screens.talk(who, "Князь Морозяр присягнув зберегти Кряж таким, як є. І зберіг: річку, ліс, пів села. Усе стоїть. Нічого не дихає.", ["Така присяга гірша за зламану.", "Де він?"])
			await screens.talk(who, ("Я теж так кажу. " if a == 0 else "У замку Білий Іклан, за крижаною брамою. ") + "Звільни перевал Хуг і замерзле озеро, тоді дістанемося обсерваторії. Її промені топили лід ще за моєї баби. У мене є люди, крам і звірі, яких ти внизу не бачила.")
			G.s.snow = 2; G.toast.emit("Нове завдання: Крижана присяга"); Snd.play("page"); G.changed.emit()
		5:
			await screens.talk(who, "Чуєш? Капає. Перша крапля за дев'ять зим.")
			var a := await screens.talk(who, "Трон ще стоїть. Його можна розтопити, і Кряж заживе, як жив, з бідою й весною. Або лишити шматок криги, щоб стеріг перевал за твоїм словом. Вирішуй.", ["Розтопити трон (шлях Порядку)", "Лишити крижану варту собі (шлях Анархії)"])
			if a == 0: G.s.paths.order += 1; G.s.lead += 25; await screens.talk(who, "Тоді хай тече. Лідерство +25.")
			else: G.s.paths.anarchy += 1; G.s.atk += 3; G.s.def += 1; await screens.talk(who, "Дивись, щоб вона не почала слухати когось іншого. Атака +3, захист +1.")
			G.s.snow = 6; Snd.play("ok"); G.changed.emit(); G.save_soft(player)
			await screens.talk("Кінець третьої частини", "Кряж відтає. Це версія %s, далі буде. Усі землі лишаються відкритими, а вночі на полях знову неспокійно." % Db.VERSION)
	while true:
		match await screens.talk(who, "Чим допомогти?" if G.s.snow < 6 else "Весна йде, капітанко.", ["Найняти військо", "Подивитися крам", "Бувай"]):
			0: await screens.recruit("Військо Зимівника", Db.recruits_snow)
			1: await screens.shop(who, "snow")
			_: break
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
				G.s.choice = "order"; G.s.paths.order += 1; G.s.lead += 20; G.gain("a_oath")
				await screens.talk("Маркіян", "Чуєте, люди? Сьома застава стоїть! Лідерство +20, і ось твій Присяжний знак.")
			else:
				G.s.choice = "anarchy"; G.s.paths.anarchy += 1; G.s.gold += 400
				await screens.talk("Маркіян", "Чесно. Вільна капітанка теж краще, ніж жодної.")
			G.s.stage = 4; Snd.play("ok")
			for q in world.find_children("Swirl", "", true, false): q.visible = true
			G.changed.emit(); G.save_soft(player)
			await screens.talk("Кінець першої частини", "За Сьомою заставою ожив портал. Кажуть, він веде до міста, якого вже немає на картах: до Сутіні.")
		_: await screens.talk("Маркіян", "Вільшанка спить спокійно. Завдяки тобі." if G.s.choice == "order" else "Скарбниця порожня, зате двері цілі. Дякую, капітанко.", ["Бувай"])

func _back(id: String) -> void:
	player.position = world.retreat(id, player.position); player.snap()

func enter(id: String) -> void:
	if id == "c_lady" and G.s.city < 4:
		await screens.talk(Db.HERO, "Туман тут тримає, наче стіна. Без Ліхтаря сходу далі не пройти.", ["Далі"]); _back(id); return
	if id == "s_wall":
		if G.s.snow < 4: await screens.talk(Db.HERO, "Браму затисла крига завтовшки з воза. Мечем тут не впоратися. Горицвіта казала про промені.", ["Далі"]); _back(id)
		else: await assault()
		return
	if not await screens.compare(id): _back(id); return
	player.store()
	while true:
		var r: Dictionary = await fight(id)
		if r.win:
			await won(id, r); return
		G.s.gold += 100; G.add_xp(40)
		var again := await screens.result(false, Db.battles[id], [], 0)
		await spend(); G.save_soft(player)
		if again == 0: _back(id); return

## Штурм замку: три бої поспіль, втрати й мана переходять далі.
func assault() -> void:
	var was: Array = G.s.army.duplicate(true); var fell := {}; player.store(); siege_mana = -1
	var list := ["s_wall", "s_yard", "s_throne"]; var r := {}
	for i in 3:
		var id: String = list[i]
		if not await screens.compare(id):
			siege_mana = -1; G.s.army = was; G.changed.emit()
			if i > 0: G.toast.emit("Штурм перервано. Замок знову замкнувся")
			_back("s_wall"); return
		r = await fight(id)
		if not r.win:
			siege_mana = -1; G.s.army = was; G.s.gold += 100; G.add_xp(40); G.changed.emit()
			await screens.result(false, Db.battles[id], [], 0); await spend(); G.save_soft(player); _back("s_wall"); return
		siege_mana = r.mana
		if i < 2:
			var left := []
			for k in G.s.army.size():
				var a: Array = G.s.army[k]; var n: int = r.left.get(k, 0)
				if n < a[1]: fell[a[0]] = fell.get(a[0], 0) + a[1] - n
				if n > 0: left.append([a[0], n])
			G.s.army = left; G.changed.emit()
			await screens.talk(Db.HERO, ["Брама наша! Не спинятися, у дворі нас уже чекають.", "Двір узято. Лишилася тераса. Він там сам обрав, де стояти."][i], ["Уперед!"])
	siege_mana = -1
	for id in ["s_wall", "s_yard"]:
		G.s.won.append(id); world.clear_site(id); G.s.gold += Db.battles[id].gold; G.add_xp(Db.battles[id].xp)
	await won("s_throne", r)
	for id in fell: G.s.fallen[id] = G.s.fallen.get(id, 0) + fell[id]
	world._gate_state(); G.save_soft(player)

func fight(id: String) -> Dictionary:
	if player.mounted: player.toggle_mount()
	hud.visible = false; player.visible = false; player.horse.visible = false; world.sites[id].node.visible = false
	battle = Battle.new(); add_child(battle)
	Snd.music("boss" if id in ["c_lady", "s_throne", "s_lake"] else ("battle2" if id in ["fort", "c_crypt", "s_wall", "s_yard"] else "battle1"))
	battle.start(world, id, root, self)
	var r: Dictionary = await battle.finished
	battle.queue_free(); battle = null
	player.cam.current = true; hud.visible = true; player.visible = true; player.horse.visible = world.riding; world.sites[id].node.visible = true
	Snd.music(world.music)
	return r

func won(id: String, r: Dictionary) -> void:
	var b: Dictionary = Db.battles[id]
	var lost := []; var army := []
	for i in G.s.army.size():
		var a: Array = G.s.army[i]
		var left: int = r.left.get(i, 0)
		if left < a[1]: lost.append([a[0], a[1] - left])
		if left > 0: army.append([a[0], left])
	G.s.fallen = {}
	for q in lost: G.s.fallen[q[0]] = G.s.fallen.get(q[0], 0) + q[1]
	G.s.army = army
	var gold: int = int(b.gold * ((1.25 if G.has("a1") else 1.0) + G.stat("spoils") / 100.0))
	G.s.gold += gold; world.clear_site(id)
	if not b.get("night", false): G.s.won.append(id)
	for k in G.s.stock: G.s.stock[k] += {reapers = 8, slingers = 6, foxes = 5, healers = 3, militia = 6, swords = 3, archers = 4, wolves = 3, runists = 2, lampers = 3, stags = 2, huskies = 4, bulls = 1, yetis = 1}[k]
	Snd.play("ok")
	var loot: String = b.get("loot", ""); if loot != "": G.gain(loot)
	await screens.result(true, b, lost, gold, loot)
	G.add_xp(b.xp)
	await spend()
	if id.begins_with("n_"): G.toast.emit("До наступної ночі тут спокійно")
	elif id.begins_with("s_"):
		if id == "s_throne": G.s.snow = 5; G.toast.emit("Морозяра здолано. Повернися до Горицвіти")
		elif G.s.snow == 2 and "s_pass" in G.s.won and "s_lake" in G.s.won:
			G.s.snow = 4 if "lens" in G.s.found else 3; G.toast.emit("Шлях до обсерваторії вільний" if G.s.snow == 3 else "Брама замку вже відтала. Час для штурму")
	elif id.begins_with("c_"):
		if G.s.city == 2 and "c_gate" in G.s.won and "c_stairs" in G.s.won: G.s.city = 3; G.toast.emit("Туман відступив від каплиці. Спустися в підземелля")
		elif id == "c_crypt" and G.s.city < 4: G.s.city = 4; G.toast.emit("Ліхтар сходу твій. Пані Сутінь чекає на верхній площі")
		elif id == "c_lady": G.s.city = 5; G.toast.emit("Туман розходиться. Повернися до Пилипа")
	elif G.s.won.size() >= 3 and G.s.stage in [1, 2]:
		G.s.stage = 3; G.toast.emit("Попільників розбито. Повернися до старости Маркіяна")
	elif G.s.stage == 2: G.toast.emit("Місце вільне: %d із 3" % G.s.won.size())
	G.changed.emit(); G.save_soft(player)
