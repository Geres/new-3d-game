shader_type spatial;
// Попільники: обвуглені шкіра й тканина, жар у тріщинах, попіл зверху, палаючі очі.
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
	float big = fbm(UV * 9.0);
	float fine = fbm(UV * 60.0);
	float e = crackle(UV * 27.0 + fbm(UV * 20.0) * 0.8);
	float e2 = crackle(UV * 90.0);
	float hot = smoothstep(0.48, 0.74, big);
	// колишній колір ледь жевріє крізь сажу
	vec3 char_ = mix(vec3(0.012, 0.011, 0.013), mix(vec3(g), t.rgb, 0.45) * 0.42, 0.55 + 0.35 * fine);
	char_ *= mix(0.45, 1.0, smoothstep(0.0, 0.09, e)) * mix(0.7, 1.0, smoothstep(0.0, 0.08, e2));
	float dust = smoothstep(0.25, 0.95, wn.y + fine * 0.5 - 0.3) * smoothstep(0.45, 0.75, fine + big * 0.3);
	ALBEDO = mix(char_, vec3(0.21, 0.2, 0.195) * (0.7 + 0.5 * fine), dust * 0.6);
	NORMAL_MAP = texture(nrm, UV).rgb;
	NORMAL_MAP_DEPTH = 1.5;
	ROUGHNESS = mix(0.72, 0.98, dust);
	SPECULAR = 0.25;
	float pulse = 0.72 + 0.28 * sin(TIME * 1.7 + big * 14.0);
	float vein = smoothstep(0.055, 0.0, e) * hot;
	vec3 fire = mix(vec3(0.75, 0.05, 0.0), vec3(1.0, 0.42, 0.06), smoothstep(0.03, 0.0, e));
	EMISSION = fire * (vein * 3.2 + smoothstep(0.16, 0.0, e) * hot * 0.35) * pulse + vec3(1.0, 0.45, 0.08) * eye * 4.0;
}
