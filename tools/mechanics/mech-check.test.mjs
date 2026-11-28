// node --test tools/mechanics/mech-check.test.mjs
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { marksProblems, sameRun, entryOf, crateFeatures } from "./mech-check.mjs";

const root = new URL("../../", import.meta.url);
const catalogue = JSON.parse(readFileSync(new URL("catalog/mechanics/mechanics.json", root), "utf8"));
const features = crateFeatures(readFileSync(new URL("crates/evani-mechanics/Cargo.toml", root), "utf8"));

const good = { mechanic: "explore", autoplay: true, done: true, ticks: 900, moved_m: 31.5, max_height_m: 1.6, boxes: 14, boxes_knocked: 2, boxes_moved: 3, landed_on_box: true, pos: [1, 0, 2], checksum: "a1b2c3d4", extra: {} };
const marks = { moved_m: 8, boxes_knocked: 1, landed_on_box: true };

test("a run that meets its marks passes", () => {
  assert.deepEqual(marksProblems("explore", marks, good), []);
});

test("each missed mark is named", () => {
  assert.match(marksProblems("explore", marks, { ...good, moved_m: 3 })[0], /moved 3\.0 m, the mark is 8 m/);
  assert.match(marksProblems("explore", marks, { ...good, boxes_knocked: 0 })[0], /knocked over 0/);
  assert.match(marksProblems("explore", marks, { ...good, landed_on_box: false })[0], /never stood on a free box/);
  assert.match(marksProblems("explore", marks, { ...good, done: false })[0], /did not reach its end/);
  assert.match(marksProblems("explore", marks, { ...good, autoplay: false })[0], /autoplay is off/);
  assert.match(marksProblems("driving", marks, good)[0], /not `driving`/);
  assert.match(marksProblems("explore", marks, { ...good, checksum: "00000000" })[0], /no checksum/);
  assert.match(marksProblems("explore", marks, { ...good, pos: [1, null, 2] })[0], /not three finite numbers/);
  assert.deepEqual(marksProblems("explore", marks, null), ["the run gave no numbers"]);
  // A mark that does not ask for a landing is not held to one.
  assert.deepEqual(marksProblems("explore", { ...marks, landed_on_box: false }, { ...good, landed_on_box: false }), []);
});

test("two runs are the same only to the letter", () => {
  const a = JSON.stringify(good);
  assert.ok(sameRun(a, a));
  assert.ok(!sameRun(a, JSON.stringify({ ...good, checksum: "a1b2c3d5" })));
  assert.ok(!sameRun("", ""));
});

test("the catalogue and the crate agree on what is built", () => {
  assert.ok(features.includes("explore") && features.includes("driving") && features.includes("rpg"), features.join(","));
  assert.ok(!features.includes("all") && !features.includes("default"));
  for (const f of features) {
    const r = entryOf(catalogue, f, features);
    assert.ok(r.entry, `${f}: ${r.error}`);
    assert.equal(r.entry.feature, `evani-mechanics/${f}`);
  }
  assert.match(entryOf(catalogue, "no-such", features).error, /not in catalog/);
  const later = catalogue.mechanics.find((m) => !features.includes(m.id));
  if (later) assert.match(entryOf(catalogue, later.id, features).error, /not built yet/);
});
