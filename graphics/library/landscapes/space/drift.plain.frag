precision highp float;
#include <elsewhere>
in vec3 vK; in vec3 vL; in mediump vec4 vAir; in mediump vec4 vShine; in vec3 vHalf; flat in vec2 vBeat; flat in mediump vec3 vA; flat in mediump vec3 vB;
out vec4 o;
void main() {
  mediump float fr = 1.0 - min(abs(vShine.w), 1.0), alpha, beat = vBeat.x; float y = clamp(vK.z, 0.0, 1.0); mediump vec3 A = vA, B = vB, c; fr *= fr;
  if (vK.x < 0.5) { if (abs(vL.x) > 0.2) { c = vec3(2.2, 2.0, 1.5); alpha = 1.0; } else { c = B * ((0.9 + 2.2 * (1.0 - fr)) * beat); alpha = 0.85 * (1.0 - fr); } }
  else if (vK.x < 1.5) {
    // Skin like wet glass. Rows of lights along the flank, folds under the chin, bones showing faintly.
    float side = abs(fract(vK.y + 0.25) - 0.5) * 2.0; vec3 q = vL - vec3(0.0, -0.02, -0.34);
    mediump float row = clamp(1.67 - abs(side - 0.60 - 0.05 * sin(y * 9.0)) * 33.0, 0.0, 1.0) * clamp(1.67 - abs(fract(y * 17.0) - 0.5) * 5.5, 0.0, 1.0) * clamp(y * 12.5 - 0.75, 0.0, 1.0) * clamp(8.1 - y * 8.3, 0.0, 1.0);
    mediump float rib = 0.5 + 0.5 * cos(y * 75.0), fold = 0.5 + 0.5 * cos(vL.x * 95.0), glow = exp2(dot(q, q) * -10.1); rib *= rib * rib; rib *= rib * clamp(y * 10.0 - 1.8, 0.0, 1.0) * clamp(3.2 - y * 4.0, 0.0, 1.0); fold *= fold * fold * clamp(0.17 - vL.y * 8.3, 0.0, 1.0) * clamp(2.36 - y * 4.5, 0.0, 1.0);
    c = A * (0.10 + 1.05 * fr + 0.07 * fold + 0.13 * rib) + vec3(0.052, 0.063, 0.07) * fold + B * (glow * 0.42 * beat) + (B + 0.35) * (row * (0.96 + 0.64 * sin(vBeat.y - y * 14.0))) + vShine.rgb + FIERCE * min(uStars[0].w * 0.78 * exp2(-50.0 * dot(vHalf, vHalf)), 1.6);
    alpha = min(0.24 + 0.58 * fr + 0.18 * glow + row * 0.5, 0.92);
  } else if (vK.x < 2.5) { mediump float ray = 0.5 + 0.5 * cos(vK.y * 31.0), y2 = y * y; ray *= ray; c = A * (0.18 + 0.45 * fr + 0.35 * ray * ray * y) + (A + 0.35) * (clamp(abs(vK.y - 0.5) * 11.0 - 4.4, 0.0, 1.0) * 0.55) + B * (y2 * y2 * 0.8); alpha = min(0.30 + 0.35 * fr + 0.2 * y, 0.8); }
  else { mediump float s = 0.5 + 0.5 * sin(y * 24.0 - vBeat.y * 1.0); s *= s; s *= s; c = A * (0.30 + 0.5 * y) + B * (s * s * 1.1); alpha = 0.42 * (1.0 - 0.7 * y); }
  o = vec4((c * vAir.w + vAir.rgb) * mix(alpha, 1.0, 0.22), alpha);
}
