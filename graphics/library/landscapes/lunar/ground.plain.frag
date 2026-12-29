// The Moon's ground for a small chip (phone/chip.ts): what ground.frag shows. The craters were worked out before (relief.ts), so a pixel only looks at two maps of them.
uniform highp sampler2DArray uRelief; uniform sampler2D uDust;
in highp vec3 vP; in highp vec3 vLie; in mediump vec3 vLamp;
out vec4 o;

void main() {
  highp vec3 e = uEye - vP; highp vec2 p = vP.xz, m = abs(p - uMid), x = dFdx(p), y = dFdy(p);
  // Which map: as far from the middle as it reaches, or as coarse as the pixels are.
  highp float far = max(m.x, m.y) * (2.0 / (0.47 * SPAN)), which = min(0.5 * log2(max(max(far * far, abs(x.x * y.y - x.y * y.x) * (1.0 / (FINE * FINE))), 1.0)), LAST), i = floor(which), k = exp2(-i) / SPAN;
  mediump vec4 t = mix(texture(uRelief, vec3(p * k, i)), texture(uRelief, vec3(p * (k * 0.5), min(i + 1.0, LAST))), which - i); mediump float keep = vLie.z;
  mediump vec2 lie = vLie.xy + (t.xy - 0.50196) * (2.0 * keep);
  mediump float sunny = clamp(0.5 - ((t.z - 0.35) * (1.42857 * keep) + dot(vLie.xy, SUNWARD) - SUNRISE) * 22.0, 0.0, 1.0);
  // Dust, close up: the same picture twice, eight times as fine the second time.
  mediump vec4 a = texture(uDust, p / 43.0), b = texture(uDust, vec2(p.x * 0.8 - p.y * 0.6, p.x * 0.6 + p.y * 0.8) / 5.7);
  mediump vec2 L = lie + (a.xy - 0.5) * (1.43 + 1.17 * keep) + (b.xy - 0.5) * 2.2; mediump float n = inversesqrt(1.0 + dot(L, L)), broad = texture(uNoise, p / 1500.0).r, near = texture(uNoise, p / 170.0).b;
  mediump vec3 dust = vec3(0.196, 0.184, 0.169) * ((0.34 + 0.98 * broad * broad + 0.5 * near) * (0.82 + 0.36 * a.w) * (0.8 + 0.4 * b.w) * (1.0 + t.w * keep));
  // The Moon does not shine like chalk: see ground.frag.
  mediump float in_ = max(SUN.y - dot(L, SUN.xz), 0.0) * n; mediump vec3 s = vec3(0.05, 0.095, 0.19) * max((EARTH.y - dot(L, EARTH.xz)) * n * 0.75 + 0.25, 0.0) + 0.008 + vLamp;
  highp float v = inversesqrt(dot(e, e)), g = max(dot(e, SUN) * v, 0.0), g4 = g * g; g4 *= g4; highp float g16 = g4 * g4; g16 *= g16; highp float g64 = g16 * g16; g64 *= g64;
  mediump float out_ = max(e.y - dot(lie, e.xz), 0.0) * v * inversesqrt(1.0 + dot(lie, lie));
  s += SUNSHINE * (in_ * (0.4 + 0.51 / (in_ + out_ + 0.08)) * (1.0 + 0.7 * g16 + 0.5 * g64 * g64) * sunny);
  s *= dust;
#ifdef FIRE
  highp vec2 c = p - VENT.xz; highp float dd = dot(c, c);
  if (dd < 9216.0) {
    // Fire under the crust.
    float d = sqrt(dd), crack = smoothstep(0.045, 0.0, abs(texture(uNoise, p / 46.0).r + (b.z - 0.5) * 0.16 - 0.5)) * smoothstep(92.0, 14.0, d), pool = smoothstep(MOUTH + 0.8, MOUTH - 1.4, d + (a.z - 0.5) * 3.0);
    s = mix(s, vec3(0.0), clamp(crack + pool, 0.0, 1.0)) + vec3(7.0, 1.25, 0.12) * crack * (0.5 + 0.9 * smoothstep(60.0, 8.0, d)) + vec3(15.0, 5.2, 0.9) * pool * (0.55 + 0.9 * texture(uNoise, p / 9.0 + uTime * 0.02).g);
  }
#endif
  // Where rail is being welded.
  highp vec3 h = uHead.xyz - vP; highp float hh = dot(h, h); s += dust * vec3(61.2, 27.0, 9.0) * (uHead.w * (0.35 + 0.65 * max(h.y - dot(L, h.xz), 0.0) * n * inversesqrt(hh + 0.01)) / (hh + 24.0));
  o = vec4(s, 1.0);
}
