precision highp float;
#include <light>
#include <shade>
#include <parts>
in vec3 vP;
in vec2 vQ;
flat in vec3 vE;
flat in vec3 vR;
flat in vec4 vT;
flat in vec2 vS;
uniform sampler2D uNoise;
uniform vec4 uHead;
out vec4 o;
void main() {
  bool trunk = vS.y > 0.5;
  float n = texture(uNoise, vQ * 0.16 + vS.x * 7.0).g, r2 = dot(vQ, vQ);
  if (!trunk && r2 > 0.74 + (n - 0.5) * 1.15) discard;
#ifdef SHADOW
  o = vec4(0.0);
#else
  vec3 up = cross(vE, vR), s = trunk ? normalize(vR * vQ.x + vE * 0.6) : normalize(vR * vQ.x + up * vQ.y + vE * sqrt(max(1.0 - r2, 0.02)));
  vec3 p = trunk ? vP : vT.xyz + s * vT.w, b = normalize(s + vec3(n - 0.5, (n - 0.5) * 1.4, 0.5 - n) * 0.9);
  float k = fract(vS.x * 23.0);
  vec3 a = k < 0.07 ? mix(vec3(0.75, 0.32, 0.4), vec3(0.86, 0.52, 0.55), n) : k < 0.16 ? mix(vec3(0.5, 0.2, 0.03), vec3(0.72, 0.36, 0.05), n)
    : mix(mix(vec3(0.055, 0.14, 0.035), vec3(0.12, 0.24, 0.05), fract(vS.x * 11.0)), vec3(0.24, 0.34, 0.08), smoothstep(0.35, 0.75, n));
  if (trunk) a = vec3(0.13, 0.085, 0.055);
  float lit = shade(p, s), ao = mix(0.35, 1.0, smoothstep(-0.9, 0.7, s.y)) * mix(0.6, 1.1, n);
  vec3 c = surface(a * uCity.w, b, p, ao, 0.05, 0.02, lit);
  // Low sun comes through the leaves.
  float back = max(dot(-vE, uSunDir), 0.0);
  if (!trunk) c += a * uSunCol * uCity.w * back * back * 0.55 * smoothstep(0.2, 0.95, r2) * (0.4 + 0.6 * smoothstep(uHour.z - 26.0, uHour.z + 10.0, p.y));
  c += a * (uLamp * uCity.x * (0.7 - 0.6 * s.y) + fire(p, s));
  vec3 hd = uHead.xyz - p; c += a * vec3(3.4, 1.5, 0.5) * uHead.w * 26.0 / (dot(hd, hd) + 24.0);
  o = vec4(applyFog(c, p), 1.0);
#endif
}
