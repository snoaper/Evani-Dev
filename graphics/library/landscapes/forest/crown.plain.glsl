
// Leaves by the ten thousand, for a small chip: the light of crown.glsl from the corners, and two looks into the noise. WHOLE: from so far away that nobody misses the holes in it.
in mediump vec4 vDark; in mediump vec4 vLeaf; in mediump vec4 vSoft; in mediump vec4 vFace;
vec4 look(Spot s) {
  vec2 at = onto(s.p, vFace.xyz); mediump vec4 k = texture(uNoise, at / 7.0);
#ifndef WHOLE
  if (vFace.w < clamp(k.g * 5.0 - 2.1, 0.0, 1.0)) discard; // no leaf edge is smooth, and none is in your face
#endif
  mediump float m = texture(uNoise, at / 23.0).g, t = clamp(vDark.a + (k.r - 0.5) * 0.9 + (m - 0.5) * 0.4, 0.0, 1.0), gap = 0.45 + 0.55 * clamp(k.g * 2.5 - 0.5, 0.0, 1.0);
  return vec4(lay(mix(vDark.rgb, vLeaf.rgb, t), vec4(vSoft.rgb * gap, vSoft.a), vLeaf.a, k, 1.35), 1.0);
}
//@move
out mediump vec4 vDark; out mediump vec4 vLeaf; out mediump vec4 vSoft; out mediump vec4 vFace; out mediump vec4 vAir;
void move(inout vec3 p, inout vec3 n, vec3 q, vec4 at, vec4 own) {
  p.y = at.y + q.y * own.w * (0.8 + 0.6 * fract(own.z * 23.7)); float w = uTime * 0.7 + own.z * 40.0; p.xz += vec2(sin(w + p.y * 0.05), cos(w * 0.8 + p.x * 0.05)) * 0.16;
  vec3 v = uEye - p; float d = length(v), id = own.z, ao = color.x, h = fract(id * 7.13), f = fract(id * 91.7), lit = sunny(p), nl = dot(n, uSunDir); v /= d; vec4 veil_ = hang(p); bool wood = color.z > 0.5;
  vec3 dark = mix(vec3(0.008, 0.04, 0.016), vec3(0.014, 0.05, 0.008), h), light = h < 0.3 ? vec3(0.035, 0.135, 0.045) : h < 0.6 ? vec3(0.09, 0.185, 0.024) : h < 0.85 ? vec3(0.055, 0.15, 0.02) : vec3(0.15, 0.17, 0.02);
  if (wood) { dark = vec3(0.04, 0.032, 0.024); light = vec3(0.13, 0.105, 0.075); vSoft = vec4(around(n) * 0.4, lit * 0.2); vFace = vec4(n, 9.0); }
  else {
    lit *= smoothstep(-0.75, 0.35, n.y) * (0.35 + 0.65 * ao); // a crown throws its own shade, on what is under it
    // One in a dozen is in flower.
    if (f < 0.085) { vec3 bloom = f < 0.035 ? vec3(0.62, 0.30, 0.02) : f < 0.06 ? vec3(0.5, 0.07, 0.22) : vec3(0.34, 0.26, 0.4); light = mix(light, bloom, 0.85 * smoothstep(0.2, 0.55, 0.3 + ao * 0.5)); dark = mix(dark, bloom, 0.85 * smoothstep(0.35, 0.7, 0.2 + ao * 0.5)); }
    float behind = max(dot(-v, uSunDir), 0.0), nv = dot(n, v), e = 1.0 - clamp(nv, 0.0, 1.0); vec3 r = reflect(-v, n); e *= e; r.y = abs(r.y);
    vSoft = vec4(around(n) * ao + vec3(1.5, 1.35, 0.35) * uSunCol * ((0.16 + 0.75 * behind * behind * behind) * smoothstep(-0.9, 0.6, nl) * lit * ao), lit * (0.45 + 0.42 * ao)); nl = nl * 0.8 + 0.2;
    veil_.rgb += heaven(r) * ((0.03 + 0.6 * e * e) * 0.16 * ao * veil_.a);
    vFace = vec4(n, min(abs(nv) * 2.0 / max(1.0 - smoothstep(180.0, 520.0, d), 0.01), (d - 5.0) / 6.0));
  }
  vAir = veil_; // what is on its way to the pixels must not be read again: then a small chip works it all out twice
  vDark = vec4(dark, wood ? 0.5 : ao * 0.75); vLeaf = vec4(light, nl);
}
