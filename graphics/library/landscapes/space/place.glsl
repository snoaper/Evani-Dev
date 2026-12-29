// Another sun, another sky. Everything here is lit by the two nearest of the small fierce suns, by the huge dull one behind the giant, and by the giant.
#include <light>
uniform sampler2D uNoise; // four tileable noises: coarse r, fine g, middling b, grit a
uniform vec4 uStars[2];   // the two nearest small suns: where, and how strong

/** What there is along d when nothing is in the way: thin gas, lit from behind near the giant. Far planets fade into it. */
vec3 haze(vec3 d) {
  float g = max(dot(d, GIANT), 0.0), r = max(dot(d, RED), 0.0), l = dot(d, LANE), g2 = g * g, r4 = r * r * r * r;
  vec3 c = mix(vec3(0.012, 0.020, 0.062), vec3(0.058, 0.030, 0.118), exp(-l * l * 5.0));
  c += vec3(0.0, 0.034, 0.046) * smoothstep(-0.9, 0.7, d.y) + vec3(0.105, 0.045, 0.075) * g2 * g2 + vec3(0.20, 0.040, 0.022) * r4 * r4 * r4 * r4;
  return c;
}
/** Far things are pale and near things are not. */
vec3 air(vec3 c, vec3 p) { vec3 v = p - uEye; float l = length(v), k = l / 860.0; return mix(c, haze(v / l), 1.0 - exp(-k * k * 1.15)); }

const vec3 FIERCE = vec3(0.80, 0.96, 1.32), DULL = vec3(1.25, 0.24, 0.12);
/** Light on a surface at p that faces n. a, b: how much of each small sun gets here. soft: how far it creeps round the edge. */
vec3 shine(vec3 p, vec3 n, float a, float b, float soft) {
  vec3 x = uStars[0].xyz - p, y = uStars[1].xyz - p; float dx = length(x), dy = length(y);
  float kx = uStars[0].w * a / (1.0 + dx * dx / 520000.0), ky = uStars[1].w * b / (1.0 + dy * dy / 520000.0);
  vec3 c = FIERCE * (max((dot(n, x) / dx + soft) / (1.0 + soft), 0.0) * kx + max((dot(n, y) / dy + soft) / (1.0 + soft), 0.0) * ky);
  float r = 0.5 + 0.5 * dot(n, RED), g = 0.5 + 0.5 * dot(n, GIANT);
  return c + DULL * r * r * 0.42 + vec3(0.36, 0.25, 0.30) * g * g * 0.55 + vec3(0.050, 0.060, 0.135);
}
/** A hard bright spot, for ice and glass and wet things. */
vec3 glint(vec3 p, vec3 n, vec3 v, float a, float tight) {
  vec3 h = normalize(normalize(uStars[0].xyz - p) + v), k = normalize(normalize(uStars[1].xyz - p) + v);
  return FIERCE * (pow(max(dot(n, h), 0.0), tight) * uStars[0].w * a + pow(max(dot(n, k), 0.0), tight) * uStars[1].w * a * 0.7) * (tight + 8.0) * 0.02;
}
float h13(vec3 p) { p = fract(p * 0.1031); p += dot(p, p.zyx + 31.32); return fract((p.x + p.y) * p.z); }
float h12(vec2 p) { vec3 q = fract(vec3(p.xyx) * 0.1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
/** The light that things here give off by themselves, one colour to each sort of planet. */
vec3 lamp(float style) {
  return style < 0.5 ? vec3(0.10, 1.25, 0.85) : style < 1.5 ? vec3(0.05, 0.95, 1.25) : style < 2.5 ? vec3(0.30, 0.62, 1.60) : style < 3.5 ? vec3(1.70, 0.52, 0.06) : style < 4.5 ? vec3(1.35, 0.16, 0.85) : vec3(0.62, 1.30, 0.14);
}
