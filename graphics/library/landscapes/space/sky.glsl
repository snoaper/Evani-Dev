vec3 sky(vec3 d) {
  vec3 w = d * d; vec4 a = texture(uNoise, d.zy * 0.21 + 0.1) * w.x + texture(uNoise, d.xz * 0.21 + 0.37) * w.y + texture(uNoise, d.xy * 0.21 + 0.71) * w.z;
  float l = dot(d, LANE) + (a.r - 0.5) * 0.5, band = exp(-l * l * 7.0), gas = smoothstep(0.36, 0.78, a.r * 0.62 + a.b * 0.40);
  vec3 c = haze(d);
  // Gas lit from inside, in two colours that never quite mix, and soot in front of it.
  c += mix(vec3(0.30, 0.045, 0.20), vec3(0.012, 0.19, 0.23), smoothstep(0.38, 0.64, a.b)) * gas * (0.16 + 0.95 * band);
  c += vec3(0.42, 0.20, 0.13) * pow(gas * a.g * 1.7, 3.0) * band;
  c *= 1.0 - 0.72 * smoothstep(0.52, 0.76, a.g * 0.55 + a.b * 0.45) * band;
  // The huge dull one. You can look straight at it. It is not what it was.
  float r = acos(clamp(dot(d, RED), -1.0, 1.0)) / RED_R;
  if (r < 1.0) {
    vec2 q = vec2(dot(d, RIGHT) - dot(RED, RIGHT), dot(d, ABOVE) - dot(RED, ABOVE)) / RED_R; float z = sqrt(max(1.0 - r * r, 0.0)); q /= 0.55 + 0.45 * z + 0.2;
    vec4 b = texture(uNoise, q * 0.42 + vec2(uTime * 0.0016, 0.2)), e = texture(uNoise, q * 1.1 + b.rg * 0.35 - vec2(0.0, uTime * 0.0021)); float boil = 0.55 + 0.9 * e.g * b.b * 1.6, spot = smoothstep(0.36, 0.26, b.r * 0.7 + e.r * 0.3);
    vec3 s = mix(vec3(0.72, 0.045, 0.012), vec3(2.35, 0.47, 0.10), pow(z, 0.75)) * boil * (1.0 - 0.72 * spot); return mix(c, s, smoothstep(1.0, 0.985, r));
  }
  float k = r - 1.0; c += vec3(1.05, 0.15, 0.045) * (exp(-k * 7.0) * 0.55 + exp(-k * 1.5) * 0.16);
  return c;
}
