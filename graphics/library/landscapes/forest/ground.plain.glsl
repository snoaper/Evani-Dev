// The floor of the forest and the river for a small chip: what ground.glsl shows, for a quarter of the sums. The sky in the water has been painted beforehand (SKY in ../plain.ts), and the bank in it was worked out at the corners.
uniform vec4 uHoleAt;  // x, z, radius
uniform vec4 uPoolAt;  // x, z, radius now, radius
uniform highp sampler2D uHeaven;
void main() {
  vec2 p = vP.xz, h = p - uHoleAt.xy, l = p - uPoolAt.xy; if (dot(h, h) < uHoleAt.z * uHoleAt.z || (uPoolAt.z > 0.0 && dot(l, l) < uPoolAt.z * uPoolAt.z)) discard;
  mediump vec4 big = texture(uNoise, p / 143.0); mediump float shore = vO.x, wet = shore + (big.g - 0.5) * 7.0, dry = clamp(wet * 0.91 + 0.455, 0.0, 1.0); mediump vec3 c = vec3(0.0);
  if (dry > 0.0) {
    // Dead leaves, moss, and low green things in the gaps. Never a lawn.
    vec2 f_ = fwidth(p); float w = f_.x + f_.y; mediump vec4 k = texture(uNoise, p / 9.0), m = texture(uNoise, p / 31.0); mediump float far = clamp(w * 0.37 - 0.11, 0.0, 1.0);
    c = mix(vec3(0.035, 0.022, 0.012), vec3(0.11, 0.06, 0.025), k.a * 0.7 + k.g * 0.3);
    c = mix(c, mix(vec3(0.02, 0.06, 0.012), vec3(0.075, 0.15, 0.02), k.r), clamp(m.r * 2.7 + big.r * 1.8 - 1.73, 0.0, 1.0) * 0.85); c = mix(c, mix(vec3(0.012, 0.055, 0.02), vec3(0.05, 0.16, 0.03), k.a), clamp(m.b * 2.75 + k.g * 2.25 - 2.1, 0.0, 1.0) * 0.8);
    c = mix(c, vec3(0.018, 0.05, 0.018), far * 0.55);
    c *= mix(1.0, 0.45 + 1.1 * texture(uNoise, p / 1.7).r, clamp(1.4 - w * 28.0, 0.0, 1.0));
    // Wet sand and mud along the water.
    mediump float mud = clamp(1.17 - wet * 0.17, 0.0, 1.0); c = mix(c, mix(vec3(0.09, 0.06, 0.035), vec3(0.2, 0.14, 0.08), k.r), mud * 0.85);
    if (vO.y < 1.5) {
      // Paving, broken by roots.
      vec2 q = p / 4.6; q.x += 0.5 * mod(floor(q.y), 2.0); mediump vec2 f = abs(fract(q) - 0.5); mediump float gap = clamp(max(f.x, f.y) * 14.0 - 5.6, 0.0, 1.0);
      mediump vec3 slab = mix(vec3(0.17, 0.17, 0.14), vec3(0.34, 0.31, 0.25), texelFetch(uDice, ivec2(floor(q)) & 127, 0).r * 0.6 + k.r * 0.4); slab = mix(slab, vec3(0.035, 0.1, 0.02), clamp(gap + clamp(m.g * 6.0 - 3.0, 0.0, 1.0), 0.0, 1.0)); c = mix(slab, c, clamp((vO.y + (k.g - 0.5) * 3.0) * 0.4 + 0.4, 0.0, 1.0));
    }
    mediump float sun = clamp(texture(uNoise, vRay).g * 5.6 - 2.24 + clamp(1.0 - shore * 0.03, 0.0, 1.0) * 0.5, 0.0, 1.0);
    c = c * (vSoft.rgb * (0.55 + 0.45 * k.r) + uSunCol * (sun * max(vSoft.a + dot(k.gba - 0.5, uSunDir) * (0.9 - 0.9 * far), 0.0)));
  }
  if (dry < 1.0) {
    // The river. It holds the sky, and the forest upside down.
    vec2 g = vO.zw, run = vec2(-g.y, g.x) * uTime; mediump vec4 a = texture(uNoise, p / 37.0 + run * 0.022), b = texture(uNoise, p / 11.0 + run * 0.05 + 0.37);
    vec3 to = uEye - vP; mediump vec3 v = to * inversesqrt(dot(to, to)); mediump vec2 tilt = ((a.gb - 0.5) * 0.1 + (b.ra - 0.5) * 0.085) * vDeep.a; mediump float nv = v.y + dot(tilt, v.xz); mediump vec3 r = vec3(2.0 * nv * tilt - v.xz, abs(2.0 * nv - v.y) + 0.004).xzy;
    mediump vec3 off = r - uSunDir; mediump float gl = dot(off, off), up = min(r.y, 0.998), e = 1.0 - max(nv, 0.0), fr = 0.24 + 0.76 * e * e * e;
    // How far the ray runs before it meets the trees on the bank, and whether it clears them by then.
    mediump float room = max(vWood.a, 0.1), tree = 0.75 + 0.5 * a.r, clear = clamp(((up * inversesqrt(1.0 - up * up) + 0.06) * room - tree * 0.7) / (tree * 0.6 + 0.2 * room), 0.0, 1.0);
    mediump vec2 q = r.xz / (r.y + 0.16); mediump vec3 sky = mix(texture(uHeaven, vec2(0.99609375 - 0.49609375 * gl, up * 0.953125 + 0.0078125)).rgb, vec3(1.25, 0.8, 0.72), 0.55 * clamp(texture(uNoise, q * vec2(0.05, 0.13)).r * 3.45 - 1.59, 0.0, 1.0));
    mediump vec3 river = mix(vDeep.rgb, mix(vWood.rgb, sky, clear), fr) + uSunCol * (exp2(gl * -173.0) * 1.6 * clear) + 0.2 * clamp(b.g * 5.5 - 3.4, 0.0, 1.0) * clamp(wet * 0.24 + 0.95, 0.0, 1.0);
    c = mix(river, c, dry);
  }
  vec3 z = uHead.xyz - vP; // welding(), from no particular side
  o = vec4((c + vec3(22.9, 10.1, 3.4) * (uHead.w / (dot(z, z) + 24.0))) * vAir.a + vAir.rgb, 1.0);
}
