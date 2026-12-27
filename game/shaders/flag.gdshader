shader_type spatial;
render_mode cull_disabled;
// Прапорець: край біля держака нерухомий, далі тканиною біжить хвиля.
uniform sampler2D tex : source_color, filter_linear_mipmap_anisotropic, repeat_enable;
uniform vec4 col : source_color = vec4(0.72, 0.08, 0.06, 1.0);
uniform vec4 trim : source_color = vec4(0.95, 0.68, 0.22, 1.0);
uniform float amp = 0.11;
varying float hill;
void vertex(){
	float k = UV.x;
	float w = TIME * 4.2 + NODE_POSITION_WORLD.x * 1.3 + NODE_POSITION_WORLD.z * 0.9;
	float gust = 0.75 + 0.35 * sin(TIME * 0.8 + NODE_POSITION_WORLD.x);
	float a = w - k * 7.5 + UV.y * 0.9;
	hill = sin(a) * k * gust;
	VERTEX.z += (sin(a) + 0.35 * sin(a * 1.9 + 1.0)) * amp * k * gust;
	VERTEX.x -= k * k * 0.06 * (1.0 + sin(a * 0.5));
	VERTEX.y -= k * k * (0.10 - 0.04 * gust) + sin(a * 0.7) * 0.015 * k;
	NORMAL = normalize(vec3(cos(a) * 7.5 * amp * k * gust, 0.0, 1.0));
}
void fragment(){
	float edge = max(step(0.90, abs(UV.y * 2.0 - 1.0)), step(UV.x, 0.05));
	vec2 p = (UV - vec2(0.36, 0.5)) * vec2(1.35, 1.0);
	// знак присяги: ромб із промінням, той самий, що й на вишивці наметів
	float r = abs(p.x) + abs(p.y);
	float m = step(r, 0.27) * step(0.19, r) + step(r, 0.10);
	vec3 weave = texture(tex, UV * vec2(1.2, 0.8)).rgb;
	vec3 c = mix(col.rgb, trim.rgb, max(edge, m)) * (0.55 + 0.6 * weave) * (1.0 + 0.28 * hill);
	ALBEDO = c;
	NORMAL = FRONT_FACING ? NORMAL : -NORMAL;
	ROUGHNESS = 0.8;
	BACKLIGHT = col.rgb * 0.3;
	EMISSION = c * 0.10;
}
