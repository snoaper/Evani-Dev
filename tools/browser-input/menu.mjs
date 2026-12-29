// The host owns focus, scrolling and input sources. These helpers only read snapshots.
function box(r) {
  if (!r || r.hidden || r.disabled) return null;
  const left = r.left ?? r.x, top = r.top ?? r.y;
  const right = r.right ?? left + r.width, bottom = r.bottom ?? top + r.height;
  if (![left, top, right, bottom].every(Number.isFinite) || right <= left || bottom <= top) return null;
  return { left, top, right, bottom, x: (left + right) / 2, y: (top + bottom) / 2 };
}

/** Return the next enabled index, or -1 at a boundary. Positive y points down. */
export function nextMenuIndex(boxes, from, x, y) {
  if (Math.abs(x) + Math.abs(y) !== 1 || !Number.isInteger(x) || !Number.isInteger(y)) return -1;
  const here = box(boxes[from]);
  let best = -1, cost = Infinity;
  for (let i = 0; i < boxes.length; ++i) {
    if (i === from) continue;
    const item = box(boxes[i]);
    if (!item) continue;
    if (!here) return i;
    const dx = item.x - here.x, dy = item.y - here.y;
    const forward = dx * x + dy * y;
    if (forward <= 0) continue;
    // Different fonts can shift centres within one row. Move sideways only
    // within that row. A vertical move may enter a staggered or partial row.
    if (x && (item.top >= here.bottom || item.bottom <= here.top)) continue;
    if (y && item.top < here.bottom && item.bottom > here.top &&
        (item.left >= here.right || item.right <= here.left)) continue;
    const gap = x ? 0 : Math.max(0, item.left - here.right, here.left - item.right);
    const score = forward + 3 * gap + 0.3 * Math.abs(x ? dy : dx);
    if (score < cost) {
      best = i;
      cost = score;
    }
  }
  return best;
}

function actions(frame) {
  const down = name => frame.held?.has(name) || frame.pressed?.has(name);
  // The default controls map the south button and Space to jump.
  return (down("confirm") || down("jump") ? 1 : 0) |
    (down("back") ? 2 : 0) | (down("pause") ? 4 : 0);
}

function axis(frame, key, plus, minus) {
  const value = frame[key];
  if (Number.isFinite(value) && value !== 0) return value;
  // A digital tap can finish between two samples. Held opposites cancel.
  if (frame.held?.has(plus) || frame.held?.has(minus))
    return Number(frame.held.has(plus)) - Number(frame.held.has(minus));
  return Number(!!frame.pressed?.has(plus)) - Number(!!frame.pressed?.has(minus));
}

/** One menu action per host frame. Timings use elapsed milliseconds. */
export function createMenuNavigation({
  delayMs = 420, repeatMs = 140, maxFrameMs = 50, threshold = 0.55, release = 0.35,
} = {}) {
  if (![delayMs, repeatMs, maxFrameMs].every(n => Number.isFinite(n) && n > 0))
    throw new RangeError("Menu timings must be positive milliseconds");
  if (![threshold, release].every(Number.isFinite) || release < 0 || release >= threshold || threshold > 1)
    throw new RangeError("Expected 0 <= release < threshold <= 1");
  let horizontal = 0, vertical = 0, remaining = 0, held = 0, blocked = false;

  function reset(frame = {}) {
    held = actions(frame);
    horizontal = vertical = remaining = 0;
    blocked = Math.max(Math.abs(axis(frame, "x", "right", "left")),
      Math.abs(axis(frame, "y", "down", "up"))) > release;
  }

  function step(elapsedMs, frame = {}) {
    if (!Number.isFinite(elapsedMs) || elapsedMs < 0) throw new RangeError("Expected elapsed milliseconds");
    const down = actions(frame), fresh = down & ~held;
    held = down;
    const out = { x: 0, y: 0, confirm: false, back: false, pause: false };
    const x = axis(frame, "x", "right", "left"), y = axis(frame, "y", "down", "up");
    const ax = Math.abs(x), ay = Math.abs(y);
    if (Math.max(ax, ay) <= release) {
      horizontal = vertical = 0;
      blocked = false;
    }
    if (fresh) {
      if (fresh & 4) out.pause = true;
      else if (fresh & 2) out.back = true;
      else out.confirm = true;
      remaining = delayMs;
      return out;
    }
    if (blocked) return out;

    // Hold the previous direction through small fluctuations around a diagonal.
    let dx = horizontal, dy = vertical;
    const along = x * dx + y * dy, across = dx ? ay : ax;
    if (along <= release || across > along + threshold - release) {
      if (Math.max(ax, ay) < threshold) {
        horizontal = vertical = 0;
        return out;
      }
      dx = ax > ay ? Math.sign(x) : 0;
      dy = dx ? 0 : Math.sign(y);
    }
    if (dx !== horizontal || dy !== vertical) {
      horizontal = dx;
      vertical = dy;
      remaining = delayMs;
    } else {
      remaining -= Math.min(maxFrameMs, elapsedMs);
      if (remaining > 0) return out;
      remaining = repeatMs;
    }
    out.x = dx;
    out.y = dy;
    return out;
  }

  return { step, reset };
}

/** Text for standard gamepad slots 0, 1 and 9, including spoken button names. */
export function menuLabels(id = "") {
  const label = typeof id === "string" ? id.trim() : "";
  if (/057e|nintendo|joy-con/i.test(label))
    return { kind: "nintendo", confirm: "B", back: "A", pause: "+", confirmName: "B", backName: "A" };
  if (!/045e|xbox|xinput/i.test(label) && /054c|sony|playstation|dual ?(sense|shock)|^wireless controller\b/i.test(label))
    return { kind: "ps", confirm: "✕", back: "○", pause: "Options", confirmName: "Cross", backName: "Circle" };
  return { kind: "xbox", confirm: "A", back: "B", pause: "Menu", confirmName: "A", backName: "B" };
}
