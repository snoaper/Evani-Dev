precision highp float;
#include <elsewhere>
uniform vec4 uGaze;  // where it looks, how far it is open, how wide the pupil is
in vec2 vE; in mediump vec3 vLit; in mediump vec3 vRim;
out vec4 o;
/** giant.frag, eye(). */
void main() {
  vec2 e = vE; float m = dot(e, e); if (m > 1.03) { o = vec4(0.0); return; }
  float arc = max(1.0 - e.x * e.x, 1e-3), l = log2(arc), up = uGaze.z * 0.88 * exp2(l * 0.60), low = -uGaze.z * 0.70 * exp2(l * 0.85) - 0.02 * arc, root = sqrt(arc), px = fwidth(e.y) * 1.5; mediump vec3 c;
  float t = e.y > up ? (e.y - up) / max(root - up, 0.02) : (low - e.y) / max(root + low, 0.02); mediump vec4 g = texture(uNoise, vec2(e.x * 0.5 + uTime * 0.004, t * 0.45 + (e.y > up ? 0.0 : 0.5)));
  if (t > -0.12 || uGaze.z < 0.05) {
    // Lids: cloud, wrapped round something.
    c = mix(vec3(0.94, 0.47, 0.34), vec3(1.0, 0.79, 0.58), smoothstep(0.1, 0.75, t + (g.g - 0.5) * 0.5)); c = mix(c, vec3(0.2025, 0.045, 0.165), clamp(1.0 - abs(t - 0.42 - (g.r - 0.5) * 0.18) * 10.0, 0.0, 1.0) * 0.6 * uGaze.z); c *= 0.78 + 0.42 * g.b; c = mix(c, vec3(0.776, 0.428, 0.255) * (0.7 + 0.6 * g.b), smoothstep(0.62, 1.0, t));
  }
  mediump float in_ = smoothstep(-px, px, up - e.y) * smoothstep(-px, px, e.y - low);
  if (in_ > 0.0) {
    // The ball itself. Round things are round here.
    vec2 b = e * vec2(1.9512, 1.0), i = b - uGaze.xy; float r = length(i), a = atan(i.y, i.x) * 0.15915494; mediump vec4 f = textureLod(uNoise, vec2(a * 5.0, r * 0.30 + 0.1), 1.0), h = textureLod(uNoise, vec2(a * 13.0, r * 0.55 + 0.6), 1.0); mediump float wide = abs(b.x);
    mediump vec3 white = mix(vec3(1.05, 0.95, 0.80), vec3(0.82, 0.30, 0.24), smoothstep(0.75, 1.75, wide + (g.g - 0.5) * 0.9)), iris = mix(vec3(1.75, 0.80, 0.10), vec3(0.03, 0.62, 0.64), smoothstep(0.36, 0.62, r + (f.g - 0.5) * 0.30)) * (0.30 + 0.6875 * f.g + 0.75 * h.b);
    iris += vec3(0.9, 0.54, 0.15) * smoothstep(0.17, 0.0, r - uGaze.w - 0.02); iris *= 1.0 - 0.9 * smoothstep(0.62, 0.72, r);
    mediump vec3 s = mix(vec3(0.004, 0.003, 0.012), mix(iris, white, smoothstep(0.715, 0.745, r)), smoothstep(-0.02, 0.025, r - uGaze.w - (f.r - 0.5) * 0.010)); s *= mix(0.30, 1.0, smoothstep(0.0, 0.42, up - e.y)) * (1.0 - 0.35 * smoothstep(0.9, 1.7, wide));
    s += vec3(2.6, 3.3, 4.6) * smoothstep(0.085, 0.045, length(i - vec2(-0.21, 0.23))) + vec3(1.2, 0.5, 0.3) * smoothstep(0.05, 0.02, length(i - vec2(0.17, -0.19))); c = mix(c, s * 1.12, in_);
  }
  // A dark line where they meet.
  float seam = min(abs(e.y - up), abs(e.y - low)); c *= mix(1.0, 0.16, smoothstep(0.075, 0.015, seam) * smoothstep(0.0, 0.12, arc)); mediump float k = smoothstep(1.03, 0.97, m); o = vec4((c * vLit + vRim) * k, k);
}
