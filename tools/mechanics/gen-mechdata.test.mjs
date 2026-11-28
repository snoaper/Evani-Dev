// Tests for the tab's copy of the starter mechanics (tools/mechanics/gen-mechdata.mjs).
// Run: node --test tools/mechanics/gen-mechdata.test.mjs
import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { mechData, mechDataJs, specHash, catalogueText, CATALOGUE, CRATE_TOML, OUT } from "./gen-mechdata.mjs";

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");
const CAT = JSON.stringify({
  format: "evani-mechanics/1",
  review: { kind: "code", checks: [{ id: "run", what: "It runs." }, { id: "rules", what: "Rules hold." }] },
  scenes: { shared: "the zone" },
  mechanics: [
    { id: "explore", name: "Explore", group: "On foot", stage: 1, summary: "Walk.", feature: "evani-mechanics/explore", scene: "shared", placeholder: "biped", controls: ["W: move"], spec: ["a", "b"], run: { moved_m: 8, boxes_knocked: 1, landed_on_box: true } },
    { id: "flight", name: "Flight", group: "Air", stage: 2, summary: "Fly.", feature: "evani-mechanics/flight", scene: "shared", placeholder: "plane", controls: ["W: pitch"], spec: ["c", "d"], run: { moved_m: 60, boxes_knocked: 1, landed_on_box: false } },
  ],
});
const TOML = "[package]\nname = \"evani-mechanics\"\n[features]\ndefault = []\nexplore = []\nall = [\"explore\"]\n[dependencies]\n";

test("every catalogue mechanic is listed, built or not, with its source file and spec hash", () => {
  const d = mechData(CAT, TOML);
  assert.deepEqual(d.mechanics.map((m) => [m.id, m.built, m.source]), [["explore", true, "crates/evani-mechanics/src/explore.rs"], ["flight", false, "crates/evani-mechanics/src/flight.rs"]]);
  assert.deepEqual(d.built, ["explore"]);
  assert.deepEqual(d.review, { kind: "code", checks: [{ id: "run", what: "It runs." }, { id: "rules", what: "Rules hold." }] });
  assert.match(d.mechanics[0].spec_sha256, /^[0-9a-f]{64}$/);
  assert.match(d.catalogue_sha256, /^[0-9a-f]{64}$/);
});

test("the spec hash changes with a spec line, a run mark or a review check, and with nothing else", () => {
  const cat = JSON.parse(CAT), [m] = cat.mechanics, checks = cat.review.checks;
  const h = specHash(m, checks);
  assert.equal(specHash({ ...m, name: "Other name", summary: "Other words.", controls: ["X"] }, checks), h, "the name, the summary and the controls are not what a review holds the code to");
  assert.notEqual(specHash({ ...m, spec: ["a", "b changed"] }, checks), h);
  assert.notEqual(specHash({ ...m, run: { ...m.run, moved_m: 9 } }, checks), h);
  assert.notEqual(specHash(m, [{ id: "run", what: "It runs twice." }, checks[1]]), h);
});

test("a checkout with CRLF line ends hashes the catalogue the same", () => {
  const lf = "{\n  \"a\": 1\n}\n";
  assert.equal(catalogueText(lf.replace(/\n/g, "\r\n")), lf);
  const pretty = JSON.stringify(JSON.parse(CAT), null, 2) + "\n", crlf = (s) => s.replace(/\n/g, "\r\n");
  const a = mechData(pretty, TOML), b = mechData(crlf(pretty), crlf(TOML));
  assert.equal(b.catalogue_sha256, a.catalogue_sha256);
  assert.deepEqual(b.built, a.built);
});

test("the file is one assignment to window.ASMECH that reads back as the data", () => {
  const d = mechData(CAT, TOML), js = mechDataJs(d);
  assert.match(js, /^\/\* Evani\.commons starter mechanics: written by tools\/mechanics\/gen-mechdata\.mjs/);
  const window = {};
  new Function("window", js)(window);
  assert.deepEqual(window.ASMECH, d);
});

test("this checkout's mechdata.js is what the catalogue and the crate give", () => {
  const want = mechDataJs(mechData(readFileSync(join(ROOT, CATALOGUE), "utf8"), readFileSync(join(ROOT, CRATE_TOML), "utf8")));
  const have = readFileSync(join(ROOT, OUT), "utf8").replace(/\r\n/g, "\n");
  assert.equal(have, want, OUT + " is out of date: run `node tools/mechanics/gen-mechdata.mjs`");
});
