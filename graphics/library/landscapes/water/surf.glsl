/** The rollers on their way to a beach: how far they have come by now, in rollers. */
float swell(vec2 p) { return uTime / 7.5 + textureLod(uNoise, p / 430.0, 0.0).r * 2.6; }
/** How high the kth of them is, in metres. d: metres out to sea. */
float tall(vec2 p, float d, float k) { vec2 m = smoothstep(vec2(0.0, 88.0), vec2(13.0, 24.0), vec2(d)); return 1.7 * m.x * m.y * (0.35 + 0.95 * textureLod(uNoise, p / 210.0 + k * 0.37, 0.0).b); }
/** x: how far behind the crest, 0..1 to the next one. y: how high it is, in metres. z: its number. */
vec3 roller(vec2 p, float d) { float f = d / 25.0 + swell(p), k = floor(f); return vec3(f - k, tall(p, d, k), k); }
/** The shape of one: steep in front, a long back. surf.ts has it as a table. */
float crest(float s) { return max(exp(-s * 6.0), smoothstep(0.76, 1.0, s)); }
