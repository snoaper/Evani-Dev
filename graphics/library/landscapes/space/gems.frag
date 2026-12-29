// Crystals side by side on a wall, eight by eight, and then it begins again: the sums of geode.frag, done once.
in vec2 vQ; out vec4 o;
void main() {
  vec2 q = vQ * 8.0, i = floor(q), f = q - i, to = vec2(0.0); float best = 9.0, next = 9.0, id = 0.0;
  for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) { vec2 g = vec2(float(x), float(y)); float h = h13(vec3(mod(i + g, 8.0), 5.0)); vec2 r = g + 0.5 + 0.42 * vec2(sin(h * 41.0), cos(h * 57.0)) - f; float k = max(abs(r.x), max(abs(r.x * 0.5 + r.y * 0.866), abs(r.x * 0.5 - r.y * 0.866))); if (k < best) { next = best; best = k; id = h; to = r; } else next = min(next, k); }
  float sect = floor((atan(to.y, to.x) / 6.2831853 + 1.0) * 6.0); o = vec4(h13(vec3(id, sect, 1.0)), h13(vec3(sect, id, 2.0)), id, smoothstep(0.0, 0.12, next - best) * 0.92 + 0.08);
}
