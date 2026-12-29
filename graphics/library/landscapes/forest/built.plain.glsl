
in mediump vec4 vSoft; in mediump float vNl;
/** A frieze of nobody in particular: spirals, steps, and open mouths. 0 deep, 1 not touched; w: how large a pixel is on it. */
mediump float relief(vec2 q, float seed, mediump float w) {
  vec2 i = floor(q); mediump vec2 f = fract(q) - 0.5, e = abs(f); mediump float h = texelFetch(uDice, ivec2(i + floor(seed * 50.0)) & 127, 0).r, big = max(e.x, e.y), sharp = 1.0 / (w + 0.02), a; if (h > 0.5) f.x = -f.x;
  if (h < 0.45) { float r = length(f); a = abs(fract(r * 3.2 - atan(f.y, f.x) * 0.159) - 0.5) * 16.0 - 1.0; }
  else if (h < 0.75) a = 0.5 + (abs(fract(big * 4.14) - 0.5) - 0.25) * sharp * 0.24;
  else { mediump vec2 m = abs(f - vec2(0.0, -0.12)) - vec2(0.26, 0.14), y = abs(vec2(e.x - 0.2, f.y - 0.2)) - vec2(0.09, 0.05); a = 0.5 + min(max(m.x, m.y), max(y.x, y.y)) * sharp; }
  return clamp(a, 0.0, 1.0) * clamp((0.43 - big) * sharp + 0.5, 0.0, 1.0);
}
vec3 look(Spot s) {
  vec3 q = s.q; mediump vec3 n = s.n; float kind = s.style; bool up = n.y > 0.6, broad = abs(q.z) > s.b - 0.05 && abs(n.y) < 0.6;
  if (kind > 12.5 && kind < 13.5) {
    sharp = 1.0; if (!broad) return vec3(0.3) * (vSoft.rgb + uSunCol * (vSoft.a * max(vNl, 0.0))); mediump vec3 ink = letter(s.u, signUv(s)).rgb; mediump float rot = clamp((chip(s.p, n, 11.0).g * 0.7 + 0.35 * clamp(1.0 - q.y * 0.83, 0.0, 1.0)) * 5.5 - 3.4, 0.0, 1.0);
    return mix(ink * 0.92, vec3(0.05, 0.1, 0.025), rot) * (vSoft.rgb + uSunCol * (vSoft.a * max(vNl, 0.0)) + 0.22);
  }
  vec2 f = up ? q.xz : vec2(broad ? q.x : q.z, q.y); mediump vec4 k = texture(uNoise, onto(s.p, n) / 11.0); mediump vec3 a; mediump float ao = 1.0;
  if (kind < 11.5) {
    vec2 g = f / vec2(3.4, 1.9); g.x += 0.5 * mod(floor(g.y), 2.0); mediump vec2 e = abs(fract(g) - 0.5); mediump float joint = clamp(max(e.x, e.y) * 16.7 - 7.2, 0.0, 1.0), drip = texture(uNoise, vec2(f.x / 9.0 + s.seed, f.y / 60.0)).g;
    a = mix(vec3(0.15, 0.14, 0.11), vec3(0.4, 0.35, 0.27), texelFetch(uDice, ivec2(floor(g) + floor(s.seed * 99.0)) & 127, 0).g * 0.45 + k.r * 0.55);
    if (kind > 10.5 && !up) { float z = s.v > 0.0 || s.u > 1.5 ? 5.5 : 4.2; vec2 w_ = fwidth(f); mediump float w = max(w_.x, w_.y) / z; a *= 0.42 + 0.75 * mix(0.5, relief(vec2(f.x / z + 0.5, f.y / z), s.seed, w), clamp(1.3 - w * 3.7, 0.0, 1.0)); }
    a *= 1.0 - 0.45 * clamp(drip * 4.0 - 2.0, 0.0, 1.0); ao = 1.0 - 0.5 * joint;
    a = mix(a, mix(vec3(0.02, 0.06, 0.012), vec3(0.09, 0.16, 0.022), k.a), clamp(((up ? 0.62 : 0.12) + k.g * 0.5 + joint * 0.15 + drip * 0.22) * 3.7 - 1.67, 0.0, 1.0));
  } else if (kind < 12.5) a = mix(vec3(0.11, 0.07, 0.04), vec3(0.3, 0.2, 0.12), texture(uNoise, vec2(q.x / 9.0 + s.seed * 5.0, q.z / 2.0)).g) * (0.45 + 0.55 * clamp(abs(abs(q.x) - s.a) * 8.3, 0.0, 1.0));
  else a = mix(vec3(0.1, 0.075, 0.05), vec3(0.24, 0.18, 0.12), k.r);
  return lay(a * (0.6 + 0.4 * ao) * (0.8 + 0.4 * k.g), vec4(vSoft.rgb * ao, vSoft.a), vNl, k, 0.4);
}
