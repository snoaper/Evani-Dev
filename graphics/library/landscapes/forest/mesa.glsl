
// The table mountain. paint: light that gets in, 1 on top, how wet.
uniform vec4 uWound[8]; uniform float uWounds;
vec4 look(Spot s) {
  float hurt = 9.0; for (int i = 0; i < 8; i++) { if (float(i) >= uWounds) break; hurt = min(hurt, distance(s.p, uWound[i].xyz) - uWound[i].w); } if (hurt < 0.0) discard;
  vec3 v = normalize(uEye - s.p), n = s.n; if (dot(n, v) < 0.0 && s.paint.y < 0.5) return vec4(vec3(0.02, 0.018, 0.016), 1.0);
  vec4 k = chip(s.p, n, 29.0), m = chip(s.p, n, 8.0), z = texture(uNoise, vec2((s.p.x + s.p.z) / 160.0, s.p.y / 26.0)); float y = s.p.y;
  float ledge = smoothstep(0.42, 0.5, z.g), h = k.g * 2.6 + m.g * 0.8 + ledge * 1.2; n = bump(s.p, n, h * (1.0 - smoothstep(300.0, 900.0, distance(uEye, s.p))));
  vec3 a = mix(vec3(0.075, 0.055, 0.05), vec3(0.34, 0.225, 0.15), k.r * 0.55 + ledge * 0.35 + z.b * 0.2); a = mix(a, vec3(0.05, 0.045, 0.05), smoothstep(0.55, 0.75, texture(uNoise, vec2((s.p.x + s.p.z) / 27.0, y / 190.0)).g) * 0.75);
  float green = smoothstep(0.52, 0.78, s.paint.y + n.y * 0.75 + (m.b - 0.5) * 0.7 + (k.b - 0.5) * 0.7 + 0.34 * exp(-max(y, 0.0) / 24.0)); a = mix(a, mix(vec3(0.014, 0.05, 0.014), vec3(0.075, 0.15, 0.022), m.r), green);
  a *= 1.0 - 0.6 * s.paint.z; vec3 c = jungle(a, n, s.p, s.paint.x * (0.6 + 0.4 * k.g), 0.15 + 0.8 * s.paint.z, sunlight(s.p, n));
  return vec4(mix(vec3(0.3, 0.25, 0.18), c, smoothstep(0.0, 0.8, hurt)), 1.0);
}
