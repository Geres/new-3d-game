shader_type spatial;
render_mode cull_disabled;
// Плащ: колихання, край із облямівкою, рваний низ за бажанням.
uniform vec4 col : source_color = vec4(0.4, 0.05, 0.05, 1.0);
uniform vec4 trim : source_color = vec4(0.7, 0.5, 0.2, 1.0);
uniform float ragged = 0.0;
uniform float ghost = 0.0;
uniform float glow = 0.0;
uniform float fur = 0.0;
uniform int sign_ = 0;
instance uniform float run = 0.0;
instance uniform float sit = 0.0;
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
void vertex(){
	float k = UV.y;
	float w = TIME * (1.6 + run * 5.0) + NODE_POSITION_WORLD.x * 1.7;
	float s = k * k;
	VERTEX.z -= s * (0.05 + run * 0.62 + sit * 0.62) + sin(w + UV.x * 5.0 + k * 4.0) * 0.035 * k * (1.0 + run * 1.5);
	VERTEX.y += s * (run * 0.2 + sit * 0.42);
	VERTEX.x += sin(w * 0.7 + k * 3.0) * 0.03 * k;
	// верх лежить на спині, а низ звисає прямовисно, хоч як людина нахилиться
	if (k > 0.12 && sit < 0.5) {
		// згин плавний: чим нижче, тим більше тканина слухається ваги
		float q = min((k - 0.12) / 0.6, 1.0);
		float s = 0.6 * (q * q * q - q * q * q * q * 0.5) + max(k - 0.72, 0.0);
		float bend = 1.0 - s / k;
		vec3 top = vec3(VERTEX.x, 0.13, -0.16);
		vec3 d = VERTEX - top;
		vec3 fw = MODEL_MATRIX[2].xyz; fw.y = 0.0;
		float size = length(MODEL_MATRIX[1].xyz);
		fw = normalize(fw + vec3(0.0001)) * size;
		vec3 rest = d * (1.0 - bend);
		vec3 hang = vec3(0.0, 1.0, 0.0) * size * rest.y + fw * rest.z + MODEL_MATRIX[0].xyz * rest.x;
		vec3 p = (MODEL_MATRIX * vec4(top + d * bend, 1.0)).xyz + hang;
		VERTEX = (inverse(MODEL_MATRIX) * vec4(p, 1.0)).xyz;
	}
}
float mark(vec2 p){
	// знак на плащі: 1 — меч у колосках, 2 — перо, 3 — руна, 4 — роги тура
	if (sign_ == 1) { float a = step(abs(p.x), 0.022) * step(abs(p.y), 0.42); a = max(a, step(abs(p.y + 0.2), 0.022) * step(abs(p.x), 0.13)); float r = length(p * vec2(1.0, 0.8)); a = max(a, smoothstep(0.03, 0.02, abs(r - 0.3)) * step(-0.1, p.y) * step(0.3, fract(atan(p.y, p.x) * 4.0))); return a; }
	if (sign_ == 3) { float r = length(p); float a = smoothstep(0.025, 0.015, abs(r - 0.33)); a = max(a, smoothstep(0.025, 0.015, abs(r - 0.25))); vec2 q = abs(p); a = max(a, step(abs(q.x + q.y - 0.24), 0.018)); a = max(a, step(q.x, 0.014) * step(q.y, 0.24)); return a; }
	if (sign_ == 4) { p.y += 0.05; vec2 q = vec2(abs(p.x), p.y); float a = smoothstep(0.05, 0.035, abs(length(q - vec2(0.13, -0.12)) - 0.16)) * step(-0.1, q.x - q.y - 0.02); a = max(a, smoothstep(0.1, 0.09, length(p * vec2(1.0, 0.6) - vec2(0.0, 0.08)))); return a; }
	return 0.0;
}
void fragment(){
	float weave = n2(UV * vec2(420.0, 640.0)) * 0.5 + n2(UV * vec2(60.0, 9.0)) * 0.5;
	float big = fbm(UV * vec2(5.0, 6.0));
	float edge = max(step(0.955, abs(UV.x * 2.0 - 1.0)), step(0.965, UV.y));
	float end = UV.y + n2(vec2(UV.x * 26.0, 1.0)) * 0.22 * ragged + n2(vec2(UV.x * 9.0, 4.0)) * 0.2 * ragged;
	if (ragged > 0.0 && (end > 1.0 || fbm(UV * vec2(12.0, 16.0)) < (UV.y - 0.45) * 0.55 * ragged)) discard;
	vec3 c = col.rgb * (0.55 + 0.45 * weave) * (0.7 + 0.5 * big);
	float m = mark(vec2((UV.x - 0.5) * 1.15, (UV.y - 0.42) * 1.35));
	float t = max(edge * (1.0 - ragged), m);
	c = mix(c, trim.rgb * (0.7 + 0.4 * weave), t);
	if (fur > 0.0) c = col.rgb * (0.35 + 0.9 * n2(UV * vec2(170.0, 22.0) + n2(UV * 9.0) * 3.0));
	c *= mix(1.0, 0.55, smoothstep(0.7, 1.0, UV.y) * big);
	ALBEDO = c;
	ROUGHNESS = mix(0.95, 0.45, t * step(0.01, trim.a));
	METALLIC = t * 0.4 * (1.0 - glow);
	EMISSION = trim.rgb * m * glow * (0.8 + 0.3 * sin(TIME * 2.0)) + col.rgb * ghost * 0.7;
	BACKLIGHT = col.rgb * 0.25;
	ALPHA = mix(1.0, (1.0 - UV.y * 0.75) * 0.8, ghost);
}
