extends Node
## Стан гри, збереження, налаштування.
signal changed
signal toast(text: String)
signal dressed

const SAVE := "user://save1.json"
const CFG := "user://settings.cfg"
const SLOTS := 9      # загонів у війську; Ярина має власний, десятий слот
const RES := 40      # резерв: 40 загонів, у кожному до 10 воїнів незалежно від лідерства

var s := {}
var cfg := {music = 0.6, sfx = 0.8, quality = 1, full = true, sens = 1.0, invert = false}

func _ready() -> void:
	new_game()
	var c := ConfigFile.new()
	if c.load(CFG) == OK:
		for k in cfg: cfg[k] = c.get_value("main", k, cfg[k])

func save_cfg() -> void:
	var c := ConfigFile.new()
	for k in cfg: c.set_value("main", k, cfg[k])
	c.save(CFG)

func new_game() -> void:
	s = {ver = Db.VERSION, gold = 420, xp = 0, level = 1, lead = 80, atk = 1, def = 1, magic = 2, mana_max = 14,
		army = [["reapers", 8], ["slingers", 5], ["militia", 4]], reserve = [],
		stock = {huskies = 10, bulls = 4, yetis = 2, lampers = 8, stags = 6, reapers = 30, slingers = 24, foxes = 20, healers = 12, militia = 24, wolves = 12, archers = 14, swords = 10, runists = 6},
		spells = {fire = 1, heal = 1, stone = 1}, paths = {order = 0, power = 0, anarchy = 0, mastery = 0}, talents = [],
		stage = 0, won = [], chest = false, choice = "", pos = [2.0, 84.0], yaw = 0.0, horse = [6.0, 86.0], points = 0, time = 0.0,
		found = [], stones = [], herbs = 0, pages = 0, notes = [],
		items = ["w_captain", "b_leather", "f_boots", "p_saddle"], eq = {weapon = "w_captain", body = "b_leather", feet = "f_boots", h_saddle = "p_saddle"},
		shops = {olana = ["w_axe", "w_spear", "w_staff", "h_hood", "b_mail", "g_brac", "r_moon", "a_ember", "t_belt", "x_tear", "x_coin", "p_shoes", "p_bridle", "p_saddle2"], pylyp = ["f_iron", "h_fog", "g_fog", "r_blood", "b_guard", "t_iron", "x_spark", "x_glass", "p_cloth", "p_bell"],
			camp = ["r_hunter", "x_crown", "p_saddle3", "p_bridle2"], snow = ["t_frost", "r_frost", "p_shoes2", "p_cloth2", "p_mane"]},
		land = "home", city = 0, lit = 0, snow = 0, clock = 0.36, day = 1, fallen = {}, nights = {}, lens = [2, 6, 0, 4]}
	sync()

func has_save() -> bool:
	return FileAccess.file_exists(SAVE)

func save() -> bool:
	var tmp := SAVE + ".tmp"
	var f := FileAccess.open(tmp, FileAccess.WRITE)
	if f == null: return false
	f.store_string(JSON.stringify(s))
	f.close()
	return DirAccess.rename_absolute(ProjectSettings.globalize_path(tmp), ProjectSettings.globalize_path(SAVE)) == OK

func load_game() -> bool:
	if not has_save(): return false
	var d = JSON.parse_string(FileAccess.get_file_as_string(SAVE))
	if not (d is Dictionary) or not d.has("army"): return false
	new_game()
	for k in d: s[k] = d[k]
	for k in ["gold", "xp", "level", "lead", "atk", "def", "magic", "mana_max", "stage", "points", "herbs", "pages", "city", "lit", "snow", "day"]: s[k] = int(s[k])
	s.lens = s.lens.map(func(v): return int(v))
	for m in [s.fallen, s.nights]:
		for k in m: m[k] = int(m[k])
	for l in [s.army, s.reserve]:
		for a in l: a[1] = int(a[1])
	for m in [s.stock, s.spells, s.paths]:
		for k in m: m[k] = int(m[k])
	s.stones = s.stones.map(func(v): return int(v))
	var base_stock := {}
	new_stock(base_stock)
	for k in base_stock:
		if not s.stock.has(k): s.stock[k] = base_stock[k]
	if not d.has("talents"): _migrate()
	if not d.has("snow"):
		# збереження до 1.3: нові речі в крамницях і сідло для коня
		var o := s.duplicate(true); new_game(); var f := s; s = o
		for k in f.shops:
			if not s.shops.has(k): s.shops[k] = f.shops[k]
			for id in f.shops[k]:
				if Db.items[id].slot in ["belt", "relic"] or Db.items[id].slot.begins_with("h_"):
					if not id in s.shops[k] and not id in s.items: s.shops[k].append(id)
		if not "p_saddle" in s.items: s.items.append("p_saddle"); s.eq["h_saddle"] = "p_saddle"
	sync()
	return true

## Збереження версії 1.0: лідерство тепер на загін, замість бонусів за рівень — таланти.
func _migrate() -> void:
	var fresh := s.duplicate(true)
	new_game()
	for k in ["gold", "xp", "level", "army", "reserve", "spells", "stage", "won", "chest", "choice", "pos", "yaw", "horse", "time"]: s[k] = fresh[k]
	s.lead += (s.level - 1) * 12 + (20 if s.choice == "order" else 0)
	s.points = s.level - 1
	for l in [s.army, s.reserve]:
		for i in range(l.size() - 1, -1, -1):
			var more: int = l[i][1] - cap(l[i][0])
			if more > 0: l[i][1] -= more; s.gold += more * Db.units[l[i][0]].cost
			if l[i][1] <= 0: l.remove_at(i)
	if s.army.is_empty(): s.army = [["reapers", 8]]

func new_stock(o: Dictionary) -> void:
	o.merge({lampers = 6, stags = 6, huskies = 10, bulls = 4, yetis = 2})

# ---------- спорядження ----------
func set_count(id: String) -> int:
	var n := 0
	for k in s.eq:
		if Db.items[s.eq[k]].get("set", "") == id: n += 1
	return n

## Оновлює бойову картку Ярини: рівень, речі й таланти.
func sync() -> void:
	var u: Dictionary = Db.units["hero"]; var l: int = s.level
	u.hp = 150 + 22 * (l - 1) + stat("hp"); u.atk = 8 + l; u.def = 5 + l / 2
	u.dmg = [18 + 3 * (l - 1) + stat("dmg"), 26 + 4 * (l - 1) + stat("dmg")]
	u.spd = 4 + stat("spd"); u.init = 6 + stat("init"); u.regen = stat("regen")

## Показник героїні разом зі спорядженням і комплектами.
func stat(k: String) -> int:
	var v: int = s.get(k, 0)
	for sl in s.eq: v += int(Db.items[s.eq[sl]].stats.get(k, 0))
	for st in Db.sets:
		var n := set_count(st)
		for lv in Db.sets[st].bonus:
			if n >= lv: v += int(Db.sets[st].bonus[lv].get(k, 0))
	return v

## Вдягнути або зняти: річ сама шукає вільний слот свого виду.
func equip(id: String) -> void:
	var on = s.eq.find_key(id)
	if on != null: put(on, ""); return
	var fits: Array = Db.EQ.filter(func(q): return q[1] == Db.items[id].slot)
	var free: Array = fits.filter(func(q): return not s.eq.has(q[0]))
	put((free if free.size() else fits)[0][0], id)

## Покласти річ у певний слот; порожній рядок знімає.
func put(sl: String, id: String) -> void:
	var was = s.eq.find_key(id) if id != "" else null
	if was != null: s.eq.erase(was)
	if id == "": s.eq.erase(sl)
	else: s.eq[sl] = id
	sync(); _fit(); changed.emit(); dressed.emit()

## Якщо лідерство впало, зайві воїни йдуть у резерв або чекають у вербувальника.
func _fit() -> void:
	for a in s.army:
		var m: int = a[1] - maxi(cap(a[0]), 1)
		if m <= 0: continue
		a[1] -= m; var k := mini(m, room(a[0], s.reserve, RES)); _add(a[0], k, s.reserve)
		if m > k: s.gold += (m - k) * Db.units[a[0]].cost
		toast.emit("Лідерства замало: %s, %d пішли в резерв" % [Db.units[a[0]].name.to_lower(), m])

func gain(id: String) -> void:
	if id in s.items: s.gold += int(Db.items[id].price * 0.4)
	else: s.items.append(id)
	changed.emit()

func has(t: String) -> bool: return t in s.talents

func path_steps(p: String) -> int:
	var n: int = s.paths[p]
	for t in s.talents:
		if Db.talents[t].path == p: n += 1
	return n

func can_learn(t: String) -> bool:
	return s.points > 0 and not has(t) and path_steps(Db.talents[t].path) >= [0, 0, 1, 3][Db.talents[t].ring]

func learn(t: String) -> void:
	if not can_learn(t): return
	s.points -= 1; s.talents.append(t)
	match t:
		"o1": s.lead += 15
		"o4": s.lead += 25
		"o2": s.def += 2
		"p1": s.atk += 2
		"p4": s.atk += 3
		"m1": s.mana_max += 6
		"m2": s.magic += 2
		"m5": s.mana_max += 10
	sync(); changed.emit()

## Найбільше воїнів у загоні: лідерство діє на кожен загін окремо, але не більше 10.
func cap(id: String) -> int:
	return clampi(int(stat("lead") / Db.units[id].lead), 0, Db.MAX_STACK)

func power() -> float:
	var t := Db.power("hero", 1)
	for a in s.army: t += Db.power(a[0], a[1])
	return t * (1.0 + 0.04 * (stat("atk") + stat("def"))) + stat("magic") * 10.0

## Найбільший загін у цьому списку: у війську його обмежує лідерство, у резерві лише правило про 10.
func top(id: String, list: Array) -> int: return Db.MAX_STACK if is_same(list, s.reserve) else cap(id)

## Скільки ще воїнів цього виду вміститься: у неповні загони та вільні слоти.
func room(id: String, list: Array, slots: int) -> int:
	var c := top(id, list); var m: int = maxi(slots - list.size(), 0) * c
	for a in list:
		if a[0] == id: m += maxi(0, c - a[1])
	return m

func _add(id: String, n: int, list: Array) -> void:
	var c := maxi(top(id, list), 1)
	for a in list:
		if a[0] == id and n > 0:
			var k := clampi(c - a[1], 0, n); a[1] += k; n -= k
	while n > 0:
		var k := mini(n, c); list.append([id, k]); n -= k

## Найняти можна й понад військо: зайві стають у резерв.
func can_hire(id: String) -> int:
	var m: int = mini(int(s.stock.get(id, 0)), int(s.gold / Db.units[id].cost))
	return maxi(mini(m, room(id, s.army, SLOTS) + room(id, s.reserve, RES)), 0)

func hire(id: String, n: int) -> void:
	if n <= 0 or n > can_hire(id): return
	s.gold -= Db.units[id].cost * n
	s.stock[id] -= n
	var k := mini(n, room(id, s.army, SLOTS)); _add(id, k, s.army)
	if n > k: _add(id, n - k, s.reserve); toast.emit("У резерв: %s, %d" % [Db.units[id].name.to_lower(), n - k])
	changed.emit()

func to_reserve(i: int) -> bool:
	if i < 0 or i >= s.army.size(): return false
	var a: Array = s.army[i]
	if room(a[0], s.reserve, RES) < a[1]: return false
	s.army.remove_at(i); _add(a[0], a[1], s.reserve); changed.emit()
	return true

func from_reserve(i: int) -> bool:
	var a: Array = s.reserve[i]
	var n: int = mini(a[1], room(a[0], s.army, SLOTS))
	if n <= 0: return false
	a[1] -= n
	if a[1] <= 0: s.reserve.remove_at(i)
	_add(a[0], n, s.army); changed.emit()
	return true

func xp_need() -> int:
	return 90 + (s.level - 1) * 70

func add_xp(n: int) -> void:
	s.xp += n
	while s.xp >= xp_need():
		s.xp -= xp_need()
		s.level += 1
		s.lead += 12
		s.points += 1
	sync(); changed.emit()

func swap(i: int, j: int) -> void:
	var a = s.army[i]; s.army[i] = s.army[j]; s.army[j] = a; changed.emit()

func quest() -> Array:
	if s.land == "snow" or s.snow > 0:
		match int(s.snow):
			0, 1: return ["Крижана присяга", "Поговори з Горицвітою в Зимівнику"]
			2: return ["Крижана присяга", "Звільни перевал Хуг і замерзле озеро (%d/2)" % [int("s_pass" in s.won) + int("s_lake" in s.won)]]
			3: return ["Крижана присяга", "Проведи промені крізь лінзи в обсерваторії, щоб розтопити браму"]
			4: return ["Крижана присяга", "Візьми штурмом замок Білий Іклан: три бої поспіль"]
			5: return ["Крижана присяга", "Повернися до Горицвіти"]
		return ["Відлига", "Лід на Кряжі тріщить. Далі буде"]
	if s.land != "home" or s.city > 0:
		match int(s.city):
			0, 1: return ["Ліхтар Сутіні", "Поговори з Пилипом-ліхтарником біля південної брами"]
			2: return ["Ліхтар Сутіні", "Звільни браму й Сходи ткачів (%d/2)" % [int("c_gate" in s.won) + int("c_stairs" in s.won)]]
			3: return ["Ліхтар Сутіні", "Знайди Ліхтар сходу в підземеллі під каплицею"]
			4: return ["Ліхтар Сутіні", "Здолай Пані Сутінь на верхній площі"]
			5: return ["Ліхтар Сутіні", "Повернися до Пилипа-ліхтарника"]
		return ["Крижана присяга", "На верхній площі Сутіні відкрився портал у засніжені гори"]
	match int(s.stage):
		0: return ["Присяга на попелі", "Знайди старосту Маркіяна у Вільшанці"]
		1: return ["Присяга на попелі", "Найми бодай один новий загін у Богдана Кременя"]
		2: return ["Присяга на попелі", "Прожени попільників (%d/3)" % ["farm", "bridge", "fort"].filter(func(x): return x in s.won).size()]
		3: return ["Присяга на попелі", "Повернися до старости Маркіяна"]
	return ["Ліхтар Сутіні", "За Сьомою заставою відкрився портал до міста Сутінь"]

## Скільки коштує повернути полеглих останнього бою.
func heal_cost() -> int:
	var c := 0
	for id in s.fallen: c += int(Db.units[id].cost * s.fallen[id] * 0.5)
	return c
func heal() -> void:
	s.gold -= heal_cost()
	for id in s.fallen:
		var n: int = s.fallen[id]; var k := mini(n, room(id, s.army, SLOTS)); _add(id, k, s.army)
		var j := mini(n - k, room(id, s.reserve, RES)); _add(id, j, s.reserve)
	s.fallen = {}; changed.emit()

func night() -> bool: return s.clock < 0.22 or s.clock > 0.8

func save_soft(p: Player) -> void:
	p.store()
	if not save(): toast.emit("Не вдалося зберегти гру: перевір вільне місце")
