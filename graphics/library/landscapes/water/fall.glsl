// The river that comes over the edge of the rock. paint: across, metres along it, height.
vec4 look(Spot s) {
  float x = s.paint.x, y = s.paint.y, d = distance(uEye, s.p), drop = smoothstep(80.0, 70.0, s.paint.z); vec3 v = (s.p - uEye) / max(d, 1e-3);
  vec4 a = texture(uNoise, vec2(x * 1.3, y / 74.0 - uTime * 0.24)), b = texture(uNoise, vec2(x * 4.0 + 0.3, y / 31.0 - uTime * 0.6)); float rag = smoothstep(0.0, 0.13, min(x, 1.0 - x) + (a.g - 0.5) * 0.16), body = 0.5 + 0.9 * (a.g - 0.4) + 0.75 * (b.g - 0.45) - 0.12 * drop * smoothstep(70.0, 0.0, s.paint.z);
  float w = rag * mix(0.75, smoothstep(0.16, 0.66, body), drop) * smoothstep(1.0, 9.0, d); vec3 c = mix(vec3(0.05, 0.34, 0.40), vec3(0.95, 1.0, 1.0), smoothstep(0.3, 0.85, body + 0.12 * drop)) * (TOP * 0.8 + SIDE * 0.35 + SUN * (0.22 + 0.3 * pow(max(dot(v, uSunDir), 0.0), 3.0)));
  return vec4(mix(c, hazeAt(v), far(s.p)) * w, w);
}
