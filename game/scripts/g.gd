extends Node
## Стан гри, збереження, налаштування.
signal changed
signal toast(text: String)

const SAVE := "user://save1.json"
const CFG := "user://settings.cfg"
const SLOTS := 5
const RES := 2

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
		stock = {reapers = 30, slingers = 24, foxes = 20, healers = 12, militia = 24, wolves = 12, archers = 14, swords = 10, runists = 6},
		spells = {fire = 1, heal = 1, stone = 1}, paths = {order = 0, power = 0, anarchy = 0, mastery = 0}, talents = [],
		stage = 0, won = [], chest = false, choice = "", pos = [2.0, 84.0], yaw = 0.0, horse = [6.0, 86.0], points = 0, time = 0.0,
		found = [], stones = [], herbs = 0, pages = 0, notes = []}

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
	for k in ["gold", "xp", "level", "lead", "atk", "def", "magic", "mana_max", "stage", "points", "herbs", "pages"]: s[k] = int(s[k])
	for l in [s.army, s.reserve]:
		for a in l: a[1] = int(a[1])
	for m in [s.stock, s.spells, s.paths]:
		for k in m: m[k] = int(m[k])
	s.stones = s.stones.map(func(v): return int(v))
	if not d.has("talents"): _migrate()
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
	changed.emit()

## Найбільше воїнів у загоні: лідерство діє на кожен загін окремо, але не більше 10.
func cap(id: String) -> int:
	return clampi(int(s.lead / Db.units[id].lead), 0, Db.MAX_STACK)

func power() -> float:
	var t := 0.0
	for a in s.army: t += Db.power(a[0], a[1])
	return t * (1.0 + 0.04 * (s.atk + s.def)) + s.magic * 10.0

## Скільки ще воїнів цього виду вміститься: у неповні загони та вільні слоти.
func room(id: String, list: Array, slots: int) -> int:
	var m: int = (slots - list.size()) * cap(id)
	for a in list:
		if a[0] == id: m += maxi(0, cap(id) - a[1])
	return maxi(m, 0)

func _add(id: String, n: int, list: Array) -> void:
	for a in list:
		if a[0] == id and n > 0:
			var k := clampi(cap(id) - a[1], 0, n); a[1] += k; n -= k
	while n > 0:
		var k := mini(n, maxi(cap(id), 1)); list.append([id, k]); n -= k

func can_hire(id: String) -> int:
	var m: int = mini(int(s.stock.get(id, 0)), int(s.gold / Db.units[id].cost))
	return maxi(mini(m, room(id, s.army, SLOTS)), 0)

func hire(id: String, n: int) -> void:
	if n <= 0 or n > can_hire(id): return
	s.gold -= Db.units[id].cost * n
	s.stock[id] -= n
	_add(id, n, s.army)
	changed.emit()

func to_reserve(i: int) -> bool:
	if s.army.size() <= 1: return false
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
	changed.emit()

func swap(i: int, j: int) -> void:
	var a = s.army[i]; s.army[i] = s.army[j]; s.army[j] = a; changed.emit()

func quest() -> Array:
	match int(s.stage):
		0: return ["Присяга на попелі", "Знайди старосту Маркіяна у Вільшанці"]
		1: return ["Присяга на попелі", "Найми бодай один новий загін у Богдана Кременя"]
		2: return ["Присяга на попелі", "Прожени попільників (%d/3)" % s.won.size()]
		3: return ["Присяга на попелі", "Повернися до старости Маркіяна"]
	return ["Вільна дорога", "Прикордоння Вільшанки врятовано. Далі буде"]

func save_soft(p: Player) -> void:
	p.store()
	if not save(): toast.emit("Не вдалося зберегти гру: перевір вільне місце")
