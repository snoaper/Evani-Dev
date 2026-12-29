precision highp float;
#define CUT
#include <elsewhere>
in vec3 vP; in vec3 vN; in vec3 vD; in vec3 vQ; in float vH;
flat in vec4 vAt; flat in vec4 vSize; flat in vec4 vWay; flat in vec4 vSide; flat in vec4 vA; flat in vec4 vB;
out vec4 o;
float tunnel(vec3 p) {
  if (vA.w <= 0.0) return 9.0; vec3 a = vA.xyz, b = vB.w > 0.0 ? vB.xyz : vA.xyz, x = b - a; float t = clamp(dot(p - a, x) / max(dot(x, x), 1e-3), 0.0, 1.0);
  return length(p - a - x * t) - (max(vA.w, 3.0) + (texture(uNoise, p.xz * 0.12 + p.y * 0.07).r - 0.5) * 2.4);
}
/** Hollow. What everybody took for a planet is a stone with crystals in it, and somebody left a light on in the middle. */
void main() {
  float hole = tunnel(vP); if (hole < 0.0) discard;
  float s = vSize.w, R = vSize.x; vec3 v = normalize(vP - uEye), lit = lamp(s), gem = lit.brg * 0.55 + lit * 0.45, d = vD;
  // Crystals stand side by side on the wall: the nearest of the points in this cell of a cube and the ones round it.
  vec3 a = abs(d); float m = max(a.x, max(a.y, a.z)); vec3 u = d / m * (R * 0.21); vec3 q = a.x == m ? u.yzx : a.y == m ? u.zxy : u.xyz; vec2 i = floor(q.xy), f = q.xy - i; float best = 9.0, next = 9.0, id = 0.0; vec2 to = vec2(0.0);
  for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) { vec2 g = vec2(float(x), float(y)); float h = h13(vec3(i + g, q.z + vAt.w * 9.0)); vec2 r = g + 0.5 + 0.42 * vec2(sin(h * 41.0), cos(h * 57.0)) - f; float k = max(abs(r.x), max(abs(r.x * 0.5 + r.y * 0.866), abs(r.x * 0.5 - r.y * 0.866))); if (k < best) { next = best; best = k; id = h; to = r; } else next = min(next, k); }
  float edge = next - best, sect = floor((atan(to.y, to.x) / 6.2831853 + 1.0) * 6.0), face = h12(vec2(sect, id * 91.0)); vec3 n = normalize(-d + (h13(vec3(id, sect, 1.0)) - 0.5) * 0.8 * cross(d, vec3(0.3, 0.9, 0.2)) + (h13(vec3(sect, id, 2.0)) - 0.5) * 0.8 * vec3(d.y, -d.x, 0.1));
  vec3 heart = normalize(vAt.xyz - vP); float glow = max(dot(n, heart), 0.0);
  vec3 c = gem * (0.05 + 0.85 * glow * glow * (0.35 + 0.65 * face)) * (0.35 + 0.8 * id) + lit * smoothstep(0.55, 0.0, best) * 0.35 * id; c *= smoothstep(0.0, 0.10, edge) * 0.85 + 0.15; c += (gem + 0.4) * pow(max(dot(reflect(v, n), heart), 0.0), 24.0) * 2.4;
  // The light in the middle, as much of it as lies between here and the wall.
  vec3 w = vAt.xyz - uEye; float b = dot(w, v), near2 = max(dot(w, w) - b * b, 0.0), k = near2 / (R * R); c += mix(lit, vec3(1.0, 0.95, 0.85), 0.45) * (exp(-k * 260.0) * 7.0 + exp(-k * 26.0) * 0.75 + exp(-k * 5.0) * 0.13) * smoothstep(-0.2 * R, 0.2 * R, b);
  c = mix(c, lit * 0.9, smoothstep(1.1, 0.0, hole) * 0.8); o = vec4(air(c, vP), 1.0);
}
