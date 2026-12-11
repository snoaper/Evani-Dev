// Staged scene systems (docs/SCENE_SYSTEMS.md): whole scenes and their new blocks, designed and prompted but not started.
// catalog/procedural/scene_systems.json holds them in the live catalogue's own formats; nothing in it is live (the library's
// tests need every live asset built, and the tab, the engine and Evani.app read only the live files). This tool:
//   node tools/procedural/scene_systems.mjs                     check, then write the prompt drafts into scene_systems.json
//   node tools/procedural/scene_systems.mjs --check             fail (exit 1) on any problem or stale prompt drafts
//   node tools/procedural/scene_systems.mjs --overview <file>   also write the plain overview (markdown) to <file>
//   node tools/procedural/scene_systems.mjs --promote <scene key | staged movable prop key> [--dry-run]   (a vehicle is no scene's part: it goes live on its own)
//        move one scene and every staged block under it into the live catalogue (library.json, blocks.json,
//        ref_classes.json), the first step of that scene's build; then run the three generators it prints.
// The checks merge the staged file over the live catalogue (mergeStaged) and run the live rule code on the result:
// gen_blocks.mjs checkBlocks (the graph), block_rules.mjs checkRules (R1-R11), plus the reference-class checks for the
// staged framing (stagedProblems). tools/evani-guide/src/block_rules.rs runs the same merge and rules for cargo xtask check.
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { checkBlocks, formatBlocks } from "./gen_blocks.mjs";
import { checkRules } from "./block_rules.mjs";
import { aimWords, horizonShare, WORDS_SIZE } from "./swap_locked_target.mjs";

const copy = o => JSON.parse(JSON.stringify(o));
const obj = x => (x && typeof x === "object" && !Array.isArray(x) ? x : {});
const arr = x => (Array.isArray(x) ? x : []);
export const SS = "catalog/procedural/scene_systems.json";

/* Every staged library asset: key -> { cat, entry }. */
export function stagedAssets(staged) {
  const out = new Map();
  for (const [cat, list] of Object.entries(obj(obj(obj(staged).library).assets))) for (const a of arr(list)) out.set(cat + "-" + a.id, { cat, entry: a });
  return out;
}

/* The live catalogue with the staged file laid over it: { lib, blocks, rc }. Pure: the inputs are not changed. */
export function mergeStaged(live, staged) {
  const lib = copy(live.lib), blocks = copy(live.blocks), rc = copy(live.rc), S = obj(staged), SL = obj(S.library), SB = obj(S.blocks), SR = obj(S.ref_classes);
  let n = Math.max(0, ...lib.categories.map(c => c.number || 0));
  for (const c of arr(SL.categories)) if (!lib.categories.some(x => x.id === c.id)) lib.categories.push({ id: c.id, number: ++n, name: c.name, feature: c.id, ref_class: c.ref_class, notes: arr(c.notes), assets: [] });
  let added = 0;
  for (const [cat, list] of Object.entries(obj(SL.assets))) { const C = lib.categories.find(x => x.id === cat); if (C) for (const a of arr(list)) { C.assets.push(copy(a)); added++; } }
  if (typeof lib.count === "number") lib.count += added;
  for (const [key, st] of Object.entries(obj(SL.staging))) for (const C of lib.categories) for (const a of C.assets) if (C.id + "-" + a.id === key) a.staging = st;
  blocks.scene_categories = [...new Set(arr(blocks.scene_categories).concat(arr(SB.scene_categories)))];
  for (const f of ["landscapes", "needs", "planned"]) blocks[f] = Object.assign(obj(blocks[f]), copy(obj(SB[f])));
  blocks.words = obj(blocks.words); blocks.words.terms = obj(blocks.words.terms);
  for (const [k, t] of Object.entries(obj(SB.terms))) blocks.words.terms[k] = [...new Set(arr(blocks.words.terms[k]).concat(t))];
  for (const f of ["categories", "viewpoints"]) rc[f] = Object.assign(obj(rc[f]), copy(obj(SR[f])));
  rc.assets = obj(rc.assets);
  for (const [k, a] of Object.entries(obj(SR.assets))) rc.assets[k] = Object.assign(obj(rc.assets[k]), copy(a));
  rc.subjects = obj(rc.subjects);
  for (const f of ["categories", "assets"]) rc.subjects[f] = Object.assign(obj(rc.subjects[f]), copy(obj(obj(SR.subjects)[f])));
  rc.view_audit = obj(rc.view_audit); rc.view_audit.confirmed = Object.assign(obj(rc.view_audit.confirmed), copy(obj(SR.view_reasons)));
  return { lib, blocks, rc };
}

const classOf = (lib, key) => { for (const c of lib.categories) for (const a of c.assets) if (c.id + "-" + a.id === key) return a.ref_class || c.ref_class; return null; };
const libEntry = (lib, key) => { for (const c of lib.categories) for (const a of c.assets) if (c.id + "-" + a.id === key) return { cat: c, a }; return null; };

/* Problems the staged file has on its own terms: clashes with the live catalogue, missing framing, drafts or wording. */
export function stagedProblems(live, staged, mats) {
  const out = [], S = obj(staged), SB = obj(S.blocks), SR = obj(S.ref_classes), D = obj(S.drafts), SA = stagedAssets(S);
  const liveKeys = new Set(), liveNames = new Map();
  for (const c of live.lib.categories) for (const a of c.assets) { liveKeys.add(c.id + "-" + a.id); liveNames.set(String(a.name).toLowerCase(), c.id + "-" + a.id); }
  for (const c of arr(obj(S.library).categories)) {
    if (live.lib.categories.some(x => x.id === c.id)) out.push(`library.categories.${c.id}: the category is live already (stage its assets under library.assets.${c.id})`);
    if (!c.placeholder || !Array.isArray(c.placeholder.colour) || typeof c.placeholder.shape !== "string") out.push(`library.categories.${c.id}: needs placeholder { colour, shape } for tools/procedural/gen_library.py`);
  }
  const seen = new Map();
  for (const [key, { cat, entry: a }] of SA) {
    if (liveKeys.has(key)) out.push(`${key}: is a live asset already (a block is one shared block: link the live one)`);
    const nm = String(a.name || "").toLowerCase();
    if (liveNames.has(nm)) out.push(`${key}: its name "${a.name}" is the live ${liveNames.get(nm)}'s (no duplicate blocks)`);
    if (seen.has(nm)) out.push(`${key}: its name "${a.name}" is ${seen.get(nm)}'s too`); seen.set(nm, key);
    if (a.feature !== key) out.push(`${key}: feature must be ${key}`);
    if (a.param_prefix !== `procedural.${cat}.${a.id.replace(/-/g, "_")}`) out.push(`${key}: param_prefix must be procedural.${cat}.${a.id.replace(/-/g, "_")}`);
    if (a.status !== "todo") out.push(`${key}: a staged asset is todo (it is built after promotion)`);
    if (!(a.source && /^http/.test(String(a.source.url || ""))) && !arr(a.flags).length) out.push(`${key}: needs a source link or a flag (prior-art-pending)`);
    if (!a.notes) out.push(`${key}: needs notes (what the block is)`);
    const d = obj(D[key]);
    if (!arr(d.spec_lines).length) out.push(`drafts.${key}: needs its spec lines (what the review checks)`);
    if (!d.describe) out.push(`drafts.${key}: needs describe (what the block is, for its prompt)`);
  }
  for (const key of Object.keys(obj(obj(S.library).staging))) if (!liveKeys.has(key)) out.push(`library.staging.${key}: not a live asset (a new asset carries its staging in its own entry)`);
  for (const k of Object.keys(obj(SB.landscapes))) if (!SA.has(k)) out.push(`blocks.landscapes.${k}: a staged scene must be a staged asset`);
  { // every staged block is reached from a staged scene (R7 only sees blocks that are linked somewhere)
    const M0 = mergeStaged(live, S), reach = new Set(), go = id => arr(obj(M0.blocks.needs)[id]).forEach(x => { if (!reach.has(x.block)) { reach.add(x.block); go(x.block); } });
    Object.keys(obj(SB.landscapes)).forEach(k => { reach.add(k); go(k); });
    const props = new Set(arr(obj(obj(live.blocks).props).categories)); // a movable prop stands alone: no scene lists it (rule R2)
    for (const [k, a] of SA) if (props.has(a.cat)) { reach.add(k); go(k); }
    for (const k of SA.keys()) if (!reach.has(k)) out.push(`${k}: no staged scene uses it (link it under a scene or take it out)`);
  }
  for (const k of Object.keys(obj(SB.needs))) if (Object.prototype.hasOwnProperty.call(obj(live.blocks.needs), k)) out.push(`blocks.needs.${k}: has its tree in the live blocks.json already (one tree per block)`);
  for (const k of Object.keys(obj(SB.planned))) if (Object.prototype.hasOwnProperty.call(obj(live.blocks.planned), k)) out.push(`blocks.planned.${k}: is a live mix already: link it`);
  for (const k of Object.keys(obj(SR.assets))) if (liveKeys.has(k) && Object.keys(SR.assets[k]).some(f => f !== "staged")) out.push(`ref_classes.assets.${k}: a live asset may only be given its staged framing here (change its live wording in ref_classes.json)`);
  for (const k of Object.keys(obj(SR.categories))) if (obj(live.rc.categories)[k]) out.push(`ref_classes.categories.${k}: is live already`);
  for (const k of Object.keys(obj(SR.viewpoints))) if (obj(live.rc.viewpoints)[k]) out.push(`ref_classes.viewpoints.${k}: is live already`);
  // The reference-class checks gen_ref_classes.mjs makes, for the staged framing.
  const M = mergeStaged(live, S), RC = M.rc, STG = obj(RC.staging), VP = obj(RC.viewpoints), LY = obj(RC.layouts);
  for (const [key, a] of Object.entries(obj(SR.assets))) {
    const cls = classOf(M.lib, key), E = libEntry(M.lib, key);
    if (!cls) { out.push(`ref_classes.assets.${key}: no such asset`); continue; }
    if (a.staged) {
      const sg = E && E.a.staging, T = obj(STG[sg]), st = a.staged;
      if (!sg) out.push(`ref_classes.assets.${key}.staged: the asset has no staging in its library entry (or library.staging)`);
      for (const g of ["show", "time", "focus", "subject", "context", "compare", "frame", "exclude"]) if (typeof st[g] !== "string" || !st[g].trim()) out.push(`ref_classes.assets.${key}.staged.${g}: needs plain text`);
      if (!obj(T.kinds)[st.kind]) out.push(`ref_classes.assets.${key}.staged.kind ${JSON.stringify(st.kind)} is not one of staging ${sg}'s kinds`);
      if (!st.camera || typeof st.camera.aim !== "string") out.push(`ref_classes.assets.${key}.staged.camera: needs fov, horizon and aim`);
    }
    if (a.views) {
      if (cls !== "scene") out.push(`ref_classes.assets.${key}: views are for scene assets`);
      for (const v of arr(a.views)) if (!obj(VP[v]).panel) out.push(`ref_classes.assets.${key}: view ${v} is not a viewpoint with a panel wording`);
      if (!LY[a.layout] || LY[a.layout].panels !== arr(a.views).length) out.push(`ref_classes.assets.${key}: layout ${a.layout} needs ${arr(a.views).length} panels`);
      for (const v of Object.keys(obj(a.view_frame))) if (!arr(a.views).includes(v)) out.push(`ref_classes.assets.${key}: view_frame.${v} is not one of its views`);
      if (!obj(SR.view_reasons)[key]) out.push(`ref_classes.view_reasons.${key}: a two-view scene needs its reason`);
    }
    if (cls === "scene" && !a.staged && !a.views && !a.show) out.push(`ref_classes.assets.${key}: a scene needs its show (or views with their view_frame)`);
  }
  for (const k of Object.keys(obj(SB.landscapes))) if (!obj(SR.assets)[k]) out.push(`ref_classes.assets.${k}: a staged scene needs its framing`);
  for (const id of Object.keys(obj(SR.categories))) if (!obj(obj(SR.subjects).categories)[id]) out.push(`ref_classes.subjects.categories.${id}: a scene category needs its subject and context`);
  return out;
}

/* Every problem: the staged file's own, then the live rule code over the merged catalogue. */
export function allProblems(live, staged, mats) {
  const own = stagedProblems(live, staged, mats);
  const M = mergeStaged(live, staged);
  const g = checkBlocks(M.blocks, M.lib, mats);
  return own.concat(g.problems, g.problems.length ? [] : checkRules(M.blocks, M.lib, mats, M.rc));
}

/* ---------- prompt drafts: the tab's own composition (tools/evani-commons-tab/refclass.js classPrompt, as1.js refPrompt) ---------- */
const fill = (t, v) => String(t || "").replace(/\{(\w+)\}/g, (_, n) => (v[n] != null ? String(v[n]) : ""));
const tidy = s => s.replace(/\s+/g, " ").replace(/\.\s*\./g, ".").trim();
function promptOf(M, key, describe, style) {
  const E = libEntry(M.lib, key), RC = M.rc, cls = E.a.ref_class || E.cat.ref_class, own = obj(obj(RC.assets)[key]), photo = style === "photoreal", sn = photo ? "Photoreal" : "{style}";
  const what = E.a.name + " (" + E.cat.name + ")";
  if (E.a.staging) {
    const T = RC.staging[E.a.staging], st = own.staged, cam = st.camera;
    const vars = Object.assign({}, ...Object.entries(st).filter(([, v]) => typeof v === "string").map(([k, v]) => ({ [k]: v })));
    return tidy(fill(T.template, Object.assign(vars, { lead: fill(photo ? T.lead_photoreal : T.lead_other, { style: sn }), what, style: sn, fov: cam.fov, horizon: cam.horizon, time: st.time, attribute: E.a.name.toLowerCase(), aim: cam.aim || "level" })));
  }
  if (cls === "object") return tidy(`${photo ? "Studio photo of" : sn + " render of"} ${what}: ${describe}, whole object in frame, three-quarter view, neutral grey backdrop, soft key light, no text. ${sn} reference for a 3D procedural asset.`);
  const C = RC.classes.scene, cat = obj(obj(RC.categories)[E.cat.id]), cam = Object.assign({ fov: 60, horizon: "on the upper third" }, cat.camera || {}, own.camera || {}), time = own.time || cat.time || "Daylight";
  if (arr(own.views).length > 1) {
    const L = RC.layouts[own.layout], nm = E.a.name.toLowerCase().replace(/s$/, "");
    const panel = v => {
      const V = RC.viewpoints[v], f = obj(obj(own.view_frame)[v]), fov = f.fov ?? (v === "player-inside" ? cam.fov : V.camera.fov); // as the tab's refViews: only the inside view takes the asset's own fov
      let horizon = f.horizon || "", aim = "level";
      if (v === "player-inside" && horizon && horizonShare(horizon) != null) {
        const [W, H] = String(L.words_size).split("x").map(Number);
        aim = aimWords({ fov, horizon }, Math.round(W / own.views.length) + "x" + H);
        if (!/%/.test(horizon)) horizon = horizon + ", about " + Math.round(horizonShare(horizon) * 100) + "% up from the bottom";
      }
      return fill(V.panel, { name: nm, fov, aim, horizon: horizon || "where it falls", show: f.show || "the " + nm + " in its place in the world" }).replace(/:\s*$/, "");
    };
    return tidy(fill(L.template, { lead: fill(photo ? L.lead_photoreal : L.lead_other, { style: sn }), what, style: sn, name: nm, left: panel(own.views[0]), right: panel(own.views[1]), time: String(time).replace(/\.$/, "") }));
  }
  const aim = cam.aim || (horizonShare(cam.horizon) != null && horizonShare(cam.horizon) < 1 ? aimWords(cam, WORDS_SIZE) : "level");
  return tidy(fill(C.template, { lead: fill(photo ? C.lead_photoreal : C.lead_other, { style: sn }), what, style: sn, show: own.show || cat.show, fov: cam.fov, horizon: cam.horizon, time, aim }));
}
/* The review focus: what the reviewer scores (SUBJECT), what is background (CONTEXT) and the class's or staging's review lines. */
function reviewOf(M, key, focus) {
  const E = libEntry(M.lib, key), RC = M.rc, cls = E.a.ref_class || E.cat.ref_class, own = obj(obj(RC.assets)[key]), SJ = obj(RC.subjects), name = E.a.name;
  if (E.a.staging) {
    const T = RC.staging[E.a.staging], st = own.staged, attribute = name.toLowerCase();
    return { subject: st.subject, context: st.context, focus: st.focus, lines: arr(T.review).map(l => fill(l, { attribute, focus: st.focus, compare: fill(st.compare, { attribute }), frame: st.frame })).filter(Boolean) };
  }
  const base = Object.assign({}, obj(obj(SJ.classes)[cls]), obj(obj(SJ.categories)[E.cat.id]), obj(obj(SJ.assets)[key]));
  return { subject: fill(base.subject, { name }), context: fill(base.context, { name }), focus: focus || fill(base.subject, { name }), lines: arr(RC.classes[cls].review) };
}
/* Every staged block's prompt drafts: { photoreal, other (with {style} for any other look), subject, context, focus, review, spec_lines, views }. */
export function composePrompts(live, staged) {
  const M = mergeStaged(live, staged), D = obj(obj(staged).drafts), out = {};
  for (const [key] of stagedAssets(staged)) {
    const d = obj(D[key]), own = obj(obj(M.rc.assets)[key]), E = libEntry(M.lib, key), r = reviewOf(M, key, d.focus);
    out[key] = {
      certified: false, status: "draft for the owner to certify (never uploaded by an agent)",
      class: E.a.ref_class || E.cat.ref_class, framing: E.a.staging ? "alone: " + own.staged.kind : arr(own.views).length > 1 ? own.views.join(" + ") : (E.a.ref_class || E.cat.ref_class) === "object" ? "studio" : "player-inside",
      photoreal: promptOf(M, key, d.describe, "photoreal"), other: promptOf(M, key, d.describe, "other"),
      subject: r.subject, context: r.context, focus: r.focus, review: r.lines, spec_lines: arr(d.spec_lines),
    };
  }
  return out;
}

/* ---------- promotion: one scene and every staged block under it into the live catalogue ---------- */
export function promote(live, staged, sceneKey) {
  const S = copy(staged), L = { lib: copy(live.lib), blocks: copy(live.blocks), rc: copy(live.rc) }, SB = obj(S.blocks), SR = obj(S.ref_classes), SL = obj(S.library);
  const M = mergeStaged(live, staged), SA = stagedAssets(S);
  // A movable prop (blocks.json props, rule R2: a vehicle) is part of no scene: it is promoted on its own, as its own root.
  const isProp = SA.has(sceneKey) && arr(obj(obj(live.blocks).props).categories).includes(SA.get(sceneKey).cat);
  if (!obj(SB.landscapes)[sceneKey] && !isProp) return { problems: [`${sceneKey}: not a staged scene or a staged movable prop (staged scenes: ${Object.keys(obj(SB.landscapes)).join(", ")})`] };
  const under = new Set([sceneKey]), go = id => arr(M.blocks.needs[id]).forEach(x => { if (!under.has(x.block)) { under.add(x.block); go(x.block); } }); go(sceneKey);
  const moving = [...under].filter(k => SA.has(k) || Object.prototype.hasOwnProperty.call(obj(SB.needs), k) || (k.startsWith("planned:") && obj(SB.planned)[k.slice(8)]));
  const restaged = [...under].filter(k => obj(SL.staging)[k]);
  // library: new categories first (in the staged order), then the assets
  let n = Math.max(0, ...L.lib.categories.map(c => c.number || 0));
  for (const c of arr(SL.categories)) if (moving.some(k => SA.has(k) && SA.get(k).cat === c.id) && !L.lib.categories.some(x => x.id === c.id)) {
    L.lib.categories.push({ id: c.id, number: ++n, name: c.name, feature: c.id, ref_class: c.ref_class, notes: arr(c.notes), assets: [] });
    SL.categories = SL.categories.filter(x => x.id !== c.id); // the live category holds them from now on
  }
  let added = 0;
  for (const k of moving.filter(k => SA.has(k))) {
    const { cat, entry } = SA.get(k); L.lib.categories.find(c => c.id === cat).assets.push(copy(entry)); added++;
    SL.assets[cat] = arr(SL.assets[cat]).filter(a => a.id !== entry.id); if (!SL.assets[cat].length) delete SL.assets[cat];
  }
  if (typeof L.lib.count === "number") L.lib.count += added;
  for (const k of restaged) { for (const C of L.lib.categories) for (const a of C.assets) if (C.id + "-" + a.id === k) a.staging = SL.staging[k]; delete SL.staging[k]; }
  // blocks
  L.blocks.scene_categories = [...new Set(arr(L.blocks.scene_categories).concat(arr(SB.scene_categories)))];
  for (const k of moving) {
    if (obj(SB.needs)[k]) { L.blocks.needs[k] = SB.needs[k]; delete SB.needs[k]; }
    if (obj(SB.landscapes)[k]) { L.blocks.landscapes[k] = SB.landscapes[k]; delete SB.landscapes[k]; }
    if (k.startsWith("planned:") && obj(SB.planned)[k.slice(8)]) { L.blocks.planned[k.slice(8)] = SB.planned[k.slice(8)]; delete SB.planned[k.slice(8)]; }
    if (obj(SB.terms)[k]) { L.blocks.words.terms[k] = [...new Set(arr(L.blocks.words.terms[k]).concat(SB.terms[k]))]; delete SB.terms[k]; }
  }
  // terms owned by live blocks or prefixes (not by a staged asset) only widen what live wording may name: they go live with the first scene
  for (const k of Object.keys(obj(SB.terms))) if (!SA.has(k)) { L.blocks.words.terms[k] = [...new Set(arr(L.blocks.words.terms[k]).concat(SB.terms[k]))]; delete SB.terms[k]; }
  // ref_classes: the scene category's framing and subject, the viewpoints the moved assets use, each asset's framing and view reason
  const movedCats = new Set(moving.filter(k => SA.has(k)).map(k => SA.get(k).cat));
  for (const c of movedCats) {
    if (obj(SR.categories)[c]) { L.rc.categories[c] = SR.categories[c]; delete SR.categories[c]; }
    if (obj(obj(SR.subjects).categories)[c]) { L.rc.subjects.categories[c] = SR.subjects.categories[c]; delete SR.subjects.categories[c]; }
  }
  for (const k of moving.concat(restaged)) {
    const a = obj(SR.assets)[k]; if (!a) continue;
    for (const v of arr(a.views)) if (obj(SR.viewpoints)[v]) { L.rc.viewpoints[v] = SR.viewpoints[v]; delete SR.viewpoints[v]; }
    L.rc.assets[k] = Object.assign(obj(L.rc.assets[k]), a); delete SR.assets[k];
    if (obj(SR.view_reasons)[k]) { L.rc.view_audit.confirmed[k] = SR.view_reasons[k]; delete SR.view_reasons[k]; }
  }
  S.promoted = Object.assign(obj(S.promoted), { [sceneKey]: { blocks: moving.filter(k => k !== sceneKey && SA.has(k)), staging: restaged } });
  return { problems: [], live: L, staged: S, moved: moving, restaged };
}

/* ---------- the plain overview for the owner ---------- */
export function overview(live, staged, mats, prompts) {
  const M = mergeStaged(live, staged), S = obj(staged), SA = stagedAssets(S), D = obj(S.drafts);
  const nameOf = id => { if (id.startsWith("planned:")) return obj(obj(M.blocks.planned)[id.slice(8)]).name + " (mix)"; if (id.startsWith("material:")) { const r = arr(mats.rows).find(x => x.id === id.slice(9)); return (r ? r.name : id.slice(9)) + " (material)"; } const E = libEntry(M.lib, id); return E ? E.a.name : id; };
  const scenes = Object.keys(obj(obj(S.blocks).landscapes));
  const reused = new Set(), fresh = new Set();
  const lines = ["# Scene systems: overview", "",
    "Written by `node tools/procedural/scene_systems.mjs --overview` from `catalog/procedural/scene_systems.json`. Nothing here has been started: no column, tree run, author or reviewer.", "",
    "Each scene is a whole place to free-roam. Its tree lists every block it is made of; **new** marks a block added for these scenes (with what it is made of under it), everything else is an existing block reused as it is, with the tree it already has. The reference prompts are **drafts for Chris to certify**; the Photoreal wording is shown, and every other look uses the same words with that look's name.", ""];
  const body = [];
  for (const k of scenes) {
    const E = libEntry(M.lib, k), d = obj(D[k]), setting = M.blocks.landscapes[k].setting;
    body.push(`## ${E.a.name}`, "", `${d.describe[0].toUpperCase() + d.describe.slice(1)}. ${setting === "enclosed" ? "Enclosed: no sky dome and no distance haze." : "Outdoors: under the shared sky dome and distance haze."}`, "", "**Its tree** (indented blocks are what a block is made of):", "");
    // a new block shows what it is made of; an existing block is reused whole, with the tree it already has
    const walk = (id, depth) => arr(M.blocks.needs[id]).forEach(x => {
      const isNew = SA.has(x.block); if (!x.block.startsWith("material:")) (isNew ? fresh : reused).add(x.block);
      body.push(`${"  ".repeat(depth)}- ${nameOf(x.block)}${isNew ? " **(new)**" : ""}: ${x.why}`);
      if (isNew) walk(x.block, depth + 1);
    });
    walk(k, 0);
    const p = obj(prompts[k]);
    body.push("", "**What the review checks:**", "", ...arr(d.spec_lines).map(s => "- " + s), "", "**Reference prompt (draft):**", "", "> " + p.photoreal, "");
  }
  const newBlocks = [...SA.keys()].filter(k => !scenes.includes(k));
  lines.push(`**${scenes.length} scenes, ${newBlocks.length} new blocks, ${reused.size} existing blocks reused whole (each with the tree it already has; materials not counted).**`, "");
  lines.push("| Scene | Where | Its blocks | New | Existing |", "|---|---|---|---|---|");
  for (const k of scenes) { const l = arr(M.blocks.needs[k]), nw = l.filter(x => SA.has(x.block)).length; lines.push(`| ${libEntry(M.lib, k).a.name} | ${M.blocks.landscapes[k].setting === "enclosed" ? "enclosed" : "outdoors"} | ${l.length} | ${nw} | ${l.length - nw} |`); }
  lines.push("", "Caves were asked for too: they are the existing Caves scene, reused as it is; the new underground scene is a mine.", "");
  lines.push(...body);
  lines.push("## The new blocks and their prompts", "", "Each new block below gets its own column when its scene is started. Objects are shown as studio stills; the few ground, water and space covers are shown alone, with nothing else in the picture.", "");
  for (const k of newBlocks) { const p = obj(prompts[k]); lines.push(`### ${nameOf(k)}`, "", obj(D[k]).describe[0].toUpperCase() + obj(D[k]).describe.slice(1) + ".", "", "- Checks: " + arr(p.spec_lines).join("; ") + ".", "- Review focus: " + p.focus + ".", "", "> " + p.photoreal, ""); }
  return lines.join("\n") + "\n";
}

/* scene_systems.json as written: two-space-free, one-line indent like the other catalogue files. */
export const formatStaged = s => JSON.stringify(s, null, 1) + "\n";

function main() {
  const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..", "..");
  const rd = p => JSON.parse(fs.readFileSync(path.join(ROOT, p), "utf8"));
  const LIBP = "catalog/procedural/library.json", BJ = "catalog/procedural/blocks.json", RCP = "catalog/procedural/ref_classes.json";
  const live = { lib: rd(LIBP), blocks: rd(BJ), rc: rd(RCP) }, mats = rd("catalog/materials/materials.json"), staged = rd(SS);
  const argv = process.argv, CHECK = argv.includes("--check");
  const PR = argv.indexOf("--promote");
  if (PR >= 0) {
    const key = argv[PR + 1], r = promote(live, staged, key);
    if (r.problems.length) { console.error("scene systems: " + r.problems.join("\n  ")); process.exit(1); }
    const bad = allProblems(r.live, r.staged, mats);
    if (bad.length) { console.error(`scene systems: promoting ${key} would leave ${bad.length} problem(s); nothing written\n  ` + bad.join("\n  ")); process.exit(1); }
    console.log(`scene systems: ${key} moves ${r.moved.length} block(s) into the live catalogue (${r.moved.join(", ")})` + (r.restaged.length ? `, and gives ${r.restaged.join(", ")} their subject-only framing` : ""));
    if (argv.includes("--dry-run")) { console.log("scene systems: --dry-run, nothing written"); return; }
    fs.writeFileSync(path.join(ROOT, LIBP), JSON.stringify(r.live.lib, null, 1) + "\n");
    fs.writeFileSync(path.join(ROOT, RCP), JSON.stringify(r.live.rc, null, 1) + "\n");
    fs.writeFileSync(path.join(ROOT, BJ), formatBlocks(r.live.blocks));
    r.staged.prompts = composePrompts(r.live, r.staged);
    fs.writeFileSync(path.join(ROOT, SS), formatStaged(r.staged));
    console.log("scene systems: written. Next, in this order: python -I tools/procedural/gen_library.py; node tools/procedural/gen_blocks.mjs; node tools/procedural/gen_ref_classes.mjs; then build each moved asset to basic (the library's tests need every live asset built) before cargo xtask check is clean.");
    return;
  }
  const bad = allProblems(live, staged, mats);
  if (bad.length) { console.error(`scene systems: ${bad.length} problem(s)\n  ` + bad.join("\n  ")); process.exit(1); }
  const prompts = composePrompts(live, staged), want = formatStaged(Object.assign({}, staged, { prompts }));
  const cur = fs.readFileSync(path.join(ROOT, SS), "utf8").replace(/\r\n/g, "\n");
  const n = Object.keys(obj(obj(staged.blocks).landscapes)).length, sum = `${n} staged scenes, ${stagedAssets(staged).size - n} new blocks`;
  if (CHECK) {
    if (cur !== want) { console.error(`scene systems: the prompt drafts in ${SS} are out of date (run node tools/procedural/scene_systems.mjs)`); process.exit(1); }
    console.log(`scene systems: clean (${sum})`);
  } else {
    if (cur !== want) fs.writeFileSync(path.join(ROOT, SS), want);
    console.log(`scene systems: clean, prompt drafts written (${sum})`);
  }
  const OV = argv.indexOf("--overview");
  if (OV >= 0) { const f = path.resolve(argv[OV + 1]); fs.mkdirSync(path.dirname(f), { recursive: true }); fs.writeFileSync(f, overview(live, staged, mats, prompts)); console.log("scene systems: overview written to " + f); }
}
if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) main();
