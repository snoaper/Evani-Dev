import assert from "node:assert/strict";
import { test } from "node:test";
import { createGuidance } from "./guidance.mjs";

const enabled = options => createGuidance({ enabled: true, ...options });
const held = { held: true };
const tap = { pressed: true };
const repeated = { held: true, pressed: true };

test("the default and explicitly disabled gates never block or alter the host input", () => {
  for (const guide of [createGuidance(), createGuidance({
    enabled: false, idleAfter: 1, assistAfter: 1, retryDelay: 2, directionPrompts: true,
  })]) {
    const before = guide.snapshot();
    assert.equal(guide.showHint("look", 1), false);
    assert.equal(guide.requestPrompt("start"), false);
    assert.equal(guide.fail(), false);
    const input = Object.freeze({ held: true, x: 1 });
    assert.equal(guide.step(60, input).blocked, false);
    assert.equal(guide.step(60).blocked, false);
    assert.deepEqual(guide.snapshot(), before);
  }
});

test("a menu button held across reset, checkpoints and adjacent prompts needs release", () => {
  const guide = enabled();
  guide.reset(held);
  assert.equal(guide.requestPrompt(0), true);
  for (let i = 0; i < 120; i++) {
    const tick = guide.step(1 / 120, repeated);
    assert.equal(tick.blocked, true);
    assert.equal(tick.answer, null);
  }
  assert.equal(guide.step(1 / 120).blocked, true);
  const first = guide.step(1 / 120, held);
  assert.equal(first.answer, 0);
  assert.equal(first.pressed, false);
  assert.equal(first.blocked, false);
  guide.checkpoint();
  guide.requestPrompt("again");
  assert.equal(guide.step(1 / 120, held).answer, null);
  guide.step(1 / 120);
  assert.equal(guide.step(1 / 120, tap).answer, "again");
  guide.requestPrompt("next");
  assert.equal(guide.step(1 / 120, tap).answer, null);
  assert.equal(guide.step(1 / 120, held).answer, null);
  guide.step(1 / 120);
  assert.equal(guide.step(1 / 120, held).answer, "next");
});

test("an explicit false edge suppresses a held entry even before the first tick", () => {
  const guide = enabled();
  guide.requestPrompt("first");
  assert.equal(guide.step(0.1, { held: true, pressed: false }).answer, null);
  guide.reset();
  guide.requestPrompt("again");
  assert.equal(guide.step(0.1, repeated).answer, null);
  guide.step(0.1);
  assert.equal(guide.step(0.1, held).answer, "again");
});

test("ordinary input only reports a fresh button once, including a tap between frames", () => {
  const guide = enabled();
  const ticks = [tap, repeated, held, {}, held, {}, tap].map(input => guide.step(1 / 120, input));
  assert.deepEqual(ticks.map(t => t.pressed), [true, false, false, false, true, false, true]);
  assert.equal(ticks.some(t => t.blocked), false);
  assert.equal(guide.step(1e6).idle, false);
});

test("a paused frame spends no time or input and sync absorbs a held resume button", () => {
  const guide = enabled();
  guide.showHint("jump", 3);
  guide.requestPrompt("jump");
  const before = guide.snapshot();
  assert.equal(guide.step(0, tap).answer, null);
  assert.deepEqual(guide.snapshot(), before);
  guide.sync(held);
  assert.equal(guide.step(1, held).answer, null);
  guide.step(1);
  assert.equal(guide.step(1, tap).answer, "jump");
  assert.equal(guide.snapshot().hintLeft, 3);
});

test("a parked button and stick time out, and neutral or jitter cannot wake the player", () => {
  const guide = enabled({ idleAfter: 2 });
  const input = { held: true, x: 0.75, y: 0.08 };
  assert.equal(guide.step(0.5, input).active, true);
  for (let i = 0; i < 3; i++) assert.equal(guide.step(0.5, input).idle, false);
  assert.equal(guide.step(0.5, { ...input, x: 0.74 }).idle, true);
  assert.equal(guide.step(5, input).blocked, true);
  assert.equal(guide.step(5).blocked, true);
  assert.equal(guide.step(5, { x: 0.08, y: 0.05 }).blocked, true);
  const wake = guide.step(0.01, { x: -0.7 });
  assert.equal(wake.resumed, true);
  assert.equal(wake.blocked, false);
  assert.equal(guide.step(0.01, { x: -0.7 }).resumed, false);
  guide.step(2);
  const button = guide.step(1, held);
  assert.equal(button.resumed, true);
  assert.equal(button.pressed, false);
});

test("meaningful steering keeps play awake without counting as a button press", () => {
  const guide = enabled({ moveThreshold: 0.25, idleAfter: 1 });
  assert.equal(guide.step(0.1, { x: 0.3 }).active, true);
  assert.equal(guide.step(0.3, { x: 0.4 }).active, false);
  assert.equal(guide.step(0.3, { x: 0.5 }).active, false);
  assert.equal(guide.step(0.3, { x: 0.6 }).active, true);
  assert.equal(guide.step(0.4, { x: 0.62 }).idle, false);
  guide.requestPrompt("land");
  assert.equal(guide.step(1, { x: -1 }).blocked, true);
  assert.equal(guide.step(1, { x: 0, y: 1 }).blocked, true);
  assert.equal(guide.step(1, tap).answer, "land");
});

test("direction prompts are opt-in and must rearm near neutral", () => {
  const guide = enabled({ directionPrompts: true, moveThreshold: 0.4 });
  guide.reset({ x: -1 });
  guide.requestPrompt("left");
  for (const x of [-1, 1, 0.32, 0.43]) assert.equal(guide.step(1, { x }).blocked, true);
  guide.step(1, { x: 0.19 });
  assert.equal(guide.step(1, { x: -0.41 }).answer, "left");
  guide.requestPrompt("right");
  assert.equal(guide.step(1, { x: 1 }).answer, null);
  guide.step(1);
  assert.equal(guide.step(1, { x: 0.3, y: 0.3 }).answer, "right");
});

test("hint expiry uses play time, ignores repeated presentation and protects replacements", () => {
  const guide = enabled();
  assert.equal(guide.showHint(0, 1), true);
  guide.step(0.5);
  assert.equal(guide.showHint(0, 1), false);
  assert.equal(guide.snapshot().hintLeft, 0.5);
  assert.equal(guide.showHint("new", 1), true);
  assert.equal(guide.clearHint(0), false);
  for (let i = 0; i < 119; i++) assert.equal(guide.step(1 / 120).hint, "new");
  assert.equal(guide.step(1 / 120).hint, null);
  assert.equal(guide.snapshot().hintLeft, 0);
  guide.showHint("done", 7);
  assert.equal(guide.clearHint("done"), true);
  assert.equal(guide.clearHint(), false);
});

test("a prompt or idle wait preserves the remaining hint and consumes one answer", () => {
  const guide = enabled({ idleAfter: 2 });
  guide.showHint("move", 4);
  assert.equal(guide.step(30).hintLeft, 2);
  assert.equal(guide.step(10).hintLeft, 2);
  guide.requestPrompt("walk");
  assert.equal(guide.requestPrompt("walk"), false);
  assert.equal(guide.requestPrompt("turn"), true);
  assert.equal(guide.clearPrompt("walk"), false);
  assert.equal(guide.step(10).hintLeft, 2);
  const answer = guide.step(1, tap);
  assert.equal(answer.answer, "turn");
  assert.equal(answer.resumed, false);
  assert.equal(answer.hintLeft, 2);
  assert.equal(guide.step(2).hint, null);
  guide.requestPrompt("optional");
  assert.equal(guide.clearPrompt(), true);
  assert.equal(guide.snapshot().blocked, false);
});

test("one delayed retry per failure, with no carried action or stale prompt", () => {
  const guide = enabled({ retryDelay: 1.25, idleAfter: 0.5, assistAfter: 1 });
  guide.requestPrompt("jump");
  guide.showHint("jump", 3);
  assert.equal(guide.fail(), true);
  assert.equal(guide.fail(), false);
  assert.equal(guide.requestPrompt("old"), false);
  assert.equal(guide.showHint("old", 5), false);
  for (let i = 0; i < 149; i++) {
    const t = guide.step(1 / 120, held);
    assert.ok(t.blocked && t.retrying && !t.retry && !t.idle);
    assert.equal(t.hint, null);
    assert.equal(t.prompt, null);
  }
  const retry = guide.step(1 / 120, held);
  assert.ok(retry.retry && retry.blocked && !retry.retrying && !retry.active);
  assert.equal(retry.retryLeft, 0);
  assert.equal(guide.snapshot().blocked, false);
  guide.requestPrompt("again");
  assert.equal(guide.step(1, held).answer, null);
  guide.step(1);
  assert.equal(guide.step(1, held).answer, "again");
  assert.equal(guide.step(1).retry, false);
});

test("assist threshold counts engaged, eligible attempts and resets at a checkpoint", () => {
  const guide = enabled({ assistAfter: 2 });
  const restart = (input, eligible = true) => {
    guide.step(1 / 60, input);
    guide.fail({ eligible });
    assert.equal(guide.step(0).retry, false);
    const retry = guide.step(1 / 60, input);
    assert.equal(retry.retry, true);
    return retry;
  };
  assert.equal(restart({}).attempts, 0);
  assert.equal(restart(held).attempts, 1);
  assert.equal(restart(held).attempts, 1);
  guide.step(1 / 60);
  assert.equal(restart(tap, false).attempts, 1);
  const helped = restart({ x: 1 });
  assert.equal(helped.failures, 5);
  assert.equal(helped.attempts, 2);
  assert.equal(helped.assisted, true);
  guide.checkpoint();
  assert.equal(guide.snapshot().assisted, false);
  assert.equal(guide.snapshot().failures, 0);
  assert.equal(restart({ x: 1 }).attempts, 0);
});

test("reset and checkpoint cancel recovery, reset independent instances and preserve isolation", () => {
  const guide = enabled({ retryDelay: 2 }), other = enabled({ retryDelay: 2 });
  guide.step(1, held);
  guide.fail();
  const copy = guide.snapshot();
  copy.retrying = false;
  assert.equal(guide.snapshot().retrying, true);
  assert.equal(other.snapshot().retrying, false);
  guide.checkpoint();
  assert.equal(guide.step(4, held).pressed, false);
  assert.equal(guide.step(4).retry, false);
  guide.fail();
  guide.reset(held);
  assert.deepEqual(guide.snapshot(), other.snapshot());
  assert.equal(guide.step(1, held).pressed, false);
});

test("invalid configuration and samples fail without poisoning running timers", () => {
  for (const bad of [{ enabled: 1 }, { directionPrompts: "yes" }, { idleAfter: -1 },
    { retryDelay: Infinity }, { assistAfter: 0.5 }, { moveThreshold: 0 }, { moveThreshold: 2 }]) {
    assert.throws(() => createGuidance(bad));
  }
  const guide = enabled();
  guide.showHint("valid", 3);
  const unchanged = guide.snapshot();
  for (const bad of [NaN, -1, Infinity]) assert.throws(() => guide.step(bad), RangeError);
  for (const bad of [{ pressed: 1 }, { held: null }, { x: NaN }, { y: 2 }]) {
    assert.throws(() => guide.step(1, bad));
  }
  for (const id of [null, "", " ", {}, -1]) {
    assert.throws(() => guide.requestPrompt(id), TypeError);
    assert.throws(() => guide.showHint(id, 1), TypeError);
  }
  assert.throws(() => guide.showHint("bad", 0), RangeError);
  assert.throws(() => guide.fail({ eligible: 1 }), TypeError);
  assert.deepEqual(guide.snapshot(), unchanged);
});
