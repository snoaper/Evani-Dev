// rock.glsl for a small chip: stone and leaves are mixed first and lit once.
vec3 look(Spot s) {
  highp vec3 w = abs(s.n); highp vec2 at = w.y > w.x && w.y > w.z ? s.p.xz : w.x > w.z ? s.p.zy : s.p.xy; mediump vec4 k = texture(uNoise, at / 17.0), f = texture(uNoise, at / 4.3); mediump vec3 n = s.n, a, tilt = (k.gba - 0.5) * 0.8 + (f.gba - 0.5) * 0.6; mediump float green = 1.0, ao;
  if (s.style > 0.5) { tilt *= 1.5; ao = clamp(0.05 + 0.75 * f.r + 0.4 * k.g, 0.15, 1.0); a = mix(vec3(0.022, 0.095, 0.016), vec3(0.13, 0.27, 0.035), k.b * 0.55 + f.g * 0.55); }
  else {
    mediump float run = texture(uNoise, vec2(s.p.x + s.p.z, s.p.y * 0.12) / 9.0 + s.seed).g; ao = 0.55 + 0.45 * f.r; green = clamp(n.y * 2.0 + k.g * 2.6 - 1.8, 0.0, 1.0) * 0.85;
    a = mix(vec3(0.34, 0.33, 0.29), vec3(0.72, 0.68, 0.58), k.r) * (0.7 + 0.5 * f.b); a = mix(a, vec3(0.13, 0.135, 0.12), clamp(run * 5.0 - 2.6, 0.0, 1.0) * 0.75); a = mix(a, vec3(0.50, 0.34, 0.19), clamp(k.b * 5.0 - 3.0, 0.0, 0.5)) * clamp(0.36 + s.p.y * 0.14 + k.g * 0.4, 0.42, 1.0);
    a = mix(a, vec3(0.05, 0.15, 0.025) * (0.6 + 0.9 * f.g), green);
  }
  n = normalize(n + tilt); mediump float nl = dot(n, uSunDir); return a * (SUN * max(mix(nl, nl * 0.6 + 0.12, green), 0.0) + (around(n) + vec3(1.2, 0.95, 0.19) * (green * clamp(nl * 0.75 + 0.6, 0.0, 1.0))) * ao);
}
vec3 core(Spot s) { return look(s) * 0.55; }
