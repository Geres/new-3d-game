extends Node
## Дані гри: загони, заклинання, бої, діалоги.

const VERSION := "1.3.0"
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
	"hero": {name = "Ярина Гарт", hp = 150, atk = 8, def = 5, dmg = [18, 26], spd = 4, init = 6, lead = 1, cost = 0, hero = true,
		trait_name = "Капітанка", trait_text = "Закляття читає сама, у свій хід. Якщо впаде, військо б'ється далі, а після бою вона знову на ногах.", col = Color(1.0, 0.78, 0.35),
		looks = [{}], idle = "Sword_Idle", walk = "Jog_Fwd", hit = "Sword_Regular_B"},
	# ---- друга земля ----
	"lampers": {name = "Ліхтарники", hp = 40, atk = 7, def = 6, dmg = [6, 9], spd = 3, init = 4, lead = 26, cost = 70,
		trait_name = "Світло в руках", trait_text = "Гартовані нічною вартою в Сутіні.", col = Color(1.0, 0.85, 0.45),
		looks = [{body = "Male_Noble", parts = ["Male_Noble_Body", "Male_Noble_Arms", "Male_Noble_Legs", "Male_Noble_Feet"], hide = ["Guards"], hair = ["Hair_Beard", "Hair_Buzzed"], hair_col = Color(0.2, 0.15, 0.12), tint = Color(0.6, 0.62, 0.75), right = ["Torch_Metal", HAND, G90, 1.2], left = SHIELD}],
		idle = "Idle_Torch", walk = "Jog_Fwd", hit = "Sword_Regular_B"},
	"stags": {name = "Лісові олені", hp = 62, atk = 8, def = 5, dmg = [9, 13], spd = 5, init = 6, lead = 42, cost = 120,
		trait_name = "Могутні роги", trait_text = "Швидкі та витривалі. Їх мало, зате кожен вартий трьох.", col = Color(0.75, 0.55, 0.35),
		looks = [{file = "Stag.gltf", scale = 0.42}], idle = "Idle", walk = "Gallop", hit = "Attack_Headbutt", beast = true},
	"shades": {name = "Тіні", hp = 24, atk = 4, def = 2, dmg = [3, 5], spd = 4, init = 5, lead = 16, cost = 0, ghost = true,
		trait_name = "Безтілесні", trait_text = "Постріли завдають їм на 25% менше шкоди.", col = Color(0.4, 0.75, 0.85),
		looks = [{body = "Male_Peasant", fog = true, hair = ["Hair_Buzzed"]}, {body = "Female_Peasant", fog = true, hair = ["Hair_Long"]}], idle = "Zombie_Idle", walk = "Walk", hit = "Zombie_Scratch"},
	"fog_hounds": {name = "Мряки", hp = 26, atk = 6, def = 2, dmg = [4, 7], spd = 5, init = 7, lead = 22, cost = 0, ghost = true,
		trait_name = "Наскок", trait_text = "На їхню атаку не можна відповісти.", col = Color(0.35, 0.65, 0.8),
		looks = [{file = "Wolf.gltf", scale = 0.42, fog = true}], idle = "Idle", walk = "Gallop", hit = "Attack", beast = true},
	"weavers": {name = "Ткалі туману", hp = 26, atk = 6, def = 3, dmg = [4, 7], spd = 2, init = 4, lead = 30, cost = 0, shots = 8, range = 6, magic = true,
		trait_name = "Нитки мряки", trait_text = "Їхні чари не зважають на захист.", col = Color(0.55, 0.6, 0.95),
		looks = [{body = "Female_Ranger", fog = true}], idle = "Idle", walk = "Walk", hit = "Punch_Cross", shoot = "Spell_Simple_Shoot"},
	"fog_guards": {name = "Сутінна варта", hp = 64, atk = 9, def = 9, dmg = [9, 13], spd = 3, init = 3, lead = 60, cost = 0,
		trait_name = "Іржаві щити", trait_text = "Стріли завдають їм на 35% менше шкоди.", col = Color(0.45, 0.6, 0.75),
		looks = [{body = "Male_Knight_Cloth", fog = true, right = SWORD, left = SHIELD}], idle = "Idle_Shield", walk = "Walk", hit = "Sword_Regular_A"},
	"fog_lady": {name = "Пані Сутінь", hp = 300, atk = 10, def = 6, dmg = [16, 24], spd = 3, init = 6, lead = 400, cost = 0, boss = true, regen = 18,
		trait_name = "Живиться туманом", trait_text = "Щораунду відновлює 18 здоров'я.", col = Color(0.6, 0.8, 1.0),
		looks = [{body = "Female_Ranger", hide = ["Pauldrons"], fog = true, right = ["@staff", HAND, G90, 1.25], scale = 1.5}], idle = "Idle", walk = "Walk", hit = "Sword_Regular_C"},
	# ---- третя земля, ніч і великі істоти ----
	"huskies": {name = "Їздові пси", hp = 30, atk = 6, def = 4, dmg = [5, 8], spd = 6, init = 8, lead = 20, cost = 48,
		trait_name = "Наскок", trait_text = "Вороги не відповідають на їхню атаку.", col = Color(0.75, 0.82, 0.9),
		looks = [{file = "Husky.gltf", scale = 0.36}], idle = "Idle", walk = "Gallop", hit = "Attack", beast = true},
	"bulls": {name = "Гірські тури", hp = 120, atk = 9, def = 8, dmg = [15, 22], spd = 4, init = 5, lead = 75, cost = 240, big = 3,
		trait_name = "Важка хода", trait_text = "Великі звірі: кожен вартий цілого загону.", col = Color(0.6, 0.45, 0.35),
		looks = [{file = "Bull.gltf", scale = 0.4}], idle = "Idle", walk = "Walk", hit = "Attack_Headbutt", beast = true},
	"yetis": {name = "Сніголюди", hp = 260, atk = 11, def = 9, dmg = [30, 42], spd = 3, init = 3, lead = 130, cost = 520, big = 2,
		trait_name = "Велетень", trait_text = "Удар зачіпає всіх ворогів поруч: 40% шкоди.", col = Color(0.7, 0.85, 1.0),
		looks = [{file = "Yeti.gltf", scale = 1.05}], idle = "Idle", walk = "Walk", hit = "Punch", react = "HitReact", beast = true},
	"night_hags": {name = "Нічниці", hp = 30, atk = 6, def = 4, dmg = [5, 8], spd = 3, init = 5, lead = 28, cost = 0, shots = 6, range = 6, magic = true, ghost = true,
		trait_name = "Лихі сни", trait_text = "Їхні чари не зважають на захист.", col = Color(0.55, 0.5, 0.9),
		looks = [{body = "Female_Ranger", fog = true, hair = ["Hair_Long"], hide = ["Hood", "Pauldrons"]}], idle = "Idle", walk = "Walk", hit = "Punch_Cross", shoot = "Spell_Simple_Shoot"},
	"werewolves": {name = "Вовкулаки", hp = 70, atk = 9, def = 5, dmg = [11, 17], spd = 5, init = 7, lead = 50, cost = 0, regen = 12,
		trait_name = "Місячна кров", trait_text = "Щораунду гоять рани: 12 здоров'я.", col = Color(0.5, 0.4, 0.4),
		looks = [{file = "Wolf.gltf", scale = 0.6, dark = true}], idle = "Idle", walk = "Gallop", hit = "Attack", beast = true},
	"frost_walkers": {name = "Змерзлі", hp = 42, atk = 7, def = 5, dmg = [6, 9], spd = 2, init = 2, lead = 24, cost = 0,
		trait_name = "Крижана плоть", trait_text = "Повільні, але витривалі.", col = Color(0.6, 0.85, 1.0),
		looks = [{body = "Male_Peasant", frost = true, hair = ["Hair_Beard"]}, {body = "Female_Peasant", frost = true, hair = ["Hair_Bob"]}], idle = "Zombie_Idle", walk = "Zombie_Walk_Fwd", hit = "Zombie_Scratch"},
	"frost_hounds": {name = "Хуги", hp = 38, atk = 8, def = 4, dmg = [7, 11], spd = 6, init = 8, lead = 30, cost = 0,
		trait_name = "Наскок", trait_text = "На їхню атаку не можна відповісти.", col = Color(0.65, 0.88, 1.0),
		looks = [{file = "Wolf.gltf", scale = 0.44, frost = true}], idle = "Idle", walk = "Gallop", hit = "Attack", beast = true},
	"frost_archers": {name = "Крижані стрільці", hp = 40, atk = 9, def = 5, dmg = [7, 11], spd = 3, init = 5, lead = 36, cost = 0, shots = 10, range = 7,
		trait_name = "Постріл", trait_text = "Стріляють здалеку. Далі 7 гексів і впритул шкода вдвічі менша.", col = Color(0.5, 0.75, 1.0),
		looks = [{body = "Female_Ranger", frost = true, left = BOW}], idle = "Idle", walk = "Jog_Fwd", hit = "Punch_Cross", shoot = "OverhandThrow"},
	"frost_guards": {name = "Крижана варта", hp = 95, atk = 11, def = 12, dmg = [13, 19], spd = 3, init = 3, lead = 80, cost = 0,
		trait_name = "Крижані щити", trait_text = "Стріли завдають їм на 35% менше шкоди.", col = Color(0.45, 0.7, 0.95),
		looks = [{body = "Male_Knight_Cloth", frost = true, right = SWORD, left = SHIELD}], idle = "Idle_Shield", walk = "Walk", hit = "Sword_Regular_A"},
	"ice_giant": {name = "Велетень Кряжу", hp = 520, atk = 13, def = 9, dmg = [34, 48], spd = 3, init = 2, lead = 600, cost = 0, boss = true, giant = true,
		trait_name = "Велетень", trait_text = "Удар зачіпає всіх поруч: 40% шкоди. Поранений наполовину, б'є на 30% сильніше.", col = Color(0.55, 0.85, 1.0),
		looks = [{file = "Yeti.gltf", scale = 1.75, frost = true}], idle = "Idle", walk = "Walk", hit = "Punch", react = "HitReact", beast = true},
	"frost_prince": {name = "Князь Морозяр", hp = 560, atk = 14, def = 11, dmg = [28, 40], spd = 4, init = 7, lead = 700, cost = 0, boss = true, regen = 20,
		trait_name = "Крижане серце", trait_text = "Щораунду відновлює 20 здоров'я. Поранений наполовину, б'є на 30% сильніше.", col = Color(0.5, 0.85, 1.0),
		looks = [{body = "Male_Knight_Cloth", frost = true, right = ["Sword_Bronze", HAND, G90, 1.5], left = ["Shield_Wooden", Vector3(0, 0.05, 0), GL, 1.3], scale = 1.6}], idle = "Sword_Idle", walk = "Walk", hit = "Sword_Regular_C"},
}
var recruits := ["reapers", "slingers", "foxes", "healers", "militia", "wolves", "archers", "swords", "runists"]
var recruits_city := ["reapers", "slingers", "healers", "militia", "lampers", "stags", "archers", "swords", "runists"]
var recruits_snow := ["militia", "archers", "swords", "healers", "runists", "huskies", "bulls", "yetis", "lampers"]
var recruits_camp := ["reapers", "slingers", "foxes", "healers", "militia", "wolves"]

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
	"lampers": {id = "flash", name = "Спалах", icon = "campfire", kind = "self", cd = 3, fin = false, text = "Вороги поруч засліплені: б'ють на 20% слабше, а в наступний хід ідуть удвічі менше."},
	"stags": {id = "dash", name = "Розгін", icon = "arrow_clockwise", kind = "self", cd = 3, fin = false, text = "Загін отримує ще 3 кроки цього ходу."},
	"weavers": {id = "daze", name = "Сповити", icon = "hourglass", kind = "enemy", cd = 4, fin = true, ranged = true, text = "70% шкоди, і ціль у наступний хід проходить удвічі менше."},
	"hero": {id = "rally", name = "Наказ", icon = "award", kind = "self", cd = 3, fin = false, text = "Союзники в межах 4 гексів і сама Ярина до кінця раунду завдають на 25% більше шкоди."},
	"huskies": {id = "dash", name = "Ривок", icon = "arrow_clockwise", kind = "self", cd = 3, fin = false, text = "Загін отримує ще 3 кроки цього ходу."},
	"bulls": {id = "dash", name = "Розгін", icon = "arrow_clockwise", kind = "self", cd = 3, fin = false, text = "Загін отримує ще 3 кроки цього ходу."},
	"yetis": {id = "cleave", name = "Помах лапи", icon = "hand", kind = "passive", cd = 0, fin = false, text = "Кожен удар зачіпає всіх ворогів поруч: 40% шкоди."},
	"ice_giant": {id = "cleave", name = "Помах лапи", icon = "hand", kind = "passive", cd = 0, fin = false, text = "Кожен удар зачіпає всіх поруч: 40% шкоди."},
	"frost_archers": {id = "volley", name = "Залп", icon = "bow", kind = "enemy", cd = 4, fin = true, ranged = true, text = "Стріли накривають ціль і всіх поруч із нею."},
	"night_hags": {id = "daze", name = "Сонний морок", icon = "hourglass", kind = "enemy", cd = 4, fin = true, ranged = true, text = "70% шкоди, і ціль у наступний хід проходить удвічі менше."},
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
	"farm": {name = "Старий хутір", enemies = [["cinders", 6], ["embers", 5], ["cinders", 6]], gold = 200, xp = 110, loot = "g_brac",
		intro = "На полі біля згорілого хутора никають тліючі. Колись це були місцеві косарі.",
		shape = [[6, 9, 5.6, 3.6], [8.5, 4.5, 4.2, 4.6], [3, 6, 3.4, 2.6]], block = [[6, 6, "wagon"], [7, 7, "hay"], [4, 5, "hay"], [9, 5, "hay"], [10, 7, "tree"], [8, 3, "hay"], [3, 8, "fence"], [2, 8, "fence"], [6, 9, "hay"]]},
	"bridge": {name = "Міст через Вільшу", enemies = [["cinders", 8], ["ash_slingers", 5], ["embers", 6], ["ash_walkers", 6]], gold = 300, xp = 170, loot = "h_hood",
		intro = "Попільні пращники тримають північний берег. Без моста до застави не дістатися.",
		shape = [[6, 10.5, 3.4, 2.6], [3.6, 7, 3.6, 3.4], [8.6, 7, 3.6, 3.2], [6, 2.6, 5.4, 2.8]], block = [[6, 6, "rock"], [6, 7, "rock"], [5, 6, "rock"], [2, 5, "tree"], [9, 6, "log"], [10, 8, "rock"], [4, 3, "rock"], [8, 3, "log"]]},
	"fort": {name = "Сьома застава", enemies = [["ash_knights", 2], ["ash_archers", 3], ["ash_lord", 1], ["ash_walkers", 6], ["embers", 6]], gold = 600, xp = 320, loot = "b_seven",
		intro = "Твоя застава. Твої мури. І той, хто тепер стоїть у брамі у твоєму обладунку.",
		shape = [[6, 9.5, 5.2, 3.4], [6, 6, 3.2, 3.0], [6, 2.8, 6.4, 3.2]], block = [[3, 6, "wall"], [4, 6, "wall"], [9, 6, "wall"], [8, 6, "wall"], [6, 5, "barrel"], [2, 3, "crate"], [10, 3, "crate"], [3, 9, "rock"], [9, 9, "barrel"]]},
	"c_gate": {name = "Південна брама", land = "city", enemies = [["shades", 6], ["fog_hounds", 4], ["shades", 6]], gold = 320, xp = 160, loot = "f_iron",
		intro = "Тіні городян досі стоять у черзі до брами. Вони не знають, що місто вже впало.",
		shape = [[6, 9.5, 4.6, 3.6], [6, 3, 5.6, 3.4], [4, 6, 3.0, 2.6]], block = [[6, 6, "wagon"], [7, 6, "crate"], [3, 9, "barrel"], [9, 3, "crate"], [4, 3, "wall"], [8, 9, "crate"]]},
	"c_stairs": {name = "Сходи ткачів", land = "city", enemies = [["weavers", 3], ["shades", 6], ["weavers", 3], ["fog_guards", 2]], gold = 380, xp = 200, loot = "g_seven",
		intro = "Ткалі стоять на верхній терасі й бачать усе внизу. Нагору ведуть лише сходи.",
		shape = [[6, 6, 7.2, 7.4]], block = [[4, 10, "crate"], [8, 10, "barrel"], [6, 9, "wagon"], [2, 3, "barrel"], [10, 3, "crate"]]},
	"c_crypt": {name = "Зала Ліхтаря", land = "crypt", enemies = [["fog_guards", 3], ["weavers", 3], ["shades", 7], ["fog_hounds", 3]], gold = 300, xp = 200, loot = "a_lamp",
		intro = "Ліхтар сходу ще жевріє. Його стережуть ті, хто колись запалював.",
		shape = [[6, 6, 5.0, 6.6]], block = [[4, 6, "pillar"], [8, 6, "pillar"], [4, 3, "pillar"], [8, 9, "pillar"]]},
	"c_lady": {name = "Верхня площа", land = "city", enemies = [["fog_guards", 3], ["weavers", 4], ["fog_lady", 1], ["fog_hounds", 5], ["shades", 7]], gold = 800, xp = 360, loot = "w_fog",
		intro = "Вона ткала туман, щоб сховати місто від вогню. А потім забула, як зупинитися.",
		shape = [[6, 9.6, 5.6, 3.4], [6, 3.6, 6.4, 4.0], [2.6, 6.5, 2.4, 3.0], [9.6, 6.5, 2.4, 3.0]], block = [[6, 6, "fountain"], [5, 6, "rock"], [7, 6, "rock"], [3, 3, "pillar"], [9, 3, "pillar"], [3, 9, "crate"], [9, 9, "barrel"]]},
}

# Нічні напади, гори та штурм замку
func _init() -> void: battles.merge({
	"n_field": {name = "Нічне поле", night = true, enemies = [["night_hags", 3], ["ash_wolves", 3], ["night_hags", 3]], gold = 160, xp = 90,
		intro = "Удень тут пасуться коні. Уночі коні сюди не йдуть, і тепер зрозуміло чому.",
		shape = [[6, 6, 5.6, 6.2]], block = [[4, 6, "rock"], [8, 5, "hay"], [6, 8, "log"], [9, 8, "rock"]]},
	"n_wood": {name = "Галявина вовкулак", night = true, enemies = [["werewolves", 2], ["wolves", 5], ["werewolves", 2]], gold = 220, xp = 120,
		intro = "Місяць зійшов, і мисливці скинули чоботи. На чотирьох лапах їм зручніше.",
		shape = [[6, 6, 5.8, 6.0]], block = [[3, 5, "tree"], [9, 6, "tree"], [6, 6, "rock"], [5, 9, "log"]]},
	"s_pass": {name = "Перевал Хуг", land = "snow", enemies = [["frost_walkers", 7], ["frost_hounds", 5], ["frost_archers", 3], ["frost_walkers", 7]], gold = 460, xp = 240, loot = "x_feather",
		intro = "Вітер тут має зуби. І чотири лапи.",
		shape = [[6, 9.6, 5.4, 3.4], [6, 3.4, 6.0, 3.8], [4, 6.5, 3.2, 2.4]], block = [[6, 6, "ice"], [7, 6, "ice"], [3, 3, "ice"], [9, 8, "rock"], [5, 9, "ice"], [9, 3, "log"]]},
	"s_lake": {name = "Замерзле озеро", land = "snow", enemies = [["frost_archers", 4], ["ice_giant", 1], ["frost_walkers", 7], ["frost_archers", 3]], gold = 560, xp = 280, loot = "x_root",
		intro = "Те, що ти прийняла за скелю посеред озера, щойно підвелося.",
		shape = [[6, 6, 6.6, 6.6]], block = [[4, 7, "ice"], [8, 7, "ice"], [6, 9, "ice"], [2, 5, "ice"], [10, 5, "ice"]]},
	"s_wall": {name = "Штурм: брама", land = "snow", enemies = [["frost_guards", 3], ["frost_archers", 4], ["frost_guards", 3], ["frost_hounds", 5]], gold = 400, xp = 200,
		intro = "Замок Білий Іклан. Три бої поспіль: брама, двір і тронна тераса. Між ними не наймеш нікого, а мана не відновиться.",
		shape = [[6, 9.4, 6.2, 3.8], [6, 4, 4.4, 4.6]], block = [[3, 6, "wall"], [2, 6, "wall"], [9, 6, "wall"], [10, 6, "wall"], [5, 9, "ice"], [8, 10, "crate"]]},
	"s_yard": {name = "Штурм: двір", land = "snow", enemies = [["frost_walkers", 7], ["ice_giant", 1], ["frost_archers", 4], ["frost_guards", 2]], gold = 500, xp = 240,
		intro = "За брамою чекає сторож двору. Мури розраховані на його зріст.",
		shape = [[6, 6, 6.4, 6.6]], block = [[4, 4, "pillar"], [8, 4, "pillar"], [4, 8, "pillar"], [8, 8, "pillar"], [6, 6, "fountain"]]},
	"s_throne": {name = "Штурм: тронна тераса", land = "snow", enemies = [["frost_guards", 3], ["frost_archers", 5], ["frost_prince", 1], ["frost_hounds", 5], ["frost_guards", 3]], gold = 1200, xp = 500, loot = "x_frost",
		intro = "«Я не прошу вас мерзнути, капітанко. Я лише прошу не рухатися. Довго. Завжди.»",
		shape = [[6, 9.4, 5.8, 3.8], [6, 3.6, 6.4, 4.2]], block = [[3, 6, "pillar"], [9, 6, "pillar"], [4, 3, "ice"], [8, 3, "ice"], [6, 7, "ice"]]},
	})

# Записки: назва, текст
var notes := [
	["Клаптик щоденника", "«Третя ніч. Сокирник Лесь побачив у полі вогники й пішов дивитись. Вранці він повернувся сам. Тільки в очах у нього тепер теж вогники.»"],
	["Борг косаря", "«Винен Богданові Кременю дві лантухи вівса й одну правду. Овес віддам восени.»"],
	["Наказ по Сьомій заставі", "«Ворота після заходу сонця не відчиняти нікому. Навіть якщо стукає хтось свій. Особливо якщо стукає хтось свій. Капітанка Гарт.»"],
	["Лист без підпису", "«Воєвода не помер у вогні. Він розмовляв із ним. Я чув, як вогонь відповідав.»"],
	["Дитячий малюнок", "Рудий кінь, жінка з мечем і напис кривими літерами: «Ярина прийде»."],
	["Оголошення на брамі", "«Через туман браму зачинено до ранку.» Нижче іншою рукою: «Якого саме ранку?»"],
	["Рахунок ткачихи", "«Сувій мряки, один. Сувій мряки, сто. Сувій мряки, скільки треба.»"],
	["Лист до доньки", "«Не бійся тіней у вікнах. То сусіди. Вони просто забули, як заходити додому.»"],
	["Заповіт ліхтарника", "«Плити пам'ятають порядок, у якому ми гасили світло: вогонь, щит, корона, череп.»"],
	["Нотатки каменяра", "«Синій веде до фіалкового. Червоний веде до скарбу. Зелений веде до лайки.»"],
	["Листок із табору", "«Удень сплю, вночі слухаю. Щось ходить полем і рахує наші намети. Щоразу виходить на один більше.»"],
	["Креслення лінзи", "«Промінь ходить лише прямо. Лінза лише повертає. А от фіалкова лінза ще й сперечається з кольором.»"],
	["Наказ князя", "«Брама. Двір. Тераса. Хто пройде всі три, того я вислухаю. Морозяр.»"],
	["Рецепт Оляни", "«Полин, деревій і трохи меду. Від ран допомагає, від суму ні.»"],
]

# ---------- спорядження ----------
const SLOTS := {weapon = "Зброя", head = "Голова", body = "Обладунок", hands = "Руки", feet = "Взуття", belt = "Пояс", ring = "Перстень", amulet = "Амулет", relic = "Артефакт",
	h_saddle = "Сідло", h_bridle = "Вуздечка", h_shoes = "Підкови", h_cloth = "Попона", h_relic = "Кінський оберіг"}
# слот, вид речі, назва, чий, піктограма порожнього
const EQ := [["weapon", "weapon", "Зброя", 0, "sword"], ["head", "head", "Голова", 0, "crown_b"], ["body", "body", "Обладунок", 0, "shield"], ["hands", "hands", "Руки", 0, "hand"], ["feet", "feet", "Взуття", 0, "chess_knight"], ["belt", "belt", "Пояс", 0, "structure_wall"],
	["amulet", "amulet", "Амулет", 0, "award"], ["ring", "ring", "Перстень I", 0, "dollar"], ["ring2", "ring", "Перстень II", 0, "dollar"], ["relic1", "relic", "Артефакт I", 0, "puzzle"], ["relic2", "relic", "Артефакт II", 0, "puzzle"], ["relic3", "relic", "Артефакт III", 0, "puzzle"],
	["h_saddle", "h_saddle", "Сідло", 1, "chess_knight"], ["h_bridle", "h_bridle", "Вуздечка", 1, "arrow_clockwise"], ["h_shoes", "h_shoes", "Підкови", 1, "resource_wood"], ["h_cloth", "h_cloth", "Попона", 1, "structure_tower"], ["h_relic", "h_relic", "Кінський оберіг", 1, "puzzle"]]
const RARITY := [["звичайне", Color(0.8, 0.78, 0.74)], ["добре", Color(0.45, 0.8, 0.45)], ["рідкісне", Color(0.4, 0.65, 1.0)], ["легендарне", Color(1.0, 0.65, 0.25)]]
const STAT_NAMES := {atk = "Атака", def = "Захист", magic = "Магія", mana_max = "Мана", lead = "Лідерство", hp = "Здоров'я Ярини", dmg = "Удар Ярини", spd = "Хід Ярини", init = "Черга Ярини", regen = "Загоєння за раунд", ride = "Швидкість коня", spoils = "Золото за бої"}
# look: outfit + частини + колір + metal; для зброї — модель, колір, масштаб
var items := {
	"w_captain": {name = "Меч капітанки", slot = "weapon", rar = 0, price = 60, icon = "sword", stats = {atk = 1}, look = ["Sword_Bronze", Color.WHITE, 1.0]},
	"w_axe": {name = "Сокира лісоруба", slot = "weapon", rar = 0, price = 160, icon = "sword", stats = {atk = 3}, look = ["Axe_Bronze", Color.WHITE, 1.0]},
	"w_spear": {name = "Спис дозорця", slot = "weapon", rar = 1, price = 210, icon = "sword", stats = {atk = 2, def = 2}, look = ["@spear", Color.WHITE, 1.0]},
	"w_staff": {name = "Посох відуна", slot = "weapon", rar = 1, price = 260, icon = "puzzle", stats = {magic = 2, mana_max = 4}, look = ["@staff", Color.WHITE, 1.0]},
	"w_seven": {name = "Меч Сьомої застави", slot = "weapon", rar = 2, price = 420, icon = "sword", set = "seven", stats = {atk = 4, lead = 5}, look = ["Sword_Bronze", Color(1.0, 0.72, 0.6), 1.15]},
	"w_fog": {name = "Клинок Сутіні", slot = "weapon", rar = 3, price = 700, icon = "sword", set = "fog", stats = {atk = 5, magic = 2}, look = ["Sword_Bronze", Color(0.5, 0.8, 1.3), 1.2], text = "Холодний на дотик. Туман розступається перед ним."},
	"h_hood": {name = "Лісовий каптур", slot = "head", rar = 0, price = 70, icon = "crown_b", stats = {def = 1}, look = ["Female_Ranger", ["Hood"], Color(0.75, 0.7, 0.5), false]},
	"h_seven": {name = "Каптур застави", slot = "head", rar = 2, price = 300, icon = "crown_b", set = "seven", stats = {def = 2, lead = 4}, look = ["Female_Ranger", ["Hood"], Color(1.0, 0.4, 0.35), false]},
	"h_fog": {name = "Серпанок", slot = "head", rar = 2, price = 320, icon = "crown_b", set = "fog", stats = {magic = 2, mana_max = 3}, look = ["Female_Ranger", ["Hood"], Color(0.5, 0.7, 1.2), false]},
	"b_leather": {name = "Шкірянка капітанки", slot = "body", rar = 0, price = 60, icon = "shield", stats = {def = 1}, look = ["Female_Ranger", ["_Body", "_Legs", "Pauldrons"], Color(1.0, 0.55, 0.5), false]},
	"b_mail": {name = "Кольчуга Кременя", slot = "body", rar = 1, price = 280, icon = "shield", stats = {def = 3}, look = ["Female_Ranger", ["_Body", "_Legs", "Pauldrons"], Color(1.5, 1.35, 1.6), true]},
	"b_guard": {name = "Броня нічної варти", slot = "body", rar = 2, price = 460, icon = "shield", stats = {def = 5}, look = ["Female_Ranger", ["_Body", "_Legs", "Pauldrons"], Color(0.6, 0.8, 1.6), true]},
	"b_seven": {name = "Обладунок Сьомої застави", slot = "body", rar = 2, price = 480, icon = "shield", set = "seven", stats = {def = 4, lead = 6}, look = ["Female_Ranger", ["_Body", "_Legs", "Pauldrons"], Color(1.9, 1.0, 0.75), true]},
	"g_brac": {name = "Кріплені наручі", slot = "hands", rar = 0, price = 110, icon = "hand", stats = {atk = 1, def = 1}, look = ["Female_Ranger", ["_Arms"], Color(0.9, 0.75, 0.6), false]},
	"g_seven": {name = "Наручі застави", slot = "hands", rar = 2, price = 300, icon = "hand", set = "seven", stats = {atk = 2, lead = 4}, look = ["Female_Ranger", ["_Arms"], Color(1.9, 1.0, 0.75), true]},
	"g_fog": {name = "Рукавиці ткалі", slot = "hands", rar = 2, price = 310, icon = "hand", set = "fog", stats = {magic = 2, mana_max = 2}, look = ["Female_Ranger", ["_Arms"], Color(0.5, 0.7, 1.4), false]},
	"f_boots": {name = "Дорожні чоботи", slot = "feet", rar = 0, price = 40, icon = "chess_knight", stats = {}, look = ["Female_Ranger", ["_Feet"], Color(1.0, 0.55, 0.5), false], text = "Пройшли з Яриною від застави."},
	"f_iron": {name = "Окуті чоботи", slot = "feet", rar = 1, price = 220, icon = "chess_knight", stats = {def = 2}, look = ["Female_Ranger", ["_Feet"], Color(1.4, 1.3, 1.6), true]},
	"r_moon": {name = "Місячний перстень", slot = "ring", rar = 1, price = 190, icon = "flask_half", stats = {mana_max = 5}},
	"r_blood": {name = "Перстень найманки", slot = "ring", rar = 2, price = 330, icon = "skull", stats = {atk = 3}},
	"a_ember": {name = "Жарина на шнурку", slot = "amulet", rar = 1, price = 240, icon = "fire", stats = {magic = 1, atk = 1}},
	"a_oath": {name = "Присяжний знак", slot = "amulet", rar = 2, price = 360, icon = "award", set = "seven", stats = {lead = 10}},
	"a_lamp": {name = "Ліхтар сходу", slot = "amulet", rar = 3, price = 600, icon = "campfire", set = "fog", stats = {magic = 2, lead = 8}, text = "Поки він горить, туман тримається на відстані."},
	# пояси й артефакти
	"t_belt": {name = "Пояс мандрівниці", slot = "belt", rar = 0, price = 90, icon = "structure_wall", stats = {hp = 25}},
	"t_iron": {name = "Кований пояс", slot = "belt", rar = 1, price = 240, icon = "structure_wall", stats = {def = 2, hp = 35}},
	"t_frost": {name = "Пояс із білого хутра", slot = "belt", rar = 2, price = 420, icon = "structure_wall", set = "frost", stats = {hp = 60, regen = 6}},
	"r_frost": {name = "Крижаний перстень", slot = "ring", rar = 2, price = 400, icon = "flask_half", set = "frost", stats = {magic = 2, def = 2}},
	"r_hunter": {name = "Перстень слідопитки", slot = "ring", rar = 1, price = 180, icon = "bow", stats = {init = 2, atk = 1}},
	"x_spark": {name = "Серце жару", slot = "relic", rar = 2, price = 380, icon = "fire", stats = {magic = 2, dmg = 4}, text = "Тепле навіть у річці."},
	"x_tear": {name = "Сльоза Вільші", slot = "relic", rar = 1, price = 220, icon = "flask_full", stats = {mana_max = 6}},
	"x_fang": {name = "Зуб вовкулаки", slot = "relic", rar = 1, price = 240, icon = "skull", stats = {atk = 2, dmg = 3}},
	"x_coin": {name = "Щаслива монета", slot = "relic", rar = 1, price = 200, icon = "dollar", stats = {spoils = 15}},
	"x_glass": {name = "Пісочний годинник", slot = "relic", rar = 2, price = 340, icon = "hourglass", stats = {init = 3, spd = 1}},
	"x_crown": {name = "Уламок корони", slot = "relic", rar = 2, price = 420, icon = "crown_a", stats = {lead = 14}},
	"x_feather": {name = "Перо сойки", slot = "relic", rar = 2, price = 360, icon = "arrow_clockwise", stats = {spd = 1, init = 2, atk = 1}},
	"x_root": {name = "Корінь старого дуба", slot = "relic", rar = 3, price = 560, icon = "resource_wood", stats = {hp = 70, regen = 12}, text = "Росте досі, тільки дуже повільно."},
	"x_lens": {name = "Фіалкова лінза", slot = "relic", rar = 3, price = 600, icon = "exploding", stats = {magic = 3, mana_max = 6}, text = "Сперечається з кольорами."},
	"x_frost": {name = "Крижане серце", slot = "relic", rar = 3, price = 900, icon = "suit_hearts", set = "frost", stats = {magic = 3, dmg = 8, hp = 40}, text = "Морозяр носив його замість свого."},
	# спорядження коня
	"p_saddle": {name = "Дорожнє сідло", slot = "h_saddle", rar = 0, price = 40, icon = "chess_knight", stats = {ride = 5}, col = Color(0.28, 0.13, 0.08)},
	"p_saddle2": {name = "Сідло дозорця", slot = "h_saddle", rar = 1, price = 230, icon = "chess_knight", stats = {ride = 10, lead = 5}, col = Color(0.5, 0.3, 0.12)},
	"p_saddle3": {name = "Сідло вітру", slot = "h_saddle", rar = 2, price = 420, icon = "chess_knight", set = "wind", stats = {ride = 15, init = 2}, col = Color(0.2, 0.3, 0.5)},
	"p_bridle": {name = "Вуздечка з дзвіночками", slot = "h_bridle", rar = 0, price = 90, icon = "arrow_clockwise", stats = {ride = 5, spoils = 5}},
	"p_bridle2": {name = "Вуздечка вітру", slot = "h_bridle", rar = 2, price = 340, icon = "arrow_clockwise", set = "wind", stats = {ride = 10, spd = 1}},
	"p_shoes": {name = "Підкови коваля", slot = "h_shoes", rar = 0, price = 110, icon = "resource_wood", stats = {ride = 10}},
	"p_shoes2": {name = "Підкови вітру", slot = "h_shoes", rar = 2, price = 360, icon = "resource_wood", set = "wind", stats = {ride = 20}},
	"p_cloth": {name = "Попона застави", slot = "h_cloth", rar = 1, price = 210, icon = "structure_tower", stats = {def = 1, lead = 6}, col = Color(0.6, 0.12, 0.1)},
	"p_cloth2": {name = "Хутряна попона", slot = "h_cloth", rar = 2, price = 380, icon = "structure_tower", set = "wind", stats = {hp = 40, def = 1}, col = Color(0.75, 0.78, 0.82)},
	"p_bell": {name = "Срібний дзвоник", slot = "h_relic", rar = 1, price = 260, icon = "award", stats = {magic = 1, spoils = 10}},
	"p_mane": {name = "Пасмо гриви вітру", slot = "h_relic", rar = 3, price = 640, icon = "puzzle", stats = {ride = 15, lead = 10, spd = 1}, text = "Кажуть, той кінь і досі біжить."},
}
var sets := {
	"frost": {name = "Серце зими", bonus = {2: {hp = 40, magic = 1}, 3: {dmg = 8, magic = 3, regen = 10}}},
	"wind": {name = "Кінь вітру", bonus = {2: {lead = 6}, 4: {spd = 1, lead = 12, ride = 10}}},
	"seven": {name = "Сьома застава", bonus = {2: {def = 1, lead = 4}, 4: {atk = 3, lead = 8}}},
	"fog": {name = "Туман Сутіні", bonus = {2: {mana_max = 4}, 4: {magic = 3, mana_max = 6}}},
}

func stat_text(st: Dictionary) -> String:
	var o := []
	for k in st: o.append("%s +%d%s" % [STAT_NAMES[k], st[k], "%" if k in ["ride", "spoils"] else ""])
	return ", ".join(o)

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
