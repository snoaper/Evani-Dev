
// The forest beyond the trees that are really there, for a small chip: its crowns have been painted beforehand (crowns() in ../plain.ts): how high, and which one.
uniform mediump sampler2D uCrowns;
void main() {
  vec2 p = vP.xz, to = p - uEye.xz; mediump vec4 a = texture(uNoise, p / 210.0), b = texture(uNoise, p / 62.0), e = texture(uCrowns, p / 216.0); float r = vO.y + a.g * 90.0, d2 = dot(to, to); if (d2 < r * r || vO.x < 1.0 + (1.0 - e.r) * 16.0) discard;
  mediump float dome = clamp(e.r * 1.15 - 0.05, 0.0, 1.0); mediump vec3 c = mix(mix(vec3(0.014, 0.05, 0.017), vec3(0.085, 0.16, 0.025), b.r * 0.35 + a.r * 0.2 + e.g * 0.45), vec3(0.03, 0.085, 0.045), clamp(a.b * 6.7 - 3.7, 0.0, 1.0));
  c *= mix(0.45, 1.0, clamp((d2 - 360000.0) * 2.2e-6, 0.0, 1.0)); // between the crowns that stand on it
  c *= vSoft.rgb * (0.3 + 0.7 * dome) + uSunCol * max(vSoft.a + dot(e.ba - 0.5, uSunDir.xz) * 2.4 + (b.g - 0.5) * 0.5, 0.0) * (0.4 + 0.5 * dome);
  o = vec4(c * vAir.a + vAir.rgb, 1.0);
}
