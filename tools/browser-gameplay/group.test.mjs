import { test } from "node:test";
import assert from "node:assert/strict";
import { separateGroupXZ } from "./group.mjs";

const disc = (x, z = 0, radius = 1) => ({ x, z, radius });
const near = (a, b) => assert.ok(Math.abs(a - b) < 1e-12, `${a} != ${b}`);

test("absent, single, tangent and disjoint pairs give no corrections", () => {
  for (const group of [[], [disc(0)], [disc(0), disc(2), disc(6)]]) {
    const before = structuredClone(group);
    assert.equal(separateGroupXZ(group, {onContact: assert.fail}), 0);
    assert.deepEqual(group, before);
  }
});

test("the callback sees corrected positions and the original normal and penetration", () => {
  const a = { ...disc(0, 0, 4), y: 5 }, b = disc(3, 4, 3);
  let calls = 0;
  const corrected = separateGroupXZ([a, b], {
    onContact(left, right, nx, nz, depth) {
      calls++;
      assert.equal(left, a);
      assert.equal(right, b);
      near(nx, 0.6);
      near(nz, 0.8);
      near(depth, 2);
      near(Math.hypot(a.x - b.x, a.z - b.z), 7);
    },
  });
  assert.equal(corrected, 1);
  assert.equal(calls, 1);
  near(a.x, -0.6);
  near(a.z, -0.8);
  assert.equal(a.y, 5);
  near(b.x, 3.6);
  near(b.z, 4.8);
});

test("custom positions, asymmetric shares and excluded pairs use host policy", () => {
  const a = { point: disc(-2), size: 2, mass: 2 };
  const b = { point: disc(0), size: 2, mass: 6 };
  const pairs = [];
  const count = separateGroupXZ([a, b, {}], {
    position: m => m.point, radius: m => m.size,
    share(p, q, i, j) {
      pairs.push([i, j]);
      return q.point ? q.mass / (p.mass + q.mass) : null;
    },
  });
  assert.equal(count, 1);
  assert.deepEqual(pairs, [[0, 1], [0, 2], [1, 2]]);
  near(a.point.x, -3.5);
  near(b.point.x, 0.5);
});

test("a fixed position can come first or last and is never written", () => {
  const wall = Object.freeze(disc(0));
  for (const sign of [-1, 1]) {
    const actor = disc(sign);
    const pair = sign < 0 ? [actor, wall] : [wall, actor];
    assert.equal(separateGroupXZ(pair, {share: a => a === wall ? 0 : 1}), 1);
    assert.equal(actor.x, 2 * sign);
  }
});

test("exact overlap separates along positive X, tiny offsets keep their direction", () => {
  for (const [z, x] of [[0, 1], [1e-20, 0]]) {
    const a = disc(0), b = disc(0, z);
    assert.equal(separateGroupXZ([a, b]), 1);
    near(a.x, -x);
    near(a.z, x - 1);
    near(b.x, x);
    near(b.z, 1 - x);
  }
});

test("later pairs use corrected positions and a dense group settles on repeat passes", () => {
  const group = [disc(0), disc(1), disc(3.25)];
  assert.equal(separateGroupXZ(group), 2);
  assert.deepEqual(group.map(d => d.x), [-0.5, 1.375, 3.375]);
  for (let i = 0; i < 24; i++) separateGroupXZ(group);
  near(group[1].x - group[0].x, 2);
  near(group[2].x - group[1].x, 2);
  near(group.reduce((sum, d) => sum + d.x, 0), 4.25);
});

test("invalid geometry, duplicate positions and invalid callback contracts fail clearly", () => {
  const a = disc(0), b = disc(1);
  assert.throws(() => separateGroupXZ([a, a]), /distinct/);
  assert.throws(() => separateGroupXZ([a, disc(NaN)]), /finite/);
  assert.throws(() => separateGroupXZ([a, disc(0, 0, -1)]), /radius/);
  assert.throws(() => separateGroupXZ([a, b], {position: true}), TypeError);
  for (const weight of [undefined, NaN, -0.1, 1.1, false]) {
    assert.throws(() => separateGroupXZ([a, b], {share: () => weight}), /share/);
  }
  assert.deepEqual([a, b], [disc(0), disc(1)]);
});
