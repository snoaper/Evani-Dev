// place.glsl for a small chip (phone/chip.ts): the same suns and the same gas in half precision, because all of it is about colour. Places stay highp.
#include <light>
uniform sampler2D uNoise; // four tileable noises: coarse r, fine g, middling b, grit a
uniform vec4 uStars[2];   // the two nearest small suns: where, and how strong
uniform vec4 uGiant, uRed; uniform vec3 uRight, uAbove, uLane;
#define GIANT uGiant.xyz
#define GIANT_R uGiant.w
#define GIANT_COS uRed.w
#define RED uRed.xyz
#define RIGHT uRight
#define ABOVE uAbove
#define LANE uLane

/** What there is along d when nothing is in the way. */
mediump vec3 haze(highp vec3 d) {
  mediump float g = max(dot(d, GIANT), 0.0), r = max(dot(d, RED), 0.0), l = dot(d, LANE), g2 = g * g, r2 = r * r, r4 = r2 * r2, r8 = r4 * r4;
  return mix(vec3(0.012, 0.020, 0.062), vec3(0.058, 0.030, 0.118), exp2(l * l * -7.2)) + vec3(0.0, 0.034, 0.046) * clamp(d.y * 0.7 + 0.55, 0.0, 1.0) + vec3(0.105, 0.045, 0.075) * (g2 * g2) + vec3(0.20, 0.040, 0.022) * (r8 * r8) + vec3(0.30, 0.155, 0.145) * smoothstep(GIANT_COS - 0.035, GIANT_COS + 0.05, g);
}
/** What the air adds to something at p, and what it leaves of it: for a corner. */
mediump vec4 airy(highp vec3 p) { highp vec3 v = p - uEye; highp float l = length(v), k = l / 700.0, m = exp(-k * k); return vec4(haze(v / max(l, 1e-3)) * (1.0 - m), m); }

const mediump vec3 FIERCE = vec3(0.80, 0.96, 1.32), DULL = vec3(1.25, 0.24, 0.12);
/** The way to a small sun, as long as it is strong there: for a corner, because it is so far away that all round are lit alike. */
mediump vec3 beam(highp vec3 p, int i) { highp vec3 x = uStars[i].xyz - p; highp float d2 = dot(x, x); return x * (inversesqrt(d2 + 1e-4) * uStars[i].w * (i == 0 ? 1.12 : 0.7) / (1.0 + d2 / 520000.0)); }
/** The light of the dull sun, of the giant and of the gas on whatever faces n. */
mediump vec3 dusk(mediump vec3 n) { mediump float r = 0.5 + 0.5 * dot(n, RED), g = 0.5 + 0.5 * dot(n, GIANT); return DULL * (r * r * r * 0.40) + vec3(0.1224, 0.0782, 0.0986) * (g * g) + vec3(0.026, 0.034, 0.090); }
/** All the light on it. a, b: the two beams. */
mediump vec3 shine(mediump vec3 n, mediump vec3 a, mediump vec3 b) { return FIERCE * (max(dot(n, a), 0.0) + max(dot(n, b), 0.0)) + dusk(n); }
highp float h13(highp vec3 p) { p = fract(p * 0.1031); p += dot(p, p.zyx + 31.32); return fract((p.x + p.y) * p.z); }
highp float h12(highp vec2 p) { highp vec3 q = fract(vec3(p.xyx) * 0.1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
/** The light that things here give off by themselves, one colour to each sort of planet. */
mediump vec3 lamp(mediump float style) {
  return style < 0.5 ? vec3(0.10, 1.25, 0.85) : style < 1.5 ? vec3(0.05, 0.95, 1.25) : style < 2.5 ? vec3(0.30, 0.62, 1.60) : style < 3.5 ? vec3(1.70, 0.52, 0.06) : style < 4.5 ? vec3(1.35, 0.16, 0.85) : vec3(0.62, 1.30, 0.14);
}
