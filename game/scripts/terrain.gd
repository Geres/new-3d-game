class_name Terrain extends Node3D
## Рельєф землі «Вільшанське прикордоння»: висоти, дорога, річка, поверхня.

const H := 128
const N := 257
const WATER := -0.15
var hm := PackedFloat32Array()
var road := PackedFloat32Array()
var riv := PackedFloat32Array()
var mat: ShaderMaterial

# [x, z, радіус, спад, висота]
var kind := "home"
const FLATS := [[-30.0, 22.0, 25.0, 16.0, 3.4], [0.0, 84.0, 9.0, 12.0, 4.0], [56.0, 46.0, 17.0, 15.0, 4.2], [-22.0, -84.0, 24.0, 24.0, 9.5], [18.0, -43.0, 13.0, 12.0, 2.0], [-86.0, -4.0, 8.0, 12.0, 6.0], [-64.0, 60.0, 17.0, 14.0, 4.4], [50.0, 8.0, 13.0, 11.0, 4.0], [-66.0, -78.0, 13.0, 12.0, 6.5], [30.0, 66.0, 7.0, 8.0, 4.2]]
const SNOW_FLATS := [[0.0, 94.0, 12.0, 12.0, 4.0], [-28.0, 60.0, 21.0, 14.0, 4.5], [36.0, 62.0, 8.0, 9.0, 5.0], [0.0, 28.0, 17.0, 10.0, 5.5], [-60.0, -4.0, 20.0, 12.0, 2.5], [58.0, -4.0, 17.0, 10.0, 8.0], [0.0, -28.0, 18.0, 10.0, 7.0], [0.0, -60.0, 24.0, 12.0, 8.0], [0.0, -92.0, 22.0, 9.0, 10.2]]
const SNOW_ROADS := [[[0, 96], [-4, 76], [-14, 62], [-8, 46], [0, 28], [0, 4], [0, -14], [0, -44], [0, -90]], [[-14, 62], [10, 66], [34, 62]], [[0, 8], [-18, 2], [-42, -4]], [[0, 8], [22, 4], [44, -4]]]
const ROADS := [[[2, 88], [-3, 66], [-8, 48], [-22, 32], [-18, 14], [2, -2], [18, -10], [18, -31], [8, -52], [-14, -64], [-22, -80]], [[-8, 48], [16, 54], [38, 48], [54, 46]], [[-22, 32], [-36, 24], [-48, 18]]]
const RIVER := [[-140, -66], [-92, -44], [-46, -30], [-6, -25], [18, -21], [46, -14], [86, -20], [140, -36]]

var _n1 := FastNoiseLite.new()
var _n2 := FastNoiseLite.new()

static func ss(a: float, b: float, x: float) -> float:
	return smoothstep(a, b, x) if a < b else 1.0 - smoothstep(b, a, x)

func _dist(lines: Array, reach: int) -> PackedFloat32Array:
	var out := PackedFloat32Array()
	out.resize(N * N); out.fill(99.0)
	for l in lines:
		var c := Curve2D.new()
		for i in l.size():
			var p := Vector2(l[i][0], l[i][1])
			var a := Vector2(l[maxi(i - 1, 0)][0], l[maxi(i - 1, 0)][1])
			var b := Vector2(l[mini(i + 1, l.size() - 1)][0], l[mini(i + 1, l.size() - 1)][1])
			var t := (b - a) / 6.0
			c.add_point(p, -t, t)
		c.bake_interval = 1.5
		for q in c.get_baked_points():
			var cx := roundi(q.x) + H; var cz := roundi(q.y) + H
			for z in range(maxi(cz - reach, 0), mini(cz + reach, N - 1) + 1):
				for x in range(maxi(cx - reach, 0), mini(cx + reach, N - 1) + 1):
					var d := Vector2(x - H, z - H).distance_to(q)
					var i := z * N + x
					if d < out[i]: out[i] = d
	return out

func build() -> void:
	if kind != "home": _alt(); return
	_n1.seed = 7; _n1.frequency = 0.011; _n1.fractal_octaves = 3
	_n2.seed = 21; _n2.frequency = 0.06; _n2.fractal_octaves = 2
	road = _dist(ROADS, 12)
	riv = _dist([RIVER], 26)
	hm.resize(N * N)
	for z in N:
		for x in N:
			var wx := float(x - H); var wz := float(z - H)
			var i := z * N + x
			var fine := _n2.get_noise_2d(wx, wz)
			var h := 4.2 + _n1.get_noise_2d(wx, wz) * 7.0 + fine * 0.9
			h = maxf(h, 1.0 + fine * 0.3)
			var d := maxf(absf(wx), absf(wz)) + _n1.get_noise_2d(wx * 2.0, wz * 2.0) * 10.0
			var r := ss(98, 128, d)
			h += r * 30.0 + r * fine * 14.0
			for f in FLATS:
				var t := ss(f[2] + f[3], f[2] * 0.8, Vector2(wx - f[0], wz - f[1]).length())
				h = lerpf(h, f[4] + fine * 0.35, t)
			h -= ss(2.6, 0.8, road[i]) * 0.16
			var rd := riv[i] + fine * 1.5
			h = lerpf(h, 0.75 + fine * 0.3, ss(24, 8.5, rd))
			h = lerpf(h, -2.2, ss(7.0, 3.0, rd))
			# насипи, що ведуть на міст
			var bx := ss(6.5, 2.8, absf(wx - 18.0))
			if bx > 0.0:
				var over := wz + 9.0 if wz > -20.5 else -32.0 - wz
				if over > 0.0: h = lerpf(h, maxf(h, 1.42), bx * ss(11.0, 2.0, over))
			hm[i] = h
	_mesh()
	_body()
	_water()

## Інші землі: місто на терасах і підземелля.
const CITY_STEPS := [[-12.0, 2.1, [[0.0, 5.0], [12.5, 1.9], [-27.0, 3.0]]], [-38.0, 2.1, [[0.0, 5.0], [27.0, 3.0]]]]
func _alt() -> void:
	_n1.seed = 19; _n1.frequency = 0.014; _n2.seed = 5; _n2.frequency = 0.07
	hm.resize(N * N); road.resize(N * N); riv.resize(N * N); riv.fill(99.0); road.fill(99.0)
	if kind == "snow": road = _dist(SNOW_ROADS, 12); _n1.frequency = 0.012; _n1.fractal_octaves = 4
	for z in N:
		for x in N:
			var wx := float(x - H); var wz := float(z - H); var i := z * N + x; var h := 0.0
			var fine := _n2.get_noise_2d(wx, wz)
			if kind == "snow":
				h = 6.0 + _n1.get_noise_2d(wx, wz) * 13.0 + fine * 1.0
				h = maxf(h, 1.8 + fine * 0.4)
				var de := maxf(absf(wx), absf(wz)) + _n1.get_noise_2d(wx * 2.0, wz * 2.0) * 8.0
				h += ss(100, 124, de) * 34.0 * (1.0 + fine)
				if absf(wx) > 24.0 and wz < -40.0: h += ss(24, 40, absf(wx)) * 9.0
				for f in SNOW_FLATS: h = lerpf(h, f[4] + fine * 0.22, ss(f[2] + f[3], f[2] * 0.85, Vector2(wx - f[0], wz - f[1]).length()))
				# підйом на тронну терасу
				if absf(wx) < 24.0 and wz < -70.0: h = lerpf(8.0, 10.2, ss(-74.0, -80.0, wz)) + fine * 0.1 if wz > -106.0 else h
				h = lerpf(h, h - 0.12, ss(2.6, 0.8, road[i]))
				riv[i] = Vector2(wx + 60.0, wz + 4.0).length() - 9.0 + fine * 2.0
			elif kind == "city":
				h = 3.0 + fine * 0.12
				for s in CITY_STEPS:
					var w := 0.0
					for c in s[2]: w = maxf(w, ss(c[1] + 0.7, c[1] - 0.3, absf(wx - c[0])))
					var hw := lerpf(0.55, 3.8, w)
					h += s[1] * clampf((s[0] + hw - wz) / (2.0 * hw), 0.0, 1.0)
				var d := maxf(absf(wx) * 1.25, absf(wz)) + _n1.get_noise_2d(wx, wz) * 14.0
				h += ss(86, 116, d) * 28.0 + ss(80, 100, d) * fine * 5.0
				var st := absf(wx) - 5.0
				if wz < -46.0: st = minf(st, Vector2(wx, wz + 58.0).length() - 17.0)
				if absf(wx) < 44.0:
					st = minf(st, absf(wz - 28.0) - 3.5); st = minf(st, absf(wz + 24.0) - 4.0)
				if wz > 82.0: st = 9.0
				road[i] = clampf(st + 1.6 + fine * 0.8, 0.0, 99.0)
			else:
				road[i] = 0.0
				if wz < -12.0 and wz > -34.0:
					h = -7.0
					for c in [[-9.0, -22.0], [9.0, -24.0]]:
						if Vector2(wx - c[0], wz - c[1]).length() < 3.6: h = 0.0
			hm[i] = h
	_mesh(); _body()

func height(x: float, z: float) -> float:
	var fx := clampf(x + H, 0, N - 1.001); var fz := clampf(z + H, 0, N - 1.001)
	var ix := int(fx); var iz := int(fz)
	fx -= ix; fz -= iz
	var i := iz * N + ix
	# та сама діагональ, що й у сітці
	if fx + fz <= 1.0:
		return hm[i] + (hm[i + 1] - hm[i]) * fx + (hm[i + N] - hm[i]) * fz
	return hm[i + N + 1] + (hm[i + N] - hm[i + N + 1]) * (1.0 - fx) + (hm[i + 1] - hm[i + N + 1]) * (1.0 - fz)

func at(a: PackedFloat32Array, x: float, z: float) -> float:
	return a[clampi(roundi(z) + H, 0, N - 1) * N + clampi(roundi(x) + H, 0, N - 1)]

func normal(x: float, z: float) -> Vector3:
	return Vector3(height(x - 0.7, z) - height(x + 0.7, z), 1.4, height(x, z - 0.7) - height(x, z + 0.7)).normalized()

func ash(x: float, z: float) -> float:
	if kind != "home": return 0.0
	var a := ss(52, 26, Vector2(x + 22, z + 84).length())
	a = maxf(a, ss(17, 8, Vector2(x - 56, z - 46).length()) * 0.85)
	return maxf(a, ss(14, 5, Vector2(x - 18, z + 43).length()) * 0.7)

func _mesh() -> void:
	mat = ShaderMaterial.new()
	mat.shader = preload("res://shaders/ground.gdshader")
	var nt := NoiseTexture2D.new()
	nt.width = 512; nt.height = 512; nt.seamless = true; nt.generate_mipmaps = true
	var fn := FastNoiseLite.new(); fn.frequency = 0.02; fn.fractal_octaves = 5
	nt.noise = fn
	mat.set_shader_parameter("noise", nt)
	mat.set_shader_parameter("paved", 1.0 if kind in ["city", "crypt"] else 0.0)
	mat.set_shader_parameter("snow", 1.0 if kind == "snow" else 0.0)
	var C := 32
	for cz in 8:
		for cx in 8:
			var v := PackedVector3Array(); var nn := PackedVector3Array(); var col := PackedColorArray(); var idx := PackedInt32Array()
			for z in C + 1:
				for x in C + 1:
					var gx := cx * C + x; var gz := cz * C + z
					var wx := float(gx - H); var wz := float(gz - H)
					var i := gz * N + gx
					v.append(Vector3(wx, hm[i], wz))
					nn.append(normal(wx, wz))
					col.append(Color(ss(3.0, 1.2, road[i]), ash(wx, wz), ss(9.5, 6.0, riv[i]), ss(30, 14, Vector2(wx + 30, wz - 22).length()) * 0.35 if kind == "home" else 0.45))
			for z in C:
				for x in C:
					var a := z * (C + 1) + x
					idx.append_array([a, a + 1, a + C + 1, a + 1, a + C + 2, a + C + 1])
			var arr := []; arr.resize(Mesh.ARRAY_MAX)
			arr[Mesh.ARRAY_VERTEX] = v; arr[Mesh.ARRAY_NORMAL] = nn; arr[Mesh.ARRAY_COLOR] = col; arr[Mesh.ARRAY_INDEX] = idx
			var am := ArrayMesh.new()
			am.add_surface_from_arrays(Mesh.PRIMITIVE_TRIANGLES, arr)
			am.surface_set_material(0, mat)
			var mi := MeshInstance3D.new(); mi.mesh = am
			add_child(mi)

func _body() -> void:
	var sh := HeightMapShape3D.new()
	sh.map_width = N; sh.map_depth = N; sh.map_data = hm
	var b := StaticBody3D.new(); var cs := CollisionShape3D.new()
	cs.shape = sh; b.add_child(cs); add_child(b)

func _water() -> void:
	var p := PlaneMesh.new(); p.size = Vector2(256, 90); p.subdivide_width = 1
	var m := ShaderMaterial.new(); m.shader = preload("res://shaders/water.gdshader")
	m.set_shader_parameter("noise", mat.get_shader_parameter("noise"))
	p.material = m
	var mi := MeshInstance3D.new(); mi.mesh = p; mi.position = Vector3(0, WATER, -40)
	mi.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	add_child(mi)
