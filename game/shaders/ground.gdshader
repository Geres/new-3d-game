shader_type spatial;
uniform sampler2D noise : repeat_enable, filter_linear_mipmap_anisotropic;
// вісім поверхонь: трава, стежка, скеля, пісок, сніг, болото, бруківка, попіл
uniform sampler2DArray det : repeat_enable, filter_linear_mipmap_anisotropic;
uniform sampler2DArray bmp : repeat_enable, filter_linear_mipmap_anisotropic;
uniform float paved = 0.0;
uniform float snow = 0.0;
uniform float bog = 0.0;
uniform float sand = 0.0;
// земля з річкою чи калюжами: берег темний від води
uniform float wet = 0.0;
global uniform float land_wet;
varying vec3 wp;
varying vec3 wn;
void vertex(){ wp = VERTEX; wn = NORMAL; }
// накопичує рельєф і соковитість поверхні; `w` — скільки її тут видно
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
	vec3 grass = mix(vec3(0.115, 0.19, 0.045), vec3(0.27, 0.31, 0.085), smoothstep(0.3, 0.72, a * 0.6 + b * 0.4));
	grass *= 0.78 + 0.44 * c;
	vec3 dirt = mix(vec3(0.24, 0.16, 0.095), vec3(0.40, 0.29, 0.18), b * 0.75 + a * 0.35);
	dirt *= 0.85 + 0.3 * smoothstep(0.3, 0.75, c);
	float r1 = texture(noise, vec2(p.x + p.y, wp.y * 2.2) * 0.06).r;
	float r2 = texture(noise, vec2(p.x - p.y, wp.y * 3.0) * 0.17).r;
	vec3 rock = mix(vec3(0.12, 0.12, 0.13), vec3(0.34, 0.325, 0.31), r1 * 0.6 + r2 * 0.4);
	// пласти порід, мох і мул: кручі кожної землі мають своє обличчя
	float bed = sin(wp.y * 1.15 + (a - 0.5) * (7.0 - 4.5 * sand) + (b - 0.5) * 1.6) * 0.5 + 0.5;
	rock *= mix(1.0, 0.6 + 0.66 * smoothstep(0.25, 0.75, bed), clamp(0.34 + snow * 0.2 + sand * 0.5 - paved, 0.0, 1.0)) * (0.8 + 0.4 * a);
	if (bog > 0.5) rock = mix(mix(vec3(0.055, 0.05, 0.032), vec3(0.17, 0.15, 0.09), r1 * 0.7 + r2 * 0.4), vec3(0.075, 0.12, 0.035), smoothstep(0.42, 0.62, b * 0.6 + r2 * 0.4));
	else if (snow + sand + paved < 0.5) rock = mix(rock * vec3(0.96, 0.93, 0.86), vec3(0.12, 0.17, 0.055), 0.82 * smoothstep(0.45, 0.62, b * 0.55 + a * 0.45));
	if (paved > 0.5) rock = mix(vec3(0.13, 0.135, 0.155), vec3(0.31, 0.315, 0.34), r1 * 0.6 + r2 * 0.4) * (0.78 + 0.44 * a);
	vec3 ashc = mix(vec3(0.085, 0.08, 0.085), vec3(0.25, 0.235, 0.23), b * 0.5 + c * 0.5);
	float edge = (b - 0.5) * 0.9 + (c - 0.5) * 0.6;
	vec3 col = grass;
	float w_d = smoothstep(0.35, 0.75, COLOR.a + edge * 0.8);
	float w_a = smoothstep(0.3, 0.62, COLOR.g + edge * 0.6);
	col = mix(col, dirt * 0.95, w_d);
	col = mix(col, ashc, w_a);
	if (bog > 0.5){
		col = mix(col, mix(vec3(0.075, 0.115, 0.045), vec3(0.16, 0.2, 0.075), smoothstep(0.3, 0.7, b * 0.6 + c * 0.4)), 0.8);
		dirt = mix(vec3(0.12, 0.1, 0.065), vec3(0.25, 0.2, 0.13), b * 0.7 + c * 0.3);
	}
	if (sand > 0.5){
		float rip = sin((p.x * 0.55 + p.y) * 5.2 + b * 9.0 + c * 2.0) * 0.5 + 0.5;
		vec3 sn = mix(vec3(0.38, 0.235, 0.095), vec3(0.54, 0.37, 0.175), smoothstep(0.25, 0.75, a * 0.55 + b * 0.45));
		col = sn * (0.9 + 0.12 * rip) * (0.93 + 0.14 * c);
		dirt = mix(vec3(0.36, 0.25, 0.14), vec3(0.5, 0.38, 0.23), b * 0.7 + c * 0.3);
		rock = mix(vec3(0.24, 0.115, 0.062), vec3(0.53, 0.32, 0.18), r1 * 0.6 + r2 * 0.4) * (0.6 + 0.62 * smoothstep(0.25, 0.75, bed)) * (0.8 + 0.4 * a);
	}
	vec3 tint = vec3(UV, UV2.x);
	col = mix(col, tint * (0.72 + 0.56 * (b * 0.6 + c * 0.4)), UV2.y * smoothstep(0.25, 0.6, a * 0.5 + b * 0.5 + 0.12));
	if (paved > 0.5 && UV2.y < 0.3){
		dirt = mix(vec3(0.19, 0.2, 0.22), vec3(0.33, 0.335, 0.35), b * 0.6 + c * 0.4);
		col = mix(col * vec3(0.7, 0.75, 0.8), vec3(0.15, 0.14, 0.13), 0.35);
	}
	float w_p = smoothstep(0.35, 0.65, COLOR.r + edge * 0.5);
	col = mix(col, mix(dirt, ashc, COLOR.g * 0.8), w_p);
	col = mix(col, mix(vec3(0.36, 0.30, 0.2), vec3(0.085, 0.075, 0.05), bog) * (0.75 + 0.5 * c), smoothstep(0.45, 0.8, COLOR.b + edge * 0.35));
	float slope = 1.0 - normalize(wn).y;
	float w_r = smoothstep(0.17 + 0.12 * sand, 0.3 + 0.14 * sand, slope + edge * 0.09);
	col = mix(col, rock, w_r);
	float ember = smoothstep(0.9, 1.0, COLOR.g) * smoothstep(0.035, 0.0, abs(texture(noise, p * 0.11).r - 0.5)) * smoothstep(0.55, 0.7, a + c * 0.25);
	float ro = 0.95;
	float w_ice = 0.0;
	float w_warm = 0.0;
	if (snow > 0.5){
		vec3 sn = mix(vec3(0.50, 0.57, 0.68), vec3(0.68, 0.72, 0.78), smoothstep(0.25, 0.7, b * 0.6 + c * 0.4));
		vec3 pathc = mix(vec3(0.34, 0.33, 0.34), vec3(0.5, 0.52, 0.56), smoothstep(0.35, 0.7, c));
		vec3 icec = mix(vec3(0.16, 0.32, 0.44), vec3(0.42, 0.62, 0.74), a * 0.6 + b * 0.4);
		icec = mix(icec, vec3(0.85, 0.93, 0.98), smoothstep(0.02, 0.0, abs(texture(noise, p * 0.05).r - 0.5)) * 0.8);
		float ice = smoothstep(0.45, 0.6, COLOR.b + edge * 0.25);
		// у теплій долині сніг розтав
		float warm = smoothstep(0.42, 0.66, UV2.y) * smoothstep(0.1, 0.14, tint.g - tint.b);
		sn = mix(sn, tint * (0.8 + 0.5 * c) + 0.14, UV2.y * 0.62 * (1.0 - warm) * smoothstep(0.42, 0.62, b * 0.7 + c * 0.3 + UV2.y * 0.12));
		sn = mix(sn, tint * (0.65 + 0.6 * c), warm * smoothstep(0.24, 0.36, b * 0.7 + c * 0.3 + warm * 0.05));
		sn = mix(sn, pathc, smoothstep(0.35, 0.65, COLOR.r + edge * 0.5));
		sn = mix(sn, icec, ice);
		w_r = smoothstep(0.26, 0.40, slope + edge * 0.2);
		w_ice = ice;
		w_warm = warm;
		// сніг тримається на пластах, а в крижаних краях по скелі застигли водоспади
		float ledge = smoothstep(0.52, 0.7, bed * 0.55 + c * 0.35 + b * 0.25) * smoothstep(0.75, 0.45, slope);
		float frozen = smoothstep(0.12, 0.2, tint.b - tint.r) * smoothstep(0.25, 0.5, UV2.y);
		float fall = frozen * smoothstep(0.42, 0.6, texture(noise, vec2((p.x + p.y) * 0.09, wp.y * 0.012)).r + b * 0.12);
		vec3 cliff = mix(rock * vec3(0.9, 0.98, 1.12), sn, ledge * 0.85);
		cliff = mix(cliff, mix(vec3(0.17, 0.36, 0.5), vec3(0.6, 0.8, 0.9), r2), fall * 0.9);
		col = mix(sn, cliff, w_r);
		ro = mix(mix(0.85, 0.12, ice), 0.16, fall * w_r);
	}
	if (bog > 0.5) ro = mix(0.92, 0.35, smoothstep(0.45, 0.8, COLOR.b + edge * 0.35));
	if (wet > 0.5){
		float damp = smoothstep(0.42, 0.0, wp.y + (b - 0.5) * 0.35) * (1.0 - w_r * 0.4);
		col *= mix(1.0, 0.5, damp);
		ro = mix(ro, 0.5, damp * 0.7);
	}
	// зблизька видно травинки, камінці й тріщини; вдалині лишається сама барва
	float near = 1.0 - smoothstep(38.0, 85.0, far);
	vec3 nn = normalize(wn);
	if (near > 0.0){
		vec3 tone = vec3(0.0);
		vec3 rel = vec3(0.0);
		// легке викривлення ховає повтори
		vec2 q = p;
		vec2 dx = dFdx(p);
		vec2 dy = dFdy(p);
		float open = 1.0 - w_r;
		float road = open * w_p;
		float soft = open - road;
		float bare = soft * max(w_d, w_a * 0.0) * (1.0 - snow);
		float burnt = (soft - bare) * w_a * (1.0 - snow);
		float base = soft - bare - burnt;
		float green = snow > 0.5 ? w_warm * 0.8 : 1.0;
		lay(sand > 0.5 ? 3.0 : bog > 0.5 ? 5.0 : 0.0, base * green, q * 0.42, dx * 0.42, dy * 0.42, tone, rel);
		lay(4.0, base * (1.0 - green) * (1.0 - w_ice), q * 0.24, dx * 0.24, dy * 0.24, tone, rel);
		tone += vec3(0.42) * base * (1.0 - green) * w_ice;
		lay(1.0, bare + (paved > 0.5 ? 0.0 : road), q * 0.34, dx * 0.34, dy * 0.34, tone, rel);
		lay(6.0, paved > 0.5 ? road : 0.0, p * 0.36, dx * 0.36, dy * 0.36, tone, rel);
		lay(7.0, burnt, q * 0.3, dx * 0.3, dy * 0.3, tone, rel);
		if (w_r > 0.02){
			// скеля малюється з двох боків, щоб не тягнулась на кручах
			float k = clamp((abs(nn.x) - abs(nn.z)) * 4.0 + 0.5, 0.0, 1.0);
			vec2 u1 = vec2(wp.x, -wp.y) * 0.2;
			vec2 u2 = vec2(wp.z, -wp.y) * 0.2;
			float face = paved > 0.5 ? 6.0 : 2.0;
			lay(face, w_r * (1.0 - k), u1, dFdx(u1), dFdy(u1), tone, rel);
			lay(face, w_r * k, u2, dFdx(u2), dFdy(u2), tone, rel);
		}
		col *= mix(vec3(1.0), pow(tone / 0.42, vec3(1.25)), near);
		vec3 t = normalize(vec3(1.0, 0.0, 0.0) - nn * nn.x);
		vec3 u = cross(t, nn);
		nn = normalize(nn + (t * rel.x - u * rel.y) * near * 1.15);
		NORMAL = normalize((VIEW_MATRIX * vec4(nn, 0.0)).xyz);
		AO = mix(1.0, clamp(0.45 + rel.z * 0.9, 0.0, 1.0), near);
		AO_LIGHT_AFFECT = 0.3;
		ro = clamp(ro - (rel.z - 0.5) * 0.10 - (paved > 0.5 ? road * 0.25 * rel.z : 0.0), 0.05, 1.0);
	}
	// під дощем земля темніша, у западинах блищить
	float pool = land_wet * smoothstep(0.42, 0.62, b * 0.7 + (1.0 - slope * 6.0) * 0.18);
	col *= 1.0 - 0.3 * land_wet;
	ro = mix(ro, 0.22, pool * 0.75);
	ALBEDO = col;
	EMISSION = vec3(1.0, 0.25, 0.03) * ember * 1.6 * (0.7 + 0.3 * sin(TIME * 1.3 + p.x));
	ROUGHNESS = ro;
	SPECULAR = 0.15;
}
