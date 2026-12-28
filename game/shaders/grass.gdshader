shader_type spatial;
render_mode cull_disabled;
// Трава: корінь барви землі, на якій росте, хвилі вітру, героїня розсуває стебла, край видимості просто нижчає.
uniform sampler2D tex : source_color, filter_linear_mipmap_anisotropic, repeat_disable;
uniform sampler2D noise : repeat_enable, filter_linear_mipmap;
uniform float paved = 0.0;
uniform float snow = 0.0;
uniform float bog = 0.0;
uniform float sand = 0.0;
// нові землі: барви ґрунту й кінчиків стебел
uniform float wild = 0.0;
uniform vec3 low = vec3(0.1);
uniform vec3 high = vec3(0.3);
uniform vec4 tip = vec4(0.0);
uniform float reach = 46.0;
uniform vec3 hero = vec3(9999.0);
varying vec3 soil;
varying float up;
varying float gust;
varying float dry;
// та сама барва, що в ground.gdshader, без стежок і скель
vec3 land(vec2 p, vec4 tint){
	float a = textureLod(noise, p * 0.012, 0.0).r;
	float b = textureLod(noise, p * 0.07 + 0.3, 0.0).r;
	float c = textureLod(noise, p * 0.31 + 0.7, 1.0).r;
	vec3 col = mix(vec3(0.115, 0.19, 0.045), vec3(0.27, 0.31, 0.085), smoothstep(0.3, 0.72, a * 0.6 + b * 0.4));
	col *= 0.78 + 0.44 * c;
	if (wild > 0.5) col = mix(low, high, smoothstep(0.3, 0.72, a * 0.6 + b * 0.4)) * (0.8 + 0.4 * c);
	if (bog > 0.5) col = mix(col, mix(vec3(0.075, 0.115, 0.045), vec3(0.16, 0.2, 0.075), smoothstep(0.3, 0.7, b * 0.6 + c * 0.4)), 0.8);
	if (sand > 0.5) col = mix(vec3(0.38, 0.235, 0.095), vec3(0.54, 0.37, 0.175), smoothstep(0.25, 0.75, a * 0.55 + b * 0.45));
	col = mix(col, tint.rgb * (0.72 + 0.56 * (b * 0.6 + c * 0.4)), tint.a * smoothstep(0.25, 0.6, a * 0.5 + b * 0.5 + 0.12));
	if (paved > 0.5 && tint.a < 0.3) col = mix(col * vec3(0.7, 0.75, 0.8), vec3(0.15, 0.14, 0.13), 0.35);
	if (snow > 0.5){
		float warm = smoothstep(0.42, 0.66, tint.a) * smoothstep(0.1, 0.14, tint.g - tint.b);
		col = mix(mix(vec3(0.50, 0.57, 0.68), vec3(0.68, 0.72, 0.78), smoothstep(0.25, 0.7, b * 0.6 + c * 0.4)), tint.rgb * (0.65 + 0.6 * c), warm);
	}
	return col;
}
void vertex(){
	vec3 at = MODEL_MATRIX[3].xyz;
	float tall = length(MODEL_MATRIX[1].xyz);
	soil = land(at.xz, INSTANCE_CUSTOM);
	up = 1.0 - UV.y;
	dry = COLOR.b;
	float d = distance(CAMERA_POSITION_WORLD, at);
	float k = (1.0 - smoothstep(reach * 0.72, reach, d + COLOR.g * reach * 0.12)) * smoothstep(0.5, 1.3, d);
	VERTEX.y *= k;
	if (k < 0.02) VERTEX = vec3(0.0);
	vec3 w = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	// порив біжить полем і нахиляє все на своєму шляху
	gust = textureLod(noise, at.xz * 0.011 - TIME * vec2(0.03, 0.017), 0.0).r;
	float b = up * up * tall * k;
	vec2 o = vec2(0.86, 0.5) * (gust - 0.32) * 0.75 * b;
	o += vec2(sin(TIME * 2.3 + at.x * 1.7 + COLOR.g * 6.0), cos(TIME * 1.9 + at.z * 1.9)) * 0.055 * b;
	vec2 q = w.xz - hero.xz;
	float near = (1.0 - smoothstep(0.15, 0.95, length(q))) * (1.0 - smoothstep(0.4, 1.2, abs(at.y - hero.y)));
	o += normalize(q + vec2(0.001)) * near * 0.55 * up * min(tall, 1.0);
	vec3 off = vec3(o.x, -dot(o, o) * 0.5 / max(tall, 0.1) - near * up * tall * 0.35, o.y);
	mat3 m = mat3(MODEL_MATRIX);
	VERTEX += inverse(m) * off;
	NORMAL = normalize(vec3(0.0, 1.0, 0.0) + vec3(o.x, 0.0, o.y) * 0.5);
	// шістнадцять стовпчиків у карті: номер у барві копії
	float c = floor(COLOR.r * 255.0 / 16.0 + 0.5);
	UV = (vec2(mod(c, 8.0), floor(c / 8.0)) + vec2(mix(0.012, 0.988, UV.x), mix(0.01, 0.998, UV.y))) / vec2(8.0, 2.0);
}
void fragment(){
	vec4 t = texture(tex, UV);
	// дрібні копії картки не мають танути вдалині
	vec2 px = max(abs(dFdx(UV)), abs(dFdy(UV))) * vec2(2048.0, 1024.0);
	float lod = max(log2(max(px.x, px.y)), 0.0);
	ALPHA = clamp(t.a * (1.0 + lod * 0.3), 0.0, 1.0);
	ALPHA_SCISSOR_THRESHOLD = 0.42;
	float lum = dot(t.rgb, vec3(0.3, 0.55, 0.15));
	float leafy = smoothstep(0.1, 0.35, (t.g - max(t.r, t.b)) / max(t.g, 0.01));
	vec3 blade = soil * mix(vec3(1.0), vec3(0.80, 1.0, 0.72), up * (1.0 - snow) * (1.0 - wild)) * clamp(0.45 + lum * 2.9, 0.4, 1.4) * mix(0.8, 1.12, up);
	blade = mix(blade, vec3(0.30, 0.235, 0.09) * (0.5 + lum * 2.6), dry * up * 0.6);
	blade = mix(blade, tip.rgb * (0.45 + lum * 2.6), tip.a * smoothstep(0.05, 0.75, up));
	vec3 own = mix(soil * 0.8, t.rgb * 0.85, smoothstep(0.0, 0.4, up));
	vec3 col = mix(own, blade, leafy);
	col *= 1.0 + (gust - 0.45) * 0.5 * up;
	col = mix(col, vec3(0.72, 0.78, 0.86), snow * smoothstep(0.35, 0.95, up) * 0.5 * (1.0 - leafy * 0.8));
	ALBEDO = col;
	if (!FRONT_FACING) NORMAL = -NORMAL;
	ROUGHNESS = 0.85;
	SPECULAR = 0.12;
	BACKLIGHT = col * 0.35 * up;
}
