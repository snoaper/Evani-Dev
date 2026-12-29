
// Leaves by the ten thousand. paint: light that gets in, height in the crown, wood. own.z: which tree.
vec4 look(Spot s) {
  vec3 v = normalize(uEye - s.p), n = s.n; float d = distance(uEye, s.p), id = s.own.z; vec4 k = chip(s.p, n, 7.0), m = chip(s.p, n, 23.0);
  if (d < 5.0 + 6.0 * k.g) discard; // never in your face
  float lit = sunlight(s.p, n);
  if (s.paint.z > 0.5) return vec4(jungle(mix(vec3(0.05, 0.04, 0.03), vec3(0.15, 0.13, 0.1), k.r), n, s.p, 0.5, 0.2, lit), 1.0);
  if (abs(dot(n, v)) < 0.5 * smoothstep(0.42, 0.62, k.g) * (1.0 - smoothstep(180.0, 520.0, d))) discard; // no leaf edge is smooth
  n = bump(s.p, n, (k.g * 1.5 + k.a * 0.5) * (1.0 - smoothstep(120.0, 420.0, d)));
  float h = fract(id * 7.13), t = clamp(s.paint.x * 0.75 + (k.r - 0.5) * 0.9 + (m.g - 0.5) * 0.4, 0.0, 1.0);
  vec3 dark = mix(vec3(0.008, 0.04, 0.016), vec3(0.014, 0.05, 0.008), h), light = h < 0.3 ? vec3(0.035, 0.135, 0.045) : h < 0.6 ? vec3(0.09, 0.185, 0.024) : h < 0.85 ? vec3(0.055, 0.15, 0.02) : vec3(0.15, 0.17, 0.02);
  vec3 a = mix(dark, light, t);
  // One in a dozen is in flower.
  float f = fract(id * 91.7); if (f < 0.085) a = mix(a, f < 0.035 ? vec3(0.62, 0.30, 0.02) : f < 0.06 ? vec3(0.5, 0.07, 0.22) : vec3(0.42, 0.36, 0.42), smoothstep(0.35, 0.6, k.g * 0.6 + s.paint.x * 0.45) * 0.9);
  return vec4(leafy(a, n, s.p, s.paint.x * (0.45 + 0.55 * smoothstep(0.2, 0.6, k.g)), 0.22, lit), 1.0);
}
//@move
void move(inout vec3 p, inout vec3 n, vec3 q, vec4 at, vec4 own) { p.y = at.y + q.y * own.w; float t = uTime * 0.7 + own.z * 40.0; p.xz += vec2(sin(t + p.y * 0.05), cos(t * 0.8 + p.x * 0.05)) * 0.16; }
