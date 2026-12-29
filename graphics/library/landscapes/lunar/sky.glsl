// No air, so no blue: stars down to the ground at noon. The bright ones are a mesh of their own (stars.ts).
vec3 sky(vec3 d) {
  float lat = dot(d, POLE); vec3 e = d - POLE * lat; float lon = atan(dot(e, SIDE), dot(e, CORE)), core = exp(-lon * lon * 0.6);
  vec2 q = vec2(lon, lat);
  vec4 a = texture(uNoise, q * vec2(0.19, 0.31) + 0.13), b = texture(uNoise, q * vec2(0.61, 0.97) + a.xy * 0.08), c = texture(uNoise, q * vec2(2.3, 3.1) + b.xy * 0.05);
  // The band wavers, swells round the middle of the galaxy and breaks up into clouds of suns.
  float l = lat + (a.r - 0.5) * 0.09, wide = 0.085 + 0.13 * core, band = exp(-l * l / (wide * wide)), mist = exp(-abs(l) * (4.6 - 1.4 * core));
  float cloud = 0.25 + 1.25 * b.r * b.r + 0.75 * c.g * b.b;
  // Soot in front of a hundred billion of them: one long lane, frayed along both sides.
  float lane = l + 0.012 + (b.g - 0.5) * 0.09 + (c.r - 0.5) * 0.035, soot = exp(-lane * lane / (0.0011 + 0.0021 * core)) * smoothstep(0.2, 0.55, a.b + 0.35 * core) + 0.75 * smoothstep(0.52, 0.78, b.b * 0.6 + c.r * 0.4) * band;
  vec3 far_ = mix(vec3(0.07, 0.11, 0.21), vec3(0.42, 0.3, 0.2), core * (0.35 + 0.65 * b.g)), milk = far_ * band * cloud * (0.45 + 1.55 * core) * (1.0 - 0.93 * clamp(soot, 0.0, 1.0));
  milk += vec3(0.2, 0.055, 0.13) * pow(b.g * c.g * 1.75, 3.0) * band + vec3(0.02, 0.05, 0.11) * pow(a.g * b.r * 1.8, 2.0) * mist;
  // Powder: suns too small to be points.
  milk += vec3(0.8, 0.86, 1.0) * pow(texture(uNoise, q * vec2(9.0, 10.0)).a, 9.0) * (band * 1.1 + mist * 0.35) * (1.0 - 0.8 * clamp(soot, 0.0, 1.0));
  vec3 s = vec3(0.0008, 0.0012, 0.0028) + vec3(0.0035, 0.0055, 0.0125) * mist + milk * 0.36;
  float g = max(dot(d, SUN), 0.0);
  return s + SUNSHINE * (smoothstep(0.99990, 0.99994, g) * 26.0 + pow(g, 2600.0) * 1.6 + pow(g, 260.0) * 0.1 + pow(g, 28.0) * 0.008);
}

