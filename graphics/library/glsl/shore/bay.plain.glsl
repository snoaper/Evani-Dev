// The light, the air and the water of paradise for a small chip (phone/chip.ts): what bay.glsl shows, with half the sums. All of it is about colour, so half precision will do; places stay highp.
const mediump vec3 SUN = vec3(2.75, 2.40, 1.86), TOP = vec3(0.25, 0.43, 0.68), SIDE = vec3(0.32, 0.46, 0.55), UP = vec3(0.22, 0.33, 0.31);
/** The sky without its clouds. up: how steeply you look, 0 to 1. g: how near to the sun, 0 to 1; it is raised to the seventieth power, so it has to be exact. */
mediump vec3 heaven(mediump float up, highp float g) {
  mediump float h = g, g3 = h * h * h, near = exp2((g - 1.0) * 101.0);
  return mix(mix(vec3(0.30, 0.50, 0.62), vec3(0.85, 0.74, 0.60), 0.5 * g3), uZenith, 1.0 - exp2(up * -6.06)) + vec3(1.0, 0.86, 0.62) * (0.10 * g3 * g3 * h + 0.55 * near);
}
mediump vec3 hazeAt(mediump vec3 d) { mediump float g = max(dot(d, uSunDir), 0.0); return mix(vec3(0.24, 0.42, 0.55), vec3(0.78, 0.70, 0.57), 0.55 * g * g * g); }
/** The haze at a corner: what it adds, and what it leaves. */
mediump vec4 hazy(highp vec3 p) { highp vec3 v = p - uEye; highp float l = length(v), k = 1.0 - exp(-max(l - 90.0, 0.0) * 0.00046); return vec4(hazeAt(v / max(l, 1e-3)) * k, 1.0 - k); }
mediump vec3 around(mediump vec3 n) { return SIDE + (n.y > 0.0 ? TOP - SIDE : (SIDE - UP) * 1.15) * n.y; }
/** A lit surface: sand, stone, paint. Nothing on it gleams. */
mediump vec3 matt(mediump vec3 a, mediump vec3 n, mediump float ao) { return a * (SUN * max(dot(n, uSunDir), 0.0) + around(n) * ao); }
/** The same, and it gleams. gloss 0..1. */
mediump vec3 lit(mediump vec3 a, mediump vec3 n, highp vec3 p, mediump float ao, mediump float gloss) {
  highp vec3 to = uEye - p; mediump vec3 v = to * inversesqrt(dot(to, to) + 1e-4); mediump float nl = max(dot(n, uSunDir), 0.0), nv = max(dot(n, v), 0.0), vl = dot(v, uSunDir), e = 1.0 - nv, e2 = e * e, fr = (0.04 + 0.96 * e2 * e2 * e) * gloss, up = 2.0 * nv * n.y - v.y;
  highp float k = exp2(3.0 + 7.0 * gloss); mediump float s = pow(min((nv + nl) * inversesqrt(max(2.0 + 2.0 * vl, 1e-3)), 1.0), k) * (k * 0.04 + 0.32);
  return a * (SUN * nl + around(n) * ao) + (SUN * (s * nl) + mix(UP * 0.7, mix(vec3(0.36, 0.54, 0.62), uZenith, clamp(up * 1.4, 0.0, 1.0)), clamp(up * 3.0 + 0.4, 0.0, 1.0)) * (ao * ao)) * fr;
}
/** A lit leaf: light comes through it as well. */
mediump vec3 leafy(mediump vec3 a, mediump vec3 n, highp vec3 p, mediump float ao) {
  highp vec3 to = uEye - p; mediump vec3 v = to * inversesqrt(dot(to, to) + 1e-4); mediump float nl = dot(n, uSunDir), b = max(-dot(v, uSunDir), 0.0);
  return a * (SUN * (max(nl * 0.8 + 0.2, 0.0) * (0.4 + 0.6 * ao)) + (around(n) + vec3(4.1, 3.24, 0.65) * ((0.2 + 0.7 * b * b * b) * clamp(nl * 0.75 + 0.6, 0.0, 1.0))) * ao);
}
/** Foam, 0..1: threads first, then lace, then a sheet, the more there is of it. */
mediump float foam(highp vec2 q, mediump float much) {
  mediump float a = texture(uNoise, q / 17.0).b, b = texture(uNoise, q / 5.3 + 0.37).g, web = 1.0 - min(abs(a - 0.5) * 8.0, abs(b - 0.5) * 7.0 + 0.12);
  return smoothstep(0.0, 1.0, (web - 1.0 + much * 1.25) * 3.33) * min(much * 8.0, 1.0);
}
