shader_type sky;
render_mode disable_fog;
// Небо: барви години, сонце з ореолом, два шари хмар, зорі й місяць.
// Хмари, сонце й місяць рухають спільні змінні: від них карта відбиттів не перемальовується щокадру.
global uniform vec4 sky_run;   // зсув нижніх хмар xy, верхніх z, блискавка w
global uniform vec4 sky_sun;   // напрям сонця й видимість диска
global uniform vec4 sky_moon;  // напрям місяця й видимість
uniform sampler2D clouds : repeat_enable, filter_linear_mipmap;
uniform vec4 top : source_color = vec4(0.16, 0.36, 0.62, 1.0);
uniform vec4 hor : source_color = vec4(0.62, 0.74, 0.82, 1.0);
uniform vec4 haze : source_color = vec4(0.66, 0.72, 0.75, 1.0);
uniform vec4 ground : source_color = vec4(0.2, 0.17, 0.15, 1.0);
uniform vec4 sun_col : source_color = vec4(1.0, 0.9, 0.75, 1.0);
uniform vec4 lit : source_color = vec4(1.0);
uniform vec4 shade : source_color = vec4(0.5, 0.56, 0.65, 1.0);
uniform float cover = 0.45;    // скільки неба під купчастими хмарами
uniform float veil = 0.4;      // перисті пасма вгорі
uniform float glow = 1.0;      // сила ореолу
uniform float murk = 9.0;      // менше число — вищий серпанок над обрієм
uniform float warm = 0.0;      // світанок і захід
uniform float night = 0.0;
uniform float rich = 1.0;      // 0 — швидка графіка

float h31(vec3 p){ p = fract(p * 0.1031); p += dot(p, p.zyx + 31.32); return fract((p.x + p.y) * p.z); }
vec3 h33(vec3 p){ p = fract(p * vec3(0.1031, 0.1030, 0.0973)); p += dot(p, p.yxz + 33.33); return fract((p.xxy + p.yxx) * p.zyx); }
vec3 stars(vec3 d){
	vec3 q = d * 74.0; vec3 c = floor(q); float r = h31(c);
	if (r < 0.9) return vec3(0.0);
	vec3 o = h33(c + 7.0);
	float e = length(q - c - 0.25 - o * 0.5);
	float big = smoothstep(0.9, 1.0, r); big *= big * big;
	float s = smoothstep(0.09 + 0.1 * big, 0.0, e) * (0.3 + 2.4 * big);
	return s * mix(vec3(0.72, 0.83, 1.0), vec3(1.0, 0.86, 0.68), step(0.7, o.x));
}
// щільність нижнього шару: великі купи, порізані клубами
float heap(vec2 p, float lod){
	float b = texture(clouds, p).r;
	float c = texture(clouds, p * 2.7 + 0.31, lod).g;
	return b * 0.74 + c * 0.26;
}
void sky(){
	vec3 d = EYEDIR;
	float y = max(d.y, 0.0);
	float mu = dot(d, sky_sun.xyz);
	// бік сонця тепліший, протилежний холодніший
	float side = dot(normalize(d.xz + 0.0001), normalize(sky_sun.xz + 0.0001)) * 0.5 + 0.5;
	vec3 low = mix(hor.rgb, mix(shade.rgb, hor.rgb, 0.35 + 0.65 * side * side), warm);
	vec3 hz = mix(haze.rgb, mix(shade.rgb, haze.rgb, 0.45 + 0.55 * side), warm);
	vec3 c = mix(low, top.rgb, 1.0 - exp(-y * mix(3.4, 2.7, warm)));
	float fogged = exp(-y * murk);
	if (AT_CUBEMAP_PASS) {
		// для світла й відбиттів досить барв без дрібниць
		c = mix(c, mix(shade.rgb, lit.rgb, 0.45), cover * 0.55 * smoothstep(0.02, 0.3, y));
		c = mix(c, hz, fogged);
		c += sun_col.rgb * pow(max(mu, 0.0), 6.0) * 0.18 * glow * sky_sun.w;
		COLOR = mix(c, ground.rgb, smoothstep(0.02, -0.25, d.y));
	} else {
		vec3 sun = sun_col.rgb * sky_sun.w;
		float m = max(mu, 0.0);
		c += sun * glow * (pow(m, 5.0) * mix(0.10, 0.34, warm) + pow(m, 48.0) * mix(0.22, 0.4, warm));
		float open = 1.0;
		if (night > 0.01) {
			vec3 st = stars(d);
			// Чумацький Шлях
			float band = dot(d, normalize(vec3(0.62, 0.45, -0.64)));
			float mw = exp(-band * band * 26.0) * (0.35 + 0.65 * texture(clouds, d.xz * 0.55 + d.y * 0.4).g);
			c += (st + vec3(0.030, 0.036, 0.058) * mw * rich) * night * smoothstep(0.02, 0.3, d.y);
			float k = dot(d, sky_moon.xyz);
			if (k > 0.9) {
				vec3 r = normalize(cross(vec3(0.0, 1.0, 0.0), sky_moon.xyz));
				vec2 u = vec2(dot(d, r), dot(d, cross(sky_moon.xyz, r))) / 0.034;
				float q = dot(u, u);
				float disc = smoothstep(1.0, 0.9, q);
				// темні моря й неповний край
				float sea = smoothstep(0.35, 0.7, texture(clouds, u * 0.055 + 0.2, 1.0).r);
				float face = smoothstep(-0.35, 0.5, dot(vec3(u, sqrt(max(1.0 - q, 0.0))), normalize(vec3(-0.75, 0.25, 0.55))));
				c = mix(c, vec3(0.95, 0.97, 1.0) * mix(1.25, 0.72, sea) * (0.04 + face), disc * sky_moon.w);
				c += vec3(0.34, 0.44, 0.66) * (pow(max(k, 0.0), 900.0) * 0.30 + pow(max(k, 0.0), 90.0) * 0.10) * sky_moon.w;
			}
		}
		vec3 toward = night > 0.5 ? sky_moon.xyz : sky_sun.xyz;
		float near = night > 0.5 ? pow(max(dot(d, sky_moon.xyz), 0.0), 24.0) * 0.8 * sky_moon.w : pow(m, 10.0) * sky_sun.w;
		if (d.y > 0.004) {
			// верхній шар: тонкі перисті пасма
			float v = texture(clouds, d.xz / (d.y + 0.22) * 0.085 + vec2(sky_run.z, sky_run.z * 0.4)).b;
			v = smoothstep(1.0 - veil * 0.8, 1.35 - veil * 0.35, v) * smoothstep(0.03, 0.3, d.y) * 0.75;
			c = mix(c, mix(lit.rgb, c, 0.25) + sun * near * 0.25, v);
			open *= 1.0 - v * 0.6;
			// нижній шар: купчасті хмари, освітлені з боку сонця
			vec2 p = d.xz / (d.y + 0.13) * 0.105 + sky_run.xy;
			float edge = 1.0 - cover;
			float n = heap(p, 0.0);
			float soft = mix(0.16, 0.34, cover);
			float a = smoothstep(edge, edge + soft, n);
			if (a > 0.0) {
				float deep = smoothstep(edge, edge + 0.55, n);
				vec2 to = normalize(toward.xz + 0.0001) * 0.028;
				float n2 = rich > 0.5 ? heap(p + to, 1.0) : n - 0.02;
				float l = clamp(0.66 + (n - n2) * 4.2 - deep * 0.8, 0.0, 1.0);
				vec3 cc = mix(shade.rgb, lit.rgb, l);
				// край проти сонця світиться наскрізь
				cc += sun * near * (1.0 - deep) * 0.55 + lit.rgb * near * (1.0 - deep) * 0.25 * night;
				a *= smoothstep(0.0, 0.13, d.y) * 0.96;
				cc = mix(cc, hz, exp(-d.y * 7.0) * 0.8);
				c = mix(c, cc, a);
				open *= 1.0 - a;
			}
			c += vec3(0.50, 0.56, 0.75) * sky_run.w * (0.25 + 0.75 * n);
		}
		// сам диск: крізь хмари лише жевріє
		float disc = smoothstep(0.99955, 0.99972, mu);
		float halo = pow(m, 700.0) * 0.55;
		c += sun * (disc * 5.0 + halo) * mix(0.05 + 0.12 * warm, 1.0, open * open) * (1.0 - fogged * 0.55) * smoothstep(-0.01, 0.015, d.y);
		vec3 hs = hz + sun * glow * pow(m, 9.0) * mix(0.2, 0.45, warm) + vec3(0.2, 0.23, 0.32) * sky_run.w;
		COLOR = mix(c, hs, d.y > 0.0 ? fogged : 1.0);
	}
}
