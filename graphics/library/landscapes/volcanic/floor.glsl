
vec2 hexAt(vec2 p) { const vec2 r = vec2(1.0, 1.7320508); vec2 h = r * 0.5, a = mod(p, r) - h, b = mod(p - h, r) - h; return dot(a, a) < dot(b, b) ? a : b; }
vec3 look(Spot s) {
  vec2 p = s.p.xz; float shore = s.own.x, w = fwidth(p.x) + fwidth(p.y);
  vec4 big = texture(uNoise, p / 170.0);
  float melt = shore + (big.g - 0.5) * 7.0;                      // the ragged edge of the crust
  // Basalt: six-sided slabs, laid by nobody.
  const float T = 5.2; vec2 h = hexAt(p / T); vec2 id = floor((p / T - h) * 8.0 + 0.5); float r = hash(id), far = smoothstep(0.5, 2.6, w);
  vec2 q = abs(h); float rim = 0.5 - max(q.x, dot(q, vec2(0.5, 0.8660254))), gap = 1.0 - smoothstep(0.02, 0.05 + w / T, rim);
  vec3 a = mix(vec3(0.028, 0.025, 0.034), vec3(0.085, 0.072, 0.08), mix(r, 0.5, far) * 0.7 + big.r * 0.5) * (1.0 - 0.7 * gap * (1.0 - far));
  float near = 1.0 - smoothstep(-6.0, 60.0, shore);
  vec3 n = normalize(s.n + vec3(r - 0.5, 0.0, fract(r * 7.0) - 0.5) * 0.16 * (1.0 - far));
  vec3 v = normalize(uEye - s.p), ref = reflect(-v, n); float fr = 0.05 + 0.95 * pow(max(1.0 - max(dot(n, v), 0.0), 0.0), 5.0);
  vec3 c = a * (TUBES * 1.5 + LAVA * 0.5 * near * near + LAVA * 0.05) + murk(12.0 + ref.y * 150.0) * fr * 0.55 + day(a + 0.03, n, s.p);
  // Heat in the joints, more of it the nearer the lava.
  float hot = smoothstep(26.0, 0.0, shore + r * 14.0 + (big.b - 0.4) * 44.0); c += heat(gap * hot * 0.85) * (1.0 - far * 0.6) * step(0.02, hot) + heat(0.42) * hot * far * 0.12;
  if (melt < 2.5) {
    vec2 d = s.own.yz * 0.55; float t = uTime * 0.13, f = fract(t), g = fract(t + 0.5), k = abs(f * 2.0 - 1.0); vec2 u = p / 62.0;
    vec4 m = mix(texture(uNoise, u - d * f), texture(uNoise, u + 0.43 - d * g), k);
    // Black plates of crust drift on it. It shows where they part, and in open pools.
    float soft = smoothstep(1.2, 7.0, w), seam = mix(pow(1.0 - abs(m.b * 2.0 - 1.0), 9.0), 0.13, soft), vein = pow(1.0 - abs(big.b * 2.0 - 1.0), 12.0);
    float crust = smoothstep(0.31, 0.45, m.r * 0.72 + m.g * 0.28 + 0.4 * (big.r - 0.5));
    float t2 = mix(0.5 + 0.34 * m.g, 0.06 + 0.17 * m.g + 0.58 * max(seam, vein * 0.95), crust);
    c = mix(heat(t2) + day(vec3(0.05), n, s.p) * crust, c, smoothstep(-0.6, 0.9, melt));
    c += heat(0.8) * (1.0 - smoothstep(0.0, 1.9, abs(melt - 0.2))) * 0.4;
  }
  return c;
}
