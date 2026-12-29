uniform vec4 uGaze;  // where it looks, how far it is open, how wide the pupil is
in vec2 vQ;
out vec4 o;
const vec3 CREAM = vec3(0.98, 0.76, 0.52), ROSE = vec3(0.80, 0.27, 0.235), TEAL = vec3(0.07, 0.36, 0.40), PLUM = vec3(0.25, 0.07, 0.19);
/** Where the storm is, and half its size: radians along and across the bands. */
const vec2 STORM = vec2(0.23, 0.20), WIDE = vec2(0.40, 0.205);

/** What the winds carry at latitude y. */
vec3 bands(float y, float stir) {
  float a = y * 6.2 + stir, s = 0.5 + 0.5 * sin(a * 1.9 + 1.4 * sin(a * 0.7 + 2.2)), t = 0.5 + 0.5 * sin(a * 0.9 - 0.5), u = 0.5 + 0.5 * sin(a * 5.3 + 1.0);
  vec3 c = mix(CREAM, ROSE, smoothstep(0.30, 0.72, s)); c = mix(c, TEAL, smoothstep(0.66, 0.93, t)); c = mix(c, PLUM, smoothstep(0.80, 1.0, s) * 0.7);
  return c * (0.80 + 0.32 * u);
}

/** The inside of the storm. e: -1 to 1 both ways. */
vec3 eye(vec2 e, vec3 around) {
  float arc = max(1.0 - e.x * e.x, 0.0), up = uGaze.z * 0.88 * pow(arc, 0.60), low = -uGaze.z * 0.70 * pow(arc, 0.85) - 0.02 * arc;
  float px = fwidth(e.y) * 1.5;
  // Lids: cloud, wrapped round something.
  float t = e.y > up ? (e.y - up) / max(sqrt(arc) - up, 0.02) : (low - e.y) / max(sqrt(arc) + low, 0.02);
  vec4 g = texture(uNoise, vec2(e.x * 0.5 + uTime * 0.004, t * 0.45 + (e.y > up ? 0.0 : 0.5)));
  vec3 lid = mix(vec3(0.94, 0.47, 0.34), vec3(1.0, 0.79, 0.58), smoothstep(0.1, 0.75, t + (g.g - 0.5) * 0.5)); lid = mix(lid, PLUM * 1.5, smoothstep(0.10, 0.0, abs(t - 0.42 - (g.r - 0.5) * 0.18)) * 0.6 * uGaze.z); lid *= 0.78 + 0.42 * g.b; lid = mix(lid, around, smoothstep(0.62, 1.0, t));
  // The ball itself. Round things are round here.
  vec2 b = e * vec2(WIDE.x / WIDE.y, 1.0), i = b - uGaze.xy; float r = length(i), a = atan(i.y, i.x) * 0.15915494;
  vec4 f = texture(uNoise, vec2(a * 5.0, r * 0.30 + 0.1)), h = texture(uNoise, vec2(a * 13.0, r * 0.55 + 0.6)); float fibre = f.g * 0.55 + h.b * 0.6;
  vec3 white = mix(vec3(1.05, 0.95, 0.80), vec3(0.82, 0.30, 0.24), smoothstep(0.75, 1.75, abs(b.x) + (g.g - 0.5) * 0.9));
  vec3 iris = mix(vec3(1.75, 0.80, 0.10), vec3(0.03, 0.62, 0.64), smoothstep(0.36, 0.62, r + (f.g - 0.5) * 0.30)); iris *= 0.30 + 1.25 * fibre; iris += vec3(1.5, 0.9, 0.25) * smoothstep(0.17, 0.0, r - uGaze.w - 0.02) * 0.6;
  iris *= 1.0 - 0.9 * smoothstep(0.62, 0.72, r);
  vec3 c = mix(iris, white, smoothstep(0.715, 0.745, r)); c = mix(vec3(0.004, 0.003, 0.012), c, smoothstep(-0.02, 0.025, r - uGaze.w - (f.r - 0.5) * 0.05));
  c *= mix(0.30, 1.0, smoothstep(0.0, 0.42, up - e.y)) * (1.0 - 0.35 * smoothstep(0.9, 1.7, abs(b.x)));
  float s = length(i - vec2(-0.21, 0.23)), z = length(i - vec2(0.17, -0.19)); c += vec3(2.6, 3.3, 4.6) * smoothstep(0.085, 0.045, s) + vec3(1.2, 0.5, 0.3) * smoothstep(0.05, 0.02, z);
  float in_ = smoothstep(-px, px, up - e.y) * smoothstep(-px, px, e.y - low); c = mix(lid, c * 1.12, in_);
  // A dark line where they meet.
  float seam = min(abs(e.y - up), abs(e.y - low)); return c * mix(1.0, 0.16, smoothstep(0.075, 0.015, seam) * smoothstep(0.0, 0.12, arc));
}

void main() {
  float r2 = dot(vQ, vQ), r = sqrt(r2);
  // Where it is lit: by the small suns from the left, by the dull one from behind its right shoulder.
  const vec3 KEY = vec3(-0.60, 0.40, 0.69), BACK = vec3(0.86, 0.44, -0.25);
  if (r > 1.0) {
    vec2 u = vQ / r; float k = r - 1.0, a = max(dot(u, KEY.xy) + 0.35, 0.0), b = pow(max(dot(u, normalize(BACK.xy)), 0.0), 5.0);
    o = vec4((vec3(0.20, 0.42, 0.62) * a * exp(-k * 60.0) + vec3(1.9, 0.42, 0.13) * b * (exp(-k * 55.0) + 0.16 * exp(-k * 13.0))) * smoothstep(1.3, 1.1, r), 0.0); return;
  }
  vec3 n = vec3(vQ, sqrt(1.0 - r2));
  // It leans to one side, and a little towards us.
  const float C = 0.9613, S = 0.2756, C2 = 0.9744, S2 = 0.2250; vec3 q = vec3(n.x * C + n.y * S, n.y * C - n.x * S, n.z); q = vec3(q.x, q.y * C2 - q.z * S2, q.y * S2 + q.z * C2);
  float lat = asin(clamp(q.y, -1.0, 1.0)), lon = atan(q.x, q.z); vec2 e = vec2((lon - STORM.x) * cos(lat), lat - STORM.y) / WIDE; float m = dot(e, e);
  // The winds go round the storm the way water goes round a stone.
  float y = m > 1.0 ? STORM.y + e.y * WIDE.y * (1.0 - 1.0 / m) : STORM.y, calm = smoothstep(1.0, 3.2, m), slip = uTime * 0.0022;
  vec4 a = texture(uNoise, vec2(lon * 0.30 + slip + 0.3, y * 1.15)), b = texture(uNoise, vec2(lon * 0.85 - slip * 1.7 + a.r * 0.16, y * 3.4 + a.g * 0.22)), f = texture(uNoise, vec2(lon * 2.1 + slip * 3.0 + b.r * 0.20, y * 9.0 + b.g * 0.30));
  float stir = ((a.r - 0.5) * 1.5 + (b.g - 0.5) * 1.1) * mix(0.35, 1.0, calm); vec3 c = bands(y, stir) * (0.70 + 0.62 * f.b); c = mix(c, CREAM * 1.12, smoothstep(0.60, 0.86, b.b * 0.6 + f.g * 0.5) * 0.55);
  // White froth torn off along its edge.
  c = mix(c, vec3(1.05, 0.90, 0.76), smoothstep(1.75, 1.05, m) * smoothstep(0.95, 1.1, m) * (0.35 + 0.8 * f.g));
  float own_ = 0.0; if (m < 1.03) { vec3 s = eye(e, mix(CREAM, ROSE, 0.35) * (0.7 + 0.6 * f.b)); own_ = smoothstep(1.03, 0.97, m); c = mix(c, s, own_); }
  float day = dot(n, KEY), lit = smoothstep(-0.28, 0.95, day), back = max(dot(n, BACK), 0.0), edge = 1.0 - n.z;
  vec3 light_ = vec3(1.02, 1.05, 1.16) * lit * 1.18 + DULL * back * 1.5 + vec3(0.035, 0.030, 0.075); light_ = mix(light_, vec3(1.0), own_ * 0.35);
  c *= light_ * (1.0 - 0.45 * edge * edge); c += (vec3(0.16, 0.38, 0.60) * lit + vec3(1.6, 0.34, 0.10) * back * 1.3) * pow(edge, 3.2) * 1.1;
  float in2 = smoothstep(1.0, 0.994, r); o = vec4(c * in2, in2);
}
