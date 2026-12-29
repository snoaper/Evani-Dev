precision highp float;
#include <elsewhere>
// plant.vert for a small chip: leaves are narrow, so their light is worked out at their edges.
in vec3 position; in vec3 normal; in vec2 kind; in vec4 aAt; in vec4 aUp;
uniform mat4 uVP; uniform float uClear;
out mediump vec3 vA; out mediump vec3 vB; out mediump vec3 vG; out mediump float vY;
void main() {
  vec3 u = aUp.xyz, x = normalize(cross(u, abs(u.y) < 0.9 ? vec3(0.0, 1.0, 0.0) : vec3(1.0, 0.0, 0.0))), z = cross(x, u); float r = fract(aUp.w) / 0.98, a = r * 40.0, c = cos(a), s = sin(a); vec3 e = x * c + z * s, f = z * c - x * s;
  float far = distance(aAt.xyz, uEye), size = aAt.w * smoothstep(400.0, 330.0, far) * (0.75 + 0.25 * r); vec3 q = position; size *= step(uClear, distance(uEye, aAt.xyz + u * clamp(dot(uEye - aAt.xyz, u), 0.0, size)) - size * 0.5 * step(0.01, uClear));
  vec3 p = aAt.xyz + (e * q.x + u * q.y + f * q.z) * size, n = normalize(e * normal.x + u * normal.y + f * normal.z);
  float h = position.y * position.y; p += (e * sin(uTime * 0.9 + a) + f * cos(uTime * 0.7 + a * 1.3)) * 0.07 * h * size; vec3 w = p - uEye; w -= u * dot(w, u); float d = length(p - uEye); p += w / max(length(w), 0.3) * smoothstep(13.0, 2.0, d) * position.y * size * 0.40;
  vec3 v = normalize(uEye - p), lit = lamp(floor(aUp.w)); if (dot(n, v) < 0.0) n = -n; lit = mix(lit, lit.gbr, step(0.80, r) * 0.65); float beat = 0.80 + 0.20 * sin(uTime * 1.3 + r * 50.0); vec4 air = airy(p);
  if (kind.x > 0.5 && kind.x < 1.5) { float k = beat * (0.65 + 0.5 * dot(n, v)); vA = lit * 1.1 * k + 0.25 * lit.brg; vB = lit * 2.2 * k; vG = vec3(0.0); }
  else {
    float leaf = step(1.5, kind.x); vec3 a1 = beam(p, 0), b1 = beam(p, 1), A = mix(vec3(0.045, 0.060, 0.075) + lit * 0.02, mix(vec3(0.02, 0.10, 0.13), vec3(0.16, 0.05, 0.22), r) + lit * 0.03, leaf), S = A * (shine(n, a1, b1) + FIERCE * (0.15 * (length(a1) + length(b1))) + leaf * 0.55 * shine(-n, a1, b1));
    vA = S * 0.35; vB = S * 0.65 + lit * (leaf * 0.05 * beat); vG = lit * mix(0.22, 0.75 * beat, leaf);
  }
  vA = vA * air.w + air.rgb; vB *= air.w; vG *= air.w; vY = kind.y; gl_Position = uVP * vec4(p, 1.0);
}
