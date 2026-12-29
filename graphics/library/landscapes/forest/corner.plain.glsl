// The air and the light of the rainforest, worked out at the corners: for a small chip. After <light>; uNoise and uBeyond come from outside.
// uHeaven: the bare sky and the haze of jungle.glsl as a picture (heavenly() in ../plain.ts). As sums they need so many numbers that a corner has to fetch them from memory, every time.
uniform highp sampler2D uHeaven;
vec3 heaven(vec3 d) { return textureLod(uHeaven, vec2(max(dot(d, uSunDir), 0.0) * 0.9921875 + 0.00390625, max(d.y, 0.0) * 0.953125 + 0.0078125), 0.0).rgb; }
vec3 hazeAt(vec3 d) { return textureLod(uHeaven, vec2(max(dot(normalize(vec3(d.x, max(d.y, 0.0) * 0.6, d.z)), uSunDir), 0.0) * 0.9921875 + 0.00390625, 1.0), 0.0).rgb; }
/** The air between you and p: what it adds to a colour, and how much of the colour it leaves. */
vec4 hang(vec3 p) {
  vec3 v = p - uEye; float d = length(v), dy = v.y * 0.1; dy += abs(dy) < 1e-2 ? 1e-2 : 0.0; v /= d;
  float low = exp(-max(p.y, -3.0) * 0.1), col = max((exp(-max(uEye.y, 0.0) * 0.1) - low) / dy, 0.0);
  float lie = smoothstep(0.32, 0.72, textureLod(uNoise, p.xz / 640.0, 0.0).r);
  float mist = 1.0 - exp(-max(d - 18.0, 0.0) * col * (0.0008 + 0.0052 * lie)), far = 1.0 - exp(-max(d - 70.0, 0.0) * 0.0005);
  vec3 h = hazeAt(v); return vec4(h * (far * (1.0 - mist)) + (h * 0.86 + 0.2) * mist, (1.0 - far) * (1.0 - mist));
}
vec3 around(vec3 n) { return mix(uBounce, mix(uSkySide, uSkyTop, smoothstep(0.0, 1.0, n.y)), smoothstep(-0.9, 0.15, n.y)); }
/** Nobody draws the shadows. So the sun gets through the roof in long strips that lie the way it shines: across them, along them. uNoise.g there says whether there is a gap. */
vec2 ray(vec3 p) { vec2 a = normalize(uSunDir.xz), q = p.xz - uSunDir.xz * (p.y / uSunDir.y); return vec2(dot(q, vec2(-a.y, a.x)) / 105.0, dot(q, a) / 520.0); }
/** 0 in the shade of the forest, 1 in the sun. */
float sunny(vec3 p) { return max(0.07 + 0.93 * smoothstep(0.40, 0.58, textureLod(uNoise, ray(p), 0.0).g), smoothstep(uBeyond.x, uBeyond.y, p.y)); }
