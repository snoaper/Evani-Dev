
vec3 look(Spot s) {
  vec4 k = chip(s.p, s.n, 19.0);
  float near = s.u, foot = exp(-max(s.p.y + 3.0, 0.0) / 11.0);
  vec3 a = mix(vec3(0.034, 0.028, 0.04), vec3(0.15, 0.115, 0.115), k.r * k.r);
  a *= 0.72 + 0.5 * smoothstep(0.3, 0.7, abs(fract(s.p.y * 0.075 + k.b * 0.7) * 2.0 - 1.0));
  vec3 c = hell(a, s.n, s.p, 1.0, 0.5, near) + day(a, s.n, s.p);
  float seam = 1.0 - abs(k.g * 2.0 - 1.0);
  return c + heat(smoothstep(0.86, 1.0, seam) * (0.35 + 0.65 * foot)) * smoothstep(0.12, 0.7, foot * (0.4 + near)) * step(s.style, 0.5);
}
vec3 core(Spot s) { float k = chip(s.p, s.n, 13.0).g; return heat(0.25 + 0.75 * smoothstep(0.45, 0.8, 1.0 - abs(k * 2.0 - 1.0))) * 0.7; }
