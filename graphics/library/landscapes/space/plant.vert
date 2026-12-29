precision highp float;
#include <elsewhere>
in vec3 position; in vec3 normal;
in vec2 kind;  // 0 stalk, 1 lamp, 2 leaf; how far along
in vec4 aAt;   // foot, size
in vec4 aUp;   // straight up there; what sort of planet, and by how much this one differs from the next
uniform mat4 uVP;
out vec3 vP; out vec3 vN; out vec2 vK; flat out vec2 vO; out float vFar;
void main() {
  vec3 u = aUp.xyz, x = normalize(cross(u, abs(u.y) < 0.9 ? vec3(0.0, 1.0, 0.0) : vec3(1.0, 0.0, 0.0))), z = cross(x, u); float r = fract(aUp.w) / 0.98, a = r * 40.0, c = cos(a), s = sin(a); vec3 e = x * c + z * s, f = z * c - x * s;
  float far = distance(aAt.xyz, uEye), size = aAt.w * smoothstep(400.0, 330.0, far) * (0.75 + 0.25 * r); vec3 q = position; if (kind.x > 0.5 && kind.x < 1.5) q = mix(q, vec3(0.62, 0.78, 0.0), 0.0) ;
  vP = aAt.xyz + (e * q.x + u * q.y + f * q.z) * size; vN = e * normal.x + u * normal.y + f * normal.z;
  // It sways, and it bows when you come by.
  float h = position.y * position.y; vP += (e * sin(uTime * 0.9 + a) + f * cos(uTime * 0.7 + a * 1.3)) * 0.07 * h * size; vec3 w = vP - uEye; w -= u * dot(w, u); float d = length(vP - uEye); vP += w / max(length(w), 0.3) * smoothstep(13.0, 2.0, d) * position.y * size * 0.40;
  vK = kind; vO = vec2(floor(aUp.w), r); vFar = far; gl_Position = uVP * vec4(vP, 1.0);
}
