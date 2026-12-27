shader_type spatial;
render_mode unshaded, blend_premul_alpha, cull_disabled, shadows_disabled, depth_draw_never, fog_disabled;
// Стрічка: UV.x уздовж, UV.y упоперек (0 — зовнішній край). 0 — слід зброї, 1 — блискавка, 2 — потік.
uniform int kind = 0;
uniform vec4 col : source_color = vec4(0.8, 0.9, 1.0, 1.0);
uniform float k = 0.0;
uniform float power = 1.0;
uniform float body = 0.3;
float h(vec2 p){ return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
float n(vec2 p){
	vec2 i = floor(p); vec2 f = fract(p); f = f * f * (3.0 - 2.0 * f);
	return mix(mix(h(i), h(i + vec2(1.0, 0.0)), f.x), mix(h(i + vec2(0.0, 1.0)), h(i + vec2(1.0, 1.0)), f.x), f.y);
}
void fragment(){
	float g; float hot;
	if (kind == 1) {
		float x = abs(UV.y * 2.0 - 1.0);
		hot = smoothstep(0.24, 0.08, x);
		g = hot * 1.6 + pow(clamp(1.0 - x, 0.0, 1.0), 2.6) * 0.75;
		g *= (1.0 - k) * (0.6 + 0.4 * step(0.35, fract(k * 5.0)));
	} else {
		float head = k * (kind == 0 ? 1.7 : 1.5);
		float tail = kind == 0 ? 0.75 : 0.6;
		float d = head - UV.x;
		float run = smoothstep(0.0, 0.05, d) * smoothstep(tail, 0.0, d);
		float across = kind == 0 ? pow(clamp(1.0 - UV.y, 0.0, 1.0), 1.5) * smoothstep(0.0, 0.08, UV.y) : (1.0 - abs(UV.y * 2.0 - 1.0));
		float st = 0.55 + 0.6 * n(vec2(UV.x * 5.0 - k * 3.0, UV.y * 9.0));
		g = run * across * st * 1.8;
		hot = smoothstep(0.22, 0.05, abs(UV.y - 0.1)) * run * (kind == 0 ? 1.0 : 0.0);
		g += hot * 0.5;
	}
	g *= power;
	ALBEDO = mix(col.rgb, vec3(1.0), clamp(hot, 0.0, 1.0) * (kind == 1 ? 0.85 : 0.45)) * g;
	ALPHA = clamp(g * body, 0.0, 1.0);
}
