// The air and the light of the rainforest at sunrise. Include <light> before this.
/** The sky without its clouds, looking along d. */
vec3 heaven(vec3 d) {
  float up = max(d.y, 0.0), g = max(dot(d, uSunDir), 0.0), t = 1.0 - exp(-up * 3.6);
  vec3 low = mix(vec3(0.60, 0.55, 0.66), vec3(2.7, 1.32, 0.46), 0.06 + 0.5 * g * g + 0.5 * pow(g, 9.0));
  vec3 c = mix(low, uZenith, t);
  c += vec3(0.85, 0.24, 0.20) * exp(-pow((up - 0.13) * 8.0, 2.0)) * (0.12 + 0.4 * g * g);
  return c + vec3(2.4, 1.3, 0.5) * pow(g, 60.0) * 0.5;
}
/** Colour of the haze between you and something seen along d. */
vec3 hazeAt(vec3 d) {
  float g = max(dot(normalize(vec3(d.x, max(d.y, 0.0) * 0.6, d.z)), uSunDir), 0.0);
  return mix(vec3(0.36, 0.45, 0.52), vec3(2.05, 1.12, 0.45), 0.05 + 0.45 * g * g + 0.45 * pow(g, 8.0));
}
/** What the air does to a colour seen at p: blue distance, and mist lying in the low places. */
vec3 air(vec3 c, vec3 p) {
  vec3 v = p - uEye; float d = length(v); v /= max(d, 1e-3);
  const float H = 10.0; float dy = (p.y - uEye.y) / H, a = exp(-max(uEye.y, 0.0) / H), col = abs(dy) > 1e-3 ? a * (1.0 - exp(-clamp(dy, -30.0, 30.0))) / dy : a;
  float bank = texture(uNoise, p.xz / 640.0 + uTime * vec2(0.0011, 0.0006)).r, lie = smoothstep(0.32, 0.72, bank);
  float mist = 1.0 - exp(-max(d - 18.0, 0.0) * col * (0.0016 + 0.0125 * lie)), far = 1.0 - exp(-max(d - 70.0, 0.0) * 0.00088);
  vec3 h = hazeAt(v); c = mix(c, h, far);
  return mix(c, h * 0.86 + vec3(0.17, 0.2, 0.22), min(mist, 0.94));
}
vec3 around(vec3 n) { return mix(uBounce, mix(uSkySide, uSkyTop, smoothstep(0.0, 1.0, n.y)), smoothstep(-0.9, 0.15, n.y)); }
/** A lit surface: stone, bark, earth. ao, gloss and lit 0..1. */
vec3 jungle(vec3 a, vec3 n, vec3 p, float ao, float gloss, float lit) {
  vec3 v = normalize(uEye - p), h = normalize(v + uSunDir); float nl = max(dot(n, uSunDir), 0.0) * lit, k = exp2(3.0 + 6.0 * gloss), s = pow(max(dot(n, h), 0.0), k) * (k + 8.0) * 0.04;
  float fr = 0.04 + 0.96 * pow(1.0 - clamp(dot(n, v), 0.0, 1.0), 5.0); vec3 r = reflect(-v, n);
  return a * (uSunCol * nl + around(n) * ao) + (uSunCol * s * nl + mix(vec3(0.05, 0.1, 0.06), heaven(r), smoothstep(-0.1, 0.5, r.y)) * ao * ao * 0.7) * fr * gloss;
}
/** A lit leaf: light comes through it as well. */
vec3 leafy(vec3 a, vec3 n, vec3 p, float ao, float gloss, float lit) {
  vec3 v = normalize(uEye - p); float nl = dot(n, uSunDir), behind = pow(max(dot(-v, uSunDir), 0.0), 3.0);
  vec3 through = a * vec3(1.5, 1.35, 0.35) * uSunCol * (0.16 + 0.75 * behind) * smoothstep(-0.9, 0.6, nl);
  float fr = 0.03 + 0.6 * pow(1.0 - clamp(dot(n, v), 0.0, 1.0), 4.0); vec3 r = reflect(-v, n);
  return a * (uSunCol * max(nl * 0.8 + 0.2, 0.0) * lit * (0.45 + 0.55 * ao) + around(n) * ao) + through * lit * ao + heaven(vec3(r.x, abs(r.y), r.z)) * fr * gloss * ao;
}
