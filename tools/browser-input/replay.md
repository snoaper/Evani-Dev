# Recording and replaying fixed-step actions

Use [replay.mjs](replay.mjs) to reproduce a sequence of play or locate the first checkpoint where a camera or chapter diverges. Importing the module does nothing to a running game. Create one recorder per player when capture is wanted. It accepts only mapped [control frames](controls.md) and optional numeric checkpoints. It installs no listeners, reads no devices, starts no timers and never saves or sends data.

## Capture

Call the host’s simulation function once per tick returned by the [fixed-step clock](../../docs/BROWSER_CLOCK.md). Skip input updates on renders with zero ticks. Copy the borrowed frame into the recorder before another controls call can change it.

```js
import { createControls } from "./controls.mjs";
import { createInputRecorder, createInputReplay } from "./replay.mjs";

const input = createControls();
const log = createInputRecorder({ hz: clock.hz });

function pose() {
  const { x, y, z } = camera.position;
  return { chapter: world.chapter, progress: world.score, camera: [x, y, z] };
}

log.checkpoint(pose());
function captureFrame(nowMs) {
  if (log.paused) return;
  const count = clock.advanceTo(nowMs);
  for (let i = 0; i < count; i++) {
    const frame = input.update();
    log.record(frame);
    simulate(clock.stepSeconds, frame);
    if (log.tick % clock.hz === 0) log.checkpoint(pose());
  }
}

function finish() {
  if (log.tick % clock.hz !== 0) log.checkpoint(pose());
  return JSON.stringify(log);
}
```

The host supplies `clock`, `camera`, `world` and `simulate`. Capture camera state after the simulation step, before render interpolation. Save any seed, starting state, camera aspect, difficulty and code revision separately so the host can restore them before playback.

- `record(frame)` adds one tick. Steady axes and holds merge into a run. Multiple taps on the same tick retain their exact order. Cancellation can clear a hold silently.
- `record(frame, ticks)` adds a known run of positive length. Only its first tick gets the edges. Use this shortcut when the host already knows that the axes and holds stay constant for those ticks. The return value counts ticks added.
- `checkpoint({ chapter, progress, camera })` stores a detached sample at the current tick, once per tick. Tick zero is the initial state. Use a nonnegative integer chapter and one finite progression measure such as score, completed objectives or route distance. The camera array holds XYZ, optionally followed by target XYZ and then a field of view. Use the same units on playback.
- `pause()` suppresses recording and checkpoints. Also pause the host controls and reset the host clock. On return, reset the clock, then resume both the controls and recorder. Paused time contributes zero ticks. Use the controls’ `handoff()` for a chapter or input-owner change.
- `reset()` clears the recording and resumes at tick zero. `toJSON()` returns an independent object that remains usable after reset.

## Playback

Restore the initial simulation first. Choose the replay as the sole input for this run. A test can step to completion immediately.

```js
function play(json) {
  const replay = createInputReplay(json, { hz: clock.hz });
  function check() {
    if (!replay.hasCheckpoint) return;
    const mismatch = replay.verify(pose());
    if (mismatch) throw new Error(JSON.stringify(mismatch));
  }
  check();
  while (!replay.done) {
    simulate(clock.stepSeconds, replay.update());
    check();
  }
}
```

For real-time playback, run the loop body only for scheduled simulation ticks. `update()` returns a detached frame with the same axes, held, pressed and released sets and ordered edges as `controls.update()`. It returns `null` when paused or exhausted. Use `paused`, `done`, `tick` and `ticks` to inspect the cursor. `pause()` and `resume()` preserve its position within a run. `reset()` rewinds, clears any mismatch and resumes. The host must also restore its own initial state.

Check every recorded sample with `verify(pose())`. The first mismatch remains in `desync` until reset. It identifies the tick, field, expected value and actual value. The return is that mismatch or `null`. Unmarked ticks and paused calls skip comparison. Unchecked checkpoints cannot detect divergence. Comparisons are exact by default. A finite, nonnegative `cameraTolerance` permits that absolute difference per camera component. Chapter and progress stay exact.

## Format and validation

`createInputReplay` accepts a JSON string or the object from `toJSON()`. Both constructors default to 60 Hz and the standard control actions. Pass the same `hz` and `actions` array on both sides for custom mappings. For example, `{ hz: 120, actions: ["left", "right", "dash"] }` accepts those three action names. An empty list permits analog axes alone. Supply fixed logical names only.

Version 1 contains `version`, `hz`, `ticks`, `runs` and `checks`. Each run stores `ticks`, `x`, `y`, `held` and `edges`. Each edge contains only `action` and `down`. Each checkpoint contains `tick` and the three pose fields. The reader validates the complete recording before returning a player. It rejects unknown fields or actions, unsupported versions, mismatched clock rates, invalid transitions, nonfinite values, out-of-range axes, inconsistent counts and unordered or out-of-bounds checkpoints. Rates must be integers from 1 through 65,535. Counts must be safe integers. Long runs stay compressed in memory.

Run `node --test --test-concurrency=1 tools/browser-input/controls.test.mjs tools/browser-input/replay.test.mjs` from the engine root. Tests use synthetic input and no browser.
