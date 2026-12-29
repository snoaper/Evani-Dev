# Browser input for fixed simulation steps

Import `createControls` from `tools/browser-input/controls.mjs` in a host that wants named actions. It owns no browser listeners, controller polling, UI, clock or device API. Import and construction both work in Node. Each instance represents one player's action set.

```js
import { createControls } from "./controls.mjs";

const input = createControls();
input.key("Space", true);
input.key("Space", false);

// A render can read without consuming the tap.
const showJump = input.peek().pressed.has("jump");

// Call once for each fixed simulation step, including catch-up steps.
function step() {
  const frame = input.update();
  const jump = frame.pressed.has("jump");
  const held = frame.held.has("jump");
  return { x: frame.x, y: frame.y, jump, held };
}
```

The first step sees `jump` true and `held` false. A second step with no more input sees both false. Skip `update()` when the clock schedules zero steps. A held control produces one press until the last source of that action lets go. If two taps arrive together, the `pressed` and `released` sets each contain the action once. Iterate `edges` for every transition in order, each shaped like `{ action: "jump", down: true }`.

The frame, its three sets and its edge array are **borrowed** until the next call. Read them immediately. Copy any values a replay, deferred callback or async UI needs. Treat them as read-only. Steady simulation steps reuse the buffers.

## Bindings and motion

| Option | Default |
| --- | --- |
| `keys` | Arrows and WASD drive `left`, `right`, `up`, `down`. Space, X and J drive `jump`. Enter, Escape, P and M drive `confirm`, `back`, `pause` and `mute`. |
| `buttons` | Standard slots 0, 1, 8 and 9 drive `jump`, `back`, `mute` and `pause`. Slots 12–15 drive up, down, left and right. |
| `deadzone` | 0.15, Evani's hard per-axis cut. Valid values are at least zero and below one. |
| `stopHaptics` | Absent. The caller may supply a stop-only function taking a pad index. |

A supplied table replaces its default. Use `keys: { Space: "flap", ArrowLeft: "left", ArrowRight: "right" }` and `buttons: { 0: "flap", 14: "left", 15: "right" }` for a three-action game. Empty tables disable the corresponding bindings. Multiple physical inputs may name the same action. A custom touch button uses the same name.

Positive X points right and positive Y points down. Games using up-positive motion can read `-frame.y`. Names `left`, `right`, `up` and `down` supply digital movement. Opposite directions cancel. The strongest movement per axis wins, with digital input first on ties. Analog values are finite and clamped to −1 through 1. Sticks affect the axes directly. The D-pad also provides direction edges for menus and quick taps.

## Host responsibilities

- Pass `key(event.code, down, event.repeat)` on keydown and keyup. It returns whether the code is mapped. Filter text fields and browser shortcuts in the host. Keep forwarding keyups so blocked controls can rearm.
- Call `touch(pointerId, { x, y, buttons: ["jump"] })` with that pointer's complete state on down and move. Each field is optional. Use normalized stick values and an array of action names. Keep a separate ID for each finger. Use pointer capture and `touch-action: none` on the play controls. On ordinary up, call `touch(id, null)`. On cancellation or unexpected capture loss, call `cancelTouch(id)`. If capture loss follows a normal up, the earlier tap is preserved.
- Submit `pad(index, snapshot)` each poll. A standard snapshot provides an optional stable `id`, `mapping: "standard"`, left-stick `axes[0..1]` and `buttons[0..17]`. A button can be a GamepadButton, a boolean or a number. A pressed flag or value of at least 0.5 is down. Normalize nonstandard layouts in the host before submitting a snapshot. A pre-normalized snapshot may omit `mapping`. Unknown explicit mappings, disconnected snapshots and `null` drop the slot. Call `disconnect(index)` for missing slots, including polling loss. A press and release that occur entirely between two hardware polls are unobservable.
- Call `blur()` on loss of focus and `focus()` on return. Call `pause()` and `resume()` independently. Either suspension stops gameplay input until lifted. Pass menu controls through a separate host path while gameplay is suspended. Use `handoff()` at chapter, menu or owner changes and before disposing of the instance.
- These boundaries discard pending gestures and holds. Keys and touch IDs held at a boundary require release. If an up event was lost while hidden, clear that ID with `cancelTouch(id)` before a fresh pointerdown, or send `key(code, false)` before a known fresh, non-repeating keydown. For each pad, a held button or deflected axis at the first sample after connection, return or handoff must reach neutral once. Other controls remain usable. Submit a neutral sample from the actual host state as soon as available.
- Disconnecting a pad or cancelling a pointer removes that source's pending edges without firing a release action. Other sources keep their own holds and taps. On blur, pause, handoff and disconnect the optional stop callback receives each affected tracked slot once. Throws and rejected promises are ignored. This module never looks up an actuator or starts a motor.

## Device-free checks

Run `node --test --test-concurrency=1 tools/browser-input/controls.test.mjs` from the engine root. The suite uses synthetic snapshots and fake stop callbacks only.
