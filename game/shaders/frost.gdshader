shader_type spatial;
render_mode blend_mix, cull_back, depth_draw_never, shadows_disabled;
uniform vec4 col : source_color = vec4(0.45, 0.75, 1.0, 0.6);
uniform float rim = 1.0;
uniform float rough = 0.35;
void fragment(){
	float r = pow(1.0 - clamp(dot(NORMAL, VIEW), 0.0, 1.0), 2.0);
	ALBEDO = mix(col.rgb, vec3(0.92, 0.98, 1.0), r * rim);
	EMISSION = vec3(0.2, 0.55, 0.9) * r * 0.55 * rim;
	ROUGHNESS = rough; SPECULAR = 0.4;
	ALPHA = clamp(col.a + r * 0.35 * rim, 0.0, 0.97);
}
