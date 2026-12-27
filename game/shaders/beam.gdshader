shader_type spatial;
render_mode unshaded, cull_disabled, shadows_disabled, blend_add, depth_draw_never, fog_disabled;
// Стовп світла над ціллю завдання: видно здалеку, зблизька тане.
uniform vec4 col : source_color = vec4(1.0, 0.8, 0.3, 1.0);
varying float far_;
void vertex(){
	far_ = distance(CAMERA_POSITION_WORLD.xz, NODE_POSITION_WORLD.xz);
}
void fragment(){
	float side = abs(dot(normalize(NORMAL), normalize(VIEW)));
	float core = pow(side, 3.0);
	float up = pow(1.0 - (1.0 - UV.y), 1.6);
	float run = 0.75 + 0.25 * sin(UV.y * 34.0 + TIME * 2.6);
	ALBEDO = col.rgb * (0.7 + 0.5 * core);
	ALPHA = core * up * run * 0.62 * smoothstep(3.5, 11.0, far_);
}
