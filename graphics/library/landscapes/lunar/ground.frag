#include <moon>
#include <craters>
uniform sampler2D uDust;   // little craters and pebbles: slope, height, how bright
uniform float uPx;         // how wide a pixel is, a metre away; squared
in vec4 vP;                // and how far into the picture
in vec3 vLie; in vec3 vSun;
out vec4 o;

/** Metres to a pixel here, whichever way the ground leans. fall: how much lower the far ground is drawn, seen from here. */
float footprint(vec3 e, float fall) { return sqrt(uPx * vP.w * vP.w * vP.w / max(e.y - fall - dot(lie, e.xz), 0.02 * vP.w)); }
/** sunlight(), for a place where the sun reaches everything beyond the shadow map. */
float sunlit() {
  vec2 e = abs(vSun.xy - 0.5) * 2.0; float edge = smoothstep(uShadowK.z, 1.0, max(e.x, e.y)); if (uShadowK.w < 0.5 || edge >= 1.0 || vSun.z > 1.0) return 1.0;
  vec3 q = vec3(vSun.xy, vSun.z - uShadowK.y); float k = uShadowK.x;
  float s = texture(uShadow, q) + texture(uShadow, q + vec3(1.1 * k, 0.5 * k, 0.0)) + texture(uShadow, q + vec3(-0.5 * k, 1.1 * k, 0.0)) + texture(uShadow, q + vec3(-1.1 * k, -0.5 * k, 0.0)) + texture(uShadow, q + vec3(0.5 * k, -1.1 * k, 0.0));
  return mix(s * 0.2, 1.0, edge);
}

void main() {
  vec3 e = uEye - vP.xyz; vec2 p = vP.xz, c = p - VENT.xz; float dd = dot(c, c), keep = vLie.z, wide = keep, small = keep, ee = dot(e.xz, e.xz), fall = ee > 25600.0 ? (ee + 25600.0) / 14000.0 : 0.0;
  if (dd < 68644.0) { float d = sqrt(dd); wide *= smoothstep(150.0, 262.0, d); small *= smoothstep(CONE, CONE + 14.0, d); }
  lie = vLie.xy; sunny = 1.0; young = 0.0;
  foot = footprint(e, fall);
  DIG_WIDE
  foot = footprint(e, fall);
  DIG_SMALL
  if (dd < CONE * CONE) { float d = sqrt(dd); lie -= c / max(d, 0.1) * (CONE_HIGH / CONE * (0.35 + 1.3 * (CONE - d) / CONE)) * step(MOUTH, d); }
  // Dust, close up: the same picture twice, eight times as fine the second time.
  vec4 a = texture(uDust, p / 43.0), b = texture(uDust, vec2(p.x * 0.8 - p.y * 0.6, p.x * 0.6 + p.y * 0.8) / 5.7);
  vec2 L = lie + (a.xy - 0.5) * (1.43 + 1.17 * keep) + (b.xy - 0.5) * 2.2; float n = inversesqrt(1.0 + dot(L, L)), v = inversesqrt(ee + e.y * e.y);
  float far = texture(uNoise, p / 1500.0).r, near = texture(uNoise, p / 170.0).b;
  vec3 dust = vec3(0.196, 0.184, 0.169) * ((0.34 + 0.98 * far * far + 0.5 * near) * (0.82 + 0.36 * a.w) * (0.8 + 0.4 * b.w) * (1.0 + young));
  // The Moon does not shine like chalk. Dust throws light back where it came from: flat and bright to the very edge, brightest round your own shadow.
  float in_ = max(SUN.y - dot(L, SUN.xz), 0.0) * n; vec3 s = vec3(0.05, 0.095, 0.19) * max((EARTH.y - dot(L, EARTH.xz)) * n * 0.75 + 0.25, 0.0) + 0.008;
  if (sunny * in_ > 0.0) {
    float out_ = max(e.y - dot(lie, e.xz), 0.0) * v * inversesqrt(1.0 + dot(lie, lie)), back = log2(max(dot(e, SUN) * v, 1e-4));
    s += SUNSHINE * (in_ * (0.4 + 0.51 / (in_ + out_ + 0.08)) * (1.0 + 0.7 * exp2(14.0 * back) + 0.5 * exp2(160.0 * back)) * sunny * sunlit());
  }
  // Fire and the wormhole shine a few hundred metres.
  vec2 g = uGlow.xz - p; if (dd < 90000.0 || dot(g, g) < 250000.0 * uGlow.w) s += lamps(vP.xyz, vec3(-L.x, 1.0, -L.y) * n);
  s *= dust;
  if (dd < 9216.0) {
    // Fire under the crust.
    float d = sqrt(dd), x = texture(uNoise, p / 46.0).r + (b.z - 0.5) * 0.16 - 0.5, crack = smoothstep(0.045, 0.0, abs(x)) * smoothstep(92.0, 14.0, d), pool = smoothstep(MOUTH + 0.8, MOUTH - 1.4, d + (a.z - 0.5) * 3.0);
    s = mix(s, vec3(0.0), clamp(crack + pool, 0.0, 1.0)) + vec3(7.0, 1.25, 0.12) * crack * (0.5 + 0.9 * smoothstep(60.0, 8.0, d)) + vec3(15.0, 5.2, 0.9) * pool * (0.55 + 0.9 * texture(uNoise, p / 9.0 + uTime * 0.02).g);
  }
  // Where rail is being welded.
  vec3 h = uHead.xyz - vP.xyz; float hh = dot(h, h); if (hh < 62500.0) s += dust * vec3(61.2, 27.0, 9.0) * (uHead.w * (0.35 + 0.65 * max(h.y - dot(L, h.xz), 0.0) * n * inversesqrt(hh)) / (hh + 24.0));
  o = vec4(s, 1.0);
}
