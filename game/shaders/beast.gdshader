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
uniform bool clay = false;     // колір у вершинах, як у sculpt.gdshader
uniform int gait = 0;          // 0 навхрест, 1 дві ноги, 2 багато ніг довкола тіла
uniform float snake = 0.0;     // хвиля вздовж тіла
uniform float drill = 0.0;     // звідки вздовж тіла починається свердло
instance uniform float flap = 0.0;
instance uniform float fold = 0.0;   // складені крила
instance uniform float open_ = 0.0;  // 1 — у вікнах і на портретах крила завжди розкриті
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
	if (gait == 1) a = phase + (x > 0.0 ? 3.14159 : 0.0);
	if (gait == 2) {
		// павуки й жуки: черга ноги (UV.x) й належність їй (UV.y) записані в сітці
		a = phase + UV.x * 6.28318; k = UV.y * legs; d = size.y * 0.42;
	}
	p.z += sin(a) * stride * 0.42 * d * k;
	p.y += max(cos(a), 0.0) * stride * (gait == 2 ? 0.34 : 0.22) * d * k;
	if (snake > 0.0) {
		float sw = TIME * 1.9 - q.z * 7.0; float am = snake * mix(0.055, 0.02, q.z) * size.z;
		p.x += sin(sw) * am; p.y += cos(sw * 0.8 + 1.0) * am * 0.6;
	}
	if (drill > 0.0 && q.z > drill) {
		float an = TIME * 5.0, cc = cos(an), ss = sin(an); vec2 o2 = vec2(mid, lo.y + size.y * 0.425); vec2 r2 = p.xy - o2;
		p.xy = o2 + vec2(r2.x * cc - r2.y * ss, r2.x * ss + r2.y * cc); n.xy = vec2(n.x * cc - n.y * ss, n.x * ss + n.y * cc);
	}
	// подих і хвіст
	float br = sin(TIME * 1.7 + float(INSTANCE_ID)) * 0.012;
	p.x += x * br * (1.0 - w) * step(hip, q.y); 
	if (gait == 0 && drill == 0.0 && neck < 1.0) p.x += sin(TIME * 1.3 + q.z * 4.0) * min(size.x, size.z * 0.5) * 0.05 * smoothstep(0.32, 0.0, q.z) * smoothstep(hip * 0.5, hip, q.y) * (1.0 - w);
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
		float ff = fold * (1.0 - open_) * w; float rx = max(abs(p.x - mid) - wing * hw * 0.8, 0.0);
		p.x -= s * rx * 0.70 * ff; p.z -= rx * 0.42 * ff; p.y -= rx * 0.16 * ff;
	}
	VERTEX = p; NORMAL = n;
}
void fragment(){
	if (clay) {
		vec3 b = COLOR.rgb * tint.rgb; float kd = COLOR.a;
		float n1 = n3(op * 60.0), big = n3(op * 13.0);
		b *= mix(0.78, 1.12, n1 * 0.6 + big * 0.4);
		float metal = smoothstep(0.62, 0.70, kd) * (1.0 - smoothstep(0.84, 0.92, kd));
		float gloss = smoothstep(0.35, 0.45, kd) * (1.0 - smoothstep(0.58, 0.66, kd));
		float hot = 1.0 - smoothstep(0.08, 0.28, kd);
		ROUGHNESS = mix(mix(0.92, 0.38 + n1 * 0.24, metal), 0.34 + n1 * 0.2, gloss);
		METALLIC = metal * 0.72; SPECULAR = 0.35;
		vec3 gr = vec3(n3(op * 90.0 + vec3(0.7, 0.0, 0.0)), n3(op * 90.0 + vec3(0.0, 0.7, 0.0)), n3(op * 90.0 + vec3(0.0, 0.0, 0.7))) - n3(op * 90.0);
		if (!FRONT_FACING) NORMAL = -NORMAL;
		NORMAL = normalize(NORMAL - mat3(VIEW_MATRIX) * mat3(MODEL_MATRIX) * gr / max(length(MODEL_MATRIX[0].xyz), 0.001) * mix(0.18, 0.09, max(metal, gloss)));
		EMISSION = b * hot * (1.5 + 0.35 * sin(TIME * 2.3 + op.y * 5.0));
		ALBEDO = b;
	} else {
	vec3 a = texture(tex, UV).rgb; float g = dot(a, vec3(0.3, 0.59, 0.11));
	vec3 r = texture(orm, UV).rgb;
	a = mix(vec3(g), a, sat) * tint.rgb;
	float dirt = n3(op * 7.0) * 0.6 + n3(op * 23.0) * 0.4;
	a *= mix(0.72, 1.06, dirt);
	ROUGHNESS = clamp(r.g * 0.6 + 0.4, 0.45, 1.0); METALLIC = 0.0;
	if (mode == 1) {
		float c = abs(n3(op * 9.0 + 7.0) - 0.5) * 2.0;
		float crack = smoothstep(0.13, 0.0, c) * smoothstep(0.35, 0.65, n3(op * 3.0 + 3.0));
		a = mix(vec3(0.05), vec3(0.3, 0.26, 0.25), g) * tint.rgb; EMISSION = vec3(1.0, 0.3, 0.05) * crack * 4.0 * (0.75 + 0.25 * sin(TIME * 2.0 + op.y * 4.0));
	} else if (mode == 2) {
		a = mix(vec3(0.045, 0.047, 0.05), vec3(0.19, 0.19, 0.185), g * g) * mix(0.7, 1.1, dirt); a = mix(a, vec3(0.2, 0.25, 0.12), smoothstep(0.62, 0.8, n3(op * 4.0)) * 0.6); ROUGHNESS = 0.95;
	} else if (mode == 3) {
		a = mix(vec3(0.16, 0.12, 0.09), vec3(0.74, 0.68, 0.54), smoothstep(0.02, 0.26, g) * mix(0.45, 1.0, n3(op * 14.0))) * mix(0.6, 1.05, dirt); ROUGHNESS = 0.8;
	} else if (mode == 4) {
		a = mix(vec3(0.12, 0.25, 0.38), vec3(0.75, 0.9, 1.0), g); ROUGHNESS = 0.25; EMISSION = vec3(0.1, 0.25, 0.4) * 0.35;
	} else if (mode == 5) {
		// тінь: чорнота, по краю лілове світло
		float rim = pow(1.0 - clamp(dot(NORMAL, VIEW), 0.0, 1.0), 2.4);
		a = mix(vec3(0.008, 0.006, 0.014), vec3(0.075, 0.045, 0.13), g) * tint.rgb; EMISSION = vec3(0.42, 0.12, 0.85) * (rim * 0.16 + smoothstep(0.6, 0.9, g) * 0.5 * (0.7 + 0.3 * sin(TIME * 1.7 + op.y * 5.0))); ROUGHNESS = 0.55;
	} else if (mode == 6) {
		// грозовий змій: темна луска, світле черево, бліда грива, у жилах ходить блискавка
		vec3 src = texture(tex, UV).rgb; float gold = smoothstep(0.02, 0.22, src.r - src.g * 0.62 - src.b * 0.2);
		vec3 up = normalize((INV_VIEW_MATRIX * vec4(NORMAL, 0.0)).xyz); float under = smoothstep(0.25, -0.45, up.y);
		vec3 scale = mix(vec3(0.010, 0.030, 0.060), vec3(0.055, 0.20, 0.30), smoothstep(0.02, 0.30, g)) * mix(0.7, 1.25, dirt);
		vec3 crest = mix(vec3(0.07, 0.12, 0.19), vec3(0.38, 0.50, 0.58), smoothstep(0.15, 0.75, g)); vec3 belly = mix(vec3(0.15, 0.17, 0.17), vec3(0.52, 0.50, 0.40), smoothstep(0.1, 0.8, g));
		a = mix(scale, mix(crest, belly, under), gold);
		float v1 = abs(n3(op * vec3(9.0, 9.0, 5.0) + 3.0) - 0.5), v2 = abs(n3(op * 17.0 + 9.0) - 0.5); float run = pow(0.5 + 0.5 * sin(TIME * 2.6 - op.z * 7.0 + n3(op * 3.0) * 4.0), 6.0);
		float vein = (smoothstep(0.035, 0.0, v1) + 0.5 * smoothstep(0.03, 0.0, v2)) * (1.0 - gold);
		EMISSION = vec3(0.25, 0.75, 1.0) * vein * (0.45 + 2.6 * run) + vec3(0.2, 0.5, 0.8) * gold * (1.0 - under) * 0.03; ROUGHNESS = mix(0.38, 0.7, gold);
	}
	ALBEDO = a; NORMAL_MAP = texture(nrm, UV).rgb; NORMAL_MAP_DEPTH = 1.1;
	if (!FRONT_FACING) NORMAL = -NORMAL;
	}
}
