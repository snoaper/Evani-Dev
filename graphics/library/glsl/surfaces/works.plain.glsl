// works.glsl for a small chip.
vec3 look(Spot s) {
  mediump float k = chip(s.p, s.n, 6.0).g; mediump vec3 a, n = s.n; mediump float ao = 1.0;
  if (s.style < 10.5) { highp float x = (s.a > s.b ? s.q.x : s.q.z) * 1.6; mediump float b = fract(x); a = mix(vec3(0.42, 0.31, 0.20), vec3(0.70, 0.56, 0.39), fract(floor(x) * 0.618 + s.seed * 31.0)) * ((0.8 + 0.35 * k) * (0.45 + 0.55 * clamp(min(b, 1.0 - b) * 11.0, 0.0, 1.0))); }
  else if (s.style < 11.5) { mediump float y = fract(s.q.y * 0.8 + k * 0.3); a = mix(vec3(0.27, 0.18, 0.08), vec3(0.72, 0.54, 0.28), y) * (0.7 + 0.6 * chip(s.p, s.n, 1.7).b); ao = 0.55 + 0.45 * y; }
  else if (s.style < 12.5) { mediump float w = abs(s.q.x) < s.a * 0.36 && s.q.y > s.h * 0.12 && s.q.y < s.h * 0.72 ? 1.0 : 0.0; a = mix(mix(vec3(0.86, 0.80, 0.68), vec3(0.93, 0.89, 0.80), k), vec3(0.06, 0.17, 0.20), w); }
  else if (s.style < 13.5) { sharp = 1.0; a = abs(s.q.z) > s.b * 0.8 ? letter(s.u, signUv(s)).rgb : vec3(0.35); }
  else a = vec3(0.84, 0.82, 0.76) * (0.8 + 0.3 * k);
  return matt(a, n, ao);
}
vec3 core(Spot s) { return matt(vec3(0.62, 0.46, 0.28) * (0.6 + 0.6 * chip(s.p, s.n, 3.0).g), s.n, 0.7); }
