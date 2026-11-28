// One-off record of the 2026-11-13 tree audit (DECISIONS.md "Building-block trees: decomposition rules"): the
// structural changes made to catalog/procedural/blocks.json, each with its reason, and the before/after list per
// scene (docs/BLOCK_TREE_AUDIT.md). Kept so the list can be rebuilt; it refuses to run on an already audited file.
//   node tools/procedural/audit/tree_audit_2026_11_13.mjs            apply to blocks.json (version 2 -> 3) and write the list
//   node tools/procedural/audit/tree_audit_2026_11_13.mjs --list-only <old blocks.json>   rebuild the list from a saved copy
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { formatBlocks } from "../gen_blocks.mjs";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..", "..", "..");
const BJ = path.join(ROOT, "catalog/procedural/blocks.json"), OUT = path.join(ROOT, "docs/BLOCK_TREE_AUDIT.md");
const listOnly = process.argv.indexOf("--list-only");
const before = JSON.parse(fs.readFileSync(listOnly > 0 ? process.argv[listOnly + 1] : BJ, "utf8"));
if (before.version >= 3) { console.error("tree audit: blocks.json is already version " + before.version + " (audited); use --list-only <old copy>"); process.exit(1); }
const d = JSON.parse(JSON.stringify(before)), log = []; // log: { scene | block, op, text, why }
const PART = { kind: "base", params: { join: "part" } };
const SKY = "sky-dynamic-sky-dome", FOG = "sky-distance-fog";
const note = (where, op, text, why) => log.push({ where, op, text, why });

// 1. The rock chain: an order of work, not a part (R2).
for (const p of ["rocks-medium-rocks", "rocks-rounded-river-rocks", "rocks-jagged-rock-formations"]) {
  delete d.needs[p];
  note(p, "removed link", "Pebbles is no longer a required block of it; it is a bottom-level block now", "a boulder is not made of pebbles: \"prove the stone small first\" is an order of work, not a part (R2: only a material can be a surface)");
}
// 2. Two mixes with the same parts are one mix (R4).
d.needs["terrain-caves"] = d.needs["terrain-caves"].map(x => (x.block === "planned:cave-floor" ? { ...x, block: "planned:barren-ground", why: "the floor is dusty packed earth with grit and small stones banked at the walls' feet" } : x));
delete d.needs["planned:cave-floor"]; delete d.planned["cave-floor"];
d.planned["barren-ground"].note = "Packed bare dirt strewn with small stones: barren land, a crater's floor, a cave's floor (where and how it is laid is on each link).";
note("terrain-caves", "merged", "Cave floor merged into Barren ground (the cave now uses Barren ground, laid on its flat floor)", "both were packed dirt with small stones: two mixes with the same parts are one shared block (R4, R5)");
// 3. Every outdoor scene has the sky dome and the distance fog; an enclosed scene has neither (R6).
const FOG_WHY = "every scene is flown through on Evani.app, so its far distance fades into haze", SKY_WHY = "every outdoor scene is lit by the sky and shows it from any height and angle";
for (const k of Object.keys(d.landscapes)) {
  const enclosed = k === "terrain-caves"; d.landscapes[k].setting = enclosed ? "enclosed" : "outdoor";
  if (enclosed) continue;
  for (const [id, name, why] of [[SKY, "Dynamic sky dome", SKY_WHY], [FOG, "Distance fog", FOG_WHY]]) {
    if (d.needs[k].some(x => x.block === id)) continue;
    d.needs[k].push({ block: id, why, ...PART });
    note(k, "added", name + " added as its own part", "R6: every outdoor scene is built the same way, with the one shared sky and the one shared haze");
  }
  // the atmosphere last, sky then fog, in every scene
  const rest = d.needs[k].filter(x => x.block !== SKY && x.block !== FOG);
  d.needs[k] = rest.concat(d.needs[k].filter(x => x.block === SKY), d.needs[k].filter(x => x.block === FOG));
}
// 4. Rolling hills: its approved two-view target and wording show hedgerows and trees; the tree did not list them (R10).
const pick = (p, b) => JSON.parse(JSON.stringify(d.needs[p].find(x => x.block === b)));
const hills = d.needs["terrain-rolling-hills"], at = hills.findIndex(x => x.block === SKY);
hills.splice(at, 0, { ...pick("water-rivers", "trees-hedgerows"), why: "hedgerows run along the field edges in both views of the reference" }, { ...pick("water-rivers", "trees-oak-trees"), why: "a few broadleaf trees stand along the hedges and on the crests" });
note("terrain-rolling-hills", "added", "Hedgerows and Oak trees added (scattered)", "its approved target picture and wording show hedgerows and trees, and a description may only name what the tree lists (R10); both are shared blocks that Rivers already uses");
d.landscapes["terrain-rolling-hills"].source = "proc-refs/terrain-rolling-hills.jpg (two views) and its note: grassy hills, worn stony soil scars with limestone clusters, hedgerows and a few trees along the field edges, a light haze";
// 5. Whys that claimed the rock chain.
d.needs["terrain-mountains"].find(x => x.block === "rocks-medium-rocks").why = "the player view has broken grey boulders at the foot of the slope";

// ---- version 3: the rules and what they need
const order = { about: "", version: 3, draft: "", rule: "", rules: {}, scene_categories: ["terrain"], atmosphere: { sky: SKY, fog: FOG }, families: {}, words: {}, landscapes: d.landscapes, planned: d.planned, needs: d.needs };
order.about = before.about.replace("tools/procedural/gen_blocks.mjs checks it (every id exists, every link has its why, no cycles)", "tools/procedural/gen_blocks.mjs checks it (every id exists, every link has its why and kind, no cycles, and the decomposition rules below: tools/procedural/block_rules.mjs)");
order.draft = "Audited on 2026-11-13 against the decomposition rules (rules below; the before and after list per scene is docs/BLOCK_TREE_AUDIT.md). New scenes are added with node tools/procedural/gen_blocks.mjs --new-scene <spec.json>, which refuses a tree that breaks a rule.";
order.rule = before.rule;
order.rules = {
  about: "The decomposition rules (Chris, 2026-11-13: \"This tree system needs to work right ... take this into consideration across all scenes and how all scenes are made\"). Checked by tools/procedural/block_rules.mjs (and tools/evani-guide/src/block_rules.rs for cargo xtask check); DECISIONS.md \"Building-block trees: decomposition rules\".",
  kinds: "A scene (a root, listed in landscapes) is a whole place a player can stand in and fly through: every terrain asset and the water places. An asset block is a library asset used inside a scene. A material block is a catalogue material and always a leaf. A mix (planned:<id>) is a named, reusable mix of ground parts laid together (turf: short grass on loam) with no shape or generator of its own: it has no column and no picture, is ready when its parts are, and is judged in the scenes that use it.",
  R1: "One subject per block: one kind of thing, one name, one set of things to judge. A family of like things is one subject (pebbles, wildflowers, the sun and moon discs: listed in families with the reason); unlike things joined together (grass and its soil, a field and its sky) are split into parts.",
  R2: "A link is a true part: the block is physically in its parent, on it or covering it. Never an order of work (\"prove the stone on pebbles first\"). Only a catalogue material can be a surface; the sky and the fog hang only on a scene or on a sky block; a sky block is made of sky blocks only; a scene inside a scene is a base; a mix is laid, never scattered; a behaviour is never a part.",
  R3: "A leaf has no parts. A material is always a leaf.",
  R4: "A mix has two or more parts, none of them sky, a scene or another mix. Two mixes with the same parts are one mix: where and how it is laid belongs on the link.",
  R5: "Shared, never copied: a block needed by several scenes (soil, pebbles, the sky) is one block that every scene reuses.",
  R6: "Every scene is built the same way: its ground (surfaces and covers), the things on it, its water where it has any, and outdoors the one sky dome and the one distance fog, linked by the scene itself (every scene becomes a free-roam Scene on Evani.app, so its sky and far distance are always seen). An enclosed scene (a cave) has neither. Every terrain asset is a scene.",
  R7: "No orphans: every block is reached from a scene.",
  R8: "The graph is sound: every id exists, every link has a one-line why and its kind, and there are no cycles.",
  R9: "Framing follows the role. A scene is shown from the player's view (and from above where it has two views). Every other block is shown alone, so the picture is only that block: a thing as a studio still; a material as a sample; an air effect on plain grey blocks; a ground or water cover from standing height looking down ahead, filling the frame from the near ground to the far field with no skyline (a straight-down close-up would lose the near-to-far falloff a game shows); a rock face square on, filling the frame; the sky over a thin featureless ground strip.",
  R10: "A target description names only the block itself, its listed parts and its staging's neutral props. A scene's wording may name only what its tree lists: anything else is taken out of the wording or added to the tree.",
  R12: "Judged where it is built: a block's own look is scored in its own column. A scene's column scores how its blocks are placed and fit together, not the look of each block.",
};
order.families = { "sky-sun-and-moon-discs": "one kind of thing (a disc in the sky) drawn by one generator and judged by the same things (shape, true size, limb, glow); the moon is lit from the sun's direction" };
order.words = {
  about: "R10's word list: the words that name a block of their own. A key is a block id, or the start of one (water-, material:rock). A description may use a word only when the block itself, or a block under it, owns it (or its staging lists it as a neutral prop). A word in no list is free. Light (the time line), the horizon line and the exclusion list (\"no sky, no trees\") are not checked.",
  terms: {
    "sky-dynamic-sky-dome": ["sky", "skies"], "sky-volumetric-looking-clouds": ["cloud*", "cumulus"], "sky-sun-and-moon-discs": ["sun", "moon", "disc*", "crescent"], "sky-distance-fog": ["fog*", "haze", "hazy", "mist*"],
    "vegetation-short-grass": ["grass*", "turf", "lawn", "blade*"], "vegetation-long-grass": ["grass*", "blade*"], "vegetation-wildflowers": ["flower*", "wildflower*"], "vegetation-shrubs": ["shrub*", "bush*", "scrub"], "vegetation-reeds": ["reed*"], "vegetation-moss-patches": ["moss*"],
    "trees-oak-trees": ["oak*", "tree*"], "trees-pine-trees": ["pine*", "conifer*", "tree*"], "trees-hedgerows": ["hedge*", "hedgerow*"], "trees-tree-canopies": ["canop*", "tree*", "branch*", "leaf", "leaves", "crown*"], "trees-dense-forest-clusters": ["forest*", "wood", "woods", "tree*", "trunk*", "branch*", "crown*", "canop*"],
    "rocks-pebbles": ["pebble*", "gravel", "stone*"], "rocks-small-stones": ["stone*", "grit"], "rocks-medium-rocks": ["rock*", "boulder*", "stone*"], "rocks-rounded-river-rocks": ["rock*", "stone*", "cobble*"], "rocks-jagged-rock-formations": ["rock*", "stone*"], "rocks-scree-slopes": ["scree", "talus", "rock*", "stone*"], "rocks-rock-walls": ["rock*"],
    "agriculture-crop-rows": ["crop*", "planted"], "architecture-walls": [], "effects-water-splashes": ["splash*", "spray"],
    "water-ocean-waves": ["wave*", "swell"], "water-wave-foam": ["foam", "lace", "surf", "swash"],
    "water-": ["water*", "river*", "stream*", "lake*", "pond*", "sea", "ocean*", "marsh*", "pool*", "rapid*", "shore*"],
    "terrain-beaches": ["beach*"], "roads-": ["road*", "track*", "path*", "lane*"], "buildings-": ["building*", "house*", "farm*", "barn*"],
    "material:ground.sand": ["sand*"], "material:ground.soil": ["soil", "loam", "dirt"], "material:ground.mud": ["mud*"], "material:ground.snow": ["snow*"], "material:ground.grass": ["grass*"], "material:rock": ["rock*", "stone*", "limestone", "sandstone"], "material:bark": ["bark"], "material:leaf": ["leaf", "leaves"], "material:needle": ["needle*"],
    "planned:turf": ["turf"], "planned:meadow": ["meadow*"], "planned:alpine-meadow": ["meadow*"], "planned:dry-wash": ["wash"], "planned:gravel-bar": ["gravel"], "planned:riverbank": ["riverbank*"], "planned:lakeshore": ["shore*", "lakeshore*"], "planned:dune-grass": ["marram"], "planned:marsh-ground": ["marsh*"], "planned:stony-scar": ["scar*"], "planned:barren-ground": [],
  },
};
// formatBlocks keeps landscapes / planned / needs one entry per line; the new objects are written as one line each.
if (listOnly < 0) fs.writeFileSync(BJ, formatBlocks(order));

// ---- the before and after list
const A = {}; for (const c of JSON.parse(fs.readFileSync(path.join(ROOT, "catalog/procedural/library.json"), "utf8")).categories) for (const a of c.assets) A[c.id + "-" + a.id] = a.name;
const M = {}; for (const r of JSON.parse(fs.readFileSync(path.join(ROOT, "catalog/materials/materials.json"), "utf8")).rows) M["material:" + r.id] = r.name;
const nm = (g, id) => A[id] || M[id] || (g.planned[id.slice(8)] || {}).name || id;
const line = (g, id) => (g.needs[id] || []).map(x => nm(g, x.block) + (id.startsWith("planned:") ? "" : (g.needs[x.block] ? " (" + g.needs[x.block].map(y => nm(g, y.block)).join(", ") + ")" : ""))).join("; ") || "(a bottom-level block)";
const md = ["# Building-block trees: the audit of 2026-11-13, before and after", "",
  "Written by `tools/procedural/audit/tree_audit_2026_11_13.mjs` (the record of the changes; do not edit by hand). The rules are in `catalog/procedural/blocks.json` (`rules`), DECISIONS.md \"Building-block trees: decomposition rules\" and docs/ASSET_STUDIO_GUIDE.md \"Building blocks\". A block in brackets lists what it is made of.", "",
  "## Every scene", ""];
for (const k of Object.keys(before.landscapes)) {
  const mine = log.filter(l => l.where === k), via = log.filter(l => l.where !== k && before.needs[l.where] && (function under(id, seen = new Set()) { (before.needs[id] || []).forEach(x => { if (!seen.has(x.block)) { seen.add(x.block); under(x.block, seen); } }); return seen; })(k).has(l.where));
  md.push(`### ${nm(before, k)} (${d.landscapes[k].setting})`, "", `- Before: ${line(before, k)}`, `- After: ${line(d, k)}`);
  if (!mine.length && !via.length) md.push("- No change to its structure: it already met the rules.");
  for (const l of mine) md.push(`- ${l.op[0].toUpperCase() + l.op.slice(1)}: ${l.text}. Why: ${l.why}.`);
  for (const l of via) md.push(`- Inside its block ${nm(before, l.where)}: ${l.op}: ${l.text}. Why: ${l.why}.`);
  md.push("");
}
md.push("## Shared blocks that changed", "");
for (const l of log.filter(l => !before.landscapes[l.where])) md.push(`- **${nm(before, l.where)}**: ${l.op}: ${l.text}. Why: ${l.why}.`);
md.push("", "<!-- audit:targets -->", "<!-- /audit:targets -->", "");
const old = fs.existsSync(OUT) ? fs.readFileSync(OUT, "utf8") : "", keep = /<!-- audit:targets -->[\s\S]*?<!-- \/audit:targets -->/.exec(old);
fs.writeFileSync(OUT, keep ? md.join("\n").replace(/<!-- audit:targets -->[\s\S]*?<!-- \/audit:targets -->/, keep[0]) : md.join("\n"));
console.log(`tree audit: ${log.length} structural change(s)` + (listOnly < 0 ? ", blocks.json is version 3" : "") + ", list in docs/BLOCK_TREE_AUDIT.md");
