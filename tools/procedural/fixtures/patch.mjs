// The tiny patch the shared rule cases use (block-rules-cases.json): applied to a copy of the sound catalogue.
// { doc, op: "set" | "remove", path, value }: doc names one of the four documents (blocks, library, materials,
// ref_classes); path is /key/key/...; an array step is its index, and "-" appends (set only).
// tools/evani-guide/src/block_rules.rs has the same few lines in Rust for its unit test.
export function applyPatch(sound, patch) {
  const out = JSON.parse(JSON.stringify(sound));
  for (const p of patch || []) {
    const steps = String(p.path).split("/").slice(1);
    let at = out[p.doc];
    if (at === undefined) throw new Error(`patch: no document ${p.doc}`);
    for (const s of steps.slice(0, -1)) {
      at = Array.isArray(at) ? at[Number(s)] : at[s];
      if (at === undefined || at === null) throw new Error(`patch: ${p.doc}${p.path}: nothing at ${s}`);
    }
    const last = steps[steps.length - 1];
    if (p.op === "set") {
      if (Array.isArray(at)) { if (last === "-") at.push(p.value); else at[Number(last)] = p.value; }
      else at[last] = p.value;
    } else if (p.op === "remove") {
      if (Array.isArray(at)) at.splice(Number(last), 1); else delete at[last];
    } else throw new Error(`patch: unknown op ${p.op}`);
  }
  return out;
}
