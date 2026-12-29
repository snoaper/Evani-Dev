
// The inside of a hole in the ground. own.z: 0 the shaft you come up, 1 the drain of the pool, 2 what blocks it. own.w: how deep, or how far open.
vec4 look(Spot s) {
  float kind = s.own.z, y = s.q.y;
  if (kind > 1.5) {
    if (s.paint.x > 0.7) { vec4 t = letter(9.0, s.paint.yz); return vec4(jungle(t.rgb, vec3(0.0, 1.0, 0.0), s.p, 1.0, 0.2, 0.0) + t.rgb * 0.3, 0.0); }
    vec4 k = chip(s.p, s.n, 5.0); vec3 a = mix(vec3(0.07, 0.05, 0.035), vec3(0.24, 0.17, 0.11), k.g); a = mix(a, vec3(0.04, 0.1, 0.015), smoothstep(0.4, 0.8, s.n.y * 0.6 + k.r * 0.5)); return vec4(jungle(a, s.n, s.p, 0.7, 0.5, sunlight(s.p, s.n)), 1.0);
  }
  float a = atan(s.q.z, s.q.x) * 0.31831;
  if (kind > 0.5) {
    vec4 k = texture(uNoise, vec2(a * 2.0 - uTime * 0.16 + y * 0.9, y * 0.7 + uTime * 0.4)); vec3 c = mix(vec3(0.05, 0.16, 0.15), vec3(0.75, 0.9, 0.88), smoothstep(0.4, 0.75, k.g)) * (uSkyTop * 0.7 + 0.2);
    return vec4(mix(c, vec3(0.35, 2.3, 2.5) * (0.8 + 0.5 * k.r), smoothstep(0.85, 0.05, y)), 1.0); // turquoise and warm, a long way down
  }
  vec4 k = chip(s.p, s.n, 13.0); vec3 rock = mix(vec3(0.05, 0.04, 0.034), vec3(0.2, 0.15, 0.11), k.r), leaf = mix(vec3(0.015, 0.06, 0.012), vec3(0.09, 0.2, 0.03), k.a);
  vec3 c = mix(leaf, rock, smoothstep(0.35, 0.55, k.b - y * 0.35 + 0.1)), day = mix(vec3(1.7, 0.4, 0.08), uSkyTop * 1.3 + uSunCol * 0.12, smoothstep(0.0, 0.5, y)); return vec4(c * day * (0.12 + 1.1 * y * y + 0.5 * (1.0 - y)), 1.0);
}
//@move
void move(inout vec3 p, inout vec3 n, vec3 q, vec4 at, vec4 own) {
  if (own.z > 1.5) { // logs drift apart, and the notice goes down with its pool
    float o = own.w; if (color.x > 0.7) { vec2 e = normalize(uEye.xz - at.xz + 1e-3); p = at.xyz + vec3(position.x * e.y + position.z * e.x, position.y - o * 14.0, -position.x * e.x + position.z * e.y); return; }
    p.y += sin(uTime * 0.9 + color.y * 40.0) * 0.18 - o * 1.2; p.xz += vec2(cos(color.y * 44.0), sin(color.y * 44.0)) * o * 17.0; return;
  }
  float y = position.y, k = textureLod(uNoise, vec2(atan(position.z, position.x) * 0.31831, y * 0.8), 0.0).r, r = own.z < 0.5 ? 1.0 + 0.16 * k * (1.0 - y * 0.4) : 0.72 + 0.29 * y * y; p = vec3(at.x + q.x * r, at.y + (y - 1.0) * own.w, at.z + q.z * r);
}
