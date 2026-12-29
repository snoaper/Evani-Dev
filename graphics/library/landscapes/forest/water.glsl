
// Falling water, spray, and the mist that lies about. own.z: 0 the falls, 1 a cloud of spray, 2 a bank of mist, 3 a shaft of sun. own.w: its own number.
vec4 look(Spot s) {
  float kind = s.own.z, id = s.own.w, d = distance(uEye, s.p); vec3 v = (s.p - uEye) / max(d, 1e-3); float g = pow(max(dot(v, uSunDir), 0.0), 4.0);
  if (kind < 0.5) {
    float x = s.paint.x, y = s.paint.y, fall = y * y * 0.35 + y * 0.65; // 0 at the lip, 1 in the pool
    vec4 a = texture(uNoise, vec2(x * 1.7, fall * 0.8 - uTime * 0.23)), b = texture(uNoise, vec2(x * 5.0 + 0.3, fall * 1.7 - uTime * 0.47)); float side = min(x, 1.0 - x), rag = smoothstep(0.0, 0.16, side + (a.g - 0.5) * 0.2 * (0.3 + y));
    float body = clamp(0.62 + 0.75 * (a.g - 0.36) + 0.5 * (b.g - 0.45) - 0.12 * y, 0.0, 1.0), alpha = rag * smoothstep(0.12, 0.5, body) * (0.97 - 0.2 * y) * smoothstep(2.0, 12.0, d);
    vec3 c = mix(vec3(0.30, 0.42, 0.46), vec3(1.0, 1.02, 1.0), smoothstep(0.25, 0.9, body)) * (uSkyTop * 0.62 + uSkySide * 0.35 + uSunCol * (0.05 + 0.22 * g));
    return vec4(fog(c, s.p) * alpha, alpha);
  }
  float r = length(s.q.xy) * 2.0;
  if (kind < 2.5) {
    vec4 a = texture(uNoise, s.q.xy * 0.42 + id * 7.0 + vec2(0.0, -uTime * (kind < 1.5 ? 0.06 : 0.006))); float soft = smoothstep(1.0, 0.25, r + (a.r - 0.5) * 0.8) * smoothstep(6.0, 34.0, d) * (kind < 1.5 ? 0.36 : 0.30 * smoothstep(520.0, 260.0, d));
    vec3 c = hazeAt(v) * 0.75 + uSkyTop * 0.26 + uSunCol * 0.13 * g + 0.1; return vec4(c * soft, soft);
  }
  float x = s.paint.x, y = s.paint.y, dust = 0.6 + 0.7 * texture(uNoise, vec2(x * 0.3 + id, y * 0.9 - uTime * 0.01)).g, across = sin(3.14159 * x);
  return vec4(vec3(1.0, 0.72, 0.34) * 0.2 * across * across * smoothstep(0.0, 0.3, y) * smoothstep(1.0, 0.55, y) * dust * smoothstep(8.0, 40.0, d) * smoothstep(330.0, 200.0, d), 0.0);
}
//@move
void move(inout vec3 p, inout vec3 n, vec3 q, vec4 at, vec4 own) {
  if (own.z < 0.5) return;
  if (own.z < 2.5) {
    vec3 c = at.xyz; float t = uTime * (own.z < 1.5 ? 0.22 : 0.012) + own.w * 9.0; if (own.z < 1.5) { t = fract(t); c.y += t * at.w * 0.9; } else c.xz += vec2(sin(t), cos(t * 0.7)) * 24.0;
    vec3 f = normalize(uEye - c), r = normalize(vec3(f.z, 0.0, -f.x) + vec3(1e-4, 0.0, 0.0)), u = cross(f, r); float k = own.z < 1.5 ? 0.6 + 0.7 * t : 1.0; p = c + (r * position.x + u * position.y * (own.z < 1.5 ? 1.0 : 0.36)) * at.w * k; n = f; return;
  }
  // Steeper than the sun really stands: they have to reach the ground between the trees.
  vec3 a = normalize(vec3(uSunDir.x, length(uSunDir.xz) * 0.72, uSunDir.z)), w = normalize(cross(a, uEye - at.xyz)); p = at.xyz + a * position.y * at.w + w * position.x * at.w * (0.09 + 0.09 * own.w); n = w;
}
