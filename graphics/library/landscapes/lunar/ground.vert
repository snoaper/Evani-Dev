precision highp float;
#include <moon>
in vec4 aAt;    // place, and its height in the next, coarser ring
in vec4 aLie;   // slope without the craters, how much is left of them, metres between corners
uniform mat4 uVP; uniform mat4 uShadowVP; uniform mat4 uShadowM;
#ifndef SHADOW
out vec4 vP; out vec3 vLie; out vec3 vSun;
#endif
void main() {
  // Towards the edge of its ring a corner slides to where the next ring has it, so nothing ever pops.
  vec2 d = abs(aAt.xz - uMid) / (aLie.w * HALF); vec3 p = vec3(aAt.x, mix(aAt.y, aAt.w, smoothstep(0.68, 0.92, max(d.x, d.y))), aAt.z);
#ifdef SHADOW
  // A little low: the ground's shadow on itself is worked out for every pixel, this one is for what stands on it.
  gl_Position = uShadowVP * vec4(p.x, p.y - 2.0, p.z, 1.0);
#else
  gl_Position = uVP * vec4(bend(p), 1.0); vP = vec4(p, gl_Position.w); vLie = aLie.xyz; vSun = (uShadowM * vec4(p.x, p.y + 0.35, p.z, 1.0)).xyz;
#endif
}
