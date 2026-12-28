shader_type spatial;
render_mode cull_disabled, blend_mix, depth_draw_never, shadows_disabled;
// Водоспад: вода, лава чи світло, що падає пасмами й тане внизу.
uniform sampler2D noise : repeat_enable, filter_linear_mipmap;
uniform vec4 col : source_color = vec4(0.8, 0.9, 1.0, 0.8);
uniform vec4 core : source_color = vec4(1.0);
uniform float emit = 0.4;
uniform float speed = 1.0;
varying vec3 wp;
void vertex(){
	wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	VERTEX.xz += vec2(sin(TIME * 2.0 + UV.y * 9.0), cos(TIME * 1.7 + UV.y * 7.0)) * 0.12 * UV.y;
}
void fragment(){
	float t = TIME * 0.32 * speed;
	float a = texture(noise, vec2(UV.x * 0.9 + wp.x * 0.01, UV.y * 0.55 - t)).r;
	float b = texture(noise, vec2(UV.x * 2.3 + 0.4, UV.y * 1.3 - t * 1.9)).r;
	float s = smoothstep(0.32, 0.72, a * 0.6 + b * 0.5);
	float side = smoothstep(0.0, 0.16, UV.x) * smoothstep(1.0, 0.84, UV.x);
	vec3 c = mix(col.rgb, core.rgb, s);
	ALBEDO = c;
	EMISSION = c * emit * (0.5 + s);
	ALPHA = clamp(col.a * (0.35 + 0.75 * s) * side * smoothstep(1.0, 0.72, UV.y) * smoothstep(0.0, 0.03, UV.y), 0.0, 1.0);
	ROUGHNESS = 0.4;
}
