precision highp float;
#include <light>
#include <shadow>
in vec3 vP;
in vec3 vN;
in vec3 vC;
in vec3 vL;
in vec2 vF;
uniform vec4 uHead;
out vec4 o;
void main() {
  vec3 n = normalize(vN);
  float ao = mix(0.45, 1.0, smoothstep(0.35, 1.05, vL.y));
  vec3 c = surface(vC, n, vP, ao, vF.x, vF.y, sunlight(vP, n));
  vec3 hd = uHead.xyz - vP; c += vC * vec3(3.4, 1.5, 0.5) * uHead.w * max(dot(n, normalize(hd)), 0.0) * 40.0 / (dot(hd, hd) + 60.0);
  o = vec4(c, 0.0); // alpha 0: the speed blur leaves the car alone
}
