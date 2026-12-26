shader_type spatial;
render_mode cull_back, depth_draw_always, specular_disabled;
// Тіні Сутіні: темна глибина, холодний обідок, рвані краї, що тануть донизу.
uniform sampler2D tex : source_color, hint_default_white, filter_linear_mipmap_anisotropic;
uniform sampler2D nrm : hint_normal, filter_linear_mipmap_anisotropic;
uniform vec4 base : source_color = vec4(1.0);
uniform bool cut = false;
uniform float eye = 0.0;
varying vec3 wn; varying float gy;
float h2(vec2 p){ return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
vec2 h22(vec2 p){ return fract(sin(vec2(dot(p, vec2(127.1, 311.7)), dot(p, vec2(269.5, 183.3)))) * 43758.5453); }
float n2(vec2 p){ vec2 i = floor(p); vec2 f = fract(p); f = f * f * (3.0 - 2.0 * f);
	return mix(mix(h2(i), h2(i + vec2(1,0)), f.x), mix(h2(i + vec2(0,1)), h2(i + vec2(1,1)), f.x), f.y); }
float fbm(vec2 p){ return n2(p) * 0.5 + n2(p * 2.1 + 3.7) * 0.3 + n2(p * 4.3 + 9.1) * 0.2; }
// відстань до межі між камірками: тонкі тріщини
float crackle(vec2 p){ vec2 i = floor(p); vec2 f = fract(p); vec2 mr = vec2(0.0); float md = 8.0;
	for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) { vec2 g = vec2(float(x), float(y)); vec2 r = g + h22(i + g) - f; float d = dot(r, r); if (d < md) { md = d; mr = r; } }
	float e = 8.0;
	for (int y = -2; y <= 2; y++) for (int x = -2; x <= 2; x++) { vec2 g = vec2(float(x), float(y)); vec2 r = g + h22(i + g) - f; vec2 q = r - mr; if (dot(q, q) > 0.0001) e = min(e, dot(0.5 * (mr + r), normalize(q))); }
	return e; }
uniform float tatter = 0.0;
void vertex(){
	gy = (MODEL_MATRIX * vec4(VERTEX, 1.0)).y - MODEL_MATRIX[3].y;
	float low = smoothstep(1.0, 0.0, gy);
	VERTEX.x += sin(TIME * 1.6 + gy * 5.0) * 0.03 * low;
	VERTEX.z += cos(TIME * 1.3 + gy * 4.0) * 0.035 * low;
	wn = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz);
}
void fragment(){
	vec4 t = texture(tex, UV) * vec4(base.rgb, 1.0);
	if (cut && t.a < 0.5) discard;
	float g = dot(t.rgb, vec3(0.3, 0.59, 0.11));
	float rim = pow(1.0 - clamp(abs(dot(NORMAL, VIEW)), 0.0, 1.0), 2.6);
	float smoke = fbm(UV * 14.0 + vec2(TIME * 0.05, -TIME * 0.12));
	float melt = smoothstep(1.05, 0.05, gy);
	float a = 0.93 - melt * 0.62 + rim * 0.2;
	if (smoke < melt * 0.62 - 0.05 + tatter * smoothstep(0.5, 0.0, 1.0 - UV.y) * 0.6) discard;
	vec3 cold = mix(vec3(g), t.rgb, 0.35) * vec3(0.55, 0.78, 0.9);
	ALBEDO = cold * mix(0.16, 0.42, smoke);
	NORMAL_MAP = texture(nrm, UV).rgb;
	float vein = smoothstep(0.07, 0.0, abs(smoke - 0.52)) * (0.25 + melt * 0.5);
	EMISSION = vec3(0.16, 0.5, 0.62) * (rim * 0.95 + vein * 0.55 + g * 0.1) + vec3(0.55, 0.95, 1.0) * eye * 3.5;
	ROUGHNESS = 0.95;
	ALPHA = clamp(a, 0.06, 0.96);
}
