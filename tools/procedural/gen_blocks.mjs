// Building blocks for Asset Studio (docs/ASSET_STUDIO_GUIDE.md "Building blocks"): what each landscape and each block is made of.
// Reads catalog/procedural/blocks.json (the graph), catalog/procedural/library.json (procedural assets) and
// catalog/materials/materials.json (catalogue materials), checks the graph (every id exists, every link says why it helps and HOW: its
// kind, layer / scatter / base, with its params; no duplicate or self links, no cycles) and writes:
//   tools/evani-commons-tab/blockdata.js   the tab's copy (window.ASBLOCKS): each block resolved to its tab column (type, category, name)
//   docs/ASSET_STUDIO_GUIDE.md             the per-landscape table between <!-- blocks:table --> and <!-- /blocks:table -->
//   crates/evani-procedural-lib/src/blocks_table.rs  the engine's copy (evani_procedural::compose assembles an asset from it)
// node tools/procedural/gen_blocks.mjs          write both
// node tools/procedural/gen_blocks.mjs --check  fail (exit 1) when any is out of date or the graph is wrong
// node tools/procedural/gen_blocks.mjs --migrate  upgrade an older list (links without kinds) to typed links, backing it up first
// node tools/procedural/gen_blocks.mjs --new-scene <spec.json>  add a new scene's tree (sceneTree() below): it is checked against
//   the graph checks and the decomposition rules first and refused when it breaks one; with --check nothing is written
// node tools/procedural/gen_blocks.mjs --apply-types  give every scene root its type's links (blocks.json scene_types,
//   applySceneTypes() below; held scenes are never changed); a plain run only notes the scenes that lack them
// node tools/procedural/gen_blocks.mjs --scene-count  list every item the tab shows under Scenes with fewer than two blocks
// Every run first generates each scene's links from its record in catalog/procedural/scene_elements.json (applyElements below:
//   picture first, docs/ASSET_STUDIO_GUIDE.md "Scene elements"); a held scene (a started column) is staged, never written; with
//   --check a difference is only a note (no new failing gate)
// node tools/procedural/gen_blocks.mjs --release <scene>  the one step that applies a held scene's record once its column ends
// node tools/procedural/gen_blocks.mjs --elements-report <file.md>  the per-scene report: elements, where found, blocks, new blocks, gaps
// The checks are checkBlocks() below and checkRules() in block_rules.mjs (the decomposition rules); tools/procedural/gen_blocks.test.mjs
// and tools/procedural/block_rules.test.mjs test them (node --test).
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { checkRules, rolesOf, assetsOf, listedAsScene } from "./block_rules.mjs";

const WHY_MAX = 200;
const KINDS = { material: "material:", planned: "planned:", new: "new:" };

/* ---------- typed links (blocks.json version 2; DECISIONS.md "Typed building-block links") ----------
   Every link says HOW the child feeds its parent: { block, why, kind, params }.
   - layer:   a material layer blended into the parent's surface by a mask: params { mask: [term...], blend, falloff, condition? }.
              A term is { by: slope | height | curvature | noise, min?, max?, scale? (noise only, patches per metre) }: slope in degrees
              (0..90), height a fraction of the parent's height span (0..1), curvature -1..1 (below 0 concave: cracks, hollows), noise
              0..1. blend is the layer's weight (0..1], falloff the soft edge as a fraction of each term's range (0..1). condition names
              the engine's shader layer that draws it (evani-material-recipes' condition layers), when it has one.
   - scatter: instanced copies: params { density (per m2), scale [min, max], lod (m), impostor (m, 0 = none, else at least lod),
              slope? [min, max] degrees, height? [min, max] 0..1, avoid_water? }.
   - base:    geometry or base shape: params { join: merge (joined into the parent's own meshes) | part (its own draw: sky, sea,
              a separate piece) | surface (the parent wears its surface: always a catalogue material, rule R2) }. */
export const EDGE_KINDS = ["layer", "scatter", "base"];
export const MASKS = { slope: { lo: 0, hi: 90, unit: "°" }, height: { lo: 0, hi: 1, unit: "" }, curvature: { lo: -1, hi: 1, unit: "" }, noise: { lo: 0, hi: 1, unit: "" } };
export const CONDITIONS = ["wet", "mud", "dust", "snow", "wear", "oxide", "growth", "blood"];
export const JOINS = ["merge", "part", "surface"];
const PARAMS = { layer: { req: ["mask", "blend", "falloff"], opt: ["condition"] }, scatter: { req: ["density", "scale", "lod", "impostor"], opt: ["slope", "height", "avoid_water"] }, base: { req: ["join"], opt: [] } };
const num = x => typeof x === "number" && Number.isFinite(x);
const pair = (x, lo, hi, strict) => Array.isArray(x) && x.length === 2 && num(x[0]) && num(x[1]) && x[0] >= lo && x[1] <= hi && (strict ? x[0] < x[1] : x[0] <= x[1]);

/* The problems with one link's kind and params (strings; empty when fine). childKind: "asset" | "material" | "planned". */
export function checkEdge(x, at, childKind) {
  const out = [];
  if (x.kind === undefined) return [`${at}: no kind (layer, scatter or base); an older list is upgraded by node tools/procedural/gen_blocks.mjs --migrate`];
  if (!EDGE_KINDS.includes(x.kind)) return [`${at}: unknown kind "${x.kind}" (a link is a layer, a scatter or a base)`];
  const P = PARAMS[x.kind], p = x.params;
  if (!p || typeof p !== "object" || Array.isArray(p)) return [`${at}: a ${x.kind} link needs params (${P.req.join(", ")})`];
  const miss = P.req.filter(k => p[k] === undefined); if (miss.length) out.push(`${at}: the ${x.kind} link is missing ${miss.join(", ")}`);
  const extra = Object.keys(p).filter(k => !P.req.includes(k) && !P.opt.includes(k)); if (extra.length) out.push(`${at}: unknown ${x.kind} param(s) ${extra.join(", ")}`);
  if (x.kind === "layer") {
    if (p.mask !== undefined) {
      if (!Array.isArray(p.mask) || !p.mask.length) out.push(`${at}: mask must list one or more terms ({ by, min?, max? })`);
      else p.mask.forEach((t, i) => {
        const m = t && MASKS[t.by], ta = `${at}: mask[${i}]`;
        if (!m) { out.push(`${ta}: by must be ${Object.keys(MASKS).join(", ")}`); return; }
        const bad = Object.keys(t).filter(k => !["by", "min", "max", "scale"].includes(k)); if (bad.length) out.push(`${ta}: unknown field(s) ${bad.join(", ")}`);
        if (t.min === undefined && t.max === undefined) out.push(`${ta}: a ${t.by} term needs a min or a max threshold`);
        for (const k of ["min", "max"]) if (t[k] !== undefined && (!num(t[k]) || t[k] < m.lo || t[k] > m.hi)) out.push(`${ta}: ${k} must be a number from ${m.lo} to ${m.hi}`);
        if (num(t.min) && num(t.max) && t.min >= t.max) out.push(`${ta}: min must be below max`);
        if (t.scale !== undefined && (t.by !== "noise" || !num(t.scale) || t.scale <= 0)) out.push(`${ta}: scale (patches per metre, above 0) is for noise terms only`);
      });
    }
    if (p.blend !== undefined && (!num(p.blend) || p.blend <= 0 || p.blend > 1)) out.push(`${at}: blend must be above 0 and at most 1`);
    if (p.falloff !== undefined && (!num(p.falloff) || p.falloff < 0 || p.falloff > 1)) out.push(`${at}: falloff must be from 0 to 1`);
    if (p.condition !== undefined && !CONDITIONS.includes(p.condition)) out.push(`${at}: condition must be one of the engine's shader layers (${CONDITIONS.join(", ")})`);
  } else if (x.kind === "scatter") {
    if (childKind === "material") out.push(`${at}: a material can't be scattered (make it a layer, or a base surface)`);
    if (p.density !== undefined && (!num(p.density) || p.density <= 0 || p.density > 1000)) out.push(`${at}: density (copies per m2) must be above 0 and at most 1000`);
    if (p.scale !== undefined && !pair(p.scale, 0.001, 100, false)) out.push(`${at}: scale must be [min, max] with 0 < min <= max <= 100`);
    if (p.lod !== undefined && (!num(p.lod) || p.lod <= 0)) out.push(`${at}: lod (metres to the lower detail) must be above 0`);
    if (p.impostor !== undefined && (!num(p.impostor) || p.impostor < 0 || (p.impostor > 0 && num(p.lod) && p.impostor < p.lod))) out.push(`${at}: impostor (metres) must be 0 (none) or at least lod`);
    if (p.slope !== undefined && !pair(p.slope, 0, 90, true)) out.push(`${at}: slope must be [min, max] degrees from 0 to 90`);
    if (p.height !== undefined && !pair(p.height, 0, 1, true)) out.push(`${at}: height must be [min, max] from 0 to 1`);
    if (p.avoid_water !== undefined && typeof p.avoid_water !== "boolean") out.push(`${at}: avoid_water must be true or false`);
  } else if (x.kind === "base") {
    if (p.join !== undefined && !JOINS.includes(p.join)) out.push(`${at}: join must be ${JOINS.join(", ")}`);
    if (childKind === "material" && (p.join === "merge" || p.join === "part")) out.push(`${at}: a material has no geometry: use join surface, or make it a layer`);
  }
  return out;
}

/* Defaults for an untyped link (Chris confirmed, 2026-11-08): snow on high, flat ground; moss in low, shady cracks (low and concave:
   the curvature stands in for low light); small objects scattered sparsely. */
export const SNOW = { mask: [{ by: "height", min: 0.6 }, { by: "slope", max: 35 }], blend: 0.9, falloff: 0.15, condition: "snow" };
export const MOSS = { mask: [{ by: "height", max: 0.4 }, { by: "curvature", max: -0.1 }], blend: 0.8, falloff: 0.2, condition: "growth" };
const LAYER_PLANNED = {
  "stony-scar": { mask: [{ by: "slope", min: 30 }], blend: 1, falloff: 0.1 },
  "alpine-meadow": { mask: [{ by: "height", min: 0.15, max: 0.6 }, { by: "slope", max: 30 }], blend: 1, falloff: 0.15 },
  "meadow": { mask: [{ by: "slope", max: 20 }, { by: "height", max: 0.5 }], blend: 1, falloff: 0.15 },
  "dry-wash": { mask: [{ by: "height", max: 0.1 }, { by: "curvature", max: -0.2 }], blend: 1, falloff: 0.1 },
  "dune-grass": { mask: [{ by: "height", min: 0.3 }, { by: "noise", min: 0.4, scale: 0.2 }], blend: 1, falloff: 0.2 },
  "barren-ground": { mask: [{ by: "slope", max: 25 }], blend: 1, falloff: 0.1 },
};
const sc = (density, scale, lod, impostor, more) => Object.assign({ density, scale, lod, impostor }, more || {});
const SCATTER = {
  "rocks-pebbles": sc(0.4, [0.6, 1.4], 25, 0, { avoid_water: true }),
  "rocks-small-stones": sc(0.4, [0.6, 1.4], 25, 0, { avoid_water: true }),
  "rocks-medium-rocks": sc(0.02, [0.7, 1.4], 80, 250, { slope: [0, 45] }),
  "rocks-rounded-river-rocks": sc(0.1, [0.6, 1.3], 60, 0, { avoid_water: false }),
  "rocks-jagged-rock-formations": sc(0.01, [0.7, 1.3], 120, 400),
  "trees-oak-trees": sc(0.002, [0.8, 1.2], 120, 600, { slope: [0, 30], avoid_water: true }),
  "trees-pine-trees": sc(0.05, [0.8, 1.25], 120, 600, { slope: [0, 35], avoid_water: true }),
  "trees-dense-forest-clusters": sc(0.002, [0.8, 1.2], 200, 1200, { slope: [0, 35], height: [0, 0.6], avoid_water: true }),
  "trees-tree-canopies": sc(0.005, [0.8, 1.2], 150, 800, { avoid_water: true }),
  "trees-hedgerows": sc(0.002, [0.9, 1.1], 120, 500, { slope: [0, 20], avoid_water: true }),
  "vegetation-short-grass": sc(4, [0.8, 1.2], 40, 0, { slope: [0, 40], avoid_water: true }),
  "vegetation-long-grass": sc(3, [0.8, 1.3], 40, 0, { slope: [0, 45], avoid_water: true }),
  "vegetation-wildflowers": sc(0.3, [0.8, 1.2], 30, 0, { slope: [0, 30], avoid_water: true }),
  "vegetation-shrubs": sc(0.05, [0.7, 1.3], 60, 250, { slope: [0, 40], avoid_water: true }),
  "vegetation-reeds": sc(1, [0.8, 1.2], 40, 0, { height: [0, 0.2], avoid_water: false }),
  "agriculture-crop-rows": sc(0.05, [0.9, 1.1], 80, 300, { slope: [0, 15] }),
};
const PART = /^(sky-|effects-|architecture-)|^water-(oceans|streams|wave-foam|rivers|lakes)$|^rocks-scree-slopes$/;
const MERGE = /^terrain-|^rocks-rock-walls$|^water-ocean-waves$/;
const copy = o => JSON.parse(JSON.stringify(o));
/* The default { kind, params } of a link from parent to child (an id); childKind as in checkEdge. */
export function defaultEdge(parent, child, childKind) {
  if (childKind === "material") {
    if (/snow/.test(child)) return { kind: "layer", params: copy(SNOW) };
    if (/moss/.test(child)) return { kind: "layer", params: copy(MOSS) };
    return { kind: "base", params: { join: "surface" } };
  }
  if (childKind === "planned") { const p = LAYER_PLANNED[child.slice(KINDS.planned.length)]; return p ? { kind: "layer", params: copy(p) } : { kind: "base", params: { join: "merge" } }; }
  if (child === "vegetation-moss-patches") return { kind: "layer", params: copy(MOSS) };
  if (PART.test(child)) return { kind: "base", params: { join: "part" } };
  if (MERGE.test(child)) return { kind: "base", params: { join: "merge" } };
  return { kind: "scatter", params: copy(SCATTER[child] || sc(0.1, [0.8, 1.2], 60, 0)) };
}
const childKindOf = id => (typeof id === "string" && id.startsWith(KINDS.material) ? "material" : typeof id === "string" && id.startsWith(KINDS.planned) ? "planned" : typeof id === "string" && id.startsWith(KINDS.new) ? "new" : "asset");
/* An older list (version 1, links without kinds) upgraded: every untyped link gets its default. Typed links are kept as they are.
   Returns { data (a copy, version 2), migrated (links filled in) }. */
export function migrateBlocks(data) {
  const d = copy(data || {}); let migrated = 0;
  for (const [id, list] of Object.entries(d.needs || {})) if (Array.isArray(list)) list.forEach(x => { if (x && typeof x.block === "string" && x.kind === undefined && x.params === undefined) { Object.assign(x, defaultEdge(id, x.block, childKindOf(x.block))); migrated++; } });
  if (migrated || !d.version || d.version < 2) d.version = 2;
  return { data: d, migrated };
}
/* A new scene's tree, right by construction (DECISIONS.md "Building-block trees: decomposition rules"; rule R6). The spec:
     { key, setting: "outdoor" | "enclosed", evidence: "picture" | "framing" | "name", source,
       links:   [{ block, why, kind?, params? }],                      the scene's own blocks (its ground, the things on it, its water)
       planned: { <id>: { name, note?, parts: [link...] } },           optional: new mixes, each with its parts
       blocks:  { <block id>: [link...] } }                            optional: the parts of a block that has no tree yet
   key is the scene's library asset key. An outdoor scene gets the sky dome and the distance fog (blocks.json atmosphere) linked by
   itself; a link without a kind gets its default (defaultEdge). Returns { data, problems }: data is a copy of the catalogue with
   the scene added, problems every line the graph checks (checkBlocks) and the decomposition rules (checkRules) give for it. A tree
   with problems is never written: fix the spec (or the scene's wording in ref_classes.json) and run it again. */
export function sceneTree(spec, data, lib, mats, rc) {
  const s = spec && typeof spec === "object" ? spec : {}, d = copy(data || {}), problems = [];
  d.landscapes = d.landscapes || {}; d.needs = d.needs || {}; d.planned = d.planned || {};
  if (typeof s.key !== "string" || !s.key) return { data: d, problems: ["new scene: the spec needs a key (the scene's library asset key, <category>-<asset>)"] };
  if (d.landscapes[s.key]) return { data: d, problems: [`new scene: ${s.key} is a scene already (change its tree in catalog/procedural/blocks.json)`] };
  const typed = (parent, x) => {
    const y = { block: x.block, why: x.why }, def = typeof x.block === "string" ? defaultEdge(parent, x.block, childKindOf(x.block)) : null;
    const kind = x.kind !== undefined ? x.kind : def ? def.kind : undefined, params = x.params !== undefined ? x.params : def && def.kind === kind ? def.params : undefined;
    if (kind !== undefined) y.kind = kind;
    if (params !== undefined) y.params = params;
    return y;
  };
  const add = (id, links, what) => {
    if (!Array.isArray(links) || !links.length) { problems.push(`new scene: ${what} must list one or more links ({ block, why })`); return; }
    d.needs[id] = (d.needs[id] || []).concat(links.map(x => typed(id, x && typeof x === "object" ? x : {})));
  };
  for (const [pid, p] of Object.entries(s.planned || {})) {
    if (d.planned[pid]) { problems.push(`new scene: the mix planned:${pid} exists already: link it (a block needed in several places is one shared block, rule R5)`); continue; }
    d.planned[pid] = p && p.note ? { name: p.name, note: p.note } : { name: p && p.name };
    add(KINDS.planned + pid, p && p.parts, `planned.${pid}.parts`);
  }
  for (const [id, links] of Object.entries(s.blocks || {})) {
    if (d.needs[id]) problems.push(`new scene: ${id} has its blocks already (a block has one tree, shared by every scene that uses it, rule R5)`);
    else add(id, links, `blocks.${id}`);
  }
  const links = Array.isArray(s.links) ? s.links.slice() : [], atm = d.atmosphere || {};
  if (s.setting === "outdoor") for (const [id, why] of [[atm.sky, "the sky over the scene, seen from everywhere in it"], [atm.fog, "the far distance fades into the air"]]) if (id && !links.some(x => x && x.block === id)) links.push({ block: id, why, kind: "base", params: { join: "part" } });
  add(s.key, links, "links");
  d.landscapes[s.key] = { evidence: s.evidence, source: s.source, setting: s.setting };
  const typed2 = applySceneTypes(d).data; // the scene's type adds its links (scene_types), so a new scene is built like the others
  problems.push(...checkBlocks(typed2, lib, mats).problems, ...checkRules(typed2, lib, mats, rc));
  return { data: typed2, problems };
}
/* ---------- scene types (blocks.json scene_types; DECISIONS.md "Scene types: the blocks every scene of a kind has") ----------
   The owner (2026-12-01): "a scene is always made up of multiple blocks ... every asset material that is inside the reference needs to
   be underneath in that block tree", with the likely extras a player expects (a car and wet weather at a road junction). A scene
   TYPE is a library category (roads, water ...); its entry lists the links every scene root of that category gets on top of its own:
     scene_types.<category> = { about, links: [{ block, why, kind?, params?, settings?: ["outdoor" | "enclosed"] }] }
   and scene_types.hold names the started scenes the rule never changes (a column, rounds or a recorded version: a new block under them
   would hold back their next rounds), each with the reason. A link a scene already has is kept as it is; nothing is ever removed.
   applySceneTypes() is the one place the rule is applied: --apply-types writes it, --new-scene applies it by itself. */
export const catOfKey = key => String(key).split("-")[0];
export function applySceneTypes(data) {
  const d = copy(data || {}), T = d.scene_types && typeof d.scene_types === "object" ? d.scene_types : {}, hold = T.hold && typeof T.hold === "object" ? T.hold : {};
  const added = [];
  d.needs = d.needs || {};
  for (const [key, L] of Object.entries(d.landscapes || {})) {
    const type = T[catOfKey(key)];
    if (!type || !Array.isArray(type.links) || Object.prototype.hasOwnProperty.call(hold, key)) continue;
    const list = d.needs[key] = Array.isArray(d.needs[key]) ? d.needs[key] : [];
    for (const x of type.links) {
      if (!x || typeof x.block !== "string" || x.block === key || list.some(y => y && y.block === x.block)) continue;
      if (Array.isArray(x.settings) && !x.settings.includes((L || {}).setting)) continue;
      const def = defaultEdge(key, x.block, childKindOf(x.block)), kind = x.kind !== undefined ? x.kind : def.kind;
      list.push({ block: x.block, why: x.why, kind, params: copy(x.params !== undefined ? x.params : def.kind === kind ? def.params : {}) });
      added.push({ scene: key, block: x.block });
    }
  }
  return { data: d, added };
}
/* ---------- scene elements (catalog/procedural/scene_elements.json; DECISIONS.md "Scene elements: the block list comes from the picture") ----------
   The owner (2026-12-01): "we're doing it the other way round". Each scene's record lists every distinct kind of thing its reference
   shows ({ thing, where: wording | picture | both | kept, block, as? }); the scene's links are generated from it, so the record and
   the list cannot drift: one link per block (several things on one block merge into one link), in the record's order, an existing
   link's why, kind and params kept; then its type's links (applySceneTypes) and, outdoors, the sky and the fog. A link the scene has
   that the record does not name is kept at the end and reported as drift (nothing is ever removed). A held scene (scene_types.hold:
   a started column) is never written: its list is staged (returned in `staged`) until --release <key> applies it. */
const PRESET = {
  surface: { kind: "base", params: { join: "surface" } },
  patches: { kind: "layer", params: { mask: [{ by: "noise", min: 0.55, scale: 0.1 }], blend: 1, falloff: 0.2 } },
  rock: { kind: "layer", params: { mask: [{ by: "slope", min: 40 }], blend: 1, falloff: 0.15 } },
  part: { kind: "base", params: { join: "part" } },
  merge: { kind: "base", params: { join: "merge" } },
};
export const ELEMENT_WHERE = ["wording", "picture", "both", "kept"];
const WHERE_SAYS = { wording: "named in the wording", picture: "seen in the picture", both: "in the wording and the picture", kept: "kept: linked before, not in the reference" };
const oneLine = s => { const t = String(s).replace(/\s+/g, " ").trim(); return t.length <= WHY_MAX ? t : t.slice(0, t.lastIndexOf(" ", WHY_MAX - 1)) + "…"; };
const own = (o, k) => !!o && Object.prototype.hasOwnProperty.call(o, k);
/* The new blocks (new:<id>) only held scenes' records link: they wait with those scenes, so they are not unused. */
export function stagedNew(data, rec) {
  const hold = ((data || {}).scene_types || {}).hold || {}, out = new Set();
  for (const [key, r] of Object.entries((rec && rec.scenes) || {})) if (own(hold, key)) for (const e of (r && r.elements) || []) if (e && typeof e.block === "string" && e.block.startsWith(KINDS.new)) out.add(e.block);
  return out;
}
/* The problems with the records themselves (strings): every scene a known setting, every element a thing, a where and a block. */
export function checkElements(rec) {
  const out = [], R = rec && typeof rec === "object" ? rec : {};
  if (!R.scenes || typeof R.scenes !== "object") return ["scene_elements.json: no scenes"];
  for (const [key, r] of Object.entries(R.scenes)) {
    const at = `scene_elements.${key}`;
    if (!r || !["outdoor", "enclosed"].includes(r.setting)) out.push(`${at}: setting must be outdoor or enclosed`);
    if (!r || !Array.isArray(r.elements) || !r.elements.length) { out.push(`${at}: lists no elements`); continue; }
    if (!Array.isArray(r.pictures) || (!r.pictures.length && !/picture not made yet/.test(r.status || ""))) out.push(`${at}: names no picture and is not marked "picture not made yet: re-check when it exists"`);
    r.elements.forEach((e, i) => {
      if (!e || typeof e.thing !== "string" || !e.thing.trim()) out.push(`${at}.elements[${i}]: needs the thing it is`);
      if (!e || !ELEMENT_WHERE.includes(e.where)) out.push(`${at}.elements[${i}]: where must be ${ELEMENT_WHERE.join(", ")}`);
      if (!e || typeof e.block !== "string" || !e.block) out.push(`${at}.elements[${i}]: needs the block it maps to`);
      else if (e.block === key) out.push(`${at}.elements[${i}]: ${e.thing} is the scene itself (list it under gaps with why, or leave it out)`);
      if (e && e.as !== undefined && !own(PRESET, e.as)) out.push(`${at}.elements[${i}]: as must be ${Object.keys(PRESET).join(", ")}`);
    });
  }
  return out;
}
/* A scene's links from its record (see above). data: blocks.json; r: the scene's record. Returns { list, drift }. */
export function linksFromElements(data, key, r) {
  const d = data || {}, cur = Array.isArray((d.needs || {})[key]) ? d.needs[key] : [], byBlock = new Map(), order = [];
  for (const e of r.elements || []) {
    if (!e || typeof e.block !== "string" || e.block === key) continue;
    if (!byBlock.has(e.block)) { byBlock.set(e.block, []); order.push(e.block); }
    byBlock.get(e.block).push(e);
  }
  const lands = d.landscapes || {}, fresh = d.new_blocks || {};
  const list = order.map(block => {
    const es = byBlock.get(block), had = cur.find(x => x && x.block === block);
    if (had) return copy(had);
    const where = es.every(e => e.where === es[0].where) ? WHERE_SAYS[es[0].where] : "in the reference";
    const why = oneLine(es.map(e => e.thing).join("; ") + " (" + where + ")");
    const as = (es.find(e => e.as) || {}).as, ck = childKindOf(block);
    let def;
    if (as) def = PRESET[as];
    else if (own(lands, block)) def = PRESET[/^terrain-/.test(block) ? "merge" : "part"]; // a scene inside a scene is a base (rule R2)
    else if (ck === "new") def = (fresh[block.slice(KINDS.new.length)] || {}).kind === "material" ? PRESET.patches : { kind: "scatter", params: sc(0.1, [0.8, 1.2], 60, 0) };
    else if (ck === "material" && !/snow|moss/.test(block)) def = PRESET.patches;
    else def = defaultEdge(key, block, ck);
    return { block, why, kind: def.kind, params: copy(def.params) };
  });
  const atm = d.atmosphere || {};
  if (r.setting === "outdoor") for (const [id, why] of [[atm.sky, "the sky over the scene, seen from everywhere in it"], [atm.fog, "the far distance fades into the air"]]) if (id && !list.some(x => x.block === id)) list.push(cur.find(x => x && x.block === id) ? copy(cur.find(x => x.block === id)) : { block: id, why, kind: "base", params: { join: "part" } });
  const type = ((d.scene_types || {})[catOfKey(key)] || {}).links || [], fromType = new Set(type.map(x => x && x.block));
  const drift = [];
  for (const x of cur) if (x && !list.some(y => y.block === x.block)) { list.push(copy(x)); if (!fromType.has(x.block)) drift.push(x.block); }
  return { list, drift };
}
const sourceOf = r => (r.pictures && r.pictures.length ? `catalog/procedural/scene_elements.json: ${r.pictures.map(p => `the ${p.style} picture ${p.sha12}`).join(", ")} and its wording` : "catalog/procedural/scene_elements.json: its wording only (picture not made yet: re-check when it exists)");
/* Every record applied (held scenes staged unless opts.all). Returns { data, applied, staged: { key: list }, drift: [{ scene, block }],
   problems }. With opts.all (tests, the report) held scenes are applied too, on the copy, to prove their staged lists keep every rule. */
export function applyElements(data, rec, opts = {}) {
  const d = copy(data || {}), hold = ((d.scene_types || {}).hold) || {}, problems = checkElements(rec);
  const applied = [], staged = {}, drift = [];
  d.needs = d.needs || {}; d.landscapes = d.landscapes || {};
  if (problems.length) return { data: d, applied, staged, drift, problems };
  const only = opts.only ? new Set([].concat(opts.only)) : null;
  for (const [key, r] of Object.entries(rec.scenes)) {
    if (only && !only.has(key)) continue;
    const { list, drift: dr } = linksFromElements(d, key, r);
    dr.forEach(block => drift.push({ scene: key, block }));
    if (own(hold, key) && !opts.all) { staged[key] = list; continue; }
    const L = d.landscapes[key] || {};
    d.needs[key] = list;
    d.landscapes[key] = { evidence: r.pictures && r.pictures.length ? "picture" : (L.evidence || "name"), source: sourceOf(r), setting: r.setting };
    applied.push(key);
  }
  const t = applySceneTypes(d);
  return { data: t.data, applied, staged, drift, problems };
}
/* The one step that applies a held scene once its column ends: its hold entry goes, its record is applied (with its type's links). */
export function releaseScene(data, rec, key) {
  const d = copy(data || {});
  if (!rec || !rec.scenes || !rec.scenes[key]) return { data: d, problems: [`release: ${key} has no record in catalog/procedural/scene_elements.json`] };
  if (!own(((d.scene_types || {}).hold) || {}, key)) return { data: d, problems: [`release: ${key} is not held (nothing to release)`] };
  delete d.scene_types.hold[key];
  const a = applyElements(d, rec, { only: key });
  return { data: a.data, problems: a.problems };
}
/* The per-scene report (markdown): elements, where found, blocks linked, new blocks, gaps, kept links and scenes with no picture. */
export function elementsReport(data, rec, lib, mats) {
  const res = resolver(lib, mats, (data || {}).planned, (data || {}).new_blocks), nm = id => { const r = res(id); return r ? r.name : id + " (UNRESOLVED)"; };
  const hold = ((data || {}).scene_types || {}).hold || {}, A = applyElements(data, rec, { all: true }), now = applyElements(data, rec);
  const S = Object.entries((rec && rec.scenes) || {}), fresh = (data || {}).new_blocks || {};
  const count = (f) => S.reduce((a, [, r]) => a + (r.elements || []).filter(f).length, 0);
  const noPic = S.filter(([, r]) => !(r.pictures || []).length).map(([k]) => k);
  const out = ["# Scene elements report", "", "Written by `node tools/procedural/gen_blocks.mjs --elements-report <file>` from catalog/procedural/scene_elements.json and blocks.json.", "",
    `${S.length} scenes; ${count(() => true)} elements (${ELEMENT_WHERE.map(w => count(e => e.where === w) + " " + w).join(", ")}); ${Object.keys(fresh).length} new not-started blocks; ${S.reduce((a, [, r]) => a + (r.gaps || []).length, 0)} gaps; ${noPic.length} scene(s) with no picture yet${noPic.length ? " (" + noPic.join(", ") + ")" : ""}.`,
    `Applied: ${now.applied.length} scenes. Staged (held: a started column; applied by \`node tools/procedural/gen_blocks.mjs --release <scene>\` when it ends): ${Object.keys(now.staged).join(", ") || "none"}.`,
    `Drift (links a scene has that its record does not name): ${now.drift.length ? now.drift.map(x => x.scene + " <- " + x.block).join(", ") : "none"}.`, "",
    "## New not-started blocks", "", "| Id | Name | Kind | Joins | Linked by |", "|---|---|---|---|---|",
    ...Object.entries(fresh).map(([id, n]) => `| new:${id} | ${n.name} | ${n.kind} | ${n.category} | ${S.filter(([, r]) => (r.elements || []).some(e => e.block === "new:" + id)).map(([k]) => k + (own(hold, k) ? " (staged)" : "")).join(", ")} |`), ""];
  for (const [key, r] of S) {
    const list = A.data.needs[key] || [], held = own(hold, key);
    out.push(`## ${nm(key)} (${key})`, "", `Picture: ${(r.pictures || []).map(p => `${p.style} ${p.sha12} (${p.source})`).join("; ") || "**none yet: record from the wording; re-check when the picture exists**"}. Setting: ${r.setting}. ${held ? "**Held (started column): list staged, not applied.** " + hold[key] : "Applied."}`, "");
    if (r.note) out.push(`Note: ${r.note}`, "");
    if (r.wording) out.push(`Wording: ${r.wording}`, "");
    out.push("| Thing | Where | Block |", "|---|---|---|", ...(r.elements || []).map(e => `| ${e.thing} | ${e.where} | ${nm(e.block)} (\`${e.block}\`) |`), "");
    out.push(`Blocks ${held ? "staged" : "linked"} (${list.length}, with the type's links and the sky and fog): ${list.map(x => nm(x.block)).join(", ")}.`, "");
    const only = { wording: (r.elements || []).filter(e => e.where === "wording").map(e => e.thing), picture: (r.elements || []).filter(e => e.where === "picture").map(e => e.thing), kept: (r.elements || []).filter(e => e.where === "kept").map(e => e.thing) };
    if (only.wording.length) out.push(`Only in the wording: ${only.wording.join("; ")}.`, "");
    if (only.picture.length) out.push(`Only in the picture: ${only.picture.join("; ")}.`, "");
    if (only.kept.length) out.push(`Kept, for the owner to decide (linked before, not in the reference): ${only.kept.join("; ")}.`, "");
    out.push(`Gaps: ${(r.gaps || []).length ? r.gaps.map(g => g.thing + " (" + g.why + ")").join("; ") : "none"}.`, "");
  }
  return out.join("\n");
}
/* Every item the tab lists under Scenes (block_rules.mjs listedAsScene: reference class scene, not shown alone, not marked a
   single block; the tab's tree.js xtKindOf reads the same marks from classes.js), with how many blocks it has directly; `few`
   are those with fewer than `min`, `singles` the scene-framed items that are single blocks instead (with why). The count in
   the scene-blocks reports: node tools/procedural/gen_blocks.mjs --scene-count. */
export function sceneCounts(data, lib, min = 2) {
  const needs = (data && data.needs) || {}, out = [], singles = [];
  for (const [key, a] of assetsOf(lib)) {
    if (a.cls !== "scene") continue;
    const n = Array.isArray(needs[key]) ? needs[key].length : 0;
    if (!listedAsScene(a)) { singles.push({ key, name: a.name, blocks: n, why: a.single ? "single block: " + a.single : "shown alone (staging " + a.staging + ")" }); continue; }
    out.push({ key, name: a.name, blocks: n, scene: !!(data && data.landscapes && data.landscapes[key]) });
  }
  return { all: out, few: out.filter(x => x.blocks < min), singles };
}
/* blocks.json as written: one landscape, planned block or link per line. */
const compact = v => (Array.isArray(v) ? "[" + v.map(compact).join(", ") + "]" : v && typeof v === "object" ? "{ " + Object.entries(v).map(([k, x]) => JSON.stringify(k) + ": " + compact(x)).join(", ") + " }" : JSON.stringify(v));
export function formatBlocks(d) {
  const keys = Object.keys(d), out = ["{"];
  keys.forEach((k, i) => {
    const v = d[k], end = i < keys.length - 1 ? "," : "";
    if (["landscapes", "planned", "new_blocks", "rules", "families", "scene_types"].includes(k) && v && typeof v === "object") { const e = Object.entries(v); out.push(` ${JSON.stringify(k)}: {`, ...e.map(([id, x], j) => `  ${JSON.stringify(id)}: ${compact(x)}${j < e.length - 1 ? "," : ""}`), ` }${end}`); }
    else if (k === "needs" && v && typeof v === "object") { const e = Object.entries(v); out.push(` "needs": {`, ...e.map(([id, l], j) => `  ${JSON.stringify(id)}: [\n` + l.map((x, m) => `   ${compact(x)}${m < l.length - 1 ? "," : ""}`).join("\n") + `\n  ]${j < e.length - 1 ? "," : ""}`), ` }${end}`); }
    else out.push(` ${JSON.stringify(k)}: ${JSON.stringify(v)}${end}`);
  });
  out.push("}");
  return out.join("\n") + "\n";
}
const fmtN = n => String(+n.toFixed(3));
/* How a child is used, in a few words for the tree's link: "blend: slope > 35°", "scatter: 0.4/m²", "base". */
export function edgeLabel(x) {
  if (!x || !x.params) return "";
  const p = x.params;
  if (x.kind === "layer") return "blend: " + (p.mask || []).map(t => { const u = (MASKS[t.by] || {}).unit || ""; const nm = t.by === "curvature" ? "curve" : t.by; return t.min !== undefined && t.max !== undefined ? `${nm} ${fmtN(t.min)}–${fmtN(t.max)}${u}` : t.min !== undefined ? `${nm} > ${fmtN(t.min)}${u}` : `${nm} < ${fmtN(t.max)}${u}`; }).join(", ");
  if (x.kind === "scatter") return "scatter: " + fmtN(p.density) + "/m²";
  if (x.kind === "base") return p.join === "surface" ? "base: surface" : p.join === "part" ? "base: own part" : "base";
  return "";
}
/* The same graph as Rust data for the engine (evani-procedural's compose module reads it): crates/evani-procedural-lib/src/blocks_table.rs. */
export function rustTable(needs) {
  const f = n => { const s = String(+n); return /[.eE]/.test(s) ? s : s + ".0"; };
  const opt = v => (v === undefined ? "None" : `Some(${f(v)})`);
  const MASK = { slope: "Slope", height: "Height", curvature: "Curvature", noise: "Noise" };
  const kind = x => {
    const p = x.params;
    if (x.kind === "layer") return `Kind::Layer(Layer { mask: &[${p.mask.map(t => `Term { by: Mask::${MASK[t.by]}, min: ${opt(t.min)}, max: ${opt(t.max)}, scale: ${f(t.scale ?? 1)} }`).join(", ")}], blend: ${f(p.blend)}, falloff: ${f(p.falloff)}, condition: ${p.condition ? `Some(${JSON.stringify(p.condition)})` : "None"} })`;
    if (x.kind === "scatter") return `Kind::Scatter(Scatter { density: ${f(p.density)}, scale: [${f(p.scale[0])}, ${f(p.scale[1])}], lod: ${f(p.lod)}, impostor: ${f(p.impostor)}, slope: [${f((p.slope || [0, 90])[0])}, ${f((p.slope || [0, 90])[1])}], height: [${f((p.height || [0, 1])[0])}, ${f((p.height || [0, 1])[1])}], avoid_water: ${!!p.avoid_water} })`;
    return `Kind::Base(Join::${p.join[0].toUpperCase() + p.join.slice(1)})`;
  };
  const ids = Object.keys(needs).sort();
  return "//! The typed building-block graph (catalog/procedural/blocks.json) as engine data: written by\n" +
    "//! tools/procedural/gen_blocks.mjs, never by hand (`--check` fails when it is stale). Read through\n" +
    "//! evani_procedural::compose (docs/PROCEDURAL.md \"Composition from typed links\").\n\n" +
    "use evani_procedural::compose::{Edge, Graph, Join, Kind, Layer, Mask, Node, Scatter, Term};\n\n" +
    "/// Every block with links, sorted by id.\npub static GRAPH: Graph = Graph {\n    nodes: &[\n" +
    ids.map(id => `        Node {\n            id: ${JSON.stringify(id)},\n            edges: &[\n` + needs[id].map(x => `                Edge { block: ${JSON.stringify(x.block)}, kind: ${kind(x)} },\n`).join("") + "            ],\n        },\n").join("") +
    "    ],\n};\n";
}

/* What an id names: { kind: "asset" | "material" | "planned", name, t?, c?, n? } or null. t/c/n are the tab column's type, category and
   item name (Procedure / category id / asset name; Material / material category / material name). */
export function resolver(lib, mats, planned, fresh) {
  const assets = new Map(), materials = new Map();
  for (const c of (lib && lib.categories) || []) for (const a of c.assets || []) assets.set(c.id + "-" + a.id, { kind: "asset", name: a.name, t: "Procedure", c: c.id, n: a.name, cat: c.name });
  for (const r of (mats && mats.rows) || []) if (r && r.id) materials.set(r.id, { kind: "material", name: r.name, t: "Material", c: r.category, sub: r.subcategory, n: r.name });
  return id => {
    if (typeof id !== "string" || !id) return null;
    if (id.startsWith(KINDS.material)) return materials.get(id.slice(KINDS.material.length)) || null;
    if (id.startsWith(KINDS.planned)) { const p = planned && planned[id.slice(KINDS.planned.length)]; return p && typeof p.name === "string" ? { kind: "planned", name: p.name, note: p.note || "" } : null; }
    if (id.startsWith(KINDS.new)) { // a new block (blocks.json new_blocks): found in a scene's reference, not started; shown in its future tab column
      const n = fresh && fresh[id.slice(KINDS.new.length)];
      return n && typeof n.name === "string" ? { kind: "new", name: n.name, note: n.note || "", mat: n.kind === "material", t: n.kind === "material" ? "Material" : "Procedure", c: n.category, n: n.name } : null;
    }
    return assets.get(id) || null;
  };
}

/* The cycles in a needs map, each as the id path that closes on itself ([a, b, a]); [] for a DAG. */
export function findCycles(needs) {
  const state = new Map(), stack = [], cycles = [], seen = new Set();
  const kids = id => (Array.isArray(needs[id]) ? needs[id] : []).map(x => x && x.block).filter(x => typeof x === "string");
  const visit = id => {
    state.set(id, 1); stack.push(id);
    for (const k of kids(id)) {
      if (state.get(k) === 1) { const loop = stack.slice(stack.indexOf(k)).concat([k]); const sig = loop.slice(0, -1).slice().sort().join("|"); if (!seen.has(sig)) { seen.add(sig); cycles.push(loop); } }
      else if (!state.has(k)) visit(k);
    }
    stack.pop(); state.set(id, 2);
  };
  for (const id of Object.keys(needs || {})) if (!state.has(id)) visit(id);
  return cycles;
}

/* Every problem with the graph (strings, empty when it is fine) and, when fine, the resolved graph. */
export function checkBlocks(data, lib, mats, rec) {
  const problems = [];
  if (!data || typeof data !== "object") return { problems: ["blocks.json: not an object"] };
  const planned = data.planned || {}, needs = data.needs || {}, lands = data.landscapes || {}, fresh = data.new_blocks || {};
  const res = resolver(lib, mats, planned, fresh);
  const label = id => { const r = res(id); return r ? r.name + " (" + id + ")" : id; };
  for (const [pid, p] of Object.entries(planned)) {
    if (!/^[a-z0-9]+(-[a-z0-9]+)*$/.test(pid)) problems.push(`planned.${pid}: ids are lower-case words joined by -`);
    if (!p || typeof p.name !== "string" || !p.name.trim()) problems.push(`planned.${pid}: needs a name`);
  }
  for (const [nid, n] of Object.entries(fresh)) { // new blocks (scene elements): a name, the category it joins, its kind, what it is
    if (!/^[a-z0-9]+(-[a-z0-9]+)*$/.test(nid)) problems.push(`new_blocks.${nid}: ids are lower-case words joined by -`);
    if (!n || typeof n.name !== "string" || !n.name.trim()) problems.push(`new_blocks.${nid}: needs a name`);
    // its category and kind (object or material) are rule R11's (block_rules.mjs: a new block can be built once its column starts)
    if (!n || typeof n.note !== "string" || !n.note.trim()) problems.push(`new_blocks.${nid}: needs a note (what it is, as the reference shows it)`);
  }
  for (const [id, list] of Object.entries(needs)) {
    if (!res(id)) problems.push(`needs.${id}: no such block (a library asset key, material:<id> or planned:<id>)`);
    if (!Array.isArray(list) || !list.length) { problems.push(`needs.${id}: must list one or more blocks (leave a block with none out)`); continue; }
    const dup = new Set();
    list.forEach((x, i) => {
      const at = `needs.${id}[${i}]`;
      if (!x || typeof x.block !== "string") { problems.push(`${at}: needs a block id`); return; }
      if (!res(x.block)) problems.push(`${at}: ${x.block} is not a library asset, catalogue material or planned block`);
      if (x.block === id) problems.push(`${at}: ${label(id)} can't need itself`);
      if (dup.has(x.block)) problems.push(`${at}: ${label(x.block)} is listed twice`);
      dup.add(x.block);
      const why = typeof x.why === "string" ? x.why.trim() : "";
      if (!why) problems.push(`${at}: the link ${label(x.block)} -> ${label(id)} needs a one-line why (how it helps its parent)`);
      else if (why.length > WHY_MAX || /\n/.test(why)) problems.push(`${at}: the why must be one line of ${WHY_MAX} characters at most`);
      const extra = Object.keys(x).filter(k => !["block", "why", "kind", "params"].includes(k)); if (extra.length) problems.push(`${at}: unknown field(s) ${extra.join(", ")}`);
      const r = res(x.block); problems.push(...checkEdge(x, `${at} (${label(x.block)} -> ${label(id)})`, r ? (r.kind === "new" ? (r.mat ? "material" : "asset") : r.kind) : childKindOf(x.block)));
    });
  }
  for (const [key, L] of Object.entries(lands)) {
    const r = res(key);
    if (!r || r.kind !== "asset") problems.push(`landscapes.${key}: not a procedural asset in library.json`);
    if (!Array.isArray(needs[key]) || !needs[key].length) problems.push(`landscapes.${key}: has no blocks in needs`);
    if (!L || !["picture", "framing", "name"].includes(L.evidence)) problems.push(`landscapes.${key}: evidence must be picture, framing or name`);
    if (!L || typeof L.source !== "string" || !L.source.trim()) problems.push(`landscapes.${key}: needs a source (what the tree was worked out from)`);
  }
  const used = new Set(); Object.values(needs).forEach(l => (Array.isArray(l) ? l : []).forEach(x => x && used.add(x.block)));
  for (const pid of Object.keys(planned)) if (!used.has("planned:" + pid)) problems.push(`planned.${pid}: no parent uses it`);
  if (rec) { const staged = stagedNew(data, rec); for (const nid of Object.keys(fresh)) if (!used.has(KINDS.new + nid) && !staged.has(KINDS.new + nid)) problems.push(`new_blocks.${nid}: no scene uses it (link it from a scene's elements, or take the entry out)`); } // judged with the records only: a held scene's new blocks wait with it
  for (const cyc of findCycles(needs)) problems.push("cycle: " + cyc.map(label).join(" -> ") + " (a block can't be made of itself; remove one of these links)");
  if (problems.length) return { problems };
  // The resolved graph: every id that appears, with its tab column.
  const nodes = {}, add = id => { if (!nodes[id]) nodes[id] = res(id); };
  Object.keys(lands).forEach(add); Object.entries(needs).forEach(([id, l]) => { add(id); l.forEach(x => add(x.block)); });
  return { problems, nodes, needs, landscapes: lands, planned };
}

/* Per landscape: its blocks (every block under it), leaves (blocks with no blocks of their own), merges (blocks under it with two or
   more blocks), depth (links on the longest path down to a leaf) and the blocks it shares with other landscapes. */
export function landscapeStats(g) {
  const kids = id => (g.needs[id] || []).map(x => x.block);
  const under = id => { const out = new Set(), go = x => kids(x).forEach(k => { if (!out.has(k)) { out.add(k); go(k); } }); go(id); return out; };
  const depthMemo = new Map(), depth = id => { if (depthMemo.has(id)) return depthMemo.get(id); const d = kids(id).length ? 1 + Math.max(...kids(id).map(depth)) : 0; depthMemo.set(id, d); return d; };
  const keys = Object.keys(g.landscapes), U = Object.fromEntries(keys.map(k => [k, under(k)]));
  return keys.map(k => {
    const all = [...U[k]];
    const shared = all.filter(b => keys.some(o => o !== k && U[o].has(b)));
    return { key: k, name: g.nodes[k].name, evidence: g.landscapes[k].evidence, blocks: all.length, leaves: all.filter(b => !kids(b).length).length, merges: all.filter(b => kids(b).length >= 2).length, depth: depth(k), shared };
  });
}

export function tabCopy(g, data) {
  const nodes = {};
  for (const [id, n] of Object.entries(g.nodes)) nodes[id] = n.kind === "planned" ? { kind: "planned", name: n.name, note: n.note } : n.kind === "new" ? { kind: "new", name: n.name, t: n.t, c: n.c, n: n.n, note: n.note } : { kind: n.kind, name: n.name, t: n.t, c: n.c, n: n.n }; // new: a not-started block found in a scene's reference
  const needs = {};
  for (const [id, l] of Object.entries(g.needs)) needs[id] = l.map(x => ({ block: x.block, why: x.why, kind: x.kind, params: x.params, use: edgeLabel(x) }));
  return { version: data.version, built_from: "catalog/procedural/blocks.json + library.json + catalog/materials/materials.json", draft: data.draft || "", rule: data.rule || "", landscapes: g.landscapes, nodes, needs, roles: rolesOf(data), rules: data.rules || {} }; // roles (scene, mix, composite, leaf) and rules: added in version 3, additive
}
/* Per landscape: its direct links by kind. */
const kindCount = (g, k) => { const c = { layer: 0, scatter: 0, base: 0 }; (g.needs[k] || []).forEach(x => { c[x.kind]++; }); return c; };

function main() {
  const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..", "..");
  const rd = p => fs.readFileSync(path.join(ROOT, p), "utf8");
  const CHECK = process.argv.includes("--check");
  const BJ = "catalog/procedural/blocks.json";
  let data = JSON.parse(rd(BJ));
  const lib = JSON.parse(rd("catalog/procedural/library.json")), mats = JSON.parse(rd("catalog/materials/materials.json"));
  if (process.argv.includes("--migrate")) { // an older (untyped) list: back it up, fill in each link's default kind and params
    const m = migrateBlocks(data);
    if (m.migrated) {
      const bak = path.join(ROOT, ".evani", "tmp", "block-edges", "backup"); fs.mkdirSync(bak, { recursive: true });
      fs.copyFileSync(path.join(ROOT, BJ), path.join(bak, "blocks." + Date.now() + ".json"));
      fs.writeFileSync(path.join(ROOT, BJ), formatBlocks(m.data));
      console.log(`building blocks: typed ${m.migrated} link(s) in ${BJ} (backup in .evani/tmp/block-edges/backup/)`);
    } else console.log("building blocks: every link already has a kind");
    data = m.data;
  }
  const rc = JSON.parse(rd("catalog/procedural/ref_classes.json"));
  const REC = "catalog/procedural/scene_elements.json", rec = fs.existsSync(path.join(ROOT, REC)) ? JSON.parse(rd(REC)) : null;
  const REL = process.argv.indexOf("--release");
  if (REL >= 0) { // the one step that applies a held scene's staged list once its column ends
    const key = process.argv[REL + 1], r = releaseScene(data, rec, key);
    if (r.problems.length) { console.error("building blocks: " + r.problems.join("\n  ")); process.exit(1); }
    const p = checkBlocks(r.data, lib, mats, rec).problems.concat(checkRules(r.data, lib, mats, rc));
    if (p.length) { console.error(`building blocks: releasing ${key} is refused, ${p.length} problem(s) (nothing written)\n  ` + p.join("\n  ")); process.exit(1); }
    if (CHECK) { console.log(`building blocks: ${key} can be released (--check: nothing written)`); return; }
    fs.writeFileSync(path.join(ROOT, BJ), formatBlocks(r.data)); data = r.data;
    console.log(`building blocks: released ${key}: its hold is gone and its list (${data.needs[key].length} blocks) comes from its record`);
  }
  if (rec && process.argv.indexOf("--new-scene") < 0) { // every scene's list from its record (scene_elements.json); held scenes stay staged
    const a = applyElements(data, rec);
    if (a.problems.length) { console.error("building blocks: scene elements: " + a.problems.length + " problem(s)\n  " + a.problems.join("\n  ")); process.exit(1); }
    if (formatBlocks(a.data) !== formatBlocks(data)) {
      if (CHECK) console.log("building blocks: note: some scene lists differ from their records in " + REC + " (node tools/procedural/gen_blocks.mjs applies them)"); // advisory: no new failing gate (the owner, 2026-12-01)
      else { fs.writeFileSync(path.join(ROOT, BJ), formatBlocks(a.data)); data = a.data; console.log(`building blocks: scene lists generated from ${REC} (${a.applied.length} applied, ${Object.keys(a.staged).length} staged: ${Object.keys(a.staged).join(", ")})`); }
    }
    if (a.drift.length) console.log(`building blocks: note: ${a.drift.length} link(s) no record names: ` + a.drift.map(x => x.scene + " <- " + x.block).join(", "));
    const ER = process.argv.indexOf("--elements-report");
    if (ER >= 0) { const f = process.argv[ER + 1]; if (!f || f.startsWith("--")) { console.error("building blocks: --elements-report needs the file to write"); process.exit(1); } fs.mkdirSync(path.dirname(path.resolve(f)), { recursive: true }); fs.writeFileSync(path.resolve(f), elementsReport(data, rec, lib, mats)); console.log("building blocks: wrote the scene elements report " + f); }
  }
  const NS = process.argv.indexOf("--new-scene");
  if (NS >= 0) { // a new scene's tree: checked first, written only when it keeps every rule
    const file = process.argv[NS + 1];
    if (!file || file.startsWith("--")) { console.error("building blocks: --new-scene needs the spec file (see sceneTree in tools/procedural/gen_blocks.mjs)"); process.exit(1); }
    const spec = JSON.parse(fs.readFileSync(path.resolve(file), "utf8")), r = sceneTree(spec, data, lib, mats, rc);
    if (r.problems.length) { console.error(`building blocks: the new scene ${spec && spec.key} is refused, ${r.problems.length} problem(s) (nothing written)\n  ` + r.problems.join("\n  ")); process.exit(1); }
    if (CHECK) { console.log(`building blocks: the new scene ${spec.key} keeps every rule (--check: nothing written)`); return; }
    fs.writeFileSync(path.join(ROOT, BJ), formatBlocks(r.data));
    console.log(`building blocks: added the scene ${spec.key} to ${BJ}`);
    data = r.data;
  }
  if (process.argv.includes("--apply-types")) { // the scene types' links on every scene root that lacks them (never on a held scene)
    const t = applySceneTypes(data);
    if (t.added.length && !CHECK) { fs.writeFileSync(path.join(ROOT, BJ), formatBlocks(t.data)); data = t.data; }
    console.log(`building blocks: scene types ${CHECK ? "would add" : "added"} ${t.added.length} link(s)` + (t.added.length ? ": " + t.added.map(x => x.scene + " <- " + x.block).join(", ") : ""));
  } else if (NS < 0) {
    const t = applySceneTypes(data); // advisory only (the owner, 2026-12-01: no new failing gate)
    if (t.added.length) console.log(`building blocks: note: ${new Set(t.added.map(x => x.scene)).size} scene(s) lack ${t.added.length} link(s) of their type (node tools/procedural/gen_blocks.mjs --apply-types)`);
  }
  if (process.argv.includes("--scene-count")) { // the one-off count: every item the tab lists under Scenes with fewer than two blocks
    const c = sceneCounts(data, lib);
    console.log(`scene count: ${c.all.length} items listed under Scenes, ${c.all.length - c.few.length} with two or more blocks, ${c.few.length} with fewer than two`);
    for (const x of c.few) console.log(`  ${x.blocks} block(s): ${x.name} (${x.key})`);
    console.log(`single blocks framed from the player's camera (listed as blocks, not scenes): ${c.singles.length}`);
    for (const x of c.singles) console.log(`  ${x.blocks} block(s): ${x.name} (${x.key}): ${x.why}`);
  }
  const g = checkBlocks(data, lib, mats, rec);
  if (g.problems.length) { console.error("building blocks: " + g.problems.length + " problem(s)\n  " + g.problems.join("\n  ")); process.exit(1); }
  // The decomposition rules (block_rules.mjs): nothing is written from a tree that breaks one.
  const broken = checkRules(data, lib, mats, rc);
  if (broken.length) { console.error("building blocks: " + broken.length + " broken rule(s) (the rules: blocks.json `rules`; docs/ASSET_STUDIO_GUIDE.md \"Building blocks\")\n  " + broken.join("\n  ")); process.exit(1); }
  const js = "/* Asset Studio building blocks: written by tools/procedural/gen_blocks.mjs from catalog/procedural/blocks.json (with library.json and\n" +
    "   catalog/materials/materials.json). Do not edit by hand: change the catalogue and run the script. */\n" +
    "window.ASBLOCKS = " + JSON.stringify(tabCopy(g, data)) + ";\n";
  const st = landscapeStats(g), nm = id => g.nodes[id].name;
  const table = ["<!-- blocks:table -->",
    `Written by \`tools/procedural/gen_blocks.mjs\` from \`catalog/procedural/blocks.json\`: ${st.length} landscapes, ${Object.keys(g.nodes).length} blocks in all (${Object.keys(g.planned).length} planned, not built yet), ${Object.values(g.needs).reduce((a, l) => a + l.length, 0)} links, each with its why and its kind (${["layer", "scatter", "base"].map(k => Object.values(g.needs).reduce((a, l) => a + l.filter(x => x.kind === k).length, 0) + " " + k).join(", ")}). **${data.draft || "Draft"}**`,
    "", "| Landscape | Evidence | Its links: layer / scatter / base | Leaf blocks | Merge blocks | Depth | Shared with other landscapes |", "|---|---|---|---|---|---|---|",
    ...st.map(s => { const c = kindCount(g, s.key); return `| ${s.name} | ${s.evidence} | ${c.layer} / ${c.scatter} / ${c.base} | ${s.leaves} | ${s.merges} | ${s.depth} | ${s.shared.length ? s.shared.map(nm).join(", ") : "none"} |`; }),
    "<!-- /blocks:table -->"].join("\n");
  const DOC = "docs/ASSET_STUDIO_GUIDE.md", JSF = "tools/evani-commons-tab/blockdata.js", RS = "crates/evani-procedural-lib/src/blocks_table.rs";
  const rs = rustTable(g.needs), curRs = fs.existsSync(path.join(ROOT, RS)) ? rd(RS).replace(/\r\n/g, "\n") : "";
  let doc = rd(DOC); const crlf = doc.includes("\r\n"); if (crlf) doc = doc.replace(/\r\n/g, "\n");
  const m = /<!-- blocks:table -->[\s\S]*?<!-- \/blocks:table -->/;
  if (!m.test(doc)) { console.error(`building blocks: ${DOC} has no <!-- blocks:table --> block`); process.exit(1); }
  const doc2 = doc.replace(m, table);
  const curJs = fs.existsSync(path.join(ROOT, JSF)) ? rd(JSF).replace(/\r\n/g, "\n") : "";
  const sum = `${st.length} landscapes, ${Object.keys(g.nodes).length} blocks, no cycles`;
  if (CHECK) {
    const stale = [curJs !== js && JSF, doc2 !== doc && DOC, curRs !== rs && RS].filter(Boolean);
    if (stale.length) { console.error("building blocks: out of date: " + stale.join(", ") + " (run node tools/procedural/gen_blocks.mjs)"); process.exit(1); }
    console.log("building blocks: clean (" + sum + ")");
  } else {
    fs.writeFileSync(path.join(ROOT, JSF), js);
    if (curRs !== rs) fs.writeFileSync(path.join(ROOT, RS), rs);
    if (doc2 !== doc) fs.writeFileSync(path.join(ROOT, DOC), crlf ? doc2.replace(/\n/g, "\r\n") : doc2);
    console.log(`building blocks: wrote ${JSF}, ${RS} and the table in ${DOC} (${sum})`);
    if (process.argv.includes("--report")) for (const s of st) console.log(`${s.name}\t${s.evidence}\tleaves ${s.leaves}\tmerges ${s.merges}\tdepth ${s.depth}\tshared ${s.shared.length}: ${s.shared.map(nm).join(", ")}`);
  }
}
if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) main();
