// Opt-in, in-memory replay of one player's mapped controls.update() frames.
// Store the axes and holds for a run, and the ordered edges on its first tick.
const standard = ["left", "right", "up", "down", "jump", "confirm", "back", "pause", "mute"];

function fields(value, keys, name) {
  if (!value || typeof value !== "object" || Array.isArray(value) ||
      Object.keys(value).length !== keys.length || !keys.every(k => Object.hasOwn(value, k))) {
    throw new TypeError("Invalid " + name + " fields");
  }
}

function integer(n, min, name) {
  if (!Number.isSafeInteger(n) || n < min) throw new RangeError("Invalid " + name);
  return n;
}

function policy(hz, actions) {
  if (integer(hz, 1, "hz") > 65535) throw new RangeError("Invalid hz");
  if (!Array.isArray(actions) || [...actions].some(a => typeof a !== "string" || !a)) {
    throw new TypeError("Expected an array of mapped action names");
  }
  return new Set(actions);
}

function commands(x, y, held, edges, allowed) {
  if (!Number.isFinite(x) || !Number.isFinite(y) || Math.abs(x) > 1 || Math.abs(y) > 1) {
    throw new RangeError("Axes must be finite values in [-1, 1]");
  }
  if (!Array.isArray(held) || !Array.isArray(edges)) throw new TypeError("Invalid run commands");
  const names = new Set(held);
  if (names.size !== held.length) throw new TypeError("Duplicate held action");
  for (const action of names) if (!allowed.has(action)) throw new TypeError("Unmapped held action");

  // A cancellation can silently remove a previous hold. Never infer edges
  // from the preceding tick. Transitions within one frame still alternate.
  const last = new Map(), events = [];
  for (const edge of edges) {
    fields(edge, ["action", "down"], "edge");
    const { action, down } = edge;
    if (!allowed.has(action) || typeof down !== "boolean" || last.get(action) === down) {
      throw new TypeError("Invalid action transition");
    }
    last.set(action, down);
    events.push({ action, down });
  }
  for (const [action, down] of last) {
    if (names.has(action) !== down) throw new TypeError("Edges disagree with held actions");
  }
  return { x: x || 0, y: y || 0, held: [...names], edges: events };
}

function edgeSets(edges) {
  const pressed = new Set(), released = new Set();
  for (const { action, down } of edges) (down ? pressed : released).add(action);
  return { pressed, released };
}

function sample(frame, allowed, previous) {
  fields(frame, ["x", "y", "held", "pressed", "released", "edges"], "mapped frame");
  const { x, y, held, edges } = frame;
  if (!(held instanceof Set)) throw new TypeError("Expected a held set");
  // Steady ticks reuse the previous command without allocating sets or events.
  if (previous && x === previous.x && y === previous.y &&
      Array.isArray(edges) && !edges.length && held.size === previous.held.length &&
      frame.pressed instanceof Set && frame.released instanceof Set &&
      !frame.pressed.size && !frame.released.size) {
    let i = 0;
    for (const name of held) {
      if (name !== previous.held[i]) break;
      i++;
    }
    if (i === held.size) return null;
  }
  const data = commands(x, y, [...held], edges, allowed);
  for (const [name, expected] of Object.entries(edgeSets(data.edges))) {
    const actual = frame[name];
    if (!(actual instanceof Set) || expected.size !== actual.size) throw new TypeError("Invalid " + name);
    for (const action of expected) if (!actual.has(action)) throw new TypeError("Invalid " + name);
  }
  return data;
}

function state(chapter, progress, camera) {
  integer(chapter, 0, "chapter");
  if (!Number.isFinite(progress)) throw new RangeError("Invalid progress");
  if (!Array.isArray(camera) || ![3, 6, 7].includes(camera.length) || ![...camera].every(Number.isFinite)) {
    throw new RangeError("Expected a finite camera position, optional target and field of view");
  }
  return { chapter, progress, camera: [...camera] };
}

function checkpoint(value) {
  fields(value, ["chapter", "progress", "camera"], "checkpoint");
  return state(value.chapter, value.progress, value.camera);
}

export function createInputRecorder({ hz = 60, actions = standard } = {}) {
  const allowed = policy(hz, actions), runs = [], checks = [];
  let tick = 0, paused = false;
  return Object.freeze({
    hz,
    get tick() { return tick; },
    get paused() { return paused; },
    pause() { paused = true; },
    resume() { paused = false; },
    reset() {
      runs.length = checks.length = tick = 0;
      paused = false;
    },
    record(frame, ticks = 1) {
      if (paused) return 0;
      integer(ticks, 1, "run length");
      integer(tick + ticks, 1, "tick total");
      const prev = runs.at(-1), data = sample(frame, allowed, prev);
      if (data) runs.push({ ticks, ...data });
      else prev.ticks += ticks;
      tick += ticks;
      return ticks;
    },
    checkpoint(value) {
      if (paused) return false;
      if (checks.at(-1)?.tick === tick) throw new RangeError("Duplicate checkpoint tick");
      checks.push({ tick, ...checkpoint(value) });
      return true;
    },
    toJSON() {
      return {
        version: 1, hz, ticks: tick,
        runs: runs.map(r => ({ ...r, held: [...r.held], edges: r.edges.map(e => ({ ...e })) })),
        checks: checks.map(c => ({ ...c, camera: [...c.camera] })),
      };
    },
  });
}

function parse(input, hz, allowed) {
  const data = typeof input === "string" ? JSON.parse(input) : input;
  fields(data, ["version", "hz", "ticks", "runs", "checks"], "recording");
  if (data.version !== 1) throw new RangeError("Unsupported replay version");
  if (data.hz !== hz) throw new RangeError("Replay hz differs from the simulation");
  if (!Array.isArray(data.runs) || !Array.isArray(data.checks)) throw new TypeError("Expected runs and checks");
  const ticks = integer(data.ticks, 0, "tick total"), runs = [], checks = new Map();
  let total = 0;
  for (const run of data.runs) {
    fields(run, ["ticks", "x", "y", "held", "edges"], "run");
    total += integer(run.ticks, 1, "run length");
    if (total > ticks) throw new RangeError("Run exceeds tick total");
    runs.push({ ticks: run.ticks, ...commands(run.x, run.y, run.held, run.edges, allowed) });
  }
  if (total !== ticks) throw new RangeError("Incomplete recording");
  let previous = -1;
  for (const c of data.checks) {
    fields(c, ["tick", "chapter", "progress", "camera"], "recorded checkpoint");
    if (integer(c.tick, 0, "checkpoint tick") <= previous || c.tick > ticks) {
      throw new RangeError("Checkpoint ticks must increase within the recording");
    }
    checks.set(c.tick, state(c.chapter, c.progress, c.camera));
    previous = c.tick;
  }
  return { ticks, runs, checks };
}

function difference(expected, actual, tick, tolerance) {
  const mismatch = (field, a, b) => Object.freeze({ tick, field, expected: a, actual: b });
  for (const field of ["chapter", "progress"]) {
    if (expected[field] !== actual[field]) return mismatch(field, expected[field], actual[field]);
  }
  const a = expected.camera, b = actual.camera;
  if (a.length !== b.length) return mismatch("camera.length", a.length, b.length);
  for (let i = 0; i < a.length; i++) {
    if (Math.abs(a[i] - b[i]) > tolerance) return mismatch("camera[" + i + "]", a[i], b[i]);
  }
  return null;
}

export function createInputReplay(input, { hz = 60, actions = standard, cameraTolerance = 0 } = {}) {
  if (!Number.isFinite(cameraTolerance) || cameraTolerance < 0) throw new RangeError("Invalid camera tolerance");
  const { ticks, runs, checks } = parse(input, hz, policy(hz, actions));
  let tick = 0, index = 0, offset = 0, paused = false, desync = null;
  return Object.freeze({
    hz, ticks,
    get tick() { return tick; },
    get done() { return tick === ticks; },
    get paused() { return paused; },
    get hasCheckpoint() { return checks.has(tick); },
    get desync() { return desync; },
    pause() { paused = true; },
    resume() { paused = false; },
    reset() {
      tick = index = offset = 0;
      paused = false;
      desync = null;
    },
    update() {
      if (paused || tick === ticks) return null;
      const run = runs[index];
      const edges = offset === 0 ? run.edges.map(e => ({ ...e })) : [];
      tick++;
      if (++offset === run.ticks) { index++; offset = 0; }
      return { x: run.x, y: run.y, held: new Set(run.held), ...edgeSets(edges), edges };
    },
    verify(value) {
      if (!paused && !desync && checks.has(tick)) {
        desync = difference(checks.get(tick), checkpoint(value), tick, cameraTolerance);
      }
      return desync;
    },
  });
}
