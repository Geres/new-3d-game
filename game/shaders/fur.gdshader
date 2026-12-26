shader_type spatial;
// Хутро: та сама модель кілька разів, щоразу трохи більша, з дедалі рідшими волосинками.
uniform vec4 col : source_color = vec4(1.0);
uniform float shell = 0.0;
uniform float len = 0.06;
uniform float dens = 120.0;
varying vec3 op;
varying float dn;
float h(vec3 p){ return fract(sin(dot(p, vec3(127.1, 311.7, 74.7))) * 43758.5453); }
float n3(vec3 p){
	vec3 i = floor(p); vec3 f = fract(p); f = f * f * (3.0 - 2.0 * f);
	return mix(mix(mix(h(i), h(i + vec3(1,0,0)), f.x), mix(h(i + vec3(0,1,0)), h(i + vec3(1,1,0)), f.x), f.y),
		mix(mix(h(i + vec3(0,0,1)), h(i + vec3(1,0,1)), f.x), mix(h(i + vec3(0,1,1)), h(i + vec3(1,1,1)), f.x), f.y), f.z);
}
void vertex(){
	op = CUSTOM0.xyz;
	vec3 lay = normalize(NORMAL + vec3(0.0, -0.5, -0.7) * shell * 0.7);
	VERTEX += lay * len * shell * COLOR.a; dn = NORMAL.y;
}
void fragment(){
	vec3 p = op * dens;
	float strand = n3(vec3(p.x, p.y * 0.8, p.z * 0.4)) * 0.8 + n3(p * 0.33) * 0.2;
	if (shell > 0.0 && strand < 0.28 + shell * 0.42) discard;
	float big = n3(op * 5.0); float mid = n3(op * 17.0);
	vec3 a = col.rgb * COLOR.rgb * mix(0.62, 1.12, big * 0.5 + mid * 0.5);
	a *= mix(0.42, 1.12, shell) * mix(0.8, 1.15, strand);
	a = mix(a, a * vec3(1.12, 1.08, 1.0), smoothstep(-0.2, 0.9, dn));
	ALBEDO = a; ROUGHNESS = 0.92; SPECULAR = 0.2;
	RIM = 0.25; RIM_TINT = 0.7;
}
