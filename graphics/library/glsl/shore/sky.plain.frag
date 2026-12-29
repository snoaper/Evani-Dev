// sky.frag for a small chip. The sun and the glow round it are a picture of their own (sun.frag), so that all the rest of the sky need not know where it looks.
precision highp float;
uniform sampler2D uNoise; uniform sampler2D uPuffs;
in vec4 vAt; in mediump vec4 vSky; in mediump vec4 vPuff; in mediump float vNear; out mediump vec4 o;
void main() {
  mediump vec3 c = mix(vSky.rgb, vec3(0.85, 0.90, 0.95), vSky.a * clamp(texture(uNoise, vAt.zw).r * 2.86 - 1.43, 0.0, 1.0)); // a trace of ice, very high up
  mediump vec2 k = texture(uPuffs, vAt.xy).rg; o = vec4(mix(c, (vec3(0.34, 0.47, 0.64) + vec3(1.0, 0.81, 0.54) * k.g) * vPuff.w + vPuff.rgb, clamp(k.r * 20.0 - 20.0 * EDGE, 0.0, 1.0) * vNear), 1.0);
}
