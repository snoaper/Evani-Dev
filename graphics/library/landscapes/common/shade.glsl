uniform highp sampler2DShadow uShadow;
uniform mat4 uShadowM;
uniform vec4 uShadowK; // texel size, bias, fade start, on
uniform vec2 uBeyond;  // beyond the map: all shade below x metres, all sun above y
uniform vec3 uHour;    // the hour, share of road with cars on it, height at which light reaches into a street

float tap(vec3 q, vec2 o) { return texture(uShadow, vec3(q.xy + o * uShadowK.x, q.z - uShadowK.y)); }

/** 1 = lit by the sun or the moon. As sunlight() in shadow.glsl, but without a loop, and free for whatever faces away. */
float shade(vec3 p, vec3 n) {
  if (dot(n, uSunDir) <= 0.0) return 0.0;
  float far = smoothstep(uBeyond.x, uBeyond.y, p.y);
  if (uShadowK.w < 0.5) return far;
  vec3 q = (uShadowM * vec4(p + n * 0.35, 1.0)).xyz;
  vec2 e = abs(q.xy - 0.5) * 2.0;
  float edge = smoothstep(uShadowK.z, 1.0, max(e.x, e.y));
  if (edge >= 1.0 || q.z > 1.0) return far;
  float s = tap(q, vec2(0.0)) + tap(q, vec2(1.1, 0.5)) + tap(q, vec2(-0.5, 1.1)) + tap(q, vec2(-1.1, -0.5)) + tap(q, vec2(0.5, -1.1));
  return mix(s * 0.2, far, edge);
}
