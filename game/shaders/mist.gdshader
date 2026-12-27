shader_type spatial;
render_mode unshaded, cull_disabled, depth_draw_never, depth_test_disabled, shadows_disabled, skip_vertex_transform, fog_disabled;
// Клуби туману, пилу чи поземки: небагато великих м'яких латок, що пливуть біля землі навколо гравця.
uniform sampler2D clouds : repeat_enable, filter_linear_mipmap;
uniform sampler2D depth : hint_depth_texture, repeat_disable, filter_nearest;
uniform vec3 box = vec3(70.0, 5.0, 70.0);
uniform vec3 run = vec3(0.0);
uniform vec3 mid = vec3(0.0);     // осередок: гравець
uniform vec2 size = vec2(20.0, 5.0);
uniform vec4 col : source_color = vec4(0.5, 0.55, 0.6, 0.3);
uniform float phase = 0.0;
varying float a;
varying vec2 seed;
vec3 rnd3(float n){ vec3 p = fract(vec3(n) * vec3(0.1031, 0.1030, 0.0973)); p += dot(p, p.yzx + 33.33); return fract((p.xxy + p.yzz) * p.zyx); }
void vertex(){
	vec3 h = rnd3(float(INSTANCE_ID) * 2.71 + 5.7);
	vec3 rel = fract(h + (run - mid) * vec3(1.0, 0.0, 1.0) / box) - 0.5;
	vec3 p = mid + rel * box;
	float dist = length(p - CAMERA_POSITION_WORLD);
	float s = 0.75 + 0.5 * h.y;
	vec3 sd = normalize(INV_VIEW_MATRIX[0].xyz * vec3(1.0, 0.0, 1.0));
	vec3 q = p + sd * VERTEX.x * size.x * s + vec3(0.0, VERTEX.y * size.y * s, 0.0);
	float e = max(abs(rel.x), abs(rel.z)) * 2.0;
	a = (1.0 - smoothstep(0.65, 1.0, e)) * smoothstep(3.0, 11.0, dist);
	seed = h.xz * 7.0;
	VERTEX = (VIEW_MATRIX * vec4(q, 1.0)).xyz;
}
void fragment(){
	vec2 u = UV * 2.0 - 1.0;
	float r = 1.0 - smoothstep(0.1, 1.0, length(u));
	float n = texture(clouds, UV * vec2(0.42, 0.16) + seed + vec2(phase * 0.006, 0.0)).r * 0.65 + texture(clouds, UV * vec2(0.8, 0.34) + seed.yx - vec2(phase * 0.01, 0.0)).g * 0.35;
	float k = r * smoothstep(0.25, 0.8, n) * a * col.a;
	if (k < 0.004) discard;
	float z = texture(depth, SCREEN_UV).r;
#if CURRENT_RENDERER == RENDERER_COMPATIBILITY
	z = z * 2.0 - 1.0;
#endif
	vec4 v = INV_PROJECTION_MATRIX * vec4(SCREEN_UV * 2.0 - 1.0, z, 1.0);
	// де латка входить у землю чи стіну, вона тане
	ALPHA = k * clamp((v.z / v.w - VERTEX.z) / -2.2, 0.0, 1.0);
	ALBEDO = col.rgb;
}
