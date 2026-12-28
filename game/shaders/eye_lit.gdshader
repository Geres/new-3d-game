shader_type spatial;
// Очі чужих народів: райдужка світиться, зіниця темна.
uniform vec4 col : source_color = vec4(1.0, 0.8, 0.2, 1.0);
uniform float power = 1.0;
void fragment(){
	float r = length(UV - vec2(0.5, 0.497));
	vec3 white = mix(vec3(0.72, 0.68, 0.6), col.rgb * 0.5, 0.45);
	vec3 c = mix(white, col.rgb, smoothstep(0.2, 0.17, r));
	c = mix(c, vec3(0.01), smoothstep(0.055, 0.045, abs(UV.x - 0.5) * 1.5 + abs(UV.y - 0.497) * 0.35));
	ALBEDO = c; ROUGHNESS = 0.08; SPECULAR = 0.7;
	EMISSION = col.rgb * power * smoothstep(0.24, 0.08, r) * step(0.02, c.r + c.g + c.b);
}
