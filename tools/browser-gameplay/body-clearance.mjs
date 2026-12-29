// Closest signed surface gap for two segments with linearly varying radii.
// The host supplies both ends of a simulation step. No clock or world state.
import { CONTACT_EPS, capsuleContact, pointSegment } from "./contacts.mjs";

const finite = n => {
  if (!Number.isFinite(n)) throw new RangeError("Expected finite segment values");
  return n;
};
const sub = (a, b) => ({ x: a.x - b.x, y: a.y - b.y, z: a.z - b.z });
const add = (a, b, s) => ({ x: a.x + s * b.x, y: a.y + s * b.y, z: a.z + s * b.z });
const dot = (a, b) => finite(a.x * b.x + a.y * b.y + a.z * b.z);
const cross = (a, b) => ({
  x: a.y * b.z - a.z * b.y,
  y: a.z * b.x - a.x * b.z,
  z: a.x * b.y - a.y * b.x,
});
const length = v => finite(Math.hypot(v.x, v.y, v.z));
const unit = (v, n) => ({ x: v.x / n, y: v.y / n, z: v.z / n });
const mix = (a, b, t) => (1 - t) * a + t * b;
const between = (a, b, t) => ({ x: mix(a.x, b.x, t), y: mix(a.y, b.y, t), z: mix(a.z, b.z, t) });

function segment({ a, b, radius, endRadius = radius }) {
  for (const v of [a, b]) {
    finite(v?.x);
    finite(v?.y);
    finite(v?.z);
  }
  if (finite(radius) < 0 || finite(endRadius) < 0) throw new RangeError("Negative body radius");
  const d = sub(b, a), span = length(d);
  return { a, b, radius, endRadius, span, dir: span ? unit(d, span) : null, rise: endRadius - radius };
}

// Minimise distance to the axis minus local radius. For a taper the nearest
// surface lies farther towards the thick end than the perpendicular foot.
function nearest(p, s) {
  if (!s.rise) return pointSegment(p, s.a, s.b);
  if (Math.abs(s.rise) >= s.span) return { t: s.rise > 0 ? 1 : 0 };
  const v = sub(p, s.a), x = dot(v, s.dir), h = length(cross(v, s.dir));
  const slope = s.rise / s.span;
  const along = x + h * slope / Math.sqrt((1 - slope) * (1 + slope));
  return { t: Math.min(1, Math.max(0, along / s.span)) };
}

function closest(body, wall) {
  let best;
  function consider({ t: s, point: a = between(body.a, body.b, s) },
                    { t, point: b = between(wall.a, wall.b, t) }) {
    const ra = mix(body.radius, body.endRadius, s), rb = mix(wall.radius, wall.endRadius, t);
    const gap = length(sub(a, b)) - finite(ra + rb);
    if (!best || gap < best.gap) best = { a, b, ra, rb, s, t, gap };
  }

  // The four boundaries include every endpoint, parallel and collapsed case.
  consider({ t: 0 }, nearest(body.a, wall));
  consider({ t: 1 }, nearest(body.b, wall));
  consider(nearest(wall.a, body), { t: 0 });
  consider(nearest(wall.b, body), { t: 1 });
  if (Math.abs(body.rise) >= body.span || Math.abs(wall.rise) >= wall.span) return best;

  // Interior stationary point. In the basis (u, v, w) the normal's first
  // two components are fixed by the two slopes. The axes fix its height.
  const u = body.dir, n = cross(u, wall.dir), sine = length(n);
  if (sine <= 8 * Number.EPSILON) return best;
  const w = unit(n, sine), v = cross(w, u), cos = dot(u, wall.dir);
  const nx = body.rise / body.span, ny = (-wall.rise / wall.span - nx * cos) / sine;
  const square = 1 - nx * nx - ny * ny;
  if (square <= 0) return best;
  const r = sub(body.a, wall.a), distance = Math.abs(dot(r, w)) / Math.sqrt(square);
  const y = (dot(r, v) - distance * ny) / sine;
  const x = distance * nx - dot(r, u) + y * cos;
  if (x > 0 && x < body.span && y > 0 && y < wall.span) consider({ t: x / body.span }, { t: y / wall.span });
  return best;
}

function measure(body, wall) {
  const { a, b, ra, rb, s, t } = closest(body, wall);
  const c = capsuleContact(a, { a: b, b, radius: rb }, ra);
  // Roundoff at an axis intersection must not choose a random push direction.
  if (["x", "y", "z"].every(k =>
      Math.abs(a[k] - b[k]) <= 8 * Number.EPSILON *
        (Math.abs(body.a[k] - body.b[k]) + Math.abs(wall.a[k] - wall.b[k])))) {
    const n = body.dir && wall.dir && cross(body.dir, wall.dir);
    const span = n ? length(n) : 0;
    const axis = body.span > wall.span ? body : wall;
    c.normal = span > 8 * Number.EPSILON ? unit(n, span) : capsuleContact(axis.a, axis).normal;
    c.onAxis = true;
    c.point = add(b, c.normal, rb);
    c.depth = ra + rb;
    c.clearance = c.depth ? -c.depth : 0;
    c.separation = 0;
    c.overlap = c.depth > CONTACT_EPS;
  }
  return {
    ...c, axisT: t, bodyT: s, bodyAxisPoint: a, bodyPoint: add(a, c.normal, -ra),
  };
}

/** The minimum of distance minus both interpolated radii, on two finite axes. */
export function bodyClearance(body, obstacle) {
  return measure(segment(body), segment(obstacle));
}

function interpolate(a, b, t) {
  return segment({
    a: between(a.a, b.a, t), b: between(a.b, b.b, t),
    radius: mix(a.radius, b.radius, t), endRadius: mix(a.endRadius, b.endRadius, t),
  });
}

function projected(a, b, i, j, normal) {
  const radii = (i === "a" ? a.radius : a.endRadius) + (j === "a" ? b.radius : b.endRadius);
  return finite(dot(sub(a[i], b[j]), normal) - radii);
}

/** First contact during a linear change of both axes and all four radii. */
export function sweepBody(from, to, obstacle, obstacleTo = obstacle) {
  const a = segment(from), b = segment(to), c = segment(obstacle), d = segment(obstacleTo);
  let fraction = 0;
  for (let step = 0; ; step++) {
    const body = interpolate(a, b, fraction), wall = interpolate(c, d, fraction);
    const hit = measure(body, wall);
    if (hit.clearance <= CONTACT_EPS) return { ...hit, fraction, conservative: false };

    // Along the current separating normal each endpoint pair has a linear
    // projected gap. Their minimum bounds every pair on the two segments,
    // even when the nearest endpoints switch or an axis collapses mid-step.
    let advance = Infinity;
    for (const i of ["a", "b"]) for (const j of ["a", "b"]) {
      const end = projected(b, d, i, j, hit.normal);
      if (end > 0) continue;
      const now = projected(body, wall, i, j, hit.normal);
      advance = Math.min(advance, now <= 0 ? 0 : now / finite(now - end));
    }
    if (advance === Infinity) return null;
    const next = mix(fraction, 1, advance);
    // Stop on the safe side if progress is below floating-point resolution.
    if (step >= 48 || next <= fraction) return { ...hit, fraction, conservative: true };
    fraction = next;
  }
}
