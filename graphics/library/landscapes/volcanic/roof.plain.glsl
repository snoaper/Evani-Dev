uniform vec4 uHoleAt; uniform vec4 uFlueAt; // x, z, radius
// The roof for a small chip: flat facets, the haze and the way to the eye from the corners.
void main() {
  mediump vec4 k = texture(uNoise, vP.xz / 61.0); mediump float rag = k.g * 2.6; mediump vec2 a_ = (vP.xz - uHoleAt.xy) * (1.0 / uHoleAt.z), b_ = (vP.xz - uFlueAt.xy) * (1.0 / uFlueAt.z), r_ = 1.0 + rag * (1.0 / vec2(uHoleAt.z, uFlueAt.z));
  if (dot(a_, a_) < r_.x * r_.x || dot(b_, b_) < r_.y * r_.y) discard;
  vec3 g = cross(dFdx(vP), dFdy(vP)) - vec3(0.0, 1e-12, 0.0); g *= inversesqrt(dot(g, g)); mediump vec3 n = g.y > 0.0 ? -g : g; // a little downwards: a facet seen edge on has no size
  mediump float crack = clamp(abs(k.b * 2.0 - 1.0) * 10.0, 0.0, 1.0), lit = 0.22 + 1.05 * clamp(dot(n.xz, vec2(0.545, 0.727)) + 0.4545, 0.0, 1.0); mediump vec3 a = mix(vec3(0.05, 0.038, 0.046), vec3(0.17, 0.125, 0.125), k.r * 0.7 + vRock.y) * (0.45 + 0.55 * crack);
  mediump float under = 0.5 - 0.5 * n.y, nv = dot(n, vSight.xyz), s = 1.0 - clamp(nv, 0.0, 1.0), s2 = s * s, up = 2.0 * nv * n.y - vSight.y;
  mediump vec3 lava = LAVA * vRock.x, c = a * (lit * (lava * ((0.1 + 0.9 * under) * under * 1.6) + TUBES * (0.55 + 0.45 * n.y)) + CHEEK * max(dot(n, vDay.xyz) + vDay.w, 0.0));
  c += (murk(vP.y + up * 90.0) + lava * clamp(0.18 - 1.18 * up, 0.0, 1.0)) * ((0.04 + 0.96 * s2 * s2 * s) * 0.4 * lit);
  vec3 h = uHead.xyz - vP; float d = dot(h, h); // welding()
  o = vec4((c + vec3(30.6, 13.5, 4.5) * (uHead.w * 0.75 / (d + 24.0))) * vAir.a + vAir.rgb, 1.0);
}
