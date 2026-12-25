shader_type spatial;
render_mode unshaded, cull_disabled, blend_add, shadows_disabled;
uniform vec4 col : source_color = vec4(0.5, 0.3, 1.0, 1.0);
void fragment(){
	vec2 p = UV * 2.0 - 1.0; float r = length(p); float a = atan(p.y, p.x);
	float s = sin(a * 3.0 + r * 9.0 - TIME * 3.0) * 0.5 + 0.5;
	float s2 = sin(a * 5.0 - r * 14.0 + TIME * 2.2) * 0.5 + 0.5;
	float m = smoothstep(1.0, 0.82, r);
	ALBEDO = col.rgb * (0.35 + s * 0.7 + s2 * 0.4) + vec3(1.0) * smoothstep(0.35, 0.0, r) * 0.6;
	ALPHA = m * 0.9;
}
