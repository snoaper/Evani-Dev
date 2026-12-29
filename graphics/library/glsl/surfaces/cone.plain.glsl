// cone.glsl for a small chip: lava and leaves are mixed first and lit once.
uniform float uOpen;
vec4 look(Spot s) {
  mediump float out_ = s.paint.x, t = s.paint.y; mediump vec4 k = chip(s.p, s.n, 46.0), f = chip(s.p, s.n, 9.0); mediump vec3 n = normalize(s.n + (k.gba - 0.5) * 0.55 + (f.gba - 0.5) * 0.4);
  mediump float green = clamp((t + (k.r - 0.5) * 0.5 - out_ * 0.012 * (1.0 - t)) * 3.33 - 0.667, 0.0, 1.0), ao = clamp(0.72 + out_ * 0.022, 0.35, 1.0), nl = dot(n, uSunDir);
  mediump vec3 a = mix(vec3(0.105, 0.075, 0.070), vec3(0.27, 0.185, 0.145), k.g) * (0.75 + 0.5 * f.b); a = mix(mix(a, vec3(0.40, 0.17, 0.09), clamp(0.65 - abs(t) * 2.7, 0.0, 0.65)), mix(vec3(0.022, 0.095, 0.020), vec3(0.10, 0.215, 0.035), k.b * 0.6 + f.g * 0.4), green); ao *= 1.0 - green * 0.45 * (1.0 - f.r);
  mediump vec3 c = a * (SUN * max(mix(nl, nl * 0.65 + 0.14, green), 0.0) + (around(n) + vec3(1.4, 1.1, 0.22) * (green * clamp(nl * 0.75 + 0.6, 0.0, 1.0))) * ao);
  if (s.paint.z > 0.5) c = mix(c, c * vec3(1.1, 0.6, 0.45) + vec3(0.28, 0.06, 0.01) * clamp(2.3 - abs(k.b - 0.5) * 9.0, 0.0, 1.0), 0.6);
  if (uOpen > 0.0) { vec3 h = vec3(-s.q.x, 92.0 - s.q.y, -s.q.z); float d2 = dot(h, h); c += vec3(2.6, 0.62, 0.07) * (uOpen * (0.88 + 0.12 * sin(uTime * 7.0)) * max(0.25 + dot(n, h + vec3(0.0, 12.0, 0.0)) * inversesqrt(d2 + 144.0), 0.0) * 260.0 / (d2 + 160.0) * clamp(1.64 - d2 * 0.000256, 0.0, 1.0)); }
  return vec4(c, 1.0);
}
