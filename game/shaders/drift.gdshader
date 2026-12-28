shader_type spatial;
render_mode cull_disabled, diffuse_burley;
// Море хмар або попелу: повільні вали, що перетікають один в один, і м'які краї біля берега.
uniform sampler2D noise : repeat_enable, filter_linear_mipmap;
uniform sampler2D bed_tex : repeat_disable, filter_linear;
uniform float half_ = 384.0;
uniform vec3 lit = vec3(0.95, 0.96, 1.0);
uniform vec3 deep = vec3(0.6, 0.68, 0.82);
uniform float tall = 5.0;
uniform float speed = 1.0;
// 1 — хмари: світяться самі, край тане; 0 — сипкий попіл
uniform float airy = 1.0;
uniform vec4 hero = vec4(9999.0, 0.0, 9999.0, 0.0);
varying vec3 wp;
varying float up;
float heap(vec2 p, float lod){
	float t = TIME * 0.006 * speed;
	float a = textureLod(noise, p * 0.0062 + vec2(t, t * 0.4), lod).r;
	float b = textureLod(noise, p * 0.021 - vec2(t * 1.3, t * 0.5), lod).r;
	return a * 0.68 + b * 0.32;
}
float shoal(vec2 p){
	float d = 2.6 - textureLod(bed_tex, (p + half_ + 0.5) / (half_ * 2.0 + 1.0), 0.0).r * 3.4;
	return smoothstep(-0.2, 2.4, d);
}
void vertex(){
	wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	up = heap(wp.xz, 0.0);
	float k = mix(shoal(wp.xz), 1.0, airy);
	VERTEX.y += (up - 0.55) * tall * k;
	wp.y += (up - 0.55) * tall * k;
}
void fragment(){
	vec2 p = wp.xz;
	float e = mix(1.2, 3.0, airy);
	float h = heap(p, 0.0);
	vec2 g = vec2(heap(p + vec2(e, 0.0), 0.0) - h, heap(p + vec2(0.0, e), 0.0) - h) / e * tall;
	float fine = texture(noise, p * 0.09 + TIME * 0.004 * speed).r;
	// попіл тягнеться брижами впоперек вітру
	float rip = sin((p.x * 0.5 + p.y) * 2.4 + fine * 9.0 - TIME * 0.35 * speed) * 0.5 + 0.5;
	vec3 n = normalize(vec3(-g.x * 1.6, 1.0, -g.y * 1.6) + vec3((fine - 0.5) * 0.5, 0.0, (rip - 0.5) * 0.22 * (1.0 - airy)));
	NORMAL = normalize((VIEW_MATRIX * vec4(n, 0.0)).xyz);
	float crest = smoothstep(0.38, 0.68, h * 0.8 + fine * 0.2);
	vec3 c = mix(deep, lit, crest);
	ALBEDO = c * mix(0.75 + 0.3 * rip * fine, 1.0, airy);
	EMISSION = c * airy * (0.20 + 0.14 * crest);
	ROUGHNESS = 1.0;
	SPECULAR = 0.05;
	BACKLIGHT = lit * 0.3 * airy;
}
