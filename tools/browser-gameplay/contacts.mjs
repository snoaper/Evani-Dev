// Optional browser gameplay. All lengths are metres. See evani-physics/src/collide
// for the segment projection, separation and conservative advancement conventions.
export const CONTACT_EPS = 1e-4;
const MAX_STEPS = 48;

function finite(n) {
  if (!Number.isFinite(n)) throw new RangeError("Expected a finite coordinate or distance");
  return n;
}

function vector(p) {
  finite(p?.x);
  finite(p?.y);
  finite(p?.z);
  return p;
}

function radius(r) {
  if (finite(r) < 0) throw new RangeError("Radius must be nonnegative");
  return r;
}

const subtract = (a, b) => ({ x: a.x - b.x, y: a.y - b.y, z: a.z - b.z });
const addScaled = (a, b, s) => vector({ x: a.x + s * b.x, y: a.y + s * b.y, z: a.z + s * b.z });
const magnitude = v => finite(Math.hypot(v.x, v.y, v.z));
const dot = (a, b) => finite(a.x * b.x + a.y * b.y + a.z * b.z);
const divide = (a, s) => ({ x: a.x / s, y: a.y / s, z: a.z / s });

function segment(a, b) {
  const delta = subtract(vector(b), vector(a));
  const length = magnitude(delta);
  // closest::point_segment treats a squared length of at most 1e-20 as a point.
  if (length <= 1e-10) return { a, b: a, length: 0 };
  return { a, b, length, unit: divide(delta, length) };
}

function project(p, { a, b, length, unit }) {
  const along = length ? dot(subtract(p, a), unit) : 0;
  if (along <= 0) return { t: 0, point: { x: a.x, y: a.y, z: a.z } };
  // Project from the nearer end. A tiny offset at b can disappear when it is
  // added to a much longer length measured from a.
  const back = dot(subtract(p, b), unit);
  if (back >= 0) return { t: 1, point: { x: b.x, y: b.y, z: b.z } };
  if (-back < along) return { t: 1 + back / length, point: addScaled(b, unit, back) };
  return { t: along / length, point: addScaled(a, unit, along) };
}

/** Closest point on a finite segment and its fraction t from a to b. */
export function pointSegment(point, a, b) {
  return project(vector(point), segment(a, b));
}

// On the core there is no unique normal. Project the least aligned basis
// vector into the perpendicular plane so reversing a and b keeps the same push.
function perpendicular(u) {
  if (!u) return { x: 1, y: 0, z: 0 };
  const least = Math.min(Math.abs(u.x), Math.abs(u.y), Math.abs(u.z));
  const e = Math.abs(u.x) === least ? { x: 1, y: 0, z: 0 }
    : Math.abs(u.y) === least ? { x: 0, y: 1, z: 0 } : { x: 0, y: 0, z: 1 };
  const v = addScaled(e, u, -dot(e, u));
  return divide(v, magnitude(v));
}

function obstacle(capsule, probeRadius) {
  const axis = segment(capsule?.a, capsule?.b);
  const r = radius(capsule.radius);
  return { axis, r, combined: finite(r + radius(probeRadius)) };
}

function coincident(delta, a, b) {
  if (a === b) return delta === 0;
  return Math.abs(delta) <= 8 * Number.EPSILON * Math.max(Math.abs(a), Math.abs(b));
}

function contact(p, { axis, r, combined }, previous) {
  const { t, point } = project(p, axis);
  const delta = subtract(p, point);
  const d = magnitude(delta);
  // Ignore projection noise in the axial components only. Even a very long
  // rail can have a small but meaningful gap in a perpendicular coordinate.
  const { a, b } = axis;
  const onAxis = d <= 8 * Number.EPSILON * axis.length &&
    coincident(delta.x, a.x, b.x) && coincident(delta.y, a.y, b.y) && coincident(delta.z, a.z, b.z);
  const normal = onAxis ? previous ?? perpendicular(axis.unit) : divide(delta, d);
  const gap = (onAxis ? 0 : d) - combined;
  const clearance = Math.abs(gap) <= 8 * Number.EPSILON * Math.max(d, combined) ? 0 : gap;
  return {
    axisT: t, axisPoint: point, onAxis,
    normal, point: addScaled(point, normal, r),
    clearance, separation: Math.max(0, clearance), depth: Math.max(0, -clearance),
    overlap: clearance < -CONTACT_EPS,
  };
}

/** Signed gap from a point or sphere to a solid capsule, including rounded ends. */
export function capsuleContact(point, capsule, probeRadius = 0) {
  return contact(vector(point), obstacle(capsule, probeRadius));
}

/** First blocking contact along a displacement, or null for free travel. */
export function castCapsule(point, motion, capsule, probeRadius = 0) {
  const shape = obstacle(capsule, probeRadius);
  vector(point);
  const total = magnitude(vector(motion));
  if (total <= 1e-9) return null;

  // Distance to a convex segment is convex along the ray. Its tangent reaches
  // the contact radius no later than the ray, even when the closest end changes.
  let fraction = 0, previous;
  for (let step = 0; ; step++) {
    const c = contact(addScaled(point, motion, fraction), shape, previous);
    const closing = -dot(motion, c.normal);
    if (step === MAX_STEPS) return { ...c, fraction, distance: total * fraction };
    if (c.clearance <= CONTACT_EPS) {
      // Movement away from the surface, including an escape from the core,
      // must remain possible. Ignore roundoff in an exactly tangent slide.
      if ((!fraction && c.onAxis) || closing <= 8 * Number.EPSILON * total) return null;
      return { ...c, fraction, distance: total * fraction };
    }
    if (closing <= 1e-9) return null;
    fraction += c.clearance / closing;
    if (fraction > 1 + 8 * Number.EPSILON) return null;
    fraction = Math.min(1, fraction);
    previous = c.normal;
  }
}

/** Arc length on an XZ capsule, from the front of its left cap towards +X. */
export function sampleCapsuleOrbit(halfGap, radius, distance) {
  const g = Math.max(0, finite(halfGap));
  if (finite(radius) <= 0) throw new RangeError("Orbit radius must be positive");
  const arc = Math.PI * radius;
  const perimeter = finite(2 * arc + 4 * g);
  let d = finite(distance) % perimeter;
  if (d < 0) d += perimeter;
  const sample = (x, z) => ({ x, y: 0, z, halfGap: g, perimeter });
  if (d < 2 * g) return sample(d - g, radius);
  d -= 2 * g;
  if (d < arc) return sample(g + radius * Math.sin(d / radius), radius * Math.cos(d / radius));
  d -= arc;
  if (d < 2 * g) return sample(g - d, -radius);
  d = (d - 2 * g) / radius;
  return sample(-g - radius * Math.sin(d), -radius * Math.cos(d));
}
