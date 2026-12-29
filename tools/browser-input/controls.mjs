// Hosts supply events and standard-layout snapshots. Importing this module
// installs no listeners, polls no devices and acquires no browser resources.
const defaultKeys = {
  ArrowLeft: "left", KeyA: "left", ArrowRight: "right", KeyD: "right",
  ArrowUp: "up", KeyW: "up", ArrowDown: "down", KeyS: "down",
  Space: "jump", KeyX: "jump", KeyJ: "jump", Enter: "confirm",
  Escape: "back", KeyP: "pause", KeyM: "mute",
};
const defaultButtons = {
  0: "jump", 1: "back", 8: "mute", 9: "pause",
  12: "up", 13: "down", 14: "left", 15: "right",
};
const empty = [];
const ignore = () => {};
const strongest = (a, b) => Math.abs(b) > Math.abs(a) ? b : a;
const source = () => ({ held: new Set(), x: 0, y: 0 });
const valid = name => typeof name === "string" && name.length > 0;
const set = (s, name, down) => down ? s.add(name) : s.delete(name);

function isDown(button) {
  const value = typeof button === "number" ? button : button?.value;
  return button === true || button?.pressed === true || (Number.isFinite(value) && value >= 0.5);
}

// The returned frame is borrowed until the next call. Steady input reuses
// the frame, sets and edge buffer across all catch-up steps. See controls.md.
export function createControls({
  keys = defaultKeys, buttons = defaultButtons, deadzone = 0.15, stopHaptics,
} = {}) {
  if (!Number.isFinite(deadzone) || deadzone < 0 || deadzone >= 1) {
    throw new RangeError("deadzone must be in [0, 1)");
  }
  const keyboard = new Map(), bindings = new Map();
  for (const [code, action] of Object.entries(keys)) {
    if (!valid(action)) throw new TypeError("Expected a named key action");
    keyboard.set(code, { ...source(), action, blocked: false });
  }
  for (const [index, action] of Object.entries(buttons)) {
    if (!valid(action) || !/^(0|[1-9]\d*)$/.test(index) || Number(index) > 17) {
      throw new TypeError("Expected a named action for a standard pad button 0–17");
    }
    if (!bindings.has(action)) bindings.set(action, []);
    bindings.get(action).push(Number(index));
  }
  const groups = Array.from(bindings, ([action, indices]) => ({ action, indices }));
  const pads = new Map(), touches = new Map(), blockedTouches = new Set();
  const counts = new Map(), pending = [];
  const frame = { x: 0, y: 0, held: new Set(), pressed: new Set(), released: new Set(), edges: [] };
  let consumed = false, dirty = false, paused = false, blurred = false;

  function clearEdges() {
    frame.pressed.clear();
    frame.released.clear();
    frame.edges.length = 0;
    consumed = false;
  }

  // Multiple controls can hold one action. Only the first press and last
  // release count, even for aliases on the same keyboard or controller.
  function count(action, down, quiet = false) {
    const n = (counts.get(action) || 0) + (down ? 1 : -1);
    if (n) counts.set(action, n);
    else counts.delete(action);
    if (n !== (down ? 1 : 0)) return;
    set(frame.held, action, down);
    dirty = true;
    if (!quiet) {
      (down ? frame.pressed : frame.released).add(action);
      frame.edges.push({ action, down });
    }
  }

  function change(src, action, down) {
    if (src.held.has(action) === down) return;
    if (consumed) clearEdges();
    set(src.held, action, down);
    pending.push({ src, action, down });
    count(action, down);
  }

  // A disconnect or pointer cancellation is not a release-to-fire gesture.
  // Rewind the unconsumed changes, forget this source, then replay the other
  // sources in order. This preserves e.g. a quick key press under a held pad.
  function cancel(src) {
    clearEdges();
    for (let i = pending.length - 1; i >= 0; --i) {
      const e = pending[i];
      count(e.action, !e.down, true);
      if (e.src === src) set(src.held, e.action, !e.down);
    }
    for (const action of src.held) count(action, false, true);
    let keep = 0;
    for (const e of pending) {
      if (e.src === src) continue;
      pending[keep++] = e;
      count(e.action, e.down);
    }
    pending.length = keep;
    dirty = true;
  }

  function key(code, down, repeat = false) {
    const src = keyboard.get(code);
    if (!src) return false;
    if (!down) src.blocked = false;
    else if (paused || blurred) src.blocked = true;
    if (!src.blocked && !(down && repeat)) change(src, src.action, !!down);
    return true;
  }

  function axis(n) {
    return Number.isFinite(n) && Math.abs(n) >= deadzone ? Math.max(-1, Math.min(1, n)) : 0;
  }

  function move(src, x, y) {
    if (x !== src.x || y !== src.y) {
      src.x = x;
      src.y = y;
      dirty = true;
    }
  }

  function touch(id, snapshot) {
    let src = touches.get(id);
    if (!snapshot) {
      blockedTouches.delete(id);
      if (!src) return;
      for (const action of src.held) change(src, action, false);
      touches.delete(id);
      dirty = true;
      return;
    }
    if (paused || blurred) blockedTouches.add(id);
    if (blockedTouches.has(id)) return;
    if (!src) touches.set(id, src = source());
    const names = snapshot.buttons ?? empty;
    for (const action of src.held) if (!names.includes(action)) change(src, action, false);
    for (const action of names) if (valid(action)) change(src, action, true);
    move(src, axis(snapshot.x), axis(snapshot.y));
  }

  function cancelTouch(id) {
    blockedTouches.delete(id);
    const src = touches.get(id);
    if (!src) return;
    touches.delete(id);
    cancel(src);
  }

  function stop(index) {
    // An optional, caller-owned stop can throw or return a rejected promise.
    try { stopHaptics?.(index)?.catch?.(ignore); } catch {}
  }

  function disconnect(index) {
    const src = pads.get(index);
    if (!src) return;
    pads.delete(index);
    cancel(src);
    stop(index);
  }

  function pad(index, snapshot) {
    if (!snapshot || snapshot.connected === false ||
        (snapshot.mapping !== undefined && snapshot.mapping !== "standard")) {
      disconnect(index);
      return;
    }
    let src = pads.get(index);
    if (src && src.id !== snapshot.id) {
      disconnect(index);
      src = null;
    }
    if (!src) {
      src = { ...source(), id: snapshot.id, blocked: new Set(), first: true };
      pads.set(index, src);
    }
    if (paused || blurred) return;
    const x = axis(snapshot.axes?.[0]), y = axis(snapshot.axes?.[1]);
    if (src.first) {
      src.blockX = x !== 0;
      src.blockY = y !== 0;
    }
    if (!x) src.blockX = false;
    if (!y) src.blockY = false;
    move(src, src.blockX ? 0 : x, src.blockY ? 0 : y);
    for (const { action, indices } of groups) {
      let active = false;
      for (const i of indices) {
        if (isDown(snapshot.buttons?.[i])) {
          if (src.first) src.blocked.add(i);
          if (!src.blocked.has(i)) active = true;
        } else if (src.blocked.size) src.blocked.delete(i);
      }
      change(src, action, active);
    }
    src.first = false;
  }

  function handoff() {
    pending.length = 0;
    clearEdges();
    counts.clear();
    frame.held.clear();
    frame.x = frame.y = 0;
    dirty = false;
    for (const src of keyboard.values()) {
      if (src.held.size) src.blocked = true;
      src.held.clear();
    }
    for (const id of touches.keys()) blockedTouches.add(id);
    touches.clear();
    for (const [index, src] of pads) {
      src.held.clear();
      src.first = true;
      src.x = src.y = 0;
      stop(index);
    }
  }

  function peek() {
    if (consumed) clearEdges();
    if (dirty) {
      let x = Number(frame.held.has("right")) - Number(frame.held.has("left"));
      let y = Number(frame.held.has("down")) - Number(frame.held.has("up"));
      for (const src of pads.values()) {
        x = strongest(x, src.x);
        y = strongest(y, src.y);
      }
      for (const src of touches.values()) {
        x = strongest(x, src.x);
        y = strongest(y, src.y);
      }
      frame.x = x;
      frame.y = y;
      dirty = false;
    }
    return frame;
  }

  function update() {
    const result = peek();
    if (pending.length) {
      consumed = true;
      pending.length = 0;
    }
    return result;
  }

  return {
    key, touch, cancelTouch, pad, disconnect, peek, update, handoff,
    blur() { if (!blurred) { blurred = true; handoff(); } },
    focus() { blurred = false; },
    pause() { if (!paused) { paused = true; handoff(); } },
    resume() { paused = false; },
  };
}
