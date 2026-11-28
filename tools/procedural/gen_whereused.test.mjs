// node --test tools/procedural/gen_whereused.test.mjs
import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { catalogueIndex, tomlLists, cargoProcedural, usesOf, buildIndex, collect, render } from "./gen_whereused.mjs";

const LIB = { categories: [
  { id: "sky", name: "Sky", assets: [{ id: "dynamic-sky-dome", name: "Dynamic sky dome" }, { id: "distance-fog", name: "Distance fog" }] },
  { id: "rocks", name: "Rocks", assets: [{ id: "pebbles", name: "Pebbles" }, { id: "medium-rocks", name: "Medium rocks" }] },
] };
const MATS = { rows: [{ id: "bark.oak", name: "Bark, oak", category: "trees", recipe: "bark" }, { id: "ground.sand", name: "Sand", category: "ground", recipe: "ground" }] };
const cat = catalogueIndex(LIB, MATS);

test("toml lists: one-line and multi-line lists, comments and the top-level name", () => {
  const t = tomlLists('name = "meadow" # the scene\n[modules]\nprocedural = ["sky-dynamic-sky-dome", # the dome\n  "rocks"]\n[materials]\nrecipes = ["bark"]\n# procedural = ["x"]\n');
  assert.equal(t.name, "meadow");
  assert.deepEqual(t["modules.procedural"], ["sky-dynamic-sky-dome", "rocks"]);
  assert.deepEqual(t["materials.recipes"], ["bark"]);
});

test("Cargo.toml: every evani-procedural-lib feature, not commented ones", () => {
  assert.deepEqual(cargoProcedural('a = ["evani-procedural-lib/sky-distance-fog", "x/y"]\n# b = ["evani-procedural-lib/rocks-pebbles"]\n'), ["sky-distance-fog"]);
});

test("a game uses a listed asset, a whole category and every material of a listed recipe", () => {
  const u = usesOf({ kind: "game", toml: '[modules]\nprocedural = ["sky-dynamic-sky-dome", "rocks", "not-a-thing"]\n[materials]\nrecipes = ["bark"]\n', cargo: "" }, cat);
  const keys = u.map(x => x[0]).sort();
  assert.deepEqual(keys, ["Material|trees|Bark, oak", "Procedure|rocks|Medium rocks", "Procedure|rocks|Pebbles", "Procedure|sky|Dynamic sky dome"]);
  assert.match(u.find(x => x[0] === "Procedure|rocks|Pebbles")[1], /whole Rocks category/);
});

test("a kit uses what its Cargo.toml turns on; the index lists each user once per item", () => {
  const users = [
    { kind: "kit", name: "evani-kit-a", path: "kits/evani-kit-a", cargo: 'f = ["evani-procedural-lib/rocks-pebbles", "evani-procedural-lib/rocks"]' },
    { kind: "game", name: "b", path: "apps/b", toml: "[modules]\n", cargo: "" }, // uses nothing: left out
  ];
  const ix = buildIndex(users, cat);
  assert.equal(ix.users.length, 1);
  assert.deepEqual(ix.items["Procedure|rocks|Pebbles"].map(x => x[0]), [0]);
  assert.match(ix.hows[ix.items["Procedure|rocks|Pebbles"][0][1]], /rocks-pebbles/);
  assert.equal(ix.items["Procedure|sky|Distance fog"], undefined); // not used anywhere
});

test("the repository's copy is current and holds known users", () => {
  const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..", "..");
  const rd = p => JSON.parse(fs.readFileSync(path.join(ROOT, p), "utf8"));
  const real = catalogueIndex(rd("catalog/procedural/library.json"), rd("catalog/materials/materials.json"));
  const ix = buildIndex(collect(ROOT), real);
  const cur = fs.readFileSync(path.join(ROOT, "tools/evani-commons-tab/usedata.js"), "utf8").replace(/\r\n/g, "\n");
  assert.equal(cur, render(ix), "usedata.js is stale: run node tools/procedural/gen_whereused.mjs");
  const dome = (ix.items["Procedure|sky|Dynamic sky dome"] || []).map(x => ix.users[x[0]].path);
  assert.ok(dome.includes("apps/scene-sunmoon-meadow"), dome.join(", "));
  assert.ok(dome.includes("kits/evani-kit-scene-sunmoon-meadow"), dome.join(", "));
});

test("read-only: building the index changes no catalogue file", () => {
  const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..", "..");
  const files = ["catalog/procedural/library.json", "catalog/materials/materials.json", "catalog/procedural/blocks.json"].map(f => path.join(ROOT, f));
  const before = files.map(f => fs.readFileSync(f, "utf8"));
  const rd = f => JSON.parse(fs.readFileSync(f, "utf8"));
  buildIndex(collect(ROOT), catalogueIndex(rd(files[0]), rd(files[1])));
  assert.deepEqual(files.map(f => fs.readFileSync(f, "utf8")), before);
});

test("output holds repository-relative paths only and nothing of this PC", () => {
  const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..", "..");
  const rd = p => JSON.parse(fs.readFileSync(path.join(ROOT, p), "utf8"));
  const ix = buildIndex(collect(ROOT), catalogueIndex(rd("catalog/procedural/library.json"), rd("catalog/materials/materials.json")));
  for (const u of ix.users) {
    assert.ok(!/^([A-Za-z]:|[\/\\])/.test(u.path) && !u.path.includes("\\\\") && !u.path.split("/").includes(".."), "not repo-relative: " + u.path);
  }
  const text = render(ix);
  assert.ok(!/[A-Za-z]:[\/\\]|VibeArea|evani-proc|ChrisPearson|Snoaper|chris@/i.test(text), "output names this PC or an account");
});
