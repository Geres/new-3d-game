class_name Battle extends Node3D
## Покроковий бій на гексах просто на місцевості.
signal finished(res: Dictionary)
signal acted

const COLS := 13
const ROWS := 13
const R := 1.42
const FORM := [Vector2(0, 0.62), Vector2(-0.62, 0.12), Vector2(0.62, 0.12), Vector2(-0.34, -0.55), Vector2(0.38, -0.55)]

class Stack:
	var id: String; var u: Dictionary; var side: int; var n: int; var n0: int; var top: int; var slot := 0; var cd := 0; var sweep := false; var spears := false; var weak := 0; var rage := 0; var slow := false
	var cell: int; var node: Node3D; var figs: Array = []; var shots := 0; var ap := 0
	var retal := true; var waited := false; var guard := false; var stone := 0; var stone_t := 0; var face := 0.0; var flash := 0.0
	func total() -> int: return (n - 1) * int(u.hp) + top if n > 0 else 0

var w: World
var main: Main
var site: Dictionary
var id := ""
var cells: Array = []        # {pos, ok, ring: [[внутр],[край1],[край2]]}
var stacks: Array = []
var cur: Stack
var queue: Array = []
var round_n := 0
var mana := 0
var casts := 0
var drill := false
var threat := {}
var border: MeshInstance3D
var mode := ""              # "" або назва закляття
var cursor := -1
var side_i := 0
var from_cell := -1
var reach := {}             # гекс -> ціна
var prev := {}
var player_turn := false
var busy := false
var auto := false
var fast := 1.0
var over := false
var mesh: ImmediateMesh
var cam: Camera3D
var c_yaw := 0.0
var c_pitch := -0.93
var c_dist := 27.5
var c_pan := Vector3.ZERO
var c_pos := Vector3.ZERO
var hero: Node3D
var hs: Stack               # Ярина як боєць
var hud: BattleHud
var _rep := 0.0
var _mouse_pt := Vector3.ZERO
var _hidden := []
var stats := {dealt = 0}

func start(world: World, bid: String, root: Control, m: Main) -> void:
	w = world; id = bid; main = m; site = w.sites[bid]; mana = G.stat("mana_max") if m.siege_mana < 0 else m.siege_mana
	drill = Db.battles[id].get("drill", false)
	if not drill and G.s.herbs > 0 and m.siege_mana < 0:
		mana += mini(12, G.s.herbs * 3); G.s.herbs = 0
	physics_interpolation_mode = Node.PHYSICS_INTERPOLATION_MODE_OFF
	_grid()
	for g in w.grass_root.get_children():
		if g.visible and Vector2(g.position.x - site.pos.x, g.position.z - site.pos.z).length() < 25.0:
			g.visible = false; _hidden.append(g)
	_place([["hero", 1]] + (Db.battles[id].army if drill else G.s.army), 0); _place(Db.battles[id].enemies, 1)
	mesh = ImmediateMesh.new(); var mi := MeshInstance3D.new(); mi.mesh = mesh; mi.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	var mt := StandardMaterial3D.new(); mt.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED; mt.vertex_color_use_as_albedo = true; mt.vertex_color_is_srgb = true; mt.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA; mt.cull_mode = BaseMaterial3D.CULL_DISABLED; mt.render_priority = 1
	mi.material_override = mt; add_child(mi)
	cam = Camera3D.new(); cam.fov = 50; cam.far = 420; add_child(cam); cam.current = true
	if w.dark() > 0.4:
		# уночі поле бою трохи підсвічене, щоб загони було добре видно
		var fl := DirectionalLight3D.new(); fl.rotation_degrees = Vector3(-50, rad_to_deg(site.yaw) + 20, 0); fl.light_color = Color(0.85, 0.88, 1.0); fl.light_energy = 0.7; add_child(fl)
	c_pos = site.pos; _camera(1.0)
	hud = BattleHud.new(); root.add_child(hud); root.move_child(hud, 0); hud.setup(self)
	if main.auto == "": Input.mouse_mode = Input.MOUSE_MODE_VISIBLE
	_run()

func _exit_tree() -> void:
	for g in _hidden:
		if is_instance_valid(g): g.visible = true
	if is_instance_valid(hud): hud.queue_free()

# ---------- сітка ----------
func local(x: float, z: float) -> Vector3:
	var p: Vector3 = site.pos + Vector3(x, 0, z).rotated(Vector3.UP, site.yaw)
	p.y = w.y(p.x, p.z)
	return p

## Поле неправильної форми: об'єднання еліпсів, а всередині скелі, вози, мури.
func _grid() -> void:
	var ww := sqrt(3.0) * R
	var d: Dictionary = Db.battles[id]
	for r in ROWS:
		for c in COLS:
			var lx := (c - (COLS - 1) * 0.5 + (0.25 if r & 1 else -0.25)) * ww
			var lz := (r - (ROWS - 1) * 0.5) * 1.5 * R
			var p := local(lx, lz)
			var inb := false
			for el in d.shape:
				if pow((c + (0.25 if r & 1 else -0.25) - el[0]) / (el[2] + 0.6), 2.0) + pow((r - el[1]) / (el[3] + 0.5), 2.0) <= 1.0: inb = true
			if (w.land == "home" and p.y < Terrain.WATER + 0.3) or w.t.normal(p.x, p.z).y < 0.8: inb = false
			for q in w.blockers:
				if Vector2(q[0] - p.x, q[1] - p.z).length() < q[2] + 0.75: inb = false
			var rings := []
			for k in [0.52, 0.86, 0.95, 1.0]:
				var l := PackedVector3Array()
				for i in 12:
					var a := TAU * i / 12.0 + PI / 6.0
					var rr: float = R * k * (1.0 if i % 2 == 0 else 0.866)
					var q := local(lx + cos(a) * rr, lz + sin(a) * rr); q.y += 0.07 if id != "c_stairs" else 0.24; l.append(q)
				rings.append(l)
			cells.append({pos = p, ok = inb, inb = inb, ring = rings})
	for o in d.block:
		var i := idx(o[0], o[1])
		if cells[i].inb: cells[i].ok = false; _obstacle(o[2], cells[i].pos)
	# відрізані клаптики поля прибираємо
	var start := -1; var bd := 99.0
	for i in cells.size():
		if cells[i].ok and Vector2(i % COLS - 6, i / COLS - 10).length() < bd: bd = Vector2(i % COLS - 6, i / COLS - 10).length(); start = i
	var f: Dictionary = flood(start, 99)[0]
	for i in cells.size():
		if cells[i].ok and not f.has(i): cells[i].ok = false; cells[i].inb = false
	_border()

func _obstacle(kind: String, p: Vector3) -> void:
	var rng := RandomNumberGenerator.new(); rng.seed = int(p.x * 31 + p.z * 17)
	var ash: bool = id in ["farm", "fort"]
	var tone := Color(0.5, 0.46, 0.46) if ash else Color.WHITE
	if id.begins_with("c_"): tone = Color(0.55, 0.6, 0.72)
	var ry := rng.randf() * 360.0; var parts := []; var dy := 0.0
	match kind:
		"ice":
			var im := Art.mat(Color(0.5, 0.78, 0.95, 0.88), 0.08, 0.0, 0.06); im.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA; im.rim_enabled = true
			for q in 5:
				var pm := PrismMesh.new(); pm.size = Vector3(0.5, rng.randf_range(0.9, 2.3), 0.45); pm.material = im
				var mi := MeshInstance3D.new(); mi.mesh = pm; mi.position = p + Vector3(rng.randf_range(-0.6, 0.6), pm.size.y * 0.42, rng.randf_range(-0.6, 0.6)); mi.rotation = Vector3(rng.randf_range(-0.3, 0.3), rng.randf() * TAU, rng.randf_range(-0.3, 0.3)); add_child(mi)
			return
		"rock": parts = [["nature/Rock_Medium_%d" % rng.randi_range(1, 3), Art.xf(0, -0.2, 0, ry, 0.72)], ["nature/Rock_Medium_1", Art.xf(0.7, -0.15, 0.5, ry * 2, 0.3)]]
		"crate": parts = [["village/Prop_Crate", Art.xf(-0.4, 0, 0, 20)], ["village/Prop_Crate", Art.xf(0.55, 0, 0.35, 50, 0.75)], ["props/Barrel", Art.xf(0.3, 0, -0.7)]]
		"barrel": parts = [["props/Barrel", Art.xf(-0.4, 0, 0.2)], ["props/Barrel", Art.xf(0.4, 0, 0.35)], ["props/Barrel", Art.xf(0.1, 0, -0.45)]]
		"wagon": parts = [["village/Prop_Wagon", Art.xf(0.2, 0, 1.0, 95)]]
		"fence": parts = [["village/Prop_WoodenFence_Single", Art.xf(0, 0, 0, rad_to_deg(site.yaw))], ["village/Prop_WoodenFence_Single", Art.xf(0, 0.35, 0, rad_to_deg(site.yaw))]]
		"wall":
			parts = [["village/Wall_UnevenBrick_Straight", Art.xf(0, -1.3, 0, rad_to_deg(site.yaw), 1.18)]]; tone = Color(0.42, 0.39, 0.4)
		"dummy": parts = [["props/Dummy", Art.xf(0, 0, 0, ry)]]
		"log": parts = [["village/Roof_Log", Art.xf(0, 0.2, 0, ry, 0.22)], ["nature/Rock_Medium_2", Art.xf(0.3, -0.15, 0.4, ry, 0.35)]]
		"hay":
			var h := Art.hay(); h.position = p - Vector3(0, 0.08, 0); h.rotation.y = ry; h.scale = Vector3.ONE * rng.randf_range(0.9, 1.1); add_child(h); return
		"pillar": parts = [["village/Corner_ExteriorWide_Brick", Art.xf(0, 0, 0, 0)], ["village/Corner_ExteriorWide_Brick", Art.xf(0, 0, 0, 180)], ["village/Prop_Brick1", Art.xf(0.7, 0, 0.5, ry)]]; tone = Color(0.5, 0.54, 0.62)
		"fountain":
			var fn := Node3D.new(); fn.position = p; add_child(fn); var sm := Art.mat(Color(0.3, 0.33, 0.38), 0.9)
			Art._cyl(fn, 1.25, 1.2, 0.6, 0.3, sm); Art._cyl(fn, 0.28, 0.22, 1.5, 0.75, sm); Art._cyl(fn, 0.7, 0.75, 0.16, 1.5, sm); Art._cyl(fn, 1.1, 1.1, 0.05, 0.59, Art.mat(Color(0.2, 0.55, 0.7), 0.1, 0.0, 0.6)); return
		"tree":
			var m := w._mesh_of("DeadTree_1" if ash else "CommonTree_1", 7.0, 0.1, Color(0.95, 0.95, 0.75), 0.35)
			var mi := MeshInstance3D.new(); mi.mesh = m[0]; mi.transform = Transform3D(Basis(Vector3.UP, ry).scaled(Vector3.ONE * 0.5), p - Vector3(0, 0.1, 0)) * m[1]; add_child(mi); return
	var o := Art.merged(parts, tone); o.position = p + Vector3(0, dy, 0); add_child(o)

## Сусід у напрямку 0..5 (по 60 градусів), -1 — за краєм.
func side_of(i: int, d: int) -> int:
	var r := i / COLS; var c := i % COLS
	var o: Array = ([[1, 0], [1, 1], [0, 1], [-1, 0], [0, -1], [1, -1]] if r & 1 else [[1, 0], [0, 1], [-1, 1], [-1, 0], [-1, -1], [0, -1]])[d]
	var cc: int = c + o[0]; var rr: int = r + o[1]
	return idx(cc, rr) if cc >= 0 and cc < COLS and rr >= 0 and rr < ROWS else -1

func _border() -> void:
	var st := SurfaceTool.new(); st.begin(Mesh.PRIMITIVE_TRIANGLES)
	for i in cells.size():
		if not cells[i].inb: continue
		for d in 6:
			var j := side_of(i, d)
			if j >= 0 and cells[j].inb: continue
			var a: Array = cells[i].ring; var k0 := posmod(d * 2 - 2, 12)
			for s in 2:
				var k := (k0 + s) % 12; var q := (k + 1) % 12
				for v in [a[2][k], a[3][k], a[2][q], a[2][q], a[3][k], a[3][q]]: st.add_vertex(v + Vector3(0, 0.03, 0))
	var m := StandardMaterial3D.new(); m.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED; m.albedo_color = Color(0.95, 0.66, 0.16); m.cull_mode = BaseMaterial3D.CULL_DISABLED; m.emission_enabled = true; m.emission = Color(0.9, 0.5, 0.08); m.emission_energy_multiplier = 0.6
	st.set_material(m)
	border = MeshInstance3D.new(); border.mesh = st.commit(); border.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF; add_child(border)

func idx(c: int, r: int) -> int: return r * COLS + c
func nbrs(i: int) -> Array:
	var out := []
	for d in 6:
		var j := side_of(i, d)
		if j >= 0: out.append(j)
	return out

## Сусіди, між якими можна ступити: уступ вищий за 1.05 м непрохідний.
func near(i: int) -> Array:
	return nbrs(i).filter(func(j): return absf(cells[i].pos.y - cells[j].pos.y) <= 1.05)

func dist(a: int, b: int) -> int:
	var ar := a / COLS; var br := b / COLS
	var aq := a % COLS - (ar - (ar & 1)) / 2; var bq := b % COLS - (br - (br & 1)) / 2
	var dq := aq - bq; var dr := ar - br
	return (absi(dq) + absi(dr) + absi(dq + dr)) / 2

func at(i: int) -> Stack:
	for s in stacks:
		if s.n > 0 and s.cell == i: return s
	return null

func flood(from: int, lim: int, through := false) -> Array:
	var cost := {from: 0}; var pv := {}; var q := [from]
	while q.size():
		var a: int = q.pop_front()
		if cost[a] >= lim: continue
		for b in near(a):
			if cost.has(b) or not cells[b].ok or (not through and at(b) != null): continue
			cost[b] = cost[a] + 1; pv[b] = a; q.append(b)
	return [cost, pv]

func path_to(i: int, pv: Dictionary) -> Array:
	var p := [i]
	while pv.has(p[0]): p.push_front(pv[p[0]])
	return p

# ---------- загони ----------
func _place(list: Array, side: int) -> void:
	var n := list.size()
	var used := {}
	for k in n:
		var s := Stack.new(); s.id = list[k][0]; s.u = Db.units[s.id]; s.side = side; s.n = list[k][1]; s.n0 = s.n; s.slot = k - 1 if side == 0 else k; s.top = s.u.hp; s.shots = s.u.get("shots", 0)
		var c := roundi(1.5 + (k + 0.5) * (COLS - 3) / float(n) - 0.5)
		var shooter: bool = s.u.has("shots")
		if side == 0:
			c = 6 if k == 0 else roundi(1.5 + (k - 0.5) * (COLS - 3) / float(maxi(n - 1, 1)) - 0.5)
		var row := (ROWS - 1 if shooter else ROWS - (2 if k == 0 else 3)) if side == 0 else (0 if shooter else 2)
		var best := -1; var bd := 999.0
		for i in cells.size():
			if not cells[i].ok or used.has(i): continue
			var d := absf(i % COLS - c) + absf(i / COLS - row) * 1.5
			if d < bd: bd = d; best = i
		s.cell = best; used[best] = true
		s.node = Node3D.new(); add_child(s.node); s.node.position = cells[best].pos
		s.face = site.yaw + (PI if side == 0 else 0.0)
		s.node.rotation.y = s.face
		var f := figs_for(s, s.n)
		for i in f:
			var g := w.figure(s.id, i); s.node.add_child(g)
			var o: Vector2 = spot_of(s, i, f)
			g.position = Vector3(o.x, 0, o.y) * (1.0 if not s.u.get("beast", false) else 1.1)
			g.scale *= 0.95
			Art.play(g, s.u.idle, 0.0); Art.player_of(g).seek(randf() * 1.5); s.figs.append(g)
		stacks.append(s)
		if s.id == "hero": hs = s; hero = s.figs[0]
	_ground()

func spot_of(s: Stack, i: int, f: int) -> Vector2:
	if f <= 1: return Vector2.ZERO
	return FORM[i + 1] * 1.05 if s.u.has("big") else FORM[i]

func _ground() -> void:
	for s in stacks:
		if s.n <= 0: continue
		for g in s.figs:
			var p: Vector3 = s.node.global_transform * Vector3(g.position.x, 0, g.position.z)
			g.position.y = w.y(p.x, p.z) - s.node.position.y

func anim(s: Stack, n: String, sp := 1.0) -> void:
	for g in s.figs: Art.play(g, n, 0.15, sp * randf_range(0.93, 1.07))

func wait(t: float) -> void:
	if fast > 5.0:
		return
	await get_tree().create_timer(t / fast).timeout

func turn_to(s: Stack, p: Vector3) -> void:
	var d := p - s.node.position
	if Vector2(d.x, d.z).length() < 0.05: return
	s.face = atan2(d.x, d.z)

# ---------- хід бою ----------
func alive(side: int) -> Array:
	return stacks.filter(func(s): return s.n > 0 and s.side == side)

func _run() -> void:
	await get_tree().process_frame
	await wait(0.7)
	while not over:
		round_n += 1; casts = 0
		queue = stacks.filter(func(s): return s.n > 0)
		queue.sort_custom(func(a, b): return a.u.init > b.u.init if a.u.init != b.u.init else a.side < b.side)
		for s in queue:
			s.retal = true; s.waited = false; s.weak = 0; s.rage = 0
			s.cd = maxi(0, s.cd - 1)
			if s.u.get("regen", 0) > 0 and round_n > 1 and s.total() < s.n0 * int(s.u.hp): restore(s, s.u.regen)
			if s.stone_t > 0:
				s.stone_t -= 1
				if s.stone_t == 0: s.stone = 0
		while queue.size() and not over:
			cur = queue.pop_front()
			if cur.n <= 0: continue
			cur.guard = false; cur.spears = false; cur.ap = cur.u.spd
			if cur.slow: cur.slow = false; cur.ap = ceili(cur.ap / 2.0)
			if round_n == 1 and cur.side == 0 and G.has("p5"): cur.ap += 1
			hud.refresh()
			if cur.side == 0 and not auto: await _human()
			else: await _ai()
			if not is_inside_tree(): return
			_check_end()
		if round_n > 60 and auto: over = true
	player_turn = false; _draw()
	await wait(1.1)
	if not is_inside_tree(): return
	var left := {}
	for s in alive(0):
		if s.slot >= 0: left[s.slot] = s.n
	finished.emit({win = alive(1).is_empty(), left = left, rounds = round_n, hero = hs.n > 0, mana = mana})

func _check_end() -> void:
	if alive(0).is_empty() or alive(1).is_empty(): over = true

func _human() -> void:
	player_turn = true; mode = ""; side_i = 0
	Snd.play("turn", 0.35)
	_reach(); 
	if Inp.pad or cursor < 0: cursor = cur.cell
	_aim(); hud.refresh()
	await acted
	player_turn = false; _draw()

func _reach() -> void:
	var f := flood(cur.cell, cur.ap); reach = f[0]; prev = f[1]

func threatened(s: Stack) -> bool:
	for i in near(s.cell):
		var q := at(i)
		if q and q.side != s.side: return true
	return false

func can_shoot(s: Stack) -> bool: return s.shots > 0 and not threatened(s)

func melee_from(s: Stack, t: Stack) -> Array:
	var out := []
	for i in near(t.cell):
		if reach.has(i): out.append(i)
	out.sort_custom(func(a, b): return reach[a] < reach[b])
	return out

## Що станеться, якщо підтвердити вибір: move / melee / shoot / cast / ""
func intent() -> String:
	if not player_turn or busy or cursor < 0: return ""
	var t := at(cursor)
	if mode == "@": return "abil" if abil_ok(cur, t) else ""
	if mode != "":
		if t == null: return ""
		return "cast" if (Db.spells[mode].target == "enemy") == (t.side == 1) else ""
	if t and t.side == 1:
		if can_shoot(cur): return "shoot"
		return "melee" if not melee_from(cur, t).is_empty() else ""
	if t == null and reach.has(cursor) and cursor != cur.cell: return "move"
	return ""

func _aim() -> void:
	from_cell = -1
	if intent() == "melee":
		var l := melee_from(cur, at(cursor))
		if Inp.pad or _mouse_pt == Vector3.ZERO: from_cell = l[side_i % l.size()]
		else:
			var bd := 1e9
			for i in l:
				var d: float = cells[i].pos.distance_to(_mouse_pt)
				if d < bd: bd = d; from_cell = i
	_draw(); hud.hover()

func confirm() -> void:
	var it := intent()
	if it == "":
		if cursor >= 0 and cursor != cur.cell: Snd.play("error", 0.3)
		return
	busy = true
	var t := at(cursor); var c := cursor
	_draw()
	match it:
		"move":
			await walk(cur, path_to(c, prev)); cur.ap -= reach[c]
			var more := cur.ap > 0 or can_shoot(cur) or threatened(cur)
			busy = false
			if more: _reach(); _aim(); hud.refresh()
			else: acted.emit()
			return
		"shoot": await shoot(cur, t)
		"melee":
			if from_cell != cur.cell: await walk(cur, path_to(from_cell, prev))
			await melee(cur, t)
		"abil":
			mode = ""; await use_abil(cur, t)
			busy = false; _check_end()
			if over or _abil(cur).fin: acted.emit()
			else: _reach(); _aim(); hud.refresh()
			return
		"cast":
			await cast(mode, t); mode = ""
			busy = false
			_check_end()
			if over: acted.emit()
			else: _reach(); _aim(); hud.refresh()
			return
	busy = false; acted.emit()

func do_wait() -> void:
	if not player_turn or busy or cur.waited: return
	cur.waited = true; _requeue(cur); Snd.play("cloth", 0.4); acted.emit()

func _requeue(s: Stack) -> void:
	var i := queue.size()
	while i > 0 and queue[i - 1].waited and queue[i - 1].u.init < s.u.init: i -= 1
	queue.insert(i, s)

func do_guard() -> void:
	if not player_turn or busy: return
	cur.guard = true; Snd.play("wood", 0.6); hud.pop(cur, "Захист", Color(0.7, 0.85, 1.0)); acted.emit()

# ---------- активні вміння ----------
func _abil(s: Stack) -> Dictionary: return Db.abil.get(s.id, {})

func abil_ready(s: Stack) -> bool:
	var a := _abil(s)
	return not a.is_empty() and a.kind != "passive" and s.cd == 0 and (not a.get("ranged", false) or can_shoot(s))

func abil_ok(s: Stack, t: Stack) -> bool:
	if t == null: return false
	var a := _abil(s)
	if a.kind == "enemy": return t.side != s.side
	if t.side != s.side or dist(s.cell, t.cell) > a.get("reach", 99): return false
	return t.total() < t.n0 * int(t.u.hp) if a.id == "mend" else true

func do_abil() -> void:
	if not player_turn or busy: return
	if not abil_ready(cur): Snd.play("error", 0.4); return
	var a := _abil(cur)
	if a.kind != "self":
		mode = "@"; hud._snap_target(); _aim(); hud.refresh(); return
	busy = true; await use_abil(cur, cur); busy = false
	if a.fin: acted.emit()
	else: _reach(); _aim(); hud.refresh()

func use_abil(s: Stack, t: Stack) -> void:
	var a := _abil(s); s.cd = a.cd
	hud.pop(s, a.name, Color(1, 0.85, 0.5)); hud.refresh()
	match a.id:
		"sweep": s.sweep = true; Snd.play("blade", 0.5)
		"dash": s.ap += 3; Snd.play("cloth", 0.6)
		"spears": s.guard = true; s.spears = true; Snd.play("wood", 0.7)
		"wall":
			s.guard = true
			for i in near(s.cell):
				var q := at(i)
				if q and q.side == s.side: q.guard = true; hud.pop(q, "Захист", Color(0.7, 0.85, 1.0))
			Snd.play("wood", 0.8)
		"flash":
			burst(s.node.position + Vector3(0, 1.2, 0), Color(1, 0.9, 0.5), 40, 0.16, 5.0); _flash(s.node.position + Vector3(0, 1, 0), Color(1, 0.85, 0.45)); Snd.play("magic", 0.8)
			for i in near(s.cell):
				var q := at(i)
				if q and q.side != s.side: q.slow = true; q.weak = maxi(q.weak, 20); hud.pop(q, "Засліплено", Color(1, 0.95, 0.6))
		"rally":
			Snd.play("horn", 0.5); burst(s.node.position + Vector3(0, 1.4, 0), Color(1, 0.8, 0.35), 34, 0.13, 4.5)
			for q in alive(s.side):
				if dist(q.cell, s.cell) <= 4: q.rage = 25; hud.pop(q, "Шкода +25%", Color(1, 0.8, 0.4))
		"howl":
			Snd.play("horn", 0.4, 2.2); burst(s.node.position + Vector3(0, 1, 0), Color(0.8, 0.85, 1.0), 26, 0.12, 4.0)
			for q in alive(1 - s.side):
				if dist(q.cell, s.cell) <= 3: q.weak = 25; hud.pop(q, "Шкода -25%", Color(0.75, 0.8, 1.0))
		"daze":
			await shoot(s, t, 0.7)
			if t.n > 0: t.slow = true; hud.pop(t, "Приголомшено", Color(1, 0.9, 0.6))
		"volley":
			var hit := [t]
			for i in near(t.cell):
				var q := at(i)
				if q and q.side == t.side: hit.append(q)
			turn_to(s, t.node.position); s.shots -= 1; anim(s, s.u.shoot, 1.3); Snd.play("bow", 0.8)
			await wait(0.5)
			if fast <= 5.0:
				for q in hit:
					for g in s.figs: _missile(g.global_position + Vector3(0, 1.4, 0), q.node.position + Vector3(randf_range(-0.7, 0.7), 0.5, randf_range(-0.7, 0.7)), randf_range(0.6, 0.85), false, s.side == 1)
			await wait(0.75); Snd.play("arrow", 0.8)
			for q in hit: hurt(q, maxi(1, int(roll(damage(s, q, true)) * 0.65)))
			await wait(0.6)
			if s.n > 0: anim(s, s.u.idle)
		"mend":
			turn_to(s, t.node.position); anim(s, "Spell_Simple_Shoot"); Snd.play("magic", 0.6)
			await wait(0.4); restore(t, int(s.n * 6 * (1.3 if s.side == 0 and G.has("o3") else 1.0))); burst(t.node.position + Vector3(0, 1, 0), Color(0.8, 1, 0.5), 24, 0.1, 3.0, 1.0)
			await wait(0.5); anim(s, s.u.idle)
		"ward":
			turn_to(s, t.node.position); anim(s, "Spell_Simple_Shoot"); Snd.play("magic", 0.6)
			await wait(0.4); t.stone = maxi(t.stone, 30); t.stone_t = 3; burst(t.node.position + Vector3(0, 1, 0), Color(0.4, 0.8, 1.0), 24, 0.1, 3.0, 1.0); hud.pop(t, "Шкода -30%", Color(0.6, 0.85, 1.0))
			await wait(0.4); anim(s, s.u.idle)
	await wait(0.35)

func restore(t: Stack, p: int) -> void:
	var nt := mini(t.n0 * int(t.u.hp), t.total() + p); var gain := nt - t.total(); var was := t.n
	t.n = ceili(nt / float(t.u.hp)); t.top = nt - (t.n - 1) * int(t.u.hp)
	var want := figs_for(t, t.n)
	while t.figs.size() < want:
		var i := t.figs.size(); var g := w.figure(t.id, i); t.node.add_child(g); g.scale *= 0.95; var o := spot_of(t, i, want); g.position = Vector3(o.x, 0, o.y); Art.play(g, t.u.idle); t.figs.append(g)
	hud.pop(t, "+%d" % gain + ("   повернулося %d" % (t.n - was) if t.n > was else ""), Color(0.7, 1, 0.55))

func high(a: Stack, d: Stack) -> bool: return cells[a.cell].pos.y - cells[d.cell].pos.y > 0.9

## Чи прикриває ціль від стрільця перешкода поруч.
func cover(a: Stack, d: Stack) -> bool:
	for i in nbrs(d.cell):
		if cells[i].inb and not cells[i].ok and dist(i, a.cell) < dist(d.cell, a.cell): return true
	return false

func walk(s: Stack, p: Array) -> void:
	if p.size() < 2: return
	anim(s, s.u.walk, 1.0)
	var v := 5.4 if s.u.get("beast", false) else (2.0 if "Zombie" in s.u.walk else (2.4 if s.u.walk == "Walk" else 4.2))
	for k in range(1, p.size()):
		var a: Vector3 = s.node.position; var b: Vector3 = cells[p[k]].pos
		turn_to(s, b)
		if k % 2: Snd.play("step", 0.25)
		if fast > 5.0: s.node.position = b; continue
		var tw := create_tween(); tw.tween_property(s.node, "position", b, a.distance_to(b) / v / fast)
		await tw.finished
	s.cell = p[-1]
	anim(s, s.u.idle)

# ---------- шкода ----------
func damage(a: Stack, d: Stack, ranged: bool, back := false, cell := -1) -> Array:
	var A: float = a.u.atk + (G.stat("atk") if a.side == 0 else 0)
	var D: float = d.u.def + (G.stat("def") if d.side == 0 else 0)
	if d.guard: D = D * 1.3 + 2.0
	if a.u.get("magic", false) and ranged: D = 0.0
	var m := clampf(1.0 + 0.05 * (A - D), 0.3, 3.0)
	if a.id == "militia" and a.n >= 6: m *= 1.2
	if a.u.get("boss", false) and a.total() < a.u.hp * 0.5: m *= 1.3
	if ranged:
		if d.id in ["swords", "ash_knights", "fog_guards", "frost_guards"] and not a.u.get("magic", false): m *= 0.65
		if dist(a.cell, d.cell) > int(a.u.get("range", 9)): m *= 0.5
		if high(a, d): m *= 1.2
	elif a.u.has("shots"): m *= 0.5
	if ranged and d.u.get("ghost", false): m *= 0.75
	if ranged and cover(a, d): m *= 0.7
	if a.rage > 0: m *= 1.0 + a.rage / 100.0
	if a.weak > 0: m *= 1.0 - a.weak / 100.0
	if a.side == 0:
		if not ranged and G.has("p2"): m *= 1.12
		if ranged and G.has("a2"): m *= 1.12
		if a.u.get("beast", false) and G.has("p3"): m *= 1.2
		if d.n < d.n0 and G.has("a4"): m *= 1.2
	else:
		if back and G.has("a5"): m *= 0.7
		if round_n == 1 and G.has("o5"): m *= 0.75
	if d.stone > 0: m *= 1.0 - d.stone / 100.0
	return [maxi(1, int(a.n * a.u.dmg[0] * m)), maxi(1, int(a.n * a.u.dmg[1] * m))]

func kills(d: Stack, x: int) -> int:
	var t := d.total() - x
	return d.n if t <= 0 else d.n - ceili(t / float(d.u.hp))

func hurt(d: Stack, x: int, src := Vector3.ZERO) -> void:
	var k := kills(d, x); var t := d.total() - x
	d.n -= k
	d.top = 0 if d.n <= 0 else t - (d.n - 1) * int(d.u.hp)
	d.flash = 1.0
	hud.pop(d, "-%d" % x + ("   полягло %d" % k if k > 0 else ""), Color(1, 0.55, 0.4))
	Snd.play("hurt", 0.7)
	burst(d.node.position + Vector3(0, 1.0, 0), Color(1.0, 0.45, 0.15) if d.side == 1 else Color(0.7, 0.1, 0.08), 14, 0.09)
	var keep := figs_for(d, d.n)
	keep = mini(keep, d.figs.size())
	while d.figs.size() > keep:
		var g: Node3D = d.figs.pop_back()
		var gp := g.global_transform
		d.node.remove_child(g); add_child(g); g.global_transform = gp
		Art.play(g, "Death" if d.u.get("beast", false) else "Death01", 0.1, randf_range(0.9, 1.15))
		var tw := g.create_tween(); tw.tween_interval(2.6); tw.tween_property(g, "position:y", g.position.y - 0.8, 1.4); tw.tween_callback(g.queue_free)
	if d == hs and d.n <= 0: mode = ""; hud.pop(d, "Ярину поранено!", Color(1, 0.8, 0.4)); G.toast.emit("Ярину поранено. Військо б'ється далі, але заклять до кінця бою не буде")
	if k > 0: Snd.play("fall", 0.6)
	for g in d.figs: Art.play(g, d.u.get("react", "Idle_HitReact1") if d.u.get("beast", false) else "Hit_Chest", 0.05)
	hud.refresh()
	_settle(d)

## Скільки постатей показувати: одна на двох воїнів, звірів до трьох.
func figs_for(d: Stack, n: int) -> int:
	if n <= 0: return 0
	if d.u.get("boss", false) or d.u.get("hero", false): return 1
	if d.u.has("big"): return mini(2, n)
	return mini(3 if d.u.get("beast", false) else 5, ceili(n / 2.0))

func _settle(d: Stack) -> void:
	await wait(0.65)
	if d.n > 0 and is_inside_tree(): anim(d, d.u.idle)

func roll(r: Array) -> int:
	var x := (randf() + randf()) * 0.5
	return roundi(lerpf(r[0], r[1], x))

func melee(a: Stack, d: Stack) -> void:
	if d.spears:
		d.spears = false; hud.pop(d, "Списи!", Color(1, 0.85, 0.5)); await _strike(d, a, true); await wait(0.2)
		if a.n <= 0: return
	var part := 0.5 if a.sweep else (0.4 if _abil(a).get("id", "") == "cleave" else 0.0)
	a.sweep = false
	await _strike(a, d, false)
	if part > 0.0:
		for i in near(a.cell):
			var q := at(i)
			if q and q.side != a.side and q != d: hurt(q, maxi(1, int(roll(damage(a, q, false)) * part)))
		await wait(0.3)
	if d.n > 0 and a.n > 0 and d.retal and a.u.trait_name != "Наскок":
		d.retal = false
		await wait(0.25)
		await _strike(d, a, true)
	await wait(0.35)

func _strike(a: Stack, d: Stack, back: bool) -> void:
	turn_to(a, d.node.position)
	if not back or d.n > 0: turn_to(d, a.node.position)
	await wait(0.16)
	anim(a, a.u.hit, 1.15)
	var home := cells[a.cell].pos as Vector3
	if fast <= 5.0:
		var tw := create_tween(); var fwd: Vector3 = home + (d.node.position - home).normalized() * 0.75
		tw.tween_property(a.node, "position", fwd, 0.22 / fast)
		await wait(0.42)
	Snd.play("blade", 0.7)
	hurt(d, roll(damage(a, d, false, back)))
	await wait(0.45)
	if fast <= 5.0:
		var t2 := create_tween(); t2.tween_property(a.node, "position", home, 0.25 / fast)
	if a.n > 0: anim(a, a.u.idle)

func shoot(a: Stack, d: Stack, k := 1.0) -> void:
	turn_to(a, d.node.position); a.shots -= 1
	anim(a, a.u.shoot, 1.3); Snd.play("magic" if a.u.get("magic", false) else "bow", 0.6)
	await wait(0.5)
	var dur := 0.32 + a.node.position.distance_to(d.node.position) * 0.022
	if fast <= 5.0:
		for g in a.figs:
			var to := d.node.position + Vector3(randf_range(-0.6, 0.6), 0.9, randf_range(-0.6, 0.6))
			_missile(g.global_position + Vector3(0, 1.4, 0), to, dur * randf_range(0.92, 1.08), a.u.get("magic", false), a.side == 1, Color(0.4, 0.8, 1.0), 0.1, a.u.get("stone_shot", false))
	await wait(dur)
	Snd.play("arrow", 0.7)
	hurt(d, maxi(1, int(roll(damage(a, d, true)) * k)))
	await wait(0.6)
	if a.n > 0: anim(a, a.u.idle)

func _missile(a: Vector3, b: Vector3, t: float, magic: bool, ash: bool, col := Color(0.4, 0.8, 1.0), size := 0.1, pebble := false) -> void:
	var n := Node3D.new(); add_child(n); n.position = a
	var mi := MeshInstance3D.new(); n.add_child(mi)
	if magic:
		var s := SphereMesh.new(); s.radius = size; s.height = size * 2; s.material = Art.mat(col, 0.3, 0.0, 5.0); mi.mesh = s
		var l := OmniLight3D.new(); l.light_color = col; l.light_energy = 1.5; l.omni_range = 4.0; n.add_child(l)
	elif pebble:
		var s := SphereMesh.new(); s.radius = 0.07; s.height = 0.13; s.radial_segments = 8; s.rings = 4; s.material = Art.mat(Color(1, 0.4, 0.1), 0.5, 0, 2.5) if ash else Art.mat(Color(0.5, 0.48, 0.45)); mi.mesh = s
	else:
		var c := CylinderMesh.new(); c.top_radius = 0.012; c.bottom_radius = 0.02; c.height = 0.85; c.radial_segments = 5
		c.material = Art.mat(Color(1, 0.4, 0.1), 0.5, 0, 2.5) if ash else Art.mat(Color(0.5, 0.36, 0.2)); mi.mesh = c; mi.rotation.x = PI / 2
	var arc := 0.8 + a.distance_to(b) * (0.09 if magic else 0.17)
	var f := func(k: float):
		var p := a.lerp(b, k) + Vector3(0, arc * 4.0 * k * (1.0 - k), 0)
		if p.distance_to(n.position) > 0.01 and absf((p - n.position).normalized().y) < 0.99: n.look_at(p)
		n.position = p
	var tw := create_tween(); tw.tween_method(f, 0.01, 1.0, t / fast); tw.tween_callback(n.queue_free)

func burst(p: Vector3, c: Color, n: int, size: float, up := 2.4, life := 0.7) -> void:
	if fast > 5.0: return
	var g := CPUParticles3D.new(); g.one_shot = true; g.explosiveness = 0.95; g.amount = n; g.lifetime = life; g.direction = Vector3.UP; g.spread = 70
	g.initial_velocity_min = up * 0.4; g.initial_velocity_max = up; g.gravity = Vector3(0, -5.0, 0); g.scale_amount_min = 0.5; g.scale_amount_max = 1.2
	var q := QuadMesh.new(); q.size = Vector2.ONE * size * 2.0; var m := StandardMaterial3D.new(); m.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED; m.billboard_mode = BaseMaterial3D.BILLBOARD_PARTICLES
	m.albedo_color = c * 1.6; m.albedo_color.a = 1.0; m.albedo_texture = World.blob(); m.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA; m.blend_mode = BaseMaterial3D.BLEND_MODE_ADD if c.r > 0.75 or c.b > 0.75 else BaseMaterial3D.BLEND_MODE_MIX
	q.material = m; g.mesh = q; g.position = p; add_child(g); g.emitting = true
	g.finished.connect(g.queue_free)

func forecast() -> Array:
	var it := intent(); var t := at(cursor) if cursor >= 0 else null
	if t == null or not it in ["melee", "shoot", "cast", "abil"]: return []
	var out := []; var k := 1.0
	if it == "cast":
		var sp := spell_power(mode)
		if mode == "fire":
			var x := int(sp * (1.0 - t.stone / 100.0)); return ["Шкода %d, поляже %d" % [x, kills(t, x)]]
		if mode == "heal": return ["+%d здоров'я" % mini(sp, t.n0 * int(t.u.hp) - t.total())]
		return ["Шкода -%d%%, 3 раунди" % sp]
	if it == "abil":
		var a := _abil(cur)
		if a.kind == "ally": return [a.name + (": +%d здоров'я" % mini(int(cur.n * 6 * (1.3 if G.has("o3") else 1.0)), t.n0 * int(t.u.hp) - t.total()) if a.id == "mend" else "")]
		k = 0.65 if a.id == "volley" else 0.7
	var rg := it != "melee"
	var r := damage(cur, t, rg); r = [maxi(1, int(r[0] * k)), maxi(1, int(r[1] * k))]
	var k0 := kills(t, r[0]); var k1 := kills(t, r[1])
	out.append("Шкода %d-%d, поляже %s" % [r[0], r[1], str(k0) if k0 == k1 else "%d-%d" % [k0, k1]])
	if rg and high(cur, t): out.append("З висоти: шкода +20%")
	if rg and cover(cur, t): out.append("Ціль в укритті: шкода -30%")
	if it == "melee":
		if t.spears: out.append("Стіна списів: вдарять першими")
		elif t.retal and cur.u.trait_name != "Наскок": out.append("Відповість ударом")
	return out

# ---------- закляття ----------
func spell_power(s: String) -> int:
	var lv: int = G.s.spells[s] - 1; var p: int = Db.spells[s].power[lv]
	if s == "stone": return p
	var k: float = 1.0 + 0.08 * G.stat("magic")
	if s == "fire" and G.has("a3"): k += 0.25
	if s == "heal" and G.has("o3"): k += 0.3
	return int(p * k)

func spell_cost(s: String) -> int: return Db.spells[s].cost[G.s.spells[s] - 1] - (1 if G.has("m3") else 0)

## Закляття читає лише Ярина, доки стоїть на ногах, і лише у свій хід.
func hero_turn() -> bool: return cur == hs and hs.n > 0
func casts_left() -> bool: return casts < (2 if G.has("m4") else 1)
func can_cast(s: String) -> bool: return hero_turn() and casts < (2 if G.has("m4") else 1) and mana >= spell_cost(s)

func cast(s: String, t: Stack) -> void:
	mana -= spell_cost(s); casts += 1; hud.refresh()
	var sp: Dictionary = Db.spells[s]; var p := spell_power(s)
	if t != hs: turn_to(hs, t.node.position)
	Art.play(hero, "Spell_Simple_Shoot", 0.1); Snd.play("magic", 0.8)
	hud.pop_at(hs.node.position + Vector3(0, 2.2, 0), sp.name, sp.col)
	await wait(0.45)
	var c: Vector3 = t.node.position + Vector3(0, 0.9, 0)
	match s:
		"fire":
			if fast <= 5.0: _missile(hs.node.position + Vector3(0, 1.6, 0), c, 0.6, true, false, sp.col, 0.24)
			await wait(0.6)
			Snd.play("fire", 1.0); burst(c, Color(1, 0.4, 0.08), 46, 0.24, 5.0, 0.9); _flash(c, sp.col)
			hurt(t, int(p * (1.0 - t.stone / 100.0)))
		"heal":
			_flash(c, sp.col); burst(c, Color(1, 0.85, 0.4), 36, 0.13, 3.4, 1.1)
			restore(t, p)
		"stone":
			_flash(c, sp.col); burst(c, Color(0.5, 0.52, 0.4), 30, 0.14, 2.6, 0.9); t.stone = p; t.stone_t = 4
			hud.pop(t, "Шкода -%d%%" % p, sp.col); Snd.play("fire", 0.5, 0.7)
	await wait(0.8)
	if hs.n > 0: Art.play(hero, hs.u.idle, 0.3)
	hud.refresh()

func _flash(p: Vector3, c: Color) -> void:
	var l := OmniLight3D.new(); l.light_color = c; l.light_energy = 6.0; l.omni_range = 7.0; l.position = p + Vector3(0, 0.8, 0); add_child(l)
	var tw := create_tween(); tw.tween_property(l, "light_energy", 0.0, 0.7); tw.tween_callback(l.queue_free)

# ---------- суперник ----------
func _value(a: Stack, d: Stack, ranged: bool) -> float:
	var r := damage(a, d, ranged); var x: float = minf((r[0] + r[1]) * 0.5, d.total())
	var v: float = x / d.u.hp * Db.power(d.id, 1)
	if d.u.has("shots"): v *= 1.25
	if not ranged and d.retal and a.u.trait_name != "Наскок":
		var left := d.n - kills(d, int(x))
		if left > 0:
			var q := damage(d, a, false); v -= (q[0] + q[1]) * 0.5 * left / d.n / a.u.hp * Db.power(a.id, 1) * 0.45
	return v

func _ai() -> void:
	busy = true
	hud.hover(); _draw()
	await wait(0.35)
	if cur == hs and abil_ready(cur) and round_n > 1: await use_abil(cur, cur)
	if cur == hs and casts == 0:
		var foe: Array = alive(1); foe.sort_custom(func(a, b): return a.total() > b.total())
		var hurt_one: Array = alive(0).filter(func(s): return s.n0 * int(s.u.hp) - s.total() > spell_power("heal") * 0.9 and (s == hs or Db.units[s.id].cost > 30))
		if hurt_one.size() and can_cast("heal"): await cast("heal", hurt_one[0])
		elif can_cast("fire"): await cast("fire", foe[0])
		if alive(1).is_empty(): busy = false; return
	_reach()
	var foes := alive(1 - cur.side)
	var best: Stack = null; var bv := -1e9
	if cur.side == 0 and abil_ready(cur) and cur.id == "healers":
		for q in alive(0):
			if abil_ok(cur, q) and q.n < q.n0: await use_abil(cur, q); busy = false; return
	if can_shoot(cur):
		if _abil(cur).get("id", "") == "daze" and cur.side == 1 and abil_ready(cur) and round_n > 1:
			var tg: Array = foes.duplicate(); tg.sort_custom(func(x, y): return x.u.spd > y.u.spd)
			await use_abil(cur, tg[0]); busy = false; return
		if _abil(cur).get("id", "") == "volley" and abil_ready(cur):
			for d in foes:
				var k := 0
				for i in near(d.cell):
					var q := at(i)
					if q and q.side == d.side: k += 1
				if k > 0: await use_abil(cur, d); busy = false; return
		for d in foes:
			var v := _value(cur, d, true)
			if v > bv: bv = v; best = d
		await shoot(cur, best); busy = false; return
	var spot := -1
	for d in foes:
		var l := melee_from(cur, d)
		if l.is_empty(): continue
		var v := _value(cur, d, false)
		if v > bv: bv = v; best = d; spot = l[0]
	if best:
		if spot != cur.cell: await walk(cur, path_to(spot, prev))
		await melee(cur, best); busy = false; return
	# підійти ближче до найближчого ворога
	var goal := -1; var gd := 999; var need := 999
	for d in foes:
		var f: Dictionary = flood(d.cell, 40, true)[0]
		if not f.has(cur.cell) or f[cur.cell] >= need: continue
		need = f[cur.cell]; gd = 999
		for i in reach:
			if f.has(i) and f[i] < gd: gd = f[i]; goal = i
	if goal >= 0 and goal != cur.cell: await walk(cur, path_to(goal, prev))
	else: cur.guard = true
	await wait(0.15)
	busy = false

# ---------- малювання гексів ----------
func _fill(i: int, c: Color) -> void:
	if w.land == "snow": c = Color(c.r * 0.75, c.g * 0.75, c.b * 0.75, minf(1.0, c.a * 1.5))
	var r: Array = cells[i].ring; var m: Vector3 = cells[i].pos + Vector3(0, 0.07, 0)
	for k in 12:
		var j := (k + 1) % 12
		var a: Vector3 = r[0][k]; var b: Vector3 = r[0][j]; var d: Vector3 = r[1][k]; var e: Vector3 = r[1][j]
		for v in [m, a, b, a, d, b, b, d, e]:
			mesh.surface_set_color(c); mesh.surface_add_vertex(v)

func _edge(i: int, c: Color, inner := 1) -> void:
	if w.land == "snow": c = Color(0.1, 0.2, 0.35, 0.3) if c.a < 0.12 and c.a > 0.0 else Color(c.r * 0.7, c.g * 0.7, c.b * 0.7, c.a)
	var r: Array = cells[i].ring
	for k in 12:
		var j := (k + 1) % 12
		for v in [r[inner][k], r[2][k], r[inner][j], r[inner][j], r[2][k], r[2][j]]:
			mesh.surface_set_color(c); mesh.surface_add_vertex(v + Vector3(0, 0.012, 0))

func _draw() -> void:
	mesh.clear_surfaces()
	mesh.surface_begin(Mesh.PRIMITIVE_TRIANGLES)
	var act := player_turn and not busy
	for i in cells.size():
		if not cells[i].ok: continue
		_edge(i, Color(0.95, 0.88, 0.75, 0.09))
	threat = {}
	var hv := at(cursor) if act and cursor >= 0 and mode == "" else null
	if hv and hv.side == 1:
		var f: Dictionary = flood(hv.cell, hv.u.spd)[0]
		if hv.shots > 0 and not threatened(hv):
			for i in cells.size():
				if cells[i].ok and dist(i, hv.cell) <= int(hv.u.get("range", 9)): threat[i] = true
		for i in f:
			threat[i] = true
			for j in near(i):
				if cells[j].ok: threat[j] = true
		for i in threat: _fill(i, Color(0.8, 0.07, 0.03, 0.26))
	if cur and cur.n > 0: _fill(cur.cell, Color(0.9, 0.6, 0.1, 0.35)); _edge(cur.cell, Color(0.95, 0.65, 0.12, 0.95))
	if act:
		if mode == "":
			for i in reach:
				if i != cur.cell: _fill(i, Color(0.1, 0.62, 0.16, 0.3)); _edge(i, Color(0.2, 0.8, 0.25, 0.75))
			for d in alive(1):
				if can_shoot(cur) or not melee_from(cur, d).is_empty(): _fill(d.cell, Color(0.85, 0.06, 0.03, 0.45)); _edge(d.cell, Color(0.95, 0.12, 0.06, 0.95))
		elif mode == "@":
			for d in stacks:
				if d.n > 0 and abil_ok(cur, d): _fill(d.cell, Color(1, 0.75, 0.2, 0.4)); _edge(d.cell, Color(1, 0.8, 0.3, 0.95))
		else:
			var col: Color = Db.spells[mode].col
			for d in alive(1 if Db.spells[mode].target == "enemy" else 0): _fill(d.cell, Color(col, 0.34)); _edge(d.cell, Color(col, 0.95))
		if from_cell >= 0: _fill(from_cell, Color(0.3, 0.9, 0.3, 0.55)); _edge(from_cell, Color(0.7, 1, 0.7, 1))
		if cursor >= 0: _edge(cursor, Color(1, 1, 1, 0.95))
	else: _edge(0, Color(0, 0, 0, 0))
	mesh.surface_end()

# ---------- керування ----------
func _unhandled_input(e: InputEvent) -> void:
	if main.screens.busy(): return
	if e is InputEventMouseButton and e.pressed:
		if e.button_index == MOUSE_BUTTON_WHEEL_UP: c_dist = maxf(9.0, c_dist - 1.4)
		elif e.button_index == MOUSE_BUTTON_WHEEL_DOWN: c_dist = minf(36.0, c_dist + 1.4)
	if e is InputEventMouseMotion:
		if e.button_mask & MOUSE_BUTTON_MASK_MIDDLE: c_yaw -= e.relative.x * 0.006; c_pitch = clampf(c_pitch - e.relative.y * 0.004, -1.35, -0.35)
		elif player_turn and not busy and not hud.book_open(): _pick(e.position)
	if hud.book_open():
		if e.is_action_pressed("b_back") or e.is_action_pressed("b_book"): hud.close_book(); get_viewport().set_input_as_handled()
		return
	if e.is_action_pressed("pause") and mode == "":
		var was := Input.mouse_mode
		await main.pause(false); Input.mouse_mode = was
		return
	if not player_turn or busy: return
	if e.is_action_pressed("b_back") and mode != "": mode = ""; Snd.play("close", 0.5); _aim(); hud.refresh()
	elif e.is_action_pressed("b_ok"):
		if e is InputEventMouseButton: _pick(e.position)
		confirm()
	elif e.is_action_pressed("b_book"):
		if hero_turn(): hud.open_book()
		else: Snd.play("error", 0.4); hud.pop(cur, "Закляття читає Ярина у свій хід" if hs.n > 0 else "Ярину поранено: заклять немає", Color(0.8, 0.85, 1.0))
	elif e.is_action_pressed("b_wait"): do_wait()
	elif e.is_action_pressed("b_def"): do_guard()
	elif e.is_action_pressed("b_abil"): do_abil()
	elif e.is_action_pressed("b_info"):
		var q := at(cursor) if cursor >= 0 else null
		if q == null: q = cur
		await main.screens.inspect(q.id, q.n, q.side == 1)
	elif e.is_action_pressed("b_side"): side_i += 1; _mouse_pt = Vector3.ZERO; _aim()

func _pick(p: Vector2) -> void:
	var o := cam.project_ray_origin(p); var d := cam.project_ray_normal(p)
	if d.y > -0.05: return
	var h: float = site.pos.y; var q := Vector3.ZERO
	for i in 4: q = o + d * ((h - o.y) / d.y); h = w.y(q.x, q.z)
	_mouse_pt = q
	var best := -1; var bd := R
	for i in cells.size():
		var x: float = Vector2(cells[i].pos.x - q.x, cells[i].pos.z - q.z).length()
		if x < bd and cells[i].inb: bd = x; best = i
	# наведення на самих воїнів, не лише на землю
	for s in stacks:
		if s.n <= 0: continue
		var c := cam.unproject_position(s.node.position + Vector3(0, 1.0, 0))
		if c.distance_to(p) < 34.0: best = s.cell
	cursor = best; _aim()

func _process(dt: float) -> void:
	for s in stacks:
		if s.n > 0: s.node.rotation.y = lerp_angle(s.node.rotation.y, s.face, 1.0 - exp(-dt * 12.0 * fast))
	_ground()
	if main.screens.busy() or hud.book_open(): _camera(1.0 - exp(-dt * 7.0)); return
	var v := Input.get_vector("cam_l", "cam_r", "cam_u", "cam_d", 0.2)
	c_yaw -= v.x * dt * 2.0; c_dist = clampf(c_dist + v.y * dt * 13.0, 9.0, 36.0)
	c_yaw += (Input.get_action_strength("b_rl") - Input.get_action_strength("b_rr")) * dt * 1.8
	if not Inp.pad:
		var k := Input.get_vector("left", "right", "fwd", "back")
		c_pan = (c_pan + Vector3(k.x, 0, k.y).rotated(Vector3.UP, site.yaw + c_yaw) * dt * 13.0).limit_length(15.0)
	elif player_turn and not busy:
		var k := Input.get_vector("left", "right", "fwd", "back", 0.45) + Input.get_vector("b_lf", "b_rt", "b_up", "b_dn")
		if k.length() < 0.4: _rep = 0.0
		else:
			_rep -= dt
			if _rep <= 0.0: _rep = 0.17; _step(Vector3(k.x, 0, k.y).rotated(Vector3.UP, site.yaw + c_yaw).normalized())
	_camera(1.0 - exp(-dt * 7.0))

func _step(d: Vector3) -> void:
	if cursor < 0: cursor = cur.cell
	var best := -1; var bs := 0.35
	for q in nbrs(cursor):
		var o: Vector3 = cells[q].pos - cells[cursor].pos; o.y = 0
		var s := o.normalized().dot(d)
		if s > bs and cells[q].inb: bs = s; best = q
	if best >= 0:
		cursor = best; side_i = 0; Snd.play("move", 0.2); _aim()

func _camera(k: float) -> void:
	var c: Vector3 = site.pos + c_pan + Vector3(0, 0, 0.9).rotated(Vector3.UP, site.yaw)
	if cur and cur.n > 0: c = c.lerp(cur.node.position, 0.22)
	c_pos = c_pos.lerp(c, k)
	var b := Basis(Vector3.UP, site.yaw + c_yaw) * Basis(Vector3.RIGHT, c_pitch)
	var p := c_pos + b * Vector3(0, 0, c_dist)
	p.y = maxf(p.y, w.y(p.x, p.z) + 1.0)
	cam.global_transform = Transform3D(b, cam.global_position.lerp(p, k) if k < 1.0 else p)
