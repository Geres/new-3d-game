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

func recruit(who := "Вербувальник Богдан Кремінь", ids: Array = Db.recruits) -> void:
	var r := _open(); var v := _center(r, 1200)
	var top := UI.hb(); v.add_child(top)
	top.add_child(UI.title(who))
	var info := UI.label("", 21, UI.GOLD, UI.bold); info.size_flags_horizontal = SIZE_EXPAND_FILL; info.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT; top.add_child(info)
	var h := UI.hb(16); v.add_child(h)
	var rows := UI.vb(5); rows.size_flags_horizontal = SIZE_EXPAND_FILL; h.add_child(rows)
	var side := UI.vb(10); h.add_child(side)
	var view := UnitView.new(430); side.add_child(view)
	var sel := [ids[0]]; var upd := []
	for id in ids:
		var u: Dictionary = Db.units[id]
		var b := Button.new(); b.custom_minimum_size = Vector2(540, 56); rows.add_child(b)
		var q := UI.hb(12); q.set_anchors_and_offsets_preset(PRESET_FULL_RECT, PRESET_MODE_MINSIZE, 6); q.mouse_filter = MOUSE_FILTER_IGNORE; b.add_child(q)
		q.add_child(UI.pic(id, 44))
		var nm := UI.label(u.name, 22, UI.TEXT, UI.head); nm.size_flags_horizontal = SIZE_EXPAND_FILL; q.add_child(nm)
		var pr := UI.label("", 18, UI.DIM); pr.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT; q.add_child(pr)
		b.mouse_entered.connect(b.grab_focus)
		b.focus_entered.connect(func(): sel[0] = id; Snd.play("move", 0.2); view.show_unit(id, _have(id)))
		b.pressed.connect(func(): _hire(id, 1))
		upd.append(func():
			var cp := G.cap(id)
			pr.text = "замало лідерства (треба %d)" % u.lead if cp < 1 else "%d зол.   є %d   у тебе %d   до %d в загоні" % [u.cost, G.s.stock[id], _have(id), cp]
			nm.modulate.a = 1.0 if G.can_hire(id) > 0 else 0.5)
	var bb := UI.hb(10); side.add_child(bb)
	bb.add_child(UI.button("Найняти 1", func(): _hire(sel[0], 1), 170)); bb.add_child(UI.button("Найняти всіх", func(): _hire(sel[0], G.can_hire(sel[0])), 190))
	for x in bb.get_children(): x.focus_mode = FOCUS_NONE
	var ref := func():
		info.text = "Золото %d     Лідерство %d на кожен загін     Загонів %d/%d     Резерв %d/%d" % [G.s.gold, G.stat("lead"), G.s.army.size(), G.SLOTS, G.s.reserve.size(), G.RES]
		for q in upd: q.call()
		view.show_unit(sel[0], _have(sel[0]))
	G.changed.connect(ref); ref.call()
	_alt = func(): _hire(sel[0], G.can_hire(sel[0]))
	var f := UI.hb(24); v.add_child(f)
	f.add_child(UI.hint("ui_accept", "Найняти одного", 19)); f.add_child(UI.hint("army", "Найняти всіх", 19))
	var sp := Control.new(); sp.size_flags_horizontal = SIZE_EXPAND_FILL; f.add_child(sp)
	f.add_child(UI.button("Готово", func(): closed.emit(0), 180))
	_focus(rows)
	await closed
	_alt = Callable(); G.changed.disconnect(ref); _close(r)

var _alt := Callable()       # дія на X / Tab у відкритому вікні

func _have(id: String) -> int:
	var n := 0
	for a in G.s.army:
		if a[0] == id: n += a[1]
	return n

func _hire(id: String, n: int) -> void:
	if n < 1 or G.can_hire(id) < n: Snd.play("error", 0.5); return
	G.hire(id, n); _hired(id)

func _hired(_id: String) -> void:
	Snd.play("coins", 0.7)
	if G.s.stage == 1:
		G.s.stage = 3 if G.s.won.size() >= 3 else 2
		G.toast.emit("Завдання: прожени попільників. Їхні табори позначено на компасі")
		G.changed.emit()

func _slot(a, cb: Callable, foc: Callable, marked := false, sz := 104) -> Button:
	var b := Button.new(); b.custom_minimum_size = Vector2(sz, sz); b.mouse_entered.connect(func(): if not b.disabled: b.grab_focus())
	if a == null: b.disabled = true; return b
	if marked: b.add_theme_stylebox_override("normal", UI.box(Color(0.35, 0.25, 0.1), UI.GOLD, 3, 5, 4))
	var cd := UI.card(a[0], a[1], sz - 22); cd.set_anchors_and_offsets_preset(PRESET_CENTER); cd.grow_horizontal = GROW_DIRECTION_BOTH; cd.grow_vertical = GROW_DIRECTION_BOTH; b.add_child(cd)
	b.focus_entered.connect(foc); b.pressed.connect(cb)
	return b

func army() -> void:
	var r := _open(); var v := _center(r, 1200)
	var top := UI.hb(14); v.add_child(top)
	var tt := UI.title("%s, рівень %d" % [Db.HERO, G.s.level]); tt.size_flags_horizontal = SIZE_EXPAND_FILL; top.add_child(tt)
	var res := [0]
	top.add_child(UI.button("Спорядження", func(): res[0] = 3; closed.emit(0), 180)); top.add_child(UI.button("Таланти" + (" (%d)" % G.s.points if G.s.points > 0 else ""), func(): res[0] = 1; closed.emit(0), 160)); top.add_child(UI.button("Карта", func(): res[0] = 2; closed.emit(0), 120))
	var h := UI.hb(20); v.add_child(h)
	var left := UI.vb(8); left.size_flags_horizontal = SIZE_EXPAND_FILL; h.add_child(left)
	var hr := UI.hb(16); left.add_child(hr); hr.add_child(UI.pic("hero", 96)); var c := UI.vb(3); hr.add_child(c)
	c.add_child(UI.label("Атака %d    Захист %d    Магія %d    Мана %d" % [G.stat("atk"), G.stat("def"), G.stat("magic"), G.stat("mana_max")], 21))
	c.add_child(UI.label("Лідерство %d на кожен загін" % G.stat("lead"), 21, UI.GOLD))
	c.add_child(UI.label("Досвід %d із %d    Золото %d" % [G.s.xp, G.xp_need(), G.s.gold], 20, UI.DIM))
	var sp := []
	for s in Db.spells: sp.append("%s %s" % [Db.spells[s].name, "I".repeat(G.s.spells[s])])
	c.add_child(UI.wrap(", ".join(sp), 440, 19, UI.DIM))
	c.add_child(UI.label("Трави %d (+%d мани в наступному бою)    Сторінки %d/3" % [G.s.herbs, mini(12, G.s.herbs * 3), G.s.pages], 19, UI.DIM))
	var body := UI.vb(8); left.add_child(body)
	var view := UnitView.new(400); h.add_child(view)
	var hold := [-1]; var foc := [0, -1]; var rows := [null, null]
	var build := func():
		for x in body.get_children(): body.remove_child(x); x.queue_free()
		for k in 2:
			var list: Array = [G.s.army, G.s.reserve][k]
			body.add_child(UI.label(["Військо: Ярина та %d із %d загонів, порядок як у бою" % [G.s.army.size(), G.SLOTS], "Резерв: %d із %d" % [G.s.reserve.size(), G.RES]][k], 21, UI.GOLD, UI.bold))
			var row: Container = UI.hb(8)
			if k == 0:
				var g5 := GridContainer.new(); g5.columns = 5; g5.add_theme_constant_override("h_separation", 6); g5.add_theme_constant_override("v_separation", 6); row = g5; body.add_child(row)
				row.add_child(_slot(["hero", 1], func(): res[0] = 3; closed.emit(0), func(): foc[0] = 0; foc[1] = -1; view.show_unit("hero", 1), false, 88))
			else:
				# резерв на 40 загонів: сітка по 8, прокручується за виділенням
				var sc := ScrollContainer.new(); sc.custom_minimum_size = Vector2(0, 144); sc.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED; sc.follow_focus = true; body.add_child(sc)
				var gr := GridContainer.new(); gr.columns = 8; gr.add_theme_constant_override("h_separation", 5); gr.add_theme_constant_override("v_separation", 5); row = gr; sc.add_child(gr)
			rows[k] = row
			for i in [G.SLOTS, G.RES][k]:
				var a = list[i] if i < list.size() else null
				row.add_child(_slot(a, func():
					if k == 1: return
					if hold[0] < 0: hold[0] = i
					else:
						if hold[0] != i: G.swap(hold[0], i)
						hold[0] = -1
					Snd.play("cloth", 0.5); foc[0] = 0; foc[1] = i; G.changed.emit(), func(): foc[0] = k; foc[1] = i; view.show_unit(a[0], a[1]), k == 0 and hold[0] == i, 88 if k == 0 else 67))
		var rw: Node = rows[foc[0]]; var ln: int = [G.s.army, G.s.reserve][foc[0]].size()
		var bt: Button = rw.get_child(clampi(foc[1], -1, ln - 1) + 1 if foc[0] == 0 else clampi(foc[1], 0, maxi(ln - 1, 0)))
		if bt.disabled: _focus(body)
		else: bt.grab_focus()
	_alt = func():
		var ok: bool = G.to_reserve(foc[1]) if foc[0] == 0 else G.from_reserve(foc[1])
		hold[0] = -1; Snd.play("cloth" if ok else "error", 0.6)
	G.changed.connect(build); build.call()
	var f := UI.hb(24); v.add_child(f)
	f.add_child(UI.hint("ui_accept", "Взяти й поміняти місцями", 19)); f.add_child(UI.hint("army", "У резерв або назад", 19))
	var spc := Control.new(); spc.size_flags_horizontal = SIZE_EXPAND_FILL; f.add_child(spc)
	f.add_child(UI.button("Закрити", func(): closed.emit(0), 160))
	await closed
	_alt = Callable(); G.changed.disconnect(build); _close(r)
	if res[0] == 1: await talents()
	elif res[0] == 2: await map()
	elif res[0] == 3: await gear()

## Огляд одного загону просто в бою.
func inspect(id: String, n: int, foe: bool) -> void:
	var r := _open(0.5); var v := _center(r)
	var u := UnitView.new(460); v.add_child(u); u.show_unit(id, n, foe)
	var b := UI.button("Закрити", func(): closed.emit(0), 160); v.add_child(b); b.grab_focus()
	await closed
	_close(r)

## Перед боєм: обидві армії, жива модель загону, порядок свого війська.
func compare(id: String) -> bool:
	var b: Dictionary = Db.battles[id]; var drill: bool = b.get("drill", false)
	var r := _open(0.6); var v := _center(r, 1200)
	var t := UI.title(b.name, 36); t.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER; v.add_child(t)
	var i := UI.wrap(b.intro, 1100, 20, UI.DIM); i.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER; v.add_child(i)
	var theirs := 0.0
	for e in b.enemies: theirs += Db.power(e[0], e[1])
	var mine := G.power()
	if drill:
		mine = Db.power("hero", 1)
		for e in b.army: mine += Db.power(e[0], e[1])
	var h := UI.hb(14); h.alignment = BoxContainer.ALIGNMENT_CENTER; v.add_child(h)
	var cols := [GridContainer.new(), GridContainer.new()]
	var view := UnitView.new(370)
	var hold := [-1]; var fc := [0]
	for k in 2:
		var c := UI.vb(6); c.custom_minimum_size.x = 258
		c.add_child(UI.label(["Твоє військо", "Вороги"][k], 24, [UI.GOLD, Color(1, 0.5, 0.3)][k], UI.head))
		cols[k].columns = 3; cols[k].add_theme_constant_override("h_separation", 6); cols[k].add_theme_constant_override("v_separation", 6); c.add_child(cols[k])
		h.add_child(c)
		if k == 0: h.add_child(view)
	for e in b.enemies: cols[1].add_child(_slot(e, func(): pass, func(): view.show_unit(e[0], e[1], true), false, 82))
	var build := func():
		for x in cols[0].get_children(): cols[0].remove_child(x); x.queue_free()
		var list: Array = b.army if drill else G.s.army
		cols[0].add_child(_slot(["hero", 1], func(): pass, func(): view.show_unit("hero", 1), false, 82))
		for k in list.size():
			var a: Array = list[k]
			cols[0].add_child(_slot(a, func():
				if drill: return
				if hold[0] < 0: hold[0] = k
				else:
					var o: int = hold[0]; hold[0] = -1
					if o != k: G.swap(o, k)
				fc[0] = k; Snd.play("cloth", 0.5); G.changed.emit(), func(): view.show_unit(a[0], a[1]), hold[0] == k, 82))
		if hold[0] >= 0 or fc[0] > 0: cols[0].get_child(mini(fc[0] + 1, cols[0].get_child_count() - 1)).grab_focus()
	G.changed.connect(build); build.call()
	var br := UI.hb(0); br.custom_minimum_size.y = 14; v.add_child(br)
	for q in [[mine, Color(0.85, 0.65, 0.3)], [theirs, Color(0.75, 0.22, 0.12)]]:
		var cr := ColorRect.new(); cr.color = q[1]; cr.size_flags_horizontal = SIZE_EXPAND_FILL; cr.size_flags_stretch_ratio = q[0] / (mine + theirs); br.add_child(cr)
	var f := UI.hb(20); f.alignment = BoxContainer.ALIGNMENT_CENTER; v.add_child(f)
	var rt := Db.rating(mine, theirs)
	var rl := UI.label(rt[0], 27, rt[1], UI.head); rl.custom_minimum_size.x = 300; f.add_child(rl)
	var res := [false]
	var go := UI.button("До бою!", func(): res[0] = true; closed.emit(1), 200); f.add_child(go); f.add_child(UI.button("Відступити", func(): closed.emit(0), 200))
	if not drill: f.add_child(UI.hint("ui_accept", "На загоні: поміняти місцями", 18))
	view.show_unit("hero", 1)
	go.grab_focus(); Snd.play("horn", 0.5)
	await closed
	G.changed.disconnect(build); _close(r)
	return res[0]

func _item_row(id: String, right: String, cb: Callable, foc: Callable) -> Button:
	var it: Dictionary = Db.items[id]; var c: Color = Db.RARITY[it.rar][1]
	var b := Button.new(); b.custom_minimum_size = Vector2(430, 52); b.mouse_entered.connect(b.grab_focus); b.focus_entered.connect(func(): Snd.play("move", 0.2); foc.call()); b.pressed.connect(cb); b.set_meta("id", id)
	var h := UI.hb(10); h.set_anchors_and_offsets_preset(PRESET_FULL_RECT, PRESET_MODE_MINSIZE, 7); h.mouse_filter = MOUSE_FILTER_IGNORE; b.add_child(h)
	var t := TextureRect.new(); t.texture = load("res://assets/icons/%s.png" % it.icon); t.expand_mode = TextureRect.EXPAND_IGNORE_SIZE; t.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED; t.custom_minimum_size = Vector2(36, 36); t.modulate = c; t.mouse_filter = MOUSE_FILTER_IGNORE; h.add_child(t)
	var n := UI.label(it.name, 21, c, UI.head); n.size_flags_horizontal = SIZE_EXPAND_FILL; h.add_child(n)
	h.add_child(UI.label(right, 18, UI.DIM)); return b

func _item_info(v: VBoxContainer, id: String) -> void:
	for x in v.get_children(): v.remove_child(x); x.queue_free()
	var it: Dictionary = Db.items[id]
	v.add_child(UI.label(it.name, 26, Db.RARITY[it.rar][1], UI.head)); v.add_child(UI.label("%s, %s" % [Db.SLOTS[it.slot], Db.RARITY[it.rar][0]], 18, UI.DIM))
	v.add_child(UI.wrap(Db.stat_text(it.stats) if it.stats.size() else "Без бонусів", 330, 21))
	var cur := ""
	for q in Db.EQ:
		if q[1] == it.slot and G.s.eq.has(q[0]) and cur == "": cur = G.s.eq[q[0]]
	if cur != "" and cur != id: v.add_child(UI.wrap("Зараз: %s (%s)" % [Db.items[cur].name, Db.stat_text(Db.items[cur].stats) if Db.items[cur].stats.size() else "без бонусів"], 330, 18, UI.DIM))
	if it.has("text"): v.add_child(UI.wrap(it.text, 330, 18, UI.DIM))
	if it.has("set"):
		var st: Dictionary = Db.sets[it.set]; var n := G.set_count(it.set)
		v.add_child(UI.label("Комплект «%s»: %d" % [st.name, n], 19, UI.GOLD, UI.bold))
		for lv in st.bonus: v.add_child(UI.wrap("%d речі: %s" % [lv, Db.stat_text(st.bonus[lv])], 330, 18, UI.TEXT if n >= lv else UI.DIM))

func _list(h: Control, height := 520.0) -> VBoxContainer:
	var sc := ScrollContainer.new(); sc.custom_minimum_size = Vector2(446, height); sc.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED; sc.follow_focus = true; h.add_child(sc)
	var v := UI.vb(5); v.size_flags_horizontal = SIZE_EXPAND_FILL; sc.add_child(v); return v

## Спорядження: ліворуч слоти Ярини або коня, посередині вигляд, праворуч речі для вибраного слота.
func gear() -> void:
	var r := _open(); var v := _center(r, 1200)
	var top := UI.hb(); v.add_child(top); var tt := UI.title(""); tt.size_flags_horizontal = SIZE_EXPAND_FILL; top.add_child(tt); var st := UI.label("", 20, UI.GOLD, UI.bold); top.add_child(st)
	var h := UI.hb(16); v.add_child(h)
	var slots := UI.vb(3); slots.custom_minimum_size = Vector2(330, 530); h.add_child(slots)
	var view := HeroView.new(Vector2(290, 530)); h.add_child(view)
	var side := UI.vb(8); h.add_child(side); var bag := _list(side, 270); var info := UI.vb(4); info.custom_minimum_size = Vector2(446, 250); side.add_child(info)
	var pg := [0]; var sel := ["weapon"]; var back := [false]; var hx := [null]
	var fill := func(q: Array):
		sel[0] = q[0]
		for x in bag.get_children(): bag.remove_child(x); x.queue_free()
		for x in info.get_children(): info.remove_child(x); x.queue_free()
		var on: String = G.s.eq.get(q[0], "")
		if on != "":
			_item_info(info, on)
			var off := UI.button("Зняти: " + Db.items[on].name, func(): back[0] = true; Snd.play("cloth", 0.6); G.put(q[0], ""), 430); bag.add_child(off)
		for id in G.s.items:
			if Db.items[id].slot != q[1] or id == on: continue
			var used = G.s.eq.find_key(id)
			bag.add_child(_item_row(id, "" if used == null else "в іншому слоті", func(): back[0] = true; Snd.play("cloth", 0.7); G.put(q[0], id), func(): _item_info(info, id)))
		if bag.get_child_count() == 0: bag.add_child(UI.wrap("Для цього слота речей ще немає. Шукай у крамницях, скринях і після боїв.", 420, 19, UI.DIM))
	var build := func():
		for x in slots.get_children(): slots.remove_child(x); x.queue_free()
		tt.text = ["Спорядження Ярини", "Спорядження коня"][pg[0]]
		st.text = "Удар %d-%d  Здоров'я %d  Атака %d  Захист %d  Магія %d  Мана %d  Лідерство %d" % [Db.units.hero.dmg[0], Db.units.hero.dmg[1], Db.units.hero.hp, G.stat("atk"), G.stat("def"), G.stat("magic"), G.stat("mana_max"), G.stat("lead")] if pg[0] == 0 else "Швидкість коня +%d%%  Лідерство %d" % [G.stat("ride"), G.stat("lead")]
		if hx[0]: (hx[0].get_meta("text") as Label).text = ["Слоти коня", "Слоти Ярини"][pg[0]]
		var foc: Button = null
		for q in Db.EQ:
			if q[3] != pg[0]: continue
			var id: String = G.s.eq.get(q[0], ""); var b := Button.new(); b.custom_minimum_size = Vector2(330, 41); b.mouse_entered.connect(b.grab_focus)
			var hb := UI.hb(8); hb.set_anchors_and_offsets_preset(PRESET_FULL_RECT, PRESET_MODE_MINSIZE, 5); hb.mouse_filter = MOUSE_FILTER_IGNORE; b.add_child(hb)
			var t := TextureRect.new(); t.texture = load("res://assets/icons/%s.png" % (Db.items[id].icon if id != "" else q[4])); t.expand_mode = TextureRect.EXPAND_IGNORE_SIZE; t.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED; t.custom_minimum_size = Vector2(28, 28); t.modulate = Db.RARITY[Db.items[id].rar][1] if id != "" else Color(1, 1, 1, 0.22); t.mouse_filter = MOUSE_FILTER_IGNORE; hb.add_child(t)
			hb.add_child(UI.label(Db.items[id].name if id != "" else q[2], 19, Db.RARITY[Db.items[id].rar][1] if id != "" else UI.DIM, UI.head))
			b.focus_entered.connect(func(): Snd.play("move", 0.2); fill.call(q))
			b.pressed.connect(func():
				for x in bag.get_children():
					if x is Button: x.grab_focus(); return
				Snd.play("error", 0.4))
			slots.add_child(b)
			if foc == null or q[0] == sel[0]: foc = b
		view.redress(pg[0] == 1)
		foc.grab_focus()
	G.dressed.connect(build)
	var f := UI.hb(24); v.add_child(f); f.add_child(UI.hint("ui_accept", "Вибрати слот, потім річ", 19)); hx[0] = UI.hint("army", "", 19); f.add_child(hx[0]); var sp := Control.new(); sp.size_flags_horizontal = SIZE_EXPAND_FILL; f.add_child(sp); f.add_child(UI.button("Закрити", func(): closed.emit(0), 160))
	_alt = func(): pg[0] = 1 - pg[0]; sel[0] = ["weapon", "h_saddle"][pg[0]]; Snd.play("page", 0.6); build.call()
	build.call()
	await closed
	_alt = Callable(); G.dressed.disconnect(build); _close(r)

const GOODS := {herb = ["Цілющі трави", 18, "flask_half", "+3 мани в наступному бою"], page = ["Сторінка закляття", 70, "book_open", "Три сторінки посилюють закляття"]}
func shop(who: String, key: String) -> void:
	var r := _open(); var v := _center(r, 860)
	var top := UI.hb(); v.add_child(top); var tt := UI.title("Крамниця: " + who); tt.size_flags_horizontal = SIZE_EXPAND_FILL; top.add_child(tt); var gd := UI.label("", 23, UI.GOLD, UI.bold); top.add_child(gd)
	var h := UI.hb(16); v.add_child(h); var list := _list(h, 480); var info := UI.vb(6); info.custom_minimum_size = Vector2(350, 480); h.add_child(info)
	var sell := [false]; var at := [0]; var hx := [null]
	var build := func():
		for x in list.get_children(): list.remove_child(x); x.queue_free()
		gd.text = "Золото %d" % G.s.gold
		(hx[0].get_meta("text") as Label).text = "Купувати" if sell[0] else "Продавати"
		var rows := []
		if sell[0]:
			for id in G.s.items:
				if id in G.s.eq.values(): continue
				var pr := int(Db.items[id].price * 0.4)
				rows.append(_item_row(id, "+%d зол." % pr, func(): at[0] = list.get_children().find_custom(func(q): return q.has_focus()); G.s.items.erase(id); G.s.gold += pr; Snd.play("coins", 0.8); G.changed.emit(), func(): _item_info(info, id)))
		else:
			for id in G.s.shops[key]:
				var pr: int = Db.items[id].price
				var b := _item_row(id, "%d зол." % pr, func():
					if G.s.gold < pr: Snd.play("error", 0.6); G.toast.emit("Замало золота"); return
					G.s.gold -= pr; G.s.shops[key].erase(id); G.s.items.append(id); Snd.play("coins", 0.8); G.toast.emit("Куплено: %s. Вдягни у вікні спорядження" % Db.items[id].name); at[0] = 0; G.changed.emit(), func(): _item_info(info, id))
				if G.s.gold < pr: b.modulate.a = 0.6
				rows.append(b)
			for g in GOODS:
				var q: Array = GOODS[g]
				var b := UI.button("%s      %d зол." % [q[0], q[1]], func():
					if G.s.gold < q[1]: Snd.play("error", 0.6); return
					G.s.gold -= q[1]; G.s[g + "s"] += 1; Snd.play("coins", 0.8); G.toast.emit("%s: тепер %d" % [q[0], G.s[g + "s"]]); at[0] = list.get_children().find_custom(func(z): return z.has_focus()); G.changed.emit(), 430)
				b.focus_entered.connect(func():
					for x in info.get_children(): info.remove_child(x); x.queue_free()
					info.add_child(UI.label(q[0], 26, UI.TEXT, UI.head)); info.add_child(UI.wrap(q[3], 330, 20, UI.DIM)))
				rows.append(b)
		for b in rows: list.add_child(b)
		if rows.is_empty(): list.add_child(UI.wrap("Продавати поки нічого: вдягнене не продається.", 420, 20, UI.DIM))
		else: rows[clampi(at[0], 0, rows.size() - 1)].grab_focus()
	var f := UI.hb(24); v.add_child(f); f.add_child(UI.hint("ui_accept", "Вибрати", 19)); hx[0] = UI.hint("army", "Продавати", 19); f.add_child(hx[0]); var sp := Control.new(); sp.size_flags_horizontal = SIZE_EXPAND_FILL; f.add_child(sp); f.add_child(UI.button("Готово", func(): closed.emit(0), 160))
	_alt = func(): sell[0] = not sell[0]; at[0] = 0; Snd.play("page", 0.6); build.call()
	G.changed.connect(build); build.call()
	if get_viewport().gui_get_focus_owner() == null: _focus(f)
	await closed
	_alt = Callable(); G.changed.disconnect(build); _close(r)

func talents() -> void:
	var r := _open(0.65); var v := _center(r, 1160)
	var h := UI.hb(24); v.add_child(h)
	var w := Wheel.new(); h.add_child(w)
	var s := UI.vb(12); s.custom_minimum_size.x = 440; h.add_child(s)
	s.add_child(UI.title("Таланти"))
	s.add_child(UI.wrap("Новий рівень дає 1 очко (число в центрі). Рішення в завданнях теж рухають шляхами.", 440, 19, UI.DIM))
	var nm := UI.label("", 28, UI.GOLD, UI.head); s.add_child(nm)
	var tx := UI.wrap("", 440, 22); s.add_child(tx); var rq := UI.wrap("", 440, 20, UI.DIM); s.add_child(rq)
	var sh := func(t: String):
		var d: Dictionary = Db.talents[t]; nm.text = d.name; nm.modulate = Db.paths[d.path].col.lightened(0.2); tx.text = d.text
		var need: int = [0, 0, 1, 3][d.ring]
		if G.has(t): rq.text = "Уже вивчено"
		elif G.path_steps(d.path) < need: rq.text = "Потрібно кроків на шляху «%s»: %d, є %d" % [Db.paths[d.path].name, need, G.path_steps(d.path)]
		else: rq.text = "Можна вивчити" if G.s.points > 0 else "Немає вільних очок"
	w.hovered.connect(sh)
	w.picked.connect(func(t):
		if G.can_learn(t): G.learn(t); Snd.play("magic"); w.refresh(); sh.call(t)
		else: Snd.play("error", 0.5))
	var sp := Control.new(); sp.size_flags_vertical = SIZE_EXPAND_FILL; s.add_child(sp)
	s.add_child(UI.hint("ui_accept", "Вивчити", 19)); s.add_child(UI.hint("ui_cancel", "Закрити", 19)); s.add_child(UI.button("Готово", func(): closed.emit(0)))
	w.build(); w.first().grab_focus()
	await closed
	_close(r)

var world: World
var player: Player
var travel := Callable()

func map() -> void:
	if world == null: return
	var r := _open(0.7); var v := _center(r, 1100)
	var h := UI.hb(20); v.add_child(h)
	var m := Control.new(); m.custom_minimum_size = Vector2(640, 640); h.add_child(m)
	var im := TextureRect.new(); im.texture = world.map_texture(); im.set_anchors_and_offsets_preset(PRESET_FULL_RECT); im.expand_mode = TextureRect.EXPAND_IGNORE_SIZE; im.mouse_filter = MOUSE_FILTER_IGNORE; m.add_child(im)
	var o := Control.new(); o.set_anchors_and_offsets_preset(PRESET_FULL_RECT); o.mouse_filter = MOUSE_FILTER_IGNORE; m.add_child(o)
	var sel := [-1]
	var pt := func(p: Vector3) -> Vector2: return Vector2((p.x + 118.0) / 236.0, (p.z + 118.0) / 236.0) * 640.0
	o.draw.connect(func():
		var tag := func(p: Vector2, tx: String, c: Color, sz := 20):
			o.draw_string_outline(UI.head, p + Vector2(-110, 0), tx, HORIZONTAL_ALIGNMENT_CENTER, 220, sz, 7, Color(0.08, 0.05, 0.03, 0.9)); o.draw_string(UI.head, p + Vector2(-110, 0), tx, HORIZONTAL_ALIGNMENT_CENTER, 220, sz, c)
		tag.call(pt.call(Vector3(world.town[1], 0, world.town[2])), world.town[0], UI.TEXT, 24)
		for id in world.sites:
			if id == "drill": continue
			var s: Dictionary = world.sites[id]; var p: Vector2 = pt.call(s.pos); var c := Color(1, 0.36, 0.16) if s.live else Color(0.55, 0.8, 0.45)
			o.draw_circle(p, 13, Color(0.08, 0.05, 0.04, 0.9)); o.draw_arc(p, 13, 0, TAU, 24, c, 2.5, true)
			o.draw_string(UI.bold, p + Vector2(-12, 7), "×" if s.live else "+", HORIZONTAL_ALIGNMENT_CENTER, 24, 21, c); tag.call(p + Vector2(0, 34), Db.battles[id].name, c, 18)
		for k in world.stones_def.size():
			var on: bool = (k + world.stone_base) in G.s.stones; var p: Vector2 = pt.call(Vector3(world.stones_def[k][0], 0, world.stones_def[k][1]))
			var c := Color(0.45, 0.85, 1.0) if on else Color(0.55, 0.55, 0.55)
			o.draw_colored_polygon(PackedVector2Array([p + Vector2(0, -12), p + Vector2(8, 0), p + Vector2(0, 12), p + Vector2(-8, 0)]), c)
			if sel[0] == k: o.draw_arc(p, 19, 0, TAU, 32, Color.WHITE, 3.0, true)
		for q in world.marks():
			var p: Vector2 = pt.call(q); o.draw_circle(p, 12, Color(0.08, 0.05, 0.04)); o.draw_arc(p, 12, 0, TAU, 24, UI.GOLD, 2.5, true); o.draw_string(UI.bold, p + Vector2(-12, 7), "!", HORIZONTAL_ALIGNMENT_CENTER, 24, 21, UI.GOLD)
		var pp: Vector2 = pt.call(player.position); var f := Vector2(-sin(player.yaw), -cos(player.yaw))
		o.draw_colored_polygon(PackedVector2Array([pp + f * 17, pp - f * 9 + f.orthogonal() * 10, pp - f * 4, pp - f * 9 - f.orthogonal() * 10]), Color.WHITE))
	var s := UI.vb(10); s.custom_minimum_size.x = 380; h.add_child(s)
	s.add_child(UI.title(world.title, 28))
	s.add_child(UI.wrap("Камені мандрів: доторкнися до каменя в дорозі, і сюди можна буде повертатися за мить.", 380, 19, UI.DIM))
	var res := [-1]
	for k in world.stones_def.size():
		var on: bool = (k + world.stone_base) in G.s.stones
		var b := UI.button(world.stones_def[k][2] if on else "Невідомий камінь", func(): res[0] = k; closed.emit(0), 380); b.disabled = not on; b.focus_entered.connect(func(): sel[0] = k; o.queue_redraw()); s.add_child(b)
	var fnd: int = G.s.found.filter(func(x): return str(x).begins_with(world.pref) and str(x).substr(1).is_valid_int()).size()
	s.add_child(UI.label("Знахідок зібрано: %d із %d" % [fnd, world.finds_total], 20, UI.GOLD))
	var sp := Control.new(); sp.size_flags_vertical = SIZE_EXPAND_FILL; s.add_child(sp)
	s.add_child(UI.button("Закрити", func(): closed.emit(0), 380))
	_focus(s)
	await closed
	_close(r)
	if res[0] >= 0 and travel.is_valid(): await travel.call(res[0])

func result(win: bool, b: Dictionary, lost: Array, gold: int, loot := "") -> int:
	var r := _open(0.55); var v := _center(r, 760)
	var t := UI.title("Перемога!" if win else "Стрій розбито", 46, UI.GOLD if win else Color(1, 0.45, 0.35)); t.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER; v.add_child(t)
	if win:
		var l := UI.label("Золото +%d        Досвід +%d" % [gold, b.xp], 27); l.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER; v.add_child(l)
		if loot != "":
			var lh := UI.hb(10); lh.alignment = BoxContainer.ALIGNMENT_CENTER; v.add_child(lh); var it: Dictionary = Db.items[loot]
			var ti := TextureRect.new(); ti.texture = load("res://assets/icons/%s.png" % it.icon); ti.expand_mode = TextureRect.EXPAND_IGNORE_SIZE; ti.custom_minimum_size = Vector2(38, 38); ti.modulate = Db.RARITY[it.rar][1]; lh.add_child(ti)
			lh.add_child(UI.label("%s (%s)" % [it.name, Db.stat_text(it.stats)], 24, Db.RARITY[it.rar][1], UI.head))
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
	Snd.play("magic")
	await talk("Новий рівень: %d" % G.s.level, "Лідерство +12: у загони вміщається більше воїнів. І є очко талантів, обери, чому навчиться Ярина.", ["Далі"])
	await talents()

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
	for q in [["Дія", "Steam Deck / геймпад", "Клавіатура й миша"], ["Рух, камера", "Лівий і правий стіки", "WASD, миша"], ["Швидше", "RT", "Shift"], ["Сісти на коня, спішитися", "Y", "F"], ["Взаємодія", "A", "E"], ["Військо", "X", "Tab"], ["Карта, таланти, спорядження", "Select, хрестовина вгору, вниз", "M, K, U"], ["Меню", "Start", "Esc"],
			["Бій: вибір гекса", "Лівий стік або хрестовина", "Миша"], ["Бій: хід, атака", "A", "Ліва кнопка"], ["Бій: уміння загону", "RB", "V"], ["Бій: книга заклять", "X", "C"], ["Бій: чекати, захист", "Y, LB", "Пробіл, F"], ["Бій: огляд загону", "Select", "T"], ["Бій: з якого боку бити", "LT", "R або положення миші"], ["Бій: камера", "Правий стік", "WASD, Q, E, коліщатко"]]:
		for k in 3: g.add_child(UI.label(q[k], 21, UI.GOLD if q[0] == "Дія" else (UI.TEXT if k == 0 else UI.DIM)))
	v.add_child(UI.button("Готово", func(): closed.emit(0)))
	_focus(v)
	await closed
	_close(r)

func _input(e: InputEvent) -> void:
	if _stack.is_empty(): return
	if e.is_action_pressed("army") and _alt.is_valid():
		_alt.call(); get_viewport().set_input_as_handled(); return
	if e.is_action_pressed("ui_cancel"):
		# B/Esc: натискає останню кнопку вікна («закрити»), крім вибору шляху
		var bs := []; _buttons(_stack[-1], bs)
		if bs.size() and bs[-1].text in ["Готово", "Закрити", "Далі", "Відступити", "Вийти", "Бувай"]: bs[-1].pressed.emit()
		elif bs.size() and bs[0].text == "Продовжити": bs[0].pressed.emit()
		get_viewport().set_input_as_handled()

func _buttons(n: Node, out: Array) -> void:
	if n is Button: out.append(n)
	for c in n.get_children(): _buttons(c, out)
