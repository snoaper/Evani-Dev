precision highp float;
#include <moon>
in vec3 position;
uniform mat4 uVP; uniform vec3 uEye;
uniform vec4 uAt;    // middle, radius
uniform vec4 uWay;   // the way through, and how far it is open
out vec3 vP; out vec2 vQ;
void main() {
  vec3 x, y; float r = uAt.w;
#ifdef DISC
  x = normalize(vec3(uWay.z, 0.0, -uWay.x)); y = vec3(0.0, 1.0, 0.0);
#else
  // The bent light round it, always face on to you.
  vec3 f = normalize(uAt.xyz - uEye); x = normalize(cross(f, vec3(0.0, 1.0, 0.0))); y = cross(x, f); r *= 3.6;
#endif
  vQ = position.xy * (r / uAt.w); vP = uAt.xyz + (x * position.x + y * position.y) * r; gl_Position = uVP * vec4(bend(vP), 1.0);
#ifdef LENS
  gl_Position.z += 0.002 * gl_Position.w; // behind its own ring
#endif
}

