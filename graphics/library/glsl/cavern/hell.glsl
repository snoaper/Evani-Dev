// The air and the light of the underworld. Include <light> before this.
// The floor is one enormous lamp. Above it hangs what is left of the office lighting, which nobody has replaced.
const float LID = 165.0;
const vec3 LAVA = vec3(3.3, 0.74, 0.07);
const vec3 TUBES = vec3(0.085, 0.1, 0.15);

/** Colour of the air at a height: burning at the floor, blood in the middle, night under the roof. */
vec3 murk(float y) {
  float t = clamp(y / LID, 0.0, 1.0);
  return mix(mix(vec3(1.3, 0.27, 0.03), vec3(0.36, 0.046, 0.034), smoothstep(0.0, 0.4, t)), vec3(0.034, 0.014, 0.03), smoothstep(0.28, 1.0, t));
}

/** What the air does to a colour seen at p. Everything drawn here ends with this. */
vec3 haze(vec3 c, vec3 p) {
  float d = distance(p, uEye), y = mix(clamp(uEye.y, 0.0, LID), clamp(p.y, 0.0, LID), 0.6);
  float f = 1.0 - exp(-max(d - 30.0, 0.0) * (0.0006 + 0.0019 * exp(-y / 38.0)));
  return mix(c, murk(y), f);
}

/**
 * A lit surface. ao 0..1. gloss 0..1. near 0..1: how much lava lies close by; 0.35 is an ordinary place.
 */
vec3 hell(vec3 albedo, vec3 n, vec3 p, float ao, float gloss, float near) {
  float low = exp(-max(p.y, 0.0) / 62.0), under = 0.5 - 0.5 * n.y;
  vec3 lava = LAVA * (0.12 + 1.5 * near) * (0.16 + 0.9 * low);
  vec3 c = albedo * ao * (lava * (0.1 + 0.9 * under) * under * 1.6 + TUBES * (0.55 + 0.45 * n.y));
  vec3 v = normalize(uEye - p), r = reflect(-v, n);
  float fr = 0.04 + 0.96 * pow(1.0 - max(dot(n, v), 0.0), 5.0);
  return c + (murk(p.y + r.y * 90.0) + lava * smoothstep(0.15, -0.7, r.y)) * fr * gloss * ao;
}
