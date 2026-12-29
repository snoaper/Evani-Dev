import test from "node:test";
import assert from "node:assert/strict";
import { createControls } from "./controls.mjs";
import { createMenuNavigation, menuLabels, nextMenuIndex } from "./menu.mjs";

const item = (x, y, width = 90, height = 40) => ({ x, y, width, height });
const idle = { x: 0, y: 0, confirm: false, back: false, pause: false };
const right = { ...idle, x: 1 };
const active = (...names) => ({ held: new Set(names) });

test("direction finds the next item in a grid with a partial last row", () => {
  const list = [item(0, 0), item(100, 0), item(200, 0), item(0, 50), item(100, 50)];
  assert.equal(nextMenuIndex(list, 0, 1, 0), 1);
  assert.equal(nextMenuIndex(list, 1, -1, 0), 0);
  assert.equal(nextMenuIndex(list, 1, 0, 1), 4);
  assert.equal(nextMenuIndex(list, 2, 0, 1), 4);
  assert.equal(nextMenuIndex(list, 4, 0, -1), 1);
  assert.equal(nextMenuIndex(list, 4, 1, 0), -1);
  assert.equal(nextMenuIndex(list, 0, -1, 0), -1);
});

test("uneven buttons share a row and wide buttons choose a stable tie", () => {
  const boxes = [
    { top: 0, left: 0, right: 200, bottom: 40 },
    { top: 50, left: 0, width: 90, height: 40 },
    item(110, 52, 90, 50),
    item(0, 110, 200),
  ];
  assert.equal(nextMenuIndex(boxes, 1, 1, 0), 2);
  assert.equal(nextMenuIndex(boxes, 1, 0, 1), 3);
  assert.equal(nextMenuIndex(boxes, 2, 0, -1), 0);
  assert.equal(nextMenuIndex(boxes, 0, 0, 1), 1);
  assert.equal(nextMenuIndex([item(0, 0, 200), item(110, 50), item(0, 50)], 0, 0, 1), 1);
});

test("skip hidden, disabled, detached and collapsed buttons without changing indices", () => {
  const boxes = [null, { ...item(0, 0), hidden: true }, item(100, 0),
    { ...item(200, 0), disabled: true }, item(300, 0, 0), item(400, NaN), item(500, 0)];
  assert.equal(nextMenuIndex(boxes, -1, 1, 0), 2);
  assert.equal(nextMenuIndex(boxes, 1, 1, 0), 2);
  assert.equal(nextMenuIndex(boxes, 2, 1, 0), 6);
  assert.equal(nextMenuIndex(boxes, 2, 0, 0), -1);
  assert.equal(nextMenuIndex(boxes, 2, -1, -1), -1);
  assert.equal(nextMenuIndex([], -1, 1, 0), -1);
});

test("a long frame cannot consume the initial delay or create repeat debt", () => {
  const m = createMenuNavigation({ delayMs: 120, repeatMs: 65, maxFrameMs: 40 });
  assert.deepEqual(m.step(5000, right), right);
  assert.deepEqual(m.step(5000, right), idle);
  assert.deepEqual(m.step(40, right), idle);
  assert.deepEqual(m.step(40, right), right);
  assert.deepEqual(m.step(5000, right), idle);
  assert.deepEqual(m.step(24, right), idle);
  assert.deepEqual(m.step(1, right), right);
  assert.deepEqual(m.step(0, right), idle);
});

test("diagonal jitter and dead-zone drift do not rapidly alternate focus", () => {
  const m = createMenuNavigation();
  assert.deepEqual(m.step(16, { x: 0.52 }), idle);
  assert.deepEqual(m.step(16, { x: 0.6 }), right);
  for (const x of [0.48, 0.56, 0.6]) assert.deepEqual(m.step(16, { x, y: 0.59 }), idle);
  assert.deepEqual(m.step(16, { x: 0.6, y: 1 }), { ...idle, y: 1 });
  assert.deepEqual(m.step(16, { x: 0.6, y: -1 }), { ...idle, y: -1 });
  assert.deepEqual(m.step(16, {}), idle);
  assert.deepEqual(m.step(16, { x: 1, y: 1 }), { ...idle, y: 1 });
});

test("confirm, back and pause never repeat and have deterministic priority", () => {
  const m = createMenuNavigation();
  const keys = active("confirm", "pause", "back");
  assert.deepEqual(m.step(1, { ...keys, x: 1 }), { ...idle, pause: true });
  for (let i = 0; i < 100; i++) assert.deepEqual(m.step(500, keys), idle);
  assert.deepEqual(m.step(1), idle);
  assert.deepEqual(m.step(1, active("back", "confirm")), { ...idle, back: true });
  assert.deepEqual(m.step(1, active("confirm")), idle);
  m.step(1);
  assert.deepEqual(m.step(1, active("confirm")), { ...idle, confirm: true });
});

test("reset primes held buttons and sticks with no repeat until release", () => {
  const m = createMenuNavigation();
  const stuck = { x: 1, ...active("jump") };
  m.reset(stuck);
  for (let i = 0; i < 100; i++) assert.deepEqual(m.step(16, stuck), idle);
  assert.deepEqual(m.step(16, { ...stuck, y: -1 }), idle);
  assert.deepEqual(m.step(16, active("jump")), idle);
  assert.deepEqual(m.step(16, stuck), right);
  m.step(1);
  assert.deepEqual(m.step(16, stuck), { ...idle, confirm: true });
});

test("default controls deliver quick taps, held opposites and distinct button edges", () => {
  const input = createControls(), m = createMenuNavigation();
  const read = () => m.step(16, input.update());
  input.key("ArrowRight", true);
  input.key("ArrowRight", false);
  assert.deepEqual(read(), right);
  assert.deepEqual(read(), idle);
  input.key("ArrowLeft", true);
  input.key("ArrowRight", true);
  assert.deepEqual(read(), idle);
  input.handoff();
  input.key("Enter", true);
  input.key("Enter", false);
  assert.deepEqual(read(), { ...idle, confirm: true });
  assert.deepEqual(read(), idle);
  input.touch(5, { buttons: ["back"] });
  assert.deepEqual(read(), { ...idle, back: true });
  input.cancelTouch(5);
  assert.deepEqual(read(), idle);
});

test("standard snapshots use the existing input handoff and do not poll devices", () => {
  const input = createControls(), m = createMenuNavigation();
  const frame = (axes, buttons) => {
    input.pad(0, { axes, buttons, mapping: "standard" });
    return m.step(16, input.update());
  };
  assert.deepEqual(frame([1, 0], [1]), idle);
  assert.deepEqual(frame([0, 0], []), idle);
  assert.deepEqual(frame([1, 0], []), right);
  assert.deepEqual(frame([0, 0], [1]), { ...idle, confirm: true });
  input.handoff();
  assert.deepEqual(frame([0, 0], [1]), idle);
  input.disconnect(0);
  assert.deepEqual(m.step(16, input.update()), idle);
});

test("button names distinguish Xbox Wireless from Sony and provide spoken names", () => {
  for (const id of ["Wireless Controller", "Vendor: 054c", "DualShock 4", "PlayStation", "DualSense"]) {
    assert.deepEqual(menuLabels(id), {
      kind: "ps", confirm: "✕", back: "○", pause: "Options", confirmName: "Cross", backName: "Circle",
    });
  }
  for (const id of [undefined, null, "Xbox Wireless Controller", "Wireless Controller (XInput)", "Vendor: 045e"]) {
    assert.equal(menuLabels(id).kind, "xbox");
    assert.equal(menuLabels(id).confirm, "A");
  }
  assert.equal(menuLabels("Nintendo Switch Pro Controller").confirm, "B");
  assert.equal(menuLabels("Wireless Controller (057e)").back, "A");
});

test("instances are independent and invalid timings fail early", () => {
  assert.throws(() => createMenuNavigation({ threshold: 0.4, release: 0.4 }), RangeError);
  assert.throws(() => createMenuNavigation({ repeatMs: 0 }), RangeError);
  assert.throws(() => createMenuNavigation({ delayMs: NaN }), RangeError);
  assert.throws(() => createMenuNavigation({ maxFrameMs: -1 }), RangeError);
  const a = createMenuNavigation(), b = createMenuNavigation();
  assert.throws(() => a.step(Infinity), RangeError);
  assert.throws(() => a.step(-1), RangeError);
  assert.deepEqual(a.step(1, right), right);
  assert.deepEqual(a.step(1, right), idle);
  assert.deepEqual(b.step(1, right), right);
});

test("a new direction starts immediately after the old axis releases", () => {
  const m = createMenuNavigation();
  assert.deepEqual(m.step(8, active("right")), right);
  assert.deepEqual(m.step(8, { x: -0.4 }), idle);
  assert.deepEqual(m.step(8, active("right")), right);
  assert.deepEqual(m.step(8, active("left")), { ...idle, x: -1 });
  assert.deepEqual(m.step(8, active("left", "right")), idle);
});
