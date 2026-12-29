// The air and the light of the rainforest for a small chip: the corners have done most of it (corner.plain.glsl).
in mediump vec4 vAir; // what the air adds, and how much it leaves
vec3 air(vec3 c, vec3 p) { return c * vAir.a + vAir.rgb; }
mediump vec3 around(mediump vec3 n) { return mix(n.y > 0.0 ? mix(uSkySide, uSkyTop, n.y) : uSkySide, uBounce, clamp(-1.1 * n.y, 0.0, 1.0)); }
/** A lit surface, nearly matte. */
mediump vec3 jungle(mediump vec3 a, mediump vec3 n, vec3 p, mediump float ao, mediump float gloss, mediump float lit) {
  vec3 to = uEye - p; mediump vec3 v = to * inversesqrt(dot(to, to)); mediump float e = 1.0 - clamp(dot(n, v), 0.0, 1.0); e *= e;
  return a * (uSunCol * (max(dot(n, uSunDir), 0.0) * lit) + around(n) * ao) + (uSkySide * 0.8 + 0.1) * ((0.04 + e * e) * gloss * ao * ao * 0.7);
}
/** The same, when the corners have worked out the light: soft is what comes from everywhere and how much sun, nl how squarely the sun meets it, k any noise, for relief. */
mediump vec3 lay(mediump vec3 a, mediump vec4 soft, mediump float nl, mediump vec4 k, mediump float rough) { return a * (soft.rgb + uSunCol * (soft.a * max(nl + dot(k.gba - 0.5, uSunDir) * rough, 0.0))); }
/** From which side a noise is laid on. */
vec2 onto(vec3 p, mediump vec3 n) { mediump vec3 w = abs(n); return w.y > max(w.x, w.z) ? p.xz : w.x > w.z ? p.zy : p.xy; }
