import test from "node:test";
import assert from "node:assert/strict";
import { tetherPoint, nearestGrip, grabTether, releaseTether } from "./tether.mjs";

const near = (actual, expected, eps = 1e-11) => {
  assert.ok(Math.abs(actual - expected) <= eps, actual + " differs from " + expected);
};
const origin = Object.freeze({ x: 0, y: 0 });

test("A vertical line points down and positive rotation moves its end right", () => {
  assert.deepEqual(tetherPoint(origin, 0, 5), { x: 0, y: -5 });
  const p = tetherPoint({ x: 1, y: -2 }, Math.PI / 2, 3);
  near(p.x, 4);
  near(p.y, -2);
});

test("The closest point lies between both limits, with inclusive reach", () => {
  const line = { pivot: { x: 4, y: 7 }, angle: 0, minLength: 2, maxLength: 6, reach: 1 };
  assert.deepEqual(nearestGrip({ ...line, point: { x: 5, y: 4 } }),
    { x: 4, y: 4, length: 3, distance: 1, inReach: true });
  assert.deepEqual(nearestGrip({ ...line, point: { x: 4, y: 9 } }),
    { x: 4, y: 5, length: 2, distance: 4, inReach: false });
  assert.deepEqual(nearestGrip({ ...line, point: { x: 4, y: -1 } }),
    { x: 4, y: 1, length: 6, distance: 2, inReach: false });
});

test("A rotated handle can have a single legal contact point", () => {
  const p = nearestGrip({ pivot: origin, angle: Math.PI / 2, point: { x: 4, y: 3 },
    minLength: 4, maxLength: 4, reach: 3.1 });
  near(p.length, 4);
  near(p.distance, 3);
  assert.equal(p.inReach, true);
});

test("Grabbing removes radial speed and keeps the signed tangent", () => {
  const point = Object.freeze({ x: 0, y: -5, vx: -6, vy: 9 });
  const held = grabTether({ pivot: origin, point, minLength: 2, maxLength: 4 });
  near(held.angularVelocity, -1.5);
  assert.deepEqual(releaseTether({ pivot: origin, ...held }), { x: 0, y: -4, vx: -6, vy: 0 });
  assert.equal(point.vy, 9);
});

test("Direction and velocity use the constrained angle, including short catches", () => {
  const grip = grabTether({ point: { x: 1, y: 1, vx: 5, vy: 4 }, pivot: origin,
    minLength: 2, maxLength: 6, minAngle: -.8, maxAngle: .4 });
  near(grip.angle, .4);
  near(grip.length, 2);
  near(grip.angularVelocity, (5 * Math.cos(.4) + 4 * Math.sin(.4)) / 2);
  assert.equal(grabTether({ point: origin, pivot: origin, maxLength: 6 }), null);
});

test("The pivot velocity is subtracted at catch and restored exactly once", () => {
  const pivot = Object.freeze({ x: 10, y: 4, vx: 2, vy: -1 });
  const grip = grabTether({ pivot, point: { x: 10, y: -1, vx: 8, vy: 7 }, maxLength: 5 });
  near(grip.angularVelocity, 1.2);
  const out = releaseTether({ ...grip, pivot: { ...pivot, x: 11, vx: 3 }, lengthRate: -2 });
  near(out.x, 11);
  near(out.y, -1);
  near(out.vx, 9);
  near(out.vy, 1);
});

test("A complete turn preserves length and tangential speed in either direction", () => {
  const pivot = { x: -3, y: 12, vx: 1.7, vy: -.41 };
  for (let i = -360; i <= 360; i++) {
    const angle = i * Math.PI / 180;
    const length = 1 + Math.abs(i) / 60;
    const angularVelocity = i / 70;
    const out = releaseTether({ pivot, angle, length, angularVelocity });
    const dx = out.x - pivot.x, dy = out.y - pivot.y;
    const vx = out.vx - pivot.vx, vy = out.vy - pivot.vy;
    near(Math.hypot(dx, dy), length);
    near(dx * vx + dy * vy, 0);
    near((dx * vy - dy * vx) / length, angularVelocity * length);
    const caught = grabTether({ pivot, point: out, maxLength: 8 });
    near(caught.angularVelocity, angularVelocity);
    near(caught.length, length);
  }
});

test("Velocity matches the numerical derivative with translation, rotation and reeling", () => {
  const t = .71, h = 1e-5;
  const pivot = t => ({ x: 7 + t, y: 2 - 3 * t, vx: 1, vy: -3 });
  const sample = t => tetherPoint(pivot(t), 2 * t, 5 - t);
  const a = sample(t - h), b = sample(t + h);
  const out = releaseTether({ pivot: pivot(t), angle: 2 * t, length: 5 - t,
    angularVelocity: 2, lengthRate: -1 });
  near(out.vx, (b.x - a.x) / (2 * h), 1e-8);
  near(out.vy, (b.y - a.y) / (2 * h), 1e-8);
});

test("Invalid numbers, incompatible constraints and overflows do not escape", () => {
  const line = { point: { x: 1, y: -2 }, pivot: origin, angle: 0, maxLength: 2 };
  for (const patch of [{ minLength: -1 }, { minLength: 3 }, { maxLength: 0 },
    { maxLength: Infinity }, { point: { x: NaN, y: 1 } }]) {
    assert.throws(() => nearestGrip({ ...line, ...patch }), RangeError);
    assert.throws(() => grabTether({ ...line, ...patch }), RangeError);
  }
  assert.throws(() => nearestGrip({ ...line, reach: -1 }), RangeError);
  assert.throws(() => grabTether({ ...line, minAngle: 2, maxAngle: 1 }), RangeError);
  assert.throws(() => grabTether({ ...line, point: { x: 0, y: -1, vx: null } }), RangeError);
  assert.throws(() => releaseTether({ pivot: origin, length: 1, angle: 0 }), RangeError);
  assert.throws(() => releaseTether({ pivot: origin, length: Number.MAX_VALUE,
    angle: 0, angularVelocity: 2 }), RangeError);
  assert.throws(() => tetherPoint(origin, NaN, 1), RangeError);
  assert.throws(() => tetherPoint(origin, 1, -1), RangeError);
});
