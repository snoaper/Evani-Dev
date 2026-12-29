
float block(vec2 p, vec2 h, float w) { vec2 d = abs(p) - h; return 1.0 - smoothstep(-w, w, max(d.x, d.y)); }
/** A frieze of nobody in particular: spirals, steps, and open mouths. */
float relief(vec2 q, float seed) {
  vec2 i = floor(q), f = fract(q) - 0.5; float h = hash(i + floor(seed * 50.0)), r = length(f); f.x *= h < 0.5 ? 1.0 : -1.0;
  float a = h < 0.45 ? smoothstep(0.06, 0.12, abs(fract(r * 3.2 - atan(f.y, f.x) * 0.159) - 0.5)) : h < 0.75 ? step(0.0, sin((max(abs(f.x), abs(f.y))) * 26.0)) : 1.0 - block(f - vec2(0.0, -0.12), vec2(0.26, 0.14), 0.02) - block(vec2(abs(f.x) - 0.2, f.y - 0.2), vec2(0.09, 0.05), 0.02);
  return a * block(f, vec2(0.43), 0.03);
}
vec3 look(Spot s) {
  vec3 q = s.q, n = s.n, a = vec3(0.2); float kind = floor(s.style + 0.5), ao = 1.0, gloss = 0.2, w = max(length(fwidth(q)) * 0.7, 0.01); vec4 k = chip(s.p, n, 11.0); bool up = n.y > 0.6, broad = abs(q.z) > s.b - 0.05 && abs(n.y) < 0.6; vec2 f = up ? q.xz : vec2(broad ? q.x : q.z, q.y);
  if (kind < 11.5) {
    vec2 g = f / vec2(3.4, 1.9); g.x += step(1.0, mod(floor(g.y), 2.0)) * 0.5; vec2 e = abs(fract(g) - 0.5); float joint = smoothstep(0.43, 0.49, max(e.x, e.y)), h = 0.0;
    a = mix(vec3(0.15, 0.14, 0.11), vec3(0.4, 0.35, 0.27), hash(floor(g) + s.seed) * 0.45 + k.r * 0.55); h -= joint * 0.25;
    if (kind > 10.5 && !up) { float z = s.v > 0.0 || s.u > 1.5 ? 5.5 : 4.2, c = relief(vec2(f.x / z + 0.5, f.y / z), s.seed) * (1.0 - smoothstep(0.08, 0.35, w / z)); h += c * 0.45; a *= 0.6 + 0.5 * c; }
    n = bump(s.p, n, h + k.a * 0.12); float drip = texture(uNoise, vec2(f.x / 9.0 + s.seed, f.y / 60.0)).g, moss = smoothstep(0.45, 0.72, (up ? 0.62 : 0.12) + k.g * 0.5 + joint * 0.15 + drip * 0.22);
    a *= 1.0 - 0.45 * smoothstep(0.5, 0.75, drip); a = mix(a, mix(vec3(0.02, 0.06, 0.012), vec3(0.09, 0.16, 0.022), k.a), moss); ao = 1.0 - 0.5 * joint; gloss = 0.3 * (1.0 - moss);
  } else if (kind < 12.5) { a = mix(vec3(0.11, 0.07, 0.04), vec3(0.3, 0.2, 0.12), texture(uNoise, vec2(q.x / 9.0 + s.seed * 5.0, q.z / 2.0)).g) * (0.45 + 0.55 * smoothstep(0.0, 0.12, abs(abs(q.x) - s.a))); }
  else if (kind < 13.5) {
    sharp = 1.0; if (broad) { a = letter(s.u, signUv(s)).rgb; float rot = smoothstep(0.62, 0.8, k.g * 0.7 + 0.35 * (1.0 - smoothstep(0.0, 1.2, q.y))); a = mix(a * 0.92, vec3(0.05, 0.1, 0.025), rot); gloss = 0.35; } else a = vec3(0.3);
  } else a = mix(vec3(0.1, 0.075, 0.05), vec3(0.24, 0.18, 0.12), k.r);
  return jungle(a, n, s.p, ao, gloss, s.lit) + (kind > 12.5 && kind < 13.5 ? a * 0.22 : vec3(0.0));
}
vec3 core(Spot s) { float k = chip(s.p, s.n, 7.0).r; return jungle(s.style > 11.5 ? vec3(0.42, 0.26, 0.12) * (0.6 + k * 0.6) : vec3(0.3, 0.25, 0.18) * (0.5 + k), s.n, s.p, 0.8, 0.1, 0.0); }
