import test from "node:test";
import assert from "node:assert/strict";
import { createControls } from "./controls.mjs";

const pad = (buttons = [], x = 0, y = 0) => ({
  id: "test", mapping: "standard", connected: true,
  buttons: Array.from({ length: 18 }, (_, i) => ({ pressed: buttons.includes(i) })),
  axes: [x, y],
});
const edges = frame => frame.edges.map(e => (e.down ? "+" : "-") + e.action);
const axes = frame => [frame.x, frame.y];

function neutral(frame) {
  assert.deepEqual(axes(frame), [0, 0]);
  assert.deepEqual(edges(frame), []);
  assert.equal(frame.held.size + frame.pressed.size + frame.released.size, 0);
}

test("two taps fit between simulation ticks, render checks do not eat them", () => {
  const c = createControls();
  for (let i = 0; i < 2; i++) {
    c.key("Space", true);
    c.key("Space", false);
  }
  const expected = ["+jump", "-jump", "+jump", "-jump"];
  assert.deepEqual(edges(c.peek()), expected);
  assert.deepEqual(edges(c.peek()), expected);
  const f = c.update();
  assert.deepEqual(edges(f), expected);
  assert.equal(f.held.size, 0);
  assert.ok(f.pressed.has("jump") && f.released.has("jump"));
  neutral(c.update());
  neutral(c.update());
});

test("repeats and aliases never retrigger the first hold", () => {
  const c = createControls();
  assert.equal(c.key("KeyQ", true), false);
  c.key("Space", true, true);
  neutral(c.update());
  c.key("Space", true);
  c.key("Space", true);
  c.touch(0, { buttons: ["jump"] });
  c.key("KeyJ", true);
  assert.deepEqual(edges(c.update()), ["+jump"]);
  c.key("Space", true, true);
  c.key("Space", false);
  c.touch(0, null);
  assert.deepEqual(edges(c.update()), []);
  assert.ok(c.peek().held.has("jump"));
  c.key("KeyJ", false);
  assert.deepEqual(edges(c.update()), ["-jump"]);
});

test("digital axes, opposite keys, strongest analog per axis and hard dead zone", () => {
  const c = createControls();
  c.pad(0, pad());
  c.pad(0, pad([], 0.149, -0.15));
  assert.deepEqual(axes(c.peek()), [0, -0.15]);
  c.touch(1, { x: 0.45, y: 0.1 });
  c.key("KeyA", true);
  assert.deepEqual(axes(c.update()), [-1, -0.15]);
  c.key("ArrowRight", true);
  assert.deepEqual(axes(c.update()), [0.45, -0.15]);
  c.pad(0, pad([13], -0.8, -0.3));
  assert.deepEqual(axes(c.update()), [-0.8, 1]);
  c.pad(0, pad([], NaN, -Infinity));
  c.touch(1, { x: 1.3, y: -5 });
  assert.deepEqual(axes(c.peek()), [1, -1]);
  c.touch(1, null);
  assert.deepEqual(axes(c.peek()), [0, 0]);
});

test("the standard D-pad and keyboard directions share logical edges", () => {
  const c = createControls();
  c.pad(0, pad());
  c.pad(0, pad([12, 14]));
  assert.deepEqual(axes(c.update()), [-1, -1]);
  c.key("KeyW", true);
  c.pad(0, pad([15]));
  assert.deepEqual(edges(c.update()), ["-left", "+right"]);
  assert.deepEqual(axes(c.peek()), [1, -1]);
  c.key("KeyW", false);
  c.pad(0, pad([13, 14]));
  assert.deepEqual(axes(c.update()), [-1, 1]);
});

test("touch slide, multi-touch, ordinary quick release and cancellation", () => {
  const c = createControls();
  c.touch(31, { x: -0.7, y: 0.2 });
  c.touch(32, { buttons: ["jump"] });
  c.touch(32, null);
  // A browser can reuse the same pointer ID for a separate gesture.
  c.touch(32, { buttons: ["jump"] });
  c.cancelTouch(32);
  assert.deepEqual(edges(c.update()), ["+jump", "-jump"]);
  assert.deepEqual(axes(c.peek()), [-0.7, 0.2]);
  c.touch(31, { x: 0.8, buttons: ["jump", "dash"] });
  c.touch(33, { buttons: ["dash"] });
  c.cancelTouch(31);
  assert.deepEqual(edges(c.update()), ["+dash"]);
  assert.deepEqual(axes(c.peek()), [0, 0]);
  c.cancelTouch(33);
  neutral(c.update());
});

test("controller disconnect drops queued presses and release-to-fire gestures", () => {
  const c = createControls();
  c.pad(0, pad());
  c.pad(0, pad([0], 1));
  c.pad(0, pad());
  c.key("Space", true);
  c.key("Space", false);
  c.pad(0, null);
  assert.deepEqual(edges(c.update()), ["+jump", "-jump"]);
  c.pad(0, pad());
  c.pad(0, pad([0], 1));
  assert.ok(c.update().held.has("jump"));
  c.pad(0, pad());
  c.disconnect(0);
  neutral(c.update());
});

test("removing one source preserves prior holds and pending taps from others", () => {
  const c = createControls();
  c.pad(0, pad());
  c.pad(1, pad());
  c.pad(0, pad([0, 9], 0.9));
  c.pad(1, pad([0], -0.3));
  c.update();
  c.pad(0, pad());
  c.touch(0, { buttons: ["pause"] });
  c.key("KeyM", true);
  c.pad(0, pad([8]));
  c.key("KeyM", false);
  c.pad(0, { connected: false });
  assert.deepEqual(edges(c.update()), ["+pause", "+mute", "-mute"]);
  assert.deepEqual(axes(c.peek()), [-0.3, 0]);
  assert.deepEqual([...c.peek().held].sort(), ["jump", "pause"]);
  c.disconnect(1);
  assert.deepEqual(edges(c.update()), []);
  c.touch(0, null);
  assert.deepEqual(edges(c.update()), ["-pause"]);
});

test("connect, swap and reconnect wait for neutral per button and axis", () => {
  const c = createControls();
  c.pad(2, pad([0], -0.9, 0));
  neutral(c.update());
  c.pad(2, pad([0, 9], -0.8, 0.6));
  assert.deepEqual(edges(c.update()), ["+pause"]);
  assert.deepEqual(axes(c.peek()), [0, 0.6]);
  c.pad(2, pad());
  c.pad(2, pad([0], -0.9));
  assert.deepEqual(edges(c.update()), ["-pause", "+jump"]);
  assert.deepEqual(axes(c.peek()), [-0.9, 0]);
  c.pad(2, { ...pad([1]), id: "replacement" });
  neutral(c.update());
  c.pad(2, { ...pad([1]), mapping: "" });
  neutral(c.update());
  c.pad(2, pad([0]));
  neutral(c.update());
  c.pad(2, pad());
  c.pad(2, pad([0]));
  assert.deepEqual(edges(c.update()), ["+jump"]);
});

for (const [reset, restore] of [["blur", "focus"], ["pause", "resume"], ["handoff"]]) {
  test(reset + " requires fresh controls after an interruption", () => {
    const c = createControls();
    c.pad(1, pad());
    const hold = () => {
      c.key("Space", true);
      c.touch(0, { x: 0.8, buttons: ["dash"] });
      c.pad(1, pad([9], 0, 0.9));
    };
    hold();
    c[reset]();
    if (restore) {
      hold();
      neutral(c.update());
      c[restore]();
    }
    hold();
    neutral(c.update());
    c.touch(0, null);
    c.key("Space", false);
    c.pad(1, pad());
    neutral(c.update());
    hold();
    assert.deepEqual(edges(c.update()), ["+jump", "+dash", "+pause"]);
    assert.deepEqual(axes(c.peek()), [0.8, 0.9]);
  });
}

test("focus cannot unpause and resume cannot clear blur", () => {
  const c = createControls();
  for (const [first, last] of [["resume", "focus"], ["focus", "resume"]]) {
    c.pause();
    c.blur();
    c[first]();
    c.key("Space", true);
    c.key("Space", false);
    neutral(c.update());
    c[last]();
    c.key("Space", true);
    c.key("Space", false);
    assert.deepEqual(edges(c.update()), ["+jump", "-jump"]);
  }
});

test("injected stops only, including rejected and throwing callbacks", async () => {
  const calls = [];
  const c = createControls({ stopHaptics(index) {
    calls.push(index);
    if (index === 1) throw Error("unplugged");
    return Promise.reject(Error("unsupported"));
  } });
  const fake = pad();
  Object.defineProperty(fake, "vibrationActuator", {
    get() { assert.fail("input must never inspect actuators"); },
  });
  c.pad(1, fake);
  c.pad(2, fake);
  fake.buttons[0].pressed = true;
  c.pad(1, fake);
  assert.ok(c.update().pressed.has("jump"));
  assert.deepEqual(calls, []);
  c.blur(); c.blur(); c.focus();
  c.pause(); c.pause(); c.resume();
  c.handoff();
  c.disconnect(1); c.disconnect(1); c.pad(2, null);
  await new Promise(resolve => setImmediate(resolve));
  assert.deepEqual(calls, [1, 2, 1, 2, 1, 2, 1, 2]);
});

test("bindings replace defaults, support triggers, aliases and button 17", () => {
  const c = createControls({
    keys: { KeyE: "catch" }, buttons: { 6: "catch", 7: "catch", 17: "map" }, deadzone: 0.2,
  });
  assert.equal(c.key("Space", true), false);
  c.pad(0, pad());
  const p = pad([0], 0.19);
  p.buttons[6] = { value: 0.5 };
  c.pad(0, p);
  assert.deepEqual(edges(c.update()), ["+catch"]);
  assert.deepEqual(axes(c.peek()), [0, 0]);
  p.buttons[6].value = 0.49;
  p.buttons[7] = 1;
  p.buttons[17] = true;
  c.pad(0, p);
  assert.deepEqual(edges(c.update()), ["+map"]);
  c.key("KeyE", true);
  c.disconnect(0);
  assert.ok(c.update().held.has("catch"));
});

test("steady fixed steps reuse the frame and edge buffer", () => {
  const c = createControls();
  const p = pad();
  c.pad(0, p);
  p.buttons[0].pressed = true;
  p.axes[0] = 0.8;
  c.pad(0, p);
  const first = c.update();
  const { held, pressed, released, edges: buffer } = first;
  for (let i = 0; i < 10000; i++) {
    c.pad(0, p);
    const f = c.update();
    assert.ok(f === first && f.held === held && f.pressed === pressed && f.released === released);
    assert.ok(f.edges === buffer && !buffer.length && f.x === 0.8 && held.has("jump"));
  }
});

test("configuration rejects malformed bindings and dead zones", () => {
  for (const deadzone of [1, -1, NaN, Infinity]) {
    assert.throws(() => createControls({ deadzone }), RangeError);
  }
  assert.throws(() => createControls({ keys: { KeyY: "" } }), TypeError);
  assert.throws(() => createControls({ buttons: { 18: "jump" } }), TypeError);
});
