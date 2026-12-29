precision highp float;
#include <elsewhere>
in vec3 position;
in vec4 aAt;    // middle, radius of the planet
in vec4 aWay;   // straight up from it; where it begins, whole metres, and how wide it is in 256ths of a metre
in vec4 aHoleA; in vec4 aHoleB;
uniform mat4 uVP;
out vec3 vP; out vec3 vK; flat out vec4 vAt; flat out vec3 vWay; flat out vec4 vA; flat out vec4 vB;
void main() {
  float from = floor(aWay.w), wide = fract(aWay.w) * 256.0; vec3 n = aWay.xyz, x = normalize(vec3(n.y, -n.x, 0.0)), y = cross(n, x); float a = position.x * 6.2831853, r = from + wide * position.y;
  vP = aAt.xyz + (x * cos(a) + y * sin(a)) * r; vK = vec3(position.x, position.y, r); vAt = aAt; vWay = n; vA = aHoleA; vB = aHoleB; gl_Position = uVP * vec4(vP, 1.0);
}
