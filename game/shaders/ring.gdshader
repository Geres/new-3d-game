shader_type spatial;
render_mode unshaded, cull_disabled, shadows_disabled;
void fragment(){
	float d = 0.6 + 0.4 * sin(UV.x * 6.283 * 0.5 - TIME * 2.2);
	float e = smoothstep(0.0, 0.3, UV.y) * smoothstep(1.0, 0.7, UV.y);
	ALBEDO = vec3(1.0, 0.2, 0.03) * 1.5 * d;
	ALPHA = e * (0.6 + 0.4 * d);
}
