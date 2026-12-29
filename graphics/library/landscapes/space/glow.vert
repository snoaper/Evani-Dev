precision highp float;
#include <elsewhere>
in vec3 position;
in vec4 aAt;   // middle, radius
in vec4 aOwn;  // what sort, planet or sun, how far open
uniform mat4 uVP;
out vec2 vQ; out vec3 vP; flat out vec4 vAt; flat out vec4 vOwn;
void main() {
  vec3 w = uEye - aAt.xyz; float d = length(w); vec3 f = w / d, x = normalize(cross(abs(f.y) < 0.95 ? vec3(0.0, 1.0, 0.0) : vec3(1.0, 0.0, 0.0), f)), y = cross(f, x), c = aAt.xyz; float r = aAt.w, s;
  // The edge you see of a ball is a circle in front of its middle, and smaller.
  if (aOwn.y < 0.5) { float k = min(r / d, 0.995); c += f * r * k; r *= sqrt(1.0 - k * k); s = 1.42; } else s = max(8.0, d * 0.16 / r);
  vQ = position.xy * s; vP = c + (x * vQ.x + y * vQ.y) * r; vAt = vec4(aAt.xyz, r); vOwn = vec4(aOwn.xyz, s); gl_Position = uVP * vec4(vP, 1.0);
}
