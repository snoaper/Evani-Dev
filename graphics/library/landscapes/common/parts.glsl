// Small shared pieces for everything built out of boxes.
uniform vec4 uPit;  // the nearest hole in the road: where it is, how wide (0: there is none), and how far it is open: 0 boarded over, 1 burning
float hash(vec2 p) { vec3 q = fract(vec3(p.xyx) * 0.1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }

/** Each quarter has two colours of its own, with pale stone everywhere. */
vec3 paint(float seed, vec2 at) {
  float q = hash(floor(at / 430.0) + 3.7), t = fract(seed * 91.7), u = fract(seed * 57.3);
  vec3 pale = mix(vec3(0.6, 0.585, 0.58), vec3(0.84, 0.8, 0.74), t), a, b;
  if (q < 0.25) { a = vec3(0.68, 0.32, 0.18); b = vec3(0.82, 0.58, 0.3); }
  else if (q < 0.5) { a = vec3(0.2, 0.36, 0.5); b = vec3(0.62, 0.72, 0.78); }
  else if (q < 0.75) { a = vec3(0.46, 0.17, 0.12); b = vec3(0.8, 0.66, 0.46); }
  else { a = vec3(0.27, 0.46, 0.4); b = vec3(0.84, 0.51, 0.44); }
  return u < 0.3 ? pale : mix(a, b, smoothstep(0.35, 0.65, t)) * (0.85 + 0.3 * fract(seed * 13.1));
}

/** Fraction of a pixel of width w at x that is covered by the first d of every unit period. */
float bars(float x, float d, float w) {
  w = max(w, 1e-4); float a = x - w * 0.5, b = x + w * 0.5;
  return clamp(((floor(b) * d + min(fract(b), d)) - (floor(a) * d + min(fract(a), d))) / w, 0.0, 1.0);
}
/** Bars from c-d/2 to c+d/2. */
float slot(float x, float c, float d, float w) { return bars(x - c + d * 0.5, d, w); }
/** 1 between a and b, with edges w wide. */
float strip(float x, float a, float b, float w) { return smoothstep(a - w, a + w, x) * (1.0 - smoothstep(b - w, b + w, x)); }

/** Ragged hole punched by the rail. Metres inside the rim (positive = gone). rag: a noise value around 0. */
float hole(vec3 p, vec4 h, float rag) { return h.w <= 0.0 ? -9.0 : h.w + rag * 2.6 - length(p - h.xyz); }

/** Steel lattice on a face of size s: how solid it is at f. Bars never get thinner than a pixel, so far away it closes up. */
float lattice(vec2 f, vec2 s, float px) {
  if (s.x > s.y) { f = f.yx; s = s.yx; }
  float w = min(s.x, 2.6), t = max(0.2, px * 0.75), y = f.y / w, x = f.x;
  float edge = min(x, s.x - x), zig = abs(abs(fract(y * 0.5) * 2.0 - 1.0) * s.x - x) * 0.72, rung = abs(fract(y + 0.5) - 0.5) * w;
  return step(min(min(edge - 0.06, zig), rung), t);
}

/** Light of what burns under the road, on whatever stands round the hole. */
vec3 fire(vec3 p, vec3 n) {
  if (uPit.w <= 0.0) return vec3(0.0);
  vec3 d = vec3(uPit.x, 2.0, uPit.y) - p; float r2 = dot(d, d);
  float lick = 0.86 + 0.09 * sin(uTime * 7.3) + 0.07 * sin(uTime * 12.7 + p.y * 0.4);
  return vec3(3.6, 0.95, 0.17) * uPit.w * lick * (0.3 + 0.7 * max(dot(n, d) * inversesqrt(r2 + 1e-3), 0.0)) * 190.0 / (r2 + 70.0) * (1.0 - smoothstep(6000.0, 16000.0, r2));
}
