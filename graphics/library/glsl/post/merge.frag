precision mediump float;
uniform mediump sampler2D uNear;
uniform mediump sampler2D uPool; // the middle one and the wide one, side by side
uniform highp vec4 uMid;  // where each of them lies in there, in pixels: from, size
uniform highp vec4 uFar;
uniform highp vec2 uPx;   // the size of a pixel of it
in highp vec2 vUv;
out vec4 o;
/** Four looks at the right places are as smooth as sixteen. Without that one sees the squares it is made of. */
vec3 soft(highp vec4 r) {
  highp vec2 at = vUv * r.zw - 0.5, i = floor(at), most = r.zw - 0.5; vec2 f = at - i, g = 1.0 - f, w0 = g * g * g, w3 = f * f * f, w1 = 4.0 - 3.0 * f * f * (2.0 - f), a = (w0 + w1) / 6.0, b = 1.0 - a;
  highp vec2 p = (clamp(i - 0.5 + w1 / (w0 + w1), vec2(0.5), most) + r.xy) * uPx, q = (clamp(i + 1.5 + w3 / (6.0 - w0 - w1), vec2(0.5), most) + r.xy) * uPx;
  return (texture(uPool, p).rgb * a.x + texture(uPool, vec2(q.x, p.y)).rgb * b.x) * a.y + (texture(uPool, vec2(p.x, q.y)).rgb * a.x + texture(uPool, q).rgb * b.x) * b.y;
}
void main() { o = vec4(texture(uNear, vUv).rgb + soft(uMid) * 1.02 + soft(uFar) * 0.89, 1.0); }
