// One sun, one sky, one fog. Every surface in the game is lit by these, so everything sits in the same air.
// All colours are linear and unbounded; the final pass does tone mapping and sRGB. light.ts sets the hour.
// mediump wherever it is about colour: a phone's chip does two such sums at once, and the picture they go into holds no more than that anyway. Places and distances stay highp.
// PLAIN: for a small chip (phone/chip.ts). The same light, worked out with half the sums.
uniform highp vec3 uEye;
uniform mediump vec3 uSunDir;   // towards the light that casts the shadows: the sun, and at night the moon
uniform mediump vec3 uSunCol;
uniform mediump vec3 uSkyTop;   // light from straight up
uniform mediump vec3 uSkySide;  // light from the horizon
uniform mediump vec3 uBounce;   // light from the street
uniform mediump vec3 uFogCool;
uniform mediump vec3 uFogWarm;
uniform highp vec3 uFogK;       // density per metre, height falloff per metre, start distance
uniform highp float uTime;
#ifdef PLAIN
const mediump float uPlain = 1.0;
#else
uniform mediump float uPlain;   // 1 on a slow phone: leave out what nobody would miss there
#endif
uniform mediump vec3 uGlowDir;  // where the sky is brightest: the sun, even after it has set, and later the moon
uniform mediump vec4 uBand;     // the sky halfway up, and how much of it shows
uniform mediump vec4 uFogLow;   // haze seen looking down into the streets, and how much of it
uniform mediump vec4 uCity;     // street lamps, share of windows lit, stars, how much of the light the city gets
uniform mediump vec3 uLamp;     // colour of street light

mediump vec3 ambient(mediump vec3 n) {
#ifdef PLAIN
  return uSkySide + (n.y > 0.0 ? uSkyTop - uSkySide : uSkySide - uBounce) * n.y;
#else
  mediump float u = n.y;
  mediump vec3 c = mix(uSkySide, uSkyTop, smoothstep(0.0, 1.0, u));
  return mix(c, uBounce, smoothstep(0.1, -0.9, u));
#endif
}

mediump float sunGlow(mediump vec3 dir) { mediump float g = max(dot(dir, uGlowDir), 0.0), h = g * g; return h * h * g; }

mediump vec3 fogColour(mediump vec3 dir) {
  mediump float g = max(dot(dir, uGlowDir), 0.0), g2 = g * g, g4 = g2 * g2;
  mediump vec3 c = mix(uFogCool, uFogWarm, 0.12 + 0.55 * g2 + 0.6 * (g4 * g4 * g4));
#ifdef PLAIN
  return mix(c, uFogLow.rgb, uFogLow.a * clamp(-3.0 * dir.y, 0.0, 1.0));
#else
  return mix(c, uFogLow.rgb, uFogLow.a * smoothstep(0.02, -0.3, dir.y));
#endif
}

/** What a city at night adds to the haze above it. */
const mediump vec3 CITYGLOW = vec3(0.115, 0.052, 0.034);

#ifdef SKY
uniform vec3 uZenith;
mediump vec3 skyColour(mediump vec3 dir) {
  mediump vec3 top = uZenith;
  mediump float t = 1.0 - exp(-max(dir.y, 0.0) * 3.1), g = 0.5 + 0.5 * dot(dir, uGlowDir);
  mediump float b = 4.0 * t * (1.0 - t);
  return mix(mix(fogColour(dir), top, t), uBand.rgb, uBand.a * b * b * (0.35 + 0.65 * g));
}
#endif

/** The haze between the eye and p: its colour, and how much of p it hides. */
mediump vec4 veil(highp vec3 p) {
#ifdef PLAIN
  // As thick as it is halfway, and a little more, because it does not thin out evenly.
  highp vec3 v = p - uEye; highp float d2 = dot(v, v), k = inversesqrt(d2 + 1e-4), dy = v.y * uFogK.y, col = exp(-uFogK.y * max(uEye.y + 0.5 * v.y, 0.0)) * (1.0 + 0.042 * dy * dy);
  mediump float hides = 1.0 - exp(-max(d2 * k - uFogK.z, 0.0) * uFogK.x * (0.35 + 1.4 * col));
  return vec4(fogColour(v * k), hides);
#else
  highp vec3 v = p - uEye; highp float d = length(v), h = uFogK.y;
  // Thickness of exponential height fog along the ray.
  highp float a = exp(-max(uEye.y, 0.0) * h), dy = v.y * h;
  highp float col = abs(dy) > 1e-3 ? a * (1.0 - exp(-clamp(dy, -40.0, 40.0))) / dy : a;
  mediump float hides = 1.0 - exp(-max(d - uFogK.z, 0.0) * uFogK.x * (0.35 + 1.4 * col));
  return vec4(fogColour(v / max(d, 1e-3)), hides);
#endif
}
mediump vec3 applyFog(mediump vec3 c, highp vec3 p) { mediump vec4 h = veil(p); return mix(c, h.rgb, h.a); }

/** Matte-to-glossy surface. gloss 0..1, spec = reflectance at normal incidence, shadow 0..1 (1 = lit). */
mediump vec3 surface(mediump vec3 albedo, mediump vec3 n, highp vec3 p, mediump float ao, mediump float gloss, mediump float spec, mediump float shadow) {
#ifdef PLAIN
  // v + sun is as long as the root of 2 + 2 vl, so nobody has to work it out.
  highp vec3 to = uEye - p; mediump vec3 v = to * inversesqrt(dot(to, to) + 1e-4);
  mediump float nl = max(dot(n, uSunDir), 0.0), nv = max(dot(n, v), 0.0), vl = dot(v, uSunDir), e = 1.0 - nv, e2 = e * e, fr = spec + (e2 * e2 * e) * gloss;
  highp float power = exp2(2.0 + 8.0 * gloss); mediump float s = pow(min((nv + nl) * inversesqrt(max(2.0 + 2.0 * vl, 1e-3)), 1.0), power) * (power * 0.04 + 0.32);
  nl *= shadow;
  return albedo * (uSunCol * nl + ambient(n) * ao) + (uSunCol * (s * nl) + mix(uFogCool, uSkyTop, clamp((2.0 * nv * n.y - v.y) * 1.4, 0.0, 1.0)) * (ao * gloss)) * fr;
#else
  highp vec3 v = normalize(uEye - p), h = normalize(v + uSunDir); // a highlight is a matter of thousandths
  mediump vec3 w = v;
  mediump float nl = max(dot(n, uSunDir), 0.0) * shadow;
  highp float power = exp2(2.0 + 8.0 * gloss);
  mediump float s = pow(max(dot(n, h), 0.0), power) * (power + 8.0) * 0.04;
  mediump float e = 1.0 - clamp(dot(n, w), 0.0, 1.0), e2 = e * e, fr = spec + (1.0 - spec) * (e2 * e2 * e) * gloss;
  mediump vec3 r = reflect(-w, n);
  mediump vec3 env = mix(fogColour(r), uSkyTop, smoothstep(0.0, 0.7, r.y)) * (0.6 + 0.4 * ao);
  return albedo * (uSunCol * nl + ambient(n) * ao) + uSunCol * (s * nl * fr) + env * (fr * ao * gloss);
#endif
}
