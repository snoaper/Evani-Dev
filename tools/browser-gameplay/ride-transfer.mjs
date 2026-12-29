// Optional browser gameplay module. Route coordinates increase toward the landing.
// A host supplies the current world-space feet anchors after each simulation tick.
function finite(name, value) {
  if (!Number.isFinite(value)) throw new RangeError(name + " must be finite");
  return value;
}

function flag(name, value) {
  if (typeof value === "boolean") return value;
  if (value === 0 || value === 1) return Boolean(value);
  throw new TypeError(name + " must be a boolean or 0/1");
}

function anchor(name, point) {
  return {
    x: finite(name + ".x", point?.x),
    y: finite(name + ".y", point?.y),
    z: finite(name + ".z", point?.z),
  };
}

function sample(from, to, height, t) {
  if (t === 0) return from;
  if (t === 1) return to;
  // Use both live anchors. A moving deck can change height or turn during flight.
  const u = 1 - t;
  return anchor("position", {
    x: u * from.x + t * to.x,
    y: u * from.y + t * to.y + (4 * t * u) * height,
    z: u * from.z + t * to.z,
  });
}

// Keep the round-off from one tick for the next addition. Repeated 1/60 s
// ticks must end a three-second flight on tick 180, and likewise for buffers.
function advance(value, amount, error) {
  const delta = amount - error;
  const next = value + delta;
  return [next, (next - value) - delta];
}

// Fraction of a forward step at which the route crossed the leading edge.
function crossing(before, after, edge) {
  const span = after - before;
  if (Number.isFinite(span)) return (edge - before) / span;
  return (edge / 2 - before / 2) / (after / 2 - before / 2);
}

/**
 * One independently resettable transfer. All times are in seconds.
 * Pass pressed for a latched tap, or held alone for rising-edge detection.
 * See ride-transfer.md for event, buffering and reset semantics.
 */
export function createRideTransfer({
  open, close, rewind = open, duration = 0.6, height = 1.8, buffer = 0.12,
  enabled = true,
} = {}) {
  finite("open", open);
  finite("close", close);
  finite("rewind", rewind);
  const available = flag("enabled", enabled);
  if (open > close) throw new RangeError("open must be at or before close");
  if (rewind > close) throw new RangeError("rewind must allow another approach");
  if (finite("duration", duration) <= 0) throw new RangeError("duration must be positive");
  if (finite("height", height) < 0) throw new RangeError("height cannot be negative");
  if (finite("buffer", buffer) < 0) throw new RangeError("buffer cannot be negative");

  let phase = "approach", previous, down = false, remaining = 0, elapsed = 0;

  // The buffer and the flight never run at the same time.
  let error = 0;

  function reset({ distance, held = down } = {}) {
    if (distance !== undefined) finite("distance", distance);
    const latched = flag("held", held);
    phase = "approach";
    previous = distance;
    down = latched;
    remaining = elapsed = error = 0;
  }

  function step(dt, { distance, from, to, pressed, held = false, enabled = true } = {}) {
    if (finite("dt", dt) < 0) throw new RangeError("dt cannot be negative");
    finite("distance", distance);
    const a = anchor("from", from), b = anchor("to", to);
    const active = flag("enabled", enabled) && available;
    const hold = flag("held", held);
    const tap = pressed === undefined ? hold : flag("pressed", pressed);
    const fresh = tap && !down;

    let next = phase, time = elapsed, pending = 0, jumped = false, nextError = 0;
    if (!active) {
      next = "disabled";
      time = 0;
    } else if (phase === "flight") {
      [time, nextError] = advance(elapsed, dt, error);
    } else if (phase !== "landed" && phase !== "missed") {
      const entered = previous < open && distance >= open;
      const entryTime = entered ? dt * crossing(previous, distance, open) : 0;
      // A buffered press is valid if it was live at the exact crossing, even
      // if the tick ends well past it. Also honor a tap on a skipped window.
      const buffered = entered && remaining > 0 &&
        entryTime <= remaining - error + Number.EPSILON * 8 * buffer;
      const skipped = entered && distance > close;
      if (buffered || (fresh && (skipped || (distance >= open && distance <= close)))) {
        next = "flight";
        time = buffered || skipped ? Math.min(duration, dt - entryTime) : 0;
        jumped = true;
      } else if (distance > close) {
        next = "missed";
      } else if (distance >= open) {
        next = "ready";
      } else {
        next = "approach";
        if (fresh) pending = buffer;
        else if (remaining > 0) [pending, nextError] = advance(remaining, -dt, error);
      }
    }
    // An integer number of fixed steps may sum to just below the duration.
    if (next === "flight" && time >= duration * (1 - 8 * Number.EPSILON)) {
      time = duration;
      next = "landed";
    }

    const t = time / duration;
    const position = sample(a, b, height, t);
    const landed = next === "landed" && phase !== "landed";
    const missed = next === "missed" && phase !== "missed";
    // Commit only after validating all inputs and the resulting position.
    previous = active ? distance : undefined;
    down = hold || tap;
    remaining = Math.max(0, pending);
    error = next === "flight" || remaining > 0 ? nextError : 0;
    elapsed = time;
    phase = next;
    return { phase, position, t, jumped, landed, missed, rewind: missed ? rewind : null };
  }

  return Object.freeze({ step, reset });
}
