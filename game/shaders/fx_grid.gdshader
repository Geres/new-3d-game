shader_type spatial;
render_mode unshaded, blend_mix, cull_disabled, shadows_disabled, depth_draw_never, fog_disabled;
// Сітка бою: колір несуть вершини, UV.x — як сильно клітинка дихає світлом.
void fragment(){
	float p = 0.5 + 0.5 * sin(TIME * 3.6);
	ALBEDO = pow(max(COLOR.rgb, vec3(0.0)), vec3(2.2)) * (1.0 + UV.x * 0.55 * p);
	ALPHA = clamp(COLOR.a * (1.0 - UV.x * 0.3 * (1.0 - p)), 0.0, 1.0);
}
