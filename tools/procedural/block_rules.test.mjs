// Tests for the decomposition rules of the building-block trees (tools/procedural/block_rules.mjs) and for the path that makes
// a new scene's tree (gen_blocks.mjs sceneTree / --new-scene). Run: node --test tools/procedural/block_rules.test.mjs
// The shared cases (fixtures/block-rules-cases.json) are also run by the Rust check (tools/evani-guide/src/block_rules.rs), which
// `cargo xtask check` uses, so the two sides give the same lines.
import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { checkRules, rolesOf, RULE_IDS, wordsOf, termHits, termsOf } from "./block_rules.mjs";
import { checkBlocks, findCycles, sceneTree, defaultEdge } from "./gen_blocks.mjs";
import { applyPatch } from "./fixtures/patch.mjs";

const HERE = path.dirname(fileURLToPath(import.meta.url)), ROOT = path.resolve(HERE, "..", "..");
const rd = p => JSON.parse(fs.readFileSync(path.join(ROOT, p), "utf8"));
const CASES = rd("tools/procedural/fixtures/block-rules-cases.json");
const DATA = rd("catalog/procedural/blocks.json"), LIB = rd("catalog/procedural/library.json"), MATS = rd("catalog/materials/materials.json"), RC = rd("catalog/procedural/ref_classes.json");
const rules = d => checkRules(d.blocks, d.library, d.materials, d.ref_classes).slice().sort();

test("the shared cases: the sound mini catalogue is clean and every broken case gives exactly its lines", () => {
  assert.deepEqual(rules(CASES.sound), []);
  assert.deepEqual(checkBlocks(CASES.sound.blocks, CASES.sound.library, CASES.sound.materials).problems, []);
  assert.ok(CASES.cases.length >= 30);
  for (const c of CASES.cases) {
    const d = applyPatch(CASES.sound, c.patch);
    assert.deepEqual(rules(d), c.expect, c.name);
    const graph = checkBlocks(d.blocks, d.library, d.materials).problems;
    if (c.rule === "R8") assert.ok(graph.length > 0, c.name + ": the graph checks refuse it");
    else assert.deepEqual(graph, [], c.name + ": only the R8 cases break the graph");
    if (c.rule && c.rule !== "R8") assert.ok(c.expect.some(l => l.startsWith(c.rule + " ")), c.name + ": names " + c.rule);
    if (c.rule === "") assert.deepEqual(c.expect, [], c.name);
  }
});

test("every rule has a case that breaks it", () => {
  for (const r of [...RULE_IDS, "R8"]) assert.ok(CASES.cases.some(c => c.rule === r), r + " has no case");
  for (const r of [...RULE_IDS, "R8"]) assert.equal(typeof DATA.rules[r], "string", r + " is written down in blocks.json rules");
});

test("the whole catalogue: no cycles, every link resolves, no orphans, and the decomposition rules hold", () => {
  const g = checkBlocks(DATA, LIB, MATS);
  assert.deepEqual(g.problems, [], "the graph is sound");
  assert.deepEqual(findCycles(DATA.needs), [], "no cycles");
  assert.deepEqual(checkRules(DATA, LIB, MATS, RC), [], "every rule holds");
  // The same three things again, worked out here on their own (not through the checker):
  const assets = new Set(LIB.categories.flatMap(c => c.assets.map(a => c.id + "-" + a.id))), mats = new Set(MATS.rows.map(r => r.id));
  const real = id => (id.startsWith("material:") ? mats.has(id.slice(9)) : id.startsWith("planned:") ? !!DATA.planned[id.slice(8)] : id.startsWith("new:") ? !!(DATA.new_blocks || {})[id.slice(4)] : assets.has(id)); // new: a block a scene's picture shows, not in the library yet
  const reached = new Set(Object.keys(DATA.landscapes)), walk = id => (DATA.needs[id] || []).forEach(x => { if (!reached.has(x.block)) { reached.add(x.block); walk(x.block); } });
  Object.keys(DATA.landscapes).forEach(walk);
  let links = 0;
  for (const [id, list] of Object.entries(DATA.needs)) {
    assert.ok(real(id), id + " exists");
    assert.ok(reached.has(id), id + " is reached from a scene");
    for (const x of list) { links++; assert.ok(real(x.block), `${id} -> ${x.block} resolves`); }
  }
  assert.ok(Object.keys(DATA.landscapes).length >= 25 && links >= 140, "the whole catalogue was read");
});

test("every scene type is a scene, and each is built the same way", () => {
  const terrain = LIB.categories.find(c => c.id === "terrain").assets.map(a => "terrain-" + a.id);
  for (const k of terrain) assert.ok(DATA.landscapes[k], k + " has its tree");
  for (const [k, L] of Object.entries(DATA.landscapes)) {
    const own = DATA.needs[k].map(x => x.block);
    if (L.setting === "outdoor") assert.ok(own.includes(DATA.atmosphere.sky) && own.includes(DATA.atmosphere.fog), k + " links its own sky and fog");
    else assert.ok(!own.includes(DATA.atmosphere.sky) && !own.includes(DATA.atmosphere.fog), k + " is enclosed: no sky, no fog");
  }
  assert.equal(DATA.landscapes["terrain-caves"].setting, "enclosed");
});

test("a leaf has no blocks, a material is a leaf, and a block inside a scene is shown alone", () => {
  const roles = rolesOf(DATA), byKey = new Map(LIB.categories.flatMap(c => c.assets.map(a => [c.id + "-" + a.id, { cls: a.ref_class || c.ref_class || "object", staging: a.staging || "" }])));
  let leaves = 0;
  for (const [id, role] of Object.entries(roles)) {
    if (role === "leaf") { leaves++; assert.equal(DATA.needs[id], undefined, id + " is a leaf: no blocks of its own"); }
    if (id.startsWith("material:")) assert.equal(role, "leaf", id);
    const a = byKey.get(id);
    if (a && role !== "scene" && a.cls === "scene") assert.ok(a.staging && RC.assets[id] && RC.assets[id].staged, id + " is shown alone (a staging and its staged entry)");
    if (a && role === "scene") assert.equal(a.staging, "", id + " is a scene: shown whole");
  }
  assert.ok(leaves >= 30);
});

test("short grass is grass only: no sky, no skyline, no trees in what its target shows", () => {
  const st = RC.assets["vegetation-short-grass"].staged, own = termsOf("vegetation-short-grass", DATA.words.terms);
  assert.equal(st.kind, "cover");
  assert.equal(rolesOf(DATA)["vegetation-short-grass"], "leaf");
  for (const f of ["show", "focus", "subject"]) for (const w of wordsOf(st[f])) for (const k of ["sky-dynamic-sky-dome", "sky-volumetric-looking-clouds", "sky-distance-fog", "trees-oak-trees", "trees-hedgerows", "vegetation-wildflowers"]) {
    assert.ok(!DATA.words.terms[k].some(t => termHits(t, w)) || own.some(t => termHits(t, w)), `staged.${f} names "${w}" (${k})`);
  }
  assert.match(st.exclude, /no sky, no horizon, no skyline/);
  assert.match(st.frame, /never in the picture/);
});

test("the old order-of-work links are gone and can't come back as a default", () => {
  for (const k of ["rocks-medium-rocks", "rocks-rounded-river-rocks", "rocks-jagged-rock-formations"]) assert.ok(!(DATA.needs[k] || []).some(x => x.block === "rocks-pebbles"), k + " is not made of pebbles");
  assert.equal(DATA.planned["cave-floor"], undefined, "the cave floor is the shared barren ground");
  assert.equal(defaultEdge("rocks-medium-rocks", "rocks-pebbles", "asset").kind, "scatter");
});

// ---------- a new scene's tree (gen_blocks.mjs sceneTree, --new-scene) ----------
test("every block can be built: each asset and material has its catalogue entry, and each mix is laid only from such blocks", () => {
  const roles = rolesOf(DATA), mixes = Object.keys(roles).filter(id => roles[id] === "mix");
  assert.equal(mixes.length, Object.keys(DATA.planned).length, "every planned entry is a mix in a tree");
  const assets = new Map(LIB.categories.flatMap(c => c.assets.map(a => [c.id + "-" + a.id, a]))), mats = new Map(MATS.rows.map(r => [r.id, r]));
  for (const id of mixes) {
    const parts = DATA.needs[id].map(x => x.block);
    assert.ok(parts.length >= 2, id + " is laid from two or more parts");
    for (const p of parts) assert.ok(p.startsWith("material:") ? mats.get(p.slice(9)) && mats.get(p.slice(9)).name && mats.get(p.slice(9)).category : assets.get(p) && assets.get(p).name, `${id}: its part ${p} has a catalogue entry (a column can be made for it)`);
  }
  // a new block (new:<id>, blocks.json new_blocks: found in a scene's picture, not in the library yet) has its name, category and kind
  const fresh = DATA.new_blocks || {};
  for (const [id, role] of Object.entries(roles)) if (role !== "mix") assert.ok(id.startsWith("material:") ? mats.get(id.slice(9)).category : id.startsWith("new:") ? fresh[id.slice(4)] && fresh[id.slice(4)].name && fresh[id.slice(4)].category && ["object", "material"].includes(fresh[id.slice(4)].kind) : assets.get(id).name, id + " can have a column");
});

// Irrigation channels: a scene-class library asset with no tree, in a category with no scene type (blocks.json scene_types), used here
// only as a key for the new-scene mechanics (its links are test data). Floating ice and Puddles, used before, have trees since 2026-12-01.
const KEY = "agriculture-irrigation-channels";
const ICE = { key: KEY, setting: "outdoor", evidence: "framing", source: "ref_classes.json: broken plates of ice floating on dark water from the shore",
  links: [{ block: "material:ice.sea_ice", why: "the broken plates are sea ice" }, { block: "material:water.lake.deep", why: "the dark water between the plates" }, { block: "rocks-rounded-river-rocks", why: "the stones of the shore the player stands on" }] };
const spec = () => JSON.parse(JSON.stringify(ICE));

test("a tree made by the new-scene path passes the same checks as the catalogue", () => {
  assert.equal(DATA.landscapes[KEY], undefined, "irrigation channels is not a scene yet (pick another asset for this test if it becomes one)");
  const r = sceneTree(spec(), DATA, LIB, MATS, RC);
  assert.deepEqual(r.problems, []);
  assert.deepEqual(checkBlocks(r.data, LIB, MATS).problems, []);
  assert.deepEqual(checkRules(r.data, LIB, MATS, RC), []);
  assert.deepEqual(findCycles(r.data.needs), []);
  const own = r.data.needs[KEY];
  assert.deepEqual(own.map(x => x.block).slice(3), [DATA.atmosphere.sky, DATA.atmosphere.fog], "an outdoor scene gets its sky and fog by itself");
  assert.deepEqual(own[0].params, { join: "surface" }, "a material is its surface by default");
  assert.equal(own[2].kind, "scatter", "a small object is scattered by default");
  assert.ok(own.every(x => x.kind && x.params && x.why), "every link is typed and says why");
  assert.deepEqual(r.data.landscapes[KEY], { evidence: "framing", source: ICE.source, setting: "outdoor" });
  assert.equal(DATA.landscapes[KEY], undefined, "the catalogue handed in is left alone");
  assert.equal(rolesOf(r.data)[KEY], "scene");
  // An enclosed scene gets no sky and no fog.
  const e = spec(); e.setting = "enclosed";
  const r2 = sceneTree(e, DATA, LIB, MATS, RC);
  assert.deepEqual(r2.problems, []);
  assert.equal(r2.data.needs[KEY].length, 3);
});

test("the new-scene path refuses a tree that breaks a rule, and says which", () => {
  const bad = (change, re) => { const s = spec(); change(s); const p = sceneTree(s, DATA, LIB, MATS, RC).problems; assert.ok(p.some(l => re.test(l)), p.join("\n") || "no problems"); };
  bad(s => { s.links = []; }, /^R6 .*a scene needs at least one block of its own ground/);
  bad(s => { s.links = []; s.setting = "enclosed"; }, /links must list one or more links/);
  bad(s => { s.links = [{ block: "rocks-pebbles", why: "its stone", kind: "base", params: { join: "surface" } }]; }, /^R2 .*only a catalogue material can be a surface/);
  bad(s => { s.setting = "indoors"; }, /^R6 .*setting must be outdoor or enclosed/);
  bad(s => { s.setting = "enclosed"; s.links.push({ block: "sky-dynamic-sky-dome", why: "a sky", kind: "base", params: { join: "part" } }); }, /^R6 .*an enclosed scene has no sky block/);
  bad(s => { s.links.push({ block: "vegetation-nothing", why: "no such block" }); }, /is not a library asset/);
  bad(s => { s.links[1].why = ""; }, /needs a one-line why/);
  // The scene's own wording is held to its tree too: "over a country lane and fields ... against the darker trees" with no lane and no
  // trees listed (Rain's wording before 2026-12-01; Rain is a weather scene now, so the words are set on the test key here).
  const RC2 = JSON.parse(JSON.stringify(RC)); RC2.assets[KEY] = Object.assign({}, RC2.assets[KEY], { show: "rain falling over a country lane and fields, against the darker trees" });
  const p2 = sceneTree(spec(), DATA, LIB, MATS, RC2).problems;
  assert.ok(p2.some(l => /^R10 Irrigation channels \(agriculture-irrigation-channels\): show names "trees"/.test(l)) && p2.some(l => /^R10 .*show names "lane"/.test(l)), p2.join("\n") || "no problems");
  bad(s => { s.planned = { turf: { name: "Turf", parts: s.links } }; }, /the mix planned:turf exists already/);
  bad(s => { s.planned = { "pack-ice": { name: "Pack ice", parts: [s.links[0]] } }; s.links = [{ block: "planned:pack-ice", why: "the ice" }, s.links[2]]; }, /^R4 .*a mix has two or more parts/);
  bad(s => { s.blocks = { "terrain-flat-terrain": [s.links[0]] }; }, /has its blocks already/);
  bad(s => { s.key = "terrain-flat-terrain"; }, /is a scene already/);
  bad(s => { delete s.key; }, /the spec needs a key/);
  bad(s => { s.evidence = "a hunch"; }, /evidence must be picture, framing or name/);
});

test("a new scene may bring its own mix and give a block its parts", () => {
  const s = spec();
  s.planned = { "pack-ice": { name: "Pack ice", note: "Broken sea ice with dark water in the gaps.", parts: s.links.slice(0, 2) } };
  s.links = [{ block: "planned:pack-ice", why: "the water's surface: plates of ice and the gaps between them" }, s.links[2]];
  const r = sceneTree(s, DATA, LIB, MATS, RC);
  assert.deepEqual(r.problems, []);
  assert.equal(r.data.needs["planned:pack-ice"].length, 2);
  assert.deepEqual([r.data.needs[KEY][0].kind, r.data.needs[KEY][0].params.join], ["base", "merge"], "a mix is laid: a base merge by default");
  assert.equal(rolesOf(r.data)["planned:pack-ice"], "mix");
  assert.deepEqual(r.data.planned["pack-ice"], { name: "Pack ice", note: "Broken sea ice with dark water in the gaps." });
});

test("the command line: --new-scene with --check says whether the tree would pass and writes nothing", () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "new-scene-")), before = fs.readFileSync(path.join(ROOT, "catalog/procedural/blocks.json"), "utf8");
  try {
    const run = spec => { const f = path.join(dir, "spec.json"); fs.writeFileSync(f, JSON.stringify(spec)); return spawnSync(process.execPath, [path.join(HERE, "gen_blocks.mjs"), "--new-scene", f, "--check"], { encoding: "utf8", windowsHide: true }); };
    const ok = run(spec());
    assert.equal(ok.status, 0, ok.stderr);
    assert.match(ok.stdout, new RegExp("the new scene " + KEY + " keeps every rule"));
    const s = spec(); s.setting = "enclosed"; s.links.push({ block: "sky-distance-fog", why: "fog", kind: "base", params: { join: "part" } });
    const no = run(s);
    assert.equal(no.status, 1);
    assert.match(no.stderr, /is refused[\s\S]*R6 /);
    assert.equal(fs.readFileSync(path.join(ROOT, "catalog/procedural/blocks.json"), "utf8"), before, "nothing was written");
  } finally { fs.rmSync(dir, { recursive: true, force: true }); }
});
