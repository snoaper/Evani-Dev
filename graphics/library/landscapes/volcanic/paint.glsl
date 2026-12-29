// What things are made of down here. After hell.glsl; Spot comes from elsewhere.
uniform vec4 uDay[2]; // x, z, radius, strength

/** Lava by temperature: 0 crust, 1 white hot. */
vec3 heat(float t) {
  vec3 c = mix(vec3(0.011, 0.007, 0.009), vec3(0.62, 0.018, 0.004), smoothstep(0.14, 0.42, t));
  c = mix(c, vec3(3.4, 0.27, 0.01), smoothstep(0.4, 0.66, t));
  return mix(c, vec3(10.5, 3.3, 0.36), smoothstep(0.68, 1.0, t));
}

/** What the daylight from the two holes in the roof does for a surface: a pool of it underneath, and a cold cheek for whatever stands around. */
vec3 day(vec3 albedo, vec3 n, vec3 p) {
  vec3 c = vec3(0.0);
  for (int i = 0; i < 2; i++) {
    vec2 q = p.xz - uDay[i].xy; float r = uDay[i].z * (1.5 - 0.5 * clamp(p.y / LID, 0.0, 1.0)), d2 = dot(q, q); if (d2 > r * r * 70.0) continue;
    c += uDay[i].w * (smoothstep(r * 1.2, r * 0.66, sqrt(d2)) * max(n.y, 0.0) * vec3(5.4, 7.0, 7.0) + vec3(0.42, 0.66, 0.62) * exp(-d2 / (r * r * 11.0)) * max(dot(n, normalize(vec3(-q.x, 9.0, -q.y))) * 0.8 + 0.2, 0.0));
  }
  return albedo * c;
}
