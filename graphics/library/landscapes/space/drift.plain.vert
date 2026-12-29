precision highp float;
#include <elsewhere>
// drift.vert for a small chip, with the light on its skin.
in vec3 position; in vec3 normal; in vec3 kind; in vec4 aAt; in vec4 aGo; in vec4 aUp;
uniform mat4 uVP;
out vec3 vK; out vec3 vL; out mediump vec4 vAir; out mediump vec4 vShine; out vec3 vHalf; flat out vec2 vBeat; flat out mediump vec3 vA; flat out mediump vec3 vB; // vShine: light, and how much it faces you
void main() {
  float t = uTime * 0.95 + aUp.w; vec3 q = position, n = normal;
  if (kind.x > 2.5) { float s = kind.z; q.y += 0.16 * s * sin(t * 1.1 - s * 5.0 + kind.y * 0.8); q.x += 0.12 * s * sin(t * 0.8 - s * 4.0 + kind.y * 1.7); }
  else if (kind.x > 1.5 && position.z < 0.75) { float s = kind.z; q.y += 0.40 * s * s * sin(t - s * 1.5) + 0.05 * s * sin(t * 2.0 - s * 5.0); q.z += 0.06 * s * cos(t - s * 1.2); q.x *= 1.0 - 0.10 * s * abs(sin(t - s * 1.5)); n = normalize(vec3(-0.6 * s * sin(t - s * 1.5) * sign(q.x), 1.0, 0.0)); }
  float z = max(q.z + 0.35, 0.0), w = z * z * 0.085; q.y += w * sin(t - q.z * 1.6); n = normalize(n + vec3(0.0, 0.0, -0.17 * z * sin(t - q.z * 1.6)) * n.y);
  vec3 f = aGo.xyz, up = aUp.xyz, x = cross(f, up), p = aAt.xyz + (x * q.x + up * q.y - f * q.z) * aAt.w, m = normalize(x * n.x + up * n.y - f * n.z), v = uEye - p; float far = length(v), tint = aGo.w, T = uTime + tint * 30.0; v /= far;
  vA = mix(vec3(0.04, 0.55, 0.85), vec3(0.62, 0.13, 0.85), smoothstep(0.35, 0.75, tint)); vB = mix(vec3(1.0, 0.50, 0.14), vec3(0.20, 1.0, 0.62), step(0.62, fract(tint * 7.0)));
  float facing = dot(m, v); vec3 e = facing < 0.0 ? -m : m, a1 = beam(p, 0), b1 = beam(p, 1); vShine = vec4((shine(e, a1, b1) + FIERCE * 0.28 * (length(a1) + length(b1))) * vA * 0.14, facing); vHalf = normalize(normalize(a1 + 1e-6) + v) - e;
  vK = kind; vL = position; vBeat = vec2(0.70 + 0.30 * sin(T * 1.5), mod(T * 2.0, 6.2831853)); float k = smoothstep(1.0, 5.0, far); vAir = airy(p) * vec4(k, k, k, k); vAir.w += k * 2.0; gl_Position = uVP * vec4(p, 1.0);
}
