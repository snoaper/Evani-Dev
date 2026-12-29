
// Buttresses. paint: light that gets in, how high up.
vec4 look(Spot s) {
  vec4 k = chip(s.p, s.n, 7.0), m = chip(s.p, s.n, 19.0); vec3 a = mix(vec3(0.05, 0.038, 0.028), vec3(0.2, 0.165, 0.125), k.g * 0.7 + k.a * 0.3);
  a = mix(a, mix(vec3(0.02, 0.06, 0.01), vec3(0.08, 0.15, 0.02), k.a), smoothstep(0.42, 0.7, m.g + 0.3 * s.n.y + 0.25 * (1.0 - s.paint.y)));
  return vec4(jungle(a, bump(s.p, s.n, k.g * 0.3), s.p, s.paint.x * (0.5 + 0.5 * smoothstep(0.0, 0.3, s.paint.y)), 0.2, sunlight(s.p, s.n)), 1.0);
}
