
// Falling water, for a small chip. own.w: its own number.
in mediump vec4 vTone; // what it is lit with, and how near you may see it
vec4 look(Spot s) {
  float x = s.paint.x, y = s.paint.y, fall = y * y * 0.35 + y * 0.65; mediump float a = texture(uNoise, vec2(x * 1.7, fall * 0.8 - uTime * 0.23)).g, b = texture(uNoise, vec2(x * 5.0 + 0.3, fall * 1.7 - uTime * 0.47)).g;
  mediump float body = clamp(0.125 + 0.75 * a + 0.5 * b - 0.12 * y, 0.0, 1.0), alpha = clamp((min(x, 1.0 - x) + (a - 0.5) * 0.2 * (0.3 + y)) * 6.25, 0.0, 1.0) * clamp(body * 2.63 - 0.32, 0.0, 1.0) * (0.97 - 0.2 * y) * vTone.a;
  return vec4((mix(vec3(0.30, 0.42, 0.46), vec3(1.0, 1.02, 1.0), clamp(body * 1.54 - 0.385, 0.0, 1.0)) * vTone.rgb * vAir.a + vAir.rgb) * alpha, alpha);
}
//@move
out mediump vec4 vTone; out mediump vec4 vAir;
void move(inout vec3 p, inout vec3 n, vec3 q, vec4 at, vec4 own) {
  float d = distance(uEye, p), g = max(dot((p - uEye) / max(d, 1e-3), uSunDir), 0.0); g *= g; vAir = hang(p); vTone = vec4(uSkyTop * 0.62 + uSkySide * 0.35 + uSunCol * (0.05 + 0.22 * g * g), smoothstep(2.0, 12.0, d));
}
