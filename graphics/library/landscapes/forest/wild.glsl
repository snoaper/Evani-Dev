
// Bark, roots, boulders.
vec3 look(Spot s) {
  vec3 n = s.n, q = s.q; float kind = floor(s.style + 0.5), r = atan(q.z, q.x) * 0.31831, foot = exp(-max(q.y - 2.0, 0.0) / 9.0); vec4 m = chip(s.p, n, 17.0); vec3 a; float ao = 1.0, gloss = 0.25;
  if (kind < 1.5 || kind > 2.5) {
    vec4 k = texture(uNoise, vec2(r * floor(2.0 + s.a * 1.6) + s.seed * 3.0, q.y / 23.0)), j = texture(uNoise, vec2(r * 2.0 + s.seed, q.y / 6.0)); if (kind > 2.5) { k = chip(s.p, n, 6.0); j = m; }
    float groove = smoothstep(0.3, 0.62, k.g); n = bump(s.p, n, groove * 0.55 + k.a * 0.12);
    a = mix(vec3(0.045, 0.034, 0.026), mix(vec3(0.17, 0.145, 0.115), vec3(0.2, 0.13, 0.085), fract(s.seed * 7.0)), groove * 0.75 + j.r * 0.25); ao = 0.45 + 0.55 * groove;
    a = mix(a, vec3(0.25, 0.27, 0.22), smoothstep(0.6, 0.72, j.b) * 0.5); // lichen
    float moss = smoothstep(0.5, 0.75, m.g * 0.75 + foot * 0.6 + n.y * 0.3); a = mix(a, mix(vec3(0.02, 0.055, 0.01), vec3(0.075, 0.14, 0.02), k.a), moss);
  } else {
    a = mix(vec3(0.05, 0.05, 0.048), vec3(0.18, 0.175, 0.16), m.r * m.r * 1.6); float moss = smoothstep(0.15, 0.6, n.y + (m.g - 0.5) * 1.3); a = mix(a, mix(vec3(0.02, 0.06, 0.012), vec3(0.08, 0.15, 0.02), m.a), moss);
    ao = 0.5 + 0.5 * smoothstep(0.0, 4.0, q.y); gloss = 0.6 * (1.0 - moss);
  }
  return jungle(a, n, s.p, ao * (0.55 + 0.45 * smoothstep(0.0, 10.0, q.y)), gloss, s.lit);
}
vec3 core(Spot s) { // fresh wood: rings, and sap
  float r = length(s.q.xz), k = chip(s.p, s.n, 9.0).g; if (s.style > 1.5 && s.style < 2.5) return jungle(vec3(0.16, 0.15, 0.14) * (0.5 + k), s.n, s.p, 0.6, 0.2, 0.0);
  return jungle(mix(vec3(0.55, 0.32, 0.14), vec3(0.33, 0.16, 0.06), smoothstep(0.2, 0.8, abs(fract(r * 1.4 + k * 0.6) * 2.0 - 1.0))), s.n, s.p, 0.9, 0.3, 0.0) * 1.3;
}
