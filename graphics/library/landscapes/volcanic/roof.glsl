uniform vec4 uHoleAt; uniform vec4 uFlueAt; // x, z, radius
vec3 look(Spot s) {
  vec4 k = texture(uNoise, s.p.xz / 61.0), j = texture(uNoise, s.p.xz / 233.0); float rag = k.g * 2.6;
  if (distance(s.p.xz, uHoleAt.xy) < uHoleAt.z + rag || distance(s.p.xz, uFlueAt.xy) < uFlueAt.z + rag) discard;
  // Hewn, not poured: flat facets, like everything else made of rock down here.
  vec3 n = normalize(cross(dFdx(s.p), dFdy(s.p))); if (n.y > 0.0) n = -n;
  float crack = smoothstep(0.0, 0.1, abs(k.b * 2.0 - 1.0)), lit = 0.35 + 1.5 * smoothstep(-0.5, 0.6, dot(n.xz, vec2(0.6, 0.8)));
  vec3 a = mix(vec3(0.05, 0.038, 0.046), vec3(0.17, 0.125, 0.125), k.r * 0.7 + j.g * 0.3) * (0.45 + 0.55 * crack);
  return hell(a, n, s.p, lit, 0.4, s.own.x * (0.35 + j.r * 0.8)) + day(a, n, s.p);
}
