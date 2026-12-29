// Limestone that has stood in the rain for a long time, and what grows on it. style 0 rock, 1 green.
vec3 look(Spot s) {
  vec4 k = chip(s.p, s.n, 17.0), f = chip(s.p, s.n, 4.3);
  if (s.style > 0.5) {
    vec3 n = normalize(s.n + (k.gba - 0.5) * 1.1 + (f.gba - 0.5) * 0.9); float ao = clamp(0.25 + 0.75 * f.r + 0.4 * (k.g - 0.5), 0.15, 1.0);
    return leafy(mix(vec3(0.022, 0.095, 0.016), vec3(0.13, 0.27, 0.035), k.b * 0.55 + f.g * 0.55), n, s.p, ao, 0.3, s.lit);
  }
  float run = texture(uNoise, vec2(s.p.x + s.p.z, s.p.y * 0.12) / 9.0 + s.seed).g, wet = smoothstep(4.5, 0.5, s.p.y + (k.g - 0.5) * 3.0); vec3 n = normalize(s.n + (k.gba - 0.5) * 0.7 + (f.gba - 0.5) * 0.45);
  vec3 a = mix(vec3(0.34, 0.33, 0.29), vec3(0.72, 0.68, 0.58), k.r) * (0.7 + 0.5 * f.b); a = mix(a, vec3(0.13, 0.135, 0.12), smoothstep(0.52, 0.72, run) * 0.75); a = mix(a, vec3(0.50, 0.34, 0.19), smoothstep(0.6, 0.8, k.b) * 0.5); a *= mix(1.0, 0.42, wet);
  float moss = smoothstep(0.25, 0.75, s.n.y + (k.g - 0.5) * 1.3); vec3 c = lit(a, n, s.p, 0.55 + 0.45 * f.r, 0.15 + 0.5 * wet, s.lit);
  return mix(c, leafy(vec3(0.05, 0.15, 0.025) * (0.6 + 0.9 * f.g), n, s.p, 0.5 + 0.5 * f.r, 0.2, s.lit), moss * 0.85);
}
vec3 core(Spot s) { return look(s) * 0.55; }
