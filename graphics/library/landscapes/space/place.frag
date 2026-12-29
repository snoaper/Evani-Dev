in vec3 vP; in vec3 vN; in vec3 vC; in vec4 vE; in vec2 vA; flat in float vK; flat in float vV;
out vec4 o;
#ifdef CUT
uniform vec4 uHoles[12];
#endif

/** Courses of stone on a face (metres along, metres up). x: how much of a joint is here, y: a number for the stone. Fades where it is too fine to see. */
vec2 course(vec2 q, vec2 size, float joint) {
  float row = floor(q.y / size.y); q.x += hash(vec2(row, 3.0)) * size.x; vec2 f = fract(q / size) * size, e = min(f, size - f); float w = max(length(dFdx(q)), length(dFdy(q)));
  return vec2((1.0 - smoothstep(joint, joint + 0.02 + w * 0.7, min(e.x, e.y))) * clamp(1.4 - w * 1.6 / size.y, 0.0, 1.0), hash(vec2(floor(q.x / size.x), row) + 17.0));
}

void main() {
  vec3 p = vP, n = normalize(vN), c = vC; float ao = vA.x, lamp = vA.y, gloss = 0.12, spec = 0.03, thin = 0.0, sharp = 0.0; vec3 glow = vec3(0.0); vec2 q = vE.xy;
#ifdef CUT
  float cut = -9.0, ragged = (texture(uNoise, p.xy * 0.11 + p.zz * 0.13).r - 0.5) * 2.6;
  for (int i = 0; i < 12; i++) { vec4 h = uHoles[i]; if (h.w <= 0.0) break; cut = max(cut, h.w + ragged - length(p - h.xyz)); }
  if (cut > 0.0) discard;
  if (!gl_FrontFacing) {
    // Inside: rough, dark, and nobody has swept.
    vec4 r = chip(p, n, 5.0); float h = r.r * 0.6 + r.a * 0.12; n = bump(p, -n, h); vec2 s = course(p.xy + p.zy, vec2(2.3, 1.1), 0.03);
    c = mix(c, vec3(dot(c, vec3(0.33))), 0.4) * (0.55 + 0.6 * r.g) * (1.0 - 0.6 * s.x);
    o = vec4(applyFog(c * (ambient(n) * 0.16 + vec3(0.05, 0.03, 0.02)) + c * welding(p, n) * 1.6 + vec3(2.4, 0.7, 0.14) * smoothstep(-1.1, 0.0, cut) * 0.5, p), 1.0); return;
  }
#endif
  float dist = length(p - uEye), near = 1.0 - smoothstep(60.0, 190.0, dist), e = min(min(vE.x, vE.z), min(vE.y, vE.w));
  int k = int(vK + 0.5);
#ifdef MIRROR
  if (p.y < 0.0) discard;
  if (k == 9) c *= 0.8;
#else
  vec4 g = chip(p, n, k == 5 ? 9.0 : 6.0); float h = 0.0;
  // Edges are worn: a little rounder, a little paler, and dirty right beside.
  float worn = smoothstep(0.16, 0.0, e) * near;
  if (k == 0 || k == 23 || k == 22) {
    vec2 size = k == 0 ? vec2(1.7, 0.86) : k == 23 ? vec2(2.4, 0.95) : vec2(2.9, 9.0); vec2 s = course(q, size, k == 22 ? 0.05 : 0.025);
    c *= (0.84 + 0.3 * s.y) * (1.0 - 0.55 * s.x) * (0.8 + 0.4 * g.r); h = g.r * 0.22 * near + g.a * 0.05 * near - s.x * 0.05 * near;
    if (k == 0) { float pit = smoothstep(0.62, 0.7, g.g) * near; c *= 1.0 - 0.45 * pit; h -= pit * 0.1; } // holes where the bronze was
    // Rain has run down from every ledge.
    c *= 1.0 - 0.28 * smoothstep(0.45, 0.8, texture(uNoise, vec2(q.x * 0.21, q.y * 0.012)).g) * smoothstep(5.0, 0.0, vE.w);
    c = mix(c, c * 1.3, worn * 0.7);
  } else if (k == 1) { c *= 0.82 + 0.34 * g.r; h = g.r * 0.1 * near + g.a * 0.03 * near; c = mix(c, c * 1.22, worn * 0.6); gloss = 0.2; }
  else if (k == 2) { // lacquer: deep, wet, and flaking at the edges
    c *= 0.9 + 0.2 * g.r; gloss = 0.72; spec = 0.045; float flake = smoothstep(0.62, 0.72, g.b + worn * 0.25) * near; c = mix(c, c * 0.45, flake * 0.6); h = g.r * 0.05 * near;
  } else if (k == 3) { // iron, painted sixty times
    vec2 r = fract(q * vec2(2.2, 2.2)) - 0.5; float rivet = (1.0 - smoothstep(0.1, 0.17, length(r))) * step(e, 0.42) * smoothstep(90.0, 30.0, dist); h = rivet * 0.05; c *= 0.82 + 0.36 * g.r; c = mix(c, vec3(0.3, 0.1, 0.035), smoothstep(0.66, 0.8, g.b) * 0.5); gloss = 0.35; spec = 0.05;
  } else if (k == 4) { // copper, a hundred winters on
    float run = texture(uNoise, vec2((p.x + p.z) * 0.32, p.y * 0.035)).g, old = smoothstep(0.42, 0.68, run + (g.r - 0.5) * 0.5); vec3 dark = vec3(0.085, 0.13, 0.095); c = mix(c * 1.12, mix(c, dark, 0.55), old * 0.75) * (0.86 + 0.3 * g.g); h = g.r * 0.06 * near; gloss = 0.3; spec = 0.05;
  } else if (k == 5) { float m = g.r * 0.65 + g.g * 0.25 + g.a * 0.1; h = m * 0.9; c *= 0.62 + 0.75 * m; float moss = smoothstep(0.35, 0.8, n.y) * smoothstep(0.45, 0.65, g.b); c = mix(c, vec3(0.13, 0.15, 0.05) * (0.7 + 0.6 * g.r), moss * 0.4); }
  else if (k == 6) { // an old house front: tall windows, shutters, a balcony on the second floor
    vec2 size = vec2(2.75, 3.75), i = floor(vec2(q.x / size.x, (q.y - 4.4) / size.y)), f = vec2(fract(q.x / size.x), fract((q.y - 4.4) / size.y)) * size - vec2(size.x * 0.5, 0.45);
    float w = max(length(dFdx(q)), length(dFdy(q))), up = step(4.4, q.y), pane = (1.0 - smoothstep(0.55, 0.55 + w, abs(f.x))) * smoothstep(-w, w, f.y) * (1.0 - smoothstep(2.35, 2.35 + w, f.y)) * up * step(vE.y + 1.1, vE.y + vE.w);
    float frame = (1.0 - smoothstep(0.82, 0.82 + w, abs(f.x))) * smoothstep(-0.25 - w, -0.25, f.y) * (1.0 - smoothstep(2.65, 2.65 + w, f.y)) * up, shop = (1.0 - up) * step(0.5, q.y) * step(q.y, 3.6) * smoothstep(0.0, 0.1, abs(fract(q.x / 4.1) - 0.5) - 0.06);
    float r = hash(i + floor(p.xz / 40.0) * 7.0), lit = step(1.0 - uCity.y * 1.25, r) * uCity.x;
    c *= (0.86 + 0.24 * g.r) * (1.0 - 0.22 * step(0.5, fract(q.y / 0.62)) * (1.0 - up)); c = mix(c, c * 1.25, frame); c = mix(c, vec3(0.035, 0.045, 0.06), max(pane, shop * 0.85)); gloss = mix(0.1, 0.75, max(pane, shop));
    glow += (vec3(1.0, 0.55, 0.2) * (0.5 + 0.8 * hash(i * 1.7)) * pane * lit * 1.5 + vec3(1.0, 0.7, 0.36) * shop * uCity.x * (0.5 + 0.7 * hash(vec2(floor(q.x / 4.1), 5.0)))) * 1.1;
    float rail = step(abs(i.y - 1.0), 0.1) * smoothstep(-0.32, -0.25, f.y) * (1.0 - smoothstep(0.62, 0.7, f.y)) * up; c = mix(c, c * 0.25, rail * (0.35 + 0.35 * step(0.6, fract(q.x * 5.0))));
  } else if (k == 7) { float plank = fract(q.y / 0.24 + floor(q.x / 3.0) * 0.37), w = fwidth(q.y / 0.24); c *= (0.72 + 0.5 * texture(uNoise, vec2(q.x * 0.05, q.y * 0.6)).g) * (1.0 - 0.6 * smoothstep(0.1 + w, 0.0, plank) * clamp(1.3 - w, 0.0, 1.0)); }
  else if (k == 8) { float seam = abs(fract(q.x / 0.62) - 0.5), w = fwidth(q.x / 0.62), row = fract(q.y / 0.4), v = fwidth(q.y / 0.4), red = step(c.b * 1.6, c.r); c *= 0.8 + 0.4 * g.r; c *= 1.0 - 0.4 * mix(smoothstep(0.42 - w, 0.5, seam) * clamp(1.2 - w, 0.0, 1.0), smoothstep(0.22 + v, 0.0, row) * clamp(1.2 - v, 0.0, 1.0), red); gloss = mix(0.42, 0.12, red); }
  else if (k == 9) { vec4 l = chip(p, n, 2.3); float m = l.r * 0.55 + l.a * 0.45; h = m * 0.8 * near; c *= 0.5 + 1.1 * m; ao *= 0.6 + 0.5 * m; thin = 0.5; gloss = 0.25; }
  else if (k == 10) { vec4 t = letter(floor(sqrt(c.r) * 255.0 + 0.5), vE.xy * 0.01); c = t.rgb * 0.92; sharp = 1.0; gloss = 0.3; glow += c * uCity.x * 0.35; }
  else if (k == 11) { glow += c * (0.85 + 3.4 * uCity.x); c *= 0.4; ao = 1.0; }
  else if (k == 12) { float stripe = step(0.5, fract(q.x / 1.0)); c = mix(c, vec3(0.8, 0.77, 0.7), stripe * step(2.4, vE.x + vE.z) * step(1.2, vE.y + vE.w)) * (0.85 + 0.25 * g.r); thin = 0.6; gloss = 0.05; }
  else if (k == 14) { vec2 s = course(q * 1.0, vec2(0.34, 0.26), 0.02), b = course(q, vec2(5.0, 5.0), 0.06); c *= (0.78 + 0.32 * s.y) * (1.0 - 0.4 * s.x) * (1.0 - 0.25 * b.x) * (0.75 + 0.5 * g.r); gloss = 0.32; }
  else if (k == 15) { c *= (0.78 + 0.3 * step(0.5, fract(q.x / 5.0))) * (0.72 + 0.56 * g.a); thin = 0.2; }
  else if (k == 16) { // bulbs in flower, or the leaves under them
    float leaf = step(c.r, c.g), f = texture(uNoise, p.xz * 0.9).a, r = texture(uNoise, p.xz * 0.37 + 0.3).a, d = clamp(dist / 130.0, 0.0, 1.0); vec3 green = vec3(0.07, 0.15, 0.035);
    c = leaf > 0.5 ? c * (0.55 + 0.8 * f) : mix(mix(green, c * (0.7 + 0.7 * r), smoothstep(0.38, 0.5, f)), c * 0.86 + green * 0.14, d); thin = 0.55; gloss = 0.2;
  } else if (k == 17) { c *= 0.8 + 0.3 * g.r; gloss = 0.95; spec = 0.06; if (n.y > 0.7) n = normalize(n + vec3(g.g - 0.5, 0.0, texture(uNoise, p.xz * 0.23 + uTime * 0.02).g - 0.5) * 0.12); }
  else if (k == 18) { float s = texture(uNoise, vec2(q.x * 1.3, q.y * 0.11)).a; c *= 0.55 + 0.9 * s; h = s * 0.12 * near; }
  else if (k == 19) { vec2 s = course(q, vec2(0.52, 0.17), 0.012); c *= (0.72 + 0.5 * s.y * near + 0.25 * (1.0 - near)) * (0.75 + 0.5 * g.r); c = mix(c, vec3(0.32, 0.29, 0.25), s.x * 0.5); }
  else if (k == 20) { // iron lace. Up close there is nothing between the bars; far away it is a darker shade of iron.
    vec2 f = fract(q / 2.1) - 0.5; float w = max(length(dFdx(q)), length(dFdy(q))) / 2.1, bar = min(min(abs(f.x + f.y), abs(f.x - f.y)) * 0.7, 0.5 - max(abs(f.x), abs(f.y))), a = 1.0 - smoothstep(0.045, 0.06 + w, bar);
    if (e > 0.3 && a < 0.5 && w < 0.22) discard; c *= (0.7 + 0.4 * g.r) * (w < 0.22 ? 1.0 : 0.62); gloss = 0.3;
  } else if (k == 21) { c *= 0.75 + 0.5 * g.r; float mid = abs(vE.x - vE.z), w = fwidth(vE.x); c = mix(c, vec3(0.62), (1.0 - smoothstep(0.14, 0.14 + w, mid)) * step(0.45, fract(vE.y / 6.0)) * 0.8); gloss = 0.35; }
  else if (k == 24) { c *= 0.86 + 0.26 * g.r; h = g.g * 0.05 * near; }
  else if (k == 25) { float r = hash(floor(p.xz * 0.21) + floor(p.y * 0.3)), lit = step(1.0 - uCity.y * 1.5, r); glow += c * uCity.x * (0.25 + 1.5 * lit); c = mix(vec3(0.03, 0.04, 0.055), c * 0.2, uCity.x); gloss = 0.8; spec = 0.05; }
  else if (k == 13) c *= 0.86 + 0.26 * g.r;
  if (k > 25) c *= 0.8 + 0.3 * step(0.12, abs(fract(q.y / 0.5) - 0.5)); // sailcloth on slats
  if (h != 0.0) n = bump(p, n, h);
#endif
  float lit = sunlight(p, n); vec3 col;
#ifdef MIRROR
  col = c * (uSunCol * max(dot(n, uSunDir), 0.0) * lit + ambient(n) * ao); if (k == 11 || k == 25) col += c * (0.85 + 3.0 * uCity.x);
  // The place on the water where this is seen, and what the water does to it.
  vec3 v = normalize(vec3(p.x, -p.y, p.z) - uEye), w = uEye + v * (uEye.y / max(-v.y, 1e-3)); float d = length(w - uEye); vec4 r1 = texture(uNoise, w.xz * vec2(0.021, 0.034) + uTime * vec2(0.004, 0.007)), r2 = texture(uNoise, w.xz * vec2(0.13, 0.17) - uTime * vec2(0.013, 0.008));
  float broken = r1.g * 0.55 + r2.b * 0.45; if (broken > 0.72 - 0.0035 * p.y * uCalm.x) discard;
  float f = 0.04 + 0.96 * pow(1.0 - clamp(-v.y, 0.0, 1.0), 4.0); col = mix(col * vec3(0.05, 0.09, 0.1) + uDeep, col * vec3(0.86, 0.9, 0.92), f); p = w;
#else
  col = surface(c, n, p, ao, gloss, spec, lit);
  if (thin > 0.0) col += c * uSunCol * lit * thin * pow(clamp(dot(normalize(p - uEye), uSunDir), 0.0, 1.0), 3.0) * 0.7 + c * uSunCol * lit * thin * 0.18;
  col += c * uLamp * uCity.x * lamp * (1.6 + 1.2 * max(n.y, 0.0)) + glow;
  col += c * welding(p, n);
#endif
  vec4 fog = veil(p); o = vec4(mix(col, fog.rgb, 1.0 - (1.0 - fog.a) * (1.0 - vV)), 1.0 - sharp * (1.0 - vV));
}
