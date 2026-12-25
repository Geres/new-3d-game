shader_type spatial;
render_mode cull_disabled;
uniform sampler2D noise : repeat_enable, filter_linear_mipmap;
uniform sampler2D depth_tex : hint_depth_texture, filter_linear_mipmap, repeat_disable;
uniform float bog = 0.0;
varying vec3 wp;
void vertex(){ wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz; }
void fragment(){
	float d = texture(depth_tex, SCREEN_UV).r;
	vec3 ndc = vec3(SCREEN_UV * 2.0 - 1.0, d);
	vec4 v = INV_PROJECTION_MATRIX * vec4(ndc, 1.0);
	float deep = VERTEX.z - v.z / v.w;
	vec2 fl = vec2(TIME * 0.035, TIME * 0.012);
	float n1 = texture(noise, wp.xz * 0.06 + fl).r;
	float n2 = texture(noise, wp.xz * 0.13 - fl * 0.7).r;
	float k = clamp(deep / 3.2, 0.0, 1.0);
	vec3 col = mix(vec3(0.16, 0.34, 0.31), vec3(0.03, 0.11, 0.14), k);
	col = mix(col, mix(vec3(0.09, 0.13, 0.055), vec3(0.025, 0.045, 0.03), k), bog);
	float foam = smoothstep(0.55, 0.1, deep + n1 * 0.55 - 0.15) + smoothstep(0.665, 0.69, n1 * 0.55 + n2 * 0.45) * 0.35;
	float scum = bog * smoothstep(0.52, 0.6, texture(noise, wp.xz * 0.045).r * 0.7 + n1 * 0.3);
	foam *= 1.0 - bog * 0.8;
	ALBEDO = mix(mix(col, vec3(0.17, 0.25, 0.07), scum), vec3(0.8, 0.87, 0.85), clamp(foam, 0.0, 0.8));
	vec3 nw = normalize(vec3((n1 - 0.5) * 0.5, 1.0, (n2 - 0.5) * 0.5));
	NORMAL = normalize((VIEW_MATRIX * vec4(nw, 0.0)).xyz);
	ROUGHNESS = 0.08 + scum * 0.6; SPECULAR = 0.6; METALLIC = 0.0;
	ALPHA = clamp(0.35 + deep * (0.6 + bog * 0.7) + foam + scum * 0.6, 0.0, 0.96);
}
