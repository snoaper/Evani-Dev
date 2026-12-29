precision highp float;
// mediump wherever it is about colour: a phone's chip does two such sums at once. Only places in the picture need more.
uniform mediump sampler2D uScene; // a sampler that does not say is lowp, and that need not hold more than 2
uniform mediump sampler2D uBloom;
uniform mediump sampler2D uGrain; // dice, thrown once: 128 by 128
uniform vec4 uLens;   // vanishing point xy, blur, aspect
uniform vec4 uMood;   // air, dread, flash, seed
uniform mediump float uExposure;
uniform mediump float uTaps;   // looks along the speed blur, 7 at most
uniform vec3 uEdge;    // the size of a pixel, and 1 if nobody has smoothed the edges yet
in vec2 vUv;
out mediump vec4 o;

/** How bright that is going to look, 0 to 1. */
mediump float seen(mediump vec3 c) { mediump float y = dot(c, vec3(0.3, 0.6, 0.1)) * (2.0 * uExposure); return y / (1.0 + y); }
/** Mixing light, a lamp beside a wall is still a lamp. So the brighter it is, the less it counts. */
mediump vec4 fair(vec2 at) { mediump vec3 c = texture(uScene, at).rgb; mediump float w = 1.0 - seen(c); return vec4(c * w, w); }

// Every pixel of every picture goes through here, so every sum counts.
void main() {
  mediump vec4 here = texture(uScene, vUv), mood = uMood;
  mediump vec2 dice = texelFetch(uGrain, ivec2(gl_FragCoord.xy + floor(uMood.w * vec2(7919.0, 6113.0))) & 127, 0).rg;
  mediump vec3 c = here.rgb;
  mediump vec2 d = vUv - uLens.xy, wide = d * vec2(uLens.w, 1.0); mediump float r2 = dot(wide, wide);
  mediump float k = uLens.z * here.a * clamp(r2 * 1.9 - 0.02, 0.0, 1.0);
  if (k > 0.002) {
    mediump vec2 go = d * (k / uTaps); vec2 at = vUv - go * dice.g; mediump float sum = 1.0;
    for (mediump float i = 0.0; i < uTaps; i++) { mediump vec4 s = texture(uScene, at); c += s.rgb * s.a; sum += s.a; at -= go; }
    c /= sum;
  } else if (uEdge.z > 0.5) {
    // Steps along an edge: look towards the four corners, see which way it runs, and mix along it. (After Timothy Lottes' FXAA.)
    vec2 h = uEdge.xy * 0.5;
    mediump vec4 l = vec4(seen(texture(uScene, vUv + vec2(-h.x, h.y)).rgb), seen(texture(uScene, vUv + h).rgb), seen(texture(uScene, vUv - h).rgb), seen(texture(uScene, vUv + vec2(h.x, -h.y)).rgb));
    mediump float m = seen(c), lo = min(min(l.x, l.y), min(l.z, l.w)), hi = max(max(l.x, l.y), max(l.z, l.w));
    if (max(hi, m) - min(lo, m) > 0.05) {
      mediump vec2 way = vec2(l.z + l.w - l.x - l.y, l.y + l.w - l.x - l.z);
      way = clamp(way / (min(abs(way.x), abs(way.y)) + max((l.x + l.y + l.z + l.w) * 0.03125, 0.0078)), -8.0, 8.0); vec2 go = way * uEdge.xy;
      mediump vec4 near = fair(vUv - go * 0.1667) + fair(vUv + go * 0.1667), far = near + fair(vUv - go * 0.5) + fair(vUv + go * 0.5);
      c = far.rgb / far.a; m = seen(c); if (m < lo || m > hi) c = near.rgb / near.a;
    }
  }
  // Darker towards the corners.
  mediump vec2 q = (vUv - 0.5) * vec2(1.2212, 1.42); mediump float t = clamp(dot(q, q) * 1.1655 - 0.1193, 0.0, 1.0);
  c = min((c + texture(uBloom, vUv).rgb * 0.342) * (uExposure * (1.0 - t * (0.9553 + t * (1.4711 - 1.4547 * t)) * (0.3 + 0.34 * mood.x + 0.22 * mood.y))), 8.0); // brighter than that is white, and too much for half precision
  // In the air the world holds its breath: colour drains, contrast rises.
  if (uMood.x > 0.0) c = mix(c, vec3(dot(c, vec3(0.25, 0.65, 0.1))) * vec3(0.92, 0.99, 1.12), mood.x * 0.42);
  // Film with a soft shoulder that keeps the sun warm instead of clipping it to white, then the curve of a screen, then a little contrast: one curve for all three, never half a step of 255 away from
  // f = x (2.51 x + 0.03) / (x (2.43 x + 0.59) + 0.14), y = f^(1/2.2), y + 0.18 (y y (3 - 2 y) - y)
  c = clamp((c * (34.24865 * c + 2.31506) + 0.47147 * sqrt(c)) / (c * (33.72866 * c + 5.67928) + 1.0), 0.0, 1.0);
  if (uMood.x > 0.0) c = mix(c, c * c * (3.0 - 2.0 * c), 0.2 * mood.x);
  o = vec4(mix(c + (dice.r - 0.5) * 0.022, vec3(1.0, 0.985, 0.96), mood.z), 1.0);
}
