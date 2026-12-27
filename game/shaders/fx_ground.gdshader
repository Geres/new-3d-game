shader_type spatial;
render_mode unshaded, blend_premul_alpha, cull_disabled, shadows_disabled, depth_draw_never, fog_disabled;
// Світло, що лягає на землю: хвиля, пляма, коло рун, смуга від променя.
uniform int kind = 0;
uniform vec4 col : source_color = vec4(1.0, 0.8, 0.4, 1.0);
uniform float k = 0.0;
uniform float power = 1.0;
uniform float body = 0.35;
uniform float seed = 0.0;
float h(vec2 p){ return fract(sin(dot(p, vec2(127.1, 311.7)) + seed) * 43758.5453); }
float n(vec2 p){
	vec2 i = floor(p); vec2 f = fract(p); f = f * f * (3.0 - 2.0 * f);
	return mix(mix(h(i), h(i + vec2(1.0, 0.0)), f.x), mix(h(i + vec2(0.0, 1.0)), h(i + vec2(1.0, 1.0)), f.x), f.y);
}
float line(float d, float w){ return smoothstep(w, 0.0, abs(d)); }
float seg(vec2 p, vec2 a, vec2 b, float w){
	vec2 e = b - a; vec2 q = p - a;
	return line(length(q - e * clamp(dot(q, e) / dot(e, e), 0.0, 1.0)), w);
}
// Тягне площину трохи до глядача: на екрані вона там само, зате її не ховають дрібні нерівності землі.
void vertex(){
	vec4 v = MODELVIEW_MATRIX * vec4(VERTEX, 1.0);
	v.xyz *= 1.0 - 0.24 / max(length(v.xyz), 1.0);
	POSITION = PROJECTION_MATRIX * v;
}
void fragment(){
	vec2 q = UV * 2.0 - 1.0;
	float r = length(q);
	float a = atan(q.y, q.x);
	float g = 0.0;
	vec3 c = col.rgb;
	if (kind == 0) {
		// хвиля: яскравий гребінь і рвана тінь світла за ним
		float f = k * 0.93;
		float d = r - f + (n(vec2(a * 5.0, k * 3.0)) - 0.5) * 0.05;
		float tail = smoothstep(-0.55 * f - 0.02, 0.0, d) * step(d, 0.0);
		g = exp(-pow(d / 0.032, 2.0)) * 1.3 + tail * tail * (0.25 + 0.5 * n(vec2(a * 14.0, r * 3.0)));
		g *= pow(1.0 - k, 0.8);
	} else if (kind == 1) {
		g = pow(max(1.0 - r, 0.0), 1.6) * (1.0 - k);
	} else if (kind == 2) {
		// коло рун
		float t = a + k * 1.4;
		g = line(r - 0.93, 0.022) + line(r - 0.74, 0.016) + 0.7 * line(r - 0.36, 0.014);
		float sect = 6.28318 / 18.0;
		vec2 u = vec2(fract(t / sect) - 0.5, (r - 0.835) / 0.075);
		float id = floor(t / sect);
		if (abs(u.y) < 1.0) {
			vec2 p0 = vec2(-0.2, -0.8); vec2 p1 = vec2(-0.2, 0.8);
			g += seg(u, p0, p1, 0.13);
			g += seg(u, vec2(-0.2, 0.8 - h(vec2(id, 1.0)) * 1.2), vec2(0.24, 0.6 - h(vec2(id, 2.0)) * 1.3), 0.13);
			g += step(0.45, h(vec2(id, 5.0))) * seg(u, vec2(-0.2, -0.1), vec2(0.24, 0.7 - h(vec2(id, 4.0)) * 1.4), 0.13);
		}
		for (int i = 0; i < 6; i++) {
			float x = float(i) * 1.0471975 - k * 0.9;
			float y = x + 2.0943951;
			g += 0.65 * seg(q, 0.73 * vec2(cos(x), sin(x)), 0.73 * vec2(cos(y), sin(y)), 0.013);
		}
		g += 0.16 * smoothstep(1.0, 0.2, r);
		// проступає від середини й гасне цілим
		g *= smoothstep(r - 0.12, r + 0.12, k * 5.0) * (1.0 - smoothstep(0.62, 1.0, k)) * step(r, 0.99);
	} else {
		// смуга: UV.y уздовж
		float x = abs(q.x);
		float run = smoothstep(0.0, 0.06, UV.y) * smoothstep(1.0, 0.93, UV.y);
		g = (exp(-x * x * 14.0) * 1.2 + 0.35 * (1.0 - x)) * run * smoothstep(UV.y - 0.08, UV.y, k * 5.0);
		g *= (1.0 - smoothstep(0.55, 1.0, k)) * (0.8 + 0.4 * n(vec2(q.x * 3.0, UV.y * 14.0 - TIME * 8.0)));
	}
	g = clamp(g, 0.0, 1.6) * power * COLOR.a;
	ALBEDO = mix(c, vec3(1.0), clamp(g - 1.15, 0.0, 0.4)) * g;
	ALPHA = clamp(g * body, 0.0, 1.0);
}
