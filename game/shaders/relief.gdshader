shader_type canvas_item;
// Плаский значок стає рельєфною річчю: метал або камінь зі світлом згори ліворуч, темний обрис і сяйво рідкісності.
uniform vec4 col : source_color = vec4(0.8, 0.65, 0.3, 1.0);
uniform vec4 glow : source_color = vec4(0.5, 0.5, 0.5, 1.0);
#define AT(p) (texture(TEXTURE, clamp(p, vec2(0.0), vec2(1.0))).a * step(max(abs((p).x - 0.5), abs((p).y - 0.5)), 0.5))
void fragment(){
	vec2 uv = (UV - 0.5) * 1.16 + 0.5;
	float a = AT(uv);
	// нахил поверхні: у який бік навколо стає порожньо
	vec2 g = vec2(0.0);
	for (int i = 0; i < 12; i++){
		float q = float(i) * 0.5236; vec2 d = vec2(cos(q), sin(q));
		g += d * (AT(uv + d * 0.022) + AT(uv + d * 0.05) * 0.8 + AT(uv + d * 0.085) * 0.5) * 0.09;
	}
	vec3 n = normalize(vec3(-g * 1.6, 0.5));
	vec3 l = normalize(vec3(-0.55, -0.7, 0.62));
	float d = max(dot(n, l), 0.0);
	float s = pow(max(dot(reflect(-l, n), vec3(0.0, 0.0, 1.0)), 0.0), 14.0);
	vec3 base = col.rgb * mix(1.12, 0.62, uv.y);
	vec3 c = base * (0.3 + 0.85 * d) + mix(vec3(1.0), col.rgb, 0.35) * s * 0.75;
	c += base * 0.18 * smoothstep(0.02, 0.0, abs(fract((uv.x + uv.y) * 0.9 + 0.1) - 0.5) - 0.02);
	float o = 0.0;
	for (int i = 0; i < 8; i++){ float q = float(i) * 0.7854; vec2 p = uv + vec2(cos(q), sin(q)) * 0.03; o = max(o, AT(p)); }
	float halo = smoothstep(0.55, 0.05, length(UV - vec2(0.5))) * 0.42;
	vec4 r = vec4(glow.rgb, halo * glow.a);
	r = mix(r, vec4(0.04, 0.03, 0.03, 0.95), o);
	COLOR = mix(r, vec4(c, 1.0), smoothstep(0.35, 0.65, a));
}
