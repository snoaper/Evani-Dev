
// The forest beyond the trees that are really there, seen from outside: a roof of crowns.
vec3 look(Spot s) {
  float d = distance(s.p.xz, uEye.xz), k = texture(uNoise, s.p.xz / 210.0).g; if (d < s.own.y + k * 90.0 || s.own.x < 2.0) discard;
  vec4 a = texture(uNoise, s.p.xz / 160.0), b = texture(uNoise, s.p.xz / 62.0); vec3 n = normalize(s.n + vec3(b.g - 0.5, 0.0, b.b - 0.5) * 1.5 + vec3(a.g - 0.5, 0.0, a.b - 0.5) * 1.6);
  vec3 c = mix(vec3(0.014, 0.05, 0.017), vec3(0.085, 0.16, 0.025), b.r * 0.6 + a.r * 0.4); c = mix(c, vec3(0.03, 0.085, 0.045), smoothstep(0.55, 0.7, a.b));
  return leafy(c, n, s.p, 0.3 + 0.7 * smoothstep(0.3, 0.62, b.r), 0.1, 1.0);
}
