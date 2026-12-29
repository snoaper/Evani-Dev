import assert from "node:assert/strict";
import { test } from "node:test";
import { CONTACT_EPS, capsuleContact, castCapsule, pointSegment, sampleCapsuleOrbit } from "./contacts.mjs";

const v = (x = 0, y = 0, z = 0) => ({ x, y, z });
const near = (a, b, tolerance = 1e-12) =>
  assert.ok(Math.abs(a - b) <= tolerance, `${a} differs from ${b} by more than ${tolerance}`);
const same = (a, b, tolerance) => {
  for (const k of ["x", "y", "z"]) near(a[k], b[k], tolerance);
};
const add = (a, b, s) => v(a.x + b.x * s, a.y + b.y * s, a.z + b.z * s);
const tree = (g, radius = .95) => ({ a: v(-g), b: v(g), radius });

test("native point_segment clamps both ends, including a collapsed core", () => {
  const a = v(1, 2, 3), b = v(3, 6, 7);
  assert.deepEqual(pointSegment(v(), a, b), { t: 0, point: a });
  assert.deepEqual(pointSegment(v(9, 8, 7), a, b), { t: 1, point: b });
  const p = pointSegment(v(4, 5, 3), a, b);
  near(p.t, .5);
  same(p.point, v(2, 4, 5));
  assert.deepEqual(pointSegment(v(1), v(), v(1e-11)), { t: 0, point: v() });
});

test("long rails retain the transverse clearance and a small offset near one end", () => {
  const a = v(-1e15), b = v();
  const p = v(-.015, .02);
  const c = capsuleContact(p, { a, b, radius: .01 });
  same(c.axisPoint, v(-.015));
  same(c.normal, v(0, 1));
  near(c.separation, .01);
  same(capsuleContact(p, { a: b, b: a, radius: .01 }).axisPoint, c.axisPoint);
});

test("clearance distinguishes penetration, touching and nonnegative separation", () => {
  const shape = tree(1, 1);
  const outside = capsuleContact(v(0, 0, 2), shape, .2);
  near(outside.clearance, .8);
  near(outside.separation, .8);
  same(outside.point, v(0, 0, 1));
  same(outside.normal, v(0, 0, 1));
  assert.equal(outside.depth, 0);
  assert.equal(outside.overlap, false);
  const inside = capsuleContact(v(1.9), shape, .2);
  near(inside.clearance, -.3);
  near(inside.depth, .3);
  assert.equal(inside.separation, 0);
  assert.equal(inside.axisT, 1);
  assert.equal(inside.overlap, true);
  same(inside.point, v(2));
  const touch = capsuleContact(add(v(1.9), inside.normal, inside.depth), shape, .2);
  assert.equal(touch.clearance, 0);
  const shallow = capsuleContact(v(2 - CONTACT_EPS / 2), shape);
  assert.ok(shallow.depth > 0);
  assert.equal(shallow.overlap, false);
});

test("coincidence gives a repeatable outward push independent of endpoint order", () => {
  const a = v(-1, -2, -2), b = v(1, 2, 2);
  const shape = { a, b, radius: .4 };
  const c = capsuleContact(v(), shape, .25);
  assert.equal(c.onAxis, true);
  near(c.depth, .65);
  same(c.normal, capsuleContact(v(), { a: b, b: a, radius: .4 }).normal);
  near(capsuleContact(add(v(), c.normal, c.depth), shape, .25).clearance, 0);
  assert.equal(castCapsule(v(), v(1, 2), shape), null);
  same(capsuleContact(a, { a, b: a, radius: .4 }).normal, v(1));
});

// Adapt cast.rs floor_and_wall to finite stationary cores. The probe follows the
// same local contact face, supporting line or edge as the Rust fixture.
test("native sphere_hits_wall_face and fast_cast_never_tunnels_thin_wall", () => {
  const wall = { a: v(5, -2), b: v(5, 3), radius: 0 };
  const h = castCapsule(v(0, 1), v(10), wall, .5);
  near(h.fraction, .45);
  near(h.distance, 4.5);
  same(h.normal, v(-1));
  same(h.point, v(5, 1));
  assert.equal(castCapsule(v(0, 1), v(4), wall, .5), null);
  const fast = castCapsule(v(), v(1000), { a: v(10), b: v(10), radius: 0 }, .1);
  near(fast.distance, 9.9);
  near(fast.fraction, .0099);
});

test("native sphere_hits_box_edge_with_slanted_normal", () => {
  const edge = { a: v(0, 1, 0), b: v(0, 1, 1), radius: 0 };
  const h = castCapsule(v(-2, 1.3, .5), v(4), edge, .5);
  near(h.distance, 1.6, 2e-3);
  same(h.normal, v(-.8, .6, 0), 2e-3);
  same(h.point, v(0, 1, .5));
  assert.ok(h.clearance <= CONTACT_EPS);
});

test("native resting rule permits sliding or leaving, blocks further penetration", () => {
  const floor = tree(50, 0);
  const down = castCapsule(v(0, .3), v(0, -1), floor, .3);
  assert.equal(down.fraction, 0);
  same(down.normal, v(0, 1));
  assert.equal(castCapsule(v(0, .3), v(2, 0, 1), floor, .3), null);
  assert.equal(castCapsule(v(0, .3), v(0, .5), floor, .3), null);
  assert.equal(castCapsule(v(0, .2), v(0, 1), floor, .3), null);
  const inside = castCapsule(v(0, .2), v(0, -1), floor, .3);
  near(inside.depth, .1);
  assert.equal(inside.distance, 0);
  for (const dy of [0, -1e-11]) assert.equal(castCapsule(v(0, .3), v(0, dy), floor, .3), null);
});

test("oblique 3D side and cap hits include a step that ends at contact", () => {
  const a = v(-1, -2, -2), b = v(1, 2, 2), shape = { a, b, radius: .75 };
  const normal = v(-2 / 3, -1 / 3, 2 / 3);
  const start = add(v(), normal, 3), motion = add(v(), normal, -2);
  const h = castCapsule(start, motion, shape, .25);
  near(h.fraction, 1);
  near(h.axisT, .5);
  same(h.point, add(v(), normal, .75));
  same(h.normal, normal);
  assert.equal(castCapsule(normal, b, shape, .25), null);
  const cap = castCapsule(add(b, b, 2), add(v(), b, -3), shape, .25);
  near(cap.distance, 5);
  near(cap.axisT, 1);
  same(cap.normal, v(1 / 3, 2 / 3, 2 / 3));
});

test("grazing, missed and end-to-side transitions stay conservative", () => {
  const c = tree(1, 1);
  const tangent = castCapsule(v(-4, 1), v(8), c);
  assert.ok(tangent.distance <= 3 && tangent.clearance <= CONTACT_EPS);
  assert.equal(castCapsule(v(-4, 1.001), v(8), c), null);
  const side = castCapsule(v(-4, 3), v(8, -4), c);
  near(side.fraction, .5, CONTACT_EPS);
  same(side.normal, v(0, 1));
  const zero = castCapsule(v(-1), v(2), tree(0, 0));
  near(zero.distance, 1);
  same(zero.normal, v(-1));
});

test("capsule orbit parity across each join, backward travel and a second lap", () => {
  // Reference samples include straight sections and both curved ends.
  const samples = [
    [.5, 1.1355, .670325, .170325, 1.1355],
    [.5, 1.1355, 2.524640054009, 1.606089939506, .256759217405],
    [.5, 1.1355, 5.237603458151, -.170325, -1.1355],
    [.5, 1.1355, 6.973169272249, -1.573244292111, -.370819281392],
    [.5, 1.1355, 13.001976837008, 1.156382236904, -.926564951354],
    [.5, 1.1355, -.060439553304, -.560411018382, 1.133891863829],
    [.5175874744807046, 1.219962960391, 7.418148158247, -1.672191856407, -.39395221279],
  ];
  for (const [g, r, d, x, z] of samples) same(sampleCapsuleOrbit(g, r, d), v(x, 0, z), 5e-12);
  for (const g of [-.05, 0]) {
    const p = sampleCapsuleOrbit(g, 1, Math.PI / 2);
    same(p, v(1));
    assert.equal(p.halfGap, 0);
    near(p.perimeter, 2 * Math.PI);
  }
});

test("both body sizes keep the specified signed clearance over the entire orbit", () => {
  for (const g of [0, .02, .22, .5, .5175874744807046]) for (const probe of [.162, .246]) {
    const margin = .02 + .015 * g - .004;
    const r = .95 + probe + margin, length = 4 * g + 2 * Math.PI * r;
    const trunk = tree(g);
    for (let i = 0; i <= 160; i++) {
      const p = sampleCapsuleOrbit(g, r, g + .15 * r + 1.35 * length * i / 160);
      near(capsuleContact(p, trunk, probe).clearance, margin);
    }
  }
});

test("casts toward the interior of skew segments stop outside their surface", () => {
  for (let j = 0; j < 256; j++) {
    const a = v(Math.sin(j * .2), Math.cos(j * .3), Math.cos(j * .7));
    const b = v(Math.cos(j * .33), Math.sin(j * .17), Math.cos(j * .54));
    const p = add(a, add(b, a, -1), (j % 127) / 126);
    const start = add(p, v(1, Math.sin(j * .44), Math.cos(j * .4)), 5);
    const motion = add(p, start, -1);
    const shape = { a, b, radius: .1 + (j % 15) / 29 };
    assert.equal(capsuleContact(p, shape).onAxis, true);
    const h = castCapsule(start, motion, shape);
    assert.ok(h.fraction > 0 && h.fraction < 1);
    assert.ok(h.clearance >= -1e-12 && h.clearance <= CONTACT_EPS);
    near(capsuleContact(add(start, motion, h.fraction), shape).clearance, h.clearance);
  }
});

test("inputs are read-only, results fresh and runs deterministic", () => {
  const a = Object.freeze(v(-1)), b = Object.freeze(v(1));
  const shape = Object.freeze({ a, b, radius: 1 });
  const p = Object.freeze(v(-3, 0, .3)), m = Object.freeze(v(5));
  const baseline = castCapsule(p, m, shape);
  for (let i = 0; i < 50; i++) {
    const hit = castCapsule(p, m, shape);
    assert.deepEqual(hit, baseline);
    assert.notEqual(hit.axisPoint, a);
    assert.notEqual(hit.normal, baseline.normal);
  }
});

test("invalid coordinates, radii and overflow never return a plausible hit", () => {
  for (const n of [NaN, Infinity, -Infinity, null, "1", undefined]) {
    assert.throws(() => pointSegment({ x: n, y: 0, z: 0 }, v(), v()), RangeError);
    assert.throws(() => castCapsule(v(), v(), { ...tree(1), radius: n }), RangeError);
    assert.throws(() => sampleCapsuleOrbit(1, 1, n), RangeError);
  }
  assert.throws(() => capsuleContact(v(), tree(1), -.1), RangeError);
  assert.throws(() => capsuleContact(v(), tree(1, -1)), RangeError);
  assert.throws(() => sampleCapsuleOrbit(1, 0, 0), RangeError);
  assert.throws(() => sampleCapsuleOrbit(1e308, 1, 0), RangeError);
  assert.throws(() => pointSegment(v(), v(-1e308), v(1e308)), RangeError);
});
