precision highp float;
#include <elsewhere>
in vec3 vP; in vec3 vN; in vec3 vK; in vec3 vL; flat in float vTint; in float vFar;
out vec4 o;
void main() {
  vec3 v = normalize(uEye - vP), n = normalize(vN); float facing = dot(n, v), fr = pow(1.0 - min(abs(facing), 1.0), 2.0), y = clamp(vK.z, 0.0, 1.0), t = uTime + vTint * 30.0, beat = 0.70 + 0.30 * sin(t * 1.5); if (facing < 0.0) n = -n;
  vec3 A = mix(vec3(0.04, 0.55, 0.85), vec3(0.62, 0.13, 0.85), smoothstep(0.35, 0.75, vTint)), B = mix(vec3(1.0, 0.50, 0.14), vec3(0.20, 1.0, 0.62), step(0.62, fract(vTint * 7.0))), c; float alpha;
  if (vK.x < 0.5) { bool eye = abs(vL.x) > 0.2; c = eye ? vec3(2.2, 2.0, 1.5) : B * (0.9 + 2.2 * (1.0 - fr)) * beat; alpha = eye ? 1.0 : 0.85 * (1.0 - fr); }
  else if (vK.x < 1.5) {
    // Skin like wet glass. Rows of lights along the flank, folds under the chin, bones showing faintly.
    float side = abs(fract(vK.y + 0.25) - 0.5) * 2.0, under = smoothstep(0.02, -0.10, vL.y), row = smoothstep(0.050, 0.020, abs(side - 0.60 - 0.05 * sin(y * 9.0))) * smoothstep(0.30, 0.12, abs(fract(y * 17.0) - 0.5)) * smoothstep(0.06, 0.14, y) * smoothstep(0.97, 0.85, y);
    float rib = pow(0.5 + 0.5 * cos(y * 75.0), 6.0) * smoothstep(0.18, 0.28, y) * smoothstep(0.80, 0.55, y), fold = pow(0.5 + 0.5 * cos(vL.x * 95.0), 3.0) * under * smoothstep(0.52, 0.30, y);
    float glow = exp(-dot(vL - vec3(0.0, -0.02, -0.34), vL - vec3(0.0, -0.02, -0.34)) * 7.0); c = A * (0.10 + 1.05 * fr) + mix(A, vec3(0.75, 0.9, 1.0), 0.5) * fold * 0.14 + A * rib * 0.13 + B * glow * 0.42 * beat + (B + 0.35) * row * 1.6 * (0.6 + 0.4 * sin(t * 2.0 - y * 14.0)); c += shine(vP, n, 1.0, 1.0, 0.4) * A * 0.14 + min(glint(vP, n, v, 1.0, 70.0) * 0.5, vec3(1.6));
    alpha = clamp(0.24 + 0.58 * fr + 0.18 * glow + row * 0.5, 0.0, 0.92);
  } else if (vK.x < 2.5) { float ray = pow(0.5 + 0.5 * cos(vK.y * 31.0), 4.0); c = A * (0.18 + 0.45 * fr + 0.35 * ray * y) + (A + 0.35) * (smoothstep(0.88, 1.0, vK.y) + smoothstep(0.08, 0.0, vK.y)) * 0.55 + B * pow(y, 4.0) * 0.8; alpha = clamp(0.30 + 0.35 * fr + 0.2 * y, 0.0, 0.8); }
  else { c = A * (0.30 + 0.5 * y) + B * pow(0.5 + 0.5 * sin(y * 24.0 - t * 2.6), 8.0) * 1.1; alpha = 0.42 * (1.0 - 0.7 * y); }
  float k = smoothstep(1.0, 5.0, vFar); o = vec4(air(c, vP) * k * mix(alpha, 1.0, 0.22), alpha * k);
}
