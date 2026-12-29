precision highp float;
#include <elsewhere>
uniform mediump sampler2D uGems; // crystals side by side on a wall: how each face leans, one way and the other; what is different about each stone; how far the next one is
in vec3 vP; in vec3 vD; in mediump vec4 vAir; flat in vec4 vAt; flat in mediump vec3 vLamp; flat in mediump vec3 vGem; flat in float vWall; flat in vec4 vA; flat in vec4 vB;
out vec4 o;
float tunnel(vec3 p) {
  if (vA.w <= 0.0) return 9.0; vec3 a = vA.xyz, x = (vB.w > 0.0 ? vB.xyz : a) - a, w = p - a; float t = clamp(dot(w, x) / max(dot(x, x), 1e-3), 0.0, 1.0);
  return length(w - x * t) - (max(vA.w, 3.0) + (texture(uNoise, p.xz * 0.12 + p.y * 0.07).r - 0.5) * 2.4);
}
/** Hollow. geode.frag for a small chip: the stones on the wall have been cut beforehand (gems.frag). */
void main() {
  float hole = tunnel(vP); if (hole < 0.0) discard;
  float R = vAt.w; vec3 v = normalize(vP - uEye), d = vD, a = abs(d); float m = max(a.x, max(a.y, a.z)); vec3 u = d * (R * 0.016875 / m), q = a.x == m ? u.yzx : a.y == m ? u.zxy : u.xyz;
  mediump vec4 g = texture(uGems, q.xy + vWall + (a.x == m ? 0.0 : a.y == m ? 0.37 : 0.71)); mediump float id = g.b, face = 0.45 + 0.55 * g.r;
  mediump vec3 e = normalize(d), n = normalize(-e + (g.r - 0.5) * 0.8 * cross(e, vec3(0.3, 0.9, 0.2)) + (g.g - 0.5) * 0.8 * vec3(e.y, -e.x, 0.1)), heart = -e; mediump float glow = max(dot(n, heart), 0.0);
  mediump vec3 c = vGem * ((0.012 + 0.30 * glow * glow * glow * (0.10 + 0.90 * g.r * g.r)) * (0.30 + 0.9 * id)) * g.a; vec3 k = reflect(v, n) - heart; c += (vGem * 0.8 + 0.2) * (1.3 * exp2(-29.0 * dot(k, k)));
  // The light in the middle, as much of it as lies between here and the wall.
  vec3 w = vAt.xyz - uEye; float b = dot(w, v), near2 = max(dot(w, w) - b * b, 0.0) / (R * R); c += mix(vLamp, vec3(1.0, 0.95, 0.85), 0.45) * ((exp2(-near2 * 433.0) * 6.0 + exp2(-near2 * 40.0) * 0.46) * smoothstep(-0.2 * R, 0.2 * R, b));
  // The edge of the hole is still hot, and torn.
  if (hole < 2.0) { mediump float rag = texture(uNoise, vP.xz * 0.31 + vP.y * 0.23).a, x = exp2(-hole * 4.6); c = mix(c, vLamp * (0.25 + 1.1 * rag), x * 0.85) + vLamp * (x * x * x * x * 0.7); }
  o = vec4(c * vAir.w + vAir.rgb, 1.0);
}
