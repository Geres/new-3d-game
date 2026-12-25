extends Node
## Дані гри: загони, заклинання, бої, діалоги.

const VERSION := "1.1.1"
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
const SCYTHE := ["@scythe", HAND, G90]
const AXE := ["Axe_Bronze", HAND, Vector3(0, -90, 0)]

# hp, atk, def, dmg[мін, макс], spd — кроки, init — черговість, lead — лідерство, cost — ціна
var units := {
	# ---- найслабші загони: дешеві, для початку й навчальних боїв ----
	"reapers": {name = "Косарі", hp = 16, atk = 2, def = 1, dmg = [2, 4], spd = 3, init = 3, lead = 10, cost = 12,
		trait_name = "Звичні руки", trait_text = "Не мають вад і переваг. Перше військо кожної капітанки.", col = Color(0.7, 0.62, 0.4),
		looks = [{body = "Male_Peasant", hair = ["Hair_SlickBack", "Hair_Moustache"], hair_col = Color(0.6, 0.45, 0.25), right = SCYTHE, tint = Color(0.85, 0.8, 0.65)},
			{body = "Male_Peasant", hair = ["Hair_Buzzed"], hair_col = Color(0.3, 0.2, 0.12), right = SCYTHE, tint = Color(0.7, 0.72, 0.6)}],
		idle = "Idle", walk = "Jog_Fwd", hit = "Sword_Attack"},
	"slingers": {name = "Пращниці", hp = 13, atk = 3, def = 1, dmg = [1, 3], spd = 3, init = 4, lead = 10, cost = 14, shots = 10, range = 5,
		trait_name = "Каміння", trait_text = "Стріляють здалеку. Далі 5 гексів і впритул шкода вдвічі менша.", col = Color(0.6, 0.5, 0.65),
		looks = [{body = "Female_Peasant", hair = ["Hair_Bob"], hair_col = Color(0.5, 0.25, 0.12), tint = Color(0.8, 0.75, 0.95)}, {body = "Female_Peasant", hair = ["Hair_Long"], hair_col = Color(0.75, 0.6, 0.35), tint = Color(0.75, 0.85, 0.9)}],
		idle = "Idle", walk = "Jog_Fwd", hit = "Punch_Cross", shoot = "OverhandThrow", stone_shot = true},
	"foxes": {name = "Ручні лиси", hp = 12, atk = 3, def = 2, dmg = [2, 3], spd = 5, init = 8, lead = 10, cost = 13,
		trait_name = "Наскок", trait_text = "Вороги не відповідають на їхню атаку.", col = Color(0.95, 0.5, 0.2),
		looks = [{file = "Fox.gltf", scale = 0.42}], idle = "Idle", walk = "Gallop", hit = "Attack", beast = true},
	"healers": {name = "Знахарки", hp = 14, atk = 2, def = 2, dmg = [1, 2], spd = 3, init = 4, lead = 12, cost = 20,
		trait_name = "Лагідні руки", trait_text = "Б'ються погано, зате лікують інших.", col = Color(0.9, 0.85, 0.75),
		looks = [{body = "Female_Peasant", hair = ["Hair_Long"], hair_col = Color(0.35, 0.2, 0.12), right = STAFF, tint = Color(0.95, 0.95, 0.9)}],
		idle = "Idle", walk = "Walk", hit = "Punch_Cross"},
	"militia": {name = "Ополченці", hp = 30, atk = 4, def = 3, dmg = [4, 7], spd = 3, init = 3, lead = 16, cost = 30,
		trait_name = "Натовп", trait_text = "Б'ють на 20% сильніше, доки їх 6 або більше.", col = Color(0.78, 0.68, 0.45),
		looks = [{body = "Male_Peasant", hair = ["Hair_Beard", "Hair_Buzzed"], hair_col = Color(0.32, 0.2, 0.12), right = SPEAR},
			{body = "Female_Peasant", hair = ["Hair_Bob"], hair_col = Color(0.45, 0.28, 0.14), right = SPEAR},
			{body = "Male_Peasant", hair = ["Hair_SlickBack", "Hair_Moustache"], hair_col = Color(0.55, 0.4, 0.2), right = SPEAR}],
		idle = "Idle", walk = "Jog_Fwd", hit = "Sword_Attack"},
	"swords": {name = "Мечники застави", hp = 70, atk = 9, def = 10, dmg = [10, 15], spd = 3, init = 4, lead = 36, cost = 95,
		trait_name = "Щити", trait_text = "Стріли завдають їм на 35% менше шкоди.", col = Color(0.75, 0.22, 0.2),
		looks = [{body = "Male_Knight_Cloth", hide = ["Horns"], hair = ["Hair_SlickBack", "Hair_Moustache"], hair_col = Color(0.25, 0.16, 0.1), right = SWORD, left = SHIELD},
			{body = "Male_Knight_Cloth", hide = ["Horns"], hair = ["Hair_Buzzed", "Hair_Beard"], hair_col = Color(0.5, 0.33, 0.18), right = SWORD, left = SHIELD}],
		idle = "Idle_Shield", walk = "Jog_Fwd", hit = "Sword_Regular_A"},
	"archers": {name = "Лучниці прикордоння", hp = 36, atk = 8, def = 4, dmg = [7, 10], spd = 3, init = 5, lead = 28, cost = 70, shots = 12, range = 6,
		trait_name = "Постріл", trait_text = "Стріляють здалеку. Далі 6 гексів і впритул шкода вдвічі менша.", col = Color(0.3, 0.6, 0.3),
		looks = [{body = "Female_Ranger", left = BOW}, {body = "Female_Ranger", hide = ["Hood"], hair = ["Hair_Bob"], hair_col = Color(0.4, 0.22, 0.12), left = BOW}],
		idle = "Idle", walk = "Jog_Fwd", hit = "Punch_Cross", shoot = "OverhandThrow"},
	"wolves": {name = "Сторожові вовки", hp = 36, atk = 7, def = 3, dmg = [7, 10], spd = 5, init = 7, lead = 24, cost = 60,
		trait_name = "Наскок", trait_text = "Вороги не відповідають на їхню атаку.", col = Color(0.6, 0.65, 0.7),
		looks = [{file = "Wolf.gltf", scale = 0.42}], idle = "Idle", walk = "Gallop", hit = "Attack", beast = true},
	"runists": {name = "Відуни", hp = 44, atk = 10, def = 5, dmg = [13, 18], spd = 2, init = 4, lead = 50, cost = 150, shots = 8, range = 7, magic = true,
		trait_name = "Рунний удар", trait_text = "Їхні чари не зважають на захист цілі.", col = Color(0.35, 0.6, 0.95),
		looks = [{body = "Male_Wizard", parts = ["Wizard"], hair = ["Hair_Beard", "Hair_Balding"], hair_col = Color(0.85, 0.85, 0.85), right = STAFF},
			{body = "Male_Wizard", parts = ["Wizard"], hair = ["Hair_SlickBack", "Hair_Moustache"], hair_col = Color(0.3, 0.25, 0.22), right = STAFF}],
		idle = "Idle", walk = "Walk", hit = "Punch_Cross", shoot = "Spell_Simple_Shoot"},
	"embers": {name = "Жеврики", hp = 10, atk = 2, def = 1, dmg = [1, 3], spd = 4, init = 6, lead = 7, cost = 0,
		trait_name = "Дрібнота", trait_text = "Прудкі, але гаснуть від першого удару.", col = Color(0.95, 0.5, 0.2),
		looks = [{file = "Fox.gltf", scale = 0.4, ash = true}], idle = "Idle", walk = "Gallop", hit = "Attack", beast = true},
	"cinders": {name = "Тліючі", hp = 14, atk = 2, def = 1, dmg = [2, 3], spd = 2, init = 1, lead = 8, cost = 0,
		trait_name = "Ледь жевріють", trait_text = "Найповільніші з попільників.", col = Color(0.6, 0.35, 0.25),
		looks = [{body = "Female_Peasant", ash = true, hair = ["Hair_Long"]}, {body = "Male_Peasant", ash = true}],
		idle = "Zombie_Idle", walk = "Zombie_Walk_Fwd", hit = "Zombie_Scratch"},
	"ash_slingers": {name = "Попільні пращники", hp = 12, atk = 3, def = 1, dmg = [1, 2], spd = 3, init = 4, lead = 9, cost = 0, shots = 8, range = 5,
		trait_name = "Каміння", trait_text = "Кидають жарини здалеку. Далі 5 гексів і впритул шкода вдвічі менша.", col = Color(0.8, 0.45, 0.25),
		looks = [{body = "Male_Peasant", ash = true, hair = ["Hair_Buzzed"]}], idle = "Idle", walk = "Walk", hit = "Punch_Cross", shoot = "OverhandThrow", stone_shot = true},
	"dummies": {name = "Солом'яні опудала", hp = 12, atk = 1, def = 0, dmg = [1, 1], spd = 1, init = 1, lead = 5, cost = 0,
		trait_name = "Солома", trait_text = "Майже не б'ються у відповідь. Для навчання.", col = Color(0.85, 0.75, 0.4),
		looks = [{body = "Male_Peasant", hair = [], tint = Color(1.0, 0.85, 0.45), right = SPEAR}], idle = "Zombie_Idle", walk = "Walk", hit = "Sword_Attack"},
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
	"ash_knights": {name = "Згаслі лицарі", hp = 72, atk = 9, def = 9, dmg = [11, 16], spd = 3, init = 3, lead = 80, cost = 0,
		trait_name = "Обвуглена броня", trait_text = "Стріли завдають їм на 35% менше шкоди.", col = Color(0.95, 0.3, 0.1),
		looks = [{body = "Male_Knight_Cloth", ash = true, right = SWORD, left = SHIELD}], idle = "Idle_Shield", walk = "Walk", hit = "Sword_Regular_A"},
	"ash_lord": {name = "Воєвода Попелу", hp = 270, atk = 10, def = 7, dmg = [18, 26], spd = 3, init = 5, lead = 420, cost = 0, boss = true,
		trait_name = "Жар під бронею", trait_text = "Коли залишається менше половини здоров'я, б'є на 30% сильніше.", col = Color(1.0, 0.45, 0.1),
		looks = [{body = "Male_Knight_Cloth", ash = true, right = ["Sword_Bronze", HAND, G90, 1.4], left = ["Shield_Wooden", Vector3(0, 0.05, 0), GL, 1.3], scale = 1.55}],
		idle = "Sword_Idle", walk = "Walk", hit = "Sword_Regular_C"},
}
var recruits := ["reapers", "slingers", "foxes", "healers", "militia", "wolves", "archers", "swords", "runists"]

# Активні вміння: kind — self/enemy/ally, cd — раундів до повторення, fin — чи завершує хід
var abil := {
	"reapers": {id = "sweep", name = "Широкий замах", icon = "arrow_clockwise", kind = "self", cd = 3, fin = false, text = "Наступна атака зачіпає всіх ворогів поруч: сусіди отримують половину шкоди."},
	"slingers": {id = "daze", name = "Камінь у лоб", icon = "exploding", kind = "enemy", cd = 3, fin = true, ranged = true, text = "Влучний кидок: 70% шкоди, і ціль у наступний хід проходить удвічі менше."},
	"foxes": {id = "dash", name = "Ривок", icon = "arrow_clockwise", kind = "self", cd = 3, fin = false, text = "Загін отримує ще 3 кроки цього ходу."},
	"healers": {id = "mend", name = "Перев'язка", icon = "suit_hearts", kind = "ally", cd = 2, fin = true, reach = 4, text = "Лікує союзника в межах 4 гексів: 6 здоров'я за кожну знахарку. Полеглі повертаються."},
	"militia": {id = "spears", name = "Стіна списів", icon = "structure_wall", kind = "self", cd = 2, fin = true, text = "До наступного ходу загін захищається і б'є нападника першим."},
	"wolves": {id = "howl", name = "Виття", icon = "chess_knight", kind = "self", cd = 3, fin = false, text = "Усі вороги в межах 3 гексів до кінця раунду завдають на 25% менше шкоди."},
	"archers": {id = "volley", name = "Залп", icon = "bow", kind = "enemy", cd = 3, fin = true, ranged = true, text = "Стріли накривають ціль і всіх ворогів поруч із нею: 65% шкоди кожному."},
	"swords": {id = "wall", name = "Зімкнути щити", icon = "shield", kind = "self", cd = 3, fin = true, text = "Загін і союзники поруч стають у захист."},
	"runists": {id = "ward", name = "Оберіг", icon = "puzzle", kind = "ally", cd = 3, fin = true, reach = 7, text = "Союзник на 2 раунди отримує на 30% менше шкоди."},
	"ash_archers": {id = "volley", name = "Залп", icon = "bow", kind = "enemy", cd = 4, fin = true, ranged = true, text = "Стріли накривають ціль і всіх поруч із нею."},
	"ash_lord": {id = "cleave", name = "Жаринний замах", icon = "fire", kind = "passive", cd = 0, fin = false, text = "Кожен удар обпікає всіх поруч із воєводою: 40% шкоди."},
}

var spells := {
	"fire": {name = "Вогняна стріла", school = "Вогонь", col = Color(1.0, 0.45, 0.12), target = "enemy", cost = [5, 6, 7], power = [55, 90, 140],
		text = "Завдає ворожому загону %d шкоди вогнем."},
	"heal": {name = "Подих життя", school = "Світло", col = Color(1.0, 0.9, 0.5), target = "ally", cost = [5, 6, 7], power = [50, 90, 150],
		text = "Відновлює загону %d здоров'я й повертає полеглих у стрій."},
	"stone": {name = "Кам'яна шкіра", school = "Земля", col = Color(0.65, 0.75, 0.5), target = "ally", cost = [4, 5, 6], power = [25, 35, 45],
		text = "На 3 раунди зменшує шкоду, яку отримує загін, на %d%%."},
}

var paths := {
	"order": {name = "Порядок", col = Color(0.95, 0.82, 0.45)},
	"power": {name = "Сила", col = Color(0.95, 0.38, 0.28)},
	"anarchy": {name = "Анархія", col = Color(0.75, 0.45, 0.9)},
	"mastery": {name = "Майстерність", col = Color(0.4, 0.72, 0.98)},
}
# ring: 1 — одразу, 2 — після одного кроку на шляху, 3 — після трьох
var talents := {
	"o1": {path = "order", ring = 1, icon = "crown_a", name = "Стяг застави", text = "Лідерство +15"},
	"o2": {path = "order", ring = 2, icon = "shield", name = "Вишкіл", text = "Захист +2"},
	"o3": {path = "order", ring = 2, icon = "suit_hearts", name = "Турбота про своїх", text = "«Подих життя» і «Перев'язка» лікують на 30% більше"},
	"o4": {path = "order", ring = 3, icon = "crown_b", name = "Голос капітанки", text = "Лідерство +25"},
	"o5": {path = "order", ring = 3, icon = "structure_wall", name = "Перша лінія", text = "У першому раунді військо отримує на 25% менше шкоди"},
	"p1": {path = "power", ring = 1, icon = "sword", name = "Важка рука", text = "Атака +2"},
	"p2": {path = "power", ring = 2, icon = "resource_lumber", name = "Натиск", text = "Ближній бій: шкода +12%"},
	"p3": {path = "power", ring = 2, icon = "chess_knight", name = "Звірина міць", text = "Вовки й лиси завдають на 20% більше шкоди"},
	"p4": {path = "power", ring = 3, icon = "award", name = "Лють", text = "Атака +3"},
	"p5": {path = "power", ring = 3, icon = "arrow_clockwise", name = "Швидкий марш", text = "У першому раунді всі загони проходять на 1 гекс далі"},
	"a1": {path = "anarchy", ring = 1, icon = "pouch", name = "Здобич", text = "Золота за бої на 25% більше"},
	"a2": {path = "anarchy", ring = 2, icon = "bow", name = "Влучне око", text = "Постріли: шкода +12%"},
	"a3": {path = "anarchy", ring = 2, icon = "fire", name = "Вогняна кров", text = "«Вогняна стріла» б'є на 25% сильніше"},
	"a4": {path = "anarchy", ring = 3, icon = "skull", name = "Без жалю", text = "Шкода +20% по загонах, де вже є полеглі"},
	"a5": {path = "anarchy", ring = 3, icon = "hand", name = "Підступність", text = "Удари у відповідь слабші на 30%"},
	"m1": {path = "mastery", ring = 1, icon = "flask_half", name = "Глибокий подих", text = "Мана +6"},
	"m2": {path = "mastery", ring = 2, icon = "book_open", name = "Рунна грамота", text = "Магія +2"},
	"m3": {path = "mastery", ring = 2, icon = "hourglass", name = "Ощадне слово", text = "Закляття коштують на 1 ману менше"},
	"m4": {path = "mastery", ring = 3, icon = "book_closed", name = "Друге слово", text = "Два закляття за раунд"},
	"m5": {path = "mastery", ring = 3, icon = "flask_full", name = "Невичерпність", text = "Мана +10"},
}

# shape: еліпси [x, z, rx, rz] у клітинках поля 13x13; block: [стовпець, рядок, що стоїть]
var battles := {
	"drill": {name = "Навчальний двір", enemies = [["dummies", 6], ["dummies", 5], ["dummies", 6]], gold = 60, xp = 30, drill = true,
		army = [["reapers", 6], ["slingers", 5], ["foxes", 4], ["healers", 3]],
		intro = "Військо для навчання дає двір, твої воїни відпочивають. Втрат не буде.",
		shape = [[6, 6, 4.6, 6.2], [3, 8, 3.2, 3.2]], block = [[5, 5, "fence"], [6, 5, "fence"], [9, 7, "dummy"], [2, 6, "barrel"]]},
	"farm": {name = "Старий хутір", enemies = [["cinders", 6], ["embers", 5], ["cinders", 6]], gold = 200, xp = 110,
		intro = "На полі біля згорілого хутора никають тліючі. Колись це були місцеві косарі.",
		shape = [[6, 9, 5.6, 3.6], [8.5, 4.5, 4.2, 4.6], [3, 6, 3.4, 2.6]], block = [[6, 6, "wagon"], [7, 7, "hay"], [4, 5, "hay"], [9, 5, "hay"], [10, 7, "tree"], [8, 3, "hay"], [3, 8, "fence"], [2, 8, "fence"], [6, 9, "hay"]]},
	"bridge": {name = "Міст через Вільшу", enemies = [["cinders", 8], ["ash_slingers", 5], ["embers", 6], ["ash_walkers", 6]], gold = 300, xp = 170,
		intro = "Попільні пращники тримають північний берег. Без моста до застави не дістатися.",
		shape = [[6, 10.5, 3.4, 2.6], [3.6, 7, 3.6, 3.4], [8.6, 7, 3.6, 3.2], [6, 2.6, 5.4, 2.8]], block = [[6, 6, "rock"], [6, 7, "rock"], [5, 6, "rock"], [2, 5, "tree"], [9, 6, "log"], [10, 8, "rock"], [4, 3, "rock"], [8, 3, "log"]]},
	"fort": {name = "Сьома застава", enemies = [["ash_knights", 2], ["ash_archers", 3], ["ash_lord", 1], ["ash_walkers", 6], ["embers", 6]], gold = 600, xp = 320,
		intro = "Твоя застава. Твої мури. І той, хто тепер стоїть у брамі у твоєму обладунку.",
		shape = [[6, 9.5, 5.2, 3.4], [6, 6, 3.2, 3.0], [6, 2.8, 6.4, 3.2]], block = [[3, 6, "wall"], [4, 6, "wall"], [9, 6, "wall"], [8, 6, "wall"], [6, 5, "barrel"], [2, 3, "crate"], [10, 3, "crate"], [3, 9, "rock"], [9, 9, "barrel"]]},
}

# Записки: назва, текст
var notes := [
	["Клаптик щоденника", "«Третя ніч. Сокирник Лесь побачив у полі вогники й пішов дивитись. Вранці він повернувся сам. Тільки в очах у нього тепер теж вогники.»"],
	["Борг косаря", "«Винен Богданові Кременю дві лантухи вівса й одну правду. Овес віддам восени.»"],
	["Наказ по Сьомій заставі", "«Ворота після заходу сонця не відчиняти нікому. Навіть якщо стукає хтось свій. Особливо якщо стукає хтось свій. Капітанка Гарт.»"],
	["Лист без підпису", "«Воєвода не помер у вогні. Він розмовляв із ним. Я чув, як вогонь відповідав.»"],
	["Дитячий малюнок", "Рудий кінь, жінка з мечем і напис кривими літерами: «Ярина прийде»."],
	["Рецепт Оляни", "«Полин, деревій і трохи меду. Від ран допомагає, від суму ні.»"],
]

func power(id: String, n: int) -> float:
	var u: Dictionary = units[id]
	var d: float = (u.dmg[0] + u.dmg[1]) * 0.5
	var k := 1.25 if u.has("shots") else 1.0
	return n * sqrt(u.hp * d * (1.0 + 0.05 * u.atk) * (1.0 + 0.05 * u.def)) * k

func rating(mine: float, theirs: float) -> Array:
	var r := theirs / maxf(mine, 1.0)
	if r < 0.6: return ["Легкий бій", Color(0.5, 0.85, 0.45)]
	if r < 0.95: return ["Посильний бій", Color(0.75, 0.85, 0.4)]
	if r < 1.3: return ["Важкий бій", Color(1.0, 0.7, 0.3)]
	return ["Смертельна небезпека", Color(1.0, 0.35, 0.25)]
