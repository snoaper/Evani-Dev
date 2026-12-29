#include <moon>
uniform vec4 uAt; uniform vec4 uWay;
in vec3 vP; in vec2 vQ;
out vec4 o;
float h13(vec3 p) { p = fract(p * 0.1031); p += dot(p, p.zyx + 31.32); return fract((p.x + p.y) * p.z); }
/** Stars that can be bent: one to a cell of a cube. */
vec3 specks(vec3 d, float n) {
  vec3 a = abs(d); float k = max(a.x, max(a.y, a.z)); vec3 q = d / k * n, i = floor(q), c = vec3(0.0);
  float h = h13(i + 7.0); vec3 p = (i + 0.25 + 0.5 * vec3(h13(i + 1.3), h13(i + 5.1), h13(i + 9.7))); float r = length(cross(normalize(p), d)) * n;
  return mix(vec3(0.75, 0.86, 1.0), vec3(1.0, 0.8, 0.6), fract(h * 57.0)) * exp(-r * r * 260.0) * step(0.62, h) * (0.6 + 9.0 * pow(fract(h * 91.0), 6.0));
}

void main() {
  vec3 v = normalize(vP - uEye); float r = length(vQ), open = uWay.w;
#ifdef LENS
  // Light that passes close by comes from further round: the sky is dragged into rings. Below the horizon there is no sky to bend.
  float pull = 1.0 / max(r * r, 0.6), fade = smoothstep(3.6, 1.7, r) * smoothstep(-0.02, 0.06, v.y) * open; if (r < 0.9 || fade < 0.004) discard;
  vec3 c = normalize(uAt.xyz - uEye), side = normalize(v - c * dot(v, c) + 1e-5), d = normalize(v - side * pull * 0.85);
  vec3 s = sky(d) * (1.0 + 1.6 * pull) + specks(d, 26.0) * (1.0 + 2.0 * pull) + vec3(0.32, 0.4, 1.4) * exp(-(r - 1.05) * 5.5) * 0.9;
  o = vec4(s * fade, fade);
#else
  if (r > 1.0) discard;
  float a = atan(vQ.y, vQ.x); vec3 n = uWay.xyz * -sign(dot(uWay.xyz, v)); vec2 q = vQ * uAt.w; float px = max(length(dFdx(vP)), length(dFdy(vP)));
  // Ten blades. The edge of each runs straight from one side of the gap to the other.
  float turn = 0.62831853, ease_ = open * open * (3.0 - 2.0 * open), gap = ease_ * 1.08, b = a + (1.0 - ease_) * 0.9, k = floor(b / turn), m = (b - (k + 0.5) * turn), reach = r * cos(m) - gap;
  if (open < 0.02 || (open < 0.999 && reach > 0.0)) {
    float lit = sunlight(vP, n), blade = b / turn - r * 1.35, t = fract(blade), id = floor(blade); vec3 A = mix(vec3(0.05, 0.052, 0.06), vec3(0.075, 0.076, 0.084), h13(vec3(id, 3.0, 1.0))) * (0.7 + 0.6 * texture(uNoise, q / 5.0).b);
    A *= smoothstep(0.0, 0.05, t) * (0.75 + 0.4 * t); float lip = smoothstep(0.075, 0.06, abs(t - 0.09)) * smoothstep(0.16, 0.2, r); A = mix(A, mix(vec3(0.7, 0.4, 0.012), vec3(0.015), step(0.5, fract(r * 9.0))), lip * step(r, 0.93));
    vec3 s = A * (SUNSHINE * max(dot(n, SUN), 0.0) * lit + earthshine(n) * 1.5 + vec3(0.17, 0.16, 0.15)) + vec3(0.5, 0.45, 1.6) * smoothstep(0.02, 0.0, abs(reach)) * open * 4.0; s += vec3(0.05, 0.035, 0.16) * smoothstep(0.12, 0.0, r);
    o = vec4(s, 1.0); return;
  }
  // Another sky, further in than it can be. It turns, and it is awake.
  float swirl = 2.6 / (r + 0.42) + uTime * 0.35, cs = cos(swirl), sn = sin(swirl); vec2 w = mat2(cs, sn, -sn, cs) * vQ; float deep = 1.0 / (r + 0.16);
  vec4 g = texture(uNoise, w * 0.34 + vec2(uTime * 0.011, 0.0)), f = texture(uNoise, w * 0.9 + g.xy * 0.22 - vec2(0.0, uTime * 0.017)); vec3 d = normalize(v + vec3(w.x, w.y, 0.0) * 0.55);
  float arms = smoothstep(0.32, 0.86, g.r * 0.62 + f.g * 0.5); vec3 c = mix(vec3(0.02, 0.015, 0.11), vec3(0.1, 0.42, 0.8), arms) + vec3(0.95, 0.16, 0.62) * pow(max(f.r * g.b * 1.9 - 0.12, 0.0), 2.0) * 1.7;
  c = c * (0.35 + 0.5 * deep) + specks(d, 19.0) * 2.4; c += vec3(1.5, 1.15, 2.6) * exp(-r * r * 26.0) * 2.2 + vec3(1.0, 0.72, 0.42) * exp(-r * 9.0) * 1.6;
  float rim = smoothstep(0.8, 1.0, r); c += vec3(0.3, 0.55, 2.4) * rim * rim * (1.3 + 0.9 * sin(a * 7.0 + uTime * 3.1) * sin(a * 3.0 - uTime * 2.3)) + vec3(1.2, 1.5, 3.0) * smoothstep(0.965, 1.0, r) * 2.0;
  o = vec4(c * smoothstep(0.0, 0.25, open), 0.35);
#endif
}

