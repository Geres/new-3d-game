shader_type spatial;
uniform sampler2D noise : repeat_enable, filter_linear_mipmap_anisotropic;
varying vec3 wp;
varying vec3 wn;
void vertex(){ wp = VERTEX; wn = NORMAL; }
void fragment(){
	vec2 p = wp.xz;
	float a = texture(noise, p * 0.012).r;
	float b = texture(noise, p * 0.07 + 0.3).r;
	float c = texture(noise, p * 0.31 + 0.7).r;
	vec3 grass = mix(vec3(0.115, 0.19, 0.045), vec3(0.27, 0.31, 0.085), smoothstep(0.3, 0.72, a * 0.6 + b * 0.4));
	grass *= 0.78 + 0.44 * c;
	vec3 dirt = mix(vec3(0.24, 0.16, 0.095), vec3(0.40, 0.29, 0.18), b * 0.75 + a * 0.35);
	dirt *= 0.85 + 0.3 * smoothstep(0.3, 0.75, c);
	float r1 = texture(noise, vec2(p.x + p.y, wp.y * 2.2) * 0.06).r;
	float r2 = texture(noise, vec2(p.x - p.y, wp.y * 3.0) * 0.17).r;
	vec3 rock = mix(vec3(0.12, 0.12, 0.13), vec3(0.34, 0.325, 0.31), r1 * 0.6 + r2 * 0.4);
	vec3 ashc = mix(vec3(0.085, 0.08, 0.085), vec3(0.25, 0.235, 0.23), b * 0.5 + c * 0.5);
	float edge = (b - 0.5) * 0.9 + (c - 0.5) * 0.6;
	vec3 col = grass;
	col = mix(col, dirt * 0.95, smoothstep(0.35, 0.75, COLOR.a + edge * 0.8));
	col = mix(col, ashc, smoothstep(0.3, 0.62, COLOR.g + edge * 0.6));
	col = mix(col, mix(dirt, ashc, COLOR.g * 0.8), smoothstep(0.35, 0.65, COLOR.r + edge * 0.5));
	col = mix(col, vec3(0.36, 0.30, 0.2) * (0.75 + 0.5 * c), smoothstep(0.45, 0.8, COLOR.b + edge * 0.35));
	float slope = 1.0 - normalize(wn).y;
	col = mix(col, rock, smoothstep(0.17, 0.3, slope + edge * 0.09));
	float ember = smoothstep(0.9, 1.0, COLOR.g) * smoothstep(0.035, 0.0, abs(texture(noise, p * 0.11).r - 0.5)) * smoothstep(0.55, 0.7, a + c * 0.25);
	ALBEDO = col;
	EMISSION = vec3(1.0, 0.25, 0.03) * ember * 1.6 * (0.7 + 0.3 * sin(TIME * 1.3 + p.x));
	ROUGHNESS = 0.95;
	SPECULAR = 0.15;
}
