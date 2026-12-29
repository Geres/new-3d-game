shader_type spatial;
render_mode cull_disabled, blend_mix, depth_draw_opaque;
// Міст зі світла: плити, що пульсують від краю до краю, з ясною облямівкою.
uniform vec4 col : source_color = vec4(1.0, 0.86, 0.5, 1.0);
varying vec3 wp;
void vertex(){ wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz; }
void fragment(){
	// UV.x упоперек, UV.y уздовж у метрах
	float side = abs(UV.x * 2.0 - 1.0);
	float tile = abs(fract(UV.y / 1.6) * 2.0 - 1.0);
	float seam = smoothstep(0.82, 0.96, tile);
	float rim = smoothstep(0.80, 0.94, side);
	float run = pow(0.5 + 0.5 * sin(UV.y * 0.55 - TIME * 1.7), 8.0);
	float glint = 0.5 + 0.5 * sin(wp.x * 2.1 + wp.z * 1.7 + TIME * 0.6);
	vec3 c = col.rgb;
	ALBEDO = c * 0.5;
	EMISSION = c * (0.42 + rim * 1.5 + seam * 0.65 + run * 0.7 + glint * 0.08);
	ALPHA = clamp(0.55 + rim * 0.45 + seam * 0.2 + run * 0.15, 0.0, 1.0);
	ROUGHNESS = 0.2;
}
