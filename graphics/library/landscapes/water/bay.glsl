// The light, the air and the water of paradise. Include <light> before this; uZenith and uNoise have to be there.
// The light of the day itself. uSunCol and its friends are only for the visitors: they go green inside the wave.
const vec3 SUN = vec3(5.3, 4.65, 3.6), TOP = vec3(0.50, 0.84, 1.30), SIDE = vec3(0.62, 0.86, 1.02), UP = vec3(0.42, 0.62, 0.58);
/** The sky without its clouds, looking along d. */
vec3 heaven(vec3 d) {
  float up = max(d.y, 0.0), g = max(dot(d, uSunDir), 0.0), t = 1.0 - exp(-up * 2.7);
  vec3 c = mix(mix(vec3(0.60, 0.90, 1.06), vec3(1.65, 1.42, 1.12), 0.55 * g * g * g), uZenith, t);
  return c + vec3(1.0, 0.86, 0.62) * (0.3 * pow(g, 7.0) + 1.1 * pow(g, 70.0));
}
vec3 hazeAt(vec3 d) { float g = max(dot(d, uSunDir), 0.0); return mix(vec3(0.46, 0.76, 0.96), vec3(1.45, 1.28, 1.04), 0.6 * g * g * g); }
float far(vec3 p) { return 1.0 - exp(-max(distance(uEye, p) - 90.0, 0.0) * 0.00046); }
vec3 around(vec3 n) { return mix(UP, mix(SIDE, TOP, smoothstep(0.0, 1.0, n.y)), smoothstep(-0.9, 0.15, n.y)); }
/** A lit surface: sand, stone, paint. ao, gloss and sun 0..1. */
vec3 lit(vec3 a, vec3 n, vec3 p, float ao, float gloss, float sun) {
  vec3 v = normalize(uEye - p), h = normalize(v + uSunDir); float nl = max(dot(n, uSunDir), 0.0) * sun, k = exp2(3.0 + 7.0 * gloss), s = pow(max(dot(n, h), 0.0), k) * (k + 8.0) * 0.04;
  float fr = 0.04 + 0.96 * pow(1.0 - clamp(dot(n, v), 0.0, 1.0), 5.0); vec3 r = reflect(-v, n);
  return a * (SUN * nl + around(n) * ao) + (SUN * s * nl + mix(UP * 0.7, heaven(r), smoothstep(-0.12, 0.2, r.y)) * ao * ao) * fr * gloss;
}
/** A lit leaf: light comes through it as well. */
vec3 leafy(vec3 a, vec3 n, vec3 p, float ao, float gloss, float sun) {
  vec3 v = normalize(uEye - p); float nl = dot(n, uSunDir), behind = pow(max(dot(-v, uSunDir), 0.0), 3.0);
  vec3 through = a * vec3(1.5, 1.35, 0.35) * SUN * (0.2 + 0.7 * behind) * smoothstep(-0.9, 0.6, nl), r = reflect(-v, n);
  return a * (SUN * max(nl * 0.8 + 0.2, 0.0) * sun * (0.4 + 0.6 * ao) + around(n) * ao) + through * sun * ao + heaven(vec3(r.x, abs(r.y), r.z)) * (0.03 + 0.6 * pow(1.0 - clamp(dot(n, v), 0.0, 1.0), 4.0)) * gloss * ao;
}
/** The small waves: which way the water faces. */
vec3 ripple(vec2 p) {
  float t = uTime; vec4 a = texture(uNoise, p / 83.0 + t * vec2(0.009, 0.006)), b = texture(uNoise, p.yx / 27.0 + t * vec2(-0.017, 0.021)), c = texture(uNoise, p / 9.1 + t * vec2(0.05, -0.04));
  vec2 g = (a.gb - 0.5) * 0.15 + (b.bg - 0.5) * 0.17 + (c.gb - 0.5) * 0.13; return normalize(vec3(g.x, 1.0, g.y));
}
/** How steeply a look along -v goes on once it is under water. */
float steep(vec3 v) { return max(sqrt(1.0 - (1.0 - v.y * v.y) * 0.565), 0.3); }
/** Water with something under it: bed is the light that comes off that, depth how many metres of water cover it. */
vec3 water(vec3 n, vec3 v, vec3 bed, float depth, float sun) {
  vec3 T = exp(-vec3(0.34, 0.050, 0.040) * depth * (0.55 + 0.6 / steep(v))), c = bed * T + vec3(0.004, 0.165, 0.25) * (TOP + SUN * (0.05 + 0.12 * sun)) * (1.0 - T), r = reflect(-v, n), h = normalize(v + uSunDir);
  float fr = 0.02 + 0.62 * pow(1.0 - clamp(dot(n, v), 0.0, 1.0), 5.0); r.y = abs(r.y);
  return mix(c, heaven(r), fr) + SUN * sun * pow(max(dot(n, h), 0.0), 700.0) * 5.0;
}
/** Foam, 0..1: threads first, then lace, then a sheet, the more there is of it. */
float foam(vec2 q, float much) {
  vec4 a = texture(uNoise, q / 17.0), b = texture(uNoise, q / 5.3 + 0.37); float web = 1.0 - min(abs(a.b - 0.5) * 3.4, abs(b.g - 0.5) * 3.0 + 0.1), t = 1.0 - much;
  return smoothstep(t, t + 0.3, web) * smoothstep(0.0, 0.12, much);
}
