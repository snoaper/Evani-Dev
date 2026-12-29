precision highp float;
#include <elsewhere>
// globe.vert for a small chip: the same hills, and at every corner all of the light that nobody can tell from light worked out for each pixel.
in vec3 position;
in vec4 aAt;    // middle, seed
in vec4 aSize;  // radius, where its back begins (metres towards you from its middle), -, what it is made of
in vec4 aWay;   // which way its pole points
in vec4 aSide;  // its ring: from here to here, or nothing
uniform mat4 uVP; uniform vec4 uHead;
#ifdef INSIDE
out vec3 vP; out vec3 vD; out mediump vec4 vAir; flat out vec4 vAt; flat out mediump vec3 vLamp; flat out mediump vec3 vGem; flat out float vWall;
#else
out vec3 vP; out mediump vec4 vN; out vec4 vQ; out mediump vec4 vH; out mediump vec4 vAir; out mediump vec4 vA1; out mediump vec3 vB1; out mediump vec3 vW; out mediump vec3 vWet; out vec3 vHalf; out vec4 vRing; flat out mediump vec3 vLamp; flat out vec4 vSide;
#endif
#ifdef CUT
in vec4 aHoleA; in vec4 aHoleB;
flat out vec4 vA; flat out vec4 vB;
#endif
float lump(vec3 p) { vec3 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f);
  return mix(mix(mix(h13(i), h13(i + vec3(1,0,0)), f.x), mix(h13(i + vec3(0,1,0)), h13(i + vec3(1,1,0)), f.x), f.y), mix(mix(h13(i + vec3(0,0,1)), h13(i + vec3(1,0,1)), f.x), mix(h13(i + vec3(0,1,1)), h13(i + vec3(1,1,1)), f.x), f.y), f.z); }
float country(vec3 q) { return smoothstep(0.30, 0.70, lump(q * 0.034 + 7.0) * 0.72 + lump(q * 0.085 + 1.0) * 0.28); }
/** Hills, where the land is c. */
float relief(vec3 q, float c) { float a = lump(q * 0.082), b = lump(q * 0.23 + 3.0), r = 1.0 - abs(2.0 * a - 1.0); return (r * r * 1.3 + b * 0.9) * (0.45 + 0.55 * c) - 1.35 + 0.35 * c; }
void main() {
  float R = aSize.x, s = aSize.w; vec3 d = normalize(position), q = d * R + fract(aAt.w * vec3(7.31, 13.7, 29.1)) * 190.0, at = aAt.xyz; vLamp = lamp(s);
#ifdef CUT
  vA = aHoleA; vB = aHoleB;
#endif
#ifdef INSIDE
  float h = relief(q, country(q)); vP = at + d * (R + h); vD = d; vAt = vec4(at, R); vAir = airy(vP); vWall = floor(aAt.w * 90.0) * 0.37;
  vGem = s < 0.5 ? vec3(0.42, 0.06, 0.95) : s < 1.5 ? vec3(0.01, 0.55, 0.80) : s < 2.5 ? vec3(0.06, 0.16, 1.05) : s < 3.5 ? vec3(1.05, 0.13, 0.04) : s < 4.5 ? vec3(0.02, 0.70, 0.30) : vec3(1.0, 0.07, 0.42);
#else
#ifdef CUT
  if (vA.w <= 0.0) vA.w = -99.0; if (vB.w <= 0.0) vB.w = -99.0;
#endif
  // Nobody sees what is round the back.
  if (dot(d, uEye - at) < aSize.y) { vP = at + d * (R - 1.35); vN = vec4(d, 0.0); vQ = vec4(0.0); vH = vec4(0.0); vAir = vec4(0.0); vA1 = vec4(0.0); vB1 = vW = vWet = vHalf = vec3(0.0); vRing = vec4(0.0); vSide = aSide; gl_Position = uVP * vec4(vP, 1.0); return; }
  float c = country(q), h = relief(q, c); vP = at + d * (R + h); vec3 v = uEye - vP, n = d; float far = length(v); v /= far;
  if (far < 600.0) { vec3 t = normalize(cross(d, abs(d.y) < 0.9 ? vec3(0.0, 1.0, 0.0) : vec3(1.0, 0.0, 0.0))), b = cross(d, t); const float E = 1.4; n = normalize(d - (t * (relief(q + t * E, c) - h) + b * (relief(q + b * E, c) - h)) / E); }
  // The noise lies askew, so that nobody sees its rows.
  const mat3 ASKEW = mat3(0.804, 0.505, -0.314, -0.311, 0.804, 0.507, 0.508, -0.310, 0.804); vec3 k = ASKEW * q * (32.0 / 58.0) + 0.5, w = max(abs(ASKEW * d) - 0.22, 0.0); vW = w / (w.x + w.y + w.z); vQ = vec4(k, dot(q, aWay.xyz) * 0.85);
  // The suns. Whatever is on the far side of the planet is dark, whichever way a bump on it leans.
  vec3 x = uStars[0].xyz - vP, y = uStars[1].xyz - vP; float dx = dot(x, x), dy = dot(y, y); x *= inversesqrt(dx); y *= inversesqrt(dy); float a1 = dot(d, x), b1 = dot(d, y), ka = uStars[0].w / (1.0 + dx / 520000.0) * smoothstep(-0.08, 0.16, a1), kb = uStars[1].w / (1.0 + dy / 520000.0) * smoothstep(-0.08, 0.16, b1);
  float e = 1.0 - clamp(dot(n, v), 0.0, 1.0), fr = e * e * e, day = max(a1, 0.0) * uStars[0].w + max(b1, 0.0) * uStars[1].w; vec3 l = uHead.xyz - vP; float ll = dot(l, l);
  vA1 = vec4(x * ka * 1.12, uHead.w * max(dot(n, l) * inversesqrt(ll), 0.0) * 24.0 / (ll + 24.0)); vB1 = y * kb * 0.694; vN = vec4(n, smoothstep(480.0, 60.0, far));
  vH = vec4(1.0 - 0.35 * smoothstep(-0.2, -1.1, h), c, ka, smoothstep(95.0, 30.0, far));
  // The air in front of it, and a thin shell of its own, seen edge on.
  vAir = airy(vP); vAir.rgb += mix(vLamp, vec3(0.42, 0.60, 1.0), 0.6) * fr * (0.05 + 0.20 * min(day, 2.5)) * vAir.w;
  vWet = s < 0.5 || s > 1.5 && s < 2.5 ? haze(reflect(-v, n)) * (0.5 + 2.4 * fr) : vec3(0.0); vHalf = normalize(x + v);
  // Its own ring throws a shadow across it: where the light went through the ring.
  vSide = aSide; float rk = dot(x, aWay.xyz), rt = dot(at - vP, aWay.xyz) / (abs(rk) < 1e-3 ? 1e-3 : rk); vRing = vec4(vP + x * clamp(rt, -300.0, 300.0) - at, rt > 0.0 ? 1.0 : 0.0);
#endif
  gl_Position = uVP * vec4(vP, 1.0);
}
