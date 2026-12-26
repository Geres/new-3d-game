shader_type spatial;
render_mode cull_disabled;
// Пасма: корінь темніший, кінчик світліший, відблиск тягнеться впоперек волосини.
uniform sampler2D tex : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform vec4 a : source_color;
uniform vec4 b : source_color;
varying vec3 way;
void fragment() {
	way = BINORMAL;
	bool plait = UV.x > 1.001;
	vec4 t = plait ? texture(tex, vec2(UV.x * 0.62, UV.y * 0.5)) : texture(tex, UV);
	float l = t.r;
	if (!plait) {
		ALPHA = clamp(t.a * 1.35, 0.0, 1.0);
		ALPHA_SCISSOR_THRESHOLD = 0.42;
	} else {
		l = mix(0.45, l, t.a);
	}
	vec3 c = mix(a.rgb, b.rgb, clamp(COLOR.g * 0.55 + (l - 0.5) * 0.75 + COLOR.r * 0.22, 0.0, 1.0));
	ALBEDO = c * mix(0.48, 1.0, smoothstep(0.0, 0.28, COLOR.r)) * COLOR.b;
	ROUGHNESS = 0.5;
	SPECULAR = 0.3;
	AO = mix(0.5, 1.0, COLOR.r);
	if (!FRONT_FACING) {
		NORMAL = -NORMAL;
	}
}
void light() {
	float d = dot(NORMAL, LIGHT);
	DIFFUSE_LIGHT += clamp((d + 0.35) / 1.35, 0.0, 1.0) * ATTENUATION * LIGHT_COLOR / PI;
	vec3 h = normalize(VIEW + LIGHT);
	vec3 tg = normalize(way);
	float s1 = dot(normalize(tg + NORMAL * 0.12), h);
	float s2 = dot(normalize(tg - NORMAL * 0.10), h);
	float k = pow(max(1.0 - s1 * s1, 0.0), 90.0) * 0.035 + pow(max(1.0 - s2 * s2, 0.0), 22.0) * 0.035;
	SPECULAR_LIGHT += k * smoothstep(-0.3, 0.4, d) * ATTENUATION * LIGHT_COLOR * mix(vec3(1.0), ALBEDO * 4.0, 0.93);
}
