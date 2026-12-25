class_name Screens extends Control
## Вікна: діалоги, вербування, військо, порівняння армій, підсумки, налаштування.
signal closed(v)
var _stack: Array = []

func _ready() -> void:
	set_anchors_and_offsets_preset(PRESET_FULL_RECT); mouse_filter = MOUSE_FILTER_IGNORE

func busy() -> bool: return not _stack.is_empty()

func _open(dim := 0.45) -> Control:
	var r := ColorRect.new(); r.color = Color(0.02, 0.015, 0.02, dim); r.set_anchors_and_offsets_preset(PRESET_FULL_RECT); add_child(r)
	_stack.append(r); Input.mouse_mode = Input.MOUSE_MODE_VISIBLE
	return r

func _close(r: Control) -> void:
	_stack.erase(r); r.queue_free()

func _center(r: Control, w := 0.0) -> VBoxContainer:
	var cc := CenterContainer.new(); cc.set_anchors_and_offsets_preset(PRESET_FULL_RECT); r.add_child(cc)
	var p := PanelContainer.new(); p.custom_minimum_size.x = w; cc.add_child(p)
	var v := UI.vb(14); p.add_child(v)
	return v

func _focus(n: Node) -> bool:
	if n is BaseButton and not n.disabled or n is Slider:
		n.grab_focus(); return true
	for c in n.get_children():
		if _focus(c): return true
	return false

## Розмова внизу екрана. opts: масив рядків; повертає індекс.
func talk(who: String, text: String, opts: Array = ["Далі"]) -> int:
	var r := _open(0.12)
	var p := PanelContainer.new(); r.add_child(p)
	var v := UI.vb(12); p.add_child(v)
	v.add_child(UI.title(who, 30)); v.add_child(UI.wrap(text, 860, 24))
	var res := [-1]
	var row: BoxContainer = UI.hb(12) if opts.size() < 3 and (opts.size() < 2 or String(opts[0] + opts[1]).length() < 62) else UI.vb(8)
	v.add_child(row)
	for i in opts.size(): row.add_child(UI.button(opts[i], func(): res[0] = i; closed.emit(i)))
	p.set_anchors_and_offsets_preset(PRESET_CENTER_BOTTOM, PRESET_MODE_MINSIZE); p.grow_horizontal = GROW_DIRECTION_BOTH; p.grow_vertical = GROW_DIRECTION_BEGIN; p.offset_bottom = -36; p.offset_top = -36
	_focus(row)
	await closed
	_close(r)
	return res[0]

func recruit() -> void:
	var r := _open()
	var v := _center(r, 1080)
	var top := UI.hb(); v.add_child(top)
	top.add_child(UI.title("Вербувальник Богдан Кремінь"))
	var info := UI.label("", 22, UI.GOLD, UI.bold); info.size_flags_horizontal = SIZE_EXPAND_FILL; info.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT; top.add_child(info)
	var rows := UI.vb(8); v.add_child(rows)
	var upd := []
	for id in Db.recruits:
		var u: Dictionary = Db.units[id]
		var pn := PanelContainer.new(); pn.add_theme_stylebox_override("panel", UI.box(Color(0.12, 0.095, 0.085, 0.9), Color(0.3, 0.22, 0.14), 1, 6, 8)); rows.add_child(pn)
		var h := UI.hb(14); pn.add_child(h)
		h.add_child(UI.pic(id, 82))
		var c := UI.vb(0); c.size_flags_horizontal = SIZE_EXPAND_FILL; h.add_child(c)
		c.add_child(UI.label(u.name, 25, UI.TEXT, UI.head))
		c.add_child(UI.label("Здоров'я %d   Атака %d   Захист %d   Шкода %d-%d   Хід %d" % [u.hp, u.atk, u.def, u.dmg[0], u.dmg[1], u.spd], 18, UI.DIM))
		c.add_child(UI.label("%s: %s" % [u.trait_name, u.trait_text], 18, UI.DIM))
		var pr := UI.label("", 19, UI.TEXT); pr.custom_minimum_size.x = 200; h.add_child(pr)
		var b1 := UI.button("+1", func(): G.hire(id, 1); _hired(id)); var b5 := UI.button("+3", func(): G.hire(id, 3); _hired(id)); var bm := UI.button("Усі", func(): G.hire(id, G.can_hire(id)); _hired(id))
		for b in [b1, b5, bm]: b.size_flags_vertical = SIZE_SHRINK_CENTER; h.add_child(b)
		upd.append(func():
			var n := G.can_hire(id); var have := 0
			for a in G.s.army:
				if a[0] == id: have += a[1]
			pr.text = "%d золота, %d лід.\nЄ %d, у тебе %d" % [u.cost, u.lead, G.s.stock[id], have]
			b1.disabled = n < 1; b5.disabled = n < 3; bm.disabled = n < 1; bm.text = "Усі (%d)" % n if n > 0 else "Усі")
	var ref := func():
		info.text = "До 10 воїнів у загоні     Золото %d     Лідерство %d/%d" % [G.s.gold, G.used_lead(), G.s.lead]
		for q in upd: q.call()
		var fo := get_viewport().gui_get_focus_owner()
		if fo == null or fo is Button and fo.disabled: _focus(r)
	G.changed.connect(ref); ref.call()
	var f := UI.hb(); f.alignment = BoxContainer.ALIGNMENT_END; v.add_child(f)
	f.add_child(UI.button("Готово", func(): closed.emit(0), 180))
	_focus(r)
	await closed
	G.changed.disconnect(ref); _close(r)

func _hired(_id: String) -> void:
	Snd.play("coins", 0.7)
	if G.s.stage == 1:
		G.s.stage = 3 if G.s.won.size() >= 3 else 2
		G.toast.emit("Завдання: прожени попільників. Їхні табори позначено на компасі")
		G.changed.emit()

func army() -> void:
	var r := _open()
	var v := _center(r, 1000)
	v.add_child(UI.title("%s, рівень %d" % [Db.HERO, G.s.level]))
	var h := UI.hb(24); v.add_child(h)
	h.add_child(UI.pic("hero", 150))
	var c := UI.vb(4); c.size_flags_horizontal = SIZE_EXPAND_FILL; h.add_child(c)
	c.add_child(UI.label("Атака %d     Захист %d     Магія %d     Мана %d" % [G.s.atk, G.s.def, G.s.magic, G.s.mana_max], 23))
	c.add_child(UI.label("Досвід %d із %d     Золото %d" % [G.s.xp, G.xp_need(), G.s.gold], 21, UI.DIM))
	var ps := []
	for p in Db.paths: ps.append("%s %d" % [Db.paths[p].name, G.s.paths[p]])
	c.add_child(UI.label("Шляхи: " + ",  ".join(ps), 21, UI.DIM))
	var sp := []
	for s in Db.spells: sp.append("%s %s" % [Db.spells[s].name, "I".repeat(G.s.spells[s])])
	c.add_child(UI.label("Закляття: " + ",  ".join(sp), 21, UI.DIM))
	var body := UI.vb(8); v.add_child(body)
	var tip := UI.wrap("", 940, 20, UI.DIM); tip.custom_minimum_size.y = 56; 
	var build := func():
		for x in body.get_children(): body.remove_child(x); x.queue_free()
		for grp in [["Військо (лідерство %d/%d)" % [G.used_lead(), G.s.lead], G.s.army, G.SLOTS], ["Резерв", G.s.reserve, G.RES]]:
			body.add_child(UI.label(grp[0], 22, UI.GOLD, UI.bold))
			var row := UI.hb(10); body.add_child(row)
			for i in grp[2]:
				var b := Button.new(); b.custom_minimum_size = Vector2(112, 112)
				b.mouse_entered.connect(b.grab_focus)
				if i < grp[1].size():
					var a: Array = grp[1][i]
					var cd := UI.card(a[0], a[1], 88); cd.set_anchors_and_offsets_preset(PRESET_CENTER); cd.grow_horizontal = GROW_DIRECTION_BOTH; cd.grow_vertical = GROW_DIRECTION_BOTH; b.add_child(cd)
					var u: Dictionary = Db.units[a[0]]
					b.focus_entered.connect(func(): tip.text = "%s. Здоров'я %d, атака %d, захист %d, шкода %d-%d, хід %d. %s: %s" % [u.name, u.hp, u.atk, u.def, u.dmg[0], u.dmg[1], u.spd, u.trait_name, u.trait_text])
					var is_army: bool = grp[1] == G.s.army
					b.pressed.connect(func():
						var ok := G.to_reserve(i) if is_army else G.from_reserve(i)
						Snd.play("cloth" if ok else "error", 0.6))
				else: b.disabled = true
				row.add_child(b)
		_focus(body)
	G.changed.connect(build); build.call()
	v.add_child(tip)
	var f := UI.hb(); v.add_child(f)
	var ht := UI.hint("ui_accept", "Перемістити між військом і резервом", 19); ht.size_flags_horizontal = SIZE_EXPAND_FILL; f.add_child(ht)
	f.add_child(UI.button("Закрити", func(): closed.emit(0), 160))
	await closed
	G.changed.disconnect(build); _close(r)

## Порівняння армій перед боєм.
func compare(id: String) -> bool:
	var b: Dictionary = Db.battles[id]
	var r := _open(0.6); var v := _center(r, 1120)
	var t := UI.title(b.name, 40); t.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER; v.add_child(t)
	var i := UI.wrap(b.intro, 1060, 22, UI.DIM); i.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER; v.add_child(i)
	var theirs := 0.0
	for e in b.enemies: theirs += Db.power(e[0], e[1])
	var mine := G.power(); var rt := Db.rating(mine, theirs)
	var h := UI.hb(20); h.alignment = BoxContainer.ALIGNMENT_CENTER; v.add_child(h)
	for side in 2:
		var c := UI.vb(8); c.size_flags_horizontal = SIZE_EXPAND_FILL; h.add_child(c)
		var l := UI.label(["Військо Ярини", "Попільники"][side], 26, [UI.GOLD, Color(1, 0.5, 0.3)][side], UI.head); l.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER; c.add_child(l)
		var g := HFlowContainer.new(); g.alignment = FlowContainer.ALIGNMENT_CENTER; g.custom_minimum_size = Vector2(560, 0); c.add_child(g)
		for a in (G.s.army if side == 0 else b.enemies): g.add_child(UI.card(a[0], a[1], 80, true))
	var tot := mine + theirs
	var br := UI.hb(0); br.custom_minimum_size.y = 16; v.add_child(br)
	for q in [[mine, Color(0.85, 0.65, 0.3)], [theirs, Color(0.75, 0.22, 0.12)]]:
		var cr := ColorRect.new(); cr.color = q[1]; cr.size_flags_horizontal = SIZE_EXPAND_FILL; cr.size_flags_stretch_ratio = q[0] / tot; br.add_child(cr)
	var rl := UI.label(rt[0], 30, rt[1], UI.head); rl.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER; v.add_child(rl)
	var f := UI.hb(20); f.alignment = BoxContainer.ALIGNMENT_CENTER; v.add_child(f)
	var res := [false]
	f.add_child(UI.button("До бою!", func(): res[0] = true; closed.emit(1), 220)); f.add_child(UI.button("Відступити", func(): closed.emit(0), 220))
	_focus(f); Snd.play("horn", 0.5)
	await closed
	_close(r)
	return res[0]

func result(win: bool, b: Dictionary, lost: Array, gold: int) -> int:
	var r := _open(0.55); var v := _center(r, 760)
	var t := UI.title("Перемога!" if win else "Стрій розбито", 46, UI.GOLD if win else Color(1, 0.45, 0.35)); t.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER; v.add_child(t)
	if win:
		var l := UI.label("Золото +%d        Досвід +%d" % [gold, b.xp], 27); l.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER; v.add_child(l)
		var hd := UI.label("Втрати" if lost.size() else "Без втрат", 23, UI.DIM); hd.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER; v.add_child(hd)
		var g := UI.hb(12); g.alignment = BoxContainer.ALIGNMENT_CENTER; v.add_child(g)
		for a in lost: g.add_child(UI.card(a[0], a[1], 80, true))
	else:
		var l := UI.wrap("Ярина сурмить відступ. Військо повертається таким, яким було перед боєм. Поразка теж учить: досвід +40. Громада зібрала 100 золота. Можна спробувати ще раз або найняти більше воїнів у Вільшанці.", 700, 23, UI.TEXT); l.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER; v.add_child(l)
	var f := UI.hb(16); f.alignment = BoxContainer.ALIGNMENT_CENTER; v.add_child(f)
	var res := [0]
	if not win: f.add_child(UI.button("Спробувати ще раз", func(): res[0] = 1; closed.emit(1), 240))
	f.add_child(UI.button("Далі" if win else "Відступити", func(): closed.emit(0), 200))
	_focus(f)
	await closed
	_close(r)
	return res[0]

func level_up() -> void:
	var r := _open(0.55); var v := _center(r, 820)
	var t := UI.title("Новий рівень: %d" % G.s.level, 42); t.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER; v.add_child(t)
	var i := UI.label("Лідерство +90. Обери шлях, яким піде Ярина:", 24); i.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER; v.add_child(i)
	var g := GridContainer.new(); g.columns = 2; g.add_theme_constant_override("h_separation", 14); g.add_theme_constant_override("v_separation", 14); v.add_child(g)
	for p in Db.paths:
		var d: Dictionary = Db.paths[p]
		var b := UI.button("%s\n%s" % [d.name, d.text], func(): G.take_path(p); Snd.play("ok"); closed.emit(0), 390); b.custom_minimum_size.y = 92
		b.add_theme_color_override("font_color", d.col); g.add_child(b)
	_focus(g); Snd.play("magic")
	await closed
	_close(r)

func settings() -> void:
	var r := _open(0.6); var v := _center(r, 700)
	v.add_child(UI.title("Налаштування"))
	var g := GridContainer.new(); g.columns = 2; g.add_theme_constant_override("h_separation", 24); g.add_theme_constant_override("v_separation", 14); v.add_child(g)
	for q in [["Музика", "music", 0.0, 1.0], ["Звуки", "sfx", 0.0, 1.0], ["Чутливість камери", "sens", 0.4, 2.0]]:
		g.add_child(UI.label(q[0]))
		var s := HSlider.new(); s.min_value = q[2]; s.max_value = q[3]; s.step = 0.05; s.value = G.cfg[q[1]]; s.custom_minimum_size = Vector2(360, 32)
		s.value_changed.connect(func(x): G.cfg[q[1]] = x; Snd.apply()); s.mouse_entered.connect(s.grab_focus); g.add_child(s)
	var names := ["Швидка", "Збалансована", "Висока"]
	g.add_child(UI.label("Графіка"))
	var bq := UI.button(names[G.cfg.quality], func(): pass, 360); bq.pressed.connect(func(): G.cfg.quality = (int(G.cfg.quality) + 1) % 3; bq.text = names[G.cfg.quality]); g.add_child(bq)
	for q in [["На весь екран", "full"], ["Інвертувати камеру", "invert"]]:
		g.add_child(UI.label(q[0]))
		var b := UI.button("Так" if G.cfg[q[1]] else "Ні", func(): pass, 360); b.pressed.connect(func(): G.cfg[q[1]] = not G.cfg[q[1]]; b.text = "Так" if G.cfg[q[1]] else "Ні"; Main.apply_window()); g.add_child(b)
	v.add_child(UI.button("Готово", func(): closed.emit(0)))
	_focus(g)
	await closed
	G.save_cfg(); _close(r)

func pause(can_save: bool) -> String:
	var r := _open(0.6); var v := _center(r, 420)
	var t := UI.title("Пауза"); t.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER; v.add_child(t)
	var res := [""]
	for q in [["Продовжити", ""], ["Зберегти гру", "save"], ["Налаштування", "settings"], ["Керування", "help"], ["Вийти в меню", "menu"]]:
		if q[1] == "save" and not can_save: continue
		v.add_child(UI.button(q[0], func(): res[0] = q[1]; closed.emit(0)))
	_focus(v)
	await closed
	_close(r)
	return res[0]

func help() -> void:
	var r := _open(0.6); var v := _center(r, 900)
	v.add_child(UI.title("Керування"))
	var g := GridContainer.new(); g.columns = 3; g.add_theme_constant_override("h_separation", 34); g.add_theme_constant_override("v_separation", 7); v.add_child(g)
	for q in [["Дія", "Steam Deck / геймпад", "Клавіатура й миша"], ["Рух, камера", "Лівий і правий стіки", "WASD, миша"], ["Швидше", "RT", "Shift"], ["Сісти на коня, спішитися", "Y", "F"], ["Взаємодія", "A", "E"], ["Військо", "X", "Tab"], ["Меню", "Start", "Esc"],
			["Бій: вибір гекса", "Лівий стік або хрестовина", "Миша"], ["Бій: хід, атака", "A", "Ліва кнопка"], ["Бій: книга заклять", "X", "C"], ["Бій: чекати, захист", "Y, LB", "Пробіл, F"], ["Бій: з якого боку бити", "RB", "R або положення миші"], ["Бій: камера", "Правий стік", "WASD, Q, E, коліщатко"]]:
		for k in 3: g.add_child(UI.label(q[k], 21, UI.GOLD if q[0] == "Дія" else (UI.TEXT if k == 0 else UI.DIM)))
	v.add_child(UI.button("Готово", func(): closed.emit(0)))
	_focus(v)
	await closed
	_close(r)

func _input(e: InputEvent) -> void:
	if _stack.is_empty(): return
	if e.is_action_pressed("ui_cancel"):
		# B/Esc: натискає останню кнопку вікна («закрити»), крім вибору шляху
		var bs := []; _buttons(_stack[-1], bs)
		if bs.size() and bs[-1].text in ["Готово", "Закрити", "Далі", "Відступити", "Вийти", "Бувай"]: bs[-1].pressed.emit()
		elif bs.size() and bs[0].text == "Продовжити": bs[0].pressed.emit()
		get_viewport().set_input_as_handled()

func _buttons(n: Node, out: Array) -> void:
	if n is Button: out.append(n)
	for c in n.get_children(): _buttons(c, out)
