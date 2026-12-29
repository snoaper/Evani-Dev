precision highp float;
#include <elsewhere>
uniform vec4 uHead;     // the welding light where rail is being laid
in vec3 vP; in vec3 vN; in vec3 vD; in vec3 vQ; in vec2 vH;
flat in vec4 vAt; flat in vec4 vSize; flat in vec4 vWay; flat in vec4 vSide;
out vec4 o;
#ifdef CUT
flat in vec4 vA; flat in vec4 vB;
float hole(vec4 h) { return h.w <= 0.0 ? -9.0 : h.w + (texture(uNoise, vP.xy * 0.11 + vP.zz * 0.13).r - 0.5) * 2.6 - length(vP - h.xyz); }
#endif
/** Noise without the finest of its grain, and smooth however close you come: a slope made from it has no steps. */
vec4 soft(vec2 p, float lod) { p = mat2(0.883, 0.469, -0.469, 0.883) * p; if (lod > 3.0) return textureLod(uNoise, p, lod); p = p * 32.0 + 0.5; vec2 i = floor(p), f = p - i; f = f * f * (3.0 - 2.0 * f); return textureLod(uNoise, (i + f - 0.5) / 32.0, 3.0); }
vec4 wrap(vec3 q, vec3 n, float m) { vec3 w = max(abs(n) - 0.22, 0.0); w /= w.x + w.y + w.z; q /= m; float l = log2(max(length(dFdx(q)), length(dFdy(q))) * 256.0 + 1e-6); return soft(q.zy, l) * w.x + soft(q.xz, l) * w.y + soft(q.xy, l) * w.z; }
/** Tilt a normal by a height h in metres. */
vec3 bump(vec3 p, vec3 n, float h) { vec3 x = dFdx(p), y = dFdy(p), a = cross(y, n), b = cross(n, x); float d = dot(x, a); return normalize(abs(d) * n - sign(d) * (dFdx(h) * a + dFdy(h) * b)); }
/** Its own ring throws a shadow across it. */
float shade(vec3 l) {
  if (vSide.y <= 0.0) return 1.0; float k = dot(l, vWay.xyz); if (abs(k) < 1e-3) return 1.0; float t = dot(vAt.xyz - vP, vWay.xyz) / k; if (t < 0.0) return 1.0;
  float r = length(vP + l * t - vAt.xyz); return 1.0 - 0.80 * smoothstep(vSide.x - 0.8, vSide.x + 0.8, r) * smoothstep(vSide.y + 0.8, vSide.y - 0.8, r) * (0.6 + 0.6 * texture(uNoise, vec2(r * 0.043, 0.37)).g);
}
/** The small fierce sun. open: whether you can see through it. */
vec3 sun(float open) {
  vec3 f = normalize(uEye - vAt.xyz), x = normalize(cross(vec3(0.0, 1.0, 0.0), f) + 1e-5), y = cross(f, x); vec2 Q = vec2(dot(vD, x), dot(vD, y)) * 1.0; float r = length(Q), z = sqrt(max(1.0 - r * r, 0.0)), t = uTime, far = distance(uEye, vAt.xyz); vec2 q = Q / (0.6 + 0.6 * z);
  vec4 b = texture(uNoise, q * 0.55 + vec2(t * 0.021, -t * 0.014)), e = texture(uNoise, q * 1.3 + b.rg * 0.4 - vec2(t * 0.03, 0.0)); float boil = b.g * e.b * 2.6;
  vec3 s = mix(mix(vec3(0.02, 0.22, 2.3), vec3(1.5, 2.9, 5.2), clamp(boil * boil * 1.3 + 0.35 * (1.0 - z) * (1.0 - z), 0.0, 1.0)), vec3(3.0, 4.5, 7.0), smoothstep(140.0, 700.0, far)); if (open <= 0.0) return s;
  // A ring of fire round a hole, and in the hole a very small, very blue place that somebody will recognise.
  float w = 0.97 * open, in_ = smoothstep(w, w - 0.10, r + (e.g - 0.5) * 0.12); vec2 p = Q / 0.52 + vec2(0.05, 0.04); float pr = length(p); vec3 v = vec3(0.004, 0.006, 0.022) + vec3(0.8, 0.9, 1.0) * step(0.988, h12(floor(Q * 46.0))) * 0.8;
  vec3 n = vec3(p, sqrt(max(1.0 - pr * pr, 0.0))); const vec3 L = vec3(-0.506, 0.557, 0.658); vec2 m = vec2(atan(n.x, n.z) * 0.32 + t * 0.006, n.y * 0.5); float land = smoothstep(0.50, 0.56, texture(uNoise, m * 0.62 + 0.21).r), cloud = smoothstep(0.50, 0.72, texture(uNoise, m * vec2(1.3, 2.1) + t * 0.002).b);
  vec3 earth = mix(vec3(0.015, 0.10, 0.36), mix(vec3(0.10, 0.22, 0.05), vec3(0.42, 0.30, 0.15), smoothstep(0.15, 0.4, abs(n.y))), land); earth = mix(earth, vec3(0.95), max(cloud, smoothstep(0.80, 0.9, abs(n.y)))); earth *= 0.05 + 1.5 * max(dot(n, L), 0.0); earth += vec3(0.15, 0.42, 1.1) * pow(max(1.0 - n.z, 0.0), 2.5) * (0.3 + max(dot(n, L), 0.0));
  return mix(s * 0.8, mix(v + vec3(0.12, 0.35, 1.0) * exp(-max(pr - 1.0, 0.0) * 9.0) * 0.6, earth, smoothstep(1.0, 0.97, pr)), in_);
}
void main() {
  if (vSize.w > 8.5) { o = vec4(sun(vSide.x), 0.0); return; }
#ifdef CUT
  float cut = max(hole(vA), hole(vB)); if (cut > 0.0) discard;
#endif
  vec3 v = uEye - vP, n0 = normalize(vN); float far = length(v), s = vSize.w; v /= far; vec4 t = wrap(vQ, vD, 58.0); vec3 lit = lamp(s), A, E = vec3(0.0); float H = 0.0, wet = 0.0, fine = 0.5, close = smoothstep(95.0, 30.0, far);
  if (far < 95.0) fine = mix(0.5, texture(uNoise, (abs(vD.y) > 0.6 ? vQ.xz : abs(vD.x) > 0.6 ? vQ.zy : vQ.xy) * 0.13).b, close);
  // c: highland or lowland, with a coast that wanders. low: the bottoms of hollows.
  float c = smoothstep(0.34, 0.66, vH.y + (t.r - 0.5) * 0.85), coast = 1.0 - abs(2.0 * c - 1.0), low = smoothstep(-0.2, -1.1, vH.x);
  if (s < 0.5) { // moss, and lakes that are not water
    A = mix(vec3(0.018, 0.150, 0.060), vec3(0.190, 0.420, 0.020), smoothstep(0.35, 0.65, t.b)); A = mix(A, vec3(0.78, 0.68, 0.07), smoothstep(0.52, 0.70, t.g) * 0.8); H = t.b * 1.6 + c * 1.4;
    wet = 1.0 - smoothstep(0.10, 0.28, c); A = mix(A, vec3(0.085, 0.004, 0.110), wet); H = mix(H, 0.0, wet); E = vec3(1.25, 0.10, 0.80) * (smoothstep(0.02, 0.20, c) * smoothstep(0.42, 0.22, c) * 0.95 + wet * (0.05 + 0.16 * smoothstep(0.45, 0.65, t.b)));
  } else if (s < 1.5) { // coral: folds that grew, and lagoons that glow
    float k = 1.0 - abs(2.0 * t.b - 1.0), m = smoothstep(0.35, 0.95, k); A = mix(vec3(0.44, 0.050, 0.120), vec3(0.95, 0.270, 0.200), m); A = mix(A, vec3(1.0, 0.72, 0.56), smoothstep(0.82, 1.0, k) * 0.8); A = mix(vec3(0.150, 0.020, 0.085), A, 0.25 + 0.75 * c); H = k * 1.7 + c;
    E = lit * (1.0 - smoothstep(0.0, 0.30, c)) * (0.18 + 0.55 * t.g);
  } else if (s < 2.5) { // ice in plates, and light in the cracks between them
    float k = abs(t.b - 0.5) + 0.02, m = smoothstep(0.050, 0.020, k) * smoothstep(0.9, 0.4, c); A = mix(vec3(0.080, 0.230, 0.520), vec3(0.80, 0.90, 0.98), c * 0.75 + 0.25 * smoothstep(0.3, 0.7, t.g)); H = c * 2.2 - m * 0.5 + t.g * 0.5; E = lit * (m * 1.2 + smoothstep(0.16, 0.0, k) * (1.0 - c) * 0.10); wet = 0.30 + 0.25 * (1.0 - c);
  } else if (s < 3.5) { // black plates over something hot
    float k = abs(t.b - 0.5) + c * 0.16, m = smoothstep(0.075, 0.0, k), beat = 0.8 + 0.2 * sin(uTime * 0.9 + t.r * 17.0); A = mix(vec3(0.030, 0.024, 0.036), vec3(0.230, 0.170, 0.180), c * smoothstep(0.35, 0.7, t.g)); H = smoothstep(0.0, 0.16, k) * 1.5 + c; E = vec3(3.4, 0.72, 0.07) * m * m * beat * 1.3 + vec3(0.80, 0.085, 0.014) * smoothstep(0.26, 0.0, k) * beat * 0.75;
  } else if (s < 4.5) { // seas of sand round islands of purple stone
    float y = dot(vQ, vWay.xyz) + (t.r - 0.5) * 30.0, k = 0.5 + 0.5 * sin(y * 0.85), w = smoothstep(260.0, 110.0, far) * (1.0 - c); A = mix(vec3(0.98, 0.50, 0.10), vec3(1.0, 0.72, 0.30), k * w * 0.8 + 0.25 * t.b); A *= mix(1.0, 0.78 + 0.30 * k, w); A = mix(A, mix(vec3(0.20, 0.045, 0.150), vec3(0.46, 0.130, 0.250), t.g), smoothstep(0.45, 0.62, c)); H = k * 0.45 * w + c * 2.4 + t.b * 0.6 * c; E = lit * coast * coast * coast * 0.30 * smoothstep(0.5, 0.7, t.b);
  } else { // velvet, and something that writes on it
    float k = fract(t.r * 5.0 + t.b * 1.6), g = smoothstep(0.085, 0.030, abs(k - 0.5)) * smoothstep(0.85, 0.45, c); A = mix(vec3(0.095, 0.022, 0.235), vec3(0.47, 0.095, 0.520), smoothstep(0.32, 0.66, t.b * 0.6 + c * 0.4)); A = mix(A, vec3(0.92, 0.48, 0.82), smoothstep(0.56, 0.74, t.g) * c * 0.7); H = t.b * 1.5 + c * 1.4; E = lit * g * (0.35 + 0.7 * smoothstep(0.35, 0.65, t.g));
  }
  A *= (0.74 + 0.52 * fine) * (1.0 - 0.35 * low); H += fine * 0.30 * close * (1.0 - min(wet * 2.0, 1.0)); vec3 n = bump(vP, n0, H * smoothstep(480.0, 60.0, far));
  vec3 a = normalize(uStars[0].xyz - vP), b = normalize(uStars[1].xyz - vP); float sa = shade(a), sb = shade(b);
  // Whatever is on the far side of the planet is dark, whichever way a bump on it leans.
  sa *= smoothstep(-0.08, 0.16, dot(vD, a)); sb *= smoothstep(-0.08, 0.16, dot(vD, b));
  vec3 col = A * shine(vP, n, sa, sb, 0.05); float day = max(dot(vD, a), 0.0) * uStars[0].w * sa + max(dot(vD, b), 0.0) * uStars[1].w * sb, fr = pow(1.0 - clamp(dot(n0, v), 0.0, 1.0), 3.0);
  if (wet > 0.0) col += wet * (min(glint(vP, n, v, sa, 240.0) * 0.4, vec3(4.0)) + haze(reflect(-v, n)) * (0.5 + 2.4 * fr)); col += E;
  // A thin shell of air, seen edge on.
  col += mix(lit, vec3(0.42, 0.60, 1.0), 0.6) * fr * (0.05 + 0.20 * min(day, 2.5));
  vec3 w = uHead.xyz - vP; col += A * vec3(9.0, 4.0, 1.4) * uHead.w * max(dot(n, normalize(w)), 0.0) * 24.0 / (dot(w, w) + 24.0);
#ifdef CUT
  col = mix(col, lit * 1.3 + 0.05, smoothstep(-1.1, -0.05, cut) * 0.9);
#endif
  o = vec4(air(col, vP), 1.0);
}
