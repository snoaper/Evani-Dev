precision highp float;
#include <light>
in vec3 position;
uniform mat4 uVP;
out vec2 vQ;
void main() {
  vQ = position.xy * 1.35;
  gl_Position = uVP * vec4(uEye + (EARTH + (EARTH_X * vQ.x + EARTH_Y * vQ.y) * EARTH_WIDE) * 500.0, 1.0); gl_Position.z = gl_Position.w * 0.99997;
}
