shader_type spatial;
// Крижані: одяг видно крізь лід, зверху сніг, у глибині тріщини.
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
void vertex(){ wn = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz); gy = (MODEL_MATRIX * vec4(VERTEX, 1.0)).y - MODEL_MATRIX[3].y; }
void fragment(){
	vec4 t = texture(tex, UV) * vec4(base.rgb, 1.0);
	if (cut && t.a < 0.5) discard;
	float g = dot(t.rgb, vec3(0.3, 0.59, 0.11));
	float big = fbm(UV * 11.0);
	float fine = fbm(UV * 70.0);
	float rim = pow(1.0 - clamp(dot(NORMAL, VIEW), 0.0, 1.0), 3.0);
	// другий шар тріщин зсунуто вглиб: лід має товщу
	vec2 deep = UV + (VIEW.xy) * 0.006;
	float e = crackle(deep * 30.0 + big);
	float vein = smoothstep(0.05, 0.0, e) * smoothstep(0.35, 0.65, big);
	vec3 under = mix(vec3(g), t.rgb, 0.5) * vec3(0.3, 0.42, 0.58);
	vec3 ice = mix(vec3(0.07, 0.17, 0.27), vec3(0.27, 0.45, 0.58), smoothstep(0.3, 0.8, big));
	float crust = smoothstep(0.34, 0.66, big + fine * 0.25);
	vec3 c = mix(under, ice, 0.3 + crust * 0.4);
	c = mix(c, vec3(0.6, 0.78, 0.88), vein * 0.6);
	float snow = smoothstep(0.42, 0.78, wn.y + fine * 0.55 - 0.32);
	c = mix(c, vec3(0.62, 0.7, 0.79) * (0.82 + 0.2 * fine), snow);
	ALBEDO = c;
	NORMAL_MAP = texture(nrm, UV).rgb;
	NORMAL_MAP_DEPTH = mix(1.3, 0.35, snow);
	ROUGHNESS = mix(mix(0.62, 0.16, crust), 0.95, snow);
	SPECULAR = 0.6;
	float spark = step(0.985, h2(floor(UV * 900.0))) * snow;
	EMISSION = vec3(0.1, 0.32, 0.52) * (rim * 0.55 + vein * 0.12) + vec3(0.8) * spark * 0.5 + vec3(0.35, 0.8, 1.0) * eye * 3.5;
}
