shader_type spatial;
// Звичайна поверхня зі снігом на всьому, що дивиться вгору. Замінює окремий прозорий шар: малюється за один раз.
uniform sampler2D tex : source_color, repeat_enable, filter_linear_mipmap_anisotropic, hint_default_white;
uniform sampler2D nrm : hint_normal, repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2D rough_tex : hint_default_white, repeat_enable, filter_linear_mipmap;
uniform vec4 col : source_color = vec4(1.0);
uniform float rough = 1.0;
uniform float metal = 0.0;
uniform float spec = 0.5;
uniform float bump = 0.0;
uniform float painted = 0.0;
uniform vec2 uv_s = vec2(1.0);
uniform vec2 uv_o = vec2(0.0);
varying float up;
void vertex(){
	UV = UV * uv_s + uv_o;
	up = normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz).y;
}
void fragment(){
	float k = smoothstep(0.22, 0.5, up) * 0.96;
	ALBEDO = mix(texture(tex, UV).rgb * col.rgb * (painted > 1.5 ? pow(COLOR.rgb, vec3(2.2)) : painted > 0.5 ? COLOR.rgb : vec3(1.0)), vec3(0.72, 0.77, 0.84), k);
	NORMAL_MAP = texture(nrm, UV).rgb;
	NORMAL_MAP_DEPTH = bump * (1.0 - k);
	ROUGHNESS = mix(rough * texture(rough_tex, UV).g, 0.85, k);
	METALLIC = metal * (1.0 - k);
	SPECULAR = mix(spec, 0.5, k);
}
