shader_type spatial;
render_mode unshaded, blend_premul_alpha, cull_back, shadows_disabled, depth_draw_never, fog_disabled;
// Захисна оболонка: світиться з краю, поверхнею біжать соти.
uniform vec4 col : source_color = vec4(0.5, 0.75, 1.0, 1.0);
uniform float k = 0.0;
uniform float power = 1.0;
uniform float body = 0.25;
varying vec3 at;
void vertex(){ at = normalize(VERTEX); }
float hexa(vec2 p){
	p = abs(p); return max(p.x, dot(p, vec2(0.5, 0.8660254)));
}
void fragment(){
	float rim = pow(1.0 - clamp(dot(normalize(NORMAL), normalize(VIEW)), 0.0, 1.0), 2.2);
	vec2 p = vec2(atan(at.z, at.x) * 2.6, at.y * 3.4);
	vec2 s = vec2(1.0, 1.7320508);
	vec2 a = mod(p, s) - s * 0.5; vec2 b = mod(p - s * 0.5, s) - s * 0.5;
	float e = hexa(dot(a, a) < dot(b, b) ? a : b);
	float net = smoothstep(0.42, 0.5, e);
	float up = k * 2.6 - 1.1;
	float wave = exp(-pow((at.y - up) / 0.22, 2.0));
	float seen = smoothstep(at.y - 0.1, at.y + 0.1, up) * (1.0 - smoothstep(0.55, 1.0, k));
	float g = (rim * 0.9 + net * 0.22 * (0.4 + rim)) * seen + wave * (0.25 + 0.7 * net) * (1.0 - k);
	g *= power;
	ALBEDO = col.rgb * g * 1.4;
	ALPHA = clamp(g * body, 0.0, 1.0);
}
