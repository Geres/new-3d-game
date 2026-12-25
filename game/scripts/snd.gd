extends Node
## Музика та звуки.
var _m: AudioStreamPlayer
var _now := ""
var _pool: Array[AudioStreamPlayer] = []
var _cache := {}

func _ready() -> void:
	process_mode = PROCESS_MODE_ALWAYS
	_m = AudioStreamPlayer.new()
	add_child(_m)
	for i in 10:
		var p := AudioStreamPlayer.new()
		add_child(p); _pool.append(p)

func apply() -> void:
	_m.volume_db = linear_to_db(maxf(G.cfg.music * 0.6, 0.0001))

func music(n: String) -> void:
	apply()
	if n == _now: return
	_now = n
	var st: AudioStreamOggVorbis = load("res://assets/music/%s.ogg" % n)
	st.loop = n != "victory"
	_m.stream = st
	_m.play()

## Назва або група: "step" — випадковий із варіантів.
const SETS := {step = ["footstep_grass_000", "footstep_grass_001", "footstep_grass_002", "footstep_grass_003", "footstep_grass_004"],
	hoof = ["impactSoft_medium_000", "impactSoft_medium_001", "impactSoft_medium_002"],
	blade = ["knifeSlice", "knifeSlice2", "impactMetal_medium_000", "impactMetal_medium_001", "impactMetal_medium_002"],
	hurt = ["impactPunch_medium_000", "impactPunch_medium_001", "impactPunch_medium_002"], fall = ["impactSoft_heavy_000", "impactSoft_heavy_001"],
	bow = ["drawKnife1", "drawKnife2"], arrow = ["impactWood_light_000", "impactWood_light_001"], coins = ["handleCoins", "handleCoins2"],
	page = ["bookFlip1", "bookFlip2", "bookFlip3"], click = ["click_001", "click_002"], move = ["select_001"], error = ["error_004"],
	ok = ["confirmation_001"], magic = ["glass_001", "glass_002"], fire = ["impactMining_000", "impactMining_001"], chest = ["creak1"],
	open = ["bookOpen"], close = ["bookClose"], horn = ["impactBell_heavy_000"], turn = ["pluck_001"], cloth = ["cloth1", "cloth2"], wood = ["impactPlank_medium_000"]}

func play(n: String, vol := 1.0, pitch := 1.0) -> void:
	var nm: String = SETS[n].pick_random() if SETS.has(n) else n
	if not _cache.has(nm):
		_cache[nm] = load("res://assets/sfx/%s.ogg" % nm)
	for p in _pool:
		if not p.playing:
			p.stream = _cache[nm]
			p.volume_db = linear_to_db(maxf(vol * G.cfg.sfx, 0.0001))
			p.pitch_scale = pitch * randf_range(0.94, 1.06)
			p.play()
			return
