shader_type spatial;
render_mode cull_disabled, blend_mix, depth_draw_always;
#include "sculpt_body.gdshaderinc"
uniform float ghost = 0.6;
uniform float low = 0.0;
void vertex(){
	op = VERTEX;
	if (flap > 0.0) VERTEX = beat(VERTEX, TIME * flap * 6.2832 + NODE_POSITION_WORLD.x * 1.3);
	// поділ ворушиться, наче під водою
	float k = smoothstep(1.1, 0.0, VERTEX.y - low);
	VERTEX.x += sin(TIME * 1.7 + VERTEX.y * 6.0) * 0.05 * k; VERTEX.z += cos(TIME * 1.3 + VERTEX.y * 5.0) * 0.05 * k;
}
void fragment(){
	vec3 a = COLOR.rgb * dye.rgb; float kind = COLOR.a;
	float n1 = sn(op * 34.0), n2 = sn(op * 95.0), big = sn(op * 9.0);
	a *= mix(0.8, 1.12, n1 * 0.55 + n2 * 0.25 + big * 0.2);
	float metal = smoothstep(0.62, 0.70, kind) * (1.0 - smoothstep(0.84, 0.92, kind));
	float gloss = smoothstep(0.35, 0.45, kind) * (1.0 - smoothstep(0.58, 0.66, kind));
	float hot = 1.0 - smoothstep(0.08, 0.28, kind);
	ROUGHNESS = mix(mix(0.92, 0.36 + n1 * 0.22, metal), 0.32 + n1 * 0.2, gloss);
	METALLIC = metal * 0.72;
	SPECULAR = 0.35;
	// дрібний рельєф із того самого шуму
	vec3 g = vec3(sn(op * 60.0 + vec3(0.7, 0.0, 0.0)) , sn(op * 60.0 + vec3(0.0, 0.7, 0.0)), sn(op * 60.0 + vec3(0.0, 0.0, 0.7))) - sn(op * 60.0);
	NORMAL = normalize(NORMAL - (VIEW_MATRIX * MODEL_MATRIX * vec4(g, 0.0)).xyz / max(length(MODEL_MATRIX[0].xyz), 0.001) * mix(0.16, 0.08, max(metal, gloss)));
	if (!FRONT_FACING) NORMAL = -NORMAL;
	EMISSION = a * hot * (1.5 + 0.35 * sin(TIME * 2.3 + op.y * 5.0)) * glow;
	ALBEDO = a;
	float rim = pow(1.0 - clamp(dot(NORMAL, VIEW), 0.0, 1.0), 2.0);
	EMISSION += dye.rgb * (0.10 + rim * 0.9) * glow;
	ALPHA = clamp(ghost * (0.55 + rim * 0.6) * smoothstep(-0.02, 0.42, op.y - low + n1 * 0.18), 0.0, 1.0);
}
