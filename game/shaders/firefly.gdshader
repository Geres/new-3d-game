shader_type spatial;
render_mode unshaded, cull_disabled, shadows_disabled, blend_add, depth_draw_never, fog_disabled, skip_vertex_transform;
// Світлячки: пливуть, спалахують і гаснуть.
uniform float up = 1.0;
varying float on_;
varying vec3 hue;
void vertex(){
	float h = INSTANCE_CUSTOM.x;
	float t = TIME * (0.35 + 0.3 * INSTANCE_CUSTOM.y);
	vec3 w = MODEL_MATRIX[3].xyz + vec3(sin(t + h * 40.0) * 1.3 + sin(t * 2.7 + h * 9.0) * 0.3, sin(t * 1.6 + h * 25.0) * 0.45, cos(t * 0.9 + h * 70.0) * 1.3);
	vec3 v = (VIEW_MATRIX * vec4(w, 1.0)).xyz;
	float d = length(v);
	on_ = pow(max(sin(TIME * (0.9 + INSTANCE_CUSTOM.y * 0.9) + h * 60.0), 0.0), 1.6) * smoothstep(32.0, 20.0, d) * smoothstep(0.8, 2.2, d) * up;
	hue = mix(vec3(0.62, 1.0, 0.2), vec3(1.0, 0.86, 0.28), INSTANCE_CUSTOM.z);
	v.xy += (UV - 0.5) * (0.26 + d * 0.004) * step(0.01, on_);
	VERTEX = v;
	NORMAL = vec3(0.0, 0.0, 1.0);
}
void fragment(){
	float r = length(UV * 2.0 - 1.0);
	float k = pow(max(1.0 - r, 0.0), 3.0) * 0.5 + smoothstep(0.17, 0.06, r) * 2.0;
	ALBEDO = hue * k * on_;
	ALPHA = 1.0;
}
