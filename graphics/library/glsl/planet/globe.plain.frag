// globe.frag for a small chip: a planet. The light was worked out at the corners, the ring's shadow as well; the small suns have a picture of their own (star.plain.frag).
precision highp float;
#include <elsewhere>
uniform vec4 uHead;
in vec3 vP; in mediump vec3 vN; in vec3 vQ; in mediump vec4 vH; in mediump vec4 vAir; in mediump vec3 vA1; in mediump vec3 vB1; flat in mediump vec3 vLamp; flat in vec4 vKind; // vH: height, country, how far round it turns away, how close
out vec4 o;
#ifdef CUT
flat in vec4 vA; flat in vec4 vB;
float hole(vec4 h) { return h.w <= 0.0 ? -9.0 : h.w + (texture(uNoise, vP.xy * 0.11 + vP.zz * 0.13).r - 0.5) * 2.6 - length(vP - h.xyz); }
#endif
void main() {
#ifdef CUT
  float cut = max(hole(vA), hole(vB)); if (cut > 0.0) discard;
#endif
  // Noise from three sides, each as much as the ground faces that way. Smooth: close by, the finest of its grain would only be steps.
  mediump vec3 w = max(abs(vN) - 0.3, 0.0); w /= w.x + w.y + w.z; vec3 q = vQ / 58.0; mediump float s = vKind.x, c, coast, wet = 0.0, H; mediump vec3 t = texture(uNoise, q.zy, 0.7).rgb * w.x + texture(uNoise, q.xz, 0.7).rgb * w.y + texture(uNoise, q.xy, 0.7).rgb * w.z, A, E = vec3(0.0);
  // c: highland or lowland, with a coast that wanders.
  c = smoothstep(0.34, 0.66, vH.y + (t.r - 0.5) * 0.85);
  if (s < 0.5) { // moss, and lakes that are not water
    wet = clamp(1.55 - c * 5.5, 0.0, 1.0); A = mix(mix(mix(vec3(0.018, 0.150, 0.060), vec3(0.190, 0.420, 0.020), clamp(t.b * 3.33 - 1.17, 0.0, 1.0)), vec3(0.78, 0.68, 0.07), clamp(t.g * 4.44 - 2.31, 0.0, 0.8)), vec3(0.085, 0.004, 0.110), wet); H = (t.b * 1.6 + c * 1.4) * (1.0 - wet);
    E = vec3(1.25, 0.10, 0.80) * (clamp(c * 5.5 - 0.1, 0.0, 1.0) * clamp(2.1 - c * 5.0, 0.0, 1.0) * 0.95 + wet * (0.05 + 0.16 * clamp(t.b * 5.0 - 2.25, 0.0, 1.0)));
  } else if (s < 1.5) { // coral: folds that grew, and lagoons that glow
    mediump float k = 1.0 - abs(2.0 * t.b - 1.0); A = mix(vec3(0.150, 0.020, 0.085), mix(mix(vec3(0.44, 0.050, 0.120), vec3(0.95, 0.270, 0.200), smoothstep(0.35, 0.95, k)), vec3(1.0, 0.72, 0.56), clamp(k * 5.5 - 4.5, 0.0, 0.8)), 0.25 + 0.75 * c); H = k * 1.7 + c;
    E = vLamp * (clamp(1.0 - c * 3.33, 0.0, 1.0) * (0.18 + 0.55 * t.g));
  } else if (s < 2.5) { // ice in plates, and light in the cracks between them
    mediump float k = abs(t.b - 0.5), m = clamp(1.0 - k * 33.0, 0.0, 1.0) * clamp(1.8 - c * 2.0, 0.0, 1.0); A = mix(vec3(0.080, 0.230, 0.520), vec3(0.80, 0.90, 0.98), c * 0.75 + 0.25 * clamp(t.g * 2.5 - 0.75, 0.0, 1.0)); H = c * 2.2 - m * 0.5 + t.g * 0.5; E = vLamp * (m * 1.2 + clamp(0.87 - k * 6.2, 0.0, 1.0) * (1.0 - c) * 0.10); wet = 0.55 - 0.25 * c;
  } else if (s < 3.5) { // black plates over something hot
    mediump float k = abs(t.b - 0.5) + c * 0.16, m = clamp(1.0 - k * 13.3, 0.0, 1.0), beat = 0.8 + 0.2 * sin(uTime * 0.9 + t.r * 17.0); A = mix(vec3(0.030, 0.024, 0.036), vec3(0.230, 0.170, 0.180), c * clamp(t.g * 2.86 - 1.0, 0.0, 1.0)); H = smoothstep(0.0, 0.16, k) * 1.5 + c; E = (vec3(4.42, 0.94, 0.09) * (m * m) + vec3(0.60, 0.064, 0.0105) * clamp(1.0 - k * 3.85, 0.0, 1.0)) * beat;
  } else if (s < 4.5) { // seas of sand round islands of purple stone
    float y = vKind.y + dot(vQ, vKind.yzw) * 0.0 + dot(vQ - vec3(0.0), vec3(0.0)); mediump float k = 0.5 + 0.5 * sin(vH.x * 0.0 + dot(vQ, vKind.yzw) * 0.85 + (t.r - 0.5) * 25.5), v = vH.w * (1.0 - c); A = mix(mix(vec3(0.98, 0.50, 0.10), vec3(1.0, 0.72, 0.30), k * v * 0.8 + 0.25 * t.b) * mix(1.0, 0.78 + 0.30 * k, v), mix(vec3(0.20, 0.045, 0.150), vec3(0.46, 0.130, 0.250), t.g), clamp(c * 5.9 - 2.65, 0.0, 1.0));
    coast = 1.0 - abs(2.0 * c - 1.0); H = k * 0.45 * v + c * (2.4 + t.b * 0.6); E = vLamp * (coast * coast * coast * 0.30 * clamp(t.b * 5.0 - 2.5, 0.0, 1.0));
  } else { // velvet, and something that writes on it
    mediump float g = clamp(1.55 - abs(fract(t.r * 5.0 + t.b * 1.6) - 0.5) * 18.2, 0.0, 1.0) * clamp(2.1 - c * 2.5, 0.0, 1.0); A = mix(mix(vec3(0.095, 0.022, 0.235), vec3(0.47, 0.095, 0.520), clamp(t.b * 1.76 + c * 1.18 - 0.94, 0.0, 1.0)), vec3(0.92, 0.48, 0.82), clamp(t.g * 5.5 - 3.1, 0.0, 1.0) * c * 0.7); H = t.b * 1.5 + c * 1.4; E = vLamp * (g * (0.35 + 0.7 * clamp(t.g * 3.33 - 1.17, 0.0, 1.0)));
  }
  // Tilt it by what the height does from one pixel to the next.
  float h = H * vKind.w; vec3 x = dFdx(vP), y = dFdy(vP), n0 = vN, a = cross(y, n0), b = cross(n0, x); float d = dot(x, a); mediump vec3 n = normalize(abs(d) * n0 - sign(d) * (dFdx(h) * a + dFdy(h) * b));
  mediump vec3 col = A * (shine(n, vA1, vB1) * vH.x) + E; mediump float e2 = vH.z * vH.z, fr = e2 * vH.z;
  o = vec4(col, 1.0);
}
