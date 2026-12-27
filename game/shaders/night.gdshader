shader_type spatial;
render_mode unshaded, cull_disabled, shadows_disabled, blend_premul_alpha, depth_draw_never, fog_disabled, skip_vertex_transform;
// Усе вогняне й димне однієї хати, ліхтаря чи багаття за одне малювання.
// UV2.x: 0 шибка, 1 відблиск на стіні, 2 ореол ліхтаря, 3 іскра, 4 дим, 5 ореол багаття. UV2.y: розмір. COLOR: випадкові числа.
uniform float hour = 0.0; // 0 полудень, 0.25 захід, 0.5 північ, 0.75 схід
uniform float dark = 0.0;
uniform float always = 0.0; // понад нуль: вічні сутінки, стільки вікон світиться
uniform float haze = 0.006;
varying float kind;
varying float lit;
varying float far_;

float window(vec2 h){
	if (always > 0.0) return step(h.x, always);
	float on = 0.232 + h.y * 0.06;
	float off = h.x > 0.92 ? 0.79 : 0.36 + fract(h.x * 7.3) * 0.2;
	float eve = step(h.x, 0.94) * step(0.24, h.x) * smoothstep(on, on + 0.004, hour) * (1.0 - smoothstep(off, off + 0.004, hour));
	float dawn = 0.7 + h.x * 0.04;
	float mor = step(0.62, h.y) * smoothstep(dawn, dawn + 0.004, hour) * (1.0 - smoothstep(dawn + 0.055, dawn + 0.06, hour));
	return max(eve, mor);
}
void vertex(){
	kind = UV2.x;
	vec3 w = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	vec2 grow = vec2(0.0);
	float t = 0.0;
	if (kind < 1.5) {
		lit = window(COLOR.rg);
	} else if (kind < 2.5) {
		lit = dark * (0.94 + 0.06 * sin(TIME * 7.0 + COLOR.r * 60.0) * sin(TIME * 3.1 + COLOR.g * 40.0));
		grow = vec2(UV2.y);
	} else if (kind < 3.5) {
		t = fract(TIME * (0.42 + COLOR.g * 0.3) + COLOR.r * 7.0);
		w += vec3(sin(t * 4.0 + COLOR.b * 30.0) * 0.16 + t * t * 0.7 + (COLOR.b - 0.5) * 0.4, t * (1.5 + COLOR.g * 1.6), cos(t * 5.0 + COLOR.r * 50.0) * 0.18 + (COLOR.g - 0.5) * 0.4) * UV2.y;
		lit = smoothstep(0.0, 0.12, t) * (1.0 - t) * (0.35 + 0.65 * dark);
		grow = vec2(0.017 + 0.014 * COLOR.b) * (1.2 - t * 0.6);
	} else if (kind < 4.5) {
		t = fract(TIME * 0.085 + COLOR.r);
		float gust = sin(TIME * 0.23 + w.x * 0.05) * 0.5;
		w += vec3(t * t * (3.4 + gust * 2.0) + sin(t * 7.0 + COLOR.g * 6.3) * 0.16, t * 5.2, t * t * (1.2 + gust) + cos(t * 6.0 + COLOR.b * 6.3) * 0.16);
		lit = smoothstep(0.0, 0.1, t) * pow(1.0 - t, 1.5) * 0.34 * UV2.y;
		grow = vec2(0.2 + t * 1.25);
	} else {
		lit = dark * (0.86 + 0.14 * sin(TIME * 9.0 + COLOR.r * 60.0) * sin(TIME * 5.3));
		grow = vec2(UV2.y);
	}
	vec3 v = (VIEW_MATRIX * vec4(w, 1.0)).xyz;
	far_ = length(v);
	if (kind > 1.5) {
		// ореол трохи ближче до ока, щоб не різався об ліхтар; здалеку іскри й цятки не зникають
		if (kind < 2.5 || kind > 4.5) v *= 1.0 - min(0.35, far_ * 0.5) / max(far_, 0.01);
		float a = kind > 3.5 && kind < 4.5 ? COLOR.g * 6.3 + t * 1.2 : 0.0;
		vec2 q = (UV - 0.5) * 2.0 * grow;
		v.xy += mat2(vec2(cos(a), sin(a)), vec2(-sin(a), cos(a))) * q;
	}
	if (lit < 0.004) v = vec3(0.0, 0.0, 1.0);
	VERTEX = v;
	NORMAL = vec3(0.0, 0.0, 1.0);
}
void fragment(){
	float clear = exp(-far_ * haze * 0.6);
	float r = length(UV * 2.0 - 1.0);
	vec3 amber = mix(vec3(1.0, 0.42, 0.11), vec3(1.0, 0.62, 0.26), COLOR.b);
	if (kind < 0.5) {
		// свічка десь у глибині кімнати, фіранки обабіч
		vec2 q = UV - vec2(0.35 + 0.3 * COLOR.g, 0.62);
		float glow = exp(-dot(q, q) * 3.2);
		float veil = 1.0 - 0.45 * smoothstep(0.2, 0.48, abs(UV.x - 0.5)) * (0.75 + 0.25 * sin(UV.x * 70.0));
		float flick = 0.96 + 0.04 * sin(TIME * 6.0 + COLOR.r * 50.0);
		ALBEDO = amber * (0.5 + 1.35 * glow) * veil * flick * lit * mix(0.6, 1.0, clear);
		ALPHA = lit;
	} else if (kind < 2.5 || kind > 4.5) {
		float soft = pow(max(1.0 - r, 0.0), 2.4);
		vec3 c = kind < 1.5 ? amber * 0.34 : kind < 2.5 ? vec3(1.0, 0.56, 0.22) * (0.42 + 1.1 * pow(max(1.0 - r * 3.2, 0.0), 1.5)) : vec3(1.0, 0.36, 0.1) * 0.36;
		ALBEDO = c * soft * lit * clear;
		ALPHA = 0.0;
	} else if (kind < 3.5) {
		ALBEDO = vec3(2.4, 0.95, 0.25) * smoothstep(1.0, 0.2, r) * lit;
		ALPHA = 0.0;
	} else {
		float a = smoothstep(1.0, 0.1, r) * lit * clear;
		ALBEDO = mix(vec3(0.62, 0.61, 0.6), vec3(0.06, 0.075, 0.105), dark) * a;
		ALPHA = a;
	}
}
