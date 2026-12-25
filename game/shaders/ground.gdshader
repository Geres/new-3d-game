shader_type spatial;
uniform sampler2D noise : repeat_enable, filter_linear_mipmap_anisotropic;
uniform float paved = 0.0;
uniform float snow = 0.0;
varying vec3 wp;
vec2 h2(vec2 p){ return fract(sin(vec2(dot(p, vec2(127.1, 311.7)), dot(p, vec2(269.5, 183.3)))) * 43758.5453); }
vec3 cobble(vec2 p){
	vec2 i = floor(p); vec2 f = fract(p); float d1 = 9.0; float d2 = 9.0; float id = 0.0;
	for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++){
		vec2 g = vec2(float(x), float(y)); vec2 o = h2(i + g) * 0.55 + 0.22; float d = length(g + o - f);
		if (d < d1){ d2 = d1; d1 = d; id = h2(i + g + 3.0).x; } else if (d < d2) d2 = d; }
	return vec3(d2 - d1, id, d1);
}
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
	if (paved > 0.5){
		vec3 k = cobble(p * 2.5); float gap = smoothstep(0.04, 0.17, k.x);
		vec3 st = mix(vec3(0.2, 0.215, 0.24), vec3(0.37, 0.375, 0.39), k.y) * (0.8 + 0.4 * c) * (1.0 - 0.25 * k.z);
		dirt = mix(vec3(0.07, 0.075, 0.075), st, gap);
		col = mix(col * vec3(0.7, 0.75, 0.8), vec3(0.15, 0.14, 0.13), 0.35);
	}
	col = mix(col, mix(dirt, ashc, COLOR.g * 0.8), smoothstep(0.35, 0.65, COLOR.r + edge * 0.5));
	col = mix(col, vec3(0.36, 0.30, 0.2) * (0.75 + 0.5 * c), smoothstep(0.45, 0.8, COLOR.b + edge * 0.35));
	float slope = 1.0 - normalize(wn).y;
	col = mix(col, rock, smoothstep(0.17, 0.3, slope + edge * 0.09));
	float ember = smoothstep(0.9, 1.0, COLOR.g) * smoothstep(0.035, 0.0, abs(texture(noise, p * 0.11).r - 0.5)) * smoothstep(0.55, 0.7, a + c * 0.25);
	float ro = 0.95;
	if (snow > 0.5){
		vec3 sn = mix(vec3(0.50, 0.57, 0.68), vec3(0.68, 0.72, 0.78), smoothstep(0.25, 0.7, b * 0.6 + c * 0.4));
		vec3 pathc = mix(vec3(0.34, 0.33, 0.34), vec3(0.5, 0.52, 0.56), smoothstep(0.35, 0.7, c));
		vec3 icec = mix(vec3(0.16, 0.32, 0.44), vec3(0.42, 0.62, 0.74), a * 0.6 + b * 0.4);
		icec = mix(icec, vec3(0.85, 0.93, 0.98), smoothstep(0.02, 0.0, abs(texture(noise, p * 0.05).r - 0.5)) * 0.8);
		float ice = smoothstep(0.45, 0.6, COLOR.b + edge * 0.25);
		sn = mix(sn, pathc, smoothstep(0.35, 0.65, COLOR.r + edge * 0.5));
		sn = mix(sn, icec, ice);
		col = mix(sn, rock * vec3(0.95, 1.0, 1.1), smoothstep(0.24, 0.42, slope + edge * 0.12));
		ro = mix(0.85, 0.12, ice);
	}
	ALBEDO = col;
	EMISSION = vec3(1.0, 0.25, 0.03) * ember * 1.6 * (0.7 + 0.3 * sin(TIME * 1.3 + p.x));
	ROUGHNESS = ro;
	SPECULAR = 0.15;
}
