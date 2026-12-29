precision highp float;
#include <light>
uniform sampler2D uNoise; uniform vec3 uZenith; uniform mat4 uVP;
uniform vec4 uWave[2]; // the great waves: where their middle is, and which way they are turned
#include <surf>
#include <bay>
in vec3 position; in vec4 own; // own: height of the sand, metres out to sea, and which way that is
out vec3 vP; out vec4 vO; out float vSwell; out mediump vec4 vHaze; out mediump vec4 vGreat;
/** What a great wave has done to the water round it. x: foam left lying about, y: how much deeper it is, z: metres from the line where it stands, w: whether there is one. */
vec4 suds(vec2 p) {
  vec4 o = vec4(0.0, 0.0, 60.0, 0.0); for (int i = 0; i < 2; i++) {
    vec4 w = uWave[i]; vec2 d = p - w.xy; float u = d.x * w.z + d.y * w.w, t = (d.x * w.w - d.y * w.z) / 392.0 + 0.5; if ((w.z == 0.0 && w.w == 0.0) || t < -0.04 || t > 1.04 || abs(u) > 240.0) continue;
    float e = smoothstep(0.0, 0.27, t) * (1.0 - smoothstep(0.76, 1.0, t));
    o = vec4(smoothstep(150.0, 20.0, u) * smoothstep(-20.0, 30.0, u) * e * 0.42, smoothstep(190.0, 70.0, u) * smoothstep(-230.0, -150.0, u) * smoothstep(0.0, 0.2, e), clamp(u + 30.0 + e * 136.0, -60.0, 60.0), 1.0);
  }
  return o;
}
void main() {
  vec3 p = position; if (own.y > 0.0 && own.y < 95.0) { vec3 r = roller(p.xz, own.y); p.y += r.y * crest(r.x); }
  vSwell = swell(p.xz); vGreat = suds(p.xz); float k = far(p); vHaze = vec4(hazeAt(normalize(p - uEye)) * k, 1.0 - k);
  vP = p; vO = own; gl_Position = uVP * vec4(p, 1.0);
}
