// The sky for a small chip (phone/chip.ts): as in sky.frag, with one look at the clouds, one row of far towers, and dice that were thrown once.
precision highp float;
#include <light>
uniform sampler2D uNoise;
uniform sampler2D uDice;
uniform float uTown;      // 1 when there is a city all the way to the horizon
uniform vec4 uMoon;       // towards the moon, brightness
uniform mediump vec3 uCloud;      // lit side of a cloud
uniform mediump vec3 uCloudDark;
in vec3 vD;
in float vTurn;
in vec4 vPuff;
in vec2 vStar;
in mediump vec4 vSky;
in mediump vec4 vAir;
in mediump float vGlow;
out vec4 o;

mediump vec2 roll(vec2 at) { return texelFetch(uDice, ivec2(at) & 127, 0).rg; }

void main() {
  mediump vec3 c = vSky.rgb + CITYGLOW * vGlow; mediump float clear = 1.0; float g = dot(vD, uGlowDir), m = dot(vD, uMoon.xyz);
  if (vAir.a > 0.0) {
    // Thin high cloud. Where it is thickest it is darkest.
    mediump float n = texture(uNoise, vPuff.xy).r * 0.6 + texture(uNoise, vPuff.zw).g * 0.4, k = clamp(n * 3.1 - 1.55, 0.0, 1.0); k *= k * (vAir.a * (3.0 - 2.0 * k));
    c = mix(c, mix(uCloudDark, uCloud, clamp(vSky.a + 0.5 - n * 0.7, 0.0, 1.3)), k); clear -= k * 1.0625;
  }
  // The sun is drawn bigger the lower it stands.
  if (g > 0.93 && uMoon.w < 0.15 && vD.y > -0.02) {
    g *= inversesqrt(dot(vD, vD)); float low = 1.0 - smoothstep(0.02, 0.3, uGlowDir.y), disc = smoothstep(mix(0.99962, 0.99915, low), mix(0.99984, 0.99935, low), g), h = exp2((g - 1.0) * 130.0);
    mediump vec3 hot = max(uSunCol, vec3(0.9, 0.24, 0.08) * step(-0.05, uGlowDir.y)); mediump float h2 = h * h, h4 = h2 * h2, h8 = h4 * h4;
    c += hot * ((1.0 - smoothstep(0.0, 0.15, uMoon.w)) * (disc * mix(16.0, 6.0, low) * (0.5 + 0.5 * clear) + h8 * h8 * 1.6 + h * 0.1));
  }
  if (uCity.z > 0.0 && vD.y > 0.04) {
    // Stars: one to a cell of a grid laid over the dome, a few of them bright.
    vec2 i = floor(vStar); mediump vec2 h = roll(i), at = fract(vStar) - 0.5 - (roll(i + 37.0) * 0.7 - 0.35); mediump float b = h.x * h.x, r2 = dot(at, at), s = fwidth(vStar.x) * 0.8; b *= b; b *= b; s = max(0.055 + 0.05 * b, s);
    c += vec3(0.8, 0.88, 1.0) * (uCity.z * clear * step(0.45, h.x) * min(vD.y * 2.8, 1.0) * (0.06 + 1.7 * b) * (0.8 + 0.2 * sin(uTime * (1.0 + 3.0 * h.y) + h.y * 90.0)) * clamp(1.2 - r2 / (s * s) * 1.2, 0.0, 1.0));
  }
  if (uMoon.w > 0.0 && m > 0.9) {
    // Half a degree in life, three here.
    m *= inversesqrt(dot(vD, vD)); float h = exp2((m - 1.0) * 86.6), far = 1.0 - m;
    if (far < 0.0006) {
      vec3 d = normalize(vD), x = normalize(cross(vec3(0.0, 1.0, 0.0), uMoon.xyz)), y = cross(uMoon.xyz, x); vec2 q = vec2(dot(d, x), dot(d, y)) / 0.0265; float r2 = dot(q, q);
      float disc = clamp((1.0 - sqrt(r2)) / (fwidth(vD.y) * 38.0 + 0.02) + 0.5, 0.0, 1.0), seas = textureLod(uNoise, q * 0.27 + vec2(0.61, 0.23), 0.0).r;
      c = mix(c, vec3(1.0, 0.976, 0.896) * ((1.0 - smoothstep(0.44, 0.6, seas) * 0.5) * (0.72 + 0.28 * sqrt(max(1.0 - r2, 0.0)))), disc * uMoon.w * (0.35 + 0.65 * max(clear, 0.0)));
    }
    float h2 = h * h, h4 = h2 * h2, h8 = h4 * h4; c += vec3(0.32, 0.4, 0.62) * (uMoon.w * (h8 * h8 * 0.34 + h * 0.075));
  }
  if (uTown > 0.5 && vD.y < 0.06) {
    // Towers too far away to build: a ragged edge just above the horizon, and their windows. Their feet are lost in the haze over the streets.
    float lift = vD.y + max(uEye.y - 40.0, 0.0) * 0.00012, x = vTurn * 420.0, col = floor(x); mediump vec2 h = roll(vec2(col, 11.0)), q = roll(vec2(floor(x / 7.0), 12.0));
    mediump float top = 0.045 * (0.18 + 0.82 * h.x * h.x * clamp(q.x * 1.6 - 0.4, 0.0, 1.0)) * step(0.12, x - col), solid = clamp((top - lift) / (fwidth(vD.y) * 2.0 + 2e-4) + 0.5, 0.0, 1.0) * clamp(vD.y * 26.0 + 0.9, 0.0, 1.0);
    c = mix(c, mix((0.34 + 0.3 * h.x) * (uSkySide * 0.8 + uSunCol * 0.05) * uCity.w, vAir.rgb, 0.8), solid);
    if (uCity.x > 0.0 && lift > 0.001) { mediump vec2 one = roll(floor(vec2(vTurn * 2600.0, lift * 520.0))); c += mix(vec3(1.0, 0.52, 0.2), vec3(0.75, 0.88, 1.0), step(0.8, one.y)) * (step(1.0 - uCity.y * 0.42, one.x) * solid * uCity.x * 0.34 * (0.2 + one.y)); }
  }
  o = vec4(c, 1.0);
}
