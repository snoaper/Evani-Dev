# Reset controller vibration

A controller may still be vibrating when a game opens, when a controller reconnects or after a browser loses focus. The optional `haptics-reset` module can ask an exposed actuator to reset. It has no vibration start path. A browser may reject a request or hide a device entirely.

For a single boundary, pass the snapshots you already have. The helper tries both the current and older browser actuator interfaces and deduplicates shared actuator objects. Its return value counts attempts. Test on real hardware before reporting that a motor physically stopped.

```js
import { resetHaptics } from "./haptics-reset.mjs";
resetHaptics(connectedPads);
```

To handle page and device changes in one place, install a watcher once at game startup. The watcher requests a reset immediately and on a connection, disconnection, blur, page hide or a transition to a hidden document. It never installs a frame loop. Use the explicit stop for a pause button. Dispose once before releasing the game. There is no need to import the controls, menu or audio modules.

```js
import { watchHapticResets } from "./haptics-reset.mjs";
const motors = watchHapticResets(window);
function onPause() { motors.stop(); }
function onExit() { motors.dispose(); }
```

Run `node --test tools/browser-input/haptics-reset.test.mjs` for device-free tests.
