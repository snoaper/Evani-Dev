uniform vec4 uCalm; // how upright a reflection stays (0 mirror, 1 breeze), swell
uniform vec3 uDeep; // the colour of the water itself, lit
float puff(vec2 q) { return texture(uNoise, q * vec2(0.055, 0.13) + uTime * 0.0006).r * 0.6 + texture(uNoise, q * vec2(0.17, 0.36) - uTime * 0.0009).g * 0.4; }
/** The sky the way sky.frag paints it, near enough for something seen in water. */
vec3 heaven(vec3 d) {
  vec3 c = skyTone(d); float g = max(dot(d, uGlowDir), 0.0);
  if (d.y > 0.02) { vec2 q = d.xz / (d.y + 0.16); float n = puff(q), k = smoothstep(0.5, 0.82, n) * smoothstep(0.02, 0.2, d.y); c = mix(c, mix(uCloudDark, uCloud, clamp(0.32 + 0.68 * g * g, 0.0, 1.3)), k * 0.8); }
  return c;
}
/** p: the place, d: how far away, open: 0 at the shore. */
vec3 water(vec3 p, float d, float open, float breeze) {
  vec3 v = normalize(p - uEye); vec2 q = p.xz; float t = uTime, calm = exp(-d * 0.006);
  vec2 a = texture(uNoise, q * 0.021 + t * vec2(0.004, 0.007)).rg - 0.5, b = texture(uNoise, q * vec2(0.13, 0.17) - t * vec2(0.013, 0.008)).gb - 0.5, w = texture(uNoise, q * 0.0043 + t * 0.0011).rb - 0.5;
  vec2 s = (a * 0.10 + b * 0.075 * calm + w * 0.05) * (0.35 + 0.9 * breeze); vec3 n = normalize(vec3(s.x, 1.0, s.y)), r = reflect(v, n); r.y = abs(r.y) + 0.004;
  float f = 0.03 + 0.97 * pow(1.0 - clamp(dot(-v, n), 0.0, 1.0), 4.6); vec3 sky = heaven(normalize(r));
  vec3 c = mix(uDeep * (0.7 + 0.6 * a.x + 0.4), sky, f);
  // The sun's own road across the water: thousands of small mirrors, each for a moment.
  float up = max(uSunDir.y, 0.02); vec3 h = normalize(uSunDir - v); float rough = 0.0016 + 0.02 * breeze + 0.0009 * min(d * 0.01, 3.0); vec2 m = h.xz / max(h.y, 0.02) - s * 1.6; float road = exp(-dot(m, m) / (rough * 2.6)), spark = texture(uNoise, q * 0.31 + t * vec2(0.03, -0.021)).a * texture(uNoise, q * 0.23 - t * vec2(0.024, 0.017)).a;
  c += max(uSunCol, vec3(0.0)) * road * (0.35 + 9.0 * smoothstep(0.3, 0.62, spark)) * mix(1.0, 0.45, smoothstep(0.1, 0.6, up)) * 0.55;
  float foam = smoothstep(0.55, 0.0, open) * smoothstep(0.35, 0.6, texture(uNoise, q * 0.12 + t * 0.02).a + 0.22 * sin(open * 21.0 - t * 1.4)); c = mix(c, (uSunCol * max(uSunDir.y, 0.0) + ambient(vec3(0.0, 1.0, 0.0))) * 0.62, foam * 0.75);
  c += vec3(3.4, 1.5, 0.5) * uHead.w * 14.0 / (dot(uHead.xyz - p, uHead.xyz - p) + 60.0) * 0.16;
  return applyFog(c, p);
}
