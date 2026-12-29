
// Ferns, palms, broad leaves, creepers, for a small chip: lit at the corners, cut out here.
in mediump vec4 vLeaf; in vec3 vAt; // how much is cut out of it; across, along in leaflets, and how they lean
vec4 look(Spot s) {
  mediump float x = abs(vAt.x), g = abs(fract(vAt.y - x * vAt.z) - 0.5) * 2.0;
  if (x > 0.1 && g * vLeaf.a > 1.02 - 0.8 * x * x) discard;
  return vec4(vLeaf.rgb * ((1.15 - 0.45 * g) * (1.0 + 0.4 * clamp(1.25 - x * 12.5, 0.0, 1.0))), 1.0);
}
//@move
out mediump vec4 vLeaf; out vec3 vAt; out mediump vec4 vAir;
void move(inout vec3 p, inout vec3 n, vec3 q, vec4 at, vec4 own) {
  if (own.w > 0.0) { // a creeper: at.w long, own.w thick
    p = at.xyz + vec3((position.x * own.x - position.z * own.y) * own.w, position.y * at.w, (position.x * own.y + position.z * own.x) * own.w);
    float k = 1.0 - clamp(position.y, 0.0, 1.0), t = uTime * 0.9 + own.z * 50.0; p.xz += vec2(sin(t), cos(t * 0.8)) * k * k * 1.1 + vec2(own.x, own.y) * sin(k * 3.1416) * at.w * 0.06;
  } else { float k = position.y * at.w, t = uTime * 1.3 + own.z * 60.0 + at.x * 0.1; p.xz += vec2(sin(t), cos(t * 0.77)) * 0.028 * k; }
  float kind = color.x, y = color.z, id = own.z, d = distance(uEye, p), lit = sunny(p), ao = 0.35 + 0.65 * y; vec3 v = (uEye - p) / d; if (dot(n, v) < 0.0) n = -n; float nl = dot(n, uSunDir), behind = max(dot(-v, uSunDir), 0.0); vec4 veil_ = hang(p);
  if (kind > 0.7) { vAir = veil_; vLeaf = vec4(vec3(0.095, 0.08, 0.052) * (uSunCol * (max(nl, 0.0) * lit) + around(n) * 0.6), 0.0); vAt = vec3(0.5, y * 9.0 + q.y * 14.0, 0.0); return; }
  vec3 a = mix(vec3(0.02, 0.085, 0.014), vec3(0.085, 0.2, 0.022), fract(id * 5.3) * 0.6 + y * 0.4);
  if (kind > 0.5) a = mix(vec3(0.55, 0.03, 0.02), vec3(0.7, 0.3, 0.02), y); else if (kind > 0.3) a = mix(a, vec3(0.03, 0.12, 0.03), 0.4);
  float e = 1.0 - clamp(dot(n, v), 0.0, 1.0); vec3 r = reflect(-v, n); e *= e; r.y = abs(r.y);
  vLeaf = vec4(a * (uSunCol * (max(nl * 0.8 + 0.2, 0.0) * lit * (0.45 + 0.55 * ao)) + around(n) * ao + vec3(1.5, 1.35, 0.35) * uSunCol * ((0.16 + 0.75 * behind * behind * behind) * smoothstep(-0.9, 0.6, nl) * lit * ao)), kind < 0.3 && d < 90.0 ? 1.0 : 0.0);
  veil_.rgb += heaven(r) * ((0.03 + 0.6 * e * e) * (own.w > 0.0 ? 0.06 : 0.35) * ao * veil_.a); vAir = veil_;
  vAt = kind < 0.05 ? vec3(color.y, y * 19.0, 1.7) : kind < 0.3 ? vec3(color.y, y * 24.0, 1.7) : vec3(color.y, y * 11.0, 1.5);
}
