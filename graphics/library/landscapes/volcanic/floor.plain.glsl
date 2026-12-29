// Basalt and lava for a small chip: floor.glsl, with dice that were thrown beforehand and the haze from the corners.
uniform mediump sampler2D uHexes; // how far it is to the nearest joint, and two dice for each slab: hexes() in ../plain.ts
/** welding(), for something that lies flat. */
mediump vec3 sparks(vec3 p) { vec3 h = uHead.xyz - p; float d = dot(h, h); return vec3(22.9, 10.1, 3.4) * (uHead.w / (d + 24.0)); }
void main() {
  vec2 p = vP.xz, f_ = fwidth(p); float shore = vO.x; mediump float w = f_.x + f_.y; mediump vec3 up = vN, c = vec3(0.0); mediump vec4 big = texture(uNoise, p / 170.0);
  mediump float melt = shore + (big.g - 0.5) * 7.0, dry = clamp(melt * 0.67 + 0.4, 0.0, 1.0); // the ragged edge of the crust
  mediump vec3 day = CHEEK * max(dot(up, vDay.xyz) + vDay.w, 0.0) + POOL * (uDay[0].w * clamp(vPool.x, 0.0, 1.0) + uDay[1].w * clamp(vPool.y, 0.0, 1.0));
  if (dry > 0.0) {
    // Six-sided slabs, laid by nobody.
    mediump vec3 slab = texture(uHexes, p * vec2(0.012019231, 0.013878813)).rgb; mediump vec2 die = slab.gb; mediump float r = die.x, far = clamp(w * 0.5 - 0.27, 0.0, 1.0), close = 1.0 - far;
    mediump float gap = clamp(1.0 - (slab.r * 0.5 - 0.02) / (0.03 + w * 0.19), 0.0, 1.0);
    mediump vec3 a = mix(vec3(0.028, 0.025, 0.034), vec3(0.085, 0.072, 0.08), mix(r, 0.5, far) * 0.7 + big.r * 0.5) * (1.0 - 0.7 * gap * close);
    vec3 to = uEye - vP; mediump vec3 v = to * inversesqrt(dot(to, to)), n = vec3(up.xz + (die - 0.5) * (0.16 * close), up.y).xzy; mediump float near = clamp(0.91 - shore * 0.015, 0.0, 1.0), nv = dot(n, v), s = 1.0 - clamp(nv, 0.0, 1.0), s2 = s * s;
    c = a * (TUBES * 1.5 + LAVA * (0.05 + 0.5 * near * near)) + murk(12.0 + (2.0 * nv * n.y - v.y) * 150.0) * ((0.05 + 0.95 * s2 * s2 * s) * 0.55) + (a + 0.03) * day;
    // Heat in the joints, more of it the nearer the lava.
    mediump float hot = clamp(1.0 - (shore + r * 14.0 + (big.b - 0.4) * 44.0) * 0.0385, 0.0, 1.0); hot *= hot * (3.0 - 2.0 * hot);
    if (hot > 0.0) c += heat(gap * hot * 0.85) * ((1.0 - far * 0.6) * step(0.02, hot)) + vec3(0.6483, 0.0207, 0.0041) * (hot * far * 0.12);
  }
  if (dry < 1.0 || melt < 2.5) {
    vec2 d = vO.yz * 0.55, u = p / 62.0; float t = uTime * 0.13, f = fract(t), g = fract(t + 0.5); mediump vec2 m = mix(texture(uNoise, u - d * f).rb, texture(uNoise, u + 0.43 - d * g).rb, abs(f * 2.0 - 1.0));
    // Black plates of crust drift on it. It shows where they part, and in open pools.
    mediump float k = 1.0 - abs(m.y * 2.0 - 1.0), k3 = k * k * k, o_ = 1.0 - abs(big.b * 2.0 - 1.0), o3 = o_ * o_ * o_; o3 *= o3; mediump float seam = mix(k3 * k3 * k3, 0.13, clamp(w * 0.17 - 0.2, 0.0, 1.0));
    mediump float crust = clamp((m.x * 0.72 + m.y * 0.28 + 0.4 * (big.r - 0.5)) * 7.7 - 2.23, 0.0, 1.0), t2 = mix(0.5 + 0.34 * m.y, 0.03 + 0.15 * m.y + 0.62 * max(seam, o3 * o3 * 0.95), crust);
    c = mix(heat(t2) + day * (0.05 * crust), c, dry) + vec3(3.9770, 0.8824, 0.0807) * (clamp(1.0 - abs(melt - 0.2) * 0.53, 0.0, 1.0) * 0.4);
  }
  o = vec4((c + sparks(vP)) * vAir.a + vAir.rgb, 1.0);
}
