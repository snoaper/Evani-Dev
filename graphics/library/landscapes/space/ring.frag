precision highp float;
#include <elsewhere>
in vec3 vP; in vec3 vK; flat in vec4 vAt; flat in vec3 vWay; flat in vec4 vA; flat in vec4 vB;
out vec4 o;
float hole(vec4 h) { return h.w <= 0.0 ? -9.0 : h.w + 0.6 + (texture(uNoise, vP.xy * 0.11 + vP.zz * 0.13).r - 0.5) * 2.6 - length(vP - h.xyz); }
/** Does the planet stand in the way of that sun? */
float shade(vec3 s) { vec3 l = normalize(s - vP), w = vAt.xyz - vP; float b = dot(w, l); return b < 0.0 ? 1.0 : smoothstep(vAt.w - 1.2, vAt.w + 1.2, sqrt(max(dot(w, w) - b * b, 0.0))); }
void main() {
  float cut = max(hole(vA), hole(vB)); if (cut > 0.0) discard;
  float r = length(vP - vAt.xyz), y = vK.y; vec3 v = uEye - vP; float far = length(v); v /= far;
  // Lines within lines, and here and there nothing at all.
  float a = texture(uNoise, vec2(r * 0.043, 0.37)).g, b = texture(uNoise, vec2(r * 0.21, 0.71)).b, c = texture(uNoise, vec2(r * 0.93 + vK.x * 3.0, vK.x * 21.0)).b, lane = smoothstep(0.035, 0.0, abs(y - 0.62)) * 0.9;
  float d = smoothstep(0.0, 0.05, y) * smoothstep(1.0, 0.93, y) * clamp(0.30 + 1.15 * smoothstep(0.30, 0.68, a * 0.6 + b * 0.5) - lane, 0.05, 1.0); d *= mix(1.0, 0.62 + 0.76 * c, smoothstep(500.0, 80.0, far));
  vec3 A = mix(vec3(0.72, 0.88, 1.05), vec3(1.10, 0.74, 0.58), smoothstep(0.44, 0.62, b * 0.6 + a * 0.4)) * (0.72 + 0.5 * b), c2 = vec3(0.0);
  for (int i = 0; i < 2; i++) { vec3 l = normalize(uStars[i].xyz - vP); float q = length(uStars[i].xyz - vP), k = uStars[i].w / (1.0 + q * q / 520000.0) * shade(uStars[i].xyz); c2 += FIERCE * k * (0.34 + 0.40 * abs(dot(vWay, l)) + 1.3 * pow(max(dot(-v, l), 0.0), 9.0)); }
  c2 += DULL * (0.16 + 0.9 * pow(max(dot(-v, RED), 0.0), 7.0)) + vec3(0.10, 0.09, 0.15);
  vec2 g = floor(vec2(vK.x * 900.0, r * 2.2)); float s = h12(g + floor(uTime * 3.0) * 0.0), tw = pow(max(sin(s * 60.0 + dot(v, vec3(40.0, 31.0, 53.0))), 0.0), 30.0); vec3 col = A * c2 + FIERCE * tw * step(0.86, s) * smoothstep(240.0, 40.0, far) * 1.6;
  // Close by it is not a sheet but a great many stones, so let those be seen.
  float alpha = d * mix(0.46, 0.93, smoothstep(12.0, 90.0, far)) * mix(1.0, 1.35, 1.0 - abs(dot(v, vWay))); alpha = clamp(alpha, 0.0, 0.97);
  col = mix(col, vec3(0.5, 1.4, 1.6), smoothstep(-1.2, 0.0, cut) * 0.8); o = vec4(air(col, vP) * alpha, alpha);
}
