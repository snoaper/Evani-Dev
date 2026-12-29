precision highp float;
#include <light>
uniform sampler2D uNoise;
uniform sampler2D uWorld;  // land, how dry, ice
uniform vec4 uSpin;        // cos and sin of the turn, and the tilt
in vec2 vQ;                // 1 at the edge of the planet
out vec4 o;

void main() {
  float r = length(vQ), edge = fwidth(r) * 0.9; vec3 side = EARTH_X * vQ.x + EARTH_Y * vQ.y;
  // The air, seen edge on, reaches a little further than the ground.
  vec3 out_ = side / max(r, 1e-3); float day_ = smoothstep(-0.35, 0.6, dot(out_, SUN));
  vec3 halo = vec3(0.16, 0.42, 1.0) * day_ * (exp(-max(r - 1.0, 0.0) * 42.0) * 1.5 + exp(-max(r - 1.0, 0.0) * 9.0) * 0.16) * smoothstep(1.34, 1.1, r);
  if (r > 1.0 + edge) { o = vec4(halo, 0.0); return; }
  float z = sqrt(max(1.0 - r * r, 0.0)); vec3 n = side - EARTH * z;
  // The same place on a globe that leans and turns.
  vec3 b = vec3(dot(n, EARTH_X), dot(n, EARTH_Y), -dot(n, EARTH)); b = vec3(b.x * uSpin.z + b.y * uSpin.w, b.y * uSpin.z - b.x * uSpin.w, b.z);
  float lat = asin(clamp(b.y, -1.0, 1.0)), lon = atan(b.x, b.z); vec2 g = vec2(lon / 6.2831853 + uSpin.x, lat / 3.14159265 + 0.5);
  vec4 fine = texture(uNoise, g * vec2(18.0, 9.0)); vec2 warp = (texture(uNoise, g * vec2(5.0, 3.0)).rg - 0.5);
  vec4 map = textureLod(uWorld, g + (fine.xy - 0.5) * vec2(0.006, 0.012), 0.6);
  float land = smoothstep(0.4, 0.62, map.r + (fine.g - 0.5) * 0.3), dry = clamp(map.g + (fine.r - 0.5) * 0.35, 0.0, 1.0), ice = smoothstep(0.35, 0.65, map.b + (fine.b - 0.5) * 0.4);
  vec3 sea = mix(vec3(0.006, 0.028, 0.115), vec3(0.012, 0.105, 0.2), smoothstep(0.08, 0.5, map.r)), soil = mix(vec3(0.035, 0.085, 0.022), vec3(0.42, 0.27, 0.13), smoothstep(0.25, 0.8, dry)) * (0.65 + 0.7 * fine.b);
  vec3 c = mix(mix(sea, soil, land), vec3(0.75, 0.82, 0.9), ice);
  // Weather: streaks along the trade winds, curls further north and south, a belt of thunderstorms round the middle.
  float bands = 0.10 * cos(lat * 6.0) + 0.05 * cos(lat * 15.0 + 1.0);
  float w1 = texture(uNoise, (g + warp * vec2(0.05, 0.05)) * vec2(9.0, 7.0) + uTime * 0.0003).r, w2 = texture(uNoise, (g + warp * vec2(0.035, 0.05)) * vec2(31.0, 23.0)).g;
  float cloud = smoothstep(0.5, 0.86, w1 * 0.66 + w2 * 0.4 + bands), thin = smoothstep(0.36, 0.8, w1 * 0.7 + w2 * 0.32 + bands) * 0.3;
  c = mix(c, vec3(0.86, 0.9, 0.95), clamp(cloud + thin, 0.0, 1.0));
  float lit = dot(n, SUN), day = smoothstep(-0.07, 0.3, lit) * (0.25 + 0.75 * max(lit, 0.0));
  vec3 h = normalize(SUN - EARTH); float glint = pow(max(dot(n, h), 0.0), 70.0) * (1.0 - land) * (1.0 - cloud) * 0.7;
  vec3 s = (c * mix(vec3(1.0, 0.62, 0.36), vec3(1.0), smoothstep(0.0, 0.3, lit)) * day + glint * smoothstep(0.0, 0.2, lit)) * SUNSHINE * 0.82;
  // Air over everything, thickest towards the edge.
  float thick = pow(1.0 - z, 2.2); s = mix(s, vec3(0.13, 0.36, 0.95) * SUNSHINE.x * 0.34 * smoothstep(-0.16, 0.5, lit), clamp(0.07 + 0.8 * thick, 0.0, 0.93) * smoothstep(-0.25, 0.1, lit));
  // Somebody has left the lights on.
  s += vec3(1.0, 0.58, 0.22) * land * (1.0 - ice) * (1.0 - cloud) * smoothstep(0.6, 0.86, fine.g) * smoothstep(0.02, -0.14, lit) * 0.28 * z;
  float a = 1.0 - smoothstep(1.0 - edge, 1.0 + edge, r); o = vec4(mix(halo, s, a), a);
}
