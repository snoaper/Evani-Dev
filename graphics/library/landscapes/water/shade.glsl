// Umbrellas and those under them. paint.x: 0 canopy, 1 pole, 2 lounger, 3 skin, 4 what they wear, 5 hat, 6 the paddle, 7 its stick. own.z: every other one, own.w: who.
vec4 look(Spot s) {
  float k = s.paint.x, id = s.own.w; vec3 v = normalize(uEye - s.p), n = dot(s.n, v) < 0.0 ? -s.n : s.n, a = vec3(0.85); float sun = sunlight(s.p, n), under = dot(s.n, v) < 0.0 ? 1.0 : 0.0;
  if (k < 0.5) {
    vec3 dye = s.own.z > 0.5 ? vec3(0.74, 0.03, 0.045) : vec3(0.02, 0.30, 0.52); a = mix(dye, vec3(0.93, 0.90, 0.83), step(0.5, fract(s.paint.y * 5.0))); a = mix(a, dye, step(0.9, s.paint.z));
    return vec4(under > 0.5 ? a * (SUN * 0.30 + UP) : lit(a, n, s.p, 1.0, 0.1, sun), 1.0);
  }
  if (k > 5.5 && k < 6.5) return vec4(letter(15.0, s.paint.yz).rgb * 1.7, 0.0);
  if (k < 1.5) a = vec3(0.90); else if (k < 2.5) a = mix(vec3(0.88, 0.86, 0.80), s.own.z > 0.5 ? vec3(0.95, 0.66, 0.10) : vec3(0.10, 0.52, 0.56), 0.55);
  else if (k < 3.5) { a = mix(mix(vec3(0.80, 0.46, 0.33), vec3(0.24, 0.12, 0.07), smoothstep(0.35, 0.9, id)), vec3(0.92, 0.30, 0.22), step(0.8, fract(id * 17.3)) * 0.6); if (s.paint.y > 0.5) a *= 0.95; }
  else if (k < 4.5) a = 0.5 + 0.45 * cos(6.2832 * (id * 3.7 + vec3(0.0, 0.33, 0.67))); else if (k < 5.5) a = vec3(0.80, 0.62, 0.32);
  return vec4(lit(a, n, s.p, 0.75, 0.15, max(sun, 0.25)), 1.0);
}
//@move
void move(inout vec3 p, inout vec3 n, vec3 q, vec4 at, vec4 own) {
  if (color.x < 5.5) return;
  // Up go the paddles when somebody comes past making a noise. They face whoever it is.
  float up = smoothstep(0.0, 1.0, (92.0 - distance(uEye.xz, at.xz) - 26.0 * fract(own.w * 7.0)) * 0.09), way = max(length(uEye.xz - p.xz), 1e-3); vec2 f = (uEye.xz - p.xz) / way; vec3 b = at.xyz + vec3(-0.95 * own.x - 1.45 * own.y, 0.0, -0.95 * own.y + 1.45 * own.x);
  p = b + vec3(f.y, 0.0, -f.x) * (position.z - 1.45) * 1.15 + vec3(0.0, position.y * 1.15 - 4.4 * (1.0 - up) + 0.12 * up * sin(uTime * 9.0 + own.w * 40.0), 0.0); if (color.x < 6.5) { p.xz += f * 0.08; if (normal.x < 0.0) p = b; } n = vec3(f.x, 0.0, f.y);
}
