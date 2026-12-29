// What everything on the Moon agrees on: a sun without air, the Earth, two lamps in the ground, and a world so small that it falls away at the edges.
uniform vec2 uMid;    // where the rider is
uniform vec4 uGlow;   // the wormhole's light: place and brightness

/** The far ground sinks behind a near horizon. For drawing alone: the rules live on a flat world. */
vec3 bend(vec3 p) { vec2 d = p.xz - uMid; p.y -= max(dot(d, d) - 25600.0, 0.0) / 14000.0; return p; }

/** Fire in the volcano, and the light of somewhere else. */
vec3 lamps(vec3 p, vec3 n) {
  vec3 a = vec3(VENT.x, VENT.y + 6.0, VENT.z) - p, b = uGlow.xyz - p; float da = dot(a, a), db = dot(b, b);
  return vec3(1.0, 0.27, 0.045) * (2600.0 * max(dot(n, a) / sqrt(da) * 0.8 + 0.2, 0.0) / (da + 220.0)) * exp(-da * 0.00006)
    + vec3(0.42, 0.36, 1.0) * uGlow.w * (5200.0 * max(dot(n, b) / sqrt(db) * 0.7 + 0.3, 0.0) / (db + 900.0)) * exp(-db * 0.00002);
}
/** Blue from the Earth, and a little of everything from the bright ground around. */
vec3 earthshine(vec3 n) { return vec3(0.05, 0.095, 0.19) * max(dot(n, EARTH) * 0.75 + 0.25, 0.0) + vec3(0.008); }
