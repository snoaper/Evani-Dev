import assert from "node:assert/strict";
import { test } from "node:test";
import { createRideTransfer } from "./ride-transfer.mjs";

const from = Object.freeze({ x: 0, y: 1, z: 4 });
const to = Object.freeze({ x: 6, y: 3, z: -2 });
const ride = options => createRideTransfer({ open: 10, close: 12, rewind: 5, ...options });
const tick = (r, distance, input = {}, dt = 1 / 60) =>
  r.step(dt, { distance, from, to, ...input });
const near = (actual, expected) => assert.ok(Math.abs(actual - expected) < 1e-12,
  String(actual) + " differs from " + expected);

test("both edges are playable, including a point window", () => {
  for (const [distance, close] of [[10, 12], [12, 12], [10, 10]]) {
    const r = ride({ close });
    assert.equal(tick(r, 9).phase, "approach");
    assert.equal(tick(r, distance).phase, "ready");
    const jump = tick(r, distance, { pressed: true });
    assert.equal(jump.jumped, true);
    assert.equal(jump.phase, "flight");
    assert.equal(jump.t, 0);
    assert.deepEqual(jump.position, from);
    assert.notEqual(jump.position, from);
  }
});

test("a late tap misses once and a rewind needs a reset", () => {
  const r = ride();
  tick(r, 12);
  const miss = tick(r, 12.001, { pressed: true, held: true });
  assert.deepEqual(miss, {
    phase: "missed", position: from, t: 0, jumped: false, landed: false,
    missed: true, rewind: 5,
  });
  const still = tick(r, 10, { held: true });
  assert.equal(still.phase, "missed");
  assert.equal(still.missed, false);
  assert.equal(still.rewind, null);
  r.reset({ distance: miss.rewind });
  assert.equal(tick(r, 10, { held: true }).phase, "ready");
  tick(r, 10, { held: false });
  assert.equal(tick(r, 10.5, { held: true }).jumped, true);
});

test("a buffered tap is timed at the crossing and keeps unused flight time", () => {
  const r = ride({ buffer: 0.1, duration: 0.5 });
  tick(r, 8, { pressed: true });
  const result = tick(r, 14, {}, 0.3);
  assert.equal(result.jumped, true);
  near(result.t, 0.4);
  assert.equal(tick(r, 16, {}, 0.3).landed, true);
});

test("an expired press, a held button and repeated down pulses do not auto-jump", () => {
  const r = ride({ buffer: 0.1 });
  tick(r, 8, { held: true });
  tick(r, 9, { held: true }, 0.11);
  assert.equal(tick(r, 10, { held: true, pressed: true }).phase, "ready");
  assert.equal(tick(r, 13, { held: true }).missed, true);
  r.reset({ distance: 5, held: false });
  tick(r, 9.5, { pressed: true });
  r.reset({ distance: 9.5, held: false });
  assert.equal(tick(r, 10).phase, "ready");
  const exact = ride({ buffer: 0 });
  tick(exact, 9.99, { pressed: true });
  assert.equal(tick(exact, 10).phase, "ready");
});

test("an exact six-tick buffer works at 60 Hz, a seventh tick is too late", () => {
  for (const count of [6, 7]) {
    const r = ride({ buffer: 0.1 });
    tick(r, 10 - count, { pressed: true });
    for (let n = count - 1; n > 0; n--) tick(r, 10 - n);
    assert.equal(tick(r, 10).jumped, count === 6);
  }
});

test("a skipped narrow window accepts the sampled tap and rejects an empty approach", () => {
  const r = ride({ close: 10.01, duration: 0.04 });
  r.reset({ distance: 9 });
  const across = tick(r, 11, { pressed: true }, 0.1);
  assert.equal(across.jumped, true);
  assert.equal(across.landed, true);
  assert.equal(across.t, 1);
  assert.deepEqual(across.position, to);
  assert.equal(tick(r, 14).landed, false);
  r.reset({ distance: 9 });
  assert.equal(tick(r, 11, {}, 0.1).missed, true);
});

test("the arc samples both live anchors and follows the landing surface after touchdown", () => {
  const r = ride({ height: 2, duration: 0.6 });
  tick(r, 11, { held: 1 });
  const a = { x: 4, y: 4, z: 10 }, b = { x: 12, y: 8, z: -8 };
  const halfway = tick(r, 14, { from: a, to: b }, 0.3);
  assert.deepEqual(halfway.position, { x: 8, y: 8, z: 1 });
  b.z = -16;
  assert.equal(halfway.position.z, 1);
  const landing = tick(r, 15, { to: b }, 0.3);
  assert.equal(landing.landed, true);
  assert.deepEqual(landing.position, b);
  assert.notEqual(landing.position, b);
  const after = tick(r, 16, { to, pressed: true });
  assert.equal(after.phase, "landed");
  assert.deepEqual(after.position, to);
  assert.ok(!after.jumped && !after.landed && !after.missed);
});

test("fixed steps and a single slow frame agree for a timed buffered crossing", () => {
  const r = ride({ height: 0, buffer: 0.125, duration: 0.6 });
  const s = ride({ height: 0, buffer: 0.125, duration: 0.6 });
  for (const mover of [r, s]) tick(mover, 9, { pressed: true });
  const slow = tick(r, 13, {}, 0.4);
  let normal;
  for (let i = 1; i <= 24; i++) normal = tick(s, 9 + i / 6);
  near(normal.t, slow.t);
  for (const k of ["x", "y", "z"]) near(normal.position[k], slow.position[k]);
  near(slow.position.y, 2);
  for (let i = 0; i < 17; i++) assert.equal(tick(s, 15).landed, false);
  assert.equal(tick(s, 15).landed, true);
});

test("a disabled transfer is inert and cannot queue a future press", () => {
  const off = ride({ enabled: false });
  const sample = tick(off, 100, { enabled: true, pressed: true });
  assert.equal(sample.phase, "disabled");
  assert.deepEqual(sample.position, from);
  assert.ok(!sample.jumped && !sample.landed && !sample.missed);
  const r = ride();
  tick(r, 9, { pressed: true });
  tick(r, 9.5, { enabled: false, held: true });
  assert.equal(tick(r, 10, { held: true }).phase, "ready");
  tick(r, 11);
  assert.equal(tick(r, 12, { pressed: true }).jumped, true);
});

test("configuration and samples reject invalid data before advancing", () => {
  for (const key of ["open", "close", "rewind", "duration", "height", "buffer"]) {
    for (const value of [NaN, Infinity, -Infinity]) assert.throws(() => ride({ [key]: value }), RangeError);
  }
  for (const settings of [{ duration: 0 }, { close: 9 }, { height: -1 }, { buffer: -1 }, { rewind: 13 }]) {
    assert.throws(() => ride(settings), RangeError);
  }
  const r = ride();
  tick(r, 9, { pressed: true });
  for (const value of [NaN, Infinity, -Infinity]) {
    assert.throws(() => tick(r, value), RangeError);
    assert.throws(() => tick(r, 10, {}, value), RangeError);
    assert.throws(() => r.reset({ distance: value }), RangeError);
    for (const k of ["from", "to"]) for (const axis of ["x", "y", "z"]) {
      assert.throws(() => tick(r, 10, { [k]: { ...from, [axis]: value } }), RangeError);
    }
  }
  assert.throws(() => tick(r, 10, {}, -1), RangeError);
  assert.throws(() => tick(r, 10, { held: NaN }), TypeError);
  assert.throws(() => tick(r, 10, { enabled: "false" }), TypeError);
  assert.equal(tick(r, 10).jumped, true);
});

test("an overflowing arc rejects the tick without corrupting the flight", () => {
  const r = ride({ height: Number.MAX_VALUE, duration: 1 });
  tick(r, 10, { pressed: true });
  const high = { x: 0, y: Number.MAX_VALUE, z: 0 };
  assert.throws(() => tick(r, 11, { from: high, to: high }, 0.5), RangeError);
  const stillFlying = tick(r, 11, {}, 0.25);
  assert.equal(stillFlying.t, 0.25);
  assert.ok(Number.isFinite(stillFlying.position.y));
});

test("longer flights and buffers end on the intended tick across fixed rates", () => {
  for (const hz of [30, 60, 90, 120, 144, 240]) {
    const count = hz * 3;
    const flying = ride({ duration: 3 });
    const waiting = ride({ buffer: 3 });
    for (let n = 0; n <= count; n++) {
      const input = { pressed: n === 0 };
      const flight = tick(flying, 10 + n, input, 1 / hz);
      const approach = tick(waiting, 10 + n - count, input, 1 / hz);
      assert.equal(flight.landed, n === count, "landing at " + hz + " Hz");
      assert.equal(approach.jumped, n === count, "takeoff at " + hz + " Hz");
    }
  }
});
