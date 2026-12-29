
vec3 core(Spot s) { // fresh wood: rings, and sap
  float r = length(s.q.xz), k = chip(s.p, s.n, 9.0).g; if (s.style > 1.5 && s.style < 2.5) return jungle(vec3(0.16, 0.15, 0.14) * (0.5 + k), s.n, s.p, 0.6, 0.2, 0.0);
  return jungle(mix(vec3(0.55, 0.32, 0.14), vec3(0.33, 0.16, 0.06), smoothstep(0.2, 0.8, abs(fract(r * 1.4 + k * 0.6) * 2.0 - 1.0))), s.n, s.p, 0.9, 0.3, 0.0) * 1.3;
}
