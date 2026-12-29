import assert from "node:assert/strict";
import { test } from "node:test";
import { CONTACT_EPS, capsuleContact, castCapsule } from "./contacts.mjs";
import { bodyClearance, sweepBody } from "./body-clearance.mjs";

const v = (x = 0, y = 0, z = 0) => ({ x, y, z });
const link = (a, b, radius, endRadius) => ({ a, b, radius, endRadius });
const ball = (p, r = 0) => link(p, p, r);
const near = (x, y, eps = 1e-11) => assert.ok(Math.abs(x - y) <= eps, `${x} ≠ ${y}`);
const same = (a, b, eps) => {
  for (const k of ["x", "y", "z"]) near(a[k], b[k], eps);
};
const shifted = (p, delta, f) => v(p.x + f * delta.x, p.y + f * delta.y, p.z + f * delta.z);

test("closest pair on skew cores, signed gap and both surface points", () => {
  const a = link(v(-1, 0, 2), v(2, 0, 2), .5);
  const b = link(v(0, -2), v(0, 2), .75);
  const h = bodyClearance(a, b);
  near(h.bodyT, 1 / 3);
  near(h.axisT, .5);
  near(h.clearance, .75);
  near(h.separation, .75);
  same(h.normal, v(0, 0, 1));
  same(h.point, v(0, 0, .75));
  same(h.bodyPoint, v(0, 0, 1.5));
  const swapped = bodyClearance(b, a);
  near(swapped.clearance, h.clearance);
  same(swapped.normal, v(0, 0, -1));
  same(swapped.bodyPoint, h.point);
});

test("parallel, nested, collapsed and crossing segments retain signed clearance", () => {
  const a = link(v(-2), v(2), .6);
  const cases = [
    [link(v(-1, .5), v(1, .5), .4), -.5],
    [link(v(1), v(-1), .4), -1],
    [link(v(0, -2), v(0, 2), .4), -1],
    [link(v(), v(), .1, .4), -1],
    [link(v(3), v(5), .4), 0],
    [link(v(3), v(5), .25), .15],
  ];
  for (const [b, gap] of cases) {
    const c = bodyClearance(a, b);
    near(c.clearance, gap);
    near(c.depth, Math.max(0, -gap));
    near(c.separation, Math.max(0, gap));
    assert.equal(c.overlap, gap < 0);
    near(Math.hypot(c.normal.x, c.normal.y, c.normal.z), 1);
    near(bodyClearance(b, a).clearance, gap);
  }
});

test("a long rail retains a small transverse gap and a nearby end projection", () => {
  const wall = link(v(-1e15), v(1), .02);
  const hit = bodyClearance(ball(v(.97, .04), .01), wall);
  near(hit.clearance, .01);
  same(hit.axisPoint, v(.97, 0));
  same(hit.normal, v(0, 1));
  assert.equal(hit.onAxis, false);
});

test("a taper shifts the contact away from the perpendicular projection", () => {
  const p = ball(v(1, 2), .25);
  const taper = link(v(), v(5), 1, 4);
  const h = bodyClearance(p, taper);
  near(h.axisT, .5);
  near(h.clearance, -.25);
  same(h.normal, v(-.6, .8));
  near(bodyClearance(p, link(v(5), v(), 4, 1)).clearance, -.25);
  // The larger end encloses the entire segment, even with different centres.
  near(bodyClearance(ball(v(0, 4)), link(v(), v(1), .2, 2)).clearance, Math.sqrt(17) - 2);
});

test("two distinct tapers can both touch in their interiors", () => {
  const normal = v(.3, .4, Math.sqrt(.75));
  const a = link(shifted(v(-5), normal, 5), shifted(v(5), normal, 5), .5, 3.5);
  const b = link(v(0, -5), v(0, 5), 4.5, .5);
  const h = bodyClearance(a, b);
  near(h.bodyT, .5);
  near(h.axisT, .5);
  near(h.clearance, .5);
  same(h.normal, normal);
});

test("stationary obstacle agrees with the point query and blocking cast", () => {
  const wall = link(v(-1, -1), v(1, 1), .2);
  const p = v(-3), m = v(6);
  const c = capsuleContact(p, wall, .3), h = bodyClearance(ball(p, .3), wall);
  near(h.clearance, c.clearance);
  same(h.point, c.point);
  const cast = castCapsule(p, m, wall, .3);
  const hit = sweepBody(ball(p, .3), ball(shifted(p, m, 1), .3), wall);
  near(hit.fraction, cast.fraction, CONTACT_EPS);
  assert.equal(hit.conservative, false);
});

test("fast counter-moving bodies cannot pass through each other between ticks", () => {
  const across = z => link(v(-2, 0, z), v(2, 0, z), .05);
  const along = z => link(v(0, -2, z), v(0, 2, z), .05);
  const hit = sweepBody(across(-500), across(500), along(500), along(-500));
  near(hit.fraction, (1000 - .1) / 2000);
  near(hit.clearance, 0);
  near(hit.axisT, .5);
  near(hit.bodyT, .5);
  same(hit.normal, v(0, 0, -1));
});

test("rotation can hit between clear ends and change the closest pair", () => {
  const start = link(v(-1, 2), v(1, 2), .2);
  const end = link(v(-1, 2), v(1, -7), .2);
  const pin = ball(v(), .3);
  assert.ok(bodyClearance(start, pin).separation > 1);
  assert.ok(bodyClearance(end, pin).separation > 0);
  const hit = sweepBody(start, end, pin);
  assert.equal(hit.conservative, false);
  assert.ok(hit.fraction > .2 && hit.fraction < .45);
  const position = link(start.a, v(1, 2 - hit.fraction * 9), .2);
  near(bodyClearance(position, pin).clearance, 0, CONTACT_EPS);
});

test("growing radii reach contact while the axes stay still", () => {
  const a = r => link(v(-1), v(1), .1, r);
  const b = r => ball(v(1, 1), r);
  const hit = sweepBody(a(.2), a(.8), b(.2), b(.8));
  near(hit.fraction, .5);
  near(hit.bodyT, 1);
  assert.equal(sweepBody(a(.5), a(.1), b(.2), b(.2)), null);
});

test("a segment can collapse mid-step, and exact end contact counts", () => {
  const a = link(v(-1), v(1), 0), b = link(v(1), v(-1), 0);
  near(sweepBody(a, b, ball(v(0, 1)), ball(v(0, -1))).fraction, .5);
  near(sweepBody(ball(v(0, 2)), ball(v(0, 1)), link(v(-2), v(2), 1)).fraction, 1);
  const inside = sweepBody(ball(v(), .4), ball(v(0, 2)), a);
  near(inside.fraction, 0);
  near(inside.depth, .4);
});

test("synchronized motion stays clear even when the paths cross in space", () => {
  const a = ball(v(), .2), b = ball(v(4), .2);
  assert.equal(sweepBody(a, b, ball(v(1), .2), ball(v(5), .2)), null);
  assert.equal(sweepBody(a, a, b), null);
  assert.equal(sweepBody(ball(v(-4, .401), .2), ball(v(4, .401), .2), a), null);
});

test("queries leave immutable inputs intact and reject bad endpoints before a miss", () => {
  const a = Object.freeze(ball(Object.freeze(v()), 1));
  const b = Object.freeze(ball(Object.freeze(v(3)), .5));
  const hit = sweepBody(a, b, b);
  assert.deepEqual(hit, sweepBody(a, b, b));
  assert.notEqual(hit.axisPoint, b.a);
  for (const n of [-1, Infinity, NaN, "1", null]) {
    assert.throws(() => bodyClearance({ ...a, endRadius: n }, b), RangeError);
    assert.throws(() => sweepBody(a, a, b, { ...b, radius: n }), RangeError);
  }
  assert.throws(() => bodyClearance(a, { ...b, b: v(NaN) }), RangeError);
  assert.throws(() => sweepBody(a, a, b, { ...b, b: v(0, "0") }), RangeError);
});
