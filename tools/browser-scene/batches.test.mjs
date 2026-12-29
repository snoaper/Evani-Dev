import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import { Matrix4 } from "../../crates/evani-render/web/math.mjs";
import { createInstanceBatches } from "./batches.mjs";

const shift = (x, y = 0, z = 0) => new Matrix4().setPosition(x, y, z);
const single = capacity => createInstanceBatches({ capacity, parts: [{ offset: shift(0) }] });

test("the optional module runs alone without a renderer or a relative import", async () => {
  const code = await readFile(new URL("batches.mjs", import.meta.url), "utf8");
  const api = await import("data:text/javascript," + encodeURIComponent(code));
  assert.deepEqual(Object.keys(api), ["createInstanceBatches"]);
  const empty = api.createInstanceBatches({ capacity: 0, parts: [{ offset: shift(0) }] });
  assert.equal(empty.finish(0).elementCount, 0);
  assert.throws(() => empty.place(0, shift(1)), RangeError);
});

test("each part retains its identity, order, groups and independent transform", () => {
  const groups = Object.freeze([3, 9]);
  const offset = shift(2, 3, 4);
  const parts = Object.freeze([
    Object.freeze({ key: 7, groups, offset }),
    Object.freeze({ key: 7, groups, offset: shift(-3, 4).elements }),
    Object.freeze({ key: 8, offset: new Float64Array(shift(11).elements) }),
  ]);
  const schedule = createInstanceBatches({ capacity: 2, parts });
  offset.setPosition(77, 0, 0);
  // A quarter turn, a non-uniform scale and a translation do not commute.
  const placement = new Matrix4(0,-3,0,10, 2,0,0,-8, 0,0,.5,5, 0,0,0,1);
  schedule.place(0, placement);
  placement.identity();
  const { batches, count, visible, elementCount } = schedule.finish(1);
  assert.equal(count, 1);
  assert.equal(visible, true);
  assert.equal(elementCount, 16);
  assert.equal(batches.length, 3);
  for (const [i, row] of batches.entries()) assert.equal(row.part, parts[i]);
  assert.equal(batches[0].part.groups, groups);
  assert.notEqual(batches[0].matrices.buffer, batches[1].matrices.buffer);
  assert.deepEqual(batches.map(row => [...row.matrices.slice(12, 16)]), [
    [1, -4, 7, 1], [-2, -14, 5, 1], [10, 14, 5, 1],
  ]);
});

test("stream values agree with the engine matrix product across reused placements", () => {
  const parts = [
    { offset: new Matrix4().makeRotationX(1.1).setPosition(.125, 0, -2.8) },
    { offset: new Matrix4().makeRotationY(.6).setPosition(2.4, 7.2, -6.3) },
  ];
  const plan = createInstanceBatches({ capacity: 24, parts });
  const first = plan.finish(0).batches;
  const placement = new Matrix4(), reference = new Matrix4();
  for (let frame = 0; frame < 60; frame++) {
    for (let i = 0; i < plan.capacity; i++) {
      placement.makeRotationZ((frame + i) / 27).setPosition(i + .2, frame / 3, -i);
      plan.place(i, placement.elements);
      for (const { part, matrices } of first) {
        reference.multiplyMatrices(placement, part.offset);
        assert.deepEqual(matrices.subarray(16 * i, 16 * (i + 1)), new Float32Array(reference.elements));
      }
    }
    assert.equal(plan.finish(plan.capacity).batches, first);
  }
});

test("a contiguous prefix may shrink, hide and return without a stale upload range", () => {
  const schedule = single(3);
  schedule.place(2, shift(11));
  assert.throws(() => schedule.finish(3), /index 0/);
  schedule.place(0, shift(4));
  assert.throws(() => schedule.finish(2), /index 1/);
  schedule.place(1, new Float32Array(shift(8).elements));
  schedule.place(1, shift(6));
  for (const n of [3, 1, 0, 2, 3]) {
    const { batches, count, visible, elementCount } = schedule.finish(n);
    assert.equal(count, n);
    assert.equal(visible, n !== 0);
    assert.equal(elementCount, 16 * n);
    const sent = batches[0].matrices.slice(0, elementCount);
    assert.equal(sent.length, 16 * n);
    assert.deepEqual([...sent.filter((_, i) => i % 16 === 12)], [4, 6, 11].slice(0, n));
  }
});

test("zero scale remains valid and a later overflow leaves all parts untouched", () => {
  const plan = createInstanceBatches({
    capacity: 1, parts: [{ offset: shift(0) }, { offset: shift(1e20) }],
  });
  const collapsed = new Matrix4(0,0,0,5, 0,0,0,4, 0,0,0,3, 0,0,0,1);
  plan.place(0, collapsed);
  const { batches } = plan.finish(1);
  const huge = new Matrix4();
  huge.elements[0] = 1e20;
  assert.throws(() => plan.place(0, huge), /float32/);
  for (const row of batches) assert.deepEqual([...row.matrices], collapsed.elements);
});

test("bad matrices, holes and invalid ranges cannot publish a partial draw", () => {
  for (const n of [undefined, -1, .5, NaN, Infinity, 2 ** 32]) assert.throws(() => single(n), RangeError);
  for (const parts of [null, [], [{}], Array(1), [{ offset: [] }]]) {
    assert.throws(() => createInstanceBatches({ capacity: 1, parts }), TypeError);
  }
  const plan = single(2);
  for (const n of [-1, .25, NaN, Infinity, "1", 3]) {
    assert.throws(() => plan.place(n, shift(1)), RangeError);
    assert.throws(() => plan.finish(n), RangeError);
  }
  assert.throws(() => plan.place(2, shift(1)), RangeError);
  assert.throws(() => plan.place(0, new Float32Array(15)), TypeError);
  for (const x of [Infinity, NaN, "2"]) {
    const bad = shift(0);
    bad.elements[11] = x;
    assert.throws(() => plan.place(0, bad), RangeError);
    assert.throws(() => createInstanceBatches({ capacity: 1, parts: [{ offset: bad }] }), RangeError);
  }
  assert.throws(() => plan.finish(1), /index 0/);
});

test("disposal is local and idempotent, with no callbacks into shared resources", () => {
  const part = Object.freeze({ offset: shift(1), dispose() { assert.fail("host object disposed"); } });
  const a = createInstanceBatches({ capacity: 1, parts: [part] });
  const b = createInstanceBatches({ capacity: 1, parts: [part] });
  a.place(0, shift(10));
  b.place(0, shift(20));
  a.dispose();
  a.dispose();
  assert.throws(() => a.place(0, shift(2)), /disposed/);
  assert.throws(() => a.finish(0), /disposed/);
  assert.equal(b.finish(1).batches[0].matrices[12], 21);
});
