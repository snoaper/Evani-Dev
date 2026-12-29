
// Spray, banks of mist and shafts of sun, for a small chip: all but their ragged edge comes from the corners.
in mediump vec4 vTone; in vec4 vAt; // colour, solid or only light; where in the noise, where in the picture of it
vec4 look(Spot s) {
  mediump float a = texture(uNoise, vAt.xy).r; mediump vec2 q = vAt.zw;
  if (vTone.a < 0.0) { mediump float x = q.x * (1.0 - q.x) * 4.0, y = q.y; return vec4(vTone.rgb * (x * x * clamp(y * 3.3, 0.0, 1.0) * clamp((1.0 - y) * 2.2, 0.0, 1.0) * (0.6 + 0.7 * a)), 0.0); }
  mediump float r = length(q) + (a - 0.5) * 0.8, soft = clamp((1.0 - r) * 1.333, 0.0, 1.0); soft *= soft * (3.0 - 2.0 * soft) * vTone.a; return vec4(vTone.rgb * soft, soft);
}
//@move
out mediump vec4 vTone; out vec4 vAt; out mediump vec4 vAir;
MOVED
void move(inout vec3 p, inout vec3 n, vec3 q, vec4 at, vec4 own) {
  fly(p, n, q, at, own); float kind = own.z, d = distance(uEye, p); vec3 v = (p - uEye) / max(d, 1e-3); float g = max(dot(v, uSunDir), 0.0); g *= g; g *= g; vAir = vec4(0.0);
  if (kind > 2.5) { vTone = vec4(vec3(1.0, 0.72, 0.34) * 0.2 * smoothstep(8.0, 40.0, d) * smoothstep(330.0, 200.0, d), -1.0); vAt = vec4(color.x * 0.3 + own.w, color.y * 0.9 - uTime * 0.01, color.xy); return; }
  float m = distance(uEye, at.xyz), soft = smoothstep(6.0, 34.0, d) * (kind < 1.5 ? 0.36 : 0.26 * smoothstep(520.0, 260.0, m) * smoothstep(46.0, 16.0, uEye.y)) * smoothstep(-3.0, 7.0, p.y);
  vTone = vec4(hazeAt(v) * 0.75 + uSkyTop * 0.26 + uSunCol * 0.13 * g + 0.1, soft); vAt = vec4(position.xy * 0.42 + own.w * 7.0 + vec2(0.0, -uTime * (kind < 1.5 ? 0.06 : 0.006)), position.xy * 2.0);
}
