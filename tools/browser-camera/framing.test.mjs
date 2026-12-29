import test from "node:test";
import assert from "node:assert/strict";
import { surface, lensSlope, oceanRange, intersection, createOpticsMath, frameSubjects } from "./framing.mjs";

function close(actual, expected, tolerance = 1e-11) {
  assert.ok(Math.abs(actual - expected) < tolerance, actual + " vs " + expected);
}

test("the lens normal is the derivative of the two moving waves", () => {
  const out = {};
  close(surface(0, 0, 0), .065);
  close(surface(18.4, -6, 9), -.07504016992897979);
  close(surface(-52, 78, 12.4), .19344944147072596);
  const h = 1e-5;
  for (const [x, z, t] of [[0, 0, 0], [18.4, -6, 9], [-52, 78, 12.4]]) {
    assert.equal(lensSlope(x, z, t, out), out);
    assert.equal(out.y, .68);
    const dx = (surface(x + h, z, t) - surface(x - h, z, t)) / (2 * h);
    const dz = (surface(x, z + h, t) - surface(x, z - h, t)) / (2 * h);
    close(out.x, -out.y * dx, 1e-9);
    close(out.z, -out.y * dz, 1e-9);
  }
});

test("the visibility range spans the crossing and respects clearance", () => {
  assert.deepEqual(oceanRange(4, -36), { air: 1, depth: 0, near: 6, far: 250 });
  assert.deepEqual(oceanRange(0, -10, 0), { air: .5, depth: 0, near: 6, far: 147.5 });
  assert.deepEqual(oceanRange(-26, -36), { air: 0, depth: 1, near: 6, far: 24 });
  assert.deepEqual(oceanRange(-26, -36, 20), { air: 0, depth: 1, near: 20, far: 30 });
});

test("the projection handles both sides, grazing rays and the crossing", () => {
  const out = {};
  assert.equal(intersection({ x: .6, y: -.8, z: 0 }, { x: 2, y: 3.3, z: 9 }, 3.2, 12, out), out);
  close(out.x, 4.394586838787266);
  close(out.z, 9);
  close(intersection({ x: 0, y: .6, z: -.8 }, { x: 0, y: -7, z: 0 }, -7, 0).z, -9.109166957159934);
  close(intersection({ x: 1, y: 0, z: 0 }, { x: 3, y: -30, z: 2 }, -30, 1).x, 343);
  close(intersection({ x: .6, y: -.8, z: 0 }, { x: 0, y: 0, z: 0 }, 0, 8).x, .6 * .29 / .8);
});

// Evaluate the same vector expressions on numbers, without a graphics dependency.
class Scalar extends Number {
  add(n) { return new Scalar(+this + +n); }
  sub(n) { return new Scalar(this - n); }
  mul(n) { return new Scalar(this * n); }
  div(n) { return new Scalar(this / n); }
  sign() { return new Scalar(Math.sign(this)); }
}
function vec2(x, y) {
  return {
    x: new Scalar(x), y: new Scalar(y),
    add(v) { return vec2(+x + +v.x, +y + +v.y); },
    mul(n) { return vec2(x * n, y * n); },
  };
}
const vector = v => ({ y: new Scalar(v.y), xz: vec2(v.x, v.z) });
const wrap = f => (...args) => new Scalar(f(...args));
const expressions = createOpticsMath({
  Fn: f => (...args) => f(args), vec2, dot: wrap((a, b) => a.x * b.x + a.y * b.y),
  abs: wrap(Math.abs), sin: wrap(Math.sin), cos: wrap(Math.cos), min: wrap(Math.min), max: wrap(Math.max),
  smoothstep: wrap((a, b, x) => {
    const u = Math.min(1, Math.max(0, (x - a) / (b - a)));
    return u ** 2 * (3 - 2 * u);
  }),
});

test("the analytic ray and host vector expressions agree through both correction ramps", () => {
  for (const height of [-45, -4, -.55, 0, .22, .78, 24]) {
    for (const y of [-1, -.22, -.14, -.055, 0, .013, .085, .12, .6, 1]) {
      const d = Math.sqrt(1 - y * y);
      const ray = { x: d * .8, y, z: d * .6 };
      const eye = { x: 2.8, y: height - .04, z: -8.2 };
      const t = new Scalar(10.5 + y);
      const sample = expressions.intersection(vector(ray), vector(eye), new Scalar(height), t);
      const ref = intersection(ray, eye, height, t);
      close(+sample.x, ref.x);
      close(+sample.y, ref.z);
      close(+expressions.tide(vec2(eye.x, eye.z), t), surface(eye.x, eye.z, t));
    }
  }
});

const origin = { x: 0, y: 0, z: 0 };
const camera = { eye: { x: 0, y: 0, z: 5 }, target: origin, fovYDeg: 90, aspect: 2 };

test("the original shot stays put when the pair fits", () => {
  const pair = [{ ...origin, x: -6 }, { ...origin, x: 6 }];
  assert.deepEqual(frameSubjects(pair, camera), { eye: camera.eye, pullback: 0 });
  assert.deepEqual(frameSubjects([], camera), { eye: camera.eye, pullback: 0 });
  const phone = { ...camera, aspect: .5, fill: .8 };
  const adjusted = frameSubjects(pair, phone);
  close(adjusted.eye.z, 15);
  close(adjusted.pullback, 10);
  assert.equal(camera.eye.z, 5);
  close(frameSubjects(pair.reverse(), phone).eye.z, 15);
  close(frameSubjects(pair, { ...phone, eye: adjusted.eye }).pullback, 0);
});

test("near depth, side tangency and vertical tangency include the whole sphere", () => {
  const front = { x: 0, y: 0, z: 6, radius: .5 };
  close(frameSubjects([front], { ...camera, near: 2 }).eye.z, 8.5);
  const right = { x: 12, y: 0, z: 1, radius: 2 };
  close(frameSubjects([right], camera).eye.z, 1 + 6 + Math.sqrt(5));
  const top = { x: 0, y: 8, z: 2, radius: 1 };
  close(frameSubjects([right, front, top], camera).eye.z, 2 + 8 + Math.SQRT2);
});

test("a rotated, rolled camera only retreats along its own axis", () => {
  const pose = { ...camera, eye: { x: 5, y: 2, z: 3 }, target: { x: 4, y: 2, z: 3 }, up: { x: 0, y: 0, z: 2 } };
  const result = frameSubjects([{ x: 4, y: 2, z: -7 }], pose);
  close(result.eye.x, 14);
  close(result.eye.y, 2);
  close(result.eye.z, 3);
});

test("invalid views and bounds fail before they enter camera state", () => {
  for (const invalid of [{ eye: origin }, { up: camera.eye }, { near: 0 }, { fovYDeg: 180 },
    { aspect: 0 }, { aspect: Infinity }, { fill: 1.1 }, { fill: NaN }]) {
    assert.throws(() => frameSubjects([origin], { ...camera, ...invalid }), RangeError);
  }
  for (const bad of [{ ...origin, x: NaN }, { ...origin, radius: -1 }, null]) {
    assert.throws(() => frameSubjects([bad], camera), RangeError);
  }
});
