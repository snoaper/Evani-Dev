# Jump between moving surfaces

Import [ride-transfer.mjs](ride-transfer.mjs) to give a rider a timed jump between two moving supports. Each instance tracks one crossing. The module has no imports or global state. The host supplies route distance, input and two feet positions in the same world coordinate system. There is no renderer, asset, physics world or input device to initialize.

```js
import { createRideTransfer } from "./ride-transfer.mjs";

const jump = createRideTransfer({
  open: 38, close: 42, rewind: 32, buffer: 0.12, duration: 0.6, height: 1.8,
});

function enter(checkpoint, input) {
  jump.reset({ distance: checkpoint.distance, held: input.jump });
}

function update(dt, route, input, source, target) {
  const result = jump.step(dt, {
    distance: route.distance,
    from: source.feet,
    to: target.feet,
    held: input.jump,
    pressed: input.jumpPressed,
  });
  if (result.missed) route.requestRetry(result.rewind);
  if (result.landed) route.attach(target);
  return result.position;
}
```

The host updates both surfaces first, then calls `step` once per simulation tick. Use seconds from the [fixed-step clock](../../docs/BROWSER_CLOCK.md). Feed a tap to one tick, including when several simulation ticks run in one rendered frame. Skip the call when paused. Rendering can interpolate the last two returned positions.

## Timing and input

- `open` and `close` are required, inclusive distances along an increasing route. They may be equal. Pass the previous distance to `reset` when the first tick might cross the window. Omit it when the previous position is unknown.
- `buffer` defaults to 0.12 seconds. A new tap just before the window launches at its leading edge if still valid there. Zero disables early presses. A normal in-window tap launches at the current sample. A tap on a step that skips the *entire* window launches at the crossing. An ordinary late tap misses.
- `held` alone detects rising edges. Supply `pressed` whenever the host latches taps between ticks. With both fields, `pressed` requests the jump and `held` prevents repeated presses. A retry clears any pending tap. If `reset` omits `held`, the prior down state is retained until release.
- `duration` defaults to 0.6 seconds. `height` defaults to 1.8 world units above the straight line at midflight. Zero height gives a straight transfer. The module linearly interpolates the **current** `from` and `to` positions every tick, then adds `4 * height * t * (1 - t)` along positive Y. This keeps the landing point attached to a moving deck. The host decides which two supports are reachable.
- Set `enabled: false` in the factory for a permanently disabled instance, or on a step to cancel the current crossing and discard pending taps. A disabled step follows the source and remembers a held button. The next enabled step starts with a fresh distance sample.

## Reading the result

`position` is a new `{x, y, z}` object. The module never changes either input anchor. `t` runs from 0 to 1. The persistent `phase` is `approach` before the window, `ready` inside it, `flight` during the jump, then `landed` or `missed`. A disabled instance reports `disabled`.

`jumped`, `landed` and `missed` are one-tick events. A long crossing step can report both takeoff and landing. Landed riders follow the exact target. Missed riders follow the source until the host restores a checkpoint and calls `reset`. Only the miss event sets `rewind` to the configured retry distance, which defaults to `open`. It is otherwise `null`.

Distances, times, height and all coordinates must be finite numbers. Duration must be positive. Step time, buffer and height must be nonnegative. The retry distance must allow a new attempt. Flags accept booleans or numeric 0 and 1. Invalid samples throw before the instance advances.

Run `node --test tools/browser-gameplay/ride-transfer.test.mjs` from the engine root.
