precision highp float;
#include <elsewhere>
in vec3 position;
in vec4 aAt;    // middle, seed
in vec4 aSize;  // radius, -, -, what it is made of
in vec4 aWay;   // which way its pole points
in vec4 aSide;  // its ring: from here to here, or nothing
uniform mat4 uVP;
out vec3 vP; out vec3 vN; out vec3 vD; out vec3 vQ; out vec2 vH;
flat out vec4 vAt; flat out vec4 vSize; flat out vec4 vWay; flat out vec4 vSide;
#ifdef CUT
in vec4 aHoleA; in vec4 aHoleB;
flat out vec4 vA; flat out vec4 vB;
#endif
float lump(vec3 p) { vec3 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f);
  return mix(mix(mix(h13(i), h13(i + vec3(1,0,0)), f.x), mix(h13(i + vec3(0,1,0)), h13(i + vec3(1,1,0)), f.x), f.y), mix(mix(h13(i + vec3(0,0,1)), h13(i + vec3(1,0,1)), f.x), mix(h13(i + vec3(0,1,1)), h13(i + vec3(1,1,1)), f.x), f.y), f.z); }
/** Highland or lowland, 0 to 1: the big shapes that make one planet different from the next. */
float country(vec3 q) { return smoothstep(0.30, 0.70, lump(q * 0.034 + 7.0) * 0.72 + lump(q * 0.085 + 1.0) * 0.28); }
/** Hills, and here and there a hollow: metres above the ground the rules know about. */
float relief(vec3 q) { float a = lump(q * 0.082), b = lump(q * 0.23 + 3.0), r = 1.0 - abs(2.0 * a - 1.0); return (r * r * 1.3 + b * 0.9) * (0.45 + 0.55 * country(q)) - 1.35 + 0.35 * country(q); }
void main() {
  float R = aSize.x; vec3 d = normalize(position), q = d * R + fract(aAt.w * vec3(7.31, 13.7, 29.1)) * 190.0; float h = relief(q);
  vec3 t = normalize(cross(d, abs(d.y) < 0.9 ? vec3(0.0, 1.0, 0.0) : vec3(1.0, 0.0, 0.0))), b = cross(d, t); const float E = 1.4;
  vN = normalize(d - (t * (relief(q + t * E) - h) + b * (relief(q + b * E) - h)) / E);
  vP = aAt.xyz + d * (R + h); vD = d; vQ = q; vH = vec2(h, country(q)); vAt = aAt; vSize = aSize; vWay = aWay; vSide = aSide;
#ifdef CUT
  vA = aHoleA; vB = aHoleB;
#endif
  gl_Position = uVP * vec4(vP, 1.0);
}
