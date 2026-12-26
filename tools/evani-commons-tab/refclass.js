/* Reference classes (docs/ASSET_STUDIO_GUIDE.md "Reference classes"; data: classes.js, written by tools/procedural/gen_ref_classes.mjs
   from catalog/procedural/library.json `ref_class` and catalog/procedural/ref_classes.json).
   A reference is the target the asset must reach in a game, so it shows the asset the way a game shows it:
   - object (a): a standalone thing or material: the studio still (the wording before classes, unchanged);
   - scene (b): environment and atmosphere: a still from a ground-level player camera, in context (eye height, field of view, horizon, time);
   - behaviour (c): what can't be photographed (wind...): a standard test scene as four frames 0.5 s apart, plus a measurable spec.
   A stored reference made with the studio wording for a scene or behaviour asset is flagged "needs new reference": it is kept (never
   deleted or replaced by itself) and its rounds and scores stay. A column in a held category (sky) with a flagged reference is paused once
   through the tab's own Stop, and resumed (Go's resume path: from its last finished round) the moment its new reference is stored. */
const RCLS = (typeof window !== "undefined" && window.ASCLASSES) || null;
const RC_NAMES = { object: "studio still", scene: "player camera", behaviour: "test scene + measured checks" };
function refClass(k) {
  if (!RCLS || !k || k.t !== "Procedure") return "object";
  return RCLS.over[assetKey(k)] || RCLS.cat_class[k.c] || "object";
}
/* v1.5.44 attribute staging (ref_classes.json "staging"; the owner, 2026-11-11: "for distant fog, we need simple shapes ... the recipe
   that we're generating is about the fog, and not about grass or a hedgerow or trees"). An asset set by hand with `staging` in library.json
   (copied here as staging_of; never guessed) keeps its class, but its reference, framing, subject and reviewer lines are the staging's:
   the attribute alone on plain grey blocks and flat grey ground. Every other asset is untouched (stagingOf answers null). */
function stagingOf(k) {
  if (!RCLS || !k || k.t !== "Procedure" || !RCLS.staging_of) return null;
  const id = RCLS.staging_of[assetKey(k)], T = id && RCLS.staging && RCLS.staging[id], own = (RCLS.assets[assetKey(k)] || {}).staged;
  return T && own ? { id, T, own, attribute: String(k.n || "").toLowerCase() } : null;
}
/* The reviewer's focus for a staged asset. It travels with the prompt: the owner's saved prompt's own focus (refs.<look>.prompts, as1.js)
   first, then the stored picture's review_focus (written with the picture, storeRef), then the catalogue's. "" for any other asset. */
function refFocus(k, R) {
  const st = stagingOf(k); if (!st) return "";
  const saved = typeof savedRefFocus === "function" ? savedRefFocus(k) : "";
  const S0 = R || (typeof storedRef === "function" ? storedRef(k) : null);
  return saved || (S0 && typeof S0.review_focus === "string" && S0.review_focus.trim()) || st.own.focus;
}
function classFraming(k) {
  const cat = (RCLS && RCLS.categories[k.c]) || {}, st = stagingOf(k), own = st ? st.own : (RCLS && RCLS.assets[assetKey(k)]) || {};
  const camera = Object.assign({ fov: 60, horizon: "on the upper third" }, cat.camera || {}, own.camera || {});
  const ts = own.test_scene || "";
  return { camera, show: own.show || cat.show || "", time: own.time || cat.time || "", test_scene: ts, scene: ts && RCLS.test_scenes[ts] || "", cues: own.cues || "", spec: Array.isArray(own.spec) ? own.spec : [] };
}
// How a scene's camera points (the template's {aim}): the generator's words per asset (classes.js scene_aim: "level" only
// when its horizon needs no tilt, else "tilted up/down about N degrees"), else the camera's own aim words, else "level".
const sceneAim = (k, F) => (RCLS && RCLS.scene_aim && RCLS.scene_aim[assetKey(k)]) || (F && F.camera && F.camera.aim) || "level";
const rcFill = (t, v) => String(t || "").replace(/\{(\w+)\}/g, (_, n) => (v[n] != null ? String(v[n]) : ""));
/* v1.5.8 viewpoints (guide "Viewpoints"): a reference carries a list of views. Every asset has its class's one default view (studio,
   player-inside, test-scene) unless its entry gives `views` and a `layout`: then ONE picture holds every view as a panel of the same
   landform (Canyons: aerial-overview left, player-inside right). Old references and scores load unchanged; a stored picture that isn't
   a multi-view one is flagged "needs new reference" (kept; the owner's Make new reference replaces it, and from 1.5.11 so does new_reference with a two-panel picture). */
function refViews(k) {
  const c = refClass(k), VP = (RCLS && RCLS.viewpoints) || {}, own = (RCLS && k && k.t === "Procedure" && RCLS.assets[assetKey(k)]) || {};
  const ids = Array.isArray(own.views) && own.views.length > 1 && c === "scene" ? own.views : [(RCLS && RCLS.classes[c] && RCLS.classes[c].default_view) || (c === "object" ? "studio" : c === "behaviour" ? "test-scene" : "player-inside")];
  const F = classFraming(k), vf = own.view_frame || {};
  return ids.map(id => {
    const V = VP[id] || {}, f = vf[id] || {}, cam = Object.assign({}, V.camera || {}, id === "player-inside" ? { fov: F.camera.fov } : {}, f.fov != null ? { fov: f.fov } : {});
    // v1.5.83: a two-view scene's inside panel says how the camera tilts the way a one-view scene does (sceneAim: the generator's words from
    // the panel's own horizon at its own shape, "level" only when no tilt is needed or no horizon is placed) and where the horizon sits
    // (RCLS.scene_horizon: the horizon words plus "about N% up from the bottom").
    const inside = id === "player-inside" && ids.length > 1, ak = k && k.t === "Procedure" ? assetKey(k) : "";
    const aim = inside ? sceneAim(k, F) : "level", horizon = (inside && RCLS.scene_horizon && RCLS.scene_horizon[ak]) || f.horizon || (id === "player-inside" ? F.camera.horizon : "");
    return { id, label: V.label || id, camera: cam, aim, horizon, show: f.show || (id === "player-inside" ? F.show : ""), short: rcFill(V.short || "", { fov: cam.fov, aim }), panel: V.panel || "", review: V.review || "" };
  });
}
const refLayout = k => { const own = (RCLS && k && k.t === "Procedure" && RCLS.assets[assetKey(k)]) || {}; return refViews(k).length > 1 ? Object.assign({ id: own.layout }, (RCLS.layouts || {})[own.layout] || {}) : { id: "single", label: "one view", panels: 1 }; };
const multiView = k => !!RCLS && refViews(k).length > 1;
// One line per view for briefs and reads: "Aerial overview (left panel): high oblique, about 45° down, ... Show: ..."
function viewLines(k) {
  const vs = refViews(k), side = vs.length === 2 ? ["left panel", "right panel"] : vs.map((_, i) => "panel " + (i + 1));
  return vs.map((v, i) => v.label + (vs.length > 1 ? " (" + side[i] + ", view " + i + ")" : "") + ": " + v.short + (v.horizon ? ", horizon " + v.horizon : "") + (v.show ? ". Show: " + v.show : "") + ".");
}
// Is a stored picture a multi-view one? Its own views list (a later store) or the layout's marker in its prompt.
function refIsMulti(k, R) { const L = refLayout(k); return !!R && ((Array.isArray(R.views) && R.views.length >= (L.panels || 2)) || (!!L.marker && String(R.prompt || "").includes(L.marker))); }
// The class's reference prompt; null for an object (refPrompt keeps the studio wording, so old references and their file names still match).
function classPrompt(k, what) {
  const c = refClass(k), st = stagingOf(k); if ((c === "object" && !st) || !RCLS) return null; // a staged asset of any class takes the staging
  const C = RCLS.classes[c], F = classFraming(k), sn = stylePromptWord(k.style); // 1.5.175: the old prompt word, so generated prompts read as before (names on screen are the Styles page's)
  if (st) { // v1.5.44: the attribute alone on neutral staging (grey blocks on flat grey ground)
    const lead = rcFill(k.style === "photoreal" ? st.T.lead_photoreal : st.T.lead_other, { style: sn });
    const s3 = rcFill(st.T.template, Object.assign(stagedOwn(st), { lead, what, style: sn, show: F.show, fov: F.camera.fov, horizon: F.camera.horizon, time: F.time || "Soft even daylight", attribute: st.attribute, aim: F.camera.aim || "level" })); // v1.5.45: its own aim (a sky effect looks up)
    return s3.replace(/\s+/g, " ").replace(/\.\s*\./g, ".").trim();
  }
  if (multiView(k)) { // one picture, one panel per view (layouts.two-panel), the same landform in every panel
    const L = refLayout(k), vs = refViews(k), nm = k.n.toLowerCase().replace(/s$/, "");
    const panel = v => rcFill(v.panel, { name: nm, fov: v.camera.fov, aim: v.aim, horizon: v.horizon || "where it falls", show: v.show || "the " + nm + " in its place in the world" }).replace(/:\s*$/, "");
    const lead2 = rcFill(k.style === "photoreal" ? L.lead_photoreal : L.lead_other, { style: sn });
    const s2 = rcFill(L.template, { lead: lead2, what, style: sn, name: nm, left: panel(vs[0]), right: panel(vs[1] || vs[0]), time: String(F.time || "daylight").replace(/\.$/, "") });
    return s2.replace(/\s+/g, " ").replace(/\.\s*\./g, ".").trim();
  }
  const lead = rcFill(k.style === "photoreal" ? C.lead_photoreal : C.lead_other, { style: sn });
  const s = rcFill(C.template, { lead, what, style: sn, show: F.show || "the asset in its place in the world", fov: F.camera.fov, horizon: F.camera.horizon, time: F.time || "Daylight", scene: F.scene, cues: F.cues, aim: sceneAim(k, F) });
  return s.replace(/\s+/g, " ").replace(/\.\s*\./g, ".").trim();
}
// "needs new reference": a studio-made picture stored for an asset that is not an object, or (v1.5.8) a picture that doesn't hold
// every view of a multi-view asset. refFlagWhy says which: "studio", "views" (one view only), or both as "studio+views".
function refFlagWhy(k, R) {
  if (refClass(k) === "object") { const S1 = R || (typeof storedRef === "function" ? storedRef(k) : null); return S1 && refStagingStale(k, S1) ? "staging" : S1 && refStyleStale(k, S1) ? "style" : ""; } // v1.5.44: a staged object (smoke, steam...)
  const S0 = R || (typeof storedRef === "function" ? storedRef(k) : null); // the studio check: the stored picture, as before 1.5.8
  const V0 = R || (typeof refFor === "function" ? refFor(k) : S0); // the views check: whatever the column shows (a bundled one too)
  const M = (RCLS && RCLS.flag && RCLS.flag.studio_markers) || [];
  const s = S0 ? [S0.prompt, S0.path, S0.source_path].map(x => String(x || "")).join(" ") : "";
  const studio = !!S0 && !S0.bundled && M.some(m => s.includes(m)), views = !!V0 && multiView(k) && !refIsMulti(k, V0);
  if (studio || views) return studio && views ? "studio+views" : studio ? "studio" : "views";
  return S0 && refStagingStale(k, S0) ? "staging" : S0 && refStyleStale(k, S0) ? "style" : ""; // v1.5.44: a staged asset's picture made before its staging (the countryside fog)
}
/* v1.5.208 (the owner, 2026-12-09: "reset the voxel catalogue and update to the style we are creating here in satoshis deep";
   Evani.App's src/shared/commonsStylePreview.ts is the same rule for the new flow): a stored picture made from its style's
   EARLIER preview picture. Which preview it was made from: its record's style_ref (since 1.5.117) or style_at_store (new_reference,
   1.5.208); with neither, the style's earliest known preview (every picture stored before the reset). Compared with the preview
   Evani.App gives now (stylefid.js styInfo). A style with one known preview flags nothing. This flag never pauses a column
   (holdBlocks, classHolds) and starts nothing: the owner's Make new reference or new_reference renews it, as for any flag. */
const STY_EARLIER = { WK08: ["f19468b584193acabb2a609ca56a9fdb65525fdd456bc2e14e1ddee09b27de01"] };
function refStyleStale(k, R) {
  if (!R || typeof styInfo !== "function") return false;
  const i = styInfo(k); if (!i || i.state !== "ok" || !i.sha256) return false;
  const cur = String(i.sha256).toLowerCase(), earlier = (STY_EARLIER[i.id] || []).filter(h => h !== cur);
  if (!earlier.length) return false;
  const rec = (R.style_ref && R.style_ref.sha256) || (R.style_at_store && R.style_at_store.sha256) || "";
  const under = /^[0-9a-f]{64}$/.test(String(rec).toLowerCase()) ? String(rec).toLowerCase() : earlier[0];
  return under !== cur;
}
// A stored picture of a staged asset that isn't a staged one: its prompt lacks the staging's marker and it carries no review_focus.
function refStagingStale(k, R) {
  const st = stagingOf(k); if (!st || !R || R.bundled) return false;
  return !String(R.prompt || "").includes(st.T.marker) && !(typeof R.review_focus === "string" && R.review_focus.trim());
}
const refFlag = (k, R) => !!refFlagWhy(k, R);
// The same flag for a stored entry of the references read (no column: built from the entry's own fields and its key).
function refEntryFlag(ak, look, e) {
  const t = e.type || (ak.startsWith("material.") ? "Material" : "Procedure"), c = t === "Procedure" ? RCLS && (RCLS.over[ak] || RCLS.cat_class[e.category || ak.split("-")[0]]) || "object" : "object";
  const kk = { t, c: e.category || ak.split("-")[0], n: e.asset || "", style: look };
  if (c !== "object" && t === "Procedure" && assetKey(kk) === ak) return { ref_class: c, needs_new_reference: refFlag(kk, e) };
  const M = (RCLS && RCLS.flag.studio_markers) || []; // no asset name to rebuild the column from: the studio check alone (as before)
  return { ref_class: c, needs_new_reference: c !== "object" && M.some(m => [e.prompt, e.path, e.source_path].map(x => String(x || "")).join(" ").includes(m)) };
}
const holdCat = k => !!(RCLS && RCLS.flag && k && k.t === "Procedure" && (RCLS.flag.hold_categories || []).includes(k.c));
// A held-category column (sky) whose reference is flagged doesn't start or resume (Go, Go all) until its new reference is stored.
// v1.5.44: a "staging" flag never holds a column (the brief: never interrupt it; the new picture applies from its next round).
const holdBlocks = k => holdCat(k) && refFlag(k) && refFlagWhy(k) !== "staging" && refFlagWhy(k) !== "style"; // v1.5.208: a style flag never holds either
// Pass or fail of one spec line against a round's measured values.
function specChecks(k, r) {
  const F = classFraming(k), got = {};
  ((r && r.measured) || []).forEach(m => { if (m && m.id != null) got[m.id] = m; });
  return F.spec.map(s => {
    const m = got[s.id], v = m && Number(m.value);
    const ok = m && isFinite(v) ? v >= s.range[0] && v <= s.range[1] : null;
    return { id: s.id, what: s.what, range: s.range, unit: s.unit || "", how: s.how || "", value: m && isFinite(v) ? v : null, pass: ok };
  });
}
const specLine = c => c.what + " [" + c.id + "]: " + c.range[0] + " to " + c.range[1] + (c.unit ? " " + c.unit : "") + (c.how ? " (" + c.how + ")" : "");
const checkLine = c => c.id + " " + (c.value == null ? "not measured" : c.value + (c.unit ? " " + c.unit : "") + " in " + c.range[0] + "-" + c.range[1] + ": " + (c.pass ? "pass" : "FAIL"));
// The facts agents read (jobs, review_queue, columns, references).
function classFacts(k, withSpec) {
  const c = refClass(k), o = { ref_class: c, needs_new_reference: refFlag(k) };
  if (!withSpec || !RCLS) return o;
  const C = RCLS.classes[c], F = classFraming(k);
  o.reference_kind = C ? C.reference : "";
  if (c === "scene") o.camera = { eye_height_m: 1.7, fov_deg: F.camera.fov, horizon: F.camera.horizon, time: F.time };
  if (c === "behaviour") { o.test_scene = F.test_scene + ": " + F.scene; o.spec = F.spec.map(specLine); }
  o.views = viewLines(k); o.layout = refLayout(k).label || "one view"; // v1.5.8: every asset has its list of views (one for most)
  if (multiView(k)) o.reference_kind = "One picture, " + o.layout + ", the same landform in every panel: " + refViews(k).map(v => v.label).join(" (left) and ") + " (right).";
  const st = stagingOf(k);
  if (st) { o.staging = st.id; o.reference_kind = st.T.reference; o.review_focus = refFocus(k); } // v1.5.44
  return o;
}
/* v1.5.34 subjects (ref_classes.json "subjects"; Chris, 2026-11-08: "the purpose of the Sun and moon disc is to deliver a sky asset, not grass"):
   what a column is judged on. SUBJECT is scored and fixed; CONTEXT ONLY is background (never lowers the score, never a fix item); the region
   is where the tab's measurements look (metrics.js: the sky above the reference's horizon for sky items). Layering: the class's default
   (materials their own), then the category's, then the asset's. Every launch and message carries subjectLines (robust.js robustWrap). */
function subjectOf(k) {
  const SJ = (RCLS && RCLS.subjects) || null; if (!SJ || !k) return null;
  const isMat = k.t === "Material", proc = k.t === "Procedure";
  const base = (SJ.classes || {})[isMat ? "material" : refClass(k)] || (SJ.classes || {}).object || {};
  const cat = proc ? (SJ.categories || {})[k.c] || {} : {}, own = proc ? (SJ.assets || {})[assetKey(k)] || {} : {};
  // a behaviour or object asset inside a scene category keeps its class's region and wording, unless it has its own entry
  const useCat = proc && refClass(k) === "scene" ? cat : {}, st = stagingOf(k);
  // v1.5.44: a staged asset's subject and context are its staged entry's (the attribute alone; the grey staging is context), on the whole picture
  const pick = f => (st && st.own[f]) || (st && f === "region" ? "whole" : "") || own[f] || useCat[f] || base[f] || "";
  const nm = String(k.n || "the asset").toLowerCase(), fill = t => String(t || "").replace(/\{name\}/g, nm);
  const region = pick("region") || "whole", R = (SJ.regions || {})[region] || { label: "the whole picture" };
  return { subject: fill(pick("subject")), context: fill(pick("context")), region, region_label: R.label || region, rows: R.rows || "" };
}
const subjectRegion = k => { const s = subjectOf(k); return s && s.rows ? { id: s.region, rows: s.rows, label: s.region_label } : null; };
function subjectLines(k, role) {
  const s = subjectOf(k); if (!s || !s.subject) return [];
  const what = k.n + " (" + (typeof catName === "function" ? catName(k) : k.c) + ", " + k.t + ")";
  const out = ["SUBJECT of column " + k.id + ", " + what + ": " + s.subject + ".",
    "CONTEXT ONLY (background, never scored, never a fix item): " + s.context + ".",
    "Judge region: " + s.region_label + (s.rows ? " (the tab's own measurements look only there)" : "") + "."];
  if (role === "reviewer") out.push("- Base the critique, the stars and the fix list on the SUBJECT only: a difference in the context doesn't lower the score and never becomes a 'wrong' line, a Blocker or a fix; mention the context at most once, as background.");
  else out.push("- Work only on the SUBJECT. Keep the context as it is (don't revert it, don't polish it): a review line about the context is not a task.");
  return out.concat([""]);
}
// The reviewer's criteria: the class's, then for a multi-view asset each view's and the layout's (panel by panel, notes per view, one score).
function reviewCriteria(k) {
  const st = stagingOf(k); // v1.5.44: a staged asset is scored on its attribute only, with the focus that travels with its prompt
  if (st) { const v = stagingVars(k, st); return ["REVIEWER FOCUS: " + v.focus + "."].concat(st.T.review.map(x => rcFill(x, v)).filter(x => x.trim())); }
  const c = refClass(k), out = ((RCLS && RCLS.classes[c] || {}).review || []).slice();
  if (multiView(k)) { refViews(k).forEach(v => { if (v.review) out.push(v.label + ": " + v.review); }); out.push.apply(out, refLayout(k).review || []); }
  return out;
}
// v1.5.45: a staged asset's reviewer lines take its own comparison line ({compare}: how this effect is read against the blocks;
// Distance fog's is the template's old row-by-row line, word for word).
function stagingVars(k, st) { return Object.assign(stagedOwn(st), { focus: refFocus(k), attribute: st.attribute, compare: rcFill(st.own.compare || "", { attribute: st.attribute }) }); }
// The tree audit (2026-11-13; ref_classes.json staging "alone": a block inside a scene is shown alone in the frame): a staging's prompt
// and reviewer lines may take any plain-text field of the asset's own staged entry ({frame}, {exclude}), so each kind of block (a ground
// cover, a rock face, the sky) words its own framing in the catalogue. The grey-block staging's texts use none of them: unchanged.
function stagedOwn(st) { const o = {}; Object.keys(st.own || {}).forEach(f => { if (typeof st.own[f] === "string") o[f] = st.own[f]; }); return o; }
// Lines for the author's brief and the reviewer's brief.
function classBriefLines(k, role) {
  const c = refClass(k); if (!RCLS) return [];
  const C = RCLS.classes[c], F = classFraming(k), st = stagingOf(k);
  const out = [st ? "REFERENCE CLASS: " + c + ", " + (st.T.head || "ATTRIBUTE ON NEUTRAL STAGING") + " (" + st.T.label + "). " + st.T.reference : "REFERENCE CLASS: " + c + " (" + C.label + "). " + C.reference];
  const why = refFlagWhy(k), mv = multiView(k);
  if (why === "style") out.push("The stored reference was made from " + styleName(k.style) + "'s earlier style picture (flagged \"needs new reference\"; the new one applies from the next round): judge and work toward the style picture you are given now, not the old picture's look.");
  else if (why === "staging") out.push("The stored reference was made before " + k.n + " moved to " + ((st && st.T.short) || "neutral staging") + " (it shows scenery; flagged \"needs new reference\"; the new picture applies from the next round): judge and work toward the staging below, not the old picture's scenery.");
  else if (why === "studio") out.push("The stored reference was made as a studio object, which this asset is not (flagged \"needs new reference\"): judge and work toward the class's target below, not the studio picture.");
  else if (why) out.push("The stored reference " + (why === "studio+views" ? "was made as a studio object and " : "") + "shows only one view, and this asset needs one picture with every view below (flagged \"needs new reference\"; the owner makes the new one): judge and work toward the views below, not the old picture.");
  if (mv) {
    out.push("VIEWS: ONE reference picture, " + refLayout(k).label + ", every panel the same " + k.n.toLowerCase() + " in the same light (" + (F.time || "daylight") + "):");
    viewLines(k).forEach(x => out.push("- " + x));
  } else if (c === "scene" || st) out.push("Camera: a standing player's eye height (1.7 m), " + (st ? F.camera.aim || "level" : sceneAim(k, F)) + ", " + F.camera.fov + " degree horizontal field of view, horizon " + F.camera.horizon + ". Show: " + F.show + ". " + (F.time || ""));
  if (c === "behaviour") {
    out.push("Test scene (" + F.test_scene + "): " + F.scene + ". Four frames 0.5 s apart from one fixed camera, in one 2x2 sheet. " + F.cues + ".");
    out.push("Behaviour spec (measure each from the engine's live params or telemetry):"); F.spec.forEach(s => out.push("- " + specLine(s)));
  }
  if (role === "author") {
    if (st) out.push(st.own.author || st.T.author, "Work only on the " + st.attribute + " (" + refFocus(k) + "); the reviewer scores nothing else.");
    else if (mv) out.push("Capture: " + (refLayout(k).author || "") + " Give the scene one view param value per panel (view 0 the left panel's camera, view 1 the right panel's), framed and lit like the reference's panels; close-ups from view 2 up. The reviewer compares panel by panel and gives one score.");
    else if (c === "scene") out.push("Capture the round from the game's own camera at that height, field of view and horizon (never an orbit or studio view); the reviewer judges it from the game camera.");
    if (c === "behaviour") out.push("Capture the same test scene as one 2x2 sheet of four frames 0.5 s apart, and post every spec line's value in submit_round as measured: [{ id, value }] (the ids above). A round with no measured values scores at most 2.");
  } else reviewCriteria(k).forEach(x => out.push("- " + x));
  return out;
}
// The reference box's extra lines: the class, the flag, and for a behaviour asset the test scene and its spec with the last measured values.
function classBox(k) {
  const c = refClass(k); if (!RCLS || (c === "object" && !refFlag(k) && !stagingOf(k))) return "";
  const mv = multiView(k), why = refFlagWhy(k);
  let h = mv ? '<div class="small refclass">Reference: ' + esc(refViews(k).length === 2 ? "two views in one picture" : refViews(k).length + " views in one picture") + " (" + esc(refLayout(k).label || "") + ")</div>" +
      '<ol class="small refviews">' + refViews(k).map((v, i, a) => '<li data-view="' + esc(v.id) + '"><b>' + esc(v.label) + "</b>" + (a.length === 2 ? " · " + (i ? "right" : "left") : "") + ": " + esc(v.short + (v.horizon ? ", horizon " + v.horizon : "")) + "</li>").join("") + "</ol>"
    : '<div class="small refclass">Reference: ' + esc(stagingOf(k) ? stagingOf(k).T.box || "air effect on grey staging" : RC_NAMES[c] || c) + (c === "scene" || stagingOf(k) ? " (eye height, " + classFraming(k).camera.fov + "° view)" : "") + "</div>";
  if (stagingOf(k)) h += '<div class="small reffocus"><b>Reviewer focus:</b> ' + esc(refFocus(k)) + "</div>"; // v1.5.44
  if (why === "style") h += '<div class="small refflag" title="Kept as it is, with its rounds and scores. Make new reference makes a new one from the style picture now and keeps this one as a backup. Nothing is paused or restarted."><b>Needs new reference:</b> this one was made from ' + esc(styleName(k.style)) + "'s earlier style picture." + (typeof lockedHashOf === "function" && lockedHashOf(k) ? " Evani.app's locked reference for it is renewed only by the owner there: waiting on his approval." : "") + "</div>";
  else if (why === "staging") h += '<div class="small refflag" title="Kept as it is, with its rounds and scores. Make new reference makes the grey-staging picture and keeps this one as a backup. The column is not paused."><b>Needs new reference:</b> ' + esc(stagingOf(k) && stagingOf(k).T.flag ? rcFill(stagingOf(k).T.flag, { name: k.n }) : "this one shows scenery; " + k.n + " is judged alone on plain grey blocks.") + "</div>";
  else if (why === "studio") h += '<div class="small refflag" title="Kept as it is. Make new reference makes the right kind of picture and keeps this one as a backup."><b>Needs new reference:</b> this one was made as a studio object; ' + esc(k.n) + " is judged " + (c === "scene" ? "from the player's camera." : "by its effect on a test scene.") + (typeof refHoldOf === "function" && refHoldOf(k) ? " Paused until the new one is saved." : "") + "</div>";
  else if (why) h += '<div class="small refflag" title="Kept as it is, with its rounds and scores. Make new reference makes one picture with both views and keeps this one as a backup."><b>Needs new reference:</b> this one ' + (why === "studio+views" ? "was made as a studio object and shows one view" : "shows one view") + "; " + esc(k.n) + " needs one picture with both views of the same " + esc(k.n.toLowerCase().replace(/s$/, "")) + "." + (typeof refHoldOf === "function" && refHoldOf(k) ? " Paused until the new one is saved." : "") + "</div>";
  if (c === "behaviour") {
    const F = classFraming(k), last = (k.rounds || []).slice().reverse().find(r => r.measured && r.measured.length), ch = specChecks(k, last);
    h += '<div class="small spec"><b>Test scene:</b> ' + esc(F.scene) + '<ul class="specl">' + ch.map(x => "<li" + (x.pass === true ? ' class="ok"' : x.pass === false ? ' class="bad"' : "") + ">" + esc(x.what) + ": " + esc(x.range[0] + "–" + x.range[1] + (x.unit ? " " + x.unit : "")) + (x.value != null ? " · " + esc(x.value + (x.unit ? " " + x.unit : "")) + (x.pass ? " ✓" : " ✗") : "") + "</li>").join("") + "</ul></div>";
  }
  return h;
}
/* The hold (VIEW only, from the clock): a live column in a held category (sky) whose reference is flagged is paused ONCE per reference
   through stopColumn (rounds kept; a round its author posts meanwhile is kept and goes to the reviewer on resume). When the stored
   reference changes and is no longer flagged, a column the hold paused carries on through begin() (Go's resume path). Go and Go all don't
   start a held column while its reference is flagged (begin() asks holdBlocks); the owner's Make new reference is the way on. */
let holdBusy = false, holdAt = 0;
/* v1.5.6: the hold is also kept in the page's own loop record (LOOP.refHolds, written only by the visible tab), because a column field can be
   lost when another copy saves the board at the same moment (2026-11-06: column 11's hold went that way and it never resumed). A hold lost
   before 1.5.6 is found again from the page's log ("Paused for a new reference" with no "pause is over" after it). */
function refHoldOf(k) {
  if (k.refHold) return k.refHold;
  const H = (LOOP && LOOP.refHolds) || {}; if (H[k.id]) return H[k.id];
  const log = (LOOP && LOOP.alog) || []; // newest first
  for (const e of log) {
    if (e.col !== k.id) continue;
    if (/the pause is over/.test(e.text || "")) return null;
    const m = /^Paused for a new reference: the stored one (([^)]+))/.exec(e.text || "");
    if (m) return { at: e.at, path: m[1], live: true, from_log: true };
  }
  return null;
}
function setHold(k, h) { if (!LOOP) return; const H = LOOP.refHolds || (LOOP.refHolds = {}); if (h) H[k.id] = h; else delete H[k.id]; } // saved with the loop by the next saveLoop (stopColumn's, the resume's)
async function classHolds(force) {
  if (!VIEW || !RCLS || holdBusy || (typeof agentsOn === "function" && !agentsOn())) return;
  const now = Date.now(); if (!force && now - holdAt < 10000) return;
  holdAt = now; holdBusy = true;
  try {
    for (const k0 of S.cols.slice()) {
      let k = colById(k0.id); if (!k || k.mode !== "live" || !holdCat(k)) continue;
      const R = storedRef(k), flagged = refFlag(k, R);
      if (flagged && refFlagWhy(k, R) !== "staging" && refFlagWhy(k, R) !== "style" && (k.st === "running" || k.st === "queued")) { // v1.5.44: a staging flag never pauses
        k.refHold = { at: now, path: R.path, live: true }; setHold(k, k.refHold); // the page's record first: stopColumn saves the loop
        await stopColumn(k, "stopped");
        k = colById(k.id) || k;
        k.refHold = k.refHold || { at: now, path: R.path, live: true };
        setHold(k, k.refHold);
        k.stepNote = "Paused: waiting for its new player-camera reference";
        k.refNote = "Every round is kept. It carries on by itself once its new reference is saved (Make new reference).";
        if (typeof alog === "function") alog(k.id, "author", "Paused for a new reference: the stored one (" + R.path + ") was made as a studio object, and " + k.n + " is a " + refClass(k) + " asset. Its rounds are kept; it carries on once the new reference is saved.");
        await save(); paint(k);
      } else if (refHoldOf(k) && !flagged && R && R.path !== refHoldOf(k).path) {
        const live = refHoldOf(k).live; k.refHold = null; setHold(k, null); k.stepNote = "";
        k.refNote = "New reference saved: " + R.path + ". The old one is kept as a backup." + (live ? " The column carries on." : "");
        if (typeof alog === "function") alog(k.id, "author", "New reference saved (" + R.path + "): the pause is over" + (live ? ", the column carries on from its last finished round." : "."));
        await save();
        if (live && k.st !== "running" && k.st !== "queued") { k.refResume = true; begin(k); delete k.refResume; } // the hold's own resume (also while Stop all after this round is on: a column between rounds does one more)
        if (typeof saveLoop === "function") saveLoop();
        paint(k);
      }
    }
  } finally { holdBusy = false; }
}
/* new_reference (agent action): replaces ONLY a flagged reference ("needs new reference") of a column that is not running, through the
   same store as the owner's Make new reference (the old picture goes to backups first). It stores the picture the caller made with
   generate_image from the class's prompt (path); the owner's Make new reference is the way the tab makes one itself. A two-view item (v1.5.11) takes it the same way: the two-panel
   prompt, and the views stored with the picture, so only a two-view picture clears the flag. A good reference is never replaced by an agent: the owner's Make new reference stays the only way for those. */
async function newReferenceAction(a, k) {
  if (!refFlag(k)) throw new Error("Column " + k.id + " (" + k.n + " · " + styleName(k.style) + ") has no flagged reference: an action never replaces a good one (the owner's Make new reference does).");
  if (k.st === "running" || k.st === "queued" || (typeof colBusy === "function" && colBusy(k))) throw new Error("Column " + k.id + " is running: it pauses by itself when its category is held, or the owner stops it first.");
  const prompt = refPrompt(k), mv = multiView(k); // a multi-view asset's prompt is the layout's (two panels side by side), as for the owner's button
  // v1.5.5: always a picture the caller made (an action has 30 s; a picture takes longer, so the tab can't make it inside one)
  if (!a.path) throw new Error("Give path: make the picture first with generate_image from this prompt, then call new_reference with its path. Prompt: " + prompt);
  const given = a.prompt ? String(a.prompt).slice(0, 1500) : prompt, marker = mv ? refLayout(k).marker : "";
  // v1.5.11: a two-view item takes a new reference like any other, but only a two-view picture clears the flag: its prompt must be the layout's
  const st = stagingOf(k); // v1.5.44: only a staged picture clears a staging flag (an object-class staged asset too)
  if (st && !given.includes(st.T.marker)) throw new Error("Column " + k.id + " (" + k.n + ") needs its picture on neutral staging (" + st.T.marker + "): the prompt you gave is not the staging one, so the flag would stay. Make the picture from this prompt: " + prompt);
  if (mv && marker && !given.includes(marker)) throw new Error("Column " + k.id + " (" + k.n + ") needs ONE picture with " + refViews(k).length + " views (" + marker + "): the prompt you gave is not the two-panel one, so the flag would stay. Make the picture from this prompt: " + prompt);
  const path = String(a.path).slice(0, 300), info = assetInfo(k), was = refFor(k), now = Date.now();
  const base = { path, source_path: path, source_model: String(a.generator || GENERATOR).slice(0, 80), generator: String(a.generator || GENERATOR).slice(0, 80), prompt: given, at: now, created_at: new Date(now).toISOString(), stored_by: "tab", column: k.id };
  if (mv) base.views = refViews(k).map(v => v.id); // the picture says which views it holds, as the owner's Make new reference stores it
  const si = typeof styInfo === "function" ? styInfo(k) : null; // v1.5.208: the style picture current when it was stored (clears a "style" flag)
  if (si && si.state === "ok" && si.sha256) base.style_at_store = { id: String(si.id), sha256: String(si.sha256) };
  let f = {}; try { f = await picFacts(path); } catch (e) { throw new Error("The picture " + path + " can't be read: " + ((e && e.message) || e)); }
  if (mv && f.width && f.height && f.width < f.height) throw new Error("The picture " + path + " is " + f.width + "×" + f.height + ", taller than wide: " + k.n + " needs two panels side by side in one wide picture. Nothing was changed.");
  const res = await storeRef(info, Object.assign(base, f), { replace: true, was: was ? { path: was.path, source_model: was.source_model || was.generator || "", stored_by: was.bundled ? "bundled" : was.stored_by || "" } : null });
  copyRefs().catch(() => {});
  const ref = res.stored || res.kept;
  return { ok: true, column: k.id, path: ref && ref.path, made_by: "caller", prompt: base.prompt, kept_backup: true };
}
