# Evani.Dev fixed-step clock for browser games

A game with an existing JavaScript or TypeScript frame loop can delegate its
simulation timing to Evani.Dev. The [wasm adapter](../tools/browser-clock/clock.rs)
compiles [`evani-core/src/time.rs`](../crates/evani-core/src/time.rs) directly.
Rust's `FixedStep` handles accumulation, interpolation, clamping and reset.
The same engine module supplies `FrameStats` for rolling frame rates.
The host still owns input, gameplay, rendering and the frame loop. The clock
works offline and has no renderer, network, DOM or wasm imports.

## Build the module

Use a Git checkout of Evani.Dev, Node.js 20 or newer, and Rust with the
`wasm32-unknown-unknown` target. The packer invokes `rustc` directly and
respects `RUSTC`. It needs no npm packages, Cargo build or network access.

From the game directory, set `ENGINE` to that checkout. For a release, set
`EVANI_REVISION` to the full commit recorded by the game.

```sh
node "$ENGINE/tools/browser-clock/build.mjs" --revision "$EVANI_REVISION" \
  --format esm --out generated/evani-clock.mjs --types
```

The optional `--types` writes `generated/evani-clock.d.mts`. A plain JS game
can omit it. For a single HTML file, use the classic script variant and put
its contents inside a script element before the game's script.

```sh
node "$ENGINE/tools/browser-clock/build.mjs" --revision "$EVANI_REVISION" \
  --format inline --out generated/evani-clock.js
```

The inline version exposes `globalThis.EvaniClock.createFixedStep` and
`globalThis.EvaniClock.revision`. Both formats embed the wasm bytes and MIT
notice. Preserve the notice when minifying. A site with a Content Security
Policy needs to permit WebAssembly compilation and authorize its scripts.

For development, omit `--revision` to build the current checkout. When
clock inputs have local changes, the exported full Git hash ends in
`-dirty`. A pinned build refuses a mismatch or dirty inputs before writing.
Output files are replaced atomically and unchanged files keep their timestamp.
For identical sources and Rust toolchain, repeated builds produce the same
bytes. Keep generated files in build output and record the engine revision
with the game's played check.

Without `--out`, the CLI writes source to stdout. A Node packer may instead
import `buildClock` from `tools/browser-clock/build.mjs` and call
`buildClock({ format: "inline", revision: pinnedCommit })` once, then reuse
the returned source string across the pages in that build.

## Drive gameplay

```js
import { createFixedStep, revision } from "./generated/evani-clock.mjs";

const clock = createFixedStep(); // 60 Hz, at most six ticks per rendered frame
let paused = false;

function setPaused(value) {
  paused = value;
  clock.reset();
}
document.addEventListener("visibilitychange", () => clock.reset());

function frame(nowMs) {
  if (!paused && !document.hidden) {
    const steps = clock.advanceTo(nowMs);
    for (let i = 0; i < steps; i++) updateGame(clock.stepSeconds);
    render(clock.alpha);
  }
  requestAnimationFrame(frame);
}
requestAnimationFrame(frame);

// Sample on demand, for example after travel and a pause in a played check.
function timingEvidence() {
  return { revision, hz: clock.hz, ...clock.stats };
}
```

Run gameplay only for the returned ticks. Rendering can happen on every
visible frame, including frames with zero ticks. For interpolation, retain
the previous and current simulation states for `render(alpha)`.

If the host already measures frame deltas, call `clock.advanceBy(deltaMs)`
instead. For seconds, pass `deltaSeconds * 1000`. Use a single time source
per clock. On pause or a switch of time source, stop advancing and reset
the clock. A delta-driven host also resets its own previous timestamp so
the first resumed delta excludes the pause. Calling the other advance method
before `reset()` throws a `TypeError` without changing the simulation state.

## API

- `createFixedStep({ hz = 60, maxSteps = 6 } = {})` creates an independent
  clock. Each option accepts integers from 1 to 65535. A game whose existing
  rules run at 120 Hz can use `{ hz: 120, maxSteps: 30 }`. The wasm module
  compiles once per loaded script and each clock has its own instance.
  The browser adapter explicitly requests a six-tick cap, which allows
  100 ms of catch-up at 60 Hz. Rust's `FixedStep::default()` uses five.
  Set `maxSteps: 5` to match that default.
- `advanceTo(nowMs)` accepts absolute, nonnegative animation timestamps.
  The first valid timestamp primes the clock and returns zero. Backwards
  timestamps and invalid values leave the time baseline intact.
- `advanceBy(deltaMs)` accepts elapsed milliseconds. Invalid and negative
  deltas consume zero time. Both methods return an integer step count.
  Evani clamps input above 250 ms, limits ticks to `maxSteps` and drops
  excess whole ticks while keeping the fractional remainder.
- `hz`, `maxSteps`, `stepMs` and `stepSeconds` are read-only. The last is
  `1 / hz` in JavaScript double precision. `alpha` is the last interpolation
  fraction in `[0, 1)`. `droppedTime` tells whether the last frame was clamped
  or dropped simulation time.
- `stats` returns a snapshot. `frames` counts advance calls, including
  priming and invalid samples. `ticks` counts the total steps returned,
  `droppedFrames` counts frames with dropped time and `resets` counts resets.
- `recordFrame(frameMs, cpuMs)` records a rendered frame in Evani's
  `FrameStats` and returns frames per second over the latest 64 samples.
  Pass the measured time between frames and CPU time in milliseconds.
  For example, `clock.recordFrame(16, 4)` on a new clock returns 62.5.
  Invalid samples, nonpositive intervals and negative CPU times keep the
  previous result, initially zero. Sampling never advances the simulation
  or increments `stats.frames`. Exclude paused time from measurements.
- `reset()` clears the time source, timestamp, accumulated fraction and
  dropped flag. The cumulative counters and rolling frame history survive.

From the engine root, run `node --test tools/browser-clock/test.mjs` for
the runtime, pinning and offline packaging checks.
