shader_type spatial;
render_mode cull_disabled;
// Лава й світна вода: повільна течія, темна кірка, що тріскається, гарячі береги.
uniform sampler2D noise : repeat_enable, filter_linear_mipmap;
uniform sampler2D bed_tex : repeat_disable, filter_linear;
uniform float half_ = 384.0;
uniform vec3 hot = vec3(1.0, 0.42, 0.06);
uniform vec3 deep = vec3(0.5, 0.05, 0.0);
// 1 — лава з кіркою, 0 — рідке світло
uniform float crust = 1.0;
uniform vec4 hero = vec4(9999.0, 0.0, 9999.0, 0.0);
varying vec3 wp;
void vertex(){ wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz; }
void fragment(){
	vec2 p = wp.xz;
	float t = TIME * mix(0.022, 0.012, crust);
	vec2 warp = vec2(texture(noise, p * 0.013 + t * 0.7).r, texture(noise, p * 0.013 - t * 0.6 + 0.5).r) - 0.5;
	vec2 q = p + warp * 11.0;
	float a = texture(noise, q * 0.030 + vec2(t, t * 0.4)).r;
	float b = texture(noise, q * 0.105 - vec2(t * 1.6, t)).r;
	float d = 2.6 - texture(bed_tex, (p + half_ + 0.5) / (half_ * 2.0 + 1.0)).r * 3.4;
	float bank = smoothstep(1.7, 0.0, d);
	// кірка: темні плити, між ними жар
	float plate = smoothstep(0.03, 0.17, abs(a - 0.5) + abs(b - 0.5) * 0.30);
	float vein = 1.0 - plate;
	vec3 lava = mix(vec3(0.030, 0.014, 0.012), deep * 0.55, smoothstep(0.35, 0.75, b));
	vec3 fire = mix(deep, hot, clamp(vein * 1.25 + bank * 0.55, 0.0, 1.0));
	float heat = clamp(vein * vein * 1.5 + bank * 0.75 + smoothstep(0.62, 0.8, a) * 0.5, 0.0, 1.6);
	vec3 glowing = mix(deep, hot, smoothstep(0.25, 0.8, a * 0.55 + b * 0.55)) * (0.55 + 0.75 * smoothstep(0.55, 0.75, b)) + hot * bank * 0.5;
	float pulse = 0.9 + 0.1 * sin(TIME * 0.9 + a * 14.0);
	ALBEDO = mix(deep * 0.35, lava, crust);
	EMISSION = mix(glowing * 1.05, fire * heat * 1.75, crust) * pulse;
	NORMAL = normalize((VIEW_MATRIX * vec4(normalize(vec3((a - 0.5) * 0.6, 1.0, (b - 0.5) * 0.6)), 0.0)).xyz);
	ROUGHNESS = mix(0.12, mix(0.35, 0.95, plate), crust);
	SPECULAR = 0.35;
	ALPHA = mix(0.90, 1.0, crust);
}
