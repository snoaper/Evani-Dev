// Shoots the frames for the Mechanics page pictures (one per starter mechanic) by running the
// existing automatic run (tools/mechanics/mech-run.mjs) once per mechanic at 1600x900, a frame
// every second of its own script. It adds nothing to the engine: the pictures are the real
// render of the starter on its test zone with its own camera. Pick one frame per mechanic by eye
// and copy it to .evani/shots/mechanics-cards/<id>.png.
//
//   node tools/studio/mechanic-cards.mjs [id ...]   (default: every built starter, in the catalogue's order)
//        [--work <folder>]    (default .evani/tmp/mechanics-cards; frames in <work>/<id>/, builds in <work>/dist/<id>/)
//        [--size 1600x900] [--every-s 1]
//
// Mechanics already shot (their run.json is there) are skipped; delete the folder to shoot again. A catalogue row with no
// code yet ("status": "awaiting round 1", no crate feature) has nothing to shoot: it is named and skipped, not counted as failed.
// One mechanic at a time (one capture on the graphics card). Start it through run-low:
//   CARGO_BUILD_JOBS=1 node <run-low.mjs> node tools/studio/mechanic-cards.mjs
import { spawnSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { crateFeatures } from "../mechanics/mech-check.mjs";

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");
const argv = process.argv.slice(2);
const opt = (k, d) => { const i = argv.indexOf("--" + k); return i >= 0 && argv[i + 1] ? argv[i + 1] : d; };
const skipValues = new Set(["--work", "--size", "--every-s"].flatMap((k) => { const i = argv.indexOf(k); return i >= 0 ? [argv[i + 1]] : []; }));
const named = argv.filter((a) => !a.startsWith("--") && !skipValues.has(a));
const work = resolve(opt("work", join(ROOT, ".evani", "tmp", "mechanics-cards")));
const size = opt("size", "1600x900");
const every = opt("every-s", "1");
const catalogue = JSON.parse(readFileSync(join(ROOT, "catalog", "mechanics", "mechanics.json"), "utf8"));
const built = crateFeatures(readFileSync(join(ROOT, "crates", "evani-mechanics", "Cargo.toml"), "utf8"));
const all = (catalogue.mechanics || catalogue.starters || []).map((m) => m.id);
const waiting = (named.length ? named : all).filter((id) => all.includes(id) && !built.includes(id));
for (const id of waiting) console.log(`mechanic-cards: ${id}: not built yet (awaiting its round-1 build), nothing to shoot`);
const ids = (named.length ? named : all).filter((id) => !waiting.includes(id));
if (!ids.length) { console.error("mechanic-cards: no built mechanics to shoot"); process.exit(2); }

let failed = 0;
for (const id of ids) {
  const out = join(work, id);
  if (existsSync(join(out, "run.json"))) { console.log(`mechanic-cards: ${id}: already shot, skipping`); continue; }
  console.log(`mechanic-cards: ${id}: building and playing (${size}, a frame every ${every} s)`);
  const r = spawnSync(process.execPath, [join(ROOT, "tools", "mechanics", "mech-run.mjs"), "--mechanic", id, "--out", out, "--dist", join(work, "dist", id), "--size", size, "--every-s", every], { cwd: ROOT, stdio: "inherit", windowsHide: true });
  console.log(`mechanic-cards: ${id}: mech-run exit ${r.status}`);
  if (r.status !== 0 && r.status !== 1) failed++;
}
console.log(`mechanic-cards: done, ${failed} without a run`);
process.exit(failed ? 1 : 0);
