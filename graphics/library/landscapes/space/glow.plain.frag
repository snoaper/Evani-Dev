precision highp float;
#include <elsewhere>
in vec2 vQ; flat in mediump vec4 vTint; flat in vec4 vDay; flat in vec4 vRed;
out vec4 o;
void main() {
  float r = length(vQ); vec2 u = vQ / max(r, 1e-3); mediump float k = max(r - 1.0, 0.0); mediump vec3 c;
  if (vTint.w > -0.5) {
    if (r < 0.93 || k > 0.42) { o = vec4(0.0); return; }
    mediump vec2 day = clamp(vec2(dot(u, vDay.xy), dot(u, vDay.zw)) + vRed.zw, 0.0, 1.0); day *= day * (3.0 - 2.0 * day); mediump float red = clamp(dot(u, vRed.xy) * 0.83 + 0.17, 0.0, 1.0), e = exp2(-10.8 * k);
    c = (vTint.rgb * (0.05 + 0.15 * (day.x * uStars[0].w + day.y * uStars[1].w)) + DULL * (red * red * 0.20 * vTint.w)) * (e * (0.30 + 0.75 * e * e) * min((0.42 - k) * 5.9, 1.0) * clamp((r - 0.93) * 14.3, 0.0, 1.0));
  } else {
    // The small fierce one, and what surrounds it: cross_ is the star in your eye.
    float t = uTime; mediump vec4 h = texture(uNoise, u * 0.21 + vec2(t * 0.006, 0.3 - t * 0.004)); mediump float ray = h.r * 0.6 + h.b * 0.55, r2 = ray * ray, e = exp2(-2.74 * k); vec2 q = abs(vQ);
    mediump float cross_ = exp2(-q.y * 2.6 - q.x * 0.29) + exp2(-q.x * 2.6 - q.y * 0.49);
    c = vec3(0.45, 0.95, 2.6) * (1.30 * e + 0.63 / (1.0 + k * k * 1.6) * (0.35 + r2 * r2 * ray * 3.0) + 0.1155 / (1.0 + k * 0.45)) + vec3(0.7, 1.5, 2.8) * (e * e * e * e * e * 1.4) + vec3(0.225, 0.405, 0.90) * cross_;
    c *= vTint.r * smoothstep(1.0, 0.55, r / vDay.x) * clamp((r - 0.90) * 10.0, 0.0, 1.0);
  }
  o = vec4(c, 0.0);
}
