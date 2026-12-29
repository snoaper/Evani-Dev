// What palms and umbrellas throw on the sand, where nobody draws a map of shadows: a spot and a stripe that lie where the sun puts them. paint.x: 0 the spot, 1 the stripe; own.z: how far a palm leans, -1 an umbrella; own.w: how much higher the sand is there.
vec4 look(Spot s) {
  mediump vec2 q = s.q.xz * 2.0; mediump float r = length(q), a;
  if (s.paint.x > 0.5) a = clamp(1.5 - abs(q.x) * 1.5, 0.0, 1.0); else if (s.own.z < 0.0) a = clamp((1.0 - r) * 9.0, 0.0, 1.0);
  else a = clamp((0.62 + 0.5 * cos(atan(q.y, q.x) * 11.0) - r * 0.95) * 3.0, 0.0, 1.0);
  a *= vAir.w * clamp(3.4 - distance(uEye, s.p) * 0.034, 0.0, 0.78); return vec4(vec3(0.0, 0.05, 0.17) * a, a);
}
//@move
void move(inout vec3 p, inout vec3 n, vec3 q, vec4 at, vec4 own) {
  bool palm = own.z >= 0.0; float high = palm ? 0.93 * at.w : 2.85, wide = palm ? 0.92 * at.w : 4.3, thick = palm ? 0.045 * at.w : 0.14; vec2 down = -uSunDir.xz / uSunDir.y, end = down * high + (palm ? own.xy * (0.10 + 0.40 * own.z) * at.w : -0.5 * own.xy);
  vec2 way = normalize(end); float t = position.z + 0.5; p = at.xyz + (color.x > 0.5 ? vec3(way.y, 0.0, -way.x) * position.x * thick + vec3(end.x, own.w, end.y) * t + vec3(palm ? vec2(0.0) : -0.5 * own.xy * (1.0 - t), 0.0).xzy : vec3(end.x + position.x * wide, own.w, end.y + position.z * wide)); p.y += 0.25;
}
