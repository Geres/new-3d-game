shader_type spatial;
render_mode cull_disabled;
// Листя пам'ятників: картки з купками листя, барва у вершині (сріблясте, золоте, зелене); хитається від вітру.
uniform sampler2D tex : source_color, filter_linear_mipmap_anisotropic, repeat_disable;
void vertex(){
	vec3 w = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	float k = clamp(VERTEX.y * 0.12, 0.05, 1.0) * 0.07;
	VERTEX += vec3(sin(TIME * 1.2 + w.x * 0.5 + w.z * 0.3) + 0.4 * sin(TIME * 3.1 + w.y * 2.0 + w.x), 0.4 * sin(TIME * 2.3 + w.z * 1.7), cos(TIME * 1.0 + w.z * 0.6)) * k;
}
void fragment(){
	vec4 t = texture(tex, UV);
	vec2 px = max(abs(dFdx(UV)), abs(dFdy(UV))) * 1024.0;
	ALPHA = clamp(t.a * (1.0 + max(log2(max(px.x, px.y)), 0.0) * 0.22), 0.0, 1.0);
	ALPHA_SCISSOR_THRESHOLD = 0.45;
	vec3 c = pow(max(COLOR.rgb, vec3(0.0)), vec3(2.2)) * clamp(dot(t.rgb, vec3(0.3, 0.6, 0.1)) / 0.146, 0.25, 2.4);
	ALBEDO = c;
	if (!FRONT_FACING) NORMAL = -NORMAL;
	ROUGHNESS = 0.75; SPECULAR = 0.15;
	BACKLIGHT = c * 0.5;
}
