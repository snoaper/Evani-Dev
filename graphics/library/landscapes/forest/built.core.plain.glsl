
vec3 core(Spot s) { float k = chip(s.p, s.n, 7.0).r; return jungle(s.style > 11.5 ? vec3(0.42, 0.26, 0.12) * (0.6 + k * 0.6) : vec3(0.3, 0.25, 0.18) * (0.5 + k), s.n, s.p, 0.8, 0.1, 0.0); }
