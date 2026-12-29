precision highp float;
#include <elsewhere>
in vec3 vP; in mediump vec4 vAir; in mediump vec3 vGlow; flat in mediump vec3 vA; flat in mediump vec4 vLa; flat in mediump vec3 vLb; flat in mediump vec3 vHalf;
out vec4 o;
// A block of ice.
void main() {
  mediump vec3 n = normalize(cross(dFdx(vP), dFdy(vP))); highp vec3 g = n - vHalf;
  mediump vec3 c = vA * (FIERCE * (max(dot(n, vLa.xyz) * 0.8 + 0.2 * vLa.w * 2.08, 0.0) + max(dot(n, vLb), 0.0)) + dusk(n)) * 0.9 + FIERCE * (vLa.w * exp2(-29.0 * dot(g, g))) + vGlow; o = vec4(c * vAir.w + vAir.rgb, 1.0);
}
