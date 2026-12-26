shader_type spatial;
// Мертві: мокра бліда шкіра, твань, мох і дірява тканина.
uniform sampler2D tex : source_color, hint_default_white, filter_linear_mipmap_anisotropic;
uniform sampler2D nrm : hint_normal, filter_linear_mipmap_anisotropic;
uniform vec4 base : source_color = vec4(1.0);
uniform bool cut = false;
uniform float eye = 0.0;
varying vec3 wn; varying float gy;
uniform vec4 rot : source_color = vec4(0.3, 0.42, 0.28, 1.0);
uniform bool cloth = false;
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
	float big = fbm(UV * 10.0);
	float fine = fbm(UV * 64.0);
	if (cloth && smoothstep(0.62, 0.7, big + fine * 0.12) > 0.5) { t.rgb *= 0.12; }
	float g = dot(t.rgb, vec3(0.3, 0.59, 0.11));
	vec3 c = mix(mix(vec3(g), t.rgb, 0.35) * mix(vec3(0.5), rot.rgb, 0.55) * 1.35, t.rgb * mix(vec3(0.5), rot.rgb, 0.6) * 1.3, 0.35);
	c *= 0.55 + 0.6 * big;
	float bruise = smoothstep(0.55, 0.75, fbm(UV * 22.0 + 5.0));
	if (!cloth) c = mix(c, vec3(0.13, 0.08, 0.12), bruise * 0.45);
	float slime = smoothstep(0.52, 0.7, fbm(UV * 17.0 + 11.0)) * 0.85;
	vec3 moss = mix(vec3(0.03, 0.045, 0.02), vec3(0.13, 0.17, 0.05), fine);
	float grow = smoothstep(0.3, 0.8, wn.y + fine * 0.6 - 0.1) * smoothstep(0.45, 0.6, big);
	c = mix(c, moss, max(grow, slime * 0.35));
	c *= mix(0.55, 1.0, smoothstep(0.0, 0.9, gy));
	ALBEDO = c;
	NORMAL_MAP = texture(nrm, UV).rgb;
	NORMAL_MAP_DEPTH = 1.4;
	ROUGHNESS = mix(0.88, 0.3, slime * (1.0 - grow));
	SPECULAR = 0.4;
	EMISSION = mix(rot.rgb, vec3(0.7, 0.9, 0.45), 0.6) * eye * 1.6;
}
