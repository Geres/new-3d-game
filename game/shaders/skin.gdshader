shader_type spatial;
render_mode cull_back;
// Жива шкіра: світло м'яко заходить у тінь і червоніє, дрібні пори видно зблизька.
uniform sampler2D tex : source_color, filter_linear_mipmap_anisotropic;
uniform sampler2D nrm : hint_normal, filter_linear_mipmap_anisotropic;
uniform sampler2D orm : filter_linear_mipmap;
// волосся на шкірі й брови: сірі в карті, колір свій у кожного
// інші народи: своя барва шкіри, а сила в прозорості
uniform vec4 dye : source_color = vec4(1.0, 1.0, 1.0, 0.0);
uniform vec4 hair : source_color = vec4(0.3, 0.2, 0.12, 1.0);
void fragment() {
	vec3 o = texture(orm, UV).rgb;
	vec3 c = texture(tex, UV).rgb;
	float lum = dot(c, vec3(0.36, 0.5, 0.14));
	c = mix(c, dye.rgb * clamp(lum * 2.6, 0.0, 1.7), dye.a);
	ALBEDO = mix(c, hair.rgb * dot(c, vec3(1.6)), o.b);
	NORMAL_MAP = texture(nrm, UV).rgb;
	NORMAL_MAP_DEPTH = 0.75;
	ROUGHNESS = o.g;
	SPECULAR = 0.42;
	AO = mix(1.0, o.r, 0.7);
	AO_LIGHT_AFFECT = 0.15;
}
void light() {
	float d = dot(NORMAL, LIGHT);
	// червоний світиться глибше за межу тіні
	vec3 w = vec3(0.34, 0.12, 0.06);
	vec3 k = clamp((vec3(d) + w) / (1.0 + w), 0.0, 1.0);
	DIFFUSE_LIGHT += k * k * ATTENUATION * LIGHT_COLOR / PI * mix(vec3(1.0), vec3(1.12, 1.02, 0.98), 1.0 - abs(d));
	vec3 h = normalize(VIEW + LIGHT);
	float a = ROUGHNESS * ROUGHNESS;
	float nh = max(dot(NORMAL, h), 0.0);
	float q = nh * nh * (a * a - 1.0) + 1.0;
	float f = 0.04 + 0.96 * pow(1.0 - max(dot(VIEW, h), 0.0), 5.0);
	SPECULAR_LIGHT += a * a / (PI * q * q) * 0.25 * f * max(d, 0.0) * ATTENUATION * LIGHT_COLOR * 2.2;
}
