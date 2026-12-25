shader_type spatial;
render_mode blend_mix, depth_draw_never, shadows_disabled;
varying vec3 wn;
void vertex(){ wn = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz); }
void fragment(){
	float k = smoothstep(0.22, 0.5, normalize(wn).y);
	if (k < 0.01) discard;
	ALBEDO = vec3(0.72, 0.77, 0.84); ROUGHNESS = 0.85; ALPHA = k * 0.96;
}
