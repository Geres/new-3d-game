shader_type spatial;
render_mode unshaded, blend_mix, cull_disabled, shadows_disabled, depth_draw_never, fog_disabled;
// Сітка бою: колір несуть вершини, UV.x — як сильно клітинка дихає світлом.
// Тягне площину трохи до глядача: на екрані вона там само, зате її не ховають дрібні нерівності землі.
void vertex(){
	vec4 v = MODELVIEW_MATRIX * vec4(VERTEX, 1.0);
	v.xyz *= 1.0 - 0.2 / max(length(v.xyz), 1.0);
	POSITION = PROJECTION_MATRIX * v;
}
void fragment(){
	float p = 0.5 + 0.5 * sin(TIME * 3.6);
	ALBEDO = pow(max(COLOR.rgb, vec3(0.0)), vec3(2.2)) * (1.0 + UV.x * 0.55 * p);
	ALPHA = clamp(COLOR.a * (1.0 - UV.x * 0.3 * (1.0 - p)), 0.0, 1.0);
}
