// No polling or listeners on import. These helpers only request reset().
// A browser may expose the same actuator under both names.
function attempt(read) {
  try { return read(); } catch { return undefined; }
}

/** Request one reset per distinct actuator. The return value counts attempts, not hardware confirmations. */
export function resetHaptics(pads) {
  const seen = new Set();
  let attempts = 0;
  const stop = actuator => {
    if (!actuator || seen.has(actuator)) return;
    seen.add(actuator);
    attempt(() => {
      const reset = actuator.reset;
      if (typeof reset !== "function") return;
      ++attempts;
      Promise.resolve(reset.call(actuator)).catch(() => {});
    });
  };
  // Reading a disconnected device can itself throw. Keep the two surfaces
  // independent so a broken modern property never masks a working legacy one.
  attempt(() => {
    for (const pad of pads || []) {
      if (!pad) continue;
      stop(attempt(() => pad.vibrationActuator));
      attempt(() => {
        for (const actuator of pad.hapticActuators || []) stop(actuator);
      });
    }
  });
  return attempts;
}

/** Optional stop-only lifecycle for a host window. Dispose on scene or game teardown. */
export function watchHapticResets(host) {
  if (typeof host?.addEventListener !== "function" || typeof host.removeEventListener !== "function")
    throw new TypeError("Provide an event target");
  let live = true;
  const page = host.document;
  const stop = event => {
    if (!live) return 0;
    const pads = attempt(() => Array.from(host.navigator?.getGamepads?.() || [])) || [];
    // A just-disconnected pad may already be gone from the next snapshot.
    const pad = attempt(() => event?.gamepad);
    if (pad) pads.push(pad);
    return resetHaptics(pads);
  };
  const visibility = () => { if (page.hidden) stop(); };
  const events = ["gamepadconnected", "gamepaddisconnected", "blur", "pagehide"];
  for (const event of events) host.addEventListener(event, stop);
  page?.addEventListener?.("visibilitychange", visibility);
  stop();
  return {
    stop: () => stop(),
    dispose() {
      if (!live) return;
      stop();
      live = false;
      for (const event of events) host.removeEventListener(event, stop);
      page?.removeEventListener?.("visibilitychange", visibility);
    },
  };
}
