
vec3 core(Spot s) { float k = chip(s.p, s.n, 13.0).g; return heat(0.25 + 0.75 * smoothstep(0.45, 0.8, 1.0 - abs(k * 2.0 - 1.0))) * 0.7; }
