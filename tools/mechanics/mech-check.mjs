// The pass rules of a starter mechanic's automatic run (docs/MECHANICS.md),
// shared by the headless viewport run (mech-run.mjs) and its test.
//
// A run is the telemetry object the mechanics zone publishes
// (crates/evani-mechanics/src/telemetry.rs `Telemetry::json`); the marks are
// the mechanic's `run` in catalog/mechanics/mechanics.json.

/** Every way `run` misses the mechanic's marks (none: it passes). */
export function marksProblems(id, marks, run) {
  const out = [];
  if (!run || typeof run !== "object") return ["the run gave no numbers"];
  if (run.mechanic !== id) out.push(`the run is of \`${run.mechanic}\`, not \`${id}\``);
  if (run.autoplay !== true) out.push("the numbers are not from the automatic run (autoplay is off)");
  if (run.done !== true) out.push("the script did not reach its end");
  const n = (v) => (typeof v === "number" && Number.isFinite(v) ? v : 0);
  if (n(run.moved_m) < n(marks.moved_m)) out.push(`moved ${n(run.moved_m).toFixed(1)} m, the mark is ${marks.moved_m} m`);
  if (n(run.boxes_knocked) < n(marks.boxes_knocked)) out.push(`knocked over ${n(run.boxes_knocked)} box(es), the mark is ${marks.boxes_knocked}`);
  if (marks.landed_on_box === true && run.landed_on_box !== true) out.push("never stood on a free box, and the mark asks for it");
  if (!Array.isArray(run.pos) || run.pos.length !== 3 || !run.pos.every((v) => typeof v === "number" && Number.isFinite(v))) out.push("the player's place is not three finite numbers");
  if (typeof run.checksum !== "string" || run.checksum === "00000000") out.push("no checksum of where everything ended");
  return out;
}

/** Whether two runs ended the same to the bit: the same JSON text. */
export function sameRun(a, b) {
  return typeof a === "string" && a.length > 0 && a === b;
}

/** The catalogue entry of `id`, or a plain reason there is none to run. */
export function entryOf(catalogue, id, features) {
  const m = (catalogue.mechanics || []).find((x) => x.id === id);
  if (!m) return { error: `\`${id}\` is not in catalog/mechanics/mechanics.json (it has: ${(catalogue.mechanics || []).map((x) => x.id).join(", ")})` };
  if (features && !features.includes(id)) return { error: `\`${id}\` is in the catalogue but not built yet: crates/evani-mechanics has no \`${id}\` feature (built: ${features.join(", ")})` };
  if (!m.run) return { error: `\`${id}\` has no run marks in the catalogue` };
  return { entry: m };
}

/** The starter features of crates/evani-mechanics/Cargo.toml (its `[features]` keys but `default` and `all`). */
export function crateFeatures(cargoToml) {
  const out = [];
  let inside = false;
  for (const line of cargoToml.split(/\r?\n/)) {
    const t = line.trim();
    if (t.startsWith("[")) { inside = t === "[features]"; continue; }
    if (!inside) continue;
    const m = /^([a-z][a-z0-9-]*)\s*=/.exec(t);
    if (m && m[1] !== "default" && m[1] !== "all") out.push(m[1]);
  }
  return out;
}
