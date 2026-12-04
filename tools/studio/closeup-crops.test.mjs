// Tests for closeup-crops.mjs: the close-up match evidence a round carries before its hand-in (the owner, 2026-12-03:
// "improve materials, geometry, or lighting until close-up crops align with the reference, then submit"). Cuts real
// crop pairs from synthetic pictures, writes the evidence, and checks every refusal, including a hand-in with no
// evidence at all. Run by `cargo xtask check` (commons_tests.rs) with node --test; the author guide's must-have lines
// are checked here too, so the rule can't drop out of a new author's brief.
import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { execFileSync, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { fileURLToPath } from "node:url";
import { encodePng, decodePng } from "./visual-review.mjs";
import { problemsOf, build, check, crop, FORMAT, MIN_CROPS, MAX_CROPS } from "./closeup-crops.mjs";

const HERE = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(HERE, "..", "..");
const TOOL = path.join(HERE, "closeup-crops.mjs");
const sha = (b) => createHash("sha256").update(b).digest("hex");
const made = [];
test.after(() => made.forEach((d) => fs.rmSync(d, { recursive: true, force: true })));

function picture(file, w, h, seed) {
  const px = Buffer.alloc(w * h * 4);
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) { const i = (y * w + x) * 4; px[i] = (x * 7 + seed) & 255; px[i + 1] = (y * 5 + seed) & 255; px[i + 2] = ((x ^ y) + seed) & 255; px[i + 3] = 255; }
  fs.writeFileSync(file, encodePng(w, h, px));
}

function scratch() {
  const d = fs.mkdtempSync(path.join(os.tmpdir(), "closeup-test-"));
  made.push(d);
  picture(path.join(d, "reference.png"), 320, 200, 11);
  picture(path.join(d, "round4.png"), 480, 300, 40);
  fs.writeFileSync(path.join(d, "boxes.json"), JSON.stringify([
    { region: "brick face", covers: "material", reference_box: [10, 10, 80, 60], render_box: [15, 15, 120, 90] },
    { region: "roof slate", covers: "material", reference_box: [100, 10, 80, 60], render_box: [150, 15, 120, 90] },
    { region: "window frame and sill", covers: "detail", reference_box: [200, 100, 60, 60], render_box: [300, 150, 90, 90] },
  ]));
  return d;
}

function filled(d, over = {}) {
  const r = crop({ reference: path.join(d, "reference.png"), picture: path.join(d, "round4.png"), boxes: path.join(d, "boxes.json"), height: 96 });
  const spec = JSON.parse(fs.readFileSync(r.specFile, "utf8"));
  spec.crops.forEach((c) => { c.verdict = "match"; });
  spec.changes = ["Raised the mortar joints 2 mm and darkened them to the reference's value"];
  spec.reused = ["Kept rc_stone variant 9 for the sill: its grain size matches the reference crop"];
  spec.outcome = "matched";
  Object.assign(spec, over);
  fs.writeFileSync(r.specFile, JSON.stringify(spec, null, 2));
  return r.specFile;
}

test("crop cuts one reference|render pair per box, at one height, beside the round picture", () => {
  const d = scratch();
  const r = crop({ reference: path.join(d, "reference.png"), picture: path.join(d, "round4.png"), boxes: path.join(d, "boxes.json"), height: 96 });
  assert.equal(r.files.length, 3);
  assert.deepEqual(r.files.map((f) => path.basename(f)), ["round4-crop1.png", "round4-crop2.png", "round4-crop3.png"]);
  const p = decodePng(fs.readFileSync(r.files[0]));
  assert.equal(p.height, 96);
  assert.equal(p.width, Math.round((80 * 96) / 60) + 6 + Math.round((120 * 96) / 90), "reference crop, a 6 px gap, the render crop");
  assert.ok(fs.existsSync(r.specFile));
  assert.throws(() => crop({ reference: path.join(d, "reference.png"), picture: path.join(d, "round4.png"), boxes: writeBoxes(d, [[0, 0, 400, 50]]) }), /3 to 5 boxes|outside/);
});

function writeBoxes(d, list) {
  const f = path.join(d, "bad-boxes.json");
  fs.writeFileSync(f, JSON.stringify(list.map((b) => ({ region: "x", covers: "material", reference_box: b, render_box: b }))));
  return f;
}

test("write fills every hash and writes round<N>-closeup.json; check passes it and ties it to the round picture", () => {
  const d = scratch();
  const spec = filled(d);
  const { ev, problems } = build(spec);
  assert.deepEqual(problems, []);
  assert.equal(ev.format, FORMAT);
  assert.equal(ev.picture_sha256, sha(fs.readFileSync(path.join(d, "round4.png"))));
  assert.equal(ev.reference_sha256, sha(fs.readFileSync(path.join(d, "reference.png"))));
  const out = execFileSync(process.execPath, [TOOL, "write", "--spec", spec, "--json"], { encoding: "utf8" });
  assert.deepEqual(JSON.parse(out.trim().split("\n").pop()), { ok: true, problems: [] });
  const file = path.join(d, "round4-closeup.json");
  assert.deepEqual(check(file, path.join(d, "round4.png")), []);
  // Another round's picture: the crops were not cut from it.
  picture(path.join(d, "round5.png"), 480, 300, 99);
  assert.match(check(file, path.join(d, "round5.png")).join(), /another picture/);
  // A crop file changed after the evidence was written.
  fs.appendFileSync(path.join(d, "round4-crop2.png"), Buffer.from([0]));
  assert.match(check(file).join(), /crop 2 file round4-crop2\.png is not the crop/);
});

test("a hand-in with no close-up evidence is sent back (exit 2 with the reason), never passed", () => {
  const d = scratch();
  const missing = path.join(d, "round4-closeup.json");
  const r = spawnSync(process.execPath, [TOOL, "check", missing, "--json"], { encoding: "utf8" });
  assert.equal(r.status, 2);
  assert.equal(JSON.parse(r.stdout.trim().split("\n").pop()).ok, false);
  assert.match(r.stderr, /can't be read/);
  assert.deepEqual(problemsOf(null), ["the close-up evidence is not a JSON object"]);
  assert.match(problemsOf({ format: FORMAT, round: 4 }).join("; "), /crops is missing.*changes is missing.*outcome is null/);
});

test("the rules: 3 to 5 crops, a material and a detail crop, verdicts, one-line notes, matched only when nothing differs", () => {
  const d = scratch();
  const base = build(filled(d)).ev;
  const p = (over) => problemsOf({ ...base, ...over }, { dir: d }).join("; ");
  assert.equal(p({}), "");
  assert.match(p({ crops: base.crops.slice(0, 2) }), new RegExp(`2 crop\\(s\\) \\(${MIN_CROPS} to ${MAX_CROPS}\\)`));
  assert.match(p({ crops: [...base.crops, ...base.crops].map((c, i) => ({ ...c, file: c.file + i })) }), /6 crop\(s\)/);
  assert.match(p({ crops: base.crops.map((c) => ({ ...c, covers: "material" })) }), /no crop covers the most detailed part/);
  assert.match(p({ crops: base.crops.map((c) => ({ ...c, covers: "detail" })) }), /no crop covers a main material/);
  assert.match(p({ crops: base.crops.map((c, i) => (i ? c : { ...c, verdict: "fine" })) }), /crop 1 verdict is "fine"/);
  assert.match(p({ crops: base.crops.map((c, i) => (i ? c : { ...c, render_box: [0, 0, 8, 8] })) }), /crop 1 render_box is 8x8/);
  assert.match(p({ changes: [] }), /changes has 0 line/);
  assert.match(p({ changes: ["one\ntwo"] }), /changes line 1 is more than one line/);
  assert.match(p({ changes: ["x".repeat(201)] }), /201 characters/);
  const differs = base.crops.map((c, i) => (i ? c : { ...c, verdict: "differs" }));
  assert.match(p({ crops: differs }), /outcome is matched but a crop still differs.*remaining_differences is empty/);
  assert.match(p({ crops: differs, outcome: "best-effort" }), /remaining_differences is empty.*stopped_because is missing/);
  assert.equal(p({ crops: differs, outcome: "best-effort", remaining_differences: ["Brick crop: mortar still 8% too light"], stopped_because: "Round 6 of 6; finer mortar needs more triangles than the 100,000 budget" }), "");
  assert.match(p({ format: "closeup/0" }), /format is "closeup\/0"/);
});

test("the author's must-have brief lines carry the close-up rule (pasted into every new author's launch prompt)", () => {
  const guide = fs.readFileSync(path.join(ROOT, "docs", "ASSET_STUDIO_GUIDE.md"), "utf8");
  const a = guide.indexOf("<!-- launch-summary:author -->"), b = guide.indexOf("<!-- launch-summary-optional -->", a);
  const must = guide.slice(a, b);
  assert.match(must, /Close-up match before hand-in/);
  assert.match(must, /only where (it|they) truly match/);
  assert.match(must, /3 to 5 close-up crops/);
  assert.match(must, /closeup-crops\.mjs/);
  assert.match(must, /best-effort/);
  const r = guide.indexOf("<!-- launch-summary:reviewer -->"), rb = guide.indexOf("<!-- launch-summary-optional -->", r);
  assert.match(guide.slice(r, rb), /close-up crops/i, "the reviewer's must-have lines read the crops too");
});
