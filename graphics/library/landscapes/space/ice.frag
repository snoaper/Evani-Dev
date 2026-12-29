precision highp float;
#include <elsewhere>
uniform vec4 uRing; uniform vec4 uHead;
in vec3 vP; flat in vec2 vK;
out vec4 o;
float shade(vec3 s) { vec3 l = normalize(s - vP), w = uRing.xyz - vP; float b = dot(w, l); return b < 0.0 ? 1.0 : smoothstep(uRing.w - 1.2, uRing.w + 1.2, sqrt(max(dot(w, w) - b * b, 0.0))); }
void main() {
  vec3 n = normalize(cross(dFdx(vP), dFdy(vP))), v = normalize(uEye - vP), A = mix(vec3(0.30, 0.52, 0.80), vec3(0.82, 0.50, 0.42), step(0.74, vK.x)) * (0.75 + 0.5 * vK.x); float a = shade(uStars[0].xyz), b = shade(uStars[1].xyz), fr = pow(1.0 - clamp(dot(n, v), 0.0, 1.0), 4.0);
  vec3 c = A * shine(vP, n, a, b, 0.25) * 0.9 + min(glint(vP, n, v, a, 40.0) * 0.5, vec3(2.5)) + haze(reflect(-v, n)) * (0.5 + 2.0 * fr) + vec3(0.02, 0.10, 0.15); vec3 w = uHead.xyz - vP; c += A * vec3(9.0, 4.0, 1.4) * uHead.w * max(dot(n, normalize(w)), 0.0) * 20.0 / (dot(w, w) + 24.0); o = vec4(air(c, vP), 1.0);
}
