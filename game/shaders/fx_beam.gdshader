shader_type spatial;
render_mode unshaded, blend_premul_alpha, cull_disabled, shadows_disabled, depth_draw_never, fog_disabled;
// Стовп або промінь: труба, яскрава в осерді. UV.y: 0 — верх (кінець), 1 — низ (початок).
uniform vec4 col : source_color = vec4(1.0, 0.8, 0.4, 1.0);
uniform float k = 0.0;
uniform float power = 1.0;
uniform float body = 0.35;
uniform float core = 2.0;
uniform bool pillar = true;
uniform float speed = 3.0;
float h(vec2 p){ return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
float n(vec2 p){
	vec2 i = floor(p); vec2 f = fract(p); f = f * f * (3.0 - 2.0 * f);
	return mix(mix(h(i), h(i + vec2(1.0, 0.0)), f.x), mix(h(i + vec2(0.0, 1.0)), h(i + vec2(1.0, 1.0)), f.x), f.y);
}
void fragment(){
	float side = pow(clamp(abs(dot(normalize(NORMAL), normalize(VIEW))), 0.0, 1.0), core);
	float u = clamp(1.0 - UV.y, 0.0, 1.0);
	float st = n(vec2(UV.x * 14.0, u * 4.0 - TIME * speed)) * 0.7 + n(vec2(UV.x * 28.0, u * 9.0 - TIME * speed * 1.7)) * 0.3;
	float g = side * (0.45 + 0.9 * st) + pow(side, 5.0) * 0.6;
	if (pillar) {
		g *= pow(1.0 - u, 1.4) * smoothstep(0.0, 0.12, k) * (1.0 - smoothstep(0.45, 1.0, k));
	} else {
		g *= smoothstep(0.0, 0.03, u) * smoothstep(1.0, 0.94, u) * smoothstep(u - 0.05, u, k * 6.0) * (1.0 - smoothstep(0.6, 1.0, k));
	}
	g *= power;
	ALBEDO = mix(col.rgb, vec3(1.0, 1.0, 0.96), clamp(pow(side, 4.0) * power * 0.3, 0.0, 0.55)) * g * 1.5;
	ALPHA = clamp(g * body, 0.0, 1.0);
}
