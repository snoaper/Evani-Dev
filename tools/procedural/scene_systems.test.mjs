// node --test tools/procedural/scene_systems.test.mjs: the staged scene systems (catalog/procedural/scene_systems.json).
import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { mergeStaged, stagedAssets, allProblems, composePrompts, promote, formatStaged, SS } from "./scene_systems.mjs";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..", "..");
const rd = p => JSON.parse(fs.readFileSync(path.join(ROOT, p), "utf8"));
const live = () => ({ lib: rd("catalog/procedural/library.json"), blocks: rd("catalog/procedural/blocks.json"), rc: rd("catalog/procedural/ref_classes.json") });
const mats = rd("catalog/materials/materials.json");
const staged = () => rd(SS);

test("the staged scenes keep every rule of the live catalogue, and their prompt drafts are current", () => {
  const L = live(), S = staged();
  assert.deepEqual(allProblems(L, S, mats), []);
  assert.equal(fs.readFileSync(path.join(ROOT, SS), "utf8").replace(/\r\n/g, "\n"), formatStaged(Object.assign({}, S, { prompts: composePrompts(L, S) })));
});

test("the owner's scenes and the extras are all staged, each a scene with a tree", () => {
  const S = staged(), want = ["village", "town", "city", "industrial", "commercial", "rural", "fantasy-castle", "park", "theme-park", "race-track", "space", "solar-system", "underwater",
    "suburbs", "harbour", "airport", "forest", "desert", "arctic", "underground-mine", "ruined-city", "home-interior", "shop-interior", "office-interior", "dungeon"];
  for (const id of want) {
    const k = "scenes-" + id;
    assert.ok(S.blocks.landscapes[k], k + " is staged");
    assert.ok(S.blocks.needs[k].length >= 3, k + " has its blocks");
    assert.ok(S.prompts[k].photoreal && S.prompts[k].other.includes("{style}"), k + " has its prompt drafts");
  }
  assert.equal(Object.keys(S.blocks.landscapes).length, want.length);
});

test("nothing staged is started: every staged asset is todo with no rounds, and every prompt is an uncertified draft", () => {
  const S = staged();
  for (const [k, { entry }] of stagedAssets(S)) {
    assert.equal(entry.status, "todo", k);
    assert.equal(entry.realism, undefined, k);
    assert.equal(S.prompts[k].certified, false, k);
    assert.ok(S.prompts[k].spec_lines.length >= 1 && S.prompts[k].focus, k + ": spec lines and review focus");
  }
});

test("merging never changes the live catalogue it reads", () => {
  const L = live(), before = JSON.stringify(L);
  mergeStaged(L, staged());
  assert.equal(JSON.stringify(L), before);
});

test("every scene promotes in turn into a catalogue that keeps every rule, and the staged file empties", () => {
  let L = live(), S = staged();
  const n0 = L.lib.count, total = stagedAssets(S).size, scenes = Object.keys(S.blocks.landscapes);
  for (const k of scenes) {
    const r = promote(L, S, k);
    assert.deepEqual(r.problems, [], k);
    assert.deepEqual(allProblems(r.live, r.staged, mats), [], "after promoting " + k);
    assert.ok(r.live.blocks.landscapes[k] && !r.staged.blocks.landscapes[k], k + " is live and no longer staged");
    L = r.live; S = r.staged;
  }
  // A movable prop (a vehicle: blocks.json props, rule R2) is no scene's part: what is left goes live on its own.
  const props = new Set(L.blocks.props.categories);
  for (const [k, a] of stagedAssets(S)) {
    assert.ok(props.has(a.cat), k + " is left over but is no movable prop");
    const r = promote(L, S, k);
    assert.deepEqual(r.problems, [], k);
    assert.deepEqual(allProblems(r.live, r.staged, mats), [], "after promoting " + k);
    L = r.live; S = r.staged;
  }
  assert.deepEqual(promote(L, S, "vehicles-sedans").problems.length, 1, "a live prop or a non-scene is refused");
  assert.equal(stagedAssets(S).size, 0);
  assert.equal(L.lib.count, n0 + total);
  assert.deepEqual(Object.keys(S.library.staging || {}), []);
  assert.deepEqual(Object.keys(S.ref_classes.assets), []);
});

test("promoting one scene moves only its own staged blocks", () => {
  const L = live(), S = staged(), r = promote(L, S, "scenes-dungeon");
  assert.deepEqual(r.problems, []);
  assert.deepEqual(r.moved.sort(), ["architecture-vaulted-ceilings", "props-wall-torches", "scenes-dungeon"]);
  assert.ok(stagedAssets(r.staged).has("scenes-village"));
});

test("an unknown scene is refused, and so are a duplicate name and an outdoor scene without its sky", () => {
  assert.match(promote(live(), staged(), "scenes-nowhere").problems[0], /not a staged scene/);
  const S = staged(); S.library.assets.buildings.find(a => a.id === "cottages").name = "Townhouses";
  assert.ok(allProblems(live(), S, mats).some(p => /no duplicate blocks/.test(p)));
  const S2 = staged(); S2.blocks.needs["scenes-village"] = S2.blocks.needs["scenes-village"].filter(x => x.block !== "sky-dynamic-sky-dome");
  assert.ok(allProblems(live(), S2, mats).some(p => /^R6 .*sky dome/.test(p)));
});
