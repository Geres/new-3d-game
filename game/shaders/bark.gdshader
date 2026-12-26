shader_type spatial;
// Кора: текстура з трьох боків, мох зверху, гниль у западинах.
uniform sampler2D tex : source_color, repeat_enable;
uniform sampler2D nrm : hint_normal, repeat_enable;
uniform vec4 tint = vec4(1.0);
uniform vec4 moss : source_color = vec4(0.23, 0.3, 0.1, 1.0);
uniform float mossy = 0.6;
uniform float k = 0.02;
uniform float ember = 0.0;
varying vec3 op; varying vec3 on;
float h(vec3 p){ return fract(sin(dot(p, vec3(127.1, 311.7, 74.7))) * 43758.5453); }
float n3(vec3 p){
	vec3 i = floor(p); vec3 f = fract(p); f = f * f * (3.0 - 2.0 * f);
	return mix(mix(mix(h(i), h(i + vec3(1,0,0)), f.x), mix(h(i + vec3(0,1,0)), h(i + vec3(1,1,0)), f.x), f.y),
		mix(mix(h(i + vec3(0,0,1)), h(i + vec3(1,0,1)), f.x), mix(h(i + vec3(0,1,1)), h(i + vec3(1,1,1)), f.x), f.y), f.z);
}
void vertex(){ op = CUSTOM0.xyz; on = NORMAL; }
void fragment(){
	vec3 p = op * k; vec3 w = pow(abs(normalize(on)), vec3(4.0)); w /= w.x + w.y + w.z;
	vec3 a = texture(tex, p.zy).rgb * w.x + texture(tex, p.xz).rgb * w.y + texture(tex, p.xy).rgb * w.z;
	vec3 b = texture(nrm, p.zy).rgb * w.x + texture(nrm, p.xz).rgb * w.y + texture(nrm, p.xy).rgb * w.z;
	float big = n3(p * 1.6), fine = n3(p * 11.0);
	a *= tint.rgb * mix(0.5, 1.15, big * 0.6 + fine * 0.4);
	float m = smoothstep(0.1, 0.8, on.y + (big - 0.5) * 1.3) * mossy;
	a = mix(a, moss.rgb * mix(0.6, 1.5, fine), clamp(m, 0.0, 1.0));
	if (ember > 0.0) {
		float c = abs(n3(p * 4.2 + 7.0 + n3(p * 9.0) * 0.5) - 0.5) * 2.0; float where_ = smoothstep(0.4, 0.62, n3(p * 1.7 + 3.0));
		a = mix(a, vec3(0.035, 0.03, 0.03), 0.85);
		EMISSION = vec3(1.0, 0.27, 0.04) * smoothstep(0.09, 0.0, c) * where_ * 4.0 * ember * (0.75 + 0.25 * sin(TIME * 1.8 + p.y * 2.0));
	}
	// рельєф без дотичних: нахил нормалі за яскравістю карти
	vec3 g = (b * 2.0 - 1.0); NORMAL = normalize(NORMAL + (VIEW_MATRIX * vec4(g.x, 0.0, g.y, 0.0)).xyz * 0.55);
	ALBEDO = a; ROUGHNESS = 0.95; SPECULAR = 0.15;
}
