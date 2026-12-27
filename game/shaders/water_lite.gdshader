shader_type spatial;
render_mode cull_disabled;
// Легка вода для швидкої якості: без піни, без заломлення, без копії екрана.
#include "res://shaders/water_body.gdshaderinc"
void fragment(){
	float calm = 1.0 - smoothstep(8.0, 50.0, length(VERTEX));
	float crest;
	vec2 rip = ripples(wp.xz, calm, crest) + rings(wp.xz).xy;
	float bed = max(water_depth(wp.xz), 0.0);
	float weed = duckweed(wp.xz, bed);
	NORMAL = normalize((VIEW_MATRIX * vec4(normalize(vec3(rip.x * 0.2, 1.0, rip.y * 0.2)), 0.0)).xyz);
	ALBEDO = mix(water_tone(bed), vec3(0.17, 0.24, 0.06), weed);
	ROUGHNESS = mix(mix(0.22, 0.07, calm), 0.8, weed);
	SPECULAR = 0.5;
	ALPHA = max(clamp(1.0 - exp(-bed * mix(2.4, 5.0, bog)), 0.0, 0.94), weed) * smoothstep(0.0, 0.05, bed);
}
