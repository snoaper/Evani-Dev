// The same sums as land.ts, for every pixel: so a rim is sharp and its shadow is black at any distance.
uniform highp sampler2DArray uPits;   // pits.ts: for every cell of every layer the middle of its crater, in radii; cells to a radius, upside down; and how deep it still is
const float REACH = 1.7;
vec2 lie;      // slope, added up from the widest crater to the smallest
float sunny;   // 0 in the shadow of a rim
float young;   // bright dust round a crater that has not had time to go grey
float foot;    // metres to a pixel

/** The crater of the cell q lies in. d: from its middle, in radii. False: q is out of its reach. */
bool pit(vec2 q, int layer, out vec2 d, out float ee, out float per, out float deep) {
  vec2 i = floor(q); vec4 T = texelFetch(uPits, ivec3(ivec2(i) & (SIDE - 1), layer), 0);
  d = (q - i - 0.5) * T.z - T.xy; ee = dot(d, d); per = T.z; deep = T.w; return ee < REACH * REACH;
}
/** Outside the rim it runs out softly. How steep, for a step of one radius along d. */
float skirt(float ee, float rim, float fresh) { float x = inversesqrt(ee), f = (REACH - ee * x) / (REACH - 1.0); young += fresh * f * f * 0.55; return -2.0 / (REACH - 1.0) * rim * f * x; }
/** The rim stands so steep between here and the sun. */
void shade(float rise, float small, float seen) { float soft = 0.012 + 0.35 * small; sunny = min(sunny, mix(1.0, smoothstep(-soft, soft, SUNRISE - rise - dot(lie, SUNWARD)), seen)); }

/**
 * turn: which way the grid lies. cell: its side, and the footprint at which even the widest of them is lost. B: depth and rim together, rim, how much of the floor is level. k: how much is left of them here.
 * Without a level floor a crater is a plain bowl, and nearly everything about it cancels out.
 */
void crater(vec2 p, int layer, vec2 turn, vec2 off, vec2 cell, vec3 B, float k) {
  if (k <= 0.0 || foot > cell.y) return;
  vec2 d; float ee, per, deep; if (!pit(vec2(p.x * turn.x + p.y * turn.y, p.y * turn.x - p.x * turn.y) / cell.x + off, layer, d, ee, per, deep)) return;
  float small = foot * per / cell.x, seen = 1.0 - smoothstep(0.12, 0.5, small), fresh = smoothstep(0.884, 1.0, deep) * seen, s; deep *= k;
  if (ee > 1.0) s = skirt(ee, B.y * deep, fresh);
  else {
    float b = dot(d, vec2(SUNWARD.x * turn.x + SUNWARD.y * turn.y, SUNWARD.y * turn.x - SUNWARD.x * turn.y)), c = sqrt(b * b + 1.0 - ee), e = sqrt(ee); deep *= B.x; young += fresh * (0.25 + 0.3 * e);
    if (B.z == 0.0) { shade(deep * (c + b), small, seen); s = 2.0 * deep; }
    else {
      float w = 1.0 - 1.6 * B.z, f = max(e - B.z, 0.0) / (1.0 - B.z);
      shade(deep * (1.0 - f * (1.0 - w + w * f)) / max(c - b, 1e-3), small, seen); s = e > B.z ? deep * (1.0 - w + 2.0 * w * f) / ((1.0 - B.z) * e) : 0.0;
    }
  }
  d *= s * seen; lie += vec2(d.x * turn.x - d.y * turn.y, d.x * turn.y + d.y * turn.x);
}
