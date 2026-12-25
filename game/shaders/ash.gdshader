shader_type spatial;
// Попільники: обвуглена поверхня з жаринами в тріщинах.
uniform sampler2D tex : source_color, hint_default_white;
uniform sampler2D nrm : hint_normal;
uniform vec4 base : source_color = vec4(1.0);
uniform bool cut = false;
varying vec3 op;
float h(vec3 p){ return fract(sin(dot(p, vec3(127.1, 311.7, 74.7))) * 43758.5453); }
float n3(vec3 p){
	vec3 i = floor(p); vec3 f = fract(p); f = f * f * (3.0 - 2.0 * f);
	return mix(mix(mix(h(i), h(i + vec3(1,0,0)), f.x), mix(h(i + vec3(0,1,0)), h(i + vec3(1,1,0)), f.x), f.y),
		mix(mix(h(i + vec3(0,0,1)), h(i + vec3(1,0,1)), f.x), mix(h(i + vec3(0,1,1)), h(i + vec3(1,1,1)), f.x), f.y), f.z);
}
void vertex(){ op = VERTEX; }
void fragment(){
	vec4 t = texture(tex, UV) * base;
	if (cut && t.a < 0.5) discard;
	float g = dot(t.rgb, vec3(0.3, 0.59, 0.11));
	float a = n3(op * 9.0);
	float c = abs(n3(op * 6.0 + 7.0) - 0.5) * 2.0;
	float crack = smoothstep(0.10, 0.0, c) * smoothstep(0.35, 0.7, n3(op * 2.3 + 3.0));
	ALBEDO = mix(vec3(0.05, 0.048, 0.055), vec3(0.42, 0.40, 0.40), g * 0.7 + a * 0.25);
	NORMAL_MAP = texture(nrm, UV).rgb;
	ROUGHNESS = 0.95;
	float pulse = 0.75 + 0.25 * sin(TIME * 2.0 + op.y * 4.0);
	EMISSION = vec3(1.0, 0.28, 0.04) * crack * 5.0 * pulse;
}
