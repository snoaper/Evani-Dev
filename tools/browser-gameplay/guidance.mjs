// Optional per-player guidance. The host owns simulation time, controls and presentation.
function flag(value, name) {
  if (typeof value !== "boolean") throw new TypeError(name + " must be a boolean");
  return value;
}

function number(value, name, low = 0, high = Infinity) {
  if (!Number.isFinite(value) || value < low || value > high) {
    throw new RangeError(name + " is out of range");
  }
  return value;
}

function key(id) {
  if ((typeof id === "string" && id.trim()) || (Number.isSafeInteger(id) && id >= 0)) return id;
  throw new TypeError("Expected a nonempty string or a nonnegative integer");
}

// Avoid requiring a spurious extra tick at the end of a decimal duration.
const remaining = (left, dt) => left - dt <= Math.min(1e-9, dt * 1e-6) ? 0 : left - dt;

/** All durations are simulation seconds. The default instance never blocks play. */
export function createGuidance({
  enabled = false, idleAfter = 0, retryDelay = 0, assistAfter = 0,
  moveThreshold = 0.25, directionPrompts = false,
} = {}) {
  flag(enabled, "enabled");
  flag(directionPrompts, "directionPrompts");
  number(idleAfter, "idleAfter");
  number(retryDelay, "retryDelay");
  if (!Number.isSafeInteger(assistAfter) || assistAfter < 0) {
    throw new RangeError("assistAfter must be a nonnegative integer");
  }
  number(moveThreshold, "moveThreshold", Number.EPSILON, 1);

  let down = false, tilted = false, lastX = 0, lastY = 0;
  let hint = null, hintLeft = 0, prompt = null, idleLeft = idleAfter;
  let retrying = false, retryLeft = 0, failures = 0, attempts = 0, tried = false;

  // A latched tap lasts at least one tick. Repeating the edge flag while held
  // must never turn one decision into several, even across prompt changes.
  function sample({ held = false, pressed = held, x = 0, y = 0 } = {}, sync = false) {
    flag(held, "held");
    flag(pressed, "pressed");
    number(x, "x", -1, 1);
    number(y, "y", -1, 1);
    const button = held || pressed;
    const press = pressed && !down;
    const magnitude = Math.hypot(x, y);
    const tilt = magnitude >= moveThreshold && !tilted;
    const moved = tilt || magnitude >= moveThreshold && Math.hypot(x - lastX, y - lastY) >= moveThreshold;
    down = button;
    // Re-arm at half the threshold so stick noise cannot answer the next prompt.
    tilted = magnitude >= moveThreshold || (!sync && tilted && magnitude > moveThreshold / 2);
    if (sync || moved || !tilted) {
      lastX = x;
      lastY = y;
    }
    return { press, tilt, moved };
  }

  function snapshot() {
    const idle = idleAfter > 0 && idleLeft === 0;
    return {
      blocked: retrying || idle || prompt !== null, idle, prompt, hint, hintLeft,
      retrying, retryLeft, failures, attempts, assisted: assistAfter > 0 && attempts >= assistAfter,
    };
  }

  function clearHint(id = hint) {
    if (hint === null || id !== hint) return false;
    hint = null;
    hintLeft = 0;
    return true;
  }

  function clearPrompt(id = prompt) {
    if (prompt === null || id !== prompt) return false;
    prompt = null;
    return true;
  }

  function checkpoint() {
    clearPrompt();
    clearHint();
    idleLeft = idleAfter;
    retrying = tried = false;
    retryLeft = failures = attempts = 0;
  }

  function reset(input) {
    if (enabled && input !== undefined) sample(input, true);
    checkpoint();
  }

  function fail({ eligible = true } = {}) {
    if (!enabled || retrying) return false;
    flag(eligible, "eligible");
    failures++;
    if (tried && eligible) attempts++;
    tried = false;
    clearHint();
    clearPrompt();
    idleLeft = idleAfter;
    retrying = true;
    retryLeft = retryDelay;
    return true;
  }

  function showHint(id, seconds) {
    if (!enabled || retrying) return false;
    key(id);
    number(seconds, "seconds", Number.EPSILON);
    if (id === hint) return false;
    hint = id;
    hintLeft = seconds;
    return true;
  }

  function requestPrompt(id) {
    if (!enabled || retrying) return false;
    if (key(id) === prompt) return false;
    prompt = id;
    idleLeft = idleAfter;
    return true;
  }

  function step(dt, input) {
    number(dt, "dt");
    const events = { active: false, pressed: false, answer: null, resumed: false, retry: false };
    if (!enabled || !dt) return { ...snapshot(), ...events };

    const { press, tilt, moved } = sample(input);
    if (retrying) {
      retryLeft = remaining(retryLeft, dt);
      retrying = retryLeft > 0;
      // The host restores its checkpoint on this tick. Discard input from the fall.
      return { ...snapshot(), ...events, blocked: true, retry: !retrying };
    }

    const active = press || moved;
    if (prompt !== null) {
      if (press || (directionPrompts && tilt)) {
        events.answer = prompt;
        clearPrompt();
        tried = events.active = true;
      }
    } else if (idleAfter && idleLeft === 0) {
      if (active) {
        idleLeft = idleAfter;
        tried = events.active = events.resumed = true;
      }
    } else {
      events.active = active;
      events.pressed = press;
      tried ||= active;
      const elapsed = idleAfter && !active ? Math.min(idleLeft, dt) : dt;
      idleLeft = active ? idleAfter : remaining(idleLeft, dt);
      if (hint !== null) {
        hintLeft = remaining(hintLeft, elapsed);
        if (!hintLeft) clearHint();
      }
    }
    return { ...snapshot(), ...events };
  }

  return {
    reset, checkpoint, step, fail, showHint, clearHint, requestPrompt, clearPrompt, snapshot,
    sync(input) { if (enabled) sample(input, true); },
  };
}
