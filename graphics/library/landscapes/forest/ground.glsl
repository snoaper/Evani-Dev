
uniform vec4 uHoleAt;  // x, z, radius
uniform vec4 uPoolAt;  // x, z, radius now, radius
vec3 look(Spot s) {
  vec2 p = s.p.xz; float shore = s.own.x, w = fwidth(p.x) + fwidth(p.y);
  if (distance(p, uHoleAt.xy) < uHoleAt.z || distance(p, uPoolAt.xy) < uPoolAt.z) discard;
  vec4 big = texture(uNoise, p / 143.0); vec3 v = normalize(uEye - s.p); float wet = shore + (big.g - 0.5) * 7.0; vec3 c = vec3(0.0);
  if (wet > -1.5) {
    // The floor of the forest: dead leaves, moss, and low green things in the gaps. Never a lawn.
    vec4 k = texture(uNoise, p / 9.0), m = texture(uNoise, p / 31.0); float far = smoothstep(0.3, 3.0, w);
    vec3 a = mix(vec3(0.035, 0.022, 0.012), vec3(0.11, 0.06, 0.025), k.a * 0.7 + k.g * 0.3);
    float moss = smoothstep(0.38, 0.6, m.r * 0.6 + big.r * 0.4), herb = smoothstep(0.42, 0.62, m.b * 0.55 + k.g * 0.45);
    a = mix(a, mix(vec3(0.02, 0.06, 0.012), vec3(0.075, 0.15, 0.02), k.r), moss * 0.85); a = mix(a, mix(vec3(0.012, 0.055, 0.02), vec3(0.05, 0.16, 0.03), k.a), herb * 0.8);
    a = mix(a, vec3(0.018, 0.05, 0.018), far * 0.55);
    // Wet sand and mud along the water.
    float mud = 1.0 - smoothstep(1.0, 7.0, wet); a = mix(a, mix(vec3(0.09, 0.06, 0.035), vec3(0.2, 0.14, 0.08), k.r), mud * 0.85);
    // Paving, broken by roots.
    float laid = s.own.y; if (laid < 1.5) { vec2 q = p / 4.6; q.x += step(1.0, mod(floor(q.y), 2.0)) * 0.5; vec2 f = abs(fract(q) - 0.5); float gap = smoothstep(0.4, 0.47, max(f.x, f.y)); vec3 slab = mix(vec3(0.17, 0.17, 0.14), vec3(0.34, 0.31, 0.25), hash(floor(q)) * 0.6 + k.r * 0.4); slab = mix(slab, vec3(0.035, 0.1, 0.02), clamp(gap + smoothstep(0.5, 0.66, m.g), 0.0, 1.0)); a = mix(slab, a, smoothstep(-1.0, 1.5, laid + (k.g - 0.5) * 3.0)); }
    vec3 n = bump(s.p, s.n, (k.a * 0.35 + k.g * 0.5) * (1.0 - far)); c = jungle(a, n, s.p, 0.55 + 0.45 * k.r, 0.25 + 0.5 * mud, s.lit);
  }
  if (wet < 1.0) {
    // The river. It holds the sky, and the forest upside down.
    vec2 g = s.own.zw, run = vec2(-g.y, g.x); float t = uTime; vec2 q = vec2(dot(p, run), dot(p, g));
    vec4 a = texture(uNoise, p / 37.0 + run * t * 0.022), b = texture(uNoise, p / 11.0 + run * t * 0.05 + 0.37);
    float dist = distance(uEye, s.p), calm = 1.0 / (1.0 + dist * 0.012); vec2 tilt = ((a.gb - 0.5) * 0.1 + (b.ra - 0.5) * 0.085) * calm;
    vec3 n = normalize(vec3(tilt.x, 1.0, tilt.y)), r = reflect(-v, n); r.y = abs(r.y) + 0.004;
    float fr = 0.035 + 0.965 * pow(1.0 - max(dot(n, v), 0.0), 5.0);
    // How far the ray runs before it meets the trees on the bank, and whether it clears them by then.
    float side = dot(normalize(r.xz + 1e-4), g), room = (side > 0.0 ? max(-shore, 1.0) : max(62.0 + shore, 3.0)) / max(abs(side), 0.07), tree = (30.0 + 26.0 * texture(uNoise, (p + r.xz * room) / 90.0).r) / (room + 6.0);
    float clear = smoothstep(tree - 0.07, tree + 0.12, r.y / max(length(r.xz), 0.05));
    vec3 wood = air(vec3(0.02, 0.05, 0.026) * (0.6 + a.r) * uSkySide * 1.4, s.p + r * room), sky = heaven(r);
    vec3 deep = mix(vec3(0.030, 0.050, 0.030), vec3(0.012, 0.034, 0.032), smoothstep(-2.0, -14.0, shore)) * (uSkyTop * 0.7 + uSunCol * 0.1);
    vec3 river = mix(deep, mix(wood, sky, clear), fr) + uSunCol * pow(max(dot(r, uSunDir), 0.0), 240.0) * 1.6 * clear;
    river += vec3(0.5, 0.55, 0.5) * smoothstep(0.62, 0.8, b.g) * smoothstep(-4.0, 0.2, wet) * 0.4;
    c = mix(river, c, smoothstep(-0.5, 0.6, wet));
  }
  return c;
}
