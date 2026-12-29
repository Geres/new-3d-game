shader_type spatial;
// Поверхня нових земель: усі барви з даних. Рівне вкрите ґрунтом, круте скелею, низ підсвічує рідина.
uniform sampler2D noise : repeat_enable, filter_linear_mipmap_anisotropic;
// вісім поверхонь: трава, стежка, скеля, пісок, сніг, болото, бруківка, попіл
uniform sampler2DArray det : repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2DArray bmp : repeat_enable, filter_linear_mipmap_anisotropic;
uniform vec3 low = vec3(0.1);
uniform vec3 high = vec3(0.3);
uniform vec3 path_a = vec3(0.24, 0.16, 0.095);
uniform vec3 path_b = vec3(0.40, 0.29, 0.18);
uniform vec3 rock_a = vec3(0.12);
uniform vec3 rock_b = vec3(0.34);
uniform vec3 shore = vec3(0.36, 0.30, 0.2);
uniform float shore_y = -90.0;
uniform float face = 0.0;
uniform float road = 1.0;
uniform float gloss = 0.0;
uniform float strata = 0.0;
uniform float wet = 0.0;
// жили, що світяться, і шапки на рівному верху скель: барва й сила
uniform vec4 vein = vec4(0.0);
uniform vec4 cap = vec4(0.0);
// світло від рідини знизу
uniform vec4 under = vec4(0.0);
global uniform float land_wet;
varying vec3 wp;
varying vec3 wn;
void vertex(){ wp = VERTEX; wn = NORMAL; }
void lay(float id, float w, vec2 uv, vec2 dx, vec2 dy, inout vec3 tone, inout vec3 rel){
	if (w < 0.02) return;
	tone += textureGrad(det, vec3(uv, id), dx, dy).rgb * w;
	rel += (textureGrad(bmp, vec3(uv, id), dx, dy).rgb * vec3(2.0, 2.0, 1.0) - vec3(1.0, 1.0, 0.0)) * w;
}
void fragment(){
	vec2 p = wp.xz;
	float far = length(VERTEX);
	float a = texture(noise, p * 0.012).r;
	float b = texture(noise, p * 0.07 + 0.3).r;
	float c = texture(noise, p * 0.31 + 0.7).r;
	float edge = (b - 0.5) * 0.9 + (c - 0.5) * 0.6;
	vec3 nn = normalize(wn);
	float slope = 1.0 - nn.y;
	vec3 col = mix(low, high, smoothstep(0.3, 0.72, a * 0.6 + b * 0.4)) * (0.8 + 0.4 * c);
	vec3 tint = vec3(UV, UV2.x);
	col = mix(col, tint * (0.72 + 0.56 * (b * 0.6 + c * 0.4)), UV2.y * max(smoothstep(0.25, 0.6, a * 0.5 + b * 0.5 + 0.12), smoothstep(0.75, 0.92, UV2.y)));
	// верхівки стін мають свою шапку
	col = mix(col, cap.rgb * (0.78 + 0.44 * c), cap.a * smoothstep(0.3, 0.7, COLOR.g + edge * 0.4));
	vec3 dirt = mix(path_a, path_b, b * 0.75 + a * 0.35) * (0.85 + 0.3 * smoothstep(0.3, 0.75, c));
	float w_p = smoothstep(0.35, 0.65, COLOR.r + edge * 0.5);
	col = mix(col, dirt, max(w_p, smoothstep(0.35, 0.8, COLOR.a + edge * 0.8) * 0.75));
	float w_s = smoothstep(shore_y + 0.55, shore_y - 0.35, wp.y + (b - 0.5) * 0.9);
	col = mix(col, shore * (0.75 + 0.5 * c), w_s);
	// скеля: дрібні пласти й великі темні смуги порід
	float r1 = texture(noise, vec2(p.x + p.y, wp.y * 2.2) * 0.06).r;
	float r2 = texture(noise, vec2(p.x - p.y, wp.y * 3.0) * 0.17).r;
	vec3 rock = mix(rock_a, rock_b, clamp(r1 * 0.75 + r2 * 0.5 - 0.1, 0.0, 1.0));
	float bed = sin(wp.y * 1.15 + (a - 0.5) * 7.0 + (b - 0.5) * 1.6) * 0.5 + 0.5;
	rock *= mix(1.0, 0.62 + 0.62 * smoothstep(0.25, 0.75, bed), strata);
	rock *= 0.82 + 0.36 * a;
	float w_r = smoothstep(0.2, 0.36, slope + edge * 0.09);
	col = mix(col, rock, w_r);
	// жили: тонкі звивисті лінії, що дихають
	vec2 vp = mix(p, vec2(p.x + p.y * 0.8, wp.y * 1.3), smoothstep(0.25, 0.5, slope));
	float vn = texture(noise, vp * 0.035).r;
	float vm = texture(noise, vp * 0.11 + 0.4).r;
	float line = smoothstep(0.022, 0.0, abs(vn - 0.5) + (vm - 0.5) * 0.03) * smoothstep(0.42, 0.62, a * 0.6 + vm * 0.5) * (1.0 - w_p * 0.9);
	float heat = smoothstep(0.075, 0.0, abs(vn - 0.5)) * smoothstep(0.42, 0.62, a * 0.6 + vm * 0.5) * (1.0 - w_p * 0.9);
	float ro = mix(0.95, 0.35, gloss * (0.4 + 0.6 * smoothstep(0.35, 0.7, c)));
	float near = 1.0 - smoothstep(45.0, 100.0, far);
	if (near > 0.0){
		vec3 tone = vec3(0.0);
		vec3 rel = vec3(0.0);
		vec2 dx = dFdx(p);
		vec2 dy = dFdy(p);
		float open = 1.0 - w_r;
		float way = open * w_p;
		float soft = open - way;
		lay(face, soft * (1.0 - w_s), p * 0.36, dx * 0.36, dy * 0.36, tone, rel);
		lay(3.0, soft * w_s, p * 0.34, dx * 0.34, dy * 0.34, tone, rel);
		lay(road, way, p * 0.35, dx * 0.35, dy * 0.35, tone, rel);
		if (w_r > 0.02){
			float k = clamp((abs(nn.x) - abs(nn.z)) * 4.0 + 0.5, 0.0, 1.0);
			vec2 u1 = vec2(wp.x, -wp.y) * 0.17;
			vec2 u2 = vec2(wp.z, -wp.y) * 0.17;
			lay(2.0, w_r * (1.0 - k), u1, dFdx(u1), dFdy(u1), tone, rel);
			lay(2.0, w_r * k, u2, dFdx(u2), dFdy(u2), tone, rel);
		}
		col *= mix(vec3(1.0), pow(tone / 0.42, vec3(1.25)), near);
		vec3 t = normalize(vec3(1.0, 0.0, 0.0) - nn * nn.x);
		vec3 u = cross(t, nn);
		nn = normalize(nn + (t * rel.x - u * rel.y) * near * 1.15);
		NORMAL = normalize((VIEW_MATRIX * vec4(nn, 0.0)).xyz);
		AO = mix(1.0, clamp(0.45 + rel.z * 0.9, 0.0, 1.0), near);
		AO_LIGHT_AFFECT = 0.3;
		ro = clamp(ro - (rel.z - 0.5) * 0.14, 0.05, 1.0);
	}
	if (wet > 0.5){
		float damp = smoothstep(0.42, 0.0, wp.y + (b - 0.5) * 0.35) * (1.0 - w_r * 0.4);
		col *= mix(1.0, 0.5, damp);
		ro = mix(ro, 0.4, damp * 0.7);
	}
	float pool = land_wet * smoothstep(0.42, 0.62, b * 0.7 + (1.0 - slope * 6.0) * 0.18);
	col *= 1.0 - 0.3 * land_wet;
	ro = mix(ro, 0.22, pool * 0.75);
	ALBEDO = col;
	float beat = 0.75 + 0.25 * sin(TIME * 1.1 + p.x * 0.05 + p.y * 0.03);
	vec3 glow = vein.rgb * vein.a * (line * 1.7 + heat * heat * 0.16) * beat;
	// підсвіт знизу: чим ближче до рідини, тим яскравіше
	float lift = exp(-max(wp.y + 0.15, 0.0) * 0.30);
	glow += under.rgb * under.a * lift * (0.25 + 0.75 * w_r) * (0.7 + 0.6 * r2) * col * 3.0;
	EMISSION = glow;
	ROUGHNESS = ro;
	SPECULAR = 0.15 + 0.35 * gloss;
}
