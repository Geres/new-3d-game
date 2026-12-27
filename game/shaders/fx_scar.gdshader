shader_type spatial;
render_mode blend_mix, cull_disabled, shadows_disabled, depth_draw_never, specular_disabled, fog_disabled;
// Сліди бою на землі: 0 — опалина, 1 — тріщини, 2 — паморозь, 3 — пітьма, 4 — борозна, 5 — попіл.
uniform int kind = 0;
uniform float grow = 1.0;
uniform float heat = 0.0;
uniform float fade = 1.0;
uniform float seed = 0.0;
uniform float size = 1.0;
uniform vec4 hot : source_color = vec4(1.0, 0.35, 0.05, 1.0);
vec2 h2(vec2 p){ return fract(sin(vec2(dot(p, vec2(127.1, 311.7)), dot(p, vec2(269.5, 183.3)))) * 43758.5453); }
float n(vec2 p){
	vec2 i = floor(p); vec2 f = fract(p); f = f * f * (3.0 - 2.0 * f);
	return mix(mix(h2(i).x, h2(i + vec2(1.0, 0.0)).x, f.x), mix(h2(i + vec2(0.0, 1.0)).x, h2(i + vec2(1.0, 1.0)).x, f.x), f.y);
}
float fbm(vec2 p){ return n(p) * 0.55 + n(p * 2.3) * 0.3 + n(p * 5.1) * 0.15; }
// відстань до межі клітинок Вороного
float edge(vec2 p){
	vec2 g = floor(p); vec2 f = fract(p);
	float a = 9.0; float b = 9.0;
	for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) {
		vec2 o = vec2(float(x), float(y));
		float d = length(o + h2(g + o) - f);
		if (d < a) { b = a; a = d; } else if (d < b) { b = d; }
	}
	return b - a;
}
// Тягне площину трохи до глядача: на екрані вона там само, зате її не ховають дрібні нерівності землі.
void vertex(){
	vec4 v = MODELVIEW_MATRIX * vec4(VERTEX, 1.0);
	v.xyz *= 1.0 - 0.18 / max(length(v.xyz), 1.0);
	POSITION = PROJECTION_MATRIX * v;
}
void fragment(){
	vec2 q = UV * 2.0 - 1.0;
	vec2 w = q * size + seed;
	float r = length(q);
	float rag = r + (fbm(w * 2.2) - 0.5) * 0.7;
	ROUGHNESS = 1.0;
	SPECULAR = 0.0;
	vec3 c = vec3(0.03, 0.025, 0.02);
	float al = 0.0;
	if (kind == 0) {
		float m = 1.0 - smoothstep(grow * 0.3, grow * 0.9, rag);
		al = m * (0.78 + 0.22 * fbm(w * 5.0));
		c = mix(vec3(0.012, 0.01, 0.009), vec3(0.1, 0.075, 0.055), fbm(w * 7.0) * 0.7);
		float vein = smoothstep(0.12, 0.0, edge(w * 2.6)) * smoothstep(0.75, 0.1, rag);
		EMISSION = hot.rgb * heat * (vein * 2.6 + 0.9 * m * m);
	} else if (kind == 1) {
		vec2 p = w * 0.95 + (vec2(fbm(w * 3.0), fbm(w * 3.0 + 7.0)) - 0.5) * 0.5;
		float reach = clamp(grow * 1.15 - rag, 0.0, 1.0);
		float th = 0.03 + 0.2 * reach;
		float big = smoothstep(th, th * 0.35, edge(p)) * smoothstep(0.0, 0.08, reach);
		float small = smoothstep(0.09, 0.02, edge(p * 2.3 + 3.0)) * smoothstep(0.3, 0.6, reach);
		float dust = 0.34 * smoothstep(0.0, 0.7, reach) * fbm(w * 4.0);
		al = clamp(big * 0.95 + small * 0.55 + dust, 0.0, 1.0);
		c = mix(vec3(0.14, 0.11, 0.09), vec3(0.012), clamp(big + small * 0.6, 0.0, 1.0));
		EMISSION = hot.rgb * heat * smoothstep(th * 0.7, 0.0, edge(p)) * smoothstep(0.05, 0.4, reach) * 2.6;
	} else if (kind == 2) {
		float m = smoothstep(grow, grow * 0.55, rag);
		float e = edge(w * 1.7);
		float vein = smoothstep(0.07, 0.0, e) * 0.6 + smoothstep(0.05, 0.0, edge(w * 4.3)) * 0.35;
		al = m * (0.42 + 0.35 * fbm(w * 3.0) + 0.35 * vein);
		c = mix(vec3(0.36, 0.62, 0.8), vec3(0.93, 0.98, 1.0), clamp(vein + fbm(w * 6.0) * 0.5, 0.0, 1.0));
		ROUGHNESS = 0.35;
		EMISSION = vec3(0.25, 0.6, 0.9) * heat * m * (0.5 + vein * 2.0);
	} else if (kind == 3) {
		al = 1.0 - smoothstep(grow * 0.45, grow * 0.95, r + (fbm(vec2(atan(q.y, q.x) * 2.0, r * 4.0 - TIME * 2.5)) - 0.5) * 0.45) * 0.93;
		c = vec3(0.006, 0.003, 0.014);
		EMISSION = hot.rgb * heat * smoothstep(0.35, 0.0, abs(rag - grow * 0.62)) * 0.5;
	} else if (kind == 4) {
		// борозна вздовж UV.y
		float x = abs(q.x + (fbm(vec2(UV.y * 9.0, seed)) - 0.5) * 0.4);
		float run = smoothstep(0.0, 0.18, UV.y) * smoothstep(1.0, 0.8, UV.y) * smoothstep(UV.y, UV.y - 0.1, 1.0 - grow);
		float m = smoothstep(0.85, 0.2, x + (fbm(vec2(q.x * 3.0, UV.y * 12.0 + seed)) - 0.5) * 0.7);
		al = m * run * 0.95;
		c = mix(vec3(0.02, 0.014, 0.01), vec3(0.13, 0.095, 0.065), fbm(vec2(q.x * 5.0, UV.y * 20.0)));
		EMISSION = hot.rgb * heat * m * run * 1.6;
	} else {
		al = smoothstep(grow, grow * 0.4, rag) * 0.9;
		c = mix(vec3(0.05, 0.047, 0.047), vec3(0.3, 0.29, 0.28), fbm(w * 9.0));
		EMISSION = hot.rgb * heat * smoothstep(0.62, 0.8, fbm(w * 7.0 + 3.0)) * al * 5.0;
	}
	ALBEDO = c;
	ALPHA = clamp(al, 0.0, 1.0) * fade * smoothstep(1.0, 0.9, max(abs(q.x), kind == 4 ? 0.0 : abs(q.y)));
}
