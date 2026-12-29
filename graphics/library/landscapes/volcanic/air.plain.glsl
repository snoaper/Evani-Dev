// The air and the light of the underworld for a small chip: hell.glsl and day() with half of it from the corners (corner.plain.glsl). LIT: for what lay() lights.
#define RAMP
#include <hell>
#include <hellpaint>
uniform mediump sampler2D uDice;
in mediump vec4 vAir;
#ifndef LIT
vec3 air(vec3 c, vec3 p) { return c * vAir.a + vAir.rgb; }
#else
// Some solids are as large as a street. So how far away a pixel is, and from where you look at it, is worked out here: vAir is murky().
in mediump vec4 vDay; in mediump float vLow; in mediump float vPool;
vec3 air(vec3 c, vec3 p) { vec3 v = uEye - p; float d2 = dot(v, v); return mix(vAir.rgb, c, exp(-max(d2 * inversesqrt(d2) - 30.0, 0.0) * vAir.a)); }
/** A lit surface, daylight and all. */
mediump vec3 lay(mediump vec3 a, mediump vec3 n, highp vec3 p, mediump float ao, mediump float gloss, mediump float near) {
  vec3 to = uEye - p; mediump vec3 v = to * inversesqrt(dot(to, to)); mediump float under = 0.5 - 0.5 * n.y, nv = dot(n, v), e = 1.0 - clamp(nv, 0.0, 1.0), e2 = e * e, up = 2.0 * nv * n.y - v.y; mediump vec3 lava = LAVA * ((0.12 + 1.5 * near) * vLow);
  return a * (ao * (lava * ((0.1 + 0.9 * under) * under * 1.6) + TUBES * (0.55 + 0.45 * n.y)) + CHEEK * max(dot(n, vDay.xyz) + vDay.w, 0.0) + POOL * (vPool * max(n.y, 0.0)))
    + (murk(p.y + up * 90.0) + lava * clamp(0.18 - 1.18 * up, 0.0, 1.0)) * ((0.04 + 0.96 * e2 * e2 * e) * gloss * ao);
}
#endif
