precision highp float;
#include <elsewhere>
// glow.vert for a small chip: which way the suns are, seen flat, so that nothing has to be worked out in space for every pixel.
in vec3 position; in vec4 aAt; in vec4 aOwn;
uniform mat4 uVP;
out vec2 vQ; flat out mediump vec4 vTint; flat out vec4 vDay; flat out vec4 vRed;
void main() {
  vec3 w = uEye - aAt.xyz; float d = length(w); vec3 f = w / d, x = normalize(cross(abs(f.y) < 0.95 ? vec3(0.0, 1.0, 0.0) : vec3(1.0, 0.0, 0.0), f)), y = cross(f, x), c = aAt.xyz; float r = aAt.w, s, k = 0.0;
  if (aOwn.y < 0.5) { k = min(r / d, 0.995); c += f * r * k; r *= sqrt(1.0 - k * k); s = 1.42; } else s = max(8.0, d * 0.16 / r);
  vQ = position.xy * s; vec3 p = c + (x * vQ.x + y * vQ.y) * r; gl_Position = uVP * vec4(p, 1.0);
  if (aOwn.y < 0.5) {
    // On the edge of it: this much of the way to a sun lies towards us, and the rest across. Then smoothstep(-0.55, 0.9, …) of that, as a line.
    vec3 a = normalize(uStars[0].xyz - aAt.xyz), b = normalize(uStars[1].xyz - aAt.xyz); float e = sqrt(1.0 - k * k), dim = exp(-d * d / 1200000.0);
    vDay = vec4(dot(x, a), dot(y, a), dot(x, b), dot(y, b)) * e * 0.86; vRed = vec4(dot(x, RED) * e, dot(y, RED) * e, dot(f, a) * k * 0.86 + 0.35, dot(f, b) * k * 0.86 + 0.35); vTint = vec4(mix(lamp(aOwn.x), vec3(0.42, 0.62, 1.10), 0.62) * dim, dim);
  } else { vTint = vec4(vec3(mix(0.16, 1.0, smoothstep(40.0, 420.0, d)) * exp(-d * d / 9.0e6)), -1.0); vDay = vRed = vec4(s); }
}
