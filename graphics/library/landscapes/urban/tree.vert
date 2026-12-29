precision highp float;
#include <light>
// A tree is a ball of leaves on a stick, drawn as two cards that turn to face whoever is looking: the rider, or the light when it casts a shadow.
in vec3 position;  // x y -1..1, z: 0 crown, 1 trunk
in vec4 aTree;     // foot, seed
uniform mat4 uVP;
uniform mat4 uShadowVP;
out vec3 vP;
out vec2 vQ;
flat out vec3 vE;  // towards the eye
flat out vec3 vR;
flat out vec4 vT;  // middle of the crown, radius
flat out vec2 vS;  // seed, trunk
void main() {
  float s = aTree.w, r = 2.1 + 1.5 * fract(s * 7.1), stem = 1.7 + 1.1 * fract(s * 3.3);
  vec3 m = aTree.xyz + vec3(0.0, stem + r * 0.92, 0.0);
#ifdef SHADOW
  vec3 e = uSunDir;
#else
  vec3 e = normalize(uEye - m);
#endif
  vec3 x = cross(vec3(0.0, 1.0, 0.0), e); x = dot(x, x) < 1e-4 ? vec3(1.0, 0.0, 0.0) : normalize(x);
  vec3 y = cross(e, x), p;
  if (position.z < 0.5) p = m + (x * position.x + y * position.y) * r * 1.12;
  else p = aTree.xyz + x * position.x * (0.16 + 0.04 * r) + vec3(0.0, (position.y * 0.5 + 0.5) * (stem + r * 0.5), 0.0);
  vP = p; vQ = position.xy * 1.12; vE = e; vR = x; vT = vec4(m, r); vS = vec2(s, position.z);
#ifdef SHADOW
  gl_Position = uShadowVP * vec4(p, 1.0);
#else
  gl_Position = uVP * vec4(p, 1.0);
#endif
}
