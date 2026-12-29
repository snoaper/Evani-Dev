precision highp float;
#include <elsewhere>
// ice.vert for a small chip: a block is so small that all of it stands in the same light.
in vec3 position; in vec4 aBit;
uniform vec4 uRing; uniform vec4 uWay; uniform vec4 uHole[2]; uniform vec4 uHead;
uniform mat4 uVP; uniform float uClear;
out vec3 vP; out mediump vec4 vAir; out mediump vec3 vGlow; flat out mediump vec3 vA; flat out mediump vec4 vLa; flat out mediump vec3 vLb; flat out mediump vec3 vHalf;
void main() {
  vec3 n = uWay.xyz, x = normalize(vec3(n.y, -n.x, 0.0)), y = cross(n, x); float r = uHole[1].x + uWay.w * aBit.y;
  float a = (aBit.x + uTime * 0.0042 * (1.35 - 0.6 * aBit.y)) * 6.2831853; vec3 c = uRing.xyz + (x * cos(a) + y * sin(a)) * r + n * aBit.z * (0.5 + 0.7 * aBit.w * 0.5); float far = distance(c, uEye), s = aBit.w * smoothstep(300.0, 210.0, far) * smoothstep(2.0, 6.0, far) * step(uClear, far);
  if (uHole[0].w > 0.0 && distance(c, uHole[0].xyz) < 5.4 || distance(c, uHole[1].yzw) < 5.4) s = 0.0;
  if (s <= 0.0) { vP = vec3(0.0); vAir = vec4(0.0); vGlow = vA = vLb = vHalf = vec3(0.0); vLa = vec4(0.0); gl_Position = vec4(2.0, 2.0, 2.0, 1.0); return; }
  float k = aBit.x * 97.0, t = uTime * (0.25 + 0.5 * fract(k)) + k, hue = fract(k * 11.0); vec3 q = position * (vec3(0.7) + 0.65 * vec3(fract(k * 3.1), fract(k * 5.3), fract(k * 7.7))); q *= 0.82 + 0.36 * fract(dot(position, vec3(13.1, 7.7, 5.3)) * 3.7 + k); q.xy = mat2(cos(t), sin(t), -sin(t), cos(t)) * q.xy; q.yz = mat2(cos(k), sin(k), -sin(k), cos(k)) * q.yz;
  vP = c + q * s; gl_Position = uVP * vec4(vP, 1.0); vec3 v = normalize(uEye - c), l = uStars[0].xyz - c, m = uStars[1].xyz - c, w = uRing.xyz - c, e = normalize(q); float ll = dot(l, l), mm = dot(m, m); l *= inversesqrt(ll); m *= inversesqrt(mm);
  float b = dot(w, l), open = b < 0.0 ? 1.0 : smoothstep(uRing.w - 1.2, uRing.w + 1.2, sqrt(max(dot(w, w) - b * b, 0.0))), fr = pow(1.0 - clamp(dot(e, v), 0.0, 1.0), 4.0), g = uStars[0].w * open;
  vA = mix(vec3(0.30, 0.52, 0.80), vec3(0.82, 0.50, 0.42), step(0.74, hue)) * (0.75 + 0.5 * hue); vLa = vec4(l * (g / (1.0 + ll / 520000.0) * 1.0), g * 0.48); vLb = m * (uStars[1].w / (1.0 + mm / 520000.0) * 0.62); vHalf = normalize(l + v);
  vec3 h = uHead.xyz - vP; vGlow = haze(reflect(-v, e)) * (0.5 + 2.0 * fr) + vec3(0.02, 0.10, 0.15) + vA * vec3(9.0, 4.0, 1.4) * (uHead.w * max(dot(e, normalize(h)), 0.0) * 20.0 / (dot(h, h) + 24.0)); vAir = airy(vP);
}
