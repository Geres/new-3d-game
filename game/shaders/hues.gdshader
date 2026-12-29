shader_type canvas_item;
// Допомога тим, хто погано розрізняє кольори: різниця, якої око не бачить, переходить у ті барви, які воно бачить.
uniform sampler2D see : hint_screen_texture, filter_nearest;
uniform int kind = 1;
void fragment() {
	vec3 c = texture(see, SCREEN_UV).rgb;
	vec3 l = mat3(vec3(17.8824, 3.45565, 0.0299566), vec3(43.5161, 27.1554, 0.184309), vec3(4.11935, 3.86714, 1.46709)) * c;
	if (kind == 1) {
		l.y = 0.494207 * l.x + 1.24827 * l.z;
	} else if (kind == 2) {
		l.x = 2.02344 * l.y - 2.52581 * l.z;
	} else {
		l.z = -0.395913 * l.x + 0.801109 * l.y;
	}
	vec3 s = mat3(vec3(0.0809444479, -0.0102485335, -0.000365296938), vec3(-0.130504409, 0.0540193266, -0.00412161469), vec3(0.116721066, -0.113614708, 0.693511405)) * l;
	vec3 e = c - s;
	vec3 add = kind == 3 ? vec3(e.r + 0.7 * e.b, e.g + 0.7 * e.b, 0.0) : vec3(0.0, e.g + 0.7 * e.r, e.b + 0.7 * e.r);
	COLOR = vec4(clamp(c + add, 0.0, 1.0), 1.0);
}
