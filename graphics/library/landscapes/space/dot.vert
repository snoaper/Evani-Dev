precision highp float;
#include <elsewhere>
in vec3 position;
in vec4 aDot;   // a star: which way, and how wide. A speck: where in its box, and minus how big
in vec3 aTint;
uniform mat4 uVP;
out vec2 vQ; out vec3 vC;
void main() {
  vQ = position.xy * 2.0; vC = aTint;
  if (aDot.w > 0.0) {
    vec3 d = aDot.xyz, x = normalize(cross(d, vec3(0.31, 0.89, 0.33))), y = cross(x, d);
    // None in front of the giant, none in front of the dull sun.
    if (dot(d, GIANT) > GIANT_COS || dot(d, RED) > cos(RED_R * 1.02)) { gl_Position = vec4(2.0, 2.0, 2.0, 1.0); return; }
    gl_Position = uVP * vec4(uEye + (d + (x * vQ.x + y * vQ.y) * aDot.w) * 500.0, 1.0); gl_Position.z = gl_Position.w * 0.999985; return;
  }
  // A box of them travels with you and wraps round. Each stays where it is, more or less.
  const vec3 B = vec3(90.0); vec3 q = mod(aDot.xyz * B + vec3(sin(uTime * 0.31 + aDot.y * 40.0), sin(uTime * 0.23 + aDot.z * 40.0), sin(uTime * 0.27 + aDot.x * 40.0)) * 1.6 - uEye, B) - B * 0.5; float l = length(q);
  vec3 f = q / max(l, 0.1), x = normalize(cross(f, vec3(0.12, 0.97, 0.2))), y = cross(x, f); float s = -aDot.w * (1.0 + l * 0.022);
  vC *= smoothstep(45.0, 24.0, l) * smoothstep(2.0, 7.0, l) * (0.55 + 0.45 * sin(uTime * 1.7 + aDot.x * 90.0)); gl_Position = uVP * vec4(uEye + q + (x * vQ.x + y * vQ.y) * s, 1.0);
}
