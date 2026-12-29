precision highp float;
uniform sampler2D uTex;
uniform vec2 uPx;
uniform float uGain;
in vec2 vUv;
out vec4 o;
void main() {
  vec3 c = texture(uTex, vUv).rgb * 4.0;
  c += (texture(uTex, vUv + uPx * vec2(1.0, 0.0)).rgb + texture(uTex, vUv - uPx * vec2(1.0, 0.0)).rgb + texture(uTex, vUv + uPx * vec2(0.0, 1.0)).rgb + texture(uTex, vUv - uPx * vec2(0.0, 1.0)).rgb) * 2.0;
  c += texture(uTex, vUv + uPx).rgb + texture(uTex, vUv - uPx).rgb + texture(uTex, vUv + uPx * vec2(1.0, -1.0)).rgb + texture(uTex, vUv + uPx * vec2(-1.0, 1.0)).rgb;
  o = vec4(c / 16.0 * uGain, 1.0);
}
