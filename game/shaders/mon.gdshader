shader_type spatial;
// Пам'ятники й будівлі рас: одна речовина на все. Колір вершини несе барву, кутки й світіння (A);
// UV2.x називає породу (камінь, мур, дерево, метал, кістка, тканина, лава, вода, скло, гонт, сяйво),
// UV2.y — наліт часу (мох, іржа, сніг, сіль, попіл, патина, павутина) і скільки його.
uniform sampler2D rock : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D rock_n : hint_normal, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D brick : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D brick_n : hint_normal, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D plaster : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D bark : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D bark_n : hint_normal, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D tile : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D tile_n : hint_normal, filter_linear_mipmap_anisotropic, repeat_enable;
uniform sampler2D canvas : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform float shine = 2.6;
varying vec3 op;
varying vec3 on;
varying flat float kind;
varying flat float old;
varying float age;
float h(vec3 p){ return fract(sin(dot(p, vec3(127.1, 311.7, 74.7))) * 43758.5453); }
float n3(vec3 p){
	vec3 i = floor(p); vec3 f = fract(p); f = f * f * (3.0 - 2.0 * f);
	return mix(mix(mix(h(i), h(i + vec3(1,0,0)), f.x), mix(h(i + vec3(0,1,0)), h(i + vec3(1,1,0)), f.x), f.y),
		mix(mix(h(i + vec3(0,0,1)), h(i + vec3(1,0,1)), f.x), mix(h(i + vec3(0,1,1)), h(i + vec3(1,1,1)), f.x), f.y), f.z);
}
float lum(vec3 c){ return dot(c, vec3(0.3, 0.6, 0.1)); }
void vertex(){
	op = VERTEX; on = NORMAL;
	kind = floor(UV2.x + 0.5); old = floor(UV2.y); age = fract(UV2.y);
}
// три проєкції, але читаємо лише ті, що справді видно
float tri(sampler2D t, vec3 p, vec3 w, vec3 dx, vec3 dy){
	float r = 0.0;
	if (w.x > 0.01) r += lum(textureGrad(t, vec2(p.z, -p.y), vec2(dx.z, -dx.y), vec2(dy.z, -dy.y)).rgb) * w.x;
	if (w.y > 0.01) r += lum(textureGrad(t, p.xz, dx.xz, dy.xz).rgb) * w.y;
	if (w.z > 0.01) r += lum(textureGrad(t, vec2(p.x, -p.y), vec2(dx.x, -dx.y), vec2(dy.x, -dy.y)).rgb) * w.z;
	return r;
}
vec3 trin(sampler2D t, vec3 p, vec3 w, vec3 dx, vec3 dy){
	vec3 r = vec3(0.0);
	if (w.x > 0.01) { vec2 g = textureGrad(t, vec2(p.z, -p.y), vec2(dx.z, -dx.y), vec2(dy.z, -dy.y)).rg * 2.0 - 1.0; r += vec3(0.0, g.y, g.x) * w.x; }
	if (w.y > 0.01) { vec2 g = textureGrad(t, p.xz, dx.xz, dy.xz).rg * 2.0 - 1.0; r += vec3(g.x, 0.0, -g.y) * w.y; }
	if (w.z > 0.01) { vec2 g = textureGrad(t, vec2(p.x, -p.y), vec2(dx.x, -dx.y), vec2(dy.x, -dy.y)).rg * 2.0 - 1.0; r += vec3(g.x, g.y, 0.0) * w.z; }
	return r;
}
void fragment(){
	vec3 base = pow(max(COLOR.rgb, vec3(0.0)), vec3(2.2));
	float glow = COLOR.a;
	vec3 n = normalize(on);
	vec3 w = pow(abs(n), vec3(6.0)); w /= w.x + w.y + w.z; w = max(w - 0.04, 0.0); w /= w.x + w.y + w.z;
	vec3 dx = dFdx(op), dy = dFdy(op);
	vec2 ux = dFdx(UV), uy = dFdy(UV);
	float big = n3(op * 0.55), fine = n3(op * 3.1);
	float d = 1.0, rough = 0.85, metal = 0.0, spec = 0.3, weather = 1.0;
	vec3 bump = vec3(0.0); vec2 ub = vec2(0.0); bool flat_uv = false;
	vec3 emit = vec3(0.0);
	int k = int(kind);
	if (k == 0) {
		d = tri(rock, op * 0.3, w, dx * 0.3, dy * 0.3) / 0.221; bump = trin(rock_n, op * 0.3, w, dx * 0.3, dy * 0.3) * 1.1; rough = 0.93; spec = 0.2;
	} else if (k == 1 || k == 5) {
		float a = tri(plaster, op * 0.3, w, dx * 0.3, dy * 0.3) / 0.485, b = tri(rock, op * 0.55, w, dx * 0.55, dy * 0.55) / 0.221;
		d = mix(a, b, k == 5 ? 0.2 : 0.38); bump = trin(rock_n, op * 0.55, w, dx * 0.55, dy * 0.55) * (k == 5 ? 0.25 : 0.55); rough = k == 5 ? 0.6 : 0.8;
	} else if (k == 2) {
		d = tri(brick, op * 0.33, w, dx * 0.33, dy * 0.33) / 0.218; bump = trin(brick_n, op * 0.33, w, dx * 0.33, dy * 0.33) * 1.2; rough = 0.88;
	} else if (k == 3) {
		vec2 s = vec2(0.7, 0.25); d = mix(1.0, lum(textureGrad(bark, UV * s, ux * s, uy * s).rgb) / 0.178, 0.75); ub = (textureGrad(bark_n, UV * s, ux * s, uy * s).rg * 2.0 - 1.0) * 0.8; flat_uv = true; rough = 0.84;
	} else if (k == 4) {
		float a = tri(plaster, op * 0.8, w, dx * 0.8, dy * 0.8) / 0.485;
		d = mix(1.0, a, 0.6) * mix(0.8, 1.1, fine); metal = 0.72; rough = mix(0.5, 0.3, a * 0.6) + big * 0.12; spec = 0.5; bump = trin(rock_n, op * 0.7, w, dx * 0.7, dy * 0.7) * 0.22;
	} else if (k == 6) {
		vec2 s = vec2(0.4); d = lum(textureGrad(canvas, UV * s, ux * s, uy * s).rgb) / 0.624; rough = 0.92; spec = 0.12;
	} else if (k == 7) {
		// лава: темна кірка, що повільно пливе, а в тріщинах жар
		vec3 q = op * 0.95 + vec3(0.0, TIME * 0.06, TIME * 0.03);
		float a = abs(n3(q + n3(q * 2.3) * 0.7) - 0.5) * 2.0, b = abs(n3(q * 2.7 + 5.0) - 0.5) * 2.0;
		float hot = smoothstep(0.42, 0.0, a) + smoothstep(0.3, 0.0, b) * 0.5;
		d = 0.5; rough = 0.9; emit = base * (0.22 + hot * 1.5) * (0.85 + 0.15 * sin(TIME * 1.3 + op.x)) * max(glow, 0.3) * shine * 1.5; glow = 0.0; weather = 0.0;
	} else if (k == 8) {
		float a = n3(op * 1.7 + vec3(TIME * 0.35, 0.0, TIME * 0.22)), b = n3(op * 4.1 - vec3(TIME * 0.5, 0.0, TIME * 0.31));
		float c = n3(op * 1.7 + vec3(9.0 - TIME * 0.3, 0.0, TIME * 0.25)), e = n3(op * 4.1 + vec3(TIME * 0.42, 0.0, 7.0));
		bump = vec3(a - 0.5 + (b - 0.5) * 0.4, 0.0, c - 0.5 + (e - 0.5) * 0.4) * 0.16; rough = 0.06; spec = 0.75; weather = 0.0;
	} else if (k == 9) {
		rough = 0.14 + 0.1 * fine; spec = 0.8; d = mix(0.8, 1.15, big);
		float f = pow(1.0 - clamp(dot(NORMAL, VIEW), 0.0, 1.0), 3.0);
		emit = mix(base, vec3(lum(base)), 0.3) * f * 1.4 + base * f * glow * shine; weather = 0.3;
	} else if (k == 10) {
		vec2 s = vec2(0.45); d = lum(textureGrad(tile, UV * s, ux * s, uy * s).rgb) / 0.205; ub = (textureGrad(tile_n, UV * s, ux * s, uy * s).rg * 2.0 - 1.0) * 0.9; flat_uv = true; rough = 0.85;
	} else {
		weather = 0.0; rough = 0.7;
	}
	d = clamp(mix(1.0, d, 0.88), 0.18, 2.1);
	// наліт часу: згори, у западинах, плямами
	if (weather > 0.0 && age > 0.0) {
		float cov = big * 0.55 + n3(op * 2.3 + 7.0) * 0.3 + (0.5 - n.y * 0.5) * 0.42 + (d - 1.0) * 0.12;
		bool top = old == 2.0 || old == 4.0;
		if (top) cov = 1.02 - clamp(n.y, 0.0, 1.0) * 0.75 + (big - 0.5) * 0.35;
		float m = smoothstep(0.74, 0.3, cov) * clamp(age * 1.7, 0.0, 1.0) * weather;
		vec3 c = old == 0.0 ? vec3(0.052, 0.082, 0.014) : old == 1.0 ? vec3(0.17, 0.042, 0.009) : old == 2.0 ? vec3(0.72, 0.79, 0.9) : old == 3.0 ? vec3(0.66, 0.64, 0.58) : old == 4.0 ? vec3(0.085, 0.078, 0.076) : old == 5.0 ? vec3(0.07, 0.24, 0.17) : vec3(0.42, 0.42, 0.5);
		base = mix(base, c * mix(0.65, 1.35, fine), m);
		metal *= 1.0 - m; rough = mix(rough, 0.92, m); d = mix(d, 1.0, m * 0.5); bump *= 1.0 - m * 0.5;
	}
	ALBEDO = base * d;
	EMISSION = emit + base * glow * glow * shine * 1.8;
	ROUGHNESS = clamp(rough, 0.04, 1.0); METALLIC = metal; SPECULAR = spec;
	if (flat_uv) {
		// дотичні з похідних: окремих у сітці немає
		vec3 px = dFdx(VERTEX), py = dFdy(VERTEX);
		vec3 a = cross(py, NORMAL), b = cross(NORMAL, px);
		vec3 t = a * ux.x + b * uy.x, s = a * ux.y + b * uy.y;
		float q = inversesqrt(max(max(dot(t, t), dot(s, s)), 1e-12));
		NORMAL = normalize(NORMAL + (t * ub.x + s * ub.y) * q);
	} else {
		NORMAL = normalize(NORMAL + mat3(VIEW_MATRIX) * mat3(MODEL_MATRIX) * bump / max(length(MODEL_MATRIX[0].xyz), 0.001));
	}
}
