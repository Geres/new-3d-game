shader_type spatial;
render_mode cull_disabled, depth_prepass_alpha;
uniform sampler2D tex : source_color, filter_linear_mipmap_anisotropic;
uniform vec4 tint : source_color = vec4(1.0);
uniform float sway = 0.12;
uniform float height = 7.0;
uniform float flat_n = 0.0;
uniform float snow = 0.0;
varying float vh;
varying float tone;
float hs(vec2 p){ return fract(sin(dot(p, vec2(12.98, 78.23))) * 43758.5); }
void vertex(){
	vec3 w = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	vec3 at = MODEL_MATRIX[3].xyz;
	tone = sin(at.x * 0.21 + sin(at.z * 0.17) * 2.0) * 0.5 + sin(at.z * 0.33 + at.x * 0.11) * 0.5;
	vh = clamp(VERTEX.y / height, 0.0, 1.0);
	float k = vh * vh * sway;
	vec3 o = vec3(sin(TIME * 1.3 + w.x * 0.35 + w.z * 0.2), 0.0, cos(TIME * 1.1 + w.z * 0.4)) * k;
	o += vec3(sin(TIME * 4.1 + w.x * 2.0 + w.y), sin(TIME * 3.3 + w.z * 2.0), 0.0) * k * 0.18;
	VERTEX += (vec4(o, 0.0) * MODEL_MATRIX).xyz / max(dot(MODEL_MATRIX[0].xyz, MODEL_MATRIX[0].xyz), 0.01);
	NORMAL = mix(NORMAL, vec3(0.0, 1.0, 0.0), flat_n);
}
void fragment(){
	vec4 t = texture(tex, UV);
	ALBEDO = t.rgb * tint.rgb * COLOR.rgb * mix(vec3(0.62, 0.76, 0.8), vec3(1.0), step(0.9, flat_n)) * mix(0.66, 1.06, vh);
	// сусідні латки й дерева різняться відтінком
	ALBEDO *= mix(vec3(0.86, 0.95, 0.88), vec3(1.16, 1.04, 0.92), tone * 0.5 + 0.5);
	if (snow > 0.0){
		vec2 q = UV * 9.0; vec2 a = floor(q); vec2 b = fract(q); b = b * b * (3.0 - 2.0 * b);
		float n = mix(mix(hs(a), hs(a + vec2(1,0)), b.x), mix(hs(a + vec2(0,1)), hs(a + vec2(1,1)), b.x), b.y);
		ALBEDO = mix(ALBEDO, vec3(0.74, 0.8, 0.88), snow * smoothstep(0.42, 0.72, n * 0.6 + vh * 0.45));
	}
	ALPHA = t.a;
	ALPHA_SCISSOR_THRESHOLD = 0.4;
	if (!FRONT_FACING) NORMAL = -NORMAL;
	ROUGHNESS = 0.9; SPECULAR = 0.1;
	BACKLIGHT = t.rgb * tint.rgb * 0.45;
}
