precision highp float;
// All that final.frag needs to know about where it is, worked out at three corners instead of a million times.
in vec3 position;
uniform vec4 uLens;
uniform vec3 uEdge;
out vec2 vUv;
out vec4 vHigh;            // half a pixel up, left and right
out vec4 vLow;             // and down
out mediump vec4 vWay;     // from the vanishing point: in the picture, and as it looks
out mediump vec2 vRim;     // from the middle
void main() {
  vec2 h = uEdge.xy * 0.5; vUv = position.xy * 0.5 + 0.5; vHigh = vUv.xyxy + vec4(-h.x, h.y, h.x, h.y); vLow = vUv.xyxy + vec4(-h.x, -h.y, h.x, -h.y);
  vWay.xy = vUv - uLens.xy; vWay.zw = vWay.xy * vec2(uLens.w, 1.0) * 1.3784; vRim = (vUv - 0.5) * vec2(1.3184, 1.533);
  gl_Position = vec4(position.xy, 0.0, 1.0);
}
