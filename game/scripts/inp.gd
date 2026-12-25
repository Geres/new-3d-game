extends Node
## Керування: клавіатура з мишею та геймпад. Підказки змінюються під пристрій.
signal device_changed
var pad := false

func _k(a: String, keys: Array, btn := -1, axis := -1, dir := 1.0, mouse := 0) -> void:
	if not InputMap.has_action(a): InputMap.add_action(a, 0.25)
	for k in keys:
		var e := InputEventKey.new(); e.physical_keycode = k; InputMap.action_add_event(a, e)
	if btn >= 0:
		var b := InputEventJoypadButton.new(); b.button_index = btn; b.device = -1; InputMap.action_add_event(a, b)
	if axis >= 0:
		var j := InputEventJoypadMotion.new(); j.axis = axis; j.axis_value = dir; j.device = -1; InputMap.action_add_event(a, j)
	if mouse > 0:
		var m := InputEventMouseButton.new(); m.button_index = mouse; m.device = -1; InputMap.action_add_event(a, m)

func _ready() -> void:
	process_mode = PROCESS_MODE_ALWAYS
	_k("fwd", [KEY_W, KEY_UP], -1, JOY_AXIS_LEFT_Y, -1.0)
	_k("back", [KEY_S, KEY_DOWN], -1, JOY_AXIS_LEFT_Y, 1.0)
	_k("left", [KEY_A, KEY_LEFT], -1, JOY_AXIS_LEFT_X, -1.0)
	_k("right", [KEY_D, KEY_RIGHT], -1, JOY_AXIS_LEFT_X, 1.0)
	_k("cam_l", [], -1, JOY_AXIS_RIGHT_X, -1.0)
	_k("cam_r", [], -1, JOY_AXIS_RIGHT_X, 1.0)
	_k("cam_u", [], -1, JOY_AXIS_RIGHT_Y, -1.0)
	_k("cam_d", [], -1, JOY_AXIS_RIGHT_Y, 1.0)
	_k("use", [KEY_E], JOY_BUTTON_A)
	_k("sprint", [KEY_SHIFT], JOY_BUTTON_LEFT_STICK, JOY_AXIS_TRIGGER_RIGHT)
	_k("horse", [KEY_F], JOY_BUTTON_Y)
	_k("army", [KEY_TAB, KEY_I], JOY_BUTTON_X)
	_k("pause", [KEY_ESCAPE], JOY_BUTTON_START)
	_k("b_ok", [KEY_ENTER], JOY_BUTTON_A, -1, 1.0, MOUSE_BUTTON_LEFT)
	_k("b_back", [KEY_ESCAPE], JOY_BUTTON_B, -1, 1.0, MOUSE_BUTTON_RIGHT)
	_k("b_book", [KEY_C], JOY_BUTTON_X)
	_k("b_wait", [KEY_SPACE], JOY_BUTTON_Y)
	_k("b_def", [KEY_F], JOY_BUTTON_LEFT_SHOULDER)
	_k("b_side", [KEY_R], -1, JOY_AXIS_TRIGGER_LEFT)
	_k("b_abil", [KEY_V], JOY_BUTTON_RIGHT_SHOULDER)
	_k("b_info", [KEY_T], JOY_BUTTON_BACK)
	_k("map", [KEY_M], JOY_BUTTON_BACK)
	_k("talents", [KEY_K], JOY_BUTTON_DPAD_UP)
	_k("gear", [KEY_U], JOY_BUTTON_DPAD_DOWN)
	_k("b_rl", [KEY_Q]); _k("b_rr", [KEY_E])
	_k("b_up", [], JOY_BUTTON_DPAD_UP); _k("b_dn", [], JOY_BUTTON_DPAD_DOWN)
	_k("b_lf", [], JOY_BUTTON_DPAD_LEFT); _k("b_rt", [], JOY_BUTTON_DPAD_RIGHT)
	for p in [["ui_accept", JOY_BUTTON_A], ["ui_cancel", JOY_BUTTON_B]]:
		var has := false
		for e in InputMap.action_get_events(p[0]):
			if e is InputEventJoypadButton: has = true
		if not has: _k(p[0], [], p[1])

func _input(e: InputEvent) -> void:
	var p := pad
	if e is InputEventJoypadButton or (e is InputEventJoypadMotion and absf(e.axis_value) > 0.4): p = true
	elif e is InputEventKey or e is InputEventMouseButton or (e is InputEventMouseMotion and e.relative.length() > 3.0): p = false
	if p != pad:
		pad = p
		device_changed.emit()

const NAMES := {use = ["E", "A"], sprint = ["Shift", "RT"], horse = ["F", "Y"], army = ["Tab", "X"], pause = ["Esc", "≡"],
	b_ok = ["ЛКМ", "A"], b_back = ["ПКМ", "B"], b_book = ["C", "X"], b_wait = ["Пробіл", "Y"], b_def = ["F", "LB"], b_side = ["R", "LT"], b_abil = ["V", "RB"], b_info = ["T", "⧉"], map = ["M", "⧉"], talents = ["K", "↑"], gear = ["U", "↓"],
	ui_accept = ["Enter", "A"], ui_cancel = ["Esc", "B"]}

func key(a: String) -> String:
	return NAMES[a][1 if pad else 0]
