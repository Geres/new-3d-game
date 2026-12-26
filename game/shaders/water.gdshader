shader_type spatial;
render_mode cull_disabled;
// Жива вода: брижі у два шари, дно крізь товщу, небо на гребенях, мереживо піни біля берега.
uniform sampler2D noise : repeat_enable, filter_linear_mipmap;
uniform sampler2D wave : repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D depth_tex : hint_depth_texture, filter_nearest, repeat_disable;
uniform sampler2D screen : hint_screen_texture, filter_linear_mipmap, repeat_disable;
uniform float bog = 0.0;
varying vec3 wp;
void vertex(){ wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz; }
float under(vec2 uv, mat4 inv){
	vec4 v = inv * vec4(uv * 2.0 - 1.0, texture(depth_tex, uv).r, 1.0);
	return v.z / v.w;
}
void fragment(){
	vec2 fl = vec2(TIME * 0.035, TIME * 0.012);
	float still = 1.0 - bog * 0.65;
	vec2 r1 = texture(wave, wp.xz * 0.16 + fl * 1.6 * still).rg * 2.0 - 1.0;
	vec2 r2 = texture(wave, wp.zx * 0.31 - fl * 2.3 * still).rg * 2.0 - 1.0;
	vec2 rip = (r1 + r2.yx * 0.7) * mix(1.0, 0.35, bog);
	float fade = 1.0 - smoothstep(30.0, 110.0, length(VERTEX));
	rip *= mix(0.35, 1.0, fade);
	vec3 nw = normalize(vec3(rip.x * 0.42, 1.0, rip.y * 0.42));
	float deep = VERTEX.z - under(SCREEN_UV, INV_PROJECTION_MATRIX);
	// дно ламається на хвилях, але предмети над водою не змазуються
	vec2 suv = SCREEN_UV + rip * 0.022 * clamp(deep, 0.0, 1.0) * clamp(8.0 / max(-VERTEX.z, 1.0), 0.0, 1.0);
	float deep2 = VERTEX.z - under(suv, INV_PROJECTION_MATRIX);
	if (deep2 < 0.02) { suv = SCREEN_UV; deep2 = deep; }
	deep = max(deep, 0.0);
	vec3 bed = textureLod(screen, suv, 0.0).rgb;
	vec3 clear = mix(vec3(0.055, 0.16, 0.155), vec3(0.055, 0.065, 0.028), bog);
	vec3 dark = mix(vec3(0.012, 0.05, 0.062), vec3(0.016, 0.022, 0.012), bog);
	// червоне світло гасне першим
	vec3 pass = exp(-deep2 * mix(vec3(0.95, 0.40, 0.36), vec3(2.2, 1.8, 2.8), bog));
	vec3 col = mix(dark, clear, exp(-deep2 * 0.55));
	float n1 = texture(noise, wp.xz * 0.06 + fl).r;
	float lace = texture(wave, wp.xz * 0.22 + rip * 0.06 + fl * 0.8).b;
	float lace2 = texture(wave, wp.zx * 0.13 - fl * 0.5).b;
	float shore = smoothstep(0.75, 0.0, deep + (n1 - 0.5) * 0.5 + sin(TIME * 0.9 + n1 * 14.0) * 0.07);
	float foam = shore * (0.25 + lace * 1.1) + smoothstep(0.58, 0.72, n1) * lace * lace2 * 0.9 * fade;
	float scum = bog * smoothstep(0.52, 0.6, texture(noise, wp.xz * 0.045).r * 0.7 + n1 * 0.3) * (0.55 + 0.6 * lace);
	foam = clamp(foam * (1.0 - bog * 0.85), 0.0, 0.9);
	// відблиски сонця на дні мілини
	float ca = pow(clamp(texture(wave, wp.xz * 0.3 + fl).b * texture(wave, wp.zx * 0.27 - fl).b * 2.2, 0.0, 1.0), 1.4) * exp(-deep2 * 1.3) * (1.0 - bog) * fade;
	NORMAL = normalize((VIEW_MATRIX * vec4(nw, 0.0)).xyz);
	float fres = pow(1.0 - clamp(dot(NORMAL, VIEW), 0.0, 1.0), 4.0);
	float solid = clamp(foam + scum, 0.0, 1.0);
	// заломлене дно вже освітлене, тож світиться саме; піна й ряска ловлять світло
	EMISSION = bed * (1.0 + ca * 1.4) * pass * (1.0 - fres * 0.7) * (1.0 - solid);
	ALBEDO = mix(col * (1.0 - pass * 0.9), mix(vec3(0.72, 0.8, 0.79), vec3(0.17, 0.25, 0.07), scum / max(solid, 0.001)), solid);
	ROUGHNESS = mix(0.045, 0.75, solid);
	SPECULAR = 0.62;
	ALPHA = smoothstep(0.0, 0.07, deep);
}
