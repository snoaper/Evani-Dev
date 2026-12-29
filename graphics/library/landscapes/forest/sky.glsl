
float puff(vec2 q) { return texture(uNoise, q * vec2(0.05, 0.14)).r * 0.62 + texture(uNoise, q * vec2(0.15, 0.4) - uTime * 0.0007).g * 0.38; }
vec3 sky(vec3 d) {
  vec3 c = heaven(d); float g = max(dot(d, uSunDir), 0.0);
  if (d.y > 0.015) { // thin cloud, on fire near the sun
    vec2 q = d.xz / (d.y + 0.13); float n = puff(q), k = smoothstep(0.47, 0.8, n) * smoothstep(0.015, 0.16, d.y), e = puff(q + normalize(uSunDir.xz) * 0.3);
    c = mix(c, mix(vec3(0.62, 0.44, 0.56), vec3(3.0, 1.35, 0.6), clamp(0.25 + 0.75 * g * g + (n - e) * 2.6, 0.0, 1.2)), k * 0.75);
  }
  c += uSunCol * smoothstep(0.9988, 0.9992, g) * 3.0; return mix(c, hazeAt(d), smoothstep(0.09, -0.02, d.y));
}
