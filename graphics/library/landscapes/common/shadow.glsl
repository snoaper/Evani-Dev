uniform highp sampler2DShadow uShadow;
uniform mat4 uShadowM;
uniform vec4 uShadowK; // texel size, bias, fade start, on

const vec2 TAPS[5] = vec2[5](vec2(0.0), vec2(1.1, 0.5), vec2(-0.5, 1.1), vec2(-1.1, -0.5), vec2(0.5, -1.1));

/** 1 = in sun. Beyond the shadow map the streets are simply assumed to be in shade and the towers in sun. */
float sunlight(vec3 p, vec3 n) {
  float far = smoothstep(12.0, 52.0, p.y);
  if (uShadowK.w < 0.5) return far;
  vec3 q = (uShadowM * vec4(p + n * 0.35, 1.0)).xyz;
  vec2 e = abs(q.xy - 0.5) * 2.0;
  float edge = smoothstep(uShadowK.z, 1.0, max(e.x, e.y));
  if (edge >= 1.0 || q.z > 1.0) return far;
  float s = 0.0;
  for (int i = 0; i < 5; i++) s += texture(uShadow, vec3(q.xy + TAPS[i] * uShadowK.x, q.z - uShadowK.y));
  return mix(s * 0.2, far, edge);
}
