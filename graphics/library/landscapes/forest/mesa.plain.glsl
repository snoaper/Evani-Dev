
// The table mountain for a small chip. paint: light that gets in, 1 on top, how wet.
uniform vec4 uWound[8]; uniform float uWounds;
in mediump vec4 vSoft; in mediump vec4 vFace; in mediump vec2 vOver; // how green, how wet
vec4 look(Spot s) {
  float hurt = 9.0; if (uWounds > 0.5) for (int i = 0; i < 8; i++) { if (float(i) >= uWounds) break; hurt = min(hurt, distance(s.p, uWound[i].xyz) - uWound[i].w); } if (hurt < 0.0) discard;
  vec3 p = s.p; vec2 at = onto(p, vFace.xyz); mediump vec4 k = texture(uNoise, at / 29.0), m = texture(uNoise, at / 8.0), z = texture(uNoise, vec2((p.x + p.z) / 160.0, p.y / 26.0)); mediump float ledge = clamp(z.g * 12.5 - 5.25, 0.0, 1.0);
  mediump vec3 a = mix(vec3(0.075, 0.055, 0.05), vec3(0.34, 0.225, 0.15), k.r * 0.55 + ledge * 0.35 + z.b * 0.2); a = mix(a, vec3(0.05, 0.045, 0.05), clamp(texture(uNoise, vec2((p.x + p.z) / 27.0, p.y / 190.0)).g * 5.0 - 2.75, 0.0, 1.0) * 0.75);
  a = mix(a, mix(vec3(0.014, 0.05, 0.014), vec3(0.075, 0.15, 0.022), m.r), clamp((vOver.x + (m.b + k.b - 1.0) * 0.7) * 3.8 - 2.0, 0.0, 1.0)) * vOver.y;
  a = lay(a, vec4(vSoft.rgb * (0.6 + 0.4 * k.g), vSoft.a), vFace.w + (0.5 - ledge) * 0.2, mix(k, m, 0.4), 1.5);
  return vec4(uWounds > 0.5 ? mix(vec3(0.3, 0.25, 0.18), a, clamp(hurt * 1.25, 0.0, 1.0)) : a, 1.0);
}
//@move
out mediump vec4 vSoft; out mediump vec4 vFace; out mediump vec2 vOver; out mediump vec4 vAir;
void move(inout vec3 p, inout vec3 n, vec3 q, vec4 at, vec4 own) {
  vAir = hang(p); float in_ = step(dot(n, uEye - p), 0.0) * step(color.y, 0.5); vSoft = vec4(around(n) * color.x + 0.1 * color.z, smoothstep(uBeyond.x, uBeyond.y, p.y) * 0.85 + 0.15) * (1.0 - in_ * 0.9); vFace = vec4(n, dot(n, uSunDir));
  vOver = vec2(color.y + n.y * 0.75 + 0.34 * exp(-max(p.y, 0.0) / 24.0), 1.0 - 0.6 * color.z);
}
