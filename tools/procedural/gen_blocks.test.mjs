// Tests for the building-block checks (tools/procedural/gen_blocks.mjs). Run: node --test tools/procedural/gen_blocks.test.mjs
import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { checkBlocks, findCycles, landscapeStats, migrateBlocks, defaultEdge, edgeLabel, rustTable, formatBlocks, applySceneTypes, sceneCounts, SNOW, MOSS, applyElements, releaseScene, checkElements, elementsReport, stagedNew } from "./gen_blocks.mjs";
import { checkRules, assetsOf, listedAsScene } from "./block_rules.mjs";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..", "..");
const rd = p => JSON.parse(fs.readFileSync(path.join(ROOT, p), "utf8"));
const LIB = { categories: [
  { id: "terrain", name: "Terrain", assets: [{ id: "mountains", name: "Mountains" }, { id: "mountain-ranges", name: "Mountain ranges" }] },
  { id: "rocks", name: "Rocks", assets: [{ id: "pebbles", name: "Pebbles" }, { id: "medium-rocks", name: "Medium rocks" }] },
  { id: "trees", name: "Trees", assets: [{ id: "oak-trees", name: "Oak trees" }] },
] };
const MATS = { rows: [{ id: "bark.oak", name: "Bark, oak", category: "plants", subcategory: "bark" }] };
const graph = needs => ({ landscapes: { "terrain-mountains": { evidence: "picture", source: "test" } }, planned: {}, needs });
const SC = { kind: "scatter", params: { density: 0.4, scale: [0.6, 1.4], lod: 25, impostor: 0 } };
const SURF = { kind: "base", params: { join: "surface" } };
// A small graph for the link mechanics only (ids, whys, kinds, params, cycles). It does not have to keep the decomposition
// rules (block_rules.mjs; their tests are block_rules.test.mjs): Medium rocks -> Pebbles here is just a link to test with.
const ok = {
  "terrain-mountains": [{ block: "rocks-medium-rocks", why: "boulders at the foot", ...SC }, { block: "trees-oak-trees", why: "trees on the foothills", ...SC }],
  "rocks-medium-rocks": [{ block: "rocks-pebbles", why: "a link to test with", ...SURF }],
  "trees-oak-trees": [{ block: "material:bark.oak", why: "the trunk's bark", ...SURF }],
};
// The problems when Medium rocks' one link (to Pebbles) is `edge`.
const one = edge => checkBlocks(graph({ ...ok, "rocks-medium-rocks": [{ block: "rocks-pebbles", why: "w", ...edge }] }), LIB, MATS).problems;

test("a sound graph passes and resolves each block to its tab column", () => {
  const g = checkBlocks(graph(ok), LIB, MATS);
  assert.deepEqual(g.problems, []);
  assert.deepEqual(g.nodes["material:bark.oak"], { kind: "material", name: "Bark, oak", t: "Material", c: "plants", sub: "bark", n: "Bark, oak" });
  assert.equal(g.nodes["rocks-pebbles"].t, "Procedure");
  const [m] = landscapeStats(g);
  assert.deepEqual([m.blocks, m.leaves, m.merges, m.depth], [4, 2, 0, 2]);
});

test("a cycle is refused with its path, in names", () => {
  const needs = { ...ok, "rocks-pebbles": [{ block: "terrain-mountains", why: "loops back", kind: "base", params: { join: "merge" } }] };
  const g = checkBlocks(graph(needs), LIB, MATS);
  const cyc = g.problems.filter(p => p.startsWith("cycle: "));
  assert.equal(cyc.length, 1, g.problems.join("\n"));
  assert.match(cyc[0], /Mountains \(terrain-mountains\) -> Medium rocks \(rocks-medium-rocks\) -> Pebbles \(rocks-pebbles\) -> Mountains \(terrain-mountains\)/);
  assert.equal(g.nodes, undefined, "no graph is handed on when it has a cycle");
  assert.deepEqual(findCycles({ a: [{ block: "b" }], b: [{ block: "a" }] }), [["a", "b", "a"]]);
  assert.deepEqual(findCycles(ok), []);
});

test("a block that needs itself is refused", () => {
  const g = checkBlocks(graph({ ...ok, "rocks-pebbles": [{ block: "rocks-pebbles", why: "itself", ...SURF }] }), LIB, MATS);
  assert.ok(g.problems.some(p => /can't need itself/.test(p)), g.problems.join("\n"));
});

test("every link needs its one-line why", () => {
  const g = checkBlocks(graph({ ...ok, "rocks-medium-rocks": [{ block: "rocks-pebbles", why: " ", ...SURF }] }), LIB, MATS);
  assert.ok(g.problems.some(p => /needs a one-line why/.test(p)), g.problems.join("\n"));
  const g2 = checkBlocks(graph({ ...ok, "rocks-medium-rocks": [{ block: "rocks-pebbles", why: "x".repeat(201), ...SURF }] }), LIB, MATS);
  assert.ok(g2.problems.some(p => /one line of 200 characters/.test(p)));
});

test("unknown ids, duplicates and unused planned blocks are refused", () => {
  const data = graph({ ...ok, "terrain-mountains": [...ok["terrain-mountains"], { block: "rocks-nope", why: "x", ...SC }, { block: "material:nope", why: "x", ...SURF }, { block: "rocks-medium-rocks", why: "again", ...SC }] });
  data.planned = { riverbank: { name: "Riverbank" } };
  const p = checkBlocks(data, LIB, MATS).problems.join("\n");
  assert.match(p, /rocks-nope is not a library asset/);
  assert.match(p, /material:nope is not a library asset/);
  assert.match(p, /Medium rocks \(rocks-medium-rocks\) is listed twice/);
  assert.match(p, /planned.riverbank: no parent uses it/);
});

test("the catalogue's own graph is sound (no cycles, every id, why and kind)", () => {
  const g = checkBlocks(rd("catalog/procedural/blocks.json"), rd("catalog/procedural/library.json"), rd("catalog/materials/materials.json"));
  assert.deepEqual(g.problems, []);
  assert.ok(Object.keys(g.landscapes).length >= 4);
  for (const k of ["terrain-mountains", "water-rivers", "terrain-rolling-hills", "water-shorelines"]) assert.ok(g.needs[k], k + " is seeded");
});

// ---------- typed links (version 2) ----------
test("every link needs a known kind", () => {
  assert.ok(one({}).some(p => /no kind \(layer, scatter or base\).*--migrate/.test(p)), one({}).join("\n"));
  const p = one({ kind: "sprinkle", params: {} });
  assert.ok(p.some(x => /unknown kind "sprinkle" \(a link is a layer, a scatter or a base\)/.test(x)), p.join("\n"));
});

test("missing and unknown params are refused, each named", () => {
  assert.ok(one({ kind: "layer" }).some(p => /a layer link needs params \(mask, blend, falloff\)/.test(p)));
  assert.ok(one({ kind: "layer", params: { mask: [{ by: "slope", min: 35 }] } }).some(p => /the layer link is missing blend, falloff/.test(p)));
  assert.ok(one({ kind: "scatter", params: { density: 0.4 } }).some(p => /the scatter link is missing scale, lod, impostor/.test(p)));
  assert.ok(one({ kind: "base", params: {} }).some(p => /the base link is missing join/.test(p)));
  assert.ok(one({ kind: "base", params: { join: "surface", size: 3 } }).some(p => /unknown base param\(s\) size/.test(p)));
});

test("bad param values are refused with what is allowed", () => {
  const L = m => one({ kind: "layer", params: { mask: m, blend: 0.5, falloff: 0.1 } }).join("\n");
  assert.equal(L([{ by: "slope", min: 35 }]), "");
  assert.match(L([]), /mask must list one or more terms/);
  assert.match(L([{ by: "light", max: 0.2 }]), /by must be slope, height, curvature, noise/);
  assert.match(L([{ by: "slope" }]), /a slope term needs a min or a max threshold/);
  assert.match(L([{ by: "slope", min: 120 }]), /min must be a number from 0 to 90/);
  assert.match(L([{ by: "height", min: 0.8, max: 0.2 }]), /min must be below max/);
  assert.match(L([{ by: "slope", max: 30, scale: 2 }]), /scale .* is for noise terms only/);
  assert.match(one({ kind: "layer", params: { mask: [{ by: "slope", max: 30 }], blend: 0, falloff: 2, condition: "lava" } }).join("\n"), /blend must be above 0[\s\S]*falloff must be from 0 to 1[\s\S]*condition must be one of/);
  const S = p => one({ kind: "scatter", params: { density: 0.4, scale: [0.6, 1.4], lod: 25, impostor: 0, ...p } }).join("\n");
  assert.equal(S({}), "");
  assert.match(S({ density: 0 }), /density .* must be above 0/);
  assert.match(S({ scale: [2, 1] }), /scale must be \[min, max\]/);
  assert.match(S({ impostor: 10 }), /impostor .* must be 0 \(none\) or at least lod/);
  assert.match(S({ slope: [40, 10] }), /slope must be \[min, max\] degrees/);
  assert.match(S({ avoid_water: "yes" }), /avoid_water must be true or false/);
  assert.match(one({ kind: "base", params: { join: "glue" } }).join("\n"), /join must be merge, part, surface/);
  const mat = checkBlocks(graph({ ...ok, "trees-oak-trees": [{ block: "material:bark.oak", why: "w", ...SC }] }), LIB, MATS).problems.join("\n");
  assert.match(mat, /a material can't be scattered/);
  const mat2 = checkBlocks(graph({ ...ok, "trees-oak-trees": [{ block: "material:bark.oak", why: "w", kind: "base", params: { join: "merge" } }] }), LIB, MATS).problems.join("\n");
  assert.match(mat2, /a material has no geometry: use join surface/);
});

test("a cycle of typed links is still refused", () => {
  const g = checkBlocks(graph({ ...ok, "rocks-pebbles": [{ block: "rocks-medium-rocks", why: "loop", ...SURF }] }), LIB, MATS);
  assert.ok(g.problems.some(p => /^cycle: .*Medium rocks.*Pebbles.*Medium rocks/.test(p)), g.problems.join("\n"));
});

test("an older list without kinds still loads: default plus migration", () => {
  const old = { version: 1, landscapes: { "terrain-mountains": { evidence: "picture", source: "t" } }, planned: {}, needs: {
    "terrain-mountains": [{ block: "rocks-medium-rocks", why: "boulders" }, { block: "trees-oak-trees", why: "trees" }],
    "rocks-medium-rocks": [{ block: "rocks-pebbles", why: "a link to test with" }],
    "trees-oak-trees": [{ block: "material:bark.oak", why: "bark" }],
  } };
  assert.ok(checkBlocks(old, LIB, MATS).problems.length > 0, "an untyped list is not accepted as it is");
  const m = migrateBlocks(old);
  assert.equal(m.migrated, 4);
  assert.equal(m.data.version, 2);
  assert.equal(old.needs["rocks-medium-rocks"][0].kind, undefined, "the original is left alone");
  const g = checkBlocks(m.data, LIB, MATS);
  assert.deepEqual(g.problems, []);
  assert.equal(g.needs["terrain-mountains"][0].kind, "scatter");
  assert.equal(g.needs["rocks-medium-rocks"][0].kind, "scatter", "no rock-chain default any more: only a catalogue material is a surface (rule R2)");
  assert.equal(migrateBlocks(m.data).migrated, 0, "typed links are kept");
  assert.deepEqual(JSON.parse(formatBlocks(m.data)), m.data, "the writer round-trips");
});

test("the defaults Chris confirmed: snow high and flat, moss low and concave, small objects sparse", () => {
  assert.deepEqual(defaultEdge("terrain-mountains", "material:ground.snow.fresh", "material"), { kind: "layer", params: SNOW });
  assert.ok(SNOW.mask.some(t => t.by === "height" && t.min >= 0.5) && SNOW.mask.some(t => t.by === "slope" && t.max <= 40) && SNOW.condition === "snow");
  assert.deepEqual(defaultEdge("planned:alpine-meadow", "vegetation-moss-patches", "asset"), { kind: "layer", params: MOSS });
  assert.ok(MOSS.mask.some(t => t.by === "height" && t.max <= 0.5) && MOSS.mask.some(t => t.by === "curvature" && t.max < 0) && MOSS.condition === "growth");
  const peb = defaultEdge("water-shorelines", "rocks-pebbles", "asset");
  assert.equal(peb.kind, "scatter");
  assert.ok(peb.params.density <= 0.5, "sparse");
  assert.deepEqual(defaultEdge("terrain-mountains", "sky-dynamic-sky-dome", "asset"), { kind: "base", params: { join: "part" } });
});

test("each link's label says how the child is used", () => {
  assert.equal(edgeLabel({ kind: "layer", params: { mask: [{ by: "slope", min: 35 }], blend: 1, falloff: 0 } }), "blend: slope > 35°");
  assert.equal(edgeLabel({ kind: "layer", params: SNOW }), "blend: height > 0.6, slope < 35°");
  assert.equal(edgeLabel({ kind: "scatter", params: { density: 0.4 } }), "scatter: 0.4/m²");
  assert.equal(edgeLabel({ kind: "base", params: { join: "merge" } }), "base");
  assert.equal(edgeLabel({ kind: "base", params: { join: "surface" } }), "base: surface");
});

test("the stored catalogue is typed and the engine table carries every link with its kind", () => {
  const stored = rd("catalog/procedural/blocks.json");
  assert.equal(stored.version, 3); // 3: audited against the decomposition rules (block_rules.mjs), 2026-11-13
  for (const l of Object.values(stored.needs)) for (const x of l) assert.ok(["layer", "scatter", "base"].includes(x.kind) && x.params, JSON.stringify(x));
  const g = checkBlocks(stored, rd("catalog/procedural/library.json"), rd("catalog/materials/materials.json"));
  const rs = rustTable(g.needs), links = Object.values(g.needs).reduce((a, l) => a + l.length, 0);
  assert.equal((rs.match(/Edge \{ block:/g) || []).length, links);
  assert.equal((rs.match(/Node \{/g) || []).length, Object.keys(g.needs).length);
  assert.match(rs, /block: "material:ground\.snow\.fresh", kind: Kind::Layer\(Layer \{ mask: &\[Term \{ by: Mask::Height, min: Some\(0\.6\)/);
});

// Scene types (blocks.json scene_types): the links every scene of a kind gets, never on a held scene, never twice, never removed.
test("a scene type adds its links to each scene root of its category, keeps what is there and skips held scenes", () => {
  const car = { block: "vehicles-sedans", why: "a car on the road", kind: "scatter", params: { density: 0.002, scale: [0.95, 1.05], lod: 80, impostor: 300 } };
  const sky = { block: "sky-cloud-layers", why: "the overcast deck", kind: "base", params: { join: "part" }, settings: ["outdoor"] };
  const data = {
    landscapes: { "roads-a": { setting: "outdoor" }, "roads-b": { setting: "enclosed" }, "roads-held": { setting: "outdoor" }, "terrain-x": { setting: "outdoor" } },
    needs: { "roads-a": [{ block: "vehicles-sedans", why: "its own car", kind: "base", params: { join: "part" } }], "roads-held": [{ block: "material:asphalt.road", why: "w", kind: "base", params: { join: "surface" } }] },
    scene_types: { hold: { "roads-held": "a round is running" }, roads: { about: "t", links: [car, sky] } },
  };
  const r = applySceneTypes(data);
  assert.deepEqual(r.added, [{ scene: "roads-a", block: "sky-cloud-layers" }, { scene: "roads-b", block: "vehicles-sedans" }]);
  assert.equal(r.data.needs["roads-a"][0].why, "its own car", "a link the scene has is kept as it is");
  assert.equal(r.data.needs["roads-b"].length, 1, "an enclosed scene gets no outdoor-only link");
  assert.equal(r.data.needs["roads-held"].length, 1, "a held scene is never changed");
  assert.equal(r.data.needs["terrain-x"], undefined, "a category with no type is left alone");
  assert.equal(r.data.needs["roads-b"][0].settings, undefined, "settings belong to the rule, not the link");
  assert.deepEqual(applySceneTypes(r.data).added, [], "applying twice adds nothing");
  assert.equal(data.needs["roads-a"].length, 1, "the input is not changed");
});
test("the scene count lists every scene-class item with fewer than two blocks", () => {
  const lib = { categories: [{ id: "roads", ref_class: "scene", assets: [{ id: "a", name: "A" }, { id: "k", name: "Kerbs", ref_class: "object" }] }, { id: "sky", ref_class: "scene", assets: [{ id: "fog", name: "Fog" }] }] };
  const c = sceneCounts({ landscapes: { "roads-a": {} }, needs: { "roads-a": [{ block: "x" }, { block: "y" }], "sky-fog": [{ block: "z" }] } }, lib);
  assert.deepEqual(c.all.map(x => [x.key, x.blocks, x.scene]), [["roads-a", 2, true], ["sky-fog", 1, false]]);
  assert.deepEqual(c.few.map(x => x.key), ["sky-fog"]);
});
// The second pass (2026-12-01): a scene is a whole place made of several blocks. A scene-class item shown alone (staging) or marked
// single_block is a block, never counted as a scene; a weather scene is a scene root; falling rain is listed under road scenes.
test("an item shown alone or marked a single block is a block, not a scene, in the count", () => {
  const lib = { categories: [{ id: "sky", ref_class: "scene", assets: [{ id: "rain", name: "Rain" }, { id: "hail", name: "Hail", single_block: "one subject" }, { id: "fog", name: "Fog", staging: "isolated" }, { id: "dome", name: "Dome", ref_class: "object" }] }] };
  const c = sceneCounts({ landscapes: { "sky-rain": {} }, needs: { "sky-rain": [{ block: "a" }, { block: "b" }] } }, lib);
  assert.deepEqual(c.all.map(x => x.key), ["sky-rain"], "only the scene-class item that is neither staged nor single is listed");
  assert.deepEqual(c.few, []);
  assert.deepEqual(c.singles.map(x => [x.key, x.why]), [["sky-hail", "single block: one subject"], ["sky-fog", "shown alone (staging isolated)"]]);
  assert.equal(c.all.some(x => x.key === "sky-dome"), false, "an object-class item is never a scene");
});
test("the stored catalogue: every item on the Scenes list has two or more blocks, or is a started scene held with its reason", () => {
  const B = rd("catalog/procedural/blocks.json"), lib = rd("catalog/procedural/library.json"), hold = B.scene_types.hold;
  const c = sceneCounts(B, lib);
  for (const x of c.few) assert.ok(typeof hold[x.key] === "string" && /^started/.test(hold[x.key]), `${x.name} (${x.key}) has ${x.blocks} block(s) and is not a started scene held in blocks.json scene_types.hold`);
  for (const k of Object.keys(hold)) if (!B.landscapes[k]) assert.ok(c.few.some(x => x.key === k), `${k} is held as a scene with no tree, but it has its blocks now (or is no scene): take it out of hold`);
  for (const x of c.singles) assert.ok(!B.landscapes[x.key], `${x.name} is a single block but a scene root`);
});
test("the stored catalogue: rain and snowfall are weather scenes, and every outdoor road scene that is not held lists falling rain", () => {
  const B = rd("catalog/procedural/blocks.json"), kids = k => (B.needs[k] || []).map(x => x.block);
  for (const k of ["sky-rain", "sky-snowfall"]) {
    assert.ok(B.landscapes[k] && B.landscapes[k].setting === "outdoor", k + " is an outdoor scene root");
    for (const b of [B.atmosphere.sky, B.atmosphere.fog, "sky-cloud-layers"]) assert.ok(kids(k).includes(b), `${k} lists ${b}`);
  }
  assert.ok(kids("sky-rain").includes("material:water.puddle") && kids("sky-snowfall").includes("material:ground.snow.fresh"), "each wets or covers its own ground");
  for (const [k, L] of Object.entries(B.landscapes)) if (k.startsWith("roads-") && L.setting === "outdoor" && !B.scene_types.hold[k]) {
    const e = (B.needs[k] || []).find(x => x.block === "sky-rain");
    assert.ok(e && e.kind === "base" && e.params.join === "part", `${k} lists falling rain as its own part`);
  }
  assert.equal(kids("roads-tunnels").includes("sky-rain"), false, "an enclosed road scene has no rain");
  assert.equal(applySceneTypes(B).added.length, 0, "the stored trees already carry every scene type's links");
});

/* ---------- scene elements (catalog/procedural/scene_elements.json): the list comes from the picture ---------- */
const ELIB = { categories: [
  { id: "terrain", name: "Terrain", ref_class: "scene", assets: [{ id: "hills", name: "Hills" }] },
  { id: "roads", name: "Roads", ref_class: "scene", assets: [{ id: "lane", name: "Lane" }, { id: "held", name: "Held road" }] },
  { id: "trees", name: "Trees", assets: [{ id: "oak-trees", name: "Oak trees" }] },
  { id: "sky", name: "Sky", ref_class: "scene", assets: [{ id: "dome", name: "Sky dome", staging: "alone" }, { id: "fog", name: "Fog", staging: "isolated" }] },
] };
const EMATS = { rows: [{ id: "concrete.smooth", name: "Concrete, smooth", category: "buildings" }, { id: "water.puddle", name: "Puddle", category: "elements" }] };
const EDATA = () => ({ version: 3, atmosphere: { sky: "sky-dome", fog: "sky-fog" },
  landscapes: { "roads-lane": { evidence: "name", source: "test", setting: "outdoor" }, "terrain-hills": { evidence: "name", source: "test", setting: "outdoor" } },
  planned: {}, new_blocks: { "cypress-trees": { name: "Cypress trees", category: "trees", kind: "object", note: "tall narrow trees" } },
  needs: { "roads-lane": [{ block: "material:concrete.smooth", why: "the old why", kind: "base", params: { join: "surface" } }, { block: "sky-dome", why: "sky", kind: "base", params: { join: "part" } }, { block: "sky-fog", why: "fog", kind: "base", params: { join: "part" } }],
    "terrain-hills": [{ block: "trees-oak-trees", why: "trees", kind: "scatter", params: { density: 0.01, scale: [0.8, 1.2], lod: 100, impostor: 400 } }, { block: "sky-dome", why: "sky", kind: "base", params: { join: "part" } }, { block: "sky-fog", why: "fog", kind: "base", params: { join: "part" } }] },
  scene_types: { hold: { "roads-held": "started: a running column" } } });
const EREC = () => ({ scenes: {
  "roads-lane": { pictures: [{ style: "photoreal", source: "test", sha12: "abc" }], status: "picture", setting: "outdoor", elements: [
    { thing: "the concrete road", where: "both", block: "material:concrete.smooth" },
    { thing: "big oaks", where: "picture", block: "trees-oak-trees" }, { thing: "a hedge of oaks", where: "picture", block: "trees-oak-trees" },
    { thing: "cypresses", where: "picture", block: "new:cypress-trees" }, { thing: "hills behind", where: "picture", block: "terrain-hills" },
    { thing: "wet patches", where: "picture", block: "material:water.puddle", as: "patches" }], gaps: [] },
  "roads-held": { pictures: [], status: "wording only: picture not made yet: re-check when it exists", setting: "outdoor", elements: [
    { thing: "the road", where: "wording", block: "material:concrete.smooth", as: "surface" }, { thing: "cypresses", where: "picture", block: "new:cypress-trees" }], gaps: [] } } });

test("a scene's links come from its record: one link per block, an existing link kept, a scene inside a scene a base, the sky and fog", () => {
  const a = applyElements(EDATA(), EREC());
  assert.deepEqual(a.problems, []);
  const l = a.data.needs["roads-lane"], ids = l.map(x => x.block);
  assert.deepEqual(ids, ["material:concrete.smooth", "trees-oak-trees", "new:cypress-trees", "terrain-hills", "material:water.puddle", "sky-dome", "sky-fog"]);
  assert.equal(l[0].why, "the old why", "an existing link keeps its why, kind and params");
  assert.match(l[1].why, /big oaks; a hedge of oaks \(seen in the picture\)/, "two things on one block merge into one link");
  assert.deepEqual([l[3].kind, l[3].params.join], ["base", "merge"], "a scene inside a scene is a base (merge for a landform)");
  assert.equal(l[4].kind, "layer");
  assert.equal(a.data.landscapes["roads-lane"].evidence, "picture");
  assert.deepEqual(a.drift, []);
  assert.deepEqual(checkBlocks(a.data, ELIB, EMATS, EREC()).problems, []);
});
test("a held scene is staged, never written, and its new blocks are not unused; --release applies it in one step", () => {
  const a = applyElements(EDATA(), EREC());
  assert.ok(!a.data.needs["roads-held"] && !a.data.landscapes["roads-held"], "a held scene's list is not written");
  assert.deepEqual(Object.keys(a.staged), ["roads-held"]);
  assert.ok(stagedNew(EDATA(), EREC()).has("new:cypress-trees"));
  const r = releaseScene(a.data, EREC(), "roads-held");
  assert.deepEqual(r.problems, []);
  assert.ok(!("roads-held" in r.data.scene_types.hold));
  assert.deepEqual(r.data.needs["roads-held"].map(x => x.block), ["material:concrete.smooth", "new:cypress-trees", "sky-dome", "sky-fog"]);
  assert.equal(r.data.landscapes["roads-held"].evidence, "name", "a scene with no picture yet keeps its record from the wording");
  assert.match(releaseScene(r.data, EREC(), "roads-held").problems[0], /not held/);
});
test("a link the record does not name is kept and reported as drift; a bad record is refused", () => {
  const d = EDATA(); d.needs["roads-lane"].push({ block: "terrain-hills", why: "x", kind: "base", params: { join: "merge" } });
  const r = EREC(); r.scenes["roads-lane"].elements = r.scenes["roads-lane"].elements.filter(e => e.block !== "terrain-hills");
  const a = applyElements(d, r);
  assert.deepEqual(a.drift, [{ scene: "roads-lane", block: "terrain-hills" }]);
  assert.ok(a.data.needs["roads-lane"].some(x => x.block === "terrain-hills"), "nothing is ever removed");
  const bad = EREC(); bad.scenes["roads-lane"].elements.push({ thing: "", where: "seen", block: "roads-lane" });
  assert.equal(checkElements(bad).length, 3);
  assert.ok(applyElements(EDATA(), bad).problems.length);
  const nopic = EREC(); nopic.scenes["roads-held"].status = "";
  assert.match(checkElements(nopic)[0], /picture not made yet/);
});
test("the stored records: every scene on the Scenes list has one, every element resolves, and every record (held ones too) keeps every rule", () => {
  const data = rd("catalog/procedural/blocks.json"), lib = rd("catalog/procedural/library.json"), mats = rd("catalog/materials/materials.json"), rc = rd("catalog/procedural/ref_classes.json"), rec = rd("catalog/procedural/scene_elements.json");
  const scenes = [...assetsOf(lib)].filter(([, a]) => listedAsScene(a)).map(([k]) => k);
  assert.deepEqual(scenes.filter(k => !rec.scenes[k]), [], "every scene on the Scenes list has its elements record");
  assert.deepEqual(checkElements(rec), []);
  const all = applyElements(data, rec, { all: true });
  assert.deepEqual(all.problems, []);
  assert.deepEqual(checkBlocks(all.data, lib, mats, rec).problems, [], "every element block resolves, no duplicate or loop");
  assert.deepEqual(checkRules(all.data, lib, mats, rc), [], "every staged list keeps the decomposition rules");
  const now = applyElements(data, rec);
  assert.deepEqual(now.drift, [], "no scene has a link its record does not name");
  assert.equal(formatBlocks(now.data), formatBlocks(data), "blocks.json is what its records give (node tools/procedural/gen_blocks.mjs)");
  for (const k of Object.keys(data.scene_types.hold)) if (rec.scenes[k]) assert.ok(now.staged[k], k + " is held: staged, not applied");
  const used = new Set(Object.values(rec.scenes).flatMap(r => r.elements.map(e => e.block)).filter(b => b.startsWith("new:")).map(b => b.slice(4)));
  assert.deepEqual(Object.keys(data.new_blocks).filter(k => !used.has(k)), [], "every new block is linked by a record");
  assert.match(elementsReport(data, rec, lib, mats), /## Concrete roads \(roads-concrete-roads\)[\s\S]*Held/);
});
test("Concrete roads (Gothic): its list (released when column 150 ended) covers the road, the mountains and rock, the castle, the trees and the rest of its picture", () => {
  const data = rd("catalog/procedural/blocks.json"), rec = rd("catalog/procedural/scene_elements.json");
  assert.ok(!Object.prototype.hasOwnProperty.call(data.scene_types.hold, "roads-concrete-roads"), "released: no longer held");
  assert.equal(applyElements(data, rec).staged["roads-concrete-roads"], undefined, "nothing staged: it is applied");
  const s = data.needs["roads-concrete-roads"].map(x => x.block);
  for (const b of ["material:concrete.smooth", "roads-road-kerbs", "city-drainage-grates", "material:water.puddle", "material:ground.leaf_litter", "vegetation-long-grass", "vegetation-wildflowers", "vegetation-bushes", "vegetation-vines", "rocks-large-boulders", "trees-oak-trees", "trees-cypress-trees", "architecture-ruined-arches", "architecture-columns", "architecture-wayside-shrines", "architecture-walls", "buildings-castles", "roads-bridges", "water-waterfalls", "terrain-rolling-hills", "terrain-cliffs", "sky-volumetric-looking-clouds", "sky-dynamic-sky-dome", "sky-ground-mist", "sky-distance-fog"]) assert.ok(s.includes(b), "Concrete roads lists " + b);
  assert.equal(data.landscapes["roads-concrete-roads"].evidence, "picture");
});
// The owner, 2026-12-07 (columns 150 Concrete roads and 153 Tram tracks, both Gothic, waited for Sedans): a road or a track is never
// built from a car. A movable prop (blocks.json props.categories) is no part of any place, its type's links add none, no record keeps one.
test("no place is built from a movable prop: Concrete roads and Tram tracks never wait for Sedans", () => {
  const data = rd("catalog/procedural/blocks.json"), rec = rd("catalog/procedural/scene_elements.json"), lib = rd("catalog/procedural/library.json");
  const A = assetsOf(lib), props = new Set(data.props.categories), isProp = id => props.has((A.get(id) || {}).cat);
  assert.ok(props.has("vehicles"), "vehicles are movable props");
  for (const k of ["roads-concrete-roads", "roads-tram-tracks"]) assert.ok(!data.needs[k].some(x => x.block === "vehicles-sedans"), k + " is not built from Sedans");
  for (const [p, l] of Object.entries(data.needs)) if (!isProp(p)) for (const x of l) assert.ok(!isProp(x.block), `${p} lists the movable prop ${x.block}`);
  for (const [cat, t] of Object.entries(data.scene_types)) if (t && Array.isArray(t.links)) for (const x of t.links) assert.ok(!isProp(x.block), `scene type ${cat} adds the movable prop ${x.block}`);
  for (const [k, r] of Object.entries(rec.scenes)) for (const e of r.elements) assert.ok(!isProp(e.block), `${k}'s record keeps the movable prop ${e.block}`);
  const withCar = JSON.parse(JSON.stringify(data));
  withCar.needs["roads-tram-tracks"].push({ block: "vehicles-sedans", why: "a car on the road", ...SC });
  assert.ok(checkRules(withCar, lib, rd("catalog/materials/materials.json"), rd("catalog/procedural/ref_classes.json")).some(l => /^R2 Sedans \(vehicles-sedans\) -> Tram tracks \(roads-tram-tracks\): a movable prop \(vehicles\)/.test(l)), "the rules refuse a car under a track");
});
test("every scene still held names why and the one step that applies it", () => {
  const data = rd("catalog/procedural/blocks.json"), rec = rd("catalog/procedural/scene_elements.json"), staged = applyElements(data, rec).staged;
  for (const [k, why] of Object.entries(data.scene_types.hold)) {
    assert.ok(staged[k], k + ": held, so its list is staged");
    assert.ok(why.includes("--release " + k), k + ": its reason names the step that applies it");
  }
});
