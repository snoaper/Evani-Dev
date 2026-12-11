// Writes tools/procedural/fixtures/block-rules-cases.json: the shared cases for the decomposition rules (one sound mini
// catalogue and one broken case per rule clause). tools/procedural/block_rules.test.mjs and the unit test in
// tools/evani-guide/src/block_rules.rs both run the file, so the JavaScript check and the Rust check agree line for line.
//   node tools/procedural/fixtures/make-block-rules-cases.mjs
// Each case's `expect` (every line the check gives, sorted) is taken from tools/procedural/block_rules.mjs here; the test
// then holds both sides to it. A case whose `rule` does not appear in its lines is refused, so a case can't go empty.
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { checkRules } from "../block_rules.mjs";
import { applyPatch } from "./patch.mjs";

const SC = { density: 0.1, scale: [0.8, 1.2], lod: 60, impostor: 0 };
const part = (block, why) => ({ block, why, kind: "base", params: { join: "part" } });
const surf = (block, why) => ({ block, why, kind: "base", params: { join: "surface" } });
const scat = (block, why) => ({ block, why, kind: "scatter", params: SC });
const layer = (block, why) => ({ block, why, kind: "layer", params: { mask: [{ by: "slope", max: 20 }], blend: 1, falloff: 0.1 } });

const sound = {
  blocks: {
    version: 3,
    scene_categories: ["terrain"],
    atmosphere: { sky: "sky-dome", fog: "sky-fog" },
    props: { categories: ["vehicles"] },
    families: {},
    words: { terms: { "sky-dome": ["sky", "skies"], "sky-clouds": ["cloud*"], "sky-fog": ["fog*", "haze"], "vegetation-short-grass": ["grass*", "blade*"], "vegetation-flowers": ["flower*", "wildflower*"], "rocks-boulders": ["boulder*", "rock*"], "material:ground.soil": ["soil"], "material:rock": ["rock*", "limestone"], "planned:turf": ["turf"] } },
    landscapes: {
      "terrain-meadow-land": { evidence: "framing", source: "test", setting: "outdoor" },
      "terrain-cave": { evidence: "framing", source: "test", setting: "enclosed" },
    },
    planned: { turf: { name: "Turf", note: "Short grass on soil." } },
    needs: {
      "terrain-meadow-land": [layer("planned:turf", "the ground"), scat("rocks-boulders", "boulders in the grass"), part("sky-dome", "the sky over it"), part("sky-fog", "the far distance")],
      "planned:turf": [scat("vegetation-short-grass", "the blades"), surf("material:ground.soil", "the soil between them")],
      "sky-dome": [part("sky-clouds", "clouds in the sky")],
      "rocks-boulders": [surf("material:rock.lime", "its stone")],
      "terrain-cave": [scat("rocks-boulders", "fallen blocks"), surf("material:ground.soil", "the floor")],
    },
  },
  library: { categories: [
    { id: "terrain", name: "Terrain", ref_class: "scene", assets: [{ id: "meadow-land", name: "Meadow land" }, { id: "cave", name: "Cave" }] },
    { id: "vegetation", name: "Vegetation", ref_class: "object", assets: [{ id: "short-grass", name: "Short grass", ref_class: "scene", staging: "alone" }, { id: "flowers", name: "Wildflowers" }] },
    { id: "rocks", name: "Rocks", ref_class: "object", assets: [{ id: "boulders", name: "Boulders" }] },
    { id: "sky", name: "Sky", ref_class: "scene", assets: [{ id: "dome", name: "Sky dome", staging: "alone" }, { id: "fog", name: "Distance fog", staging: "isolated" }, { id: "clouds", name: "Clouds", staging: "isolated" }] },
    { id: "effects", name: "Effects", ref_class: "object", assets: [{ id: "wind", name: "Wind", ref_class: "behaviour" }] },
    { id: "vehicles", name: "Ground vehicles", ref_class: "object", assets: [{ id: "sedans", name: "Sedans" }] },
  ] },
  materials: { rows: [{ id: "ground.soil", name: "Soil, dark loam", category: "land" }, { id: "rock.lime", name: "Rock, limestone", category: "stone" }] },
  ref_classes: {
    staging: { about: "test", alone: { neutral: [] }, isolated: { neutral: ["sky", "skies"] } },
    categories: { terrain: { show: "the landform filling the middle distance" } },
    assets: {
      "terrain-meadow-land": { show: "a meadow of short grass with boulders under a sky with a few clouds, a light haze far off", view_frame: { "0": { show: "the turf and its soil from the player's view" } } },
      "vegetation-short-grass": { staged: { kind: "cover", show: "a level field of short grass and nothing else", focus: "the short grass only: its blades", subject: "the short grass" } },
      "sky-dome": { staged: { kind: "skyfield", show: "the sky with its clouds over a thin dark strip", focus: "the sky's colour", subject: "the sky" } },
      "sky-fog": { staged: { show: "fog thickening over plain grey blocks under a flat pale sky", focus: "the fog only", subject: "the fog" } },
      "sky-clouds": { staged: { show: "clouds in a plain sky", focus: "the clouds only", subject: "the clouds" } },
    },
    subjects: { assets: { "terrain-meadow-land": { subject: "how the turf, the boulders and the sky fit together" } } },
  },
};

const set = (doc, at, value) => ({ doc, op: "set", path: at, value });
const rm = (doc, at) => ({ doc, op: "remove", path: at });
const C = (name, rule, ...patch) => ({ name, rule, patch });
const cases = [
  C("a name that joins two things", "R1", set("library", "/categories/2/assets/0/name", "Boulders and gravel")),
  C("a family listed with its reason is one subject", "", set("library", "/categories/2/assets/0/name", "Boulders and gravel"), set("blocks", "/families/rocks-boulders", "one kind of thing: loose stone of every size")),
  C("a family entry for a block that is not in the trees", "R1", set("blocks", "/families/rocks-nothing", "no such block")),
  C("a surface that is not a material (an order of work)", "R2", set("blocks", "/needs/rocks-boulders/0", surf("vegetation-short-grass", "prove it small first"))),
  C("the sky hung on a thing", "R2", set("blocks", "/needs/rocks-boulders/-", part("sky-clouds", "clouds behind the rock"))),
  C("a sky block made of ground", "R2", set("blocks", "/needs/sky-dome/-", scat("rocks-boulders", "rocks in the sky"))),
  C("a weather scene wets its own ground and lies in another scene", "", set("library", "/categories/3/assets/-", { id: "rain", name: "Rain" }), set("blocks", "/landscapes/sky-rain", { evidence: "framing", source: "test", setting: "outdoor" }), set("blocks", "/needs/sky-rain", [layer("material:ground.soil", "the ground the rain wets"), part("sky-dome", "the sky"), part("sky-fog", "the fog")]), set("blocks", "/needs/terrain-meadow-land/-", part("sky-rain", "rain falling over the meadow"))),
  C("a weather block that is not a scene can't hold ground", "R2", set("library", "/categories/3/assets/-", { id: "rain", name: "Rain", staging: "isolated" }), set("ref_classes", "/assets/sky-rain", { staged: { show: "rain over plain grey blocks", focus: "the rain only", subject: "the rain" } }), set("blocks", "/needs/sky-rain", [layer("material:ground.soil", "the ground the rain wets")]), set("blocks", "/needs/terrain-meadow-land/-", part("sky-rain", "rain falling over the meadow"))),
  C("a scene scattered inside a scene", "R2", set("blocks", "/needs/terrain-meadow-land/-", scat("terrain-cave", "caves in the meadow"))),
  C("a scene as a surface", "R2", set("blocks", "/needs/terrain-meadow-land/-", surf("terrain-cave", "the cave as ground"))),
  C("a mix that is scattered", "R2", set("blocks", "/needs/terrain-meadow-land/0", scat("planned:turf", "the ground"))),
  C("a behaviour as a part", "R2", set("blocks", "/needs/terrain-meadow-land/-", part("effects-wind", "wind in the grass"))),
  // The owner, 2026-12-07: a road or a track never waits for a car. A movable prop (props.categories) is never a part of a place.
  C("a car scattered on a scene (a movable prop as a part)", "R2", set("blocks", "/needs/terrain-meadow-land/-", scat("vehicles-sedans", "a car on the road"))),
  C("a car on a thing in a scene (a movable prop as a part)", "R2", set("blocks", "/needs/rocks-boulders/-", scat("vehicles-sedans", "a car by the rock"))),
  C("a car with its own parts stands alone, no orphan", "", set("blocks", "/needs/vehicles-sedans", [surf("material:rock.lime", "its stone body")])),
  C("with no props list a car is an ordinary part", "", rm("blocks", "/props"), set("blocks", "/needs/terrain-meadow-land/-", scat("vehicles-sedans", "a car on the road"))),
  C("a material with blocks of its own", "R3", set("blocks", "/needs/material:ground.soil", [scat("rocks-boulders", "stones in the soil")])),
  C("a mix with one part", "R4", rm("blocks", "/needs/planned:turf/1")),
  C("a mix that holds a sky block", "R4", set("blocks", "/needs/planned:turf/-", part("sky-clouds", "clouds over the turf"))),
  C("a mix that holds a scene", "R4", set("blocks", "/needs/planned:turf/-", part("terrain-cave", "a cave in the turf"))),
  C("a mix that holds another mix", "R4", set("blocks", "/planned/lawn", { name: "Lawn" }), set("blocks", "/needs/planned:lawn", [layer("planned:turf", "turf"), scat("vegetation-flowers", "daisies")]), set("blocks", "/needs/terrain-cave/-", layer("planned:lawn", "a lawn"))),
  C("two mixes with the same parts", "R4", set("blocks", "/planned/cave-floor", { name: "Cave floor" }), set("blocks", "/needs/planned:cave-floor", [surf("material:ground.soil", "the floor's soil"), scat("vegetation-short-grass", "grass at the mouth")]), set("blocks", "/needs/terrain-cave/-", layer("planned:cave-floor", "the floor"))),
  C("a mix named like another block", "R5", set("blocks", "/planned/turf/name", "Short grass")),
  C("a terrain asset that is not a scene", "R6", rm("blocks", "/landscapes/terrain-cave"), rm("blocks", "/needs/terrain-cave")),
  C("no atmosphere named", "R6", rm("blocks", "/atmosphere")),
  C("a scene with no setting", "R6", rm("blocks", "/landscapes/terrain-cave/setting")),
  C("a scene made of sky only", "R6", set("blocks", "/needs/terrain-meadow-land", [part("sky-dome", "the sky"), part("sky-fog", "the fog")]), set("blocks", "/needs/terrain-cave/-", layer("planned:turf", "keeps the turf in a tree"))),
  C("an outdoor scene without its fog", "R6", rm("blocks", "/needs/terrain-meadow-land/3")),
  C("an outdoor scene whose sky is not its own part", "R6", set("blocks", "/needs/terrain-meadow-land/2/params/join", "merge")),
  C("an enclosed scene with a sky block", "R6", set("blocks", "/needs/terrain-cave/-", part("sky-clouds", "clouds in the cave"))),
  C("an orphan block", "R7", set("blocks", "/needs/vegetation-flowers", [surf("material:ground.soil", "its soil")])),
  C("a scene whose picture is not the player's view", "R9", set("library", "/categories/0/assets/1/ref_class", "object")),
  C("a scene on a staging", "R9", set("library", "/categories/0/assets/1/staging", "isolated")),
  C("a single block made a scene", "R9", set("library", "/categories/0/assets/1/single_block", "one subject: a hole in the hill")),
  C("a block inside a scene shown as a landscape", "R9", rm("library", "/categories/1/assets/0/staging")),
  C("a staged block with no staged entry", "R9", rm("ref_classes", "/assets/vegetation-short-grass")),
  C("a leaf target that names the sky", "R10", set("ref_classes", "/assets/vegetation-short-grass/staged/show", "a field of short grass under a blue sky with clouds")),
  C("a scene's wording names a block its tree does not list", "R10", set("ref_classes", "/assets/terrain-meadow-land/show", "a meadow of short grass and wildflowers with boulders")),
  C("a scene's view names a block its tree does not list", "R10", set("ref_classes", "/assets/terrain-meadow-land/view_frame/0/show", "the turf with flowers in it")),
  C("a scene's subject line names a block its tree does not list", "R10", set("ref_classes", "/subjects/assets/terrain-meadow-land/subject", "the turf and its flowers")),
  C("a scene's category wording is checked when it has none of its own", "R10", set("ref_classes", "/categories/terrain/show", "the landform under drifting fog")),
  C("a neutral prop is allowed on its own staging only", "R10", set("library", "/categories/3/assets/1/staging", "alone")),
  C("a mix laid from a part that can't be built", "R11", rm("materials", "/rows/0/category")),
  C("a placeholder with no parts and no catalogue entry", "R11", set("blocks", "/planned/bog", { name: "Bog", note: "To be made later." }), set("blocks", "/needs/terrain-cave/-", layer("planned:bog", "a boggy corner"))),
  C("a new block from a scene's picture, not started, can be built once its column starts", "", set("blocks", "/new_blocks", { "cypress-trees": { name: "Cypress trees", category: "vegetation", kind: "object", note: "tall narrow dark trees in the picture" } }), set("blocks", "/needs/terrain-meadow-land/-", scat("new:cypress-trees", "cypresses along the meadow"))),
  C("a new material block can be a surface", "", set("blocks", "/new_blocks", { "tactile-paving": { name: "Tactile paving", category: "land", kind: "material", note: "raised-dot paving" } }), set("blocks", "/needs/terrain-meadow-land/-", surf("new:tactile-paving", "paving at the meadow's gate"))),
  C("a new block with no category can never be built", "R11", set("blocks", "/new_blocks", { "cypress-trees": { name: "Cypress trees", kind: "object", note: "tall narrow dark trees" } }), set("blocks", "/needs/terrain-meadow-land/-", scat("new:cypress-trees", "cypresses along the meadow"))),
  C("a link to a block that does not exist", "R8", set("blocks", "/needs/terrain-cave/-", scat("rocks-nothing", "no such block"))),
  C("a block that needs itself", "R8", set("blocks", "/needs/rocks-boulders/-", scat("rocks-boulders", "itself"))),
  C("a loop", "R8", set("blocks", "/needs/vegetation-short-grass", [part("terrain-meadow-land", "loops back")])),
  C("a scene that is not a library asset", "R8", set("blocks", "/landscapes/terrain-nowhere", { evidence: "name", source: "test", setting: "outdoor" }), set("blocks", "/needs/terrain-nowhere", [surf("material:ground.soil", "ground"), part("sky-dome", "sky"), part("sky-fog", "fog")])),
];

const about = "Shared cases for the decomposition rules (blocks.json `rules`): one sound mini catalogue and one broken case per rule clause. Written by tools/procedural/fixtures/make-block-rules-cases.mjs, never by hand. tools/procedural/block_rules.test.mjs and the unit test in tools/evani-guide/src/block_rules.rs both run them, so the JavaScript check and the Rust check (cargo xtask check) agree line for line. A case's patch is applied to a copy of `sound`: { doc, op: set | remove, path, value }; a path is /key/key/..., an array step is its index, and - appends. `rule` is the rule the case breaks (\"\" means it must stay clean); `expect` is every line of rules R1 to R11 the check must give, sorted. R8 (the graph's own soundness) is worded by each side, so for an R8 case only the rule id is shared.";
const problems = [];
for (const c of cases) {
  const d = applyPatch(sound, c.patch);
  c.expect = checkRules(d.blocks, d.library, d.materials, d.ref_classes).slice().sort();
  if (c.rule === "" && c.expect.length) problems.push(`${c.name}: must be clean, gives ${c.expect.join(" | ")}`);
  if (c.rule && c.rule !== "R8" && !c.expect.some(l => l.startsWith(c.rule + " "))) problems.push(`${c.name}: no ${c.rule} line (${c.expect.join(" | ") || "clean"})`);
}
const base = checkRules(sound.blocks, sound.library, sound.materials, sound.ref_classes);
if (base.length) problems.push("the sound catalogue is not clean: " + base.join(" | "));
if (problems.length) { console.error("block-rules cases: " + problems.join("\n  ")); process.exit(1); }
const file = path.join(path.dirname(fileURLToPath(import.meta.url)), "block-rules-cases.json");
fs.writeFileSync(file, JSON.stringify({ about, sound, cases }, null, 1) + "\n");
console.log(`block-rules cases: wrote ${cases.length} cases`);
