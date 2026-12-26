shader_type spatial;
render_mode cull_disabled;
// Істоти без кісток: крила, хода, подих і шия рухаються тут.
uniform sampler2D tex : source_color, hint_default_white;
uniform sampler2D nrm : hint_normal;
uniform sampler2D orm : hint_default_white;
uniform vec4 tint : source_color = vec4(1.0);
uniform float sat = 0.8;
uniform vec3 lo = vec3(-1.0);
uniform vec3 size = vec3(2.0);
uniform float wing = 0.0;      // де починається крило: частка половини ширини, 0 — крил немає
uniform float hinge = 0.6;     // висота плеча крила
uniform float hip = 0.4;       // висота стегна
uniform float legs = 1.0;
uniform float neck = 0.68;     // звідки починається шия вздовж тіла
uniform int mode = 0;          // 1 жар, 2 камінь, 3 кістка, 4 крига
instance uniform float flap = 0.0;
instance uniform float phase = 0.0;
instance uniform float stride = 0.0;
instance uniform float nod = 0.0;
varying vec3 op;
float h(vec3 p){ return fract(sin(dot(p, vec3(127.1, 311.7, 74.7))) * 43758.5453); }
float n3(vec3 p){
	vec3 i = floor(p); vec3 f = fract(p); f = f * f * (3.0 - 2.0 * f);
	return mix(mix(mix(h(i), h(i + vec3(1,0,0)), f.x), mix(h(i + vec3(0,1,0)), h(i + vec3(1,1,0)), f.x), f.y),
		mix(mix(h(i + vec3(0,0,1)), h(i + vec3(1,0,1)), f.x), mix(h(i + vec3(0,1,1)), h(i + vec3(1,1,1)), f.x), f.y), f.z);
}
void vertex(){
	vec3 p = VERTEX; vec3 n = NORMAL; op = p / size.y;
	vec3 q = (p - lo) / size; float mid = lo.x + size.x * 0.5; float x = p.x - mid; float s = sign(x);
	float hw = size.x * 0.5;
	float w = wing > 0.0 ? smoothstep(wing, wing + 0.22, abs(x) / hw) * smoothstep(hinge - 0.34, hinge - 0.1, q.y + abs(x) / hw * 0.25) : 0.0;
	// хода: ноги навхрест
	float k = smoothstep(hip, hip * 0.35, q.y) * (1.0 - w) * legs;
	float a = phase + (q.z > 0.5 ? 0.0 : 3.14159) + (x > 0.0 ? 3.14159 : 0.0);
	float d = max(hip * size.y - (p.y - lo.y), 0.0);
	p.z += sin(a) * stride * 0.42 * d * k;
	p.y += max(cos(a), 0.0) * stride * 0.22 * d * k;
	// подих і хвіст
	float br = sin(TIME * 1.7 + float(INSTANCE_ID)) * 0.012;
	p.x += x * br * (1.0 - w) * step(hip, q.y); 
	p.x += sin(TIME * 1.3 + q.z * 4.0) * size.x * 0.05 * smoothstep(0.32, 0.0, q.z) * (1.0 - w);
	// шия
	float e = smoothstep(neck, neck + 0.2, q.z) * smoothstep(hip, hip + 0.25, q.y) * (1.0 - w);
	float c = cos(nod * e), t = sin(nod * e);
	vec2 o = vec2(lo.y + size.y * (hip + 0.12), lo.z + size.z * neck);
	vec2 v = vec2(p.y, p.z) - o;
	p.y = o.x + v.x * c - v.y * t; p.z = o.y + v.x * t + v.y * c;
	// крила
	if (w > 0.0) {
		float g = flap * w; c = cos(g); t = sin(g) * s;
		vec2 r = vec2(p.x - (mid + s * wing * hw), p.y - (lo.y + hinge * size.y));
		p.x = mid + s * wing * hw + r.x * c - r.y * t; p.y = lo.y + hinge * size.y + r.x * t + r.y * c;
		n.xy = vec2(n.x * c - n.y * t, n.x * t + n.y * c);
	}
	VERTEX = p; NORMAL = n;
}
void fragment(){
	vec3 a = texture(tex, UV).rgb; float g = dot(a, vec3(0.3, 0.59, 0.11));
	vec3 r = texture(orm, UV).rgb;
	a = mix(vec3(g), a, sat) * tint.rgb;
	float dirt = n3(op * 7.0) * 0.6 + n3(op * 23.0) * 0.4;
	a *= mix(0.72, 1.06, dirt);
	ROUGHNESS = clamp(r.g * 0.6 + 0.4, 0.45, 1.0); METALLIC = 0.0;
	if (mode == 1) {
		float c = abs(n3(op * 9.0 + 7.0) - 0.5) * 2.0;
		float crack = smoothstep(0.13, 0.0, c) * smoothstep(0.35, 0.65, n3(op * 3.0 + 3.0));
		a = mix(vec3(0.05), vec3(0.3, 0.26, 0.25), g); EMISSION = vec3(1.0, 0.3, 0.05) * crack * 4.0 * (0.75 + 0.25 * sin(TIME * 2.0 + op.y * 4.0));
	} else if (mode == 2) {
		a = mix(vec3(0.045, 0.047, 0.05), vec3(0.19, 0.19, 0.185), g * g) * mix(0.7, 1.1, dirt); a = mix(a, vec3(0.2, 0.25, 0.12), smoothstep(0.62, 0.8, n3(op * 4.0)) * 0.6); ROUGHNESS = 0.95;
	} else if (mode == 3) {
		a = mix(vec3(0.16, 0.12, 0.09), vec3(0.74, 0.68, 0.54), smoothstep(0.02, 0.26, g) * mix(0.45, 1.0, n3(op * 14.0))) * mix(0.6, 1.05, dirt); ROUGHNESS = 0.8;
	} else if (mode == 4) {
		a = mix(vec3(0.12, 0.25, 0.38), vec3(0.75, 0.9, 1.0), g); ROUGHNESS = 0.25; EMISSION = vec3(0.1, 0.25, 0.4) * 0.35;
	}
	ALBEDO = a; NORMAL_MAP = texture(nrm, UV).rgb; NORMAL_MAP_DEPTH = 1.1;
	if (!FRONT_FACING) NORMAL = -NORMAL;
}
