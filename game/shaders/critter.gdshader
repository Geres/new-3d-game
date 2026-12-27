shader_type spatial;
render_mode cull_disabled, diffuse_burley, specular_disabled;
// Дрібне живе, все рухає відеокарта. INSTANCE_CUSTOM: випадкове число, зліт 0..1, рід, відтінок.
// mode 1 метелики й бджоли, 2 листя, 3 птахи.
uniform int mode = 1;
uniform float up = 1.0;
uniform float day = 1.0;
varying vec4 my;
varying float seen;
varying vec3 at;

vec3 path(float t, float h){
	return vec3(sin(t * 0.83 + h * 40.0) * 1.1 + sin(t * 2.1 + h * 9.0) * 0.35, sin(t * 1.7 + h * 21.0) * 0.22 + 0.12 * sin(t * 4.3 + h), cos(t * 0.71 + h * 63.0) * 1.1 + cos(t * 1.9 + h * 5.0) * 0.35);
}
mat3 heading(vec3 d){
	vec3 f = normalize(vec3(d.x, d.y * 0.4, d.z) + vec3(0.0001, 0.0, 0.0));
	vec3 s = normalize(cross(vec3(0.0, 1.0, 0.0), f));
	return mat3(s, cross(f, s), f);
}
void vertex(){
	my = INSTANCE_CUSTOM;
	at = VERTEX;
	float h = my.x;
	vec3 o = MODEL_MATRIX[3].xyz;
	vec3 v = VERTEX;
	seen = 1.0;
	if (mode == 1) {
		float bee = my.z;
		float t = TIME * mix(0.75, 1.7, bee) + h * 90.0;
		float a = sin(TIME * mix(13.0, 70.0, bee) + h * 50.0) * mix(1.05, 0.5, bee) + 0.25;
		v.y += abs(v.x) * sin(a);
		v.x *= cos(a);
		v *= mix(1.0, 0.36, bee);
		vec3 p = path(t, h);
		v = heading(path(t + 0.08, h) - p) * v + p;
	} else if (mode == 2) {
		float t = fract(TIME * 0.115 + h);
		float k = smoothstep(0.0, 0.86, t);
		float wob = TIME * 1.9 + h * 70.0;
		float air = 1.0 - smoothstep(0.84, 0.88, t);
		float rx = (0.75 + sin(wob * 1.3) * 0.9) * air;
		float ry = h * 60.0 + wob * 0.7 * air;
		v.yz = mat2(vec2(cos(rx), sin(rx)), vec2(-sin(rx), cos(rx))) * v.yz;
		v.xz = mat2(vec2(cos(ry), sin(ry)), vec2(-sin(ry), cos(ry))) * v.xz;
		v *= smoothstep(0.0, 0.05, t) * (1.0 - smoothstep(0.94, 1.0, t));
		v += vec3(sin(wob * 0.8) * 0.35 * air + k * 0.9 - 0.9, mix(my.y * 6.0, 0.04, k), cos(wob * 0.62) * 0.3 * air);
	} else {
		float fly = my.y;
		// складені крила лягають уздовж тулуба
		float w = max(abs(v.x) - 0.09, 0.0);
		float side = sign(v.x);
		float a = sin(TIME * (my.z > 1.5 ? 4.2 : my.z > 0.5 ? 26.0 : 6.5) + h * 40.0 - w * 1.6);
		if (my.z < 0.5) a *= smoothstep(-0.35, 0.35, sin(TIME * 0.6 + h * 30.0));
		vec3 open = v + vec3(0.0, w * a * 0.85 + w * 0.12, -w * 0.1);
		vec3 shut = v;
		if (w > 0.0) shut = vec3(side * (0.13 - w * 0.06), 0.06 - w * 0.08, v.z * 0.5 - w * 0.55 + 0.05);
		v = mix(shut, open, fly);
		// на землі: стоїть, задерши груди, клює й підстрибує
		float stand = (1.0 - fly) * 0.55;
		v.yz = mat2(vec2(cos(stand), sin(stand)), vec2(-sin(stand), cos(stand))) * v.yz;
		v = v * vec3(1.0, 1.0 + 0.35 * (1.0 - fly), 1.0) + vec3(0.0, 0.34 * (1.0 - fly), 0.0);
		float busy = (1.0 - fly) * step(0.0, sin(TIME * 0.9 + h * 50.0));
		float dip = busy * max(sin(TIME * 9.0 + h * 20.0), 0.0) * 0.95;
		v.yz = mat2(vec2(cos(dip), -sin(dip)), vec2(sin(dip), cos(dip))) * v.yz;
		v.y += (1.0 - fly) * (1.0 - step(0.0, sin(TIME * 0.9 + h * 50.0))) * abs(sin(TIME * 7.0 + h * 9.0)) * step(0.4, fract(TIME * 0.4 + h * 7.0)) * 0.3;
	}
	VERTEX = v;
	float d = distance((MODEL_MATRIX * vec4(v, 1.0)).xyz, CAMERA_POSITION_WORLD);
	if (mode < 3) {
		seen = smoothstep(30.0, 20.0, d) * up;
		VERTEX = mix(vec3(0.0, -4000.0, 0.0), VERTEX, step(0.02, seen));
		NORMAL = vec3(0.0, 1.0, 0.0);
	}
}
void fragment(){
	vec3 c = vec3(0.5);
	if (mode == 1) {
		vec2 q = vec2(abs(UV.x - 0.5) * 2.0, UV.y);
		if (my.z > 0.5) {
			float body = length((vec2(q.x, UV.y - 0.5)) * vec2(3.4, 2.1));
			float wing = length((q - vec2(0.55, 0.42)) * vec2(2.2, 4.6));
			if (body > 1.0 && wing > 1.0) discard;
			c = body < 1.0 ? mix(vec3(0.06, 0.04, 0.02), vec3(0.95, 0.6, 0.08), step(0.0, sin(UV.y * 34.0))) : vec3(0.75, 0.8, 0.85);
		} else {
			// верхнє й нижнє крило
			float a = length((q - vec2(0.56, 0.3)) * mat2(vec2(1.0, 0.45), vec2(-0.45, 1.0)) * vec2(2.0, 3.4));
			float b = length((q - vec2(0.42, 0.72)) * vec2(2.7, 3.7));
			float body = length(vec2(q.x * 13.0, (UV.y - 0.5) * 2.6));
			float m = min(a, b);
			if (m > 1.0 && body > 1.0) discard;
			vec3 hue = my.w < 0.34 ? vec3(0.93, 0.92, 0.82) : my.w < 0.6 ? vec3(0.96, 0.78, 0.16) : my.w < 0.82 ? vec3(0.9, 0.36, 0.08) : vec3(0.25, 0.48, 0.9);
			c = mix(hue, vec3(0.07, 0.05, 0.05), smoothstep(0.72, 0.9, m) * step(0.34, my.w));
			c = mix(c, vec3(0.05), step(body, 1.0));
		}
	} else if (mode == 2) {
		vec2 q = (UV - 0.5) * 2.0;
		float w = 0.62 * (1.0 - q.y * q.y) * (1.0 - 0.3 * q.y);
		if (abs(q.x) > w) discard;
		c = my.w < 0.4 ? vec3(0.78, 0.5, 0.1) : my.w < 0.7 ? vec3(0.75, 0.29, 0.07) : my.w < 0.9 ? vec3(0.5, 0.13, 0.05) : vec3(0.52, 0.52, 0.14);
		c *= 1.0 - 0.35 * smoothstep(0.07, 0.0, abs(q.x));
	} else {
		float w = max(abs(at.x) - 0.09, 0.0);
		if (my.w < 0.25) {
			c = vec3(0.035, 0.035, 0.045); // гайворон
		} else if (my.w < 0.5) {
			// горобець: руда спинка, світле черево, темна шапочка
			c = mix(vec3(0.55, 0.47, 0.38), vec3(0.3, 0.17, 0.08), smoothstep(-0.06, 0.07, at.y));
			c *= 0.75 + 0.25 * sin(at.z * 40.0 + abs(at.x) * 26.0);
			c = mix(c, vec3(0.1, 0.07, 0.05), step(0.36, at.z) * step(0.0, at.y));
		} else if (my.w < 0.75) {
			c = mix(vec3(0.62, 0.62, 0.62), vec3(0.06), smoothstep(0.55, 0.8, w)); // журавель
		} else {
			c = mix(vec3(0.24, 0.14, 0.07), vec3(0.08, 0.05, 0.03), smoothstep(0.4, 0.8, w)); // шуліка
		}
		c = mix(c, vec3(0.32, 0.24, 0.1), step(0.52, at.z));
	}
	if (seen < 0.98 && fract(dot(floor(FRAGCOORD.xy), vec2(0.754877, 0.569840))) > seen) discard;
	ALBEDO = c;
	ROUGHNESS = 0.9;
	// дрібне не має губитися в тіні крон
	EMISSION = mode == 3 ? vec3(0.0) : c * 0.3 * day;
	BACKLIGHT = mode == 3 ? vec3(0.0) : c * 0.5;
}
