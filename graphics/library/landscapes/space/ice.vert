precision highp float;
#include <elsewhere>
in vec3 position;
in vec4 aBit;        // how far round, how far out, how high, how big
uniform vec4 uRing;  // middle, radius of the planet
uniform vec4 uWay;   // straight up from it, how wide it is
uniform vec4 uHole[2];
uniform mat4 uVP;
out vec3 vP; flat out vec2 vK;
void main() {
  vec3 n = uWay.xyz, x = normalize(vec3(n.y, -n.x, 0.0)), y = cross(n, x); float r = uHole[1].x + uWay.w * aBit.y;
  // What is further in goes round faster, as it should.
  float a = (aBit.x + uTime * 0.0042 * (1.35 - 0.6 * aBit.y)) * 6.2831853; vec3 c = uRing.xyz + (x * cos(a) + y * sin(a)) * r + n * aBit.z * (0.5 + 0.7 * aBit.w * 0.5); float far = distance(c, uEye), s = aBit.w * smoothstep(300.0, 210.0, far) * smoothstep(2.0, 6.0, far);
  if (uHole[0].w > 0.0 && distance(c, uHole[0].xyz) < 5.4 || distance(c, uHole[1].yzw) < 5.4) s = 0.0;
  // Each turns over in its own time, and no two are the same shape.
  float k = aBit.x * 97.0, t = uTime * (0.25 + 0.5 * fract(k)) + k; vec3 q = position * (vec3(0.7) + 0.65 * vec3(fract(k * 3.1), fract(k * 5.3), fract(k * 7.7))); q *= 0.82 + 0.36 * fract(dot(position, vec3(13.1, 7.7, 5.3)) * 3.7 + k); q.xy = mat2(cos(t), sin(t), -sin(t), cos(t)) * q.xy; q.yz = mat2(cos(k), sin(k), -sin(k), cos(k)) * q.yz;
  vP = c + q * s; vK = vec2(fract(k * 11.0), aBit.w); gl_Position = uVP * vec4(vP, 1.0);
}
