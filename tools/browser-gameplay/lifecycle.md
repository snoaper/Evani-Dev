# One active scene

Use `createLifecycle` when loading a scene can overlap a restart, navigation or a pause.
The host supplies a loader and synchronous callbacks. No renderer, DOM, clocks or storage
are involved. Each instance owns its current session independently.

```js
import { createLifecycle } from "./lifecycle.mjs";

const life = createLifecycle({
  onReady: scene => host.attach(scene),
  onPause: scene => host.freeze(scene),
  onResume: scene => host.unfreeze(scene),
  onExit: scene => host.detach(scene),
  onError: (error, scope) => host.report(scope.key, error),
});

function enter(key) {
  return life.start(key, async scope => {
    const scene = scope.own(await stage(key, scope.signal), scene => scene.dispose());
    if (!scope.current) return;
    const actors = scope.own(await loadActors(key, scope.signal), actors => actors.dispose());
    if (!scope.current) return;
    scene.place(actors);
    return scene;
  });
}

enter(1);
enter(2); // Supersedes the first load even if it ignores abort.
```

Stage private resources and publish them in `onReady`. A loader that writes directly
to shared state after an await can still overwrite a newer scene. Check `scope.current`
before such writes and before starting more work. Register each release as soon as
ownership transfers. A resource registered after cancellation is released immediately.
Each call to `scope.own(resource, release)` returns the resource and schedules one
release. Avoid registering a shared cache entry or disposing an actor twice through its
parent and its own release.

## Contract

- `start(key, load)` starts a fresh session, even for an identical key. It clears any old
  pause. It returns a promise of true after `onReady(value, scope)` succeeds, or false
  if cancelled before publication, even when the loader never settles.
- `state` is `idle`, `loading`, `paused`, `playing` or `destroyed`. `key` is the current
  key or undefined. A paused scope stays current. Gate simulation and input on
  `life.state === "playing"`.
- `pause()` and `resume()` notify `onPause(value, scope)` and `onResume(value, scope)`
  on a published scene. Pausing earlier permits loading to finish and holds the first
  publication until resume. The first publication only calls `onReady`.
- `cancel()` returns to idle. `destroy()` is permanent and future starts throw.
  Pause, resume, cancel and destroy return false on a no-op.
- Closing marks the scope stale and aborts its signal. If publication had begun,
  `onExit(value, scope, reason)` runs before releases, which run in reverse order.
  Reasons are `replace`, `cancel`, `destroy` or `error`. Exit hooks should detach the
  supplied value since a newer session may already own the active key.
- A failed loader or callback closes the current session. All registered releases
  are attempted. `onError(error, scope)` receives active failures, grouped into
  `AggregateError` when necessary. A handled error settles a pending start with false.
  Without an error hook, a pending start rejects or a later synchronous operation
  throws. Stale loader failures are ignored. Only the loader may be asynchronous.

Run `node --test tools/browser-gameplay/lifecycle.test.mjs` from the repository root.
