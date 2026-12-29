precision highp float;
#include <elsewhere>
in vec3 vP; in vec4 vK; in vec3 vW; in mediump vec4 vAir; in mediump vec3 vLa; in mediump vec4 vLb; flat in vec3 vL; flat in vec4 vA; flat in vec4 vB; flat in float vR; // vK: how far round, how far out, the same in metres, how far off
out vec4 o;
void main() {
  float cut = (texture(uNoise, vP.xy * 0.11 + vP.zz * 0.13).r - 0.5) * 2.6 + max(vA.w - length(vP - vA.xyz), vB.w - length(vP - vB.xyz)); if (cut > 0.0) discard;
  float r = vK.z, far = vK.w; mediump float y = vK.y;
  // Lines within lines, and here and there nothing at all.
  mediump float a = texture(uNoise, vec2(r * 0.043, 0.37)).g, b = texture(uNoise, vec2(r * 0.21, 0.71)).b, c = texture(uNoise, vec2(r * 0.93 + vK.x * 3.0, vK.x * 21.0)).b;
  mediump float d = min(y * 20.0, 1.0) * min((1.0 - y) * 14.0, 1.0) * clamp(0.30 + 1.15 * smoothstep(0.30, 0.68, a * 0.6 + b * 0.5) - clamp(1.0 - abs(y - 0.62) * 28.0, 0.0, 1.0) * 0.9, 0.05, 1.0) * mix(1.0, 0.62 + 0.76 * c, clamp(1.19 - far * 0.0024, 0.0, 1.0));
  mediump vec3 A = mix(vec3(0.36, 0.60, 0.86), vec3(0.94, 0.52, 0.40), smoothstep(0.42, 0.60, texture(uNoise, vec2(r * 0.021, 0.13)).r)) * (0.30 + 1.52 * b * b);
  // Does the planet stand in the way of the sun?
  float w = dot(vW, vL), s = sqrt(max(dot(vW, vW) - w * w, 0.0)); mediump float open = w < 0.0 ? 1.0 : clamp((s - vR) * 0.6 + 0.5, 0.0, 1.0); mediump vec3 col = A * (vLa * open + vLb.rgb);
  if (far < 240.0) { float k = h12(floor(vec2(vK.x * 900.0, r * 2.2))); if (k > 0.86) { mediump float t = max(sin(k * 60.0 + dot(uEye - vP, vec3(40.0, 31.0, 53.0)) / far), 0.0); t *= t; t *= t; t *= t; t *= t; col += FIERCE * (t * t * (1.0 - far / 240.0) * 1.7); } }
  mediump float alpha = min(d * vLb.w, 0.97); col = mix(col, vec3(0.5, 1.4, 1.6), clamp(cut * 0.8 + 0.92, 0.0, 0.8)); o = vec4((col * vAir.w + vAir.rgb) * alpha, alpha);
}
