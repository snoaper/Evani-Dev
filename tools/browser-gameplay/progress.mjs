// Optional browser gameplay helpers. The host owns the save format version, storage,
// chapter rules and effects. This module never reads the clock or touches storage.
const count = value => Number.isSafeInteger(value) && value >= 0;
const id = value => count(value) || (typeof value === "string" && value.trim().length > 0);
const safe = key => key !== "__proto__" && key !== "constructor" && key !== "prototype";
const own = (object, key) => Object.getOwnPropertyDescriptor(object, key)?.value;

function record(value) {
  if (value === null || typeof value !== "object") return false;
  const proto = Object.getPrototypeOf(value);
  return proto === null || proto === Object.prototype;
}

function checkField(key, reserved) {
  if (typeof key !== "string" || !key.trim() || !safe(key) || reserved.includes(key)) {
    throw new TypeError("Invalid progress field");
  }
}

// Work on a private copy of parsed JSON. Object patches preserve sibling settings.
// Arrays replace a list as a unit. Never descend through an inherited property.
function copy(value, into) {
  if (Array.isArray(value)) return value.map(item => copy(item));
  if (!record(value)) return value;
  const result = record(into) ? into : {};
  for (const key of Object.keys(value)) {
    if (!safe(key)) continue;
    const next = own(value, key);
    if (next !== undefined) result[key] = copy(next, own(result, key));
  }
  return result;
}

/** Validate a saved count against its own optional total, never today's level size. */
export function readBest(value, field = "score") {
  checkField(field, ["time", "falls", "total"]);
  if (!record(value)) return null;
  const points = own(value, field);
  const total = own(value, "total");
  if (!count(points) || (total != null && (!count(total) || points > total))) return null;
  const best = copy(value);
  if (total == null) delete best.total;
  if (!Number.isFinite(own(best, "time")) || best.time < 0) delete best.time;
  if (!count(own(best, "falls"))) delete best.falls;
  return best;
}

/** Best count and its denominator travel together. Time and falls improve independently. */
export function mergeBest(previous, attempt, field = "score") {
  const before = readBest(previous, field);
  const now = readBest(attempt, field);
  if (!before || !now) return before ?? now;
  const winner = before[field] >= now[field] ? before : now;
  const total = own(winner, "total") ?? (before[field] === now[field] ? own(now, "total") : undefined);
  const points = winner[field];
  for (const metric of ["time", "falls"]) {
    const a = own(before, metric), b = own(now, metric);
    if (a !== undefined && b !== undefined) now[metric] = Math.min(a, b);
  }
  const best = copy(now, before);
  best[field] = points;
  if (total === undefined) delete best.total;
  else best.total = total;
  return best;
}

/** Apply a partial save to the latest stored object from the same schema version. */
export function mergeSave(stored, patch, { field = "score", unlockField = "unlocked" } = {}) {
  checkField(field, ["time", "falls", "total"]);
  const save = record(stored) ? copy(stored) : {};
  const next = record(patch) ? copy(patch) : {};
  if (unlockField !== null) {
    checkField(unlockField, ["best"]);
    const old = own(save, unlockField), current = own(next, unlockField);
    if (!count(old)) delete save[unlockField];
    if (count(current) && (!count(old) || current > old)) save[unlockField] = current;
    delete next[unlockField];
  }
  const attempts = own(next, "best");
  if (record(attempts)) {
    const best = record(own(save, "best")) ? save.best : {};
    for (const [chapter, attempt] of Object.entries(attempts)) {
      const merged = mergeBest(own(best, chapter), attempt, field);
      if (merged) best[chapter] = merged;
    }
    save.best = best;
  }
  delete next.best;
  return copy(next, save);
}

/** One bank per run. Only collect() grants credit, and only once per active pickup. */
export function createPickupBank() {
  const checkpoints = new Set();
  let collected = new Set(), saved;
  return {
    get size() { return collected.size; },
    [Symbol.iterator]() { return collected.values(); },
    has(key) { return collected.has(key); },
    collect(key) {
      if (!id(key) || collected.has(key)) return false;
      collected.add(key);
      return true;
    },
    checkpoint(key, scene = {}) {
      if (!id(key) || checkpoints.has(key)) return false;
      saved = { scene: structuredClone(scene), pickups: new Set(collected) };
      checkpoints.add(key);
      return true;
    },
    // Commit one earned reward between checkpoints without banking its neighbours.
    keep(key) {
      if (!saved || !collected.has(key) || saved.pickups.has(key)) return false;
      saved.pickups.add(key);
      return true;
    },
    restore() {
      if (!saved) return undefined;
      const scene = structuredClone(saved.scene);
      collected = new Set(saved.pickups);
      return scene;
    },
  };
}
