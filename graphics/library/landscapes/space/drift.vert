precision highp float;
#include <elsewhere>
in vec3 position; in vec3 normal;
in vec3 kind;  // 0 the lamp in its chest, 1 skin, 2 fins and tail, 3 a thread; round it or across it; along it
in vec4 aAt;   // middle, half its length
in vec4 aGo;   // the way it swims, its colour
in vec4 aUp;   // up, where it is in its stroke
uniform mat4 uVP;
out vec3 vP; out vec3 vN; out vec3 vK; out vec3 vL; flat out float vTint; out float vFar;
void main() {
  float t = uTime * 0.95 + aUp.w; vec3 q = position, n = normal;
  if (kind.x > 2.5) { float s = kind.z; q.y += 0.16 * s * sin(t * 1.1 - s * 5.0 + kind.y * 0.8); q.x += 0.12 * s * sin(t * 0.8 - s * 4.0 + kind.y * 1.7); }
  else if (kind.x > 1.5 && position.z < 0.75) { float s = kind.z; q.y += 0.40 * s * s * sin(t - s * 1.5) + 0.05 * s * sin(t * 2.0 - s * 5.0); q.z += 0.06 * s * cos(t - s * 1.2); q.x *= 1.0 - 0.10 * s * abs(sin(t - s * 1.5)); n = normalize(vec3(-0.6 * s * sin(t - s * 1.5) * sign(q.x), 1.0, 0.0)); }
  // The whole of it bends, most of all at the tail.
  float z = max(q.z + 0.35, 0.0), w = z * z * 0.085; q.y += w * sin(t - q.z * 1.6); n = normalize(n + vec3(0.0, 0.0, -0.17 * z * sin(t - q.z * 1.6)) * n.y);
  vec3 f = aGo.xyz, up = aUp.xyz, x = cross(f, up); float s = aAt.w; vP = aAt.xyz + (x * q.x + up * q.y - f * q.z) * s; vN = normalize(x * n.x + up * n.y - f * n.z); vK = kind; vL = position; vTint = aGo.w; vFar = distance(vP, uEye); gl_Position = uVP * vec4(vP, 1.0);
}
