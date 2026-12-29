// What the corners work out down here for a small chip. After hell.glsl, paint.glsl and ease.glsl.
/** What the air adds to a colour seen at p, and how much of it it leaves. */
vec4 hang(vec3 p) { vec4 m = murky(p); float t = 1.0 - exp(-max(distance(p, uEye) - 30.0, 0.0) * m.a); return vec4(m.rgb * t, 1.0 - t); }
/** The daylight that falls straight down, 0 to 1. */
float pool(vec3 p) { float k = 1.5 - 0.5 * clamp(p.y / LID, 0.0, 1.0), c = 0.0; for (int i = 0; i < 2; i++) { float r = uDay[i].z * k; c += uDay[i].w * smoothstep(r * 1.2, r * 0.66, distance(p.xz, uDay[i].xy)); } return c; }

/** One pool of daylight on the floor: 1 and more in it, 0 and less outside. It bends so little that the pixels can guess what lies between. */
float spot(vec3 p, vec4 h) { vec2 q = p.xz - h.xy; return max(1.4 - dot(q, q) / (h.z * h.z * 2.3), -200.0); }
