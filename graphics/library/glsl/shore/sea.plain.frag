// Sand, and the water over it, for a small chip (phone/chip.ts): what sea.frag shows. The sand is the same thing above the water and under it, so it is lit once;
// and all that a mirror asks of the sky is how steeply the look goes up from it, and how near to the sun.
in vec3 vP; in vec4 vO; in mediump vec4 vHaze; in mediump vec4 vGreat; in float vSwell; out vec4 o;
uniform mediump sampler2D uSurf; // see sea.frag
const mediump vec3 WHITE = vec3(0.93, 0.97, 1.0) * (SUN * 0.5 + TOP * 0.7), BLUE = vec3(0.004, 0.150, 0.235) * (TOP + SUN * 0.17);
void main() {
  vec3 p = vP, v = uEye - p; float d2 = dot(v, v), near = inversesqrt(d2), d = vO.y; v *= near;
  mediump float s = 0.0, high = 0.0, cover = 1.0, dry = 0.0, much = max(vGreat.x, clamp(1.0 - abs(vGreat.z) * 0.038, 0.0, 1.0) * 0.6 * vGreat.w), light = 0.62; mediump vec4 surf = vec4(0.0); mediump vec3 sand = vec3(0.0);
  if (d < 88.0) {
    float at = max(d, 0.0) * 0.04 + vSwell, k = floor(at); s = at - k; surf = texture(uSurf, vec2(s, 0.5)); mediump float out_ = max(d, 0.0);
    high = smoothstep(0.0, 13.0, out_) * smoothstep(88.0, 24.0, out_) * (0.6 + 1.6 * textureLod(uNoise, p.xz / 210.0 + k * 0.37, 0.0).b); much = max(much, clamp(high * 0.95 - 0.24, 0.0, 1.0) * surf.z);
    if (d < 16.0) {
      // Above the water: how high it runs up, and what is still wet from the last time.
      mediump vec4 g = texture(uNoise, p.xz / 37.0); mediump float up = clamp(-d, -99.0, 99.0) + (g.b - 0.5) * 3.0, run = d < 14.0 ? surf.w : 0.0; cover = clamp((run - up) * 2.0 + 0.5, 0.0, 1.0);
      much = max(much, (d < 14.0 ? smoothstep(1.6, 0.0, abs(up - run + 0.5)) * 0.95 : 0.0) + (1.0 - out_ * 0.0625) * 0.36 * (1.0 - s));
      if (cover < 1.0) {
        mediump vec3 f = texture(uNoise, p.xz / 6.1).rgb; dry = clamp((up - 8.5) * 0.286, 0.0, 1.0); light = 0.616 + (0.55 - dot(f.gb, vec2(0.176, 0.158)) - dot(g.gb, vec2(0.147, 0.132)) - 0.244) * (0.2 + 0.8 * dry);
        sand = mix(mix(vec3(0.83, 0.745, 0.59), vec3(0.88, 0.80, 0.66), g.g) * (0.86 + 0.28 * f.b), mix(vec3(0.05, 0.13, 0.025), vec3(0.17, 0.24, 0.05), f.g), clamp((up + (g.r - 0.5) * 34.0 - 27.0) * 0.0625, 0.0, 1.0) * 0.9) * (0.5 + 0.5 * dry);
      }
    }
  }
  mediump vec3 c; vec2 m = vec2(0.0); mediump float wet = cover;
  if (cover > 0.0) {
    // The small waves, and how much water there is on the way down to the sand.
    vec2 q = p.xz; float t = uTime; mediump vec4 a = texture(uNoise, q / 71.0 + t * vec2(0.010, 0.007)), b = texture(uNoise, q.yx / 15.0 + t * vec2(-0.03, 0.037)); m = a.gb * 0.2 + b.bg * 0.23 - 0.215 - vO.zw * (high * surf.y);
    float slant = inversesqrt(0.435 + 0.565 * v.y * v.y), depth = max(-vO.x + high * surf.x, 0.05 + 0.03 * d) + 0.02 + vGreat.y * 18.0, long_ = depth * (0.55 + 0.6 * slant); q += (m * 0.9 - v.xz * (0.75 * slant)) * depth;
    // Below: sand in ripples, reef in patches, and the light dancing on both.
    mediump vec4 e = texture(uNoise, q / 21.0); mediump float thin = exp2(-0.0635 * long_), web = max(1.0 - abs(texture(uNoise, q / 11.0 + t * 0.021).b + texture(uNoise, q / 14.3 - t * 0.017).b - 1.0) * 3.6, 0.0);
    mediump vec3 bed = vec3(0.62, 0.60, 0.51) * (0.86 + 0.24 * e.b);
    if (d > 8.0) bed = mix(bed, mix(vec3(0.055, 0.09, 0.05), vec3(0.24, 0.13, 0.10), clamp(e.a * 5.0 - 2.1, 0.0, 1.0)), clamp((texture(uNoise, q / 150.0).r + (e.g - 0.5) * 0.28 - 0.54) * 12.5, 0.0, 1.0) * clamp(d * 0.0263 - 0.21, 0.0, 0.88));
    bed *= SUN * (0.508 + web * web * web * clamp(1.17 - 0.00278 * d2 * near, 0.0, 1.0) * thin * 0.93) + TOP * 0.9; c = BLUE + (bed - BLUE) * vec3(exp2(-0.75 * long_), thin * (0.66 + 0.34 * thin), thin);
  }
  if (cover < 1.0) { c = mix(sand * (SUN * light + TOP), c, cover); wet = mix(1.0 - dry, 1.0, cover); m *= cover; }
  // What a wet thing mirrors.
  float ny = 1.0 - 0.5 * dot(m, m), nv = max(m.x * v.x + ny * v.y + m.y * v.z, 0.0), l = m.x * uSunDir.x + ny * uSunDir.y + m.y * uSunDir.z, vs = dot(v, uSunDir); mediump float e = 1.0 - nv, e2 = e * e;
  c += (heaven(abs(2.0 * nv * ny - v.y), max(2.0 * nv * l - vs, 0.0)) - c * cover) * ((0.02 + 0.65 * e2 * e2 * e) * wet) + SUN * ((0.4 + 4.6 * cover) * wet * exp2((min((nv + l) * inversesqrt(2.0 + 2.0 * vs), 1.0) - 1.0) * 1010.0));
  // Foam: behind every crest, along the edge of the water, and where the great wave stands.
  if (much > 0.0) c = mix(c, WHITE, foam(p.xz + vO.zw * s * 9.0, min(much, 1.0)) * cover * 0.95);
  vec3 h = uHead.xyz - p; o = vec4((c + vec3(3.4, 1.5, 0.5) * (uHead.w * 5.0 / (dot(h, h) + 24.0))) * vHaze.w + vHaze.rgb, 1.0);
}
