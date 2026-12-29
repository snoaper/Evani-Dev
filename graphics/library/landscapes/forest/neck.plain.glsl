
// The inside of a hole in the ground, for a small chip. own.z: 0 the shaft you come up, 1 the drain of the pool, 2 what blocks it. own.w: how deep, or how far open.
in vec4 vWay; in mediump vec4 vSoft; // round it, up it, and which of the three; for the logs: which way they face. And their light
vec4 look(Spot s) {
  float kind = vWay.z, y = vWay.y;
  if (kind > 1.5) {
    if (s.paint.x > 0.7) return vec4(letter(9.0, s.paint.yz).rgb * vSoft.rgb, 0.0);
    mediump vec4 k = texture(uNoise, s.p.xz / 5.0); return vec4(mix(mix(vec3(0.07, 0.05, 0.035), vec3(0.24, 0.17, 0.11), k.g), vec3(0.04, 0.1, 0.015), clamp(vWay.x * 1.5 + k.r * 1.25 - 1.0, 0.0, 1.0)) * vSoft.rgb, 1.0);
  }
  if (kind > 0.5) {
    mediump vec4 k = texture(uNoise, vec2(vWay.x * 2.0 - uTime * 0.16 + y * 0.9, y * 0.7 + uTime * 0.4)); mediump vec3 c = mix(vec3(0.05, 0.16, 0.15), vec3(0.75, 0.9, 0.88), clamp(k.g * 2.86 - 1.14, 0.0, 1.0)) * (uSkyTop * 0.7 + 0.2);
    return vec4(mix(c, vec3(0.35, 2.3, 2.5) * (0.8 + 0.5 * k.r), clamp(1.54 - y * 1.54, 0.0, 1.0)), 1.0); // turquoise and warm, a long way down
  }
  mediump vec4 k = texture(uNoise, vec2(vWay.x * 4.0, s.p.y / 13.0));
  return vec4(mix(mix(vec3(0.015, 0.06, 0.012), vec3(0.09, 0.2, 0.03), k.a), mix(vec3(0.05, 0.04, 0.034), vec3(0.2, 0.15, 0.11), k.r), clamp((k.b - y * 0.35) * 5.0 - 1.25, 0.0, 1.0)) * vSoft.rgb, 1.0);
}
//@move
out vec4 vWay; out mediump vec4 vSoft; out mediump vec4 vAir;
MOVED
void move(inout vec3 p, inout vec3 n, vec3 q, vec4 at, vec4 own) {
  fly(p, n, q, at, own); vAir = hang(p); float y = position.y, turn = atan(abs(position.z), position.x) * 0.31831;
  vWay = vec4(own.z > 1.5 ? n.y : turn, y, own.z, 0.0);
  vSoft = vec4(own.z > 1.5 ? (color.x > 0.7 ? around(vec3(0.0, 1.0, 0.0)) + 0.3 : around(n) * 0.7 + uSunCol * (max(dot(n, uSunDir), 0.0) * sunny(p)) + 0.05) : mix(vec3(1.7, 0.4, 0.08), uSkyTop * 1.3 + uSunCol * 0.12, smoothstep(0.0, 0.5, y)) * (0.12 + 1.1 * y * y + 0.5 * (1.0 - y)), 1.0);
}
