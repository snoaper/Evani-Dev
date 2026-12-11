// The decomposition rules for the building-block trees (DECISIONS.md "Building-block trees: decomposition rules";
// docs/ASSET_STUDIO_GUIDE.md "Building blocks: the rules"). One function, checkRules(), over the whole catalogue:
//   catalog/procedural/blocks.json      the trees (a scene is a root in `landscapes`; `needs` are its blocks)
//   catalog/procedural/library.json     the procedural assets (category, name, ref_class, staging)
//   catalog/materials/materials.json    the catalogue materials
//   catalog/procedural/ref_classes.json how each asset's target picture is framed and worded
// It returns one plain line per broken rule, each starting with the rule's id ("R6 ..."), and [] when every tree
// conforms. tools/procedural/gen_blocks.mjs runs it (so --check, the tab's copy and the engine's table are never
// written from a tree that breaks a rule); tools/evani-guide/src/block_rules.rs is the same check in Rust for
// `cargo xtask check`. Both run the shared cases in tools/procedural/fixtures/block-rules-cases.json, so they agree.
//
// The rules (the ids are used in messages, tests and docs):
//   R1  one subject per block: a block is one kind of thing with one name (a family of like things counts as one;
//       a name that joins two things with "and" must be listed in `families` with the reason).
//   R2  a link is a true part, never an order of work: a surface is a catalogue material; the sky and the fog hang
//       only on a scene or on a sky block; a sky block is made of sky blocks only, except a weather scene (a sky asset
//       that is a scene root: rain wets its ground, snowfall covers it); a scene inside a scene is a base;
//       a mix is laid (layer or merge), never scattered; a behaviour (wind, currents) is never a part; a movable prop
//       (a block of a library category in blocks.json props.categories: vehicles) is never a part of anything outside
//       its own category, so a road or a track never waits for its traffic (the owner, 2026-12-07).
//   R3  a material is always a leaf.
//   R4  a mix (planned:<id>) has two or more parts, none of them sky, a scene or another mix; no two mixes have the
//       same parts (where and how a mix is laid belongs on the link).
//   R5  shared, never copied: one node per block; a mix never repeats the name of another block.
//   R6  every scene is built the same way: every asset of a scene category is a scene; a scene has at least one
//       block that is not its atmosphere; an outdoor scene links the sky dome and the distance fog itself; an
//       enclosed scene (a cave) has no sky block anywhere in its tree.
//   R7  no orphans: every block is reached from a scene.
//   R11 every block can be built: an asset or a material is a catalogue entry the tab can make a column for (a name and
//       its category); a mix needs no generator of its own: it is built as an assembly of its finished parts (its own
//       Mix column in the tab, since tab 1.5.71), so every part it is laid from must be buildable. A placeholder for an
//       asset "to be made later" (no catalogue entry and no parts) is refused. A new block (new:<id>, found in a scene's
//       reference picture or wording and not in the catalogue yet: the owner, 2026-12-01, "add the missing ones as new unbuilt
//       blocks straight away") has its entry in blocks.json new_blocks (name, library category, kind object or material) and is
//       built when its column starts, which adds it to the library or the materials (docs/ASSET_STUDIO_GUIDE.md "Scene elements").
//   R9  framing follows the role: a scene is shown from the player's view; every other block is shown alone
//       (a studio object, a material sample or a subject-only staging), never as a landscape with a skyline; an asset
//       marked single_block in library.json (one subject, framed from the player's camera) is never a scene.
//   R10 a target description names only its own subject, its listed parts and its staging's neutral props.
// (R8, the graph's own soundness: every id exists, a one-line why, a typed link, no cycles, is gen_blocks.mjs
//  checkBlocks; R12, "judged where it is built", is wording in ref_classes.json `subjects` and is not machine-checked.)

const MATERIAL = "material:", PLANNED = "planned:", NEW = "new:"; // new:<id>: a block found in a scene's reference, not started (blocks.json new_blocks)
export const SETTINGS = ["outdoor", "enclosed"];
export const RULE_IDS = ["R1", "R2", "R3", "R4", "R5", "R6", "R7", "R9", "R10", "R11"];

const kindOf = id => (id.startsWith(MATERIAL) ? "material" : id.startsWith(PLANNED) ? "planned" : id.startsWith(NEW) ? "new" : "asset");
const arr = x => (Array.isArray(x) ? x : []);
const obj = x => (x && typeof x === "object" && !Array.isArray(x) ? x : {});

/* The words of a text: lower-case runs of letters. */
export const wordsOf = text => String(text || "").toLowerCase().match(/[a-z]+/g) || [];
/* Does `word` match the term? "grass*" matches every word that starts with "grass"; "sun" only "sun". */
export const termHits = (term, word) => (term.endsWith("*") ? word.startsWith(term.slice(0, -1)) : word === term);

/* Every library asset by key. */
export function assetsOf(lib) {
  const out = new Map();
  for (const c of arr(lib && lib.categories)) for (const a of arr(c.assets)) out.set(c.id + "-" + a.id, { cat: c.id, name: a.name, cls: a.ref_class || c.ref_class || "object", staging: a.staging || "", single: typeof a.single_block === "string" ? a.single_block : "" });
  return out;
}

/* Is a library asset listed as a scene (the tab's Scenes list, gen_blocks.mjs sceneCounts)? A scene is a whole place, made
   of several blocks (the owner, 2026-12-01): its reference class is scene, and it is neither shown alone (a subject-only
   staging: rule R9 says a scene never has one) nor marked a single block (library.json single_block: one subject framed
   from the player's camera, such as hail or a rainbow). `a` is an assetsOf() entry. */
export const listedAsScene = a => !!a && a.cls === "scene" && !a.staging && !a.single;

/* The words a block owns (blocks.json words.terms: an exact id, or a prefix such as "water-" or "material:rock"). */
export function termsOf(id, terms) {
  const out = [];
  for (const [k, list] of Object.entries(obj(terms))) if (id === k || id.startsWith(k)) out.push(...arr(list));
  return out;
}

export function checkRules(data, lib, mats, rc) {
  const out = [], say = (rule, text) => out.push(rule + " " + text);
  const D = obj(data), needs = obj(D.needs), lands = obj(D.landscapes), planned = obj(D.planned), RC = obj(rc), fresh = obj(D.new_blocks);
  const newOf = id => obj(fresh[id.slice(NEW.length)]);
  const A = assetsOf(lib), matNames = new Map(arr(mats && mats.rows).filter(r => r && r.id).map(r => [r.id, r.name]));
  const nameOf = id => (kindOf(id) === "material" ? matNames.get(id.slice(MATERIAL.length)) : kindOf(id) === "planned" ? obj(planned[id.slice(PLANNED.length)]).name : kindOf(id) === "new" ? newOf(id).name : (A.get(id) || {}).name) || id;
  const isMat = id => kindOf(id) === "material" || (kindOf(id) === "new" && newOf(id).kind === "material");
  const label = id => (nameOf(id) === id ? id : nameOf(id) + " (" + id + ")");
  const kids = id => arr(needs[id]).filter(x => x && typeof x.block === "string");
  const catOf = id => (kindOf(id) === "asset" ? (A.get(id) || {}).cat || "" : "");
  const isRoot = id => Object.prototype.hasOwnProperty.call(lands, id);
  const atm = obj(D.atmosphere), SKY = atm.sky || "", FOG = atm.fog || "";
  const skyCat = catOf(SKY) || "sky";
  const isSky = id => kindOf(id) === "asset" && catOf(id) === skyCat;
  const PROPS = new Set(arr(obj(D.props).categories).filter(x => typeof x === "string" && x)); // movable props (R2): blocks.json props.categories
  const nodes = new Set(Object.keys(needs)); Object.keys(lands).forEach(k => nodes.add(k)); for (const id of Object.keys(needs)) kids(id).forEach(x => nodes.add(x.block));
  const under = id => { const seen = new Set(), go = x => kids(x).forEach(k => { if (!seen.has(k.block)) { seen.add(k.block); go(k.block); } }); go(id); return seen; };

  // ---- R1: one subject per block
  const fam = obj(D.families);
  for (const id of nodes) {
    if (kindOf(id) === "material") continue;
    if (/(\band\b|&|\+|\bwith\b)/i.test(nameOf(id)) && !(typeof fam[id] === "string" && fam[id].trim())) say("R1", `${label(id)}: its name joins two things; one block is one subject. Split it into its parts, or, when it is a family of like things, list it in blocks.json families with the reason`);
  }
  for (const id of Object.keys(fam)) if (!nodes.has(id)) say("R1", `families.${id}: no such block in the trees (remove the entry)`);

  // ---- R2 / R3: a link is a true part
  for (const [pid, list] of Object.entries(needs)) {
    if (kindOf(pid) === "material") { say("R3", `${label(pid)}: a material is always a leaf and can't have blocks of its own`); continue; }
    for (const x of arr(list)) {
      if (!x || typeof x.block !== "string") continue;
      const c = x.block, ck = kindOf(c), at = `${label(c)} -> ${label(pid)}:`, join = obj(x.params).join;
      if (x.kind === "base" && join === "surface" && !isMat(c)) say("R2", `${at} only a catalogue material can be a surface. "Made of the same stone as" or "prove it small first" is an order of work, not a part: remove the link, or link the material both wear`);
      if (isSky(c) && !(isRoot(pid) || isSky(pid))) say("R2", `${at} the sky and its weather belong to a scene, never to a thing in it: link it from the scene itself`);
      if (isSky(pid) && !isRoot(pid) && !isSky(c)) say("R2", `${at} a sky block is made of sky blocks only (no ground, plants or rock in the sky)`);
      if (isRoot(c) && x.kind !== "base") say("R2", `${at} a scene inside a scene is a base (merge or part), never a ${x.kind}`);
      if (isRoot(c) && x.kind === "base" && join === "surface") say("R2", `${at} a scene can't be a surface`);
      if (ck === "planned" && !(x.kind === "layer" || (x.kind === "base" && join === "merge"))) say("R2", `${at} a mix is laid on its parent (a layer, or a base merge), never ${x.kind === "base" ? "a base " + join : "a " + x.kind}`);
      if (ck === "asset" && (A.get(c) || {}).cls === "behaviour") say("R2", `${at} a behaviour (wind, currents, a rig) is not a part of anything: remove the link`);
      if (PROPS.has(catOf(c)) && !PROPS.has(catOf(pid))) say("R2", `${at} a movable prop (${catOf(c)}) is placed by a game, never a part of a place: its parent's column would wait for it (a road for its traffic). Remove the link`);
    }
  }

  // ---- R4 / R5: mixes
  const sets = new Map(), names = new Map();
  for (const [k, a] of A) names.set(String(a.name).toLowerCase(), k);
  for (const [k, n] of matNames) if (!names.has(String(n).toLowerCase())) names.set(String(n).toLowerCase(), MATERIAL + k);
  for (const pid of Object.keys(planned).sort()) { // sorted, so "which of two is the copy" never depends on the file's order
    const id = PLANNED + pid, ks = kids(id).map(x => x.block);
    if (!nodes.has(id)) continue; // gen_blocks checkBlocks says "no parent uses it"
    if (ks.length < 2) say("R4", `${label(id)}: a mix has two or more parts (with one part, link that part itself)`);
    for (const c of ks) {
      if (kindOf(c) === "planned") say("R4", `${label(id)}: a mix can't hold another mix (${label(c)}): list its parts here`);
      else if (isRoot(c)) say("R4", `${label(id)}: a mix can't hold a scene (${label(c)})`);
      else if (isSky(c)) say("R4", `${label(id)}: a mix can't hold a sky block (${label(c)})`);
    }
    const sig = ks.slice().sort().join("|");
    if (ks.length && sets.has(sig)) say("R4", `${label(id)} has the same parts as ${label(sets.get(sig))}: they are one mix. Keep one; where and how it is laid belongs on each link`);
    else if (ks.length) sets.set(sig, id);
    const nm = String(obj(planned[pid]).name || "").toLowerCase();
    if (nm && names.has(nm)) say("R5", `${label(id)}: its name is already ${names.get(nm)}'s; a block needed in several places is one shared block, so link that one`);
    else if (nm) names.set(nm, id);
  }

  // ---- R6: every scene is built the same way
  const sceneCats = arr(D.scene_categories);
  for (const [k, a] of A) if (sceneCats.includes(a.cat) && !isRoot(k)) say("R6", `${label(k)}: every ${a.cat} asset is a scene, so it needs its tree: add it to landscapes and needs (node tools/procedural/gen_blocks.mjs --new-scene <spec.json>)`);
  if (Object.keys(lands).length && !(isSky(SKY) && isSky(FOG))) say("R6", "blocks.json atmosphere must name the sky and the fog blocks ({ sky, fog }: two sky assets)");
  for (const [k, L] of Object.entries(lands)) {
    const setting = obj(L).setting, mine = kids(k), all = under(k);
    if (!SETTINGS.includes(setting)) { say("R6", `landscapes.${k}: setting must be ${SETTINGS.join(" or ")}`); continue; }
    if (!mine.some(x => !isSky(x.block))) say("R6", `${label(k)}: a scene needs at least one block of its own ground (a surface, a cover, rocks or water), not only its sky`);
    if (setting === "outdoor") {
      for (const [what, id] of [["sky dome", SKY], ["distance fog", FOG]]) {
        if (!id) continue;
        const e = mine.find(x => x.block === id);
        if (!e) say("R6", `${label(k)}: an outdoor scene links the ${what} (${id}) itself: every scene is flown through, so its sky and far distance are always seen`);
        else if (!(e.kind === "base" && obj(e.params).join === "part")) say("R6", `${label(k)}: the ${what} is its own part of the scene (kind base, join part)`);
      }
    } else for (const c of all) if (isSky(c)) say("R6", `${label(k)}: an enclosed scene has no sky block, but ${label(c)} is in its tree`);
  }

  // ---- R7: no orphans
  const reached = new Set(Object.keys(lands)); for (const k of Object.keys(lands)) under(k).forEach(c => reached.add(c));
  for (const id of nodes) if (PROPS.has(catOf(id))) { reached.add(id); under(id).forEach(c => reached.add(c)); } // a movable prop stands alone: a game places it (R2)
  for (const id of nodes) if (!reached.has(id)) say("R7", `${label(id)}: no scene uses it (an orphan): link it under a scene or remove it`);

  // ---- R11: every block can be built (a mix is built as an assembly of its parts, so only when its parts can be built)
  const matRows = new Map(arr(mats && mats.rows).filter(r => r && r.id).map(r => [r.id, r]));
  const buildable = id => {
    if (kindOf(id) === "asset") { const a = A.get(id); return !!(a && a.name && a.cat); }
    if (kindOf(id) === "material") { const r = matRows.get(id.slice(MATERIAL.length)); return !!(r && r.name && r.category); }
    if (kindOf(id) === "new") { const n = newOf(id); return typeof n.name === "string" && !!n.name.trim() && typeof n.category === "string" && !!n.category && ["object", "material"].includes(n.kind); } // built when its column starts
    return false;
  };
  for (const id of nodes) {
    const k = kindOf(id);
    if (k === "planned") {
      const ks = kids(id).map(x => x.block);
      if (!ks.length) say("R11", `${label(id)}: can never be built: it has no parts and no catalogue entry of its own (a placeholder for an asset to be made later). Add the asset to the library and link that, or list the parts it is laid from`);
      for (const c of ks) if (kindOf(c) !== "planned" && !buildable(c)) say("R11", `${label(id)}: can never be ready: its part ${label(c)} can't be built`);
    } else if (!buildable(id)) say("R11", `${label(id)}: can never be built: it is not ${k === "material" ? "a catalogue material with a name and a category" : k === "new" ? "a new block with a name, a library category and a kind (object or material) in blocks.json new_blocks" : "a library asset with a name"}, so no column, reference prompt or picture can be made for it`);
  }

  // ---- R9: framing follows the role
  const STG = obj(RC.staging), RA = obj(RC.assets);
  const staged = id => { const a = A.get(id); return a && a.staging && STG[a.staging] && obj(RA[id]).staged ? obj(RA[id]).staged : null; };
  for (const id of nodes) {
    if (kindOf(id) !== "asset") continue;
    const a = A.get(id); if (!a) continue;
    if (isRoot(id)) {
      if (a.cls !== "scene") say("R9", `${label(id)}: a scene is shown from the player's view, so its reference class must be scene (it is ${a.cls})`);
      if (a.staging) say("R9", `${label(id)}: a scene is shown whole, in its place; take its staging (${a.staging}) off in library.json`);
      if (a.single) say("R9", `${label(id)}: it is marked a single block (single_block in library.json), so it can't be a scene: take the mark off, or take it out of landscapes`);
    } else if (a.cls === "scene" && !staged(id)) {
      say("R9", `${label(id)}: a block inside a scene is shown alone, but its picture is the player's view of a whole landscape (a skyline, sky and scenery). Give it a subject-only staging: staging in library.json and its staged entry in ref_classes.json`);
    }
  }

  // ---- R10: a target description names only its own subject and its listed parts
  const T = obj(obj(D.words).terms), TK = Object.keys(T).sort();
  const ownerOf = w => TK.find(k => arr(T[k]).some(t => termHits(t, w))) || ""; // the first block (ids in order) that owns the word
  const allowedFor = id => { const s = new Set(termsOf(id, T)); under(id).forEach(c => termsOf(c, T).forEach(t => s.add(t))); return s; };
  const scan = (id, where, text, allowed) => {
    const bad = new Map();
    for (const w of wordsOf(text)) {
      if ([...allowed].some(t => termHits(t, w))) continue;
      const o = ownerOf(w); if (o && !bad.has(w)) bad.set(w, o);
    }
    for (const [w, o] of bad) say("R10", `${label(id)}: ${where} names "${w}" (the word of ${nameOf(o)}), which is not this block or one of its blocks. Take it out of the wording, or add the block to its tree`);
  };
  for (const id of nodes) {
    if (kindOf(id) !== "asset" || !A.get(id)) continue;
    const a = A.get(id), own = obj(RA[id]), st = staged(id), allowed = allowedFor(id);
    if (st) {
      arr(obj(STG[a.staging]).neutral).concat(arr(st.neutral)).forEach(t => allowed.add(t));
      for (const f of ["show", "focus", "subject"]) if (st[f]) scan(id, `staged.${f}`, st[f], allowed);
    } else if (a.cls === "scene") {
      const cat = obj(obj(RC.categories)[a.cat]);
      scan(id, own.show ? "show" : `the ${a.cat} category's show`, own.show || cat.show || "", allowed);
      for (const [v, f] of Object.entries(obj(own.view_frame))) if (obj(f).show) scan(id, `view_frame.${v}.show`, f.show, allowed);
      const sj = obj(obj(obj(RC.subjects).assets)[id]).subject; if (sj) scan(id, "subjects.assets subject", sj, allowed);
    }
  }
  return out;
}

/* Each block's role in the trees: scene (a root), mix (planned), composite (has blocks) or leaf. */
export function rolesOf(data) {
  const needs = obj(data && data.needs), lands = obj(data && data.landscapes), out = {};
  const add = id => { if (!out[id]) out[id] = Object.prototype.hasOwnProperty.call(lands, id) ? "scene" : kindOf(id) === "planned" ? "mix" : arr(needs[id]).length ? "composite" : "leaf"; };
  Object.keys(lands).forEach(add); for (const [id, l] of Object.entries(needs)) { add(id); arr(l).forEach(x => x && typeof x.block === "string" && add(x.block)); }
  return out;
}
