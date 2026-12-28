// Вода, спільна для повної та легкої: брижі двома шарами, барва за глибиною, мереживо піни, кола довкола героїні.
uniform sampler2D noise : repeat_enable, filter_linear_mipmap;
uniform sampler2D wave : repeat_enable, filter_linear_mipmap_anisotropic;
// глибина дна по всій землі: 0 — на 2.6 нижче води, 1 — на 0.8 вище
uniform sampler2D bed_tex : repeat_disable, filter_linear;
uniform float bog = 0.0;
// половина сторони землі
uniform float half_ = 512.0;
// героїня: де стоїть і наскільки глибоко ввійшла
uniform vec4 hero = vec4(9999.0, 0.0, 9999.0, 0.0);
varying vec3 wp;
void vertex(){ wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz; }

float water_depth(vec2 p){ return 2.6 - texture(bed_tex, (p + half_ + 0.5) / (half_ * 2.0 + 1.0)).r * 3.4; }

// нахил поверхні; `calm` 0..1 гасить брижі вдалині, де вони лише миготіли б
vec2 ripples(vec2 p, float calm, out float crest){
	float still = 1.0 - bog * 0.7;
	vec2 fl = vec2(TIME * 0.055, TIME * 0.02) * still;
	vec3 a = texture(wave, p * 0.085 + fl).rgb;
	vec3 b = texture(wave, p.yx * 0.23 - fl * 1.7).rgb;
	vec2 r = (a.rg * 2.0 - 1.0) * 0.75 + (b.gr * 2.0 - 1.0) * 0.55 * calm;
	crest = a.b * b.b;
	// великі пологі хвилі, щоб вода не стояла дзеркалом
	float n = texture(noise, p * 0.02 + fl * 0.4).r;
	r *= mix(0.45, 1.25, smoothstep(0.3, 0.7, n)) * mix(0.5, 1.0, calm) * (1.0 - bog * 0.6);
	return r;
}
// кола від кроків: нахил і гребінь
vec3 rings(vec2 p){
	vec2 q = p - hero.xz;
	float d = length(q);
	float w = hero.w * exp(-d * 1.7) * smoothstep(0.1, 0.4, d);
	float s = d * 13.0 - TIME * 6.0;
	return vec3(normalize(q + vec2(0.0001)) * cos(s) * w * 1.3, smoothstep(0.75, 1.0, sin(s)) * w);
}
// піна: дві хвильки, що набігають на берег, і тонка облямівка
float shore_foam(vec2 p, float d, float crest){
	float n = texture(noise, p * 0.05 + TIME * 0.01).r;
	float lace = texture(wave, p * 0.33 + vec2(TIME * 0.02, -TIME * 0.015)).b;
	float edge = smoothstep(0.16, 0.0, d + (n - 0.5) * 0.14);
	float t = d * 5.2 + TIME * 0.55 + n * 5.0;
	float band = pow(1.0 - abs(fract(t) * 2.0 - 1.0), 5.0) * smoothstep(0.75, 0.12, d) * smoothstep(0.0, 0.08, d);
	return clamp((edge * 0.75 + band * 0.7) * smoothstep(0.06, 0.45, lace + edge * 0.3) , 0.0, 1.0);
}
vec3 water_tone(float d){
	vec3 shallow = mix(vec3(0.075, 0.185, 0.155), vec3(0.075, 0.08, 0.032), bog);
	vec3 deep = mix(vec3(0.010, 0.050, 0.070), vec3(0.018, 0.024, 0.013), bog);
	return mix(deep, shallow, exp(-max(d, 0.0) * 1.1));
}
// ряска на болоті
float duckweed(vec2 p, float d){
	float n = texture(noise, p * 0.045).r * 0.68 + texture(noise, p * 0.37).r * 0.32;
	return bog * smoothstep(0.545, 0.575, n + smoothstep(0.5, 0.0, d) * 0.05);
}
