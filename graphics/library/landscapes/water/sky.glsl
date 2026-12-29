// Fair weather: heaps of cloud made of balls, standing on nothing above the sea.
float hash(vec2 p) { vec3 q = fract(vec3(p.xyx) * 0.1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
float peak(float x) { return 0.02 + 0.15 * max(sin(x * 2.0 + 1.9) + 0.55 * sin(x * 5.0 + 0.4) + 0.3 * sin(x * 11.0 + 2.0) - 0.25, 0.0); }
vec3 sky(vec3 d) {
  vec3 c = heaven(d); float el = d.y / length(d.xz), az = atan(d.x, -d.z), g = max(dot(d, uSunDir), 0.0);
  c = mix(c, vec3(1.7, 1.75, 1.8), 0.35 * smoothstep(0.5, 0.85, texture(uNoise, d.xz / (d.y + 0.2) * vec2(0.05, 0.12)).r) * smoothstep(0.1, 0.4, d.y)); // a trace of ice, very high up
  if (el > -0.01 && el < 0.75) {
    vec3 N = vec3(0.0); float body = 0.0;
    for (int o = 0; o < 2; o++) {
      float k = o == 0 ? 15.0 : 38.0, best = 0.0; vec2 q = vec2(az, el) * k, i = floor(q); vec3 m = vec3(0.0);
      for (int a = -1; a <= 1; a++) for (int b = -1; b <= 1; b++) {
        vec2 j = i + vec2(a, b), w = vec2(hash(j), hash(j + 71.3)), e = q - j - 0.15 - 0.7 * w; float y = (j.y + 0.15 + 0.7 * w.y) / k, x = (j.x + 0.15 + 0.7 * w.x) / k;
        float R = (0.55 + 0.45 * w.x) * smoothstep(-0.012, 0.03, peak(x) - y) * step(0.045 + 0.02 * sin(x * 3.0), y), z = R * R - dot(e, e); if (z > best) { best = z; m = vec3(e, sqrt(z)) / R; }
      }
      N += m * (o == 0 ? 1.0 : 0.75); body = max(body, smoothstep(0.0, 0.05, best));
    }
    if (body > 0.0) {
      vec3 L = normalize(vec3(clamp(atan(uSunDir.x, -uSunDir.z) - az, -1.2, 1.2), uSunDir.y - el, 0.35)); float up = clamp((el - 0.05) / 0.16, 0.0, 1.0), l = 0.5 + 0.5 * dot(normalize(N + vec3(0.0, 0.0, 0.2)), L);
      c = mix(c, mix(vec3(0.62, 0.84, 1.12), vec3(2.7, 2.6, 2.42), smoothstep(0.25, 0.95, l * (0.55 + 0.45 * up))) + 0.5 * g * g * g, body * smoothstep(0.03, 0.08, el) * 0.96);
    }
  }
  c += SUN * smoothstep(0.9992, 0.9995, g) * 4.0; return mix(c, hazeAt(vec3(d.x, 0.0, d.z)), smoothstep(0.07, -0.02, d.y) * 0.8);
}
