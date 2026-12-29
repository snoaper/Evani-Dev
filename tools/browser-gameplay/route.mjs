// Optional browser gameplay. Coordinates are metres, angles are radians.
// No world, renderer, chapter data or clock is needed to sample a route.
function finite(value, name) {
  if (!Number.isFinite(value)) throw new RangeError(name + " must be finite");
  return value;
}

function mix(a, b, t) {
  return a + (b - a) * t;
}

function fork({ split, end, span, rise = 0 }) {
  finite(split, "split");
  finite(end, "end");
  finite(span, "span");
  finite(rise, "rise");
  if (!(end > split) || !Number.isFinite(end - split)) {
    throw new RangeError("branch end must follow split");
  }
  return { split, end, span, rise };
}

// A compact detour with zero offset, slope and second derivative at both joins.
// The analytical slope also steers a rider or camera through the turn.
function profile(d, start, end, amplitude) {
  if (!amplitude || d <= start || d >= end) return { offset: 0, change: 0 };
  const v = (d - start) / (end - start);
  const h = 4 * v * (1 - v);
  const change = 12 * amplitude * h * h * (1 - 2 * v) / (end - start);
  return { offset: amplitude * h * h * h, change: finite(change, "branch slope") };
}

/** Standalone fork profile for hosts with their own centreline or flight path. */
export function sampleBranch(distance, branch, choice = 1) {
  const { split, end, span } = fork(branch);
  return profile(finite(distance, "distance"), split, end, span * finite(choice, "choice"));
}

/** Sample the curve once per metre at its midpoint, as in the adventure trails. */
export function createRoute({
  length, curve = () => ({}), direction = 1, before = 48, after = 160, branch,
} = {}) {
  if (finite(length, "length") <= 0) throw new RangeError("length must be positive");
  if (direction !== 1 && direction !== -1) throw new RangeError("direction must be 1 or -1");
  if (typeof curve !== "function") throw new TypeError("curve must be a function");
  for (const n of [before, after]) {
    if (!Number.isSafeInteger(n) || n < 0) throw new RangeError("padding must be whole, nonnegative metres");
  }
  const path = branch == null ? null : fork(branch);
  if (path && (path.split < 0 || path.end > length)) throw new RangeError("branch outside route");

  // Five doubles per station. Bound accidental allocations before calling game code.
  const last = before + (after ? Math.floor(length + after) : Math.ceil(length));
  if (last > 1_000_000) throw new RangeError("route exceeds one million metres including padding");
  const table = new Float64Array((last + 1) * 5);
  for (let i = 0; i < before; i++) table[5 * i + 2] = i - before;

  // A fork needs the length of a sloping metre measured on the ground.
  // Allocate that extra column only when a fork and planar rise coexist.
  let lengths;
  let x = 0, y = 0, z = 0, yaw = 0;
  for (let i = before + 1; i <= last; i++) {
    const segment = curve(i - before - 0.5);
    if (!segment || typeof segment !== "object") throw new TypeError("curve must return a segment");
    const { turn = 0, drop, rise } = segment;
    const next = yaw - finite(turn, "turn");
    const middle = finite((yaw + next) / 2, "heading");
    let pitch;
    if (rise !== undefined) {
      if (drop !== undefined) throw new RangeError("A segment cannot specify both rise and drop");
      // A horizontal metre stays a metre on the map, even on a hill.
      pitch = -Math.atan(finite(rise, "rise"));
      x += Math.sin(middle);
      z += Math.cos(middle);
      y = finite(y + rise, "height");
      if (path && rise) {
        lengths ??= new Float64Array(last + 1).fill(1);
        lengths[i] = Math.hypot(1, rise);
      }
    } else {
      pitch = Math.atan(drop === undefined ? 0 : finite(drop, "drop"));
      x += Math.sin(middle) * Math.cos(pitch);
      z += Math.cos(middle) * Math.cos(pitch);
      y -= Math.sin(pitch);
    }
    yaw = next;
    const k = i * 5;
    table[k] = x;
    table[k + 1] = y;
    table[k + 2] = z;
    table[k + 3] = yaw;
    table[k + 4] = pitch;
  }

  // Keep the original adventure's upper guard in the camera run-out. A route
  // with no run-out still includes its complete final metre.
  const limit = after ? Math.max(before + length, last + 1 - 1.001) : before + length;
  const rate = i => {
    const a = Math.max(0, i - 1), b = Math.min(last, i + 1);
    return (table[5 * b + 3] - table[5 * a + 3]) / (b - a);
  };

  function center(distance, side = 0, choice = 0) {
    finite(distance, "distance");
    finite(side, "side");
    finite(choice, "choice");
    const u = Math.min(limit, Math.max(0, distance + before));
    const i = Math.floor(u), j = Math.min(i + 1, last), t = u - i;
    const a = 5 * i, b = 5 * j;
    let px = mix(table[a], table[b], t);
    let py = mix(table[a + 1], table[b + 1], t);
    let pz = mix(table[a + 2], table[b + 2], t);
    let heading = mix(table[a + 3], table[b + 3], t);
    let pitch = mix(table[a + 4], table[b + 4], t);

    if (path && choice && distance > path.split && distance < path.end) {
      const { split, end, span, rise } = path;
      const lateral = profile(distance, split, end, span * choice);
      const vertical = profile(distance, split, end, rise * choice);
      px -= Math.cos(heading) * lateral.offset;
      pz += Math.sin(heading) * lateral.offset;
      py += vertical.offset;
      // A turn shortens the inside lane. Interpolate the rate at adjacent
      // stations to keep the branch heading continuous at metre boundaries.
      const scale = lengths ? mix(lengths[i], lengths[j], t) : 1;
      const along = scale * Math.cos(pitch) + lateral.offset * mix(rate(i), rate(j), t);
      if (!(along > 0)) throw new RangeError("branch turns back on itself");
      heading -= Math.atan2(lateral.change, along);
      pitch = Math.atan2(scale * Math.sin(pitch) - vertical.change, Math.hypot(along, lateral.change));
    }
    px -= Math.cos(heading) * side;
    pz += Math.sin(heading) * side;
    if (direction === -1) {
      px = -px;
      pz = -pz;
      heading += Math.PI;
    }
    return { x: finite(px, "x"), y: finite(py, "y"), z: finite(pz, "z"), yaw: heading, pitch };
  }
  return Object.freeze({ length, center });
}
