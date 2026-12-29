precision highp float;
#include <elsewhere>
// A small fierce sun, for a small chip: globe.vert without the planet.
in vec3 position; in vec4 aAt; in vec4 aSize; in vec4 aSide;
uniform mat4 uVP;
out vec2 vQ; flat out mediump vec2 vOpen;
void main() {
  vec3 d = normalize(position), w = uEye - aAt.xyz; float far = length(w); vec3 f = w / far, x = normalize(cross(vec3(0.0, 1.0, 0.0), f) + 1e-5), y = cross(f, x);
  vQ = vec2(dot(d, x), dot(d, y)); vOpen = vec2(aSide.x, smoothstep(140.0, 700.0, far)); gl_Position = uVP * vec4(aAt.xyz + d * aSize.x, 1.0);
}
