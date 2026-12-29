precision highp float;
#include <light>
in vec3 position; in vec4 normal; in vec4 paint; in vec4 edge;
uniform mat4 uVP; uniform mat4 uShadowVP; uniform mat4 modelMatrix;
uniform vec4 uHub[7];     // the hubs of the windmills in their own place: where, and how large the sails are
uniform vec4 uHubTurn[7]; // which way the axle points (x, z), and how fast
#ifndef DARK
out vec3 vP; out vec3 vN; out vec3 vC; out vec4 vE; out vec2 vA; flat out float vK; flat out float vV;
#endif
void main() {
  float k = floor(paint.w * 255.0 + 0.5), lamp = floor(k / 32.0); k -= lamp * 32.0;
  vec3 p = position, n = normal.xyz;
  if (k > 25.5) { // sails: made lying round the origin, hung on their hub here
    int i = int(lamp); vec4 h = uHub[i], t = uHubTurn[i]; float a = uTime * t.z + float(i) * 1.7, c = cos(a), s = sin(a); lamp = 0.0;
    p.xy = vec2(p.x * c - p.y * s, p.x * s + p.y * c) * h.w; n.xy = vec2(n.x * c - n.y * s, n.x * s + n.y * c); p.z *= h.w;
    p = vec3(p.x * t.x - p.z * t.y, p.y, p.x * t.y + p.z * t.x) + h.xyz; n = vec3(n.x * t.x - n.z * t.y, n.y, n.x * t.y + n.z * t.x);
  }
  mat4 M = modelMatrix;
  // Quarter turns only. The bottom row, which would be 0 0 0 1, carries how much of the haze this place stands in.
  vec3 w = M[0].xyz * p.x + M[1].xyz * p.y + M[2].xyz * p.z + M[3].xyz;
#ifdef DARK
  gl_Position = uShadowVP * vec4(w, 1.0);
#else
  vP = w; vN = M[0].xyz * n.x + M[1].xyz * n.y + M[2].xyz * n.z; vC = paint.rgb * paint.rgb; vE = edge / 32.0; vA = vec2(normal.w, lamp / 7.0); vK = k; vV = M[0].w;
 #ifdef MIRROR
  // Upside down under the water, but as near as its surface: so it lies on the sea, and whatever stands in front hides it.
  vec4 c = uVP * vec4(w.x, -w.y, w.z, 1.0), d = uVP * vec4(mix(uEye, vec3(w.x, -w.y, w.z), uEye.y / max(uEye.y + w.y, 0.01)), 1.0);
  gl_Position = vec4(c.xy, (d.z / d.w - 0.000004 - 0.03 * (1.0 - c.z / c.w)) * c.w, c.w);
 #else
  gl_Position = uVP * vec4(w, 1.0);
 #endif
#endif
}
