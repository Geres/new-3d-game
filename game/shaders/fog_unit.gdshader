shader_type spatial;
render_mode cull_back, depth_draw_always;
// Тіні Сутіні: напівпрозорі, світяться по краях, тануть біля землі.
uniform sampler2D tex : source_color, hint_default_white;
uniform bool cut = false;
varying vec3 op; varying float gy;
float h(vec3 p){ return fract(sin(dot(p, vec3(127.1, 311.7, 74.7))) * 43758.5453); }
float n3(vec3 p){ vec3 i = floor(p); vec3 f = fract(p); f = f * f * (3.0 - 2.0 * f);
	return mix(mix(mix(h(i), h(i + vec3(1,0,0)), f.x), mix(h(i + vec3(0,1,0)), h(i + vec3(1,1,0)), f.x), f.y),
		mix(mix(h(i + vec3(0,0,1)), h(i + vec3(1,0,1)), f.x), mix(h(i + vec3(0,1,1)), h(i + vec3(1,1,1)), f.x), f.y), f.z); }
void vertex(){ op = VERTEX; gy = (MODEL_MATRIX * vec4(VERTEX, 1.0)).y - MODEL_MATRIX[3].y; }
void fragment(){
	vec4 t = texture(tex, UV);
	if (cut && t.a < 0.5) discard;
	float g = dot(t.rgb, vec3(0.3, 0.59, 0.11));
	float rim = pow(1.0 - clamp(dot(NORMAL, VIEW), 0.0, 1.0), 2.2);
	float n = n3(op * 5.0 + vec3(0.0, -TIME * 0.7, TIME * 0.2));
	ALBEDO = mix(vec3(0.03, 0.07, 0.1), vec3(0.42, 0.62, 0.7), g);
	EMISSION = vec3(0.25, 0.75, 0.95) * (0.13 + g * 0.3 + rim * 1.5 + smoothstep(0.62, 0.85, n) * 0.35);
	ROUGHNESS = 0.7;
	ALPHA = clamp(0.68 + g * 0.3 + rim * 0.5 - smoothstep(0.55, 0.0, gy) * 0.55 * n * 1.5, 0.08, 0.95);
}
