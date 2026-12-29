// Everything that is mostly air. own.z: 0 spray, 1 a bank of mist, 2 a ring of smoke. own.w: its own number.
float age(float id) { return fract(uTime / 30.0 + id); }
vec4 look(Spot s) {
  float kind = s.own.z, id = s.own.w, d = distance(uEye, s.p); vec3 v = (uEye - s.p) / max(d, 1e-3); vec2 q = s.q.xy * 2.0; float g = pow(max(dot(-v, uSunDir), 0.0), 3.0);
  if (kind > 1.5) {
    // Look through a tyre of smoke, in eight steps.
    float t = age(id), r = 0.115 + 0.05 * t, sum = 0.0, lit_ = 0.0; vec3 e = normalize(vec3(v.z, 0.0, -v.x)), u = cross(v, e); vec4 k = texture(uNoise, q * 0.23 + id * 3.0 + vec2(0.0, -uTime * 0.012)); q += (k.rb - 0.5) * (0.12 + 0.3 * t);
    for (int i = 0; i < 8; i++) { vec3 p = e * q.x + u * q.y + v * (float(i) / 3.5 - 1.0) * 0.98; float l = length(p.xz), w = length(vec2(l - 0.72, p.y)), m = smoothstep(r * 1.25, r * 0.3, w); sum += m; lit_ += m * (0.5 + 0.5 * dot(vec3(p.x / max(l, 0.1) * (l - 0.72), p.y, p.z / max(l, 0.1) * (l - 0.72)) / r, uSunDir)); }
    float a = clamp(sum * 0.42, 0.0, 1.0) * smoothstep(0.0, 0.05, t) * smoothstep(1.0, 0.55, t) * 0.94; vec3 c = mix(vec3(0.30, 0.36, 0.46), vec3(1.25, 1.20, 1.12), clamp(lit_ / max(sum, 0.01) * 0.75 + k.g * 0.4, 0.0, 1.0)); return vec4(mix(c, hazeAt(-v), far(s.p) * 0.8) * a, a);
  }
  vec4 k = texture(uNoise, s.q.xy * 0.45 + id * 7.0 + vec2(0.0, -uTime * (kind < 0.5 ? 0.07 : 0.006))); float a = smoothstep(1.0, 0.2, length(q) + (k.r - 0.5) * 0.9) * smoothstep(3.0, 22.0, d) * (kind < 0.5 ? 0.5 : 0.3);
  return vec4((TOP * 0.8 + SIDE * 0.5 + SUN * (0.12 + 0.25 * g)) * a, a);
}
//@move
void move(inout vec3 p, inout vec3 n, vec3 q, vec4 at, vec4 own) {
  vec3 c = at.xyz; float k = at.w, t;
  if (own.z > 1.5) { t = fract(uTime / 30.0 + own.w); c.y += 6.0 + 165.0 * (1.0 - (1.0 - t) * (1.0 - t) * 0.6 - 0.4 * (1.0 - t)); c.x += 26.0 * t * t; k *= 0.42 + 1.0 * sqrt(t); }
  else if (own.z < 0.5) { t = fract(uTime * 0.19 + own.w * 9.0); c.y += t * k * 0.7; k *= 0.6 + 0.7 * t; } else c.xz += vec2(sin(uTime * 0.012 + own.w * 9.0), 0.0) * 14.0;
  vec3 f = normalize(uEye - c), r = normalize(vec3(f.z, 0.0, -f.x) + vec3(1e-4, 0.0, 0.0)), u = cross(f, r); p = c + (r * position.x + u * position.y * (own.z > 0.5 && own.z < 1.5 ? 0.4 : 1.0)) * k; n = f;
}
