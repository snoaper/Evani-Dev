// Optional ownership for one asynchronous scene at a time. No global state.
export function createLifecycle({ onReady, onPause, onResume, onExit, onError } = {}) {
  for (const hook of [onReady, onPause, onResume, onExit, onError]) {
    if (hook !== undefined && typeof hook !== "function") throw new TypeError("expected a function");
  }

  let active;
  let destroyed = false;

  // Invalidate before invoking host code. Abort listeners and exit hooks may navigate.
  function close(session, reason, errors = []) {
    if (session === active) active = undefined;
    const { controller, scope, published, value, owned } = session;
    controller.abort(reason);
    function attempt(cleanup) {
      try { cleanup(); } catch (error) { errors.push(error); }
    }
    if (published) attempt(() => onExit?.(value, scope, reason));
    while (owned.length) attempt(owned.pop());

    if (errors.length) {
      const error = errors.length === 1 ? errors[0] : new AggregateError(errors, "session failed");
      try {
        if (!onError) throw error;
        onError(error, scope);
      } catch (failure) {
        if (session.started) throw failure;
        session.reject(failure);
        return;
      }
    }
    session.resolve(false);
  }

  function fail(session, error) {
    if (session === active) close(session, "error", [error]);
  }

  function publish(session) {
    if (!session.loaded || session.paused || session.published || session !== active) return;
    session.published = true;
    try { onReady?.(session.value, session.scope); }
    catch (error) { fail(session, error); return; }
    session.started = true;
    session.resolve(true);
  }

  function start(key, load) {
    if (destroyed) throw new Error("lifecycle destroyed");
    if (typeof load !== "function") throw new TypeError("expected a loader");
    const previous = active;
    const controller = new AbortController();
    const session = { controller, owned: [] };
    const done = new Promise((resolve, reject) => {
      session.resolve = resolve;
      session.reject = reject;
    });
    const scope = session.scope = Object.freeze({
      key,
      signal: controller.signal,
      get current() { return session === active; },
      own(resource, release) {
        if (typeof release !== "function") throw new TypeError("expected a release function");
        if (session === active) session.owned.push(() => release(resource));
        else release(resource);
        return resource;
      },
    });
    active = session;
    try {
      if (previous) close(previous, "replace");
      if (active === session) {
        Promise.resolve(load(scope)).then(value => {
          if (active !== session) return;
          session.value = value;
          session.loaded = true;
          publish(session);
        }, error => fail(session, error));
      }
    } catch (error) { fail(session, error); }
    return done;
  }

  function setPaused(paused) {
    const session = active;
    if (!session || !!session.paused === paused) return false;
    session.paused = paused;
    if (!session.published) publish(session);
    else {
      try { (paused ? onPause : onResume)?.(session.value, session.scope); }
      catch (error) { fail(session, error); }
    }
    return true;
  }

  return Object.freeze({
    start,
    get key() { return active?.scope.key; },
    get state() {
      if (!active) return destroyed ? "destroyed" : "idle";
      return active.paused ? "paused" : active.published ? "playing" : "loading";
    },
    pause: () => setPaused(true),
    resume: () => setPaused(false),
    cancel() {
      if (!active) return false;
      close(active, "cancel");
      return true;
    },
    destroy() {
      if (destroyed) return false;
      destroyed = true;
      if (active) close(active, "destroy");
      return true;
    },
  });
}
