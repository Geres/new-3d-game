shader_type spatial;
render_mode unshaded, cull_disabled, depth_draw_never, shadows_disabled, skip_vertex_transform, fog_disabled;
// Дощ, сніг і пісок за вітром: клітка часток навколо камери, що загортається сама в себе.
// Нічого не рахує ні процесор, ні частки рушія: лише зсув `run`.
uniform vec3 box = vec3(24.0, 14.0, 24.0);
uniform vec3 run = vec3(0.0);     // пройдений шлях, загорнутий на box * 4
uniform vec3 dir = vec3(0.0, -1.0, 0.0);
uniform vec2 size = vec2(0.012, 0.5);
uniform float ahead = 7.0;        // наскільки клітка зсунута вперед від камери
uniform float sway = 0.0;
uniform float round_ = 0.0;       // 1 — сніжинка чи піщинка, 0 — риска
uniform float phase = 0.0;
uniform vec4 col : source_color = vec4(0.8, 0.88, 1.0, 0.4);
varying float a;
vec3 rnd3(float n){ vec3 p = fract(vec3(n) * vec3(0.1031, 0.1030, 0.0973)); p += dot(p, p.yzx + 33.33); return fract((p.xxy + p.yzz) * p.zyx); }
void vertex(){
	vec3 h = rnd3(float(INSTANCE_ID) * 1.37 + 3.1);
	float k = 1.0 + 0.25 * (floor(fract(h.x * 17.3 + h.z * 5.1) * 3.0) - 1.0);
	vec3 cam = CAMERA_POSITION_WORLD;
	vec3 cen = cam - INV_VIEW_MATRIX[2].xyz * ahead;
	vec3 rel = fract(h + (run * k - cen) / box) - 0.5;
	vec3 p = cen + rel * box;
	p += vec3(sin(phase * 1.3 * k + h.x * 40.0), 0.3 * sin(phase * 0.9 + h.y * 30.0), cos(phase * 1.1 * k + h.z * 40.0)) * sway;
	vec3 to = p - cam;
	float dist = length(to);
	vec3 up = round_ > 0.5 ? INV_VIEW_MATRIX[1].xyz : dir;
	vec3 sd = normalize(cross(up, to / max(dist, 0.01)) + vec3(0.00001));
	// вдалині риска не тонша за піксель, лише блідіша
	float w = max(size.x, dist * 0.0011);
	float s = 0.7 + 0.6 * h.y;
	vec3 q = p + sd * VERTEX.x * w * s + up * VERTEX.y * max(size.y, round_ * w) * s;
	vec3 e = abs(rel) * 2.0;
	a = (1.0 - smoothstep(0.75, 1.0, max(e.x, max(e.y, e.z)))) * smoothstep(0.7, 2.6, dist) * min(1.0, size.x / w + 0.25);
	VERTEX = (VIEW_MATRIX * vec4(q, 1.0)).xyz;
}
void fragment(){
	vec2 u = UV * 2.0 - 1.0;
	float line = (1.0 - u.x * u.x) * smoothstep(0.0, 0.5, UV.y) * (1.0 - smoothstep(0.7, 1.0, UV.y));
	float dot_ = 1.0 - smoothstep(0.25, 1.0, length(u));
	ALBEDO = col.rgb;
	ALPHA = col.a * a * mix(line, dot_, round_);
}
