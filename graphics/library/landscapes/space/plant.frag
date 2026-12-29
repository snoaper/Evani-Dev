precision highp float;
#include <elsewhere>
in vec3 vP; in vec3 vN; in vec2 vK; flat in vec2 vO; in float vFar;
out vec4 o;
void main() {
  vec3 n = normalize(vN), v = normalize(uEye - vP), lit = lamp(vO.x); if (dot(n, v) < 0.0) n = -n; lit = mix(lit, lit.gbr, step(0.80, vO.y) * 0.65); float beat = 0.80 + 0.20 * sin(uTime * 1.3 + vO.y * 50.0); vec3 c;
  if (vK.x > 0.5 && vK.x < 1.5) c = lit * (1.1 + 2.2 * vK.y) * beat * (0.65 + 0.5 * dot(n, v)) + 0.25 * lit.brg;
  else {
    float leaf = step(1.5, vK.x), y = vK.y; vec3 A = mix(vec3(0.045, 0.060, 0.075) + lit * 0.02, mix(vec3(0.02, 0.10, 0.13), vec3(0.16, 0.05, 0.22), vO.y) + lit * 0.05 * y, leaf); vec3 back = shine(vP, -n, 1.0, 1.0, 0.2);
    c = A * (shine(vP, n, 1.0, 1.0, 0.25) + leaf * back * 0.55) * (0.35 + 0.65 * y) + lit * leaf * (0.05 * y + 0.75 * pow(y, 5.0)) * beat + lit * (1.0 - leaf) * 0.22 * pow(y, 4.0);
  }
  o = vec4(air(c, vP), 1.0);
}
