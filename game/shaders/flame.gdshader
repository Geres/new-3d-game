shader_type spatial;
render_mode unshaded, blend_add, cull_disabled, shadows_disabled, depth_draw_never;
// Язик полум'я: тремтить і тоншає догори.
uniform vec4 col : source_color = vec4(1.0, 0.5, 0.1, 1.0);
varying float up;
void vertex(){
	up = clamp(VERTEX.y / 0.3 + 0.5, 0.0, 1.0);
	float t = TIME * 7.0 + NODE_POSITION_WORLD.x * 5.0;
	VERTEX.xz *= 1.0 - up * 0.72;
	VERTEX.x += sin(t + up * 6.0) * 0.02 * up;
	VERTEX.z += cos(t * 1.3 + up * 5.0) * 0.02 * up;
	VERTEX.y *= 1.0 + 0.12 * sin(t * 1.7);
}
void fragment(){
	float f = pow(clamp(abs(dot(NORMAL, VIEW)), 0.0, 1.0), 1.3);
	ALBEDO = col.rgb * 1.6;
	ALPHA = f * (1.0 - up * 0.5) * 0.85;
}
