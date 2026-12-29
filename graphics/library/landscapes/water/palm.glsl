// Palms. paint: 0 trunk, 1 frond, 2 nut; across; along. own.z: how far it leans, own.w: which one.
vec4 look(Spot s) {
  float kind = s.paint.x, x = s.paint.y, t = s.paint.z, id = s.own.w, d = distance(uEye, s.p); vec3 v = normalize(uEye - s.p), n = dot(s.n, v) < 0.0 ? -s.n : s.n; float sun = sunlight(s.p, n);
  if (kind < 0.5) return vec4(lit(mix(vec3(0.24, 0.17, 0.11), vec3(0.50, 0.40, 0.28), 0.4 + 0.6 * smoothstep(0.1, 0.6, fract(t * 26.0 + id))), n, s.p, 0.6 + 0.3 * (1.0 - t), 0.1, sun), 1.0);
  if (kind > 1.5) return vec4(lit(vec3(0.30, 0.20, 0.07), n, s.p, 0.5, 0.4, sun), 1.0);
  float f = fract(t * 19.0 + abs(x) * 1.6); if (d < 150.0 && abs(x) > 0.1 && f > 0.86 - 0.42 * abs(x)) discard;
  vec3 a = mix(vec3(0.035, 0.135, 0.018), vec3(0.17, 0.30, 0.035), 0.25 + 0.45 * t + 0.3 * fract(id * 7.7)); a = mix(a, vec3(0.42, 0.34, 0.10), smoothstep(0.86, 1.0, t) * 0.6 + smoothstep(0.16, 0.0, abs(x)) * 0.3); a *= 0.78 + 0.44 * f;
  return vec4(leafy(a, n, s.p, 0.45 + 0.55 * smoothstep(0.0, 0.45, t), 0.5, sun), 1.0);
}
//@move
void move(inout vec3 p, inout vec3 n, vec3 q, vec4 at, vec4 own) {
  float t = clamp(position.y, 0.0, 1.0), w = uTime * 1.1 + at.x * 0.06 + own.w * 6.0, lean = (0.10 + 0.40 * own.z) * t * t + 0.012 * sin(w) * t; p.xz += own.xy * lean * at.w; p.y -= lean * lean * 0.45 * at.w;
  if (color.x > 0.5 && color.x < 1.5) p.y += sin(w * 1.7 + position.x * 9.0 + position.z * 7.0) * 0.016 * at.w * color.z;
}
