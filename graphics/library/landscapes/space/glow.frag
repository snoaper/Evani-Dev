precision highp float;
#include <elsewhere>
in vec2 vQ; in vec3 vP; flat in vec4 vAt; flat in vec4 vOwn;
out vec4 o;
void main() {
  float r = length(vQ), far = distance(vP, uEye), dim = exp(-far * far / 1200000.0);
  if (vOwn.y < 0.5) {
    if (r > 1.42) discard; vec3 w = normalize(vP - vAt.xyz), a = normalize(uStars[0].xyz - vAt.xyz), b = normalize(uStars[1].xyz - vAt.xyz); float k = max(r - 1.0, 0.0), day = smoothstep(-0.55, 0.9, dot(w, a)) * uStars[0].w + smoothstep(-0.55, 0.9, dot(w, b)) * uStars[1].w, red = smoothstep(-0.2, 1.0, dot(w, RED));
    vec3 c = mix(lamp(vOwn.x), vec3(0.42, 0.62, 1.10), 0.62) * (0.05 + 0.15 * day) + DULL * red * 0.20; c *= (exp(-k * 26.0) * 0.75 + exp(-k * 7.5) * 0.30) * smoothstep(0.42, 0.25, k) * smoothstep(0.93, 1.0, r); o = vec4(c * dim, 0.0); return;
  }
  // The small fierce one. Its size is honest; what surrounds it is only light.
  float a = atan(vQ.y, vQ.x), k = max(r - 1.0, 0.0), t = uTime; vec4 g = texture(uNoise, vec2(a * 0.3183099 + t * 0.006, r * 0.05 - t * 0.02)), h = texture(uNoise, vec2(a * 0.6366198 - t * 0.011, 0.3 + t * 0.013));
  float ray = pow(h.r * 0.6 + h.b * 0.55, 5.0) * 3.0, s = r / vOwn.w; vec3 c = vec3(0.45, 0.95, 2.6) * (0.62 * exp(-k * 1.9) + 0.30 / (1.0 + k * k * 1.6) * (0.35 + ray) + 0.055 / (1.0 + k * 0.45)) * 2.1; c += vec3(1.3, 1.9, 2.8) * exp(-k * 9.0) * (0.8 + 1.2 * g.g);
  float cross_ = exp(-abs(vQ.y) * 1.8) * exp(-abs(vQ.x) * 0.20) + exp(-abs(vQ.x) * 1.8) * exp(-abs(vQ.y) * 0.34); c += vec3(0.5, 0.9, 2.0) * cross_ * 0.45; c *= smoothstep(1.0, 0.55, s); float alpha = 0.0, px = fwidth(r);
  if (r < 1.0 + px) {
    float z = sqrt(max(1.0 - r * r, 0.0)); vec2 q = vQ / (0.6 + 0.6 * z); vec4 b = texture(uNoise, q * 0.55 + vec2(t * 0.021, -t * 0.014)), e = texture(uNoise, q * 1.3 + b.rg * 0.4 - vec2(t * 0.03, 0.0)); float boil = b.g * e.b * 2.6; vec3 s2 = mix(vec3(0.7, 2.0, 7.5), vec3(5.5, 7.5, 11.0), clamp(boil + 0.25 * (1.0 - z), 0.0, 1.0));
    if (vOwn.z > 0.0) {
      // Open: a ring of fire round a hole, and in the hole a very small, very blue place that somebody will recognise.
      float w = 0.97 * vOwn.z, in_ = smoothstep(w, w - 0.10, r + (e.g - 0.5) * 0.12); vec2 p = vQ / 0.52 + vec2(0.05, 0.04); float pr = length(p); vec3 v = vec3(0.004, 0.006, 0.022) + vec3(0.9, 0.95, 1.0) * step(0.985, h12(floor(vQ * 46.0))) * 0.9;
      vec3 n = vec3(p, sqrt(max(1.0 - pr * pr, 0.0))), k3 = normalize(vec3(-0.5, 0.55, 0.65)); vec2 m = vec2(atan(n.x, n.z) * 0.32 + t * 0.006, n.y * 0.5); float land = smoothstep(0.50, 0.56, texture(uNoise, m * 0.62 + 0.21).r), cloud = smoothstep(0.50, 0.72, texture(uNoise, m * vec2(1.3, 2.1) + t * 0.002).b); vec3 earth = mix(vec3(0.015, 0.10, 0.36), mix(vec3(0.10, 0.22, 0.05), vec3(0.42, 0.30, 0.15), smoothstep(0.15, 0.4, abs(n.y))), land); earth = mix(earth, vec3(0.95), max(cloud, smoothstep(0.80, 0.9, abs(n.y)))); earth *= 0.05 + 1.5 * max(dot(n, k3), 0.0); earth += vec3(0.15, 0.42, 1.1) * pow(1.0 - n.z, 2.5) * (0.3 + max(dot(n, k3), 0.0));
      v = mix(v + vec3(0.12, 0.35, 1.0) * exp(-max(pr - 1.0, 0.0) * 9.0) * 0.6, earth, smoothstep(1.0, 0.97, pr)); s2 = mix(s2 * 0.8, v, in_);
    }
    alpha = smoothstep(1.0 + px, 1.0 - px, r); c = mix(c, s2, alpha);
  }
  o = vec4(c, alpha);
}
