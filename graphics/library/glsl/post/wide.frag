precision mediump float;
uniform mediump sampler2D uTex;
uniform highp vec2 uPx;
in highp vec2 vUv;
out vec4 o;
// Sixteen times smaller in one go: twelve by twelve looks, at four pixels each. That is a lot for one point, but there are only a few hundred of them.
void main() {
  vec3 r = vec3(0.0);
  for (float y = -5.5; y < 6.0; y++) for (float x = -5.5; x < 6.0; x++) r += min(texture(uTex, vUv + vec2(x, y) * 2.0 * uPx).rgb, vec3(60.0)) * ((6.5 - abs(x)) * (0.02381 - 0.0) * ((6.5 - abs(y)) * 0.02381));
  o = vec4(r, 1.0);
}
