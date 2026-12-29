# Menu navigation

Import the helpers from [menu.mjs](menu.mjs) when a host wants spatial focus, held directions or controller labels. They do no work on import and own no listeners, timers, devices or focus. Each player can have a separate navigation instance.

## Hook up a menu

Use an existing [controls](controls.md) frame. While a menu owns input, feed it the latest real snapshots through a menu input instance or a dedicated host path. Keep gameplay input suspended. Submit one update per displayed menu frame, including frames with no action. Pass milliseconds since the previous sample.

```js
import { createControls } from "./controls.mjs";
import { createMenuNavigation, nextMenuIndex, menuLabels } from "./menu.mjs";

const controls = createControls();
const menu = createMenuNavigation();

function openPanel() {
  menu.reset(controls.peek());
}

function updatePanel(elapsedMs, boxes, current) {
  const action = menu.step(elapsedMs, controls.update());
  if (action.pause || action.back) return { close: true };
  if (action.confirm) return { activate: current };
  const next = nextMenuIndex(boxes, current, action.x, action.y);
  return next < 0 ? {} : { focus: next };
}

const labels = menuLabels("DualSense");
const caption = labels.confirm;
const spoken = labels.confirmName;
```

The host supplies the input events and panel layout. Apply focus, scrolling, a selection cue or a redraw only when the result requests it. Pick a valid starting focus when opening a screen. Call `reset(currentFrame)` again after changing panels. This consumes any currently held buttons and waits for a deflected stick to return to neutral. On disconnect or loss of focus use the controls module’s handoff as well.

## Focus

`nextMenuIndex(boxes, from, x, y)` accepts visible rectangles with `left`, `top`, `width` and `height`. You can substitute `x` and `y` for the position or `right` and `bottom` for the far edges. Use one coordinate space throughout. Supply a cardinal direction with one component ±1 and the other zero. Positive Y moves down.

Hidden, disabled, invalid, missing and zero-sized boxes are skipped without shifting indices. Supply `hidden` and `disabled` explicitly when needed. A direction with no current selection chooses the first available entry. Horizontal navigation stays within a row. Vertical navigation can reach a partial last row and prefers aligned controls. Equal scores use list order. No movement or a boundary returns −1. The host may implement wrapping.

## Input and timing

`step` reads `x`, `y`, `held` and `pressed`. The last two are sets of named actions. Default bindings accept `confirm` and `jump` for selection, so Enter, Space and the standard south button work. An action returns once per press. Simultaneous commands take priority in the order pause, back, confirm, movement. The result always has numeric `x` and `y` and boolean `pause`, `back` and `confirm`. A quick direction tap can be supplied through `pressed` even when the axes have already returned to centre.

The first movement and a turn act immediately. By default a held direction waits `delayMs` of 420 before extra moves every `repeatMs` of 140. At most `maxFrameMs` of 50 counts per frame. A long stall cannot queue a run of extra moves. All three durations must be positive. The stick engages at `threshold` of 0.55 and releases at `release` of 0.35. The gap stabilizes diagonals. Use 0 ≤ release < threshold ≤ 1.

## Labels

`menuLabels(padId)` gives text for standard buttons 0, 1 and 9. The caller supplies the most recently used controller ID. Use `confirmName` and `backName` in spoken directions. Treat ID recognition as a hint and let players override it when a host remaps controls.

| Kind | Confirm | Back | Pause |
| --- | --- | --- | --- |
| ps | ✕ (Cross) | ○ (Circle) | Options |
| xbox or unknown | A | B | Menu |
| nintendo | B | A | + |

Run `node --test --test-concurrency=1 tools/browser-input/menu.test.mjs` from the engine root. The tests use rectangles and synthetic input only.
