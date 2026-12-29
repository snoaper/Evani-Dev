
// Ferns, palms, broad leaves, creepers. paint: what it is, across, along. own.z: which one.
vec4 look(Spot s) {
  float kind = s.paint.x, x = s.paint.y, y = s.paint.z, id = s.own.z, d = distance(uEye, s.p); vec3 v = normalize(uEye - s.p), n = dot(s.n, v) < 0.0 ? -s.n : s.n;
  if (kind > 0.7) return vec4(jungle(mix(vec3(0.06, 0.05, 0.035), vec3(0.13, 0.11, 0.07), fract(y * 9.0 + s.q.y * 14.0)), n, s.p, 0.6, 0.2, sunlight(s.p, n)), 1.0);
  float lit = sunlight(s.p, n), rib = 1.0 - smoothstep(0.02, 0.1, abs(x));
  vec3 a = mix(vec3(0.02, 0.085, 0.014), vec3(0.085, 0.2, 0.022), fract(id * 5.3) * 0.6 + y * 0.4); float ao = 0.35 + 0.65 * y;
  if (kind < 0.3) { float f = fract(y * (kind < 0.05 ? 13.0 : 17.0) + abs(x) * 1.2); if (abs(x) > 0.12 && f > 0.72 - 0.25 * abs(x) && d < 90.0) discard; a *= 0.75 + 0.5 * f; }
  else if (kind < 0.5) { a = mix(a, vec3(0.03, 0.12, 0.03), 0.4) * (0.8 + 0.3 * smoothstep(0.0, 0.5, abs(fract(y * 11.0 - abs(x) * 1.5) - 0.5))); }
  else a = mix(vec3(0.55, 0.03, 0.02), vec3(0.7, 0.3, 0.02), y);
  a = mix(a, a * vec3(1.6, 1.5, 1.0) + 0.01, rib * 0.6);
  return vec4(leafy(a, n, s.p, ao, 0.45, lit), 1.0);
}
//@move
void move(inout vec3 p, inout vec3 n, vec3 q, vec4 at, vec4 own) {
  if (own.w > 0.0) { // a creeper: at.w long, own.w thick
    p = at.xyz + vec3((position.x * own.x - position.z * own.y) * own.w, position.y * at.w + (position.y - floor(position.y * 7.0 + 0.5) / 7.0) * 0.0, (position.x * own.y + position.z * own.x) * own.w);
    float k = 1.0 - clamp(position.y, 0.0, 1.0), t = uTime * 0.9 + own.z * 50.0; p.xz += vec2(sin(t), cos(t * 0.8)) * k * k * 1.1 + vec2(own.x, own.y) * sin(k * 3.1416) * at.w * 0.06;
  } else { float k = position.y * at.w, t = uTime * 1.3 + own.z * 60.0 + at.x * 0.1; p.xz += vec2(sin(t), cos(t * 0.77)) * 0.028 * k; }
}
