# Prompts, hints and retries

Import [guidance.mjs](guidance.mjs) for a player who may need a fresh action, a reminder, a break or help after several attempts. Everything is off by default. One instance owns one player’s input history and timers. There are no listeners, device reads, storage, timers outside simulation steps or title-specific settings.

```js
import { createGuidance } from "./guidance.mjs";

const guide = createGuidance({
  enabled: true, idleAfter: 20, retryDelay: 1.25, assistAfter: 4,
  directionPrompts: true, moveThreshold: 0.25,
});

function enter(input) {
  guide.reset(input);
  guide.showHint("jump", 6);
  guide.requestPrompt("ready");
}

function update(dt, input) {
  const g = guide.step(dt, input);
  if (g.retry) restoreCheckpoint();
  renderGuidance(g);
  if (g.blocked || g.resumed) return;
  if (g.answer !== null) return performPrompt(g.answer);
  advancePlayer(dt, input.x, input.y, g.pressed, g.assisted);
}
```

The host provides the game functions used by the example. Call `update` once per [fixed simulation tick](../../docs/BROWSER_CLOCK.md), in seconds. A zero step returns the current state without sampling input. Skip updates while paused and call `guide.sync(input)` before resuming to absorb the button that closed the menu.

## Decisions and time

- Send `{ held, pressed, x, y }` for one logical action and a pair of axes in [−1, 1]. Omit `pressed` to detect a rising edge from `held`. An explicit `pressed: false` suppresses an entry edge. Send a tap between frames as `pressed: true` on one tick. Sample both booleans false before the next press. A repeated edge on a held button cannot answer two prompts.
- `requestPrompt(id)` waits for a fresh press. It supersedes an idle wait or older prompt. Set `directionPrompts: true` to allow a fresh stick movement too. The stick rearms below half the movement threshold, so a parked stick or drift near the threshold cannot answer twice. Use `clearPrompt(id)` to cancel an optional action.
- `idleAfter` defaults to zero, which disables idle waits. A positive duration blocks play after that many seconds without a fresh press or meaningful movement. Motion is measured from the last significant position. A fresh action or steering movement resumes play. A button release by itself leaves the player waiting.
- `showHint(id, seconds)` starts a positive lifetime. Repeating an active ID leaves its deadline alone. `clearHint(id)` ends the instruction as soon as the player succeeds. A stale ID cannot clear a newer hint. Prompts and idle waits freeze hint time. Issue hints on an event, since the same ID can be shown again after expiry. IDs are nonempty strings or nonnegative safe integers, including zero.

## Recovery

Call `fail()` once at impact. The first call clears hints and prompts and begins a retry. Subsequent calls during recovery are ignored. `retryDelay` defaults to zero, so retry fires on the next positive tick. The host restores its own checkpoint when `retry` fires. That tick stays blocked and consumes any held input. For a manual retry, request a prompt immediately after restoration.

`failures` counts accepted failures. `attempts` counts those preceded by fresh engagement since the previous retry or checkpoint. Pass `fail({ eligible: false })` for a scripted fall or input pattern the game excludes from assistance. A positive integer `assistAfter` sets `assisted` after that many eligible attempts. The default zero disables this signal. The host decides how to help. The module never awards progress or completes an action.

Call `checkpoint()` at a **new** safe point to clear attempts, delays and outstanding instructions. Calling it on every retry would erase the assistance history. `reset(input)` does the same on entry and primes the current controls. Omit the input to keep the existing button and stick latches.

## Reading a tick

`snapshot()` returns a detached record with `blocked`, `idle`, `prompt`, `hint`, `hintLeft`, `retrying`, `retryLeft`, `failures`, `attempts` and `assisted`. Absent IDs are null. `step` adds the single-tick events `active`, `pressed`, `answer`, `resumed` and `retry`. An answer or wake consumes its press. Check `retry` before `blocked` as in the example. The next snapshot is ready to play once recovery ends.

Run `node --test tools/browser-gameplay/guidance.test.mjs` from the engine root.
