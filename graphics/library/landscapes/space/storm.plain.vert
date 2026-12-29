precision highp float;
#include <elsewhere>
// The storm on the giant, for a small chip: its own piece of the ball, so that nothing else has to know where it is. The light on it is worked out here.
in vec3 position; // -1.03 to 1.03 both ways
uniform mat4 uVP;
out vec2 vE; out mediump vec3 vLit; out mediump vec3 vRim;
void main() {
  const float C = 0.9613, S = 0.2756, C2 = 0.9744, S2 = 0.2250; const vec2 STORM = vec2(0.23, 0.20), WIDE = vec2(0.40, 0.205); vec2 e = position.xy; float lat = e.y * WIDE.y + STORM.y, lon = STORM.x + e.x * WIDE.x / cos(lat);
  vec3 q = vec3(cos(lat) * sin(lon), sin(lat), cos(lat) * cos(lon)); float y = q.y * C2 + q.z * S2, z = q.z * C2 - q.y * S2; vec3 n = vec3(q.x * C - y * S, q.x * S + y * C, z);
  const vec3 KEY = vec3(-0.60, 0.40, 0.69), BACK = vec3(0.86, 0.44, -0.25); float lit = pow(smoothstep(-0.22, 1.0, dot(n, KEY)), 1.25), back = max(dot(n, BACK), 0.0), edge = 1.0 - n.z;
  vLit = mix(vec3(1.02, 1.03, 1.12) * lit * 1.32 + DULL * back * 1.3 + vec3(0.030, 0.024, 0.070), vec3(1.0), 0.40) * (1.0 - 0.45 * edge * edge); vRim = (vec3(0.16, 0.38, 0.60) * lit + vec3(1.6, 0.34, 0.10) * back * 1.3) * pow(max(edge, 0.0), 3.2) * 1.1;
  vE = e; gl_Position = uVP * vec4(uEye + (GIANT + (RIGHT * n.x + ABOVE * n.y) * GIANT_R) * 200.0, 1.0); gl_Position.z = gl_Position.w * 0.99997;
}
