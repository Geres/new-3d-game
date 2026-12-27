shader_type spatial;
render_mode cull_disabled;
// Повна вода: дно ламається крізь товщу, край м'який, піна й відблиски на мілині.
#include "res://shaders/water_body.gdshaderinc"
uniform sampler2D depth_tex : hint_depth_texture, filter_nearest, repeat_disable;
uniform sampler2D screen : hint_screen_texture, filter_linear_mipmap, repeat_disable;
float under(vec2 uv, mat4 inv){
	vec4 v = inv * vec4(uv * 2.0 - 1.0, texture(depth_tex, uv).r, 1.0);
	return v.z / v.w;
}
void fragment(){
	float dist = length(VERTEX);
	float calm = 1.0 - smoothstep(8.0, 60.0, dist);
	float crest;
	vec2 rip = ripples(wp.xz, calm, crest);
	vec3 ring = rings(wp.xz);
	rip += ring.xy;
	vec3 nw = normalize(vec3(rip.x * 0.24, 1.0, rip.y * 0.24));
	float bed = water_depth(wp.xz);
	float deep = VERTEX.z - under(SCREEN_UV, INV_PROJECTION_MATRIX);
	// дно ламається на хвилях, але предмети над водою не змазуються
	vec2 suv = SCREEN_UV + rip * 0.02 * clamp(deep, 0.0, 1.0) * clamp(6.0 / max(-VERTEX.z, 1.0), 0.0, 1.0);
	float deep2 = VERTEX.z - under(suv, INV_PROJECTION_MATRIX);
	if (deep2 < 0.02) { suv = SCREEN_UV; deep2 = deep; }
	deep = max(deep, 0.0);
	vec3 back = textureLod(screen, suv, 0.0).rgb;
	// червоне світло гасне першим
	vec3 pass = exp(-deep2 * mix(vec3(0.85, 0.36, 0.34), vec3(2.0, 1.6, 2.6), bog));
	vec3 col = water_tone(min(max(bed, 0.0), deep2 + 0.4));
	float foam = shore_foam(wp.xz, bed, crest) * (1.0 - bog * 0.8);
	// облямівка довкола паль і каменів
	foam = max(foam, smoothstep(0.16, 0.02, deep) * 0.5 * (1.0 - bog));
	foam = clamp(foam * 0.85 + ring.z * 0.55, 0.0, 0.92);
	float weed = duckweed(wp.xz, bed) * (1.0 - hero.w * smoothstep(1.1, 0.5, length(wp.xz - hero.xz)));
	// відблиски сонця на дні мілини
	float ca = pow(clamp(crest * 2.4, 0.0, 1.0), 1.5) * exp(-deep2 * 1.4) * (1.0 - bog) * calm;
	NORMAL = normalize((VIEW_MATRIX * vec4(nw, 0.0)).xyz);
	float fres = pow(1.0 - clamp(dot(NORMAL, VIEW), 0.0, 1.0), 4.0);
	float solid = clamp(foam + weed, 0.0, 1.0);
	// заломлене дно вже освітлене, тож світиться саме; піна й ряска ловлять світло
	EMISSION = back * (1.0 + ca * 1.6) * pass * (1.0 - fres * 0.7) * (1.0 - solid);
	vec3 weedc = mix(vec3(0.10, 0.16, 0.035), vec3(0.24, 0.32, 0.08), texture(noise, wp.xz * 0.9).r);
	ALBEDO = mix(col * (1.0 - pass * 0.85), mix(vec3(0.70, 0.78, 0.77), weedc, clamp(weed / max(solid, 0.001), 0.0, 1.0)), solid);
	// вдалині гострий блиск розсипався б на цятки
	ROUGHNESS = mix(mix(0.2, 0.09, calm), 0.8, solid);
	SPECULAR = mix(0.55, 0.2, solid);
	ALPHA = smoothstep(0.0, 0.1, deep) * smoothstep(-0.05, 0.06, bed + 0.05);
}
