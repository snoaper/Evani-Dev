precision highp float;
#include <elsewhere>
// ring.vert for a small chip: the light on the ice is worked out here.
in vec3 position; in vec4 aAt; in vec4 aWay; in vec4 aHoleA; in vec4 aHoleB;
uniform mat4 uVP;
out vec3 vP; out vec4 vK; out vec3 vW; out mediump vec4 vAir; out mediump vec3 vLa; out mediump vec4 vLb; flat out vec3 vL; flat out vec4 vA; flat out vec4 vB; flat out float vR;
void main() {
  float from = aWay.w, wide = aHoleB.w - from; vec3 n = aWay.xyz, x = normalize(vec3(n.y, -n.x, 0.0)), y = cross(n, x); float a = position.x * 6.2831853, r = from + wide * position.y;
  vP = aAt.xyz + (x * cos(a) + y * sin(a)) * r; vec3 v = uEye - vP; float far = length(v); v /= far; vK = vec4(position.x, position.y, r, far); vA = vec4(aHoleA.xyz, aHoleA.x > 9e5 ? -99.0 : aHoleA.w); vB = vec4(aHoleB.xyz, aHoleB.x > 9e5 ? -99.0 : aHoleA.w); vR = aAt.w; vW = aAt.xyz - vP; vAir = airy(vP);
  // How much of a sun comes back up off it, and how much comes through when it stands behind.
  vec3 c[2]; for (int i = 0; i < 2; i++) { vec3 l = uStars[i].xyz - vP; float q = dot(l, l), g; l *= inversesqrt(q); g = pow(max(dot(-v, l), 0.0), 9.0); c[i] = FIERCE * (uStars[i].w / (1.0 + q / 520000.0) * (0.24 + 0.34 * abs(dot(n, l)) + 1.1 * g)); }
  vL = normalize(uStars[0].xyz - aAt.xyz); vLa = c[0]; vLb = vec4(c[1] + DULL * (0.16 + 0.9 * pow(max(dot(-v, RED), 0.0), 7.0)) + vec3(0.10, 0.09, 0.15), mix(0.46, 0.93, smoothstep(12.0, 90.0, far)) * mix(1.0, 1.35, 1.0 - abs(dot(v, n)))); gl_Position = uVP * vec4(vP, 1.0);
}
