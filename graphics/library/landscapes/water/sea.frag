// Sand, and the water over it.
#include <surf>
in vec3 vP; in vec4 vO; in float vSwell; in mediump vec4 vHaze; in mediump vec4 vGreat; out vec4 o;
uniform mediump sampler2D uSurf; // a roller from one crest to the next (surf.ts): how high, how steep, how much foam, how far it runs up the beach
const vec3 WHITE = vec3(0.93, 0.97, 1.0), DEEP = vec3(0.004, 0.150, 0.235);
void main() {
  vec3 p = vP, v = uEye - p; float away = length(v), d = vO.y; v /= away; mediump float sun = sunlight(p, vec3(0.0, 1.0, 0.0));
  float s = max(d, 0.0) * 0.04 + vSwell, k = floor(s), high = 0.0, much = max(vGreat.x, smoothstep(26.0, 0.0, abs(vGreat.z)) * 0.6 * vGreat.w), up = -d, run = 0.0; s -= k; mediump vec4 surf = vec4(0.0);
  if (d < 88.0) { surf = texture(uSurf, vec2(s, 0.5)); high = tall(p.xz, max(d, 0.0), k); much = max(much, smoothstep(0.25, 1.3, high) * surf.z); }
  // n and the rest: which way it faces, how much of the sky it mirrors seen from above and seen flat, how sharp and how strong the sun is in it.
  mediump vec3 c = vec3(0.0); mediump float cover = 1.0, wet = 1.0; mediump vec2 mirror = vec2(0.02, 0.62); vec3 n = vec3(0.0, 1.0, 0.0); float fine = 700.0, glint = 5.0;
  if (d < 16.0) {
    mediump vec4 g = texture(uNoise, p.xz / 37.0); if (d < 14.0) run = surf.w; up += (g.b - 0.5) * 3.0; cover = smoothstep(run + 0.25, run - 0.25, up);
    much = max(much, smoothstep(1.6, 0.0, abs(up - run + 0.5)) * 0.95 * step(d, 14.0) + smoothstep(16.0, 0.0, d) * 0.36 * (1.0 - s));
    if (cover < 1.0) {
      mediump vec4 f = texture(uNoise, p.xz / 6.1); wet = smoothstep(12.0, 8.5, up); mediump float green = smoothstep(26.0, 44.0, up + (g.r - 0.5) * 34.0);
      n = mix(normalize(vec3((f.gb - 0.5) * 0.3 + (g.gb - 0.5) * 0.25, 1.0).xzy), n, wet * 0.8); mediump float nl = dot(n, uSunDir) * sun;
      c = mix(vec3(0.83, 0.745, 0.59), vec3(0.88, 0.80, 0.66), g.g) * (0.86 + 0.28 * f.b); c = mix(c, mix(vec3(0.05, 0.13, 0.025), vec3(0.17, 0.24, 0.05), f.g), green * 0.9);
      c *= (1.0 - vec3(0.50, 0.54, 0.60) * wet) * (SUN * nl + TOP); mirror = vec2(0.03, 0.72) * wet; fine = 304.0; glint = nl * 0.6 * wet;
    }
  }
  if (cover > 0.0) {
    float depth = max(-vO.x + high * surf.x, 0.05 + 0.03 * d) + 0.02 + vGreat.y * 18.0, down = steep(v); vec3 m = ripple(p.xz, vec2(vO.z, vO.w) * high * surf.y);
    vec2 q = p.xz - v.xz * (depth * 0.75 / down) + m.xz * (depth * 0.9); mediump vec4 b = texture(uNoise, q / 150.0), e = texture(uNoise, q / 21.0);
    // Below: sand in ripples, reef in patches, and the light dancing on both.
    mediump float reef = smoothstep(0.53, 0.63, b.r + (e.g - 0.5) * 0.28) * smoothstep(8.0, 46.0, d) * 0.88, web = max(1.0 - abs(texture(uNoise, q / 11.0 + uTime * 0.021).b + texture(uNoise, q / 14.3 - uTime * 0.017).b - 1.0) * 3.6, 0.0);
    mediump vec3 bed = mix(vec3(0.62, 0.60, 0.51) * (0.86 + 0.24 * e.b), mix(vec3(0.055, 0.09, 0.05), vec3(0.24, 0.13, 0.10), smoothstep(0.42, 0.62, e.a)), reef), T = exp(depth * (0.55 + 0.6 / down) * -vec3(0.52, 0.058, 0.044)), blue = DEEP * (TOP + SUN * 0.05) + DEEP * SUN * 0.12 * sun;
    bed *= SUN * 0.62 * (sun * (0.82 + 1.5 * web * web * web * smoothstep(420.0, 60.0, away) * exp(-depth * 0.12))) + TOP * 0.9; bed = blue + (bed - blue) * T;
    c = mix(c, bed, cover); n = mix(n, m, cover); mirror = mix(mirror, vec2(0.02, 0.62), cover); fine = mix(fine, 700.0, cover); glint = mix(glint, 5.0 * sun, cover);
  }
  if (wet > 0.0) { // what both of them mirror
    float nv = dot(n, v), l = dot(n, uSunDir), vs = dot(v, uSunDir); mediump float fr = mirror.x + mirror.y * pow(1.0 - clamp(nv, 0.0, 1.0), 5.0); vec3 r = n * (2.0 * nv) - v; r.y = abs(r.y);
    c += (heaven(r) - c * cover) * fr + SUN * (glint * pow(clamp((nv + l) * inversesqrt(2.0 + 2.0 * vs), 0.0, 1.0), fine));
  }
  // Foam: behind every crest, along the edge of the water, and where the great wave stands.
  if (much > 0.0) c = mix(c, WHITE * (SUN * 0.5 * sun + TOP * 0.7), foam(p.xz + vO.zw * s * 9.0, min(much, 1.0)) * cover * 0.95);
  o = vec4((c + welding(p, vec3(0.0, 1.0, 0.0)) * 0.4) * vHaze.w + vHaze.rgb, 1.0);
}
