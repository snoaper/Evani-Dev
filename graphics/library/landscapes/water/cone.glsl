// The volcano. paint: how far it stands out from its gullies, how far down the slope, and whether it is the inside.
vec4 look(Spot s) {
  float out_ = s.paint.x, t = s.paint.y; vec4 k = chip(s.p, s.n, 46.0), f = chip(s.p, s.n, 9.0); vec3 n = normalize(s.n + (k.gba - 0.5) * 0.55 + (f.gba - 0.5) * 0.4);
  float green = smoothstep(0.30, 0.62, t + (k.r - 0.5) * 0.5 - out_ * 0.012 * (1.0 - t)), sun = sunlight(s.p, n), ao = clamp(0.72 + out_ * 0.022, 0.35, 1.0);
  vec3 rock = mix(vec3(0.16, 0.10, 0.085), vec3(0.36, 0.215, 0.15), k.g) * (0.75 + 0.5 * f.b); rock = mix(rock, vec3(0.46, 0.20, 0.10), smoothstep(0.24, 0.0, abs(t)) * 0.65);
  vec3 c = lit(rock, n, s.p, ao, 0.12, sun), leaf = leafy(mix(vec3(0.022, 0.095, 0.020), vec3(0.10, 0.215, 0.035), k.b * 0.6 + f.g * 0.4), n, s.p, ao * (0.55 + 0.45 * f.r), 0.2, sun);
  c = mix(c, leaf, green); if (s.paint.z > 0.5) c = mix(c, c * vec3(1.1, 0.6, 0.45) + vec3(1.5, 0.32, 0.05) * smoothstep(0.5, 0.72, 1.0 - abs(k.b - 0.5) * 2.0) * 0.35, 0.6);
  return vec4(c, 1.0);
}
