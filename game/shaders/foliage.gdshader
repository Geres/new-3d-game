shader_type spatial;
render_mode cull_disabled, depth_prepass_alpha;
uniform sampler2D tex : source_color, filter_linear_mipmap_anisotropic;
uniform vec4 tint : source_color = vec4(1.0);
uniform float sway = 0.12;
uniform float height = 7.0;
uniform float flat_n = 0.0;
varying float vh;
void vertex(){
	vec3 w = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	vh = clamp(VERTEX.y / height, 0.0, 1.0);
	float k = vh * vh * sway;
	vec3 o = vec3(sin(TIME * 1.3 + w.x * 0.35 + w.z * 0.2), 0.0, cos(TIME * 1.1 + w.z * 0.4)) * k;
	o += vec3(sin(TIME * 4.1 + w.x * 2.0 + w.y), sin(TIME * 3.3 + w.z * 2.0), 0.0) * k * 0.18;
	VERTEX += (vec4(o, 0.0) * MODEL_MATRIX).xyz / max(dot(MODEL_MATRIX[0].xyz, MODEL_MATRIX[0].xyz), 0.01);
	NORMAL = mix(NORMAL, vec3(0.0, 1.0, 0.0), flat_n);
}
void fragment(){
	vec4 t = texture(tex, UV);
	ALBEDO = t.rgb * tint.rgb * COLOR.rgb * mix(0.62, 1.05, vh);
	ALPHA = t.a;
	ALPHA_SCISSOR_THRESHOLD = 0.4;
	if (!FRONT_FACING) NORMAL = -NORMAL;
	ROUGHNESS = 0.9; SPECULAR = 0.1;
	BACKLIGHT = t.rgb * tint.rgb * 0.45;
}
