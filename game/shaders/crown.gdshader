shader_type spatial;
render_mode cull_disabled, world_vertex_coords;
// Крона: пухкі купки листя, розвернуті до ока; світло лягає, мов на м'яку кулю, крізь краї просвічує сонце.
uniform sampler2D tex : source_color, filter_linear_mipmap_anisotropic, repeat_disable;
uniform vec4 tint : source_color = vec4(1.0);
uniform float sway = 0.12;
uniform float height = 7.0;
uniform float snow = 0.0;
varying float ao;
varying float vh;
varying vec3 hue;
void vertex(){
	vec3 at = MODEL_MATRIX[3].xyz;
	float s = length(MODEL_MATRIX[0].xyz);
	vec3 r = INV_VIEW_MATRIX[0].xyz;
	vec3 u = INV_VIEW_MATRIX[1].xyz;
	vec3 f = INV_VIEW_MATRIX[2].xyz;
	ao = COLOR.r;
	float rnd = COLOR.g;
	float size = COLOR.b * 4.0 * s;
	vh = clamp((VERTEX.y - at.y) / (height * s), 0.0, 1.0);
	// кожне дерево свого відтінку: одні жовтіші, інші холодніші, котресь темніше
	float t1 = fract(sin(dot(floor(at.xz * 3.0), vec2(12.9898, 78.233))) * 43758.5453);
	float t2 = sin(at.x * 0.05 + sin(at.z * 0.043) * 2.0) * 0.5 + 0.5;
	hue = mix(vec3(0.78, 0.92, 0.86), vec3(1.24, 1.06, 0.84), clamp(t1 * 0.65 + t2 * 0.35, 0.0, 1.0)) * mix(0.86, 1.1, fract(t1 * 7.0));
	hue *= mix(0.86, 1.14, rnd);
	float k = vh * vh * sway * s;
	vec3 o = vec3(sin(TIME * 1.1 + at.x * 0.35 + at.z * 0.2), 0.0, cos(TIME * 0.9 + at.z * 0.4)) * k;
	o += vec3(sin(TIME * 2.3 + rnd * 40.0), sin(TIME * 1.9 + rnd * 70.0) * 0.7, cos(TIME * 2.1 + rnd * 55.0)) * k * 0.3;
	vec3 c = VERTEX + o;
	vec2 q = UV2;
	float a = (rnd - 0.5) * 1.1 + sin(TIME * 1.7 + rnd * 30.0) * sway * 0.35;
	vec2 turned = vec2(q.x * cos(a) - q.y * sin(a), q.x * sin(a) + q.y * cos(a));
	bool sun = PROJECTION_MATRIX[3][3] > 0.5;
	// біля самого ока листя тане, щоб не закривати вид
	float near = sun ? 1.0 : smoothstep(0.8, 2.6, distance(c, CAMERA_POSITION_WORLD));
	vec3 side = r * turned.x + u * turned.y;
	VERTEX = c + side * size * 0.5 * near + (sun ? -f * size * 0.6 : f * size * (rnd - 0.35) * 0.35);
	NORMAL = normalize(normalize(NORMAL) + side * 0.42 + f * 0.25);
}
void fragment(){
	vec4 t = texture(tex, UV);
	vec2 px = max(abs(dFdx(UV)), abs(dFdy(UV))) * 1024.0;
	float lod = max(log2(max(px.x, px.y)), 0.0);
	ALPHA = clamp(t.a * (1.0 + lod * 0.22), 0.0, 1.0);
	ALPHA_SCISSOR_THRESHOLD = 0.45;
	vec3 col = t.rgb * tint.rgb * hue * mix(0.62, 1.5, ao) * mix(0.88, 1.1, vh);
	// цвіт не зеленіє
	float petal = smoothstep(0.0, 0.25, t.b - t.g * 0.55);
	col = mix(col, t.rgb * 0.9, petal);
	if (snow > 0.0) col = mix(col, vec3(0.74, 0.8, 0.88), snow * smoothstep(0.45, 0.75, ao * 0.6 + t.g * 1.4));
	ALBEDO = col;
	if (!FRONT_FACING) NORMAL = -NORMAL;
	ROUGHNESS = 0.8;
	SPECULAR = 0.12;
	BACKLIGHT = t.rgb * tint.rgb * hue * vec3(1.0, 1.0, 0.7) * mix(0.35, 0.8, ao);
}
