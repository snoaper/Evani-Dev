precision highp float;
#define SKY
#include <light>
uniform sampler2D uNoise;
uniform float uTown;       // 1 when there is a city all the way to the horizon
uniform vec4 uMoon;       // towards the moon, brightness
uniform vec3 uCloud;      // lit side of a cloud
uniform vec3 uCloudDark;
in vec3 vDir;
out vec4 o;

float hash(vec2 p) { vec3 q = fract(vec3(p.xyx) * 0.1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
float puff(vec2 q) { return texture(uNoise, q * vec2(0.055, 0.13) + uTime * 0.0006).r * 0.6 + texture(uNoise, q * vec2(0.17, 0.36) - uTime * 0.0009).g * 0.4; }

/** Towers too far away to build: a ragged edge just above the horizon. x: how solid, y: which column. */
vec2 skyline(float turn, float y, float size, float tallest, float w) {
  float x = turn * size, i = floor(x), h = hash(vec2(i, size)), g = hash(vec2(floor(x / 7.0), size + 3.0));
  float top = tallest * (0.18 + 0.82 * h * h * smoothstep(0.25, 0.9, g)) * step(0.12, fract(x));
  return vec2(1.0 - smoothstep(top - w, top + w, y), h);
}

vec3 far(float h) { return (0.34 + 0.3 * h) * (uSkySide * 0.8 + uSunCol * 0.05) * uCity.w; }

void main() {
  vec3 d = normalize(vDir);
  float g = max(dot(d, uGlowDir), 0.0), w = fwidth(d.y) + 1e-4;
  vec3 c = skyColour(d);
  float clear = 1.0;
  if (d.y > 0.02) {
    // Thin high cloud, lit from the side the light is on. The second look, a step towards the light, gives it thickness.
    vec2 q = d.xz / (d.y + 0.16), l = normalize(uGlowDir.xz + 1e-3) * 0.35;
    float n = puff(q), k = smoothstep(0.5, 0.82, n) * smoothstep(0.02, 0.2, d.y), near = puff(q + l);
    float bright = clamp(0.32 + 0.68 * g * g + (n - near) * 2.6, 0.0, 1.3);
    c = mix(c, mix(uCloudDark, uCloud, bright), k * 0.8); clear -= k * 0.85;
  }
  // The sun is drawn bigger the lower it stands.
  float low = 1.0 - smoothstep(0.02, 0.3, uGlowDir.y), day = 1.0 - smoothstep(0.0, 0.15, uMoon.w);
  if (day > 0.0 && d.y > -0.02) {
    float disc = smoothstep(mix(0.99962, 0.99915, low), mix(0.99984, 0.99935, low), dot(d, uGlowDir));
    vec3 hot = max(uSunCol, vec3(0.9, 0.24, 0.08) * step(-0.05, uGlowDir.y));
    c += day * hot * (disc * mix(16.0, 6.0, low) * mix(clear, 1.0, 0.5) + pow(g, 1400.0) * 1.6 + pow(g, 90.0) * 0.1);
  }
  if (uCity.z > 0.0 && d.y > 0.0) {
    // Stars: one to a cell of a grid laid over the dome, a few of them bright.
    vec2 q = d.xz / (1.0 + d.y) * 62.0, i = floor(q), f = fract(q) - 0.5;
    float h = hash(i + 0.5), b = pow(h, 9.0); vec2 at = vec2(hash(i + 7.3), hash(i + 19.1)) * 0.7 - 0.35;
    float r = length(f - at), s = max(0.055 + 0.05 * b, fwidth(q.x) * 0.8);
    c += vec3(0.8, 0.88, 1.0) * uCity.z * clear * smoothstep(0.04, 0.4, d.y) * (0.06 + 1.7 * b) * (0.8 + 0.2 * sin(uTime * (1.0 + 3.0 * h) + h * 90.0)) * (1.0 - smoothstep(s * 0.4, s, r)) * step(0.45, h);
  }
  if (uMoon.w > 0.0) {
    float m = dot(d, uMoon.xyz);
    // Half a degree in life, three here.
    vec3 x = normalize(cross(vec3(0.0, 1.0, 0.0), uMoon.xyz)), y = cross(uMoon.xyz, x); vec2 q = vec2(dot(d, x), dot(d, y)) / 0.0265;
    float r = length(q), disc = step(0.0, m) * (1.0 - smoothstep(0.96, 1.0 + w * 20.0, r));
    float seas = texture(uNoise, q * 0.27 + vec2(0.61, 0.23)).r, marks = smoothstep(0.44, 0.6, seas) * 0.5;
    c = mix(c, vec3(1.25, 1.22, 1.12) * (1.0 - marks) * (0.72 + 0.28 * sqrt(max(1.0 - r * r, 0.0))) * 0.8, disc * uMoon.w * mix(clear, 1.0, 0.35));
    c += vec3(0.32, 0.4, 0.62) * uMoon.w * (pow(max(m, 0.0), 900.0) * 0.34 + pow(max(m, 0.0), 60.0) * 0.075);
  }
  // The city lights its own sky.
  c += vec3(0.115, 0.052, 0.034) * uCity.x * uTown * exp(-max(d.y, 0.0) * 8.0);
  if (uTown > 0.5 && d.y < 0.075) {
    float turn = atan(d.x, -d.z) / 6.28318 + 0.5, lift = d.y + max(uEye.y - 40.0, 0.0) * 0.00012;
    vec2 back = skyline(turn, lift, 420.0, 0.045, w), front = skyline(turn + 0.013, lift, 250.0, 0.03, w);
    vec3 air = fogColour(vec3(d.x, 0.0, d.z)), wall = far(back.y);
    c = mix(c, mix(wall, air, 0.86), back.x); c = mix(c, mix(far(front.y), air, 0.74), front.x);
    // Their windows.
    vec2 q = vec2(turn * 2600.0, lift * 520.0), i = floor(q); float on = step(1.0 - uCity.y * 0.42, hash(i + 3.0)) * max(front.x, back.x) * step(0.001, lift);
    c += mix(vec3(1.0, 0.52, 0.2), vec3(0.75, 0.88, 1.0), step(0.8, hash(i + 41.0))) * on * uCity.x * 0.34 * (0.2 + hash(i * 1.3));
  }
  o = vec4(c, 1.0);
}
