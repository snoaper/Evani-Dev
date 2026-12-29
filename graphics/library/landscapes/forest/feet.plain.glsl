
// Buttresses, for a small chip.
in mediump vec4 vSoft; in mediump vec4 vFace; in mediump float vMoss;
vec4 look(Spot s) {
  vec2 at = onto(s.p, vFace.xyz); mediump vec4 k = texture(uNoise, at / 7.0); mediump float m = texture(uNoise, at / 19.0).g;
  mediump vec3 a = mix(mix(vec3(0.05, 0.038, 0.028), vec3(0.2, 0.165, 0.125), k.g * 0.7 + k.a * 0.3), mix(vec3(0.02, 0.06, 0.01), vec3(0.08, 0.15, 0.02), k.a), clamp((m + vMoss) * 3.6 - 1.5, 0.0, 1.0));
  return vec4(lay(a, vSoft, vFace.w, k, 0.7), 1.0);
}
//@move
out mediump vec4 vSoft; out mediump vec4 vFace; out mediump float vMoss; out mediump vec4 vAir;
void move(inout vec3 p, inout vec3 n, vec3 q, vec4 at, vec4 own) {
  vAir = hang(p); vSoft = vec4(around(n) * (color.x * (0.5 + 0.5 * smoothstep(0.0, 0.3, color.y))), sunny(p)); vFace = vec4(n, dot(n, uSunDir)); vMoss = 0.3 * n.y + 0.25 * (1.0 - color.y);
}
