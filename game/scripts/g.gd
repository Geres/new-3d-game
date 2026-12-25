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
	s = {ver = Db.VERSION, gold = 650, xp = 0, level = 1, lead = 420, atk = 2, def = 2, magic = 3, mana_max = 16,
		army = [["militia", 10]], reserve = [], stock = {militia = 30, swords = 10, archers = 14, wolves = 12, runists = 6},
		spells = {fire = 1, heal = 1, stone = 1}, paths = {order = 0, power = 0, anarchy = 0, mastery = 0},
		stage = 0, won = [], chest = false, choice = "", pos = [2.0, 84.0], yaw = 0.0, horse = [6.0, 86.0], points = 0, time = 0.0}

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
	for k in ["gold", "xp", "level", "lead", "atk", "def", "magic", "mana_max", "stage", "points"]: s[k] = int(s[k])
	for l in [s.army, s.reserve]:
		for a in l: a[1] = int(a[1])
	for m in [s.stock, s.spells, s.paths]:
		for k in m: m[k] = int(m[k])
	return true

func used_lead(army: Array = s.army) -> int:
	var t := 0
	for a in army: t += Db.units[a[0]].lead * a[1]
	return t

func power() -> float:
	var t := 0.0
	for a in s.army: t += Db.power(a[0], a[1])
	return t * (1.0 + 0.04 * (s.atk + s.def)) + s.magic * 12.0

## Скільки ще воїнів цього виду вміститься: у неповні загони та вільні слоти.
func room(id: String, list: Array, slots: int) -> int:
	var m: int = (slots - list.size()) * Db.MAX_STACK
	for a in list:
		if a[0] == id: m += Db.MAX_STACK - a[1]
	return maxi(m, 0)

func _add(id: String, n: int, list: Array) -> void:
	for a in list:
		if a[0] == id and n > 0:
			var k := mini(n, Db.MAX_STACK - a[1]); a[1] += k; n -= k
	while n > 0:
		var k := mini(n, Db.MAX_STACK); list.append([id, k]); n -= k

func can_hire(id: String) -> int:
	var u: Dictionary = Db.units[id]
	var m: int = mini(int(s.stock.get(id, 0)), int(s.gold / u.cost))
	m = mini(m, int((s.lead - used_lead()) / u.lead))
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
	var n: int = mini(a[1], int((s.lead - used_lead()) / Db.units[a[0]].lead))
	n = mini(n, room(a[0], s.army, SLOTS))
	if n <= 0: return false
	a[1] -= n
	if a[1] <= 0: s.reserve.remove_at(i)
	_add(a[0], n, s.army); changed.emit()
	return true

func xp_need() -> int:
	return 100 + (s.level - 1) * 120

func add_xp(n: int) -> void:
	s.xp += n
	while s.xp >= xp_need():
		s.xp -= xp_need()
		s.level += 1
		s.lead += 90
		s.points += 1
	changed.emit()

func take_path(p: String) -> void:
	s.paths[p] += 1
	match p:
		"order": s.lead += 80; s.def += 1
		"power": s.atk += 2
		"anarchy": s.atk += 1
		"mastery": s.magic += 2; s.mana_max += 6
	changed.emit()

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
