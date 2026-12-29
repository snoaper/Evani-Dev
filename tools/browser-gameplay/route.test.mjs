import assert from "node:assert/strict";
import { test } from "node:test";
import { createRoute, sampleBranch } from "./route.mjs";

function close(actual, expected, tolerance = 1e-10) {
  assert.ok(Math.abs(actual - expected) <= tolerance, actual + " differs from " + expected);
}
function pose(sample, expected, tolerance) {
  const { x, y, z, yaw, pitch } = sample;
  [x, y, z, yaw, pitch].forEach((value, i) => close(value, expected[i], tolerance));
}

// Reference poses for both distance conventions and multiple padding settings.
test("downhill trail preserves the lead-in, first bend, lip, drop and camera run-out", () => {
  const { center } = createRoute({
    length: 684,
    curve: d => ({
      turn: d > 52 && d < 92 ? .016 : d > 104 && d < 142 ? -.016 :
        d > 226 && d < 268 ? .013 : d > 276 && d < 312 ? -.013 :
        d > 416 && d < 454 ? .012 : d > 496 && d < 544 ? .008 : 0,
      drop: d > 155 && d < 164 ? -.2 : d >= 164 && d < 194 ? .42 :
        d > 212 && d < 372 ? .16 : d > 490 ? .1 : .02,
    }),
  });
  pose(center(-102.35, .625), [-.625, 0, -48, 0, 0]);
  pose(center(52.5, -2.3), [2.295927242810612, -1.0497900629790067, 52.50788695596862, -.008, .019997333973150535]);
  pose(center(159.125, 2.2), [-34.6104033090931, -2.2904011284930195, 151.21203160246475, -.032, -.19739555984988078]);
  pose(center(177.625, 3.25), [-36.214725830985415, -6.610377569032499, 168.51189580060174, -.032, .3976279915221293]);
  pose(center(984.32, -1.15), [-384.06624108098214, -76.17346287027615, 676.9685014600403, -.95, .09966865249116204]);
});

test("two routes use wider padding and different turn fields", () => {
  const fox = createRoute({ length: 200, before: 60, after: 170,
    curve: d => ({ turn: d > 14 && d < 170 ? .016 * Math.sin(d * .055) : 0 }) });
  const elephant = createRoute({ length: 500, before: 60, after: 170,
    curve: d => ({ turn: d > 20 && d < 470 ? .011 * Math.sin(d * .035) +
      (d > 338 ? .007 * Math.sin(d * .09) : 0) : 0 }) });
  pose(fox.center(140.375, -2.75), [-21.45417054601947, 0, 135.9528684730579, -.17020166212073498, 0]);
  pose(fox.center(421), [-130.6009391469179, 0, 338.55103425147087, -.49900575873237624, 0]);
  pose(elephant.center(362.2, 2.9), [-86.5243363656157, 0, 343.4787983532354, .059124501575442585, 0]);
  pose(elephant.center(522.25, -1.95), [-145.44970136099042, 0, 487.8070272870843, -.5230223704436887, 0]);
});

test("one curve evaluation per metre, no shared state or calls while sampling", () => {
  const stations = [];
  const route = createRoute({ length: 2.5, before: 0, after: 0,
    curve: d => { stations.push(d); return { drop: .75 }; } });
  assert.equal(route.length, 2.5);
  const p = route.center(1);
  p.y = 42;
  pose(route.center(-2), [0, 0, 0, 0, 0]);
  pose(route.center(1), [0, -.6, .8, 0, Math.atan(.75)]);
  pose(route.center(100), [0, -1.5, 2, 0, Math.atan(.75)]);
  pose(createRoute({ length: 1, after: 0 }).center(1), [0, 0, 1, 0, 0]);
  assert.deepEqual(stations, [.5, 1.5, 2.5]);
});

test("reversing world direction preserves grade, turn and traveller-relative right", () => {
  const options = { length: 30, curve: () => ({ turn: .2, drop: -.75 }) };
  const a = createRoute(options), b = createRoute({ ...options, direction: -1 });
  pose(b.center(-2, 3), [3, 0, 2, Math.PI, 0]);
  for (const d of [0, 1, 3.25, 19.5, 29.375]) {
    const p = a.center(d, 2), q = b.center(d, 2), c = b.center(d);
    pose(q, [-p.x, p.y, -p.z, p.yaw + Math.PI, p.pitch]);
    close(q.x - c.x, -2 * Math.cos(q.yaw));
    close(q.z - c.z, 2 * Math.sin(q.yaw));
    close(q.yaw, Math.PI - .2 * d);
  }
});

test("flight fork offsets agree at both joins, both sides and between markers", () => {
  const fork = { split: 192, end: 212, span: 13 };
  for (const d of [-1, 192, 212, 222]) assert.deepEqual(sampleBranch(d, fork), { offset: 0, change: 0 });
  assert.deepEqual(sampleBranch(202, fork), { offset: 13, change: 0 });
  assert.deepEqual(sampleBranch(197, fork), { offset: 5.484375, change: 2.19375 });
  assert.deepEqual(sampleBranch(207, fork, -1), { offset: -5.484375, change: 2.19375 });
  assert.deepEqual(sampleBranch(198, fork, 0), { offset: 0, change: 0 });
  const h = .00001;
  for (const d of [192, 196, 202, 208, 212]) {
    const slope = (sampleBranch(d + h, fork).offset - sampleBranch(d - h, fork).offset) / (2 * h);
    close(sampleBranch(d, fork).change, slope, 1e-8);
  }
});

test("the branch rotates local side offsets and rejoins the same path without a seam", () => {
  const branch = { split: 10, end: 30, span: 4, rise: 2 };
  const route = createRoute({ length: 40, branch });
  branch.span = 100;
  pose(route.center(20, 1, 1), [-5, 2, 20, 0, 0]);
  pose(route.center(20, 1, -1), [3, -2, 20, 0, 0]);
  pose(route.center(20, 1), [-1, 0, 20, 0, 0]);
  const p = route.center(15, 0, 1), q = route.center(15, 2, 1);
  const h = .0001, a = route.center(15 - h, 0, 1), b = route.center(15 + h, 0, 1);
  close(p.yaw, Math.atan2(b.x - a.x, b.z - a.z), 1e-8);
  close(p.pitch, Math.atan2(a.y - b.y, Math.hypot(b.x - a.x, b.z - a.z)), 1e-8);
  close(q.x - p.x, -2 * Math.cos(p.yaw));
  close(q.z - p.z, 2 * Math.sin(p.yaw));
  assert.equal(q.y, p.y);
});

test("a bend or grade at either fork join keeps the same position and facing", () => {
  const branch = { split: 4.25, end: 15.75, span: 1.8, rise: -.55 };
  const curve = d => ({ turn: d < 10 ? .05 : -.015, drop: .2 });
  const base = createRoute({ length: 20, curve });
  const path = createRoute({ length: 20, curve, branch });
  for (const choice of [-1, 1]) {
    for (const d of [0, branch.split, branch.end, 18]) {
      assert.deepEqual(path.center(d, 1.3, choice), base.center(d, 1.3));
    }
    for (const d of [branch.split, 10, branch.end]) {
      const a = path.center(d - 1e-7, 1.3, choice), b = path.center(d + 1e-7, 1.3, choice);
      pose(a, [b.x, b.y, b.z, b.yaw, b.pitch], 1e-6);
    }
  }
});

test("bad measurements and folded offsets fail before returning an unusable pose", () => {
  for (const options of [{}, { length: 0 }, { length: Infinity }, { length: 2e9 },
    { length: 4, direction: 0 }, { length: 4, before: -.5 }, { length: 4, after: NaN },
    { length: 4, curve: () => ({ turn: Infinity }) }, { length: 4, curve: () => ({ drop: NaN }) },
    { length: 4, branch: { split: 2, end: 6, span: 1 } }]) {
    assert.throws(() => createRoute(options), RangeError);
  }
  assert.throws(() => createRoute({ length: 1, curve: () => null }), TypeError);
  assert.throws(() => sampleBranch(5, { split: 4, end: 4, span: 1 }), RangeError);
  const { center } = createRoute({ length: 10, curve: () => ({ turn: .5 }),
    branch: { split: 1, end: 9, span: 3 } });
  for (const args of [[NaN], [1, Infinity], [2, 0, NaN], [5, 0, 1]]) {
    assert.throws(() => center(...args), RangeError);
  }
  assert.ok(Number.isFinite(center(5).x));
});

test("planar sampling measures horizontal metres and applies signed height separately", () => {
  const path = createRoute({ length: 382, before: 60, after: 150, direction: -1,
    curve: d => ({ turn: .012 * Math.sin(d * .03), rise: d < 268 ? -.17 - .05 * Math.sin(d * .06) : 0 }) });
  // Original game offsets face -Z at yaw zero and have uphill-positive pitch.
  const p = path.center(130.375, -2.5);
  pose({ ...p, yaw: p.yaw - Math.PI, pitch: -p.pitch },
    [54.92853699015995, -22.970983359374856, -112.77594306062461, -.687255213209945, -.21644010599909225]);
  const mixed = createRoute({ length: 2, after: 0, curve: d => d < 1 ? { rise: .75 } : { drop: .75 } });
  pose(mixed.center(1), [0, .75, 1, 0, -Math.atan(.75)]);
  pose(mixed.center(2), [0, .15, 1.8, 0, Math.atan(.75)]);
});

test("fork slopes on a planar hill agree with the path on both sides", () => {
  const { center } = createRoute({ length: 40, curve: () => ({ rise: .75 }),
    branch: { split: 10, end: 30, span: 4, rise: 2 } });
  const h = .0001;
  for (const choice of [1, -1]) {
    for (const d of [10, 15, 20, 25, 30]) {
      const p = center(d, 0, choice), a = center(d - h, 0, choice), b = center(d + h, 0, choice);
      close(p.yaw, Math.atan2(b.x - a.x, b.z - a.z), 1e-8);
      close(p.pitch, Math.atan2(a.y - b.y, Math.hypot(b.x - a.x, b.z - a.z)), 1e-8);
    }
  }
});

test("rise must be finite and cannot be combined with drop in a segment", () => {
  for (const segment of [{ rise: 0, drop: 0 }, { rise: -.25, drop: .25 }]) {
    assert.throws(() => createRoute({ length: 1, curve: () => segment }), /both rise and drop/);
  }
  for (const rise of [null, NaN, Infinity, "0", Number.MAX_VALUE]) {
    assert.throws(() => createRoute({ length: 2, curve: () => ({ rise }) }), RangeError);
  }
});
