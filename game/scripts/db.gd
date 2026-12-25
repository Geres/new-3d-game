extends Node
## Дані гри: загони, заклинання, бої, діалоги.

const VERSION := "1.0.0"
const MAX_STACK := 10    # найбільше воїнів в одному загоні
const HERO := "Ярина Гарт"

const G90 := Vector3(90, 0, 0)
const GL := Vector3(-90, 180, 0)
const HAND := Vector3(0, 0.09, 0.02)
const SWORD := ["Sword_Bronze", HAND, G90]
const SHIELD := ["Shield_Wooden", Vector3(0, 0.05, 0), GL, 1.15]
const BOW := ["@bow", Vector3(0, 0.08, 0.02), GL]
const SPEAR := ["@spear", HAND, G90]
const STAFF := ["@staff", HAND, G90]
const AXE := ["Axe_Bronze", HAND, Vector3(0, -90, 0)]

# hp, atk, def, dmg[мін, макс], spd — кроки, init — черговість, lead — лідерство, cost — ціна
var units := {
	"militia": {name = "Ополченці", hp = 30, atk = 4, def = 3, dmg = [4, 7], spd = 3, init = 3, lead = 20, cost = 30,
		trait_name = "Натовп", trait_text = "Б'ють на 20% сильніше, доки їх 6 або більше.", col = Color(0.78, 0.68, 0.45),
		looks = [{body = "Male_Peasant", hair = ["Hair_Beard", "Hair_Buzzed"], hair_col = Color(0.32, 0.2, 0.12), right = SPEAR},
			{body = "Female_Peasant", hair = ["Hair_Bob"], hair_col = Color(0.45, 0.28, 0.14), right = SPEAR},
			{body = "Male_Peasant", hair = ["Hair_SlickBack", "Hair_Moustache"], hair_col = Color(0.55, 0.4, 0.2), right = SPEAR}],
		idle = "Idle", walk = "Jog_Fwd", hit = "Sword_Attack"},
	"swords": {name = "Мечники застави", hp = 70, atk = 9, def = 10, dmg = [10, 15], spd = 3, init = 4, lead = 45, cost = 95,
		trait_name = "Щити", trait_text = "Стріли завдають їм на 35% менше шкоди.", col = Color(0.75, 0.22, 0.2),
		looks = [{body = "Male_Knight_Cloth", hide = ["Horns"], hair = ["Hair_SlickBack", "Hair_Moustache"], hair_col = Color(0.25, 0.16, 0.1), right = SWORD, left = SHIELD},
			{body = "Male_Knight_Cloth", hide = ["Horns"], hair = ["Hair_Buzzed", "Hair_Beard"], hair_col = Color(0.5, 0.33, 0.18), right = SWORD, left = SHIELD}],
		idle = "Idle_Shield", walk = "Jog_Fwd", hit = "Sword_Regular_A"},
	"archers": {name = "Лучниці прикордоння", hp = 36, atk = 8, def = 4, dmg = [7, 10], spd = 3, init = 5, lead = 35, cost = 70, shots = 12, range = 6,
		trait_name = "Постріл", trait_text = "Стріляють здалеку. Далі 6 гексів і впритул шкода вдвічі менша.", col = Color(0.3, 0.6, 0.3),
		looks = [{body = "Female_Ranger", left = BOW}, {body = "Female_Ranger", hide = ["Hood"], hair = ["Hair_Bob"], hair_col = Color(0.4, 0.22, 0.12), left = BOW}],
		idle = "Idle", walk = "Jog_Fwd", hit = "Punch_Cross", shoot = "OverhandThrow"},
	"wolves": {name = "Сторожові вовки", hp = 36, atk = 7, def = 3, dmg = [7, 10], spd = 5, init = 7, lead = 30, cost = 60,
		trait_name = "Наскок", trait_text = "Вороги не відповідають на їхню атаку.", col = Color(0.6, 0.65, 0.7),
		looks = [{file = "Wolf.gltf", scale = 0.42}], idle = "Idle", walk = "Gallop", hit = "Attack", beast = true},
	"runists": {name = "Відуни", hp = 44, atk = 10, def = 5, dmg = [13, 18], spd = 2, init = 4, lead = 60, cost = 150, shots = 8, range = 7, magic = true,
		trait_name = "Рунний удар", trait_text = "Їхні чари не зважають на захист цілі.", col = Color(0.35, 0.6, 0.95),
		looks = [{body = "Male_Wizard", parts = ["Wizard"], hair = ["Hair_Beard", "Hair_Balding"], hair_col = Color(0.85, 0.85, 0.85), right = STAFF},
			{body = "Male_Wizard", parts = ["Wizard"], hair = ["Hair_SlickBack", "Hair_Moustache"], hair_col = Color(0.3, 0.25, 0.22), right = STAFF}],
		idle = "Idle", walk = "Walk", hit = "Punch_Cross", shoot = "Spell_Simple_Shoot"},
	"ash_walkers": {name = "Попільники", hp = 28, atk = 4, def = 2, dmg = [4, 6], spd = 2, init = 2, lead = 17, cost = 0,
		trait_name = "Не знають страху", trait_text = "Повільні, зате їх завжди багато.", col = Color(0.75, 0.35, 0.15),
		looks = [{body = "Male_Peasant", ash = true}, {body = "Female_Peasant", ash = true, hair = ["Hair_Bob"]}],
		idle = "Zombie_Idle", walk = "Zombie_Walk_Fwd", hit = "Zombie_Scratch"},
	"ash_wolves": {name = "Жаринні вовки", hp = 34, atk = 6, def = 3, dmg = [6, 10], spd = 5, init = 7, lead = 28, cost = 0,
		trait_name = "Наскок", trait_text = "На їхню атаку не можна відповісти.", col = Color(0.9, 0.4, 0.1),
		looks = [{file = "Wolf.gltf", scale = 0.42, ash = true}], idle = "Idle", walk = "Gallop", hit = "Attack", beast = true},
	"ash_archers": {name = "Попільні стрільці", hp = 32, atk = 6, def = 3, dmg = [5, 8], spd = 3, init = 4, lead = 30, cost = 0, shots = 10, range = 6,
		trait_name = "Постріл", trait_text = "Стріляють здалеку. Далі 6 гексів і впритул шкода вдвічі менша.", col = Color(0.85, 0.5, 0.2),
		looks = [{body = "Female_Ranger", ash = true, left = BOW}], idle = "Idle", walk = "Jog_Fwd", hit = "Punch_Cross", shoot = "OverhandThrow"},
	"ash_knights": {name = "Згаслі лицарі", hp = 95, atk = 11, def = 11, dmg = [15, 21], spd = 3, init = 3, lead = 80, cost = 0,
		trait_name = "Обвуглена броня", trait_text = "Стріли завдають їм на 35% менше шкоди.", col = Color(0.95, 0.3, 0.1),
		looks = [{body = "Male_Knight_Cloth", ash = true, right = SWORD, left = SHIELD}], idle = "Idle_Shield", walk = "Walk", hit = "Sword_Regular_A"},
	"ash_lord": {name = "Воєвода Попелу", hp = 420, atk = 13, def = 10, dmg = [28, 40], spd = 3, init = 5, lead = 420, cost = 0, boss = true,
		trait_name = "Жар під бронею", trait_text = "Коли залишається менше половини здоров'я, б'є на 30% сильніше.", col = Color(1.0, 0.45, 0.1),
		looks = [{body = "Male_Knight_Cloth", ash = true, right = ["Sword_Bronze", HAND, G90, 1.4], left = ["Shield_Wooden", Vector3(0, 0.05, 0), GL, 1.3], scale = 1.55}],
		idle = "Sword_Idle", walk = "Walk", hit = "Sword_Regular_C"},
}
var recruits := ["militia", "swords", "archers", "wolves", "runists"]

var spells := {
	"fire": {name = "Вогняна стріла", school = "Вогонь", col = Color(1.0, 0.45, 0.12), target = "enemy", cost = [5, 6, 7], power = [55, 90, 140],
		text = "Завдає ворожому загону %d шкоди вогнем."},
	"heal": {name = "Подих життя", school = "Світло", col = Color(1.0, 0.9, 0.5), target = "ally", cost = [5, 6, 7], power = [50, 90, 150],
		text = "Відновлює загону %d здоров'я й повертає полеглих у стрій."},
	"stone": {name = "Кам'яна шкіра", school = "Земля", col = Color(0.65, 0.75, 0.5), target = "ally", cost = [4, 5, 6], power = [25, 35, 45],
		text = "На 3 раунди зменшує шкоду, яку отримує загін, на %d%%."},
}

var paths := {
	"order": {name = "Порядок", text = "+80 лідерства, +1 захист", col = Color(0.95, 0.85, 0.5)},
	"power": {name = "Сила", text = "+2 атака", col = Color(0.9, 0.35, 0.25)},
	"anarchy": {name = "Анархія", text = "+1 атака, +25% золота за бої", col = Color(0.7, 0.4, 0.85)},
	"mastery": {name = "Майстерність", text = "+2 магія, +6 мани", col = Color(0.4, 0.7, 0.95)},
}

var battles := {
	"farm": {name = "Старий хутір", enemies = [["ash_walkers", 9], ["ash_wolves", 4], ["ash_walkers", 8]], gold = 260, xp = 120,
		intro = "На полі біля згорілого хутора никають попільники. Колись це були місцеві косарі."},
	"bridge": {name = "Міст через Вільшу", enemies = [["ash_walkers", 10], ["ash_archers", 6], ["ash_wolves", 5], ["ash_walkers", 10]], gold = 380, xp = 200,
		intro = "Попільні стрільці тримають північний берег. Без моста до застави не дістатися."},
	"fort": {name = "Сьома застава", enemies = [["ash_knights", 3], ["ash_archers", 6], ["ash_lord", 1], ["ash_walkers", 10], ["ash_wolves", 5]], gold = 800, xp = 400,
		intro = "Твоя застава. Твої мури. І той, хто тепер стоїть у брамі у твоєму обладунку."},
}

func power(id: String, n: int) -> float:
	var u: Dictionary = units[id]
	var d: float = (u.dmg[0] + u.dmg[1]) * 0.5
	var k := 1.25 if u.has("shots") else 1.0
	return n * sqrt(u.hp * d * (1.0 + 0.05 * u.atk) * (1.0 + 0.05 * u.def)) * k

func rating(mine: float, theirs: float) -> Array:
	var r := theirs / maxf(mine, 1.0)
	if r < 0.55: return ["Легкий бій", Color(0.5, 0.85, 0.45)]
	if r < 0.85: return ["Посильний бій", Color(0.75, 0.85, 0.4)]
	if r < 1.15: return ["Важкий бій", Color(1.0, 0.7, 0.3)]
	return ["Смертельна небезпека", Color(1.0, 0.35, 0.25)]
