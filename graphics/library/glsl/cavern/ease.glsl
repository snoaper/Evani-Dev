/** The haze at a corner of the floor or the roof: its colour, and how much of it there is to a metre. */
vec4 murky(vec3 p) { float e = clamp(uEye.y, 0.0, LID), y = clamp(p.y, 0.0, LID); return vec4(murk(mix(e, y, 0.6)), 0.00055 + 0.0013 * exp(-mix(e, y, 0.6) / 30.0)); }
/** One of the two holes, for day(): where its light comes from, times how much of that a cheek gets; and what it gets from everywhere. */
vec4 cheek(vec3 p, vec4 h) {
  vec2 q = p.xz - h.xy; float r = h.z * (1.5 - 0.5 * clamp(p.y / LID, 0.0, 1.0)), d2 = dot(q, q);
  return vec4(vec3(-q.x, 9.0, -q.y) * inversesqrt(d2 + 81.0) * 0.8, 0.2) * h.w * exp(-d2 / (r * r * 11.0));
}
/** Metres outside the nearer of the two pools of daylight. */
float dry(vec3 p) { vec2 r = vec2(uDay[0].z, uDay[1].z) * (1.8 - 0.6 * clamp(p.y / LID, 0.0, 1.0)); return min(distance(p.xz, uDay[0].xy) - r.x, distance(p.xz, uDay[1].xy) - r.y); }
