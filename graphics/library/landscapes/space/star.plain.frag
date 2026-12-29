precision highp float;
#include <elsewhere>
in vec2 vQ; flat in mediump vec2 vOpen; // whether you can see through it, how far off it is
out vec4 o;
/** The small fierce sun: globe.frag, sun(). */
void main() {
  float t = uTime; vec2 Q = vQ; mediump float r2 = min(dot(Q, Q), 1.0), z = sqrt(1.0 - r2); vec2 q = Q / (0.6 + 0.6 * z);
  mediump vec4 b = texture(uNoise, q * 0.55 + vec2(t * 0.021, -t * 0.014)), e = texture(uNoise, q * 1.3 + b.rg * 0.4 - vec2(t * 0.03, 0.0)); mediump float boil = b.g * e.b * 2.6;
  mediump vec3 s = mix(mix(vec3(0.02, 0.22, 2.3), vec3(1.5, 2.9, 5.2), clamp(boil * boil * 1.3 + 0.35 * (1.0 - z) * (1.0 - z), 0.0, 1.0)), vec3(3.0, 4.5, 7.0), vOpen.y);
  if (vOpen.x > 0.0) {
    // A ring of fire round a hole, and in the hole a very small, very blue place that somebody will recognise.
    mediump float w = 0.97 * vOpen.x, in_ = smoothstep(w, w - 0.10, sqrt(r2) + (e.g - 0.5) * 0.12); vec2 p = Q / 0.52 + vec2(0.05, 0.04); float pr = length(p); mediump vec3 c = vec3(0.004, 0.006, 0.022) + vec3(0.12, 0.35, 1.0) * exp(-max(pr - 1.0, 0.0) * 9.0) * 0.6;
    if (pr < 1.0) {
      vec3 n = vec3(p, sqrt(1.0 - pr * pr)); vec2 m = vec2(atan(n.x, n.z) * 0.32 + t * 0.006, n.y * 0.5); mediump float land = smoothstep(0.50, 0.56, texture(uNoise, m * 0.62 + 0.21).r), cloud = smoothstep(0.50, 0.72, texture(uNoise, m * vec2(1.3, 2.1) + t * 0.002).b), ay = abs(n.y), l = max(dot(n, vec3(-0.506, 0.557, 0.658)), 0.0), k = 1.0 - n.z;
      mediump vec3 earth = mix(mix(vec3(0.015, 0.10, 0.36), mix(vec3(0.10, 0.22, 0.05), vec3(0.42, 0.30, 0.15), smoothstep(0.15, 0.4, ay)), land), vec3(0.95), max(cloud, smoothstep(0.80, 0.9, ay))) * (0.05 + 1.5 * l) + vec3(0.15, 0.42, 1.1) * (k * k * sqrt(k)) * (0.3 + l); c = mix(c, earth, smoothstep(1.0, 0.97, pr));
    } else c += vec3(0.64, 0.72, 0.8) * step(0.988, h12(floor(Q * 46.0)));
    s = mix(s * 0.8, c, in_);
  }
  o = vec4(s, 0.0);
}
