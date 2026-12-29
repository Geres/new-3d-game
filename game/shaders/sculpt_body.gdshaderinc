// Виліплені речі: колір у вершинах, а прозорість кольору каже, з чого вони. 1 матове, близько 0.75 метал, близько 0.5 лак і луска, 0 світло.
uniform vec4 dye : source_color = vec4(1.0);
uniform float glow = 1.0;
uniform float flap = 0.0;      // помах крил: частота, 0 — річ нерухома
varying vec3 op;
float sh(vec3 p){ p = fract(p * vec3(0.1031, 0.1030, 0.0973)); p += dot(p, p.yxz + 33.33); return fract((p.x + p.y) * p.z); }
float sn(vec3 p){
	vec3 i = floor(p); vec3 f = fract(p); f = f * f * (3.0 - 2.0 * f);
	return mix(mix(mix(sh(i), sh(i + vec3(1,0,0)), f.x), mix(sh(i + vec3(0,1,0)), sh(i + vec3(1,1,0)), f.x), f.y),
		mix(mix(sh(i + vec3(0,0,1)), sh(i + vec3(1,0,1)), f.x), mix(sh(i + vec3(0,1,1)), sh(i + vec3(1,1,1)), f.x), f.y), f.z);
}
instance uniform float fold = 0.0;   // складені крила: 1 вздовж спини, 0 розкриті
vec3 beat(vec3 v, float phase){
	// крила ростуть від хребта: що далі, то ширший помах, кінчики запізнюються
	float r = abs(v.x);
	float a = sin(phase - r * 0.9) * 0.42 * (1.0 - fold * 0.88) * smoothstep(0.02, 0.35, r) - 0.05;
	float c = cos(a), s = sin(a) * sign(v.x);
	vec3 o = vec3(v.x * c - v.y * s * sign(v.x) * sign(v.x), v.x * s + v.y * c, v.z);
	float far = max(r - 0.12, 0.0) * fold;
	o.x -= sign(v.x) * far * 0.74; o.z -= far * 0.10; o.y -= far * 0.52;
	return o;
}
