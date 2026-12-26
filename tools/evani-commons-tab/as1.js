"use strict";
/* Evani.commons (part 1 of 4; the four files share one scope): improve Evani.Dev procedural and material library assets in rounds.
   Live mode: the tab is the job board. Worker and reviewer agents read "jobs" / "review_queue" and report back
   with the actions set_reference, submit_round and submit_review (custom_tab_read / custom_tab_call, tab id asset-studio).
   Go adds a real Next step for the worker (next_steps_update). */
const TAB = "asset-studio";
let D = window.ASDATA || { procedural: [], materials: [], looks: [], refs: {} }; // the baked snapshot; the live catalog replaces it when the tab can read project files
/* Worker types the tab may start (the manifest's abilities.agents.workers): roster name and label. */
const WORKERS = [["opus-xhigh", "Opus 5.5 xhigh"], ["opus-high", "Opus 5.5 high"], ["opus-medium", "Opus 5.5 medium"], ["sonnet-high", "Sonnet 5.5 high"]];
const AGENTS = WORKERS.map(w => w[0]);
const WORKER_LABEL = Object.fromEntries(WORKERS);
const ROSTER_OF = Object.fromEntries(WORKERS.map(w => [w[1], w[0]]));
const asWorker = v => AGENTS.includes(v) ? v : ROSTER_OF[v] || fuzzyWorker(v); // old saved labels become roster names
function fuzzyWorker(v) { const s = String(v || "").toLowerCase().replace(/[d.]+/g, " ").replace(/[^a-z]+/g, " ").trim().replace(/ /g, "-"); return AGENTS.includes(s) ? s : null; } // "Opus 5.5 xhigh" and "opus-5.5-xhigh" are opus-xhigh (v1.3.1: a model written another way is no longer dropped to "default")
const workerLabel = v => WORKER_LABEL[v] || (typeof authorLabel === "function" && authorLabel(v)) || String(v || "");
/* v1.5.36: the author of a column may be any model switched on in Settings (models.js, as3.js authorList), not only the four above. A saved pick the
   list doesn't have right now (Settings switched it off) is kept as saved, so it comes back when Settings does; asAuthor only refuses what is no pick at all.
   The reviewer pickers keep asWorker and their own list. */
const asAuthor = v => asWorker(v) || (MODELS.isWellFormed(v) ? String(v) : null);
// v1.5.0: the account names a bridge without the accounts ability falls back to come from this install's local.js (none in the shipped tab).
const ACCOUNTS = (typeof LOCAL === "object" && LOCAL && LOCAL.accounts && typeof LOCAL.accounts === "object") ? LOCAL.accounts : {};
const GENERATOR = "OpenAI (ChatGPT image)";
const PERSONA = "Professional material and 3D artist";
/* v1.3.1: the art style is the first pick of a column. 1.5.175 (the owner, 2026-11-28: "the master list is https://evani.app/styles make sure all
   locations match"): the pick list is the Styles page's own list, EVANI_STYLES (evani-styles.js, generated from Evani.App's one style registry), its
   names in its order, Cinematic Realism last as on the page. A style's id is the key blocks are stored under ("toon", "pixelhd", "photoreal"): never
   rewritten; an old key or name shows under its Styles page name (styleName). */
const styleId = short => String(short).toLowerCase().replace(/[^a-z0-9]+/g, "");
/* v1.3.7: Photoreal and Realism are ONE style here (decision in DECISIONS.md, 2026-11-06). The library's style strip calls its WK24 "Cinematic Realism"
   "Realism"; every procedural column, reference picture and score so far was made under "photoreal" for that same style. The canonical id is "photoreal".
   The others are deprecated aliases, still understood everywhere (saved columns, reference stores, action arguments) and shown as Photoreal.
   Only tags are renamed, never scores or round history. Keys are the style id without spaces or dashes (see styleId). */
const STYLE_ALIAS = { photoreal: "photoreal", realism: "photoreal", realistic: "photoreal", cinematicrealism: "photoreal", wk24: "photoreal" };
const canonStyle = id => STYLE_ALIAS[styleId(id == null ? "" : id)] || id;
const PHOTOREAL_HINT = "Cinematic Realism (once called Photoreal or Realism): film-like light, rich detail and natural colour, like a real photograph.";
let STYLES = [], STYLE_NAME = {}; // STYLES: [id, name] for the pick list; STYLE_NAME: every id this tab has ever known -> its name
const SEEDS = [["Procedure", "geometry", "Cone"], ["Procedure", "geometry", "Icosphere"], ["Procedure", "geometry", "UV sphere"], ["Procedure", "terrain", "Rolling hills"], ["Procedure", "geometry", "Bevelled box"], ["Material", "buildings", "Cobblestones"]];

/* ---------- catalog helpers ---------- */
const slug = s => String(s).toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "");
const pretty = s => { const t = String(s).replace(/_/g, " "); return t.charAt(0).toUpperCase() + t.slice(1); };
let PROC = [], MAT = [], CAT_GEN = 0; // CAT_GEN: bumped when the catalog changes, so a column redraw knows its drop-downs are stale
function applyCatalog() {
  CAT_GEN++;
  PROC = D.procedural.map(c => ({ id: c[0], name: c[1], items: c[2] ? c[2].split("|") : [] }));
  MAT = D.materials.map(c => ({ id: c[0], name: pretty(c[0]), subs: c[1].map(s => ({ id: s[0], name: pretty(s[0]), items: s[1].split("|") })) }));
  STYLES = EVANI_STYLES.styles.map(s => [s.key, s.name]); // 1.5.175: the Styles page's names in its order (D.styles, the engine's short names, is no longer the list)
  STYLE_NAME = Object.fromEntries(D.looks.map(l => [l[0], l[1] + " (" + l[2] + ")"]).concat(STYLES)); // an engine look the registry doesn't know keeps its own name
  EVANI_STYLES.styles.forEach(s => [s.id].concat(s.aliases).forEach(a => { STYLE_NAME[a] = s.name; STYLE_NAME[styleId(a)] = s.name; })); // every old key or name shows under its Styles page name (folds included)
  Object.keys(STYLE_ALIAS).forEach(a => { STYLE_NAME[a] = STYLE_NAME[STYLE_ALIAS[a]]; }); // an old tag shows under the kept name
  STYLE_NAME.code = "Code (no art style)"; // v1.5.95: a mechanic's "style" (mechanics.js): a code item has no art style, and it is never on the pick list
}
applyCatalog();
function catsOf(t) { if (t === "Mine") return typeof mineCats === "function" ? mineCats() : []; if (t === "Mix") return typeof mixCats === "function" ? mixCats() : []; if (t === "Mechanic") return typeof mechCats === "function" ? mechCats() : []; // v1.5.71: mixes (blocks.js); v1.5.95: mechanics (mechanics.js)
  return t === "Procedure" ? PROC.map(c => [c.id, c.name]) : MAT.map(c => [c.id, c.name]); }
function catOf(t, c) { if (t === "Mine") return typeof mineCat === "function" ? mineCat(c) : null; if (t === "Mix") return typeof mixCat === "function" ? mixCat(c) : null; if (t === "Mechanic") return typeof mechCat === "function" ? mechCat(c) : null; return (t === "Procedure" ? PROC : MAT).find(x => x.id === c); }
function thirdOf(t, c) {
  const C = catOf(t, c); if (!C) return [];
  if (t !== "Material") return [{ g: null, items: C.items }]; // Procedure, Mine (My items, mine.js) and Mix (blocks.js)
  return C.subs.map(s => ({ g: s.name, sub: s.id, items: s.items }));
}
function subOf(k) { if (k.t !== "Material") return null; const C = catOf(k.t, k.c); if (!C) return null; const s = C.subs.find(s => s.items.includes(k.n)); return s ? s.id : null; }
function assetKey(k) { if (k.t === "Mine") return "mine:" + (typeof mineIdOf === "function" ? mineIdOf(k) : slug(k.n)); if (k.t === "Mix") return (typeof mixIdOf === "function" && mixIdOf(k)) || "planned:" + slug(k.n); /* a mix: its block id (v1.5.71) */ if (k.t === "Mechanic") return "mechanic:" + ((typeof mechIdOf === "function" && mechIdOf(k)) || slug(k.n)); /* v1.5.95 */ return k.t === "Procedure" ? k.c + "-" + slug(k.n) : "material." + k.c + "." + (subOf(k) || "") + "." + slug(k.n); }
function catName(k) { const C = catOf(k.t, k.c); return C ? C.name : k.c; }
function styleName(id) { const s = evaniStyleOf(id); return s ? s.name : STYLE_NAME[canonStyle(id)] || STYLE_NAME[id] || id; }
// The word a generated reference prompt uses for the style (1.5.175: its old short name, so those prompts read exactly as before).
const stylePromptWord = id => evaniPromptWord(canonStyle(id));
function validAsset(t, c, n) { return thirdOf(t, c).some(g => g.items.includes(n)); }
function findCat(t, c) { const L = catsOf(t); const hit = L.find(x => x[0] === c) || L.find(x => x[1].toLowerCase() === String(c).toLowerCase()); return hit ? hit[0] : null; }

/* ---------- state ---------- */
const $ = s => document.querySelector(s);
const esc = s => String(s == null ? "" : s).replace(/[&<>"']/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
const okPic = s => typeof s === "string" && /^data:image\/(png|jpeg|webp);base64,[A-Za-z0-9+/=]+$/.test(s) && s.length <= 160000;
function fresh() {
  return { v: 1, agentPinned: true, nextId: 1, cols: [], refs: {}, queue: [], feed: [], settings: { mode: "live", goal: 4.5, maxR: 6, speed: 1, hold: 60, atOnce: 3, defAgent: "opus-xhigh", revAcc: (typeof LOCAL === "object" && LOCAL && LOCAL.revAcc) || "", revAgent: (typeof LOCAL === "object" && LOCAL && LOCAL.revAgent) || "", lastRevAsk: 0 } };
}
function migrate(s) {
  s.settings.defAgent = asAuthor(s.settings.defAgent) || "opus-xhigh";
  // v1.3.1: the Demo mode is gone, the tab always runs real helpers. A column a demo run left behind (its rounds were simulated) starts clean.
  s.settings.mode = "live"; delete s.settings.modeChosen; delete s.settings.speed;
  s.cols.forEach(k => { if (k.mode !== "live") { k.st = "idle"; k.phase = ""; k.rounds = []; k.steps = []; k.final = null; k.lastScore = null; k.mode = "live"; } delete k.demoRef; delete k.timer; });
  Object.keys(s.refs || {}).forEach(x => { if (s.refs[x] && s.refs[x].demo) delete s.refs[x]; });
  s.cols.forEach(k => { if (k.agent !== "default") k.agent = asAuthor(k.agent) || "default"; });
  s.cols.forEach(k => { const g = ownGoal(k); if (g == null) delete k.goal; else k.goal = g; }); // a goal that is not 3 to 5 stars is dropped: the column follows the header
  // v1.3.7: Photoreal and Realism are one style: an old tag (realism, realistic ...) becomes photoreal. Tags only: rounds, scores and notes are not touched.
  s.cols.forEach(k => { k.style = canonStyle(k.style); });
  s.feed.forEach(f => { if (f && f.style) f.style = canonStyle(f.style); });
  Object.keys(s.refs || {}).forEach(key => { const i = key.lastIndexOf("|"), tag = key.slice(i + 1), c = canonStyle(tag), nk = key.slice(0, i + 1) + c; if (i >= 0 && c !== tag && !s.refs[nk]) { s.refs[nk] = s.refs[key]; delete s.refs[key]; } });
  // v1.3.1: a column that only said "default" keeps the worker that default meant (the owner's default worker today), by name, so changing the
  // default later, or a reload, never moves a running column to another model. Done once; the "Agent: default" pick stays for the owner to use.
  if (!s.agentPinned) { s.cols.forEach(k => { if (k.agent === "default") k.agent = s.settings.defAgent; }); s.agentPinned = true; }
  return s;
}
let S = fresh();
let REST = false, REST_DIRTY = false, SHOWN = true; // REST: the tab is not on screen (hidden, or another Evani.App tab is shown): no drawing, a slow clock
let VIEW = false; // true in the visible tab, false in the hidden action copy
/* v1.5.2: the board ("state") is saved so that a posted round is never lost. 2026-11-06 15:47 UTC the board, with every round's picture inside
   it, reached 261 905 characters; Evani.App takes at most 256 KB per value (-32602), so every post after that was refused while the action still
   answered "Posted" (columns 10, 11 and 12). Now:
   1. each round's picture is its own key, "pic.c<col>.r<n>", byte for byte as the author sent it (never resized); the board keeps its key (picKey);
   2. a board over STATE_ONE_BYTES is saved in parts ("state.p.<wv>.<i>", each well under the host's limit), then "state" as the pointer
      { v: 1, parts, ver, wv, bytes }; the parts it replaced are cleared after. A small board stays one "state" value, as before;
   3. every write reads the stored board first: when another copy (the page, Evani.App's background copy, an agent's action) saved since this copy
      last read it, its rounds, reviews, queue entries and columns are merged in (mergeFacts), never overwritten;
   4. a queue entry stays until its round is scored: a posted, unscored round of a column waiting for review always has one (healQueue);
   5. a write that still fails is an error for an agent's action (its author is told to post again), never "Posted". */
const STATE_ONE_BYTES = 200000, STATE_PART_CHARS = 60000;
let KEYS_WARN = 400; // v1.5.7: 80% of the host's maxKeys when it says (host.js)
let BOARD_WARN_BYTES = 4000000; // the note shows long before the storage fills (500 values of up to 256 KB each)
const PIC_KEY = (col, n) => "pic.c" + col + ".r" + n;
const PART_KEY = (ver, i) => "state.p." + ver + "." + i;
let RPICS = {}; // picKey -> the picture's data URL (this copy's cache)
const PIC_DIRTY = new Set();
let LAST_WV = null, BOARD_OK = false, BOARD_BYTES = 0, KEYS_N = 0, BOARD_WARN = "";
const byteLen = s => { try { return new TextEncoder().encode(s).length; } catch (e) { return s.length * 3; } };
const newWv = () => Date.now().toString(36) + Math.random().toString(36).slice(2, 7);
async function readBoardRaw() { // { s, ptr } | null when nothing is stored; throws when a board is stored but can't be read
  const E = window.evani;
  for (let t = 0; t < 4; t++) {
    const p = await E.storage.get("state");
    if (!p || p.v !== 1) return null;
    if (!(p.parts > 0)) return { s: p, ptr: null };
    let txt = "", ok = true;
    for (let i = 0; i < p.parts && ok; i++) { const x = await E.storage.get(PART_KEY(p.ver, i)); if (typeof x === "string") txt += x; else ok = false; }
    if (ok) { try { const s = JSON.parse(txt); s.wv = p.wv || s.wv; return { s, ptr: p }; } catch (e) { /* a part from a newer save: read again */ } }
    await pauseMs(150 * (t + 1));
  }
  throw new Error("the saved board could not be read (a newer save was being written); try again");
}
// A posted round that isn't scored yet keeps its place in the review queue (its column waits for the review).
function healQueue(s) {
  const seen = new Set(), out = [];
  // an entry leaves only when its round is scored or its column is gone (or it is a repeat); nothing else takes it out
  (s.queue || []).forEach(q => { const k = q && s.cols.find(c => c.id === q.col), r = k && k.rounds[q.round - 1], id = q && q.col + ":" + q.round; if (!k || (r && r.score != null) || seen.has(id)) return; seen.add(id); out.push(q); });
  s.cols.forEach(k => { const r = k.rounds[k.rounds.length - 1]; if (k.mode === "live" && k.st === "queued" && r && r.steps != null && r.score == null && !seen.has(k.id + ":" + r.n)) { seen.add(k.id + ":" + r.n); out.push({ col: k.id, round: r.n }); } });
  s.queue = out;
  return s;
}
/* v1.5.3: the journal. Evani.App's storage has no compare-and-swap, so a copy that read the board just before an agent's post can still save over
   it. Each post and review an agent's action records also goes into "journal" (only agents' actions write it; the newest JOURNAL_MAX entries),
   and every load replays what the board lacks, through the same acceptRound / acceptReview: a posted round is never lost, even then. */
const JOURNAL_MAX = 40;
let JOURNAL_ADD = []; // { t: "post" | "review", col, round } recorded by this action, written after the board
const colKeyOf = k => assetKey(k) + "|" + k.style;
async function writeJournal() {
  if (!JOURNAL_ADD.length) return true;
  const add = JOURNAL_ADD.map(x => { const k = colById(x.col), r = k && k.rounds[x.round - 1]; if (!r) return null;
    // v1.5.113: a review's entry keeps what the review was taken with: Evani.App's record of the helper that posted it and its model
    // (reviewerRec, reviewseen.js), the certified prompt it was scored with (promptRec), its categories (cat) and passes, and a post's its
    // categories setup, as a post already kept its authorRec (1.5.105). Without them a replayed review (column 85, 2026-11-22) came back
    // with no categories and "reviewed by a helper the tab didn't start", so no trusted reviewer counted it anywhere.
    const data = x.t === "post" ? { steps: r.steps, picKey: r.picKey || null, capture: r.capture || "", worker: r.worker || "", postedAt: r.postedAt, ...(r.authorRec ? { authorRec: r.authorRec } : {}), ...(r.cat ? { cat: r.cat } : {}) }
      : { score: r.score, wrong: r.wrong || [], fixes: r.fixes || [], summary: r.summary || "", model: r.reviewer && r.reviewer.model, account: r.reviewer && r.reviewer.account, reviewedAt: r.reviewedAt, ...(r.reviewerId ? { reviewerId: r.reviewerId } : {}),
        ...(r.reviewerRec ? { reviewerRec: r.reviewerRec } : {}), ...(r.promptRec ? { promptRec: r.promptRec } : {}), ...(r.reviewer && r.reviewer.typed ? { typed: r.reviewer.typed } : {}), ...(r.cat ? { cat: r.cat } : {}), ...(Array.isArray(r.passes) && r.passes.length ? { passes: r.passes } : {}) };
    return { t: x.t, col: x.col, round: x.round, key: colKeyOf(k), at: Date.now(), data }; }).filter(Boolean);
  let j = null; try { j = await window.evani.storage.get("journal"); } catch (e) { j = null; }
  const ok = await setTry("journal", { v: 1, items: ((j && Array.isArray(j.items)) ? j.items : []).concat(add).slice(-JOURNAL_MAX) });
  if (ok) JOURNAL_ADD = [];
  return ok;
}
function replayJournal(s, j) {
  if (!s || !j || !Array.isArray(j.items)) return 0;
  const keep = S; S = s; let n = 0;
  try {
    for (const e of j.items) {
      const k = e && S.cols.find(c => c.id === e.col); if (!k || !e.data || e.key !== colKeyOf(k)) continue;
      const r = k.rounds[e.round - 1]; if (!r || cur(k) !== r) continue;
      if (r.openedAt ? e.at < r.openedAt : Date.now() - e.at > 6 * 3600e3) continue; // never into a round opened after it (a column started again)
      if (e.t === "post" && r.steps == null && r.score == null && k.st === "running" && k.phase === "work") {
        acceptRound(k, { steps: e.data.steps, pic: null, capture: e.data.capture, worker: e.data.worker, ...(e.data.authorRec ? { authorRec: e.data.authorRec } : {}) });
        if (e.data.picKey) r.picKey = e.data.picKey; if (e.data.postedAt) r.postedAt = e.data.postedAt; if (e.data.cat && typeof e.data.cat === "object" && !r.cat) r.cat = e.data.cat; n++;
      } else if (e.t === "review" && r.steps != null && r.score == null && k.st === "queued") {
        jrRestoreCats(r, e.data); // before acceptReview, as the live path fills them (categories.js catTake): its stop rule reads the review's total
        acceptReview(k, { score: e.data.score, wrong: e.data.wrong && e.data.wrong.length ? e.data.wrong : ["(see the review)"], fixes: e.data.fixes, summary: e.data.summary, model: e.data.model || "", account: e.data.account || "", exact: true });
        if (e.data.reviewedAt) r.reviewedAt = e.data.reviewedAt; if (typeof e.data.reviewerId === "string" && e.data.reviewerId) r.reviewerId = e.data.reviewerId;
        jrRestoreReview(r, e.data); n++;
      }
    }
  } finally { S = keep; }
  return n;
}
/* v1.5.113: what a replayed review was taken with (writeJournal): the reviewer record replaces the one the replaying copy's acceptReview
   wrappers wrote from their own idea of the column's reviewer (trustsend.js trRecordReviewer: often none, "a helper the tab didn't start");
   an entry from before 1.5.113 has none, and its round then stays as uncertified as before (never trusted on the typed name). */
function jrRestoreReview(r, d) {
  if (!r || !d) return;
  const rec = d.reviewerRec && typeof trClean === "function" ? trClean(d.reviewerRec) : null;
  if (rec) r.reviewerRec = rec;
  if (d.promptRec && typeof d.promptRec === "object") r.promptRec = d.promptRec;
  if (typeof d.typed === "string" && d.typed && r.reviewer) r.reviewer.typed = d.typed.slice(0, 60);
}
// A replayed review's categories and passes, put back BEFORE acceptReview runs: the live path fills r.cat (its total, became) and r.passes
// first (categories.js catTake, then as4.js acceptReview), and the stop rule (stopRule catGoalMet, catStops) reads them, so a replayed
// categories review ends or carries on its column exactly as the copy that took it did.
function jrRestoreCats(r, d) {
  if (!r || !d) return;
  if (d.cat && typeof d.cat === "object") r.cat = d.cat;
  if (Array.isArray(d.passes) && d.passes.length) r.passes = d.passes;
}
async function load() {
  let got = null;
  try { got = await readBoardRaw(); } catch (e) { BOARD_OK = false; throw e; }
  const s = got && got.s;
  if (!s || s.v !== 1) { BOARD_OK = true; return null; }
  const f = fresh(); s.settings = Object.assign(f.settings, s.settings || {});
  ["cols", "queue", "feed"].forEach(k => { if (!Array.isArray(s[k])) s[k] = []; });
  if (!s.refs || typeof s.refs !== "object") s.refs = {};
  LAST_WV = s.wv || null; BOARD_OK = true;
  migrate(s);
  let j = null; try { j = await window.evani.storage.get("journal"); } catch (e) { j = null; }
  if (replayJournal(s, j)) LAST_WV = "journal"; // what it restored is saved by this copy's next write (merged, never over another copy's)
  return healQueue(s);
}
// The facts another copy saved since this one last read the board: rounds posted or scored, rounds opened, columns added, queue entries, the feed.
const ROUND_POST = ["steps", "pic", "picKey", "capture", "worker", "authorRec", "postedAt", "measured", "strat", "variants", "commit", "close", "cost", "cat"];
const ROUND_REVIEW = ["score", "wrong", "fixes", "summary", "reviewer", "reviewedAt", "reviewerId", "avg", "win", "passes", "capture", "commit", "cost", "cat"];
// v1.5.113: the records that belong to a review (trustsend.js, reviewseen.js, promptlock.js): they travel with it, and a review taken from
// another copy never keeps this copy's records of an older one. Before, a copy that merged another's review kept no reviewer record.
// reviewerId too: a newer review that names no reviewer helper never inherits the older review's (trustsend.js trReviewerOf would
// otherwise read its typed name as that helper's recorded model, "reviewer-thread").
const REVIEW_RECS = ["reviewerRec", "promptRec", "reviewerId"];
function colProg(k) { const r = k.rounds[k.rounds.length - 1]; return k.rounds.length * 4 + (r && r.steps != null ? 1 : 0) + (r && r.score != null ? 2 : 0); }
function mergeFacts(st) {
  if (!st || !Array.isArray(st.cols)) return 0;
  let n = 0;
  const removed = typeof mergeRemoved === "function" ? mergeRemoved(st) : new Set([].concat(S.removed || [], st.removed || [])); // v1.5.30: a column restored after its removal stays (restore.js)
  if (removed.size || (S.removed || []).length) S.removed = Array.from(removed).slice(-200);
  st.cols.forEach(sc => {
    if (!sc || removed.has(sc.id) || !Array.isArray(sc.rounds)) return;
    const k = colById(sc.id);
    if (!k) { S.cols.push(sc); n++; return; }
    const before = colProg(k), theirs = colProg(sc);
    sc.rounds.forEach((sr, i) => {
      if (!sr) return; const lr = k.rounds[i];
      if (!lr) { k.rounds[i] = sr; n++; return; }
      if (lr.n !== sr.n) return;
      if (sr.steps != null && (lr.steps == null || (+sr.postedAt || 0) > (+lr.postedAt || 0))) { ROUND_POST.forEach(f => { if (sr[f] !== undefined) lr[f] = sr[f]; }); n++; }
      if (sr.score != null && (lr.score == null || (+sr.reviewedAt || 0) > (+lr.reviewedAt || 0))) { ROUND_REVIEW.forEach(f => { if (sr[f] !== undefined) lr[f] = sr[f]; }); REVIEW_RECS.forEach(f => { if (sr[f] !== undefined) lr[f] = sr[f]; else delete lr[f]; }); n++; }
      if (lr.score == null && Array.isArray(sr.passes) && sr.passes.length > (Array.isArray(lr.passes) ? lr.passes.length : 0)) { lr.passes = sr.passes; n++; } // v1.5.27: a review pass recorded by another copy (plateau.js)
      if (sr.metrics && !lr.metrics) { lr.metrics = sr.metrics; n++; } if (sr.metricsErr && !lr.metrics && !lr.metricsErr) lr.metricsErr = sr.metricsErr;
    });
    if (sc.loop && (!k.loop || (+sc.loop.at || 0) > (+k.loop.at || 0) || (sc.loop.done && !k.loop.done))) { k.loop = sc.loop; n++; } // v1.5.27: the column's loop strategy and trial (plateau.js)
    if (sc.noise && (!k.noise || (+sc.noise.at || 0) > (+k.noise.at || 0) || ((+sc.noise.at || 0) === (+k.noise.at || 0) && (sc.noise.got || []).length > (k.noise.got || []).length))) { k.noise = sc.noise; n++; }
    if (theirs > before) { ["st", "phase", "final", "lastScore", "steps", "stepNote", "stopWhy", "stopKind", "plateauFrom"].forEach(f => { if (f in sc) k[f] = sc[f]; }); n++; }
    else if (!VIEW && theirs === before) { Object.keys(sc).forEach(f => { if (f !== "rounds" && f !== "timer") k[f] = sc[f]; }); } // v1.5.3: an agent's copy takes the page's other changes (notes, goals) for a column it did not move on
  });
  if (!VIEW && st.settings) S.settings = Object.assign({}, S.settings, st.settings); // the page owns the settings
  S.queue = [].concat(st.queue || [], (S.queue || []).filter(q => { const k = colById(q.col); return k && k.st === "queued"; })); // this copy's own entries only while their column still waits for review
  healQueue(S);
  const fk = f => f && f.col + ":" + f.round + ":" + f.score, have = new Set((S.feed || []).map(fk)), add = (st.feed || []).filter(f => f && !have.has(fk(f)));
  if (add.length) { S.feed = add.concat(S.feed || []).slice(0, 200); n++; }
  S.nextId = Math.max(+S.nextId || 1, +st.nextId || 1);
  S.refs = Object.assign({}, st.refs || {}, S.refs || {});
  return n;
}
// Round pictures leave the board for their own keys (once each); the board keeps the key.
function stashPics() {
  S.cols.forEach(k => (k.rounds || []).forEach(r => {
    if (!r || typeof r.pic !== "string") return;
    if (okPic(r.pic)) { const key = PIC_KEY(k.id, r.n); RPICS[key] = r.pic; r.picKey = key; PIC_DIRTY.add(key); }
    r.pic = null;
  }));
}
const roundPicUrl = r => r && (okPic(r.pic) ? r.pic : r.picKey && okPic(RPICS[r.picKey]) ? RPICS[r.picKey] : null);
let picLoading = null; const PIC_TRIED = {};
/* v1.5.18: a picture kept in storage that cannot be read yet (a refused call, a key not written yet) is tried again 4 times (about 0.5, 1, 2 and 4 s;
   Evani.App's retryAfterMs when longer); each try ends in a redraw. After the last one picStoreFailed() is true ("Couldn't load" and Retry). */
const PIC_FAIL = {}; // picKey -> { n: failed tries, next: earliest next try, failed }
const picStoreFailed = key => !!(PIC_FAIL[key] && PIC_FAIL[key].failed);
function picStoreRetry(key) { delete PIC_FAIL[key]; delete PIC_TRIED[key]; loadPics(); }
async function loadPics() { // the page: fetch the pictures its rounds point at, one at a time, then redraw
  if (!VIEW || picLoading) return picLoading;
  picLoading = (async () => {
    let got = 0, changed = false;
    for (const k of S.cols) for (const r of k.rounds || []) {
      if (!r || !r.picKey || RPICS[r.picKey]) continue;
      const key = r.picKey, f = PIC_FAIL[key];
      if (f && (f.failed || Date.now() < f.next)) continue;
      let why = null;
      try { const v = await window.evani.storage.get(key); if (okPic(v)) { RPICS[key] = v; delete PIC_FAIL[key]; got++; continue; } why = { message: "nothing stored yet" }; } catch (e) { why = e || {}; }
      const g = PIC_FAIL[key] || (PIC_FAIL[key] = { n: 0, next: 0, failed: false }), BO = [500, 1000, 2000, 4000];
      g.n++; changed = true;
      if (g.n > BO.length) g.failed = true;
      else { const ra = why.data && +why.data.retryAfterMs, d = Math.max(BO[g.n - 1], ra > 0 ? Math.min(ra, 30000) : 0); g.next = Date.now() + d; setTimeout(() => { loadPics(); }, d + 30); }
    }
    if ((got || changed) && typeof renderCols === "function") { try { S.cols.forEach(paint); if (typeof paintRev === "function") paintRev(); } catch (e) { /* drawn on the next pass */ } }
    if (got) try { document.dispatchEvent(new Event("aspics")); } catch (e) { /* v1.5.115: an open viewer (hd.js) takes the picture */ }
  })().finally(() => { picLoading = null; });
  return picLoading;
}
function boardWarn() {
  const t = BOARD_BYTES > BOARD_WARN_BYTES ? "The tab's saved board is large (" + Math.round(BOARD_BYTES / 1024) + " KB): remove finished columns you no longer need." : KEYS_N > KEYS_WARN ? "The tab's storage holds " + KEYS_N + " of Evani.App's " + (typeof KEYS_MAX === "number" ? KEYS_MAX : 500) + " entries: remove finished columns you no longer need." : "";
  if (t !== BOARD_WARN) { BOARD_WARN = t; if (t) { try { console.warn("[asset-studio] " + t); } catch (e) { /* fine */ } note(t); } }
}
/* v1.3.5: one writer per storage key. 2026-11-06 the 1.3.4 tab wrote "state" and "loop" every second, unchanged (a review waiting for a free
   place marked the loop changed on each clock pass), and Evani.App answered "Too many calls" (-32005), shown as "Could not save". Now: each write
   still goes at once, in order, and its caller waits for it as before (a reload never loses a write); a write identical to the last one stored
   makes no call; a write refused for too many calls (-32005, or busy -32009) is tried again with backoff (the host's retryAfterMs when given),
   and the writes after it wait their turn, so nothing is lost. The note shows only when a write still fails after SAVE_TRIES tries, and the next
   good write clears it. Same keys, same format. */
const SAVE_TRIES = 5, SAVE_BACKOFF = [1000, 2000, 4000, 8000, 16000];
let SAVE_NOTE = "";
const pauseMs = ms => new Promise(r => setTimeout(r, ms));
function makeWriter(key, snapFn, onFail, onOk) {
  let chain = Promise.resolve(), lastJson = null;
  return function write() {
    const snap = snapFn(), json = JSON.stringify(snap);
    chain = chain.then(async () => {
      if (json === lastJson) return true; // nothing changed since the last good write: no call
      for (let i = 0; ; i++) {
        try { await window.evani.storage.set(key, snap); lastJson = json; if (onOk) onOk(); return true; }
        catch (e) {
          const c = e && e.code, rate = c === -32005 || c === -32009;
          if (!rate || i + 1 >= SAVE_TRIES) { if (onFail) onFail(e); return false; }
          const d = e && e.data && +e.data.retryAfterMs > 0 ? +e.data.retryAfterMs : 0;
          await pauseMs(Math.max(d, SAVE_BACKOFF[Math.min(i, SAVE_BACKOFF.length - 1)]));
        }
      }
    });
    return chain;
  };
}
const saveNoteFail = e => { SAVE_NOTE = "Could not save: " + ((e && e.message) || e); note(SAVE_NOTE); };
const saveNoteOk = () => { if (SAVE_NOTE) { SAVE_NOTE = ""; note(""); } };
let localRev = 0;
let SAVE_ERR = null; // the last refused write (v1.5.2: an agent's action says it)
async function setTry(key, val) { // one value, retried like makeWriter: true when stored
  for (let i = 0; ; i++) {
    try { await window.evani.storage.set(key, val); return true; }
    catch (e) {
      const c = e && e.code, rate = c === -32005 || c === -32009;
      if (!rate || i + 1 >= SAVE_TRIES) { SAVE_ERR = e; return false; }
      const d = e && e.data && +e.data.retryAfterMs > 0 ? +e.data.retryAfterMs : 0;
      await pauseMs(Math.max(d, SAVE_BACKOFF[Math.min(i, SAVE_BACKOFF.length - 1)]));
    }
  }
}
const boardSnap = () => { const o = JSON.parse(JSON.stringify(S, (k, v) => k === "timer" || (k === "pic" && typeof v === "string") ? undefined : v)); delete o.wv; return o; };
let lastStateJson = null, stateChain = Promise.resolve();
async function writeBoard(depth) {
  stashPics();
  for (const key of Array.from(PIC_DIRTY)) { if (!(await setTry(key, RPICS[key]))) return false; PIC_DIRTY.delete(key); KEYS_N++; } // pictures first: the board never points at one that isn't stored
  let snap = boardSnap(), json = JSON.stringify(snap);
  if (json === lastStateJson) return true; // nothing changed since this copy's last good write: no call
  let got = null; try { got = await readBoardRaw(); } catch (e) { got = null; }
  const st = got && got.s, ptr = got && got.ptr;
  if (st && st.wv && st.wv !== LAST_WV) { // another copy saved since this one read the board: merge, never overwrite
    const n = mergeFacts(st); stashPics();
    if (n) { snap = boardSnap(); json = JSON.stringify(snap); if (VIEW) setTimeout(() => { try { renderCols(); paintRev(); } catch (e) { /* the next pass */ } }, 0); }
  }
  let wv = newWv(); snap.wv = wv;
  const full = JSON.stringify(snap), bytes = byteLen(full);
  if (bytes <= STATE_ONE_BYTES) { if (!(await setTry("state", snap))) return false; }
  else {
    const parts = []; for (let i = 0; i < full.length; i += STATE_PART_CHARS) parts.push(full.slice(i, i + STATE_PART_CHARS));
    for (let i = 0; i < parts.length; i++) if (!(await setTry(PART_KEY(wv, i), parts[i]))) return false;
    if (!(await setTry("state", { v: 1, parts: parts.length, ver: wv, wv, bytes }))) return false;
  }
  LAST_WV = wv; S.wv = wv; lastStateJson = json; BOARD_BYTES = bytes;
  if (ptr && ptr.ver && ptr.ver !== wv) for (let i = 0; i < ptr.parts; i++) await setTry(PART_KEY(ptr.ver, i), null); // the parts this board replaced (never the current pointer's: it is ours, or newer)
  // v1.5.3: two copies saving at the same moment: the later pointer wins. Read back; if the winner merged from an older board and lacks
  // what this copy saved (a post, a review, a round, a queue entry), merge it and save again (bounded).
  if (!(depth > 0)) for (let t = 0; t < 3; t++) {
    let back = null; try { back = await readBoardRaw(); } catch (e) { back = null; }
    if (!back || !back.s || back.s.wv === wv) break;
    // another copy saved after this one: take its facts; save again when it lacks ours (an agent's copy) or differs from this page (the page's own changes)
    const lacks = factsMissing(back.s); mergeFacts(back.s); stashPics();
    const theirs = Object.assign({}, back.s); delete theirs.wv;
    if (!lacks && (!VIEW || JSON.stringify(boardSnap()) === JSON.stringify(theirs))) { LAST_WV = back.s.wv; lastStateJson = null; break; }
    lastStateJson = null; LAST_WV = back.s.wv;
    if (!(await writeBoard(1))) return false;
    wv = LAST_WV;
  }
  boardWarn();
  return true;
}
// true when the stored board lacks a fact this copy has: a column, a round, a post, a score or a queue entry
function factsMissing(st) {
  const sc = new Map((st.cols || []).map(c => [c.id, c])), removed = typeof storedRemoved === "function" ? storedRemoved(st) : new Set(st.removed || []); // v1.5.30: restore.js
  for (const k of S.cols) {
    const c = sc.get(k.id); if (!c) { if (!removed.has(k.id)) return true; continue; }
    for (let i = 0; i < k.rounds.length; i++) { const r = k.rounds[i], x = c.rounds[i]; if (!r) continue; if (!x) return true; if (r.steps != null && x.steps == null) return true; if (r.score != null && x.score == null) return true; }
  }
  const q = new Set((st.queue || []).map(e => e.col + ":" + e.round));
  return (S.queue || []).some(e => !q.has(e.col + ":" + e.round));
}
// Parts left by a save that lost the race to another copy: cleared once they are 10 minutes old (a save still under way is never touched).
async function clearOldParts() {
  let keys = []; try { keys = await window.evani.storage.keys(); } catch (e) { return 0; }
  let ptr = null; try { ptr = await window.evani.storage.get("state"); } catch (e) { return 0; }
  const cur = ptr && ptr.parts > 0 ? ptr.ver : null; let n = 0;
  for (const key of keys) {
    const m = /^state\.p\.([a-z0-9]+)\.\d+$/.exec(key); if (!m || m[1] === cur) continue;
    const t = parseInt(m[1].slice(0, 8), 36); if (!(t > 0) || Date.now() - t < 10 * 60000) continue;
    if (await setTry(key, null)) n++;
  }
  return n;
}
let saveChain = Promise.resolve();
function save(now) {
  localRev++;
  if (!BOARD_OK) { saveChain = Promise.resolve(false); return saveChain; } // the stored board wasn't read yet: never written over
  saveChain = stateChain = stateChain.then(() => writeBoard()).catch(e => { SAVE_ERR = e; return false; }).then(ok => { if (ok) saveNoteOk(); else saveNoteFail(SAVE_ERR); return ok; });
  return saveChain;
}
const colById = id => S.cols.find(k => k.id === id);
const cur = k => k.rounds[k.rounds.length - 1];
const agentName = k => typeof authorResolve === "function" ? authorResolve(k).value : k.agent === "default" ? S.settings.defAgent : k.agent; // v1.5.36: what the column really runs on (a pick Settings switched off runs on the Default)
/* v1.3.x: Goal per column. S.settings.goal (the header slider) is the default; a column may carry its own k.goal (3 to 5, half stars).
   goal(k) is the column's effective goal: its own when set, else the header's. A column without the field (older saved state) follows the header. */
const GOAL_STEPS = [3, 3.5, 4, 4.5, 5];
const hdrGoal = () => S.settings.goal;
const ownGoal = k => { const g = k && k.goal; return typeof g === "number" && isFinite(g) && g >= 3 && g <= 5 ? Math.round(g * 2) / 2 : null; };
const goal = k => { const g = ownGoal(k); return g == null ? hdrGoal() : g; };
const goalTxt = k => EvaniScore100.stars(goal(k)) /* 1.5.161: every goal reads out of 100, a mechanic's too (its code review's score, kept out of 5, ×20) */ + (ownGoal(k) != null ? " (own)" : ""); // v1.5.36: shown as a total out of 100 (stored in stars: 4.0 = 80)
/* v1.5.34: column lock. While a column is running, queued or waiting for its reviewer (k.st "running" or "queued", which is part of the saved column
   state, so a reload keeps it) every launch choice (style, type, category, asset, loop, scoring, worker) is locked and refused. Goal stays editable:
   goal(k) is read fresh at every goal-met check (stopRule), review request, feedback and wake, never captured at launch. A column that is stopped,
   at max rounds, finished or idle is unlocked and Run again uses what is chosen. */
const colLocked = k => !!k && (k.st === "running" || k.st === "queued");
const LOCK_TIP = "Locked while this column is running. Stop it to change.";
const LOCK_REFUSED = "Not changed: the column is running. Stop it to change its choices (only Goal can change while it runs).";
const maxR = () => Math.max(1, Math.min(12, S.settings.maxR | 0 || 6));
/* v1.5.122: Max rounds is added on top of the rounds a column has already finished, once per run (Chris, 2026-11-22: "if it has already done
   3 of 3 and i click run again then it would move to 3 of 4 as now i added 1 run"). When a run starts on a column (begin), its cap is fixed:
   k.roundCap = { to: finished rounds + Max rounds, from: finished rounds, add: Max rounds, at }. The stop rule, canResume and every
   "Round X of Y" read that cap, so a Max rounds change mid-run applies only to the next run. The owner's Go, Run again and Go all are a new
   run (capRunAdd: the Max rounds of that click, kept by a column a gate holds back until it really starts); any other start (a hold or a
   blocks gate letting it go on, an agent's restart) keeps a cap the column hasn't used up. A column saved before 1.5.122 has no cap and
   reads as before (its series' rounds + Max rounds). Round numbers and history are never changed. */
const CAP_WAIT_MS = 12 * 60 * 60 * 1000; // a held start keeps its click's Max rounds this long
const doneRounds = k => { const rs = (k && k.rounds) || [], r = rs[rs.length - 1]; return !r ? 0 : r.score == null ? r.n - 1 : r.n; }; // the last finished round's number (an open or unreviewed round isn't finished)
function roundCapOf(k) {
  const c = k && k.roundCap, n = ((k && k.rounds) || []).length;
  if (c && Number.isInteger(c.to) && Number.isInteger(c.from) && c.from >= 0 && c.from <= n && c.to > c.from && seriesBase(k) <= c.from) return c.to; // a cap older than the column's latest series (or its rounds cleared) is spent
  return seriesBase(k) + maxR();
}
const capLive = k => !!(k && k.roundCap && roundCapOf(k) === k.roundCap.to && doneRounds(k) < k.roundCap.to); // a cap set for a run that still has rounds left
// The cap a start without the owner's click would use (an agent's trial or restart): its run's while rounds are left, else a new run's.
const nextCapOf = k => (capLive(k) ? k.roundCap.to : doneRounds(k) + maxR());
// The owner's own click (Go, Run again, Go all): this start is a new run that adds today's Max rounds.
function capRunAdd(k) { if (k) k.capWait = { add: maxR(), at: Date.now() }; }
/* "Round X of Y" on every card and row (the owner: "if it was on 3:3 before click it would then go to 3;4 when not being worked on and 4:4
   while being worked on"). X: the round its author or reviewer is on while it is at work, else its last finished round. Y: the run's cap; a
   column without one (saved before 1.5.122) shows what its next run would reach, never fewer than it has done. */
function roundShownOf(k) {
  const r = cur(k), busy = k && (k.st === "running" || k.st === "queued") && r && r.score == null && !(typeof waitPlace === "function" && waitPlace(k));
  return busy ? r.n : doneRounds(k);
}
function capShownOf(k) {
  const c = k && k.roundCap, own = c && roundCapOf(k) === c.to;
  return Math.max(own ? c.to : Math.max(doneRounds(k), seriesBase(k) + maxR()), roundShownOf(k));
}
// begin(): fix the cap as the run really starts. fresh: the column's rounds were cleared (a fresh series from round 1).
function capSet(k, fresh) {
  const w = k.capWait, wOk = w && Number.isInteger(w.add) && w.add >= 1 && Date.now() - (+w.at || 0) < CAP_WAIT_MS;
  if (!wOk && !fresh && capLive(k)) { delete k.capWait; return; } // carries on inside its run: the run's cap stays
  const add = wOk ? Math.min(12, w.add) : maxR(), from = fresh ? 0 : doneRounds(k);
  delete k.capWait;
  k.roundCap = { to: from + add, from, add, at: Date.now() };
}

/* ---------- the reference store (v1.3.1) ----------
   The tab keeps each asset's reference picture itself, the moment the picture exists (never left to a helper, which may not start).
   One storage key per look, "refs.<look>" = { v: 1, look, items: { <asset_key>: entry }, backups: { <asset_key>: [older entries, newest first] } }.
   entry: asset_key, type, category, subcategory, asset, look, look_name, path (the original picture, project-relative), source_path,
   sha256, bytes, width, height, mime, source_model, generator, prompt, created_at (ISO), at (ms), stored_by ("tab", "agent", "migrated"), column.
   A look reads only its own key, so a picture saved for one look is never used for another. It is the tab's own storage: nothing here
   reaches an engine or game download. An entry is never replaced or deleted except by the owner's "Make new reference", which first
   moves it to backups. The picture itself stays a project file (tabs can't write files; the store keeps its path and SHA-256). */
const REF_KEY = look => "refs." + String(look).replace(/[^A-Za-z0-9._-]/g, "_").slice(0, 59);
let REFS = {}; // look -> its stored record
let refChain = Promise.resolve();
const freshRefs = look => ({ v: 1, look, items: {}, backups: {} });
async function loadRefStore() {
  const E = window.evani; if (!E || !E.storage) return REFS;
  let keys; try { keys = await E.storage.keys(); } catch (e) { return REFS; }
  const out = {}, recs = [];
  for (const key of (Array.isArray(keys) ? keys : []).filter(x => /^refs\./.test(x))) {
    try { const v = await E.storage.get(key); if (v && v.v === 1 && v.items && typeof v.items === "object") { const raw = String(v.look || key.slice(5)); recs.push({ raw, look: canonStyle(raw), v }); } } catch (e) { /* skip it */ }
  }
  // v1.3.7: a store saved under an old name (refs.realism) joins the kept one (refs.photoreal). The kept store goes first and wins; an old entry for the
  // same asset with another picture goes to that asset's backups. Only the look tag changes. The old key is left as it is (nothing is deleted).
  recs.sort((a, b) => (a.raw === a.look ? 0 : 1) - (b.raw === b.look ? 0 : 1));
  const joined = {};
  for (const r of recs) {
    if (r.raw === r.look) { out[r.look] = Object.assign(freshRefs(r.look), r.v); continue; }
    const into = out[r.look] || (out[r.look] = freshRefs(r.look)); joined[r.look] = true;
    Object.keys(r.v.items).forEach(ak => {
      const e = Object.assign({}, r.v.items[ak], { look: r.look, look_name: styleName(r.look) }), old = into.items[ak];
      if (!old) into.items[ak] = e; else if (old.path !== e.path) (into.backups[ak] = into.backups[ak] || []).push(e);
    });
    Object.keys(r.v.backups || {}).forEach(ak => { into.backups[ak] = (into.backups[ak] || []).concat(r.v.backups[ak]); });
    Object.keys(r.v.prompts || {}).forEach(ak => { into.prompts = Object.assign({ [ak]: r.v.prompts[ak] }, into.prompts); }); // v1.5.43: a saved reference prompt of an old-name store (the kept store's own wins)
  }
  for (const look of Object.keys(joined)) { try { await E.storage.set(REF_KEY(look), out[look]); } catch (e) { /* kept in memory; joined again on the next load */ } }
  REFS = out; return REFS;
}
const refsOn = () => !!(window.evani && window.evani.storage && typeof window.evani.storage.keys === "function");
function storedRef(k) { const L = REFS[k.style]; return L && L.items[assetKey(k)] || null; }
/* v1.5.43 (tree explorer's "Edit reference prompt…"): the owner's own wording of an asset's reference prompt, kept in the same refs.<look> record
   as the pictures: prompts[asset_key] = { text, at }. refPrompt(k) reads it first, so every path that makes a reference picture (Go's first picture,
   Make new reference, set_reference's default) uses it next time. It never touches the stored picture's own record (its prompt stays what made it),
   a running column or a round. An empty text removes it (the built-in wording is used again). */
const REF_PROMPT_MAX = 1500;
/* v1.5.44 (attribute staging, refclass.js refFocus): the record may also hold focus, the reviewer's focus line that travels with the owner's
   wording ({ text, at, focus }). Saving new text keeps it; clearing the text removes the whole entry, as before. */
const savedRefFocus = k => { const L = REFS[k.style] || REFS[canonStyle(k.style)], e = L && L.prompts && L.prompts[assetKey(k)]; return e && typeof e.text === "string" && e.text.trim() && typeof e.focus === "string" && e.focus.trim() ? e.focus.trim() : ""; };
/* The reviewer's focus to store with a new picture of a staged asset (refclass.js), or "": only a staged prompt or the owner's own wording. */
function focusForStore(info, ref) {
  if (typeof stagingOf !== "function" || !info || info.type !== "Procedure" || !ref || typeof ref.prompt !== "string") return "";
  const k = { t: info.type, c: info.category, n: info.asset, style: info.style };
  const st = assetKey(k) === info.asset_key ? stagingOf(k) : null; if (!st) return "";
  if (!ref.prompt.includes(st.T.marker) && ref.prompt !== savedRefPrompt(k)) return "";
  return savedRefFocus(k) || st.own.focus;
}
const savedRefPrompt = k => { const L = REFS[k.style] || REFS[canonStyle(k.style)], e = L && L.prompts && L.prompts[assetKey(k)]; return e && typeof e.text === "string" && e.text.trim() ? e.text : ""; };
function storeRefPrompt(info, text) {
  const t = String(text == null ? "" : text).trim().slice(0, REF_PROMPT_MAX);
  const job = refChain.then(async () => {
    const E = window.evani, key = REF_KEY(info.style);
    let cur0 = null; try { cur0 = await E.storage.get(key); } catch (e) { cur0 = null; }
    const st = cur0 && cur0.v === 1 && cur0.items ? Object.assign(freshRefs(info.style), cur0) : freshRefs(info.style);
    const prompts = Object.assign({}, st.prompts);
    const was = prompts[info.asset_key], focus = was && typeof was.focus === "string" && was.focus.trim() ? was.focus : ""; // v1.5.44: the reviewer's focus stays with the prompt
    if (t) prompts[info.asset_key] = Object.assign({ text: t, at: Date.now() }, focus ? { focus } : {}); else delete prompts[info.asset_key];
    st.prompts = prompts;
    await E.storage.set(key, st);
    REFS[info.style] = st;
    return t;
  });
  refChain = job.catch(() => {});
  return job;
}
/* Stores ref for the asset and look in info (assetInfo's shape), read-modify-write on the newest stored copy.
   An existing entry is kept ({ kept }) unless opts.replace (the owner's Make new reference: the old one goes to backups first) or
   opts.enrich with the same path (the same picture's hash and size added). Answers { stored } or { kept }. */
function storeRef(info, ref, opts) {
  const o = opts || {};
  const job = refChain.then(async () => {
    const E = window.evani, key = REF_KEY(info.style);
    let cur0 = null; try { cur0 = await E.storage.get(key); } catch (e) { cur0 = null; }
    const st = cur0 && cur0.v === 1 && cur0.items ? Object.assign(freshRefs(info.style), cur0) : freshRefs(info.style);
    const old = st.items[info.asset_key];
    if (old && !o.replace && !(o.enrich && old.path === ref.path)) { REFS[info.style] = st; return { kept: old }; }
    if (!old && o.enrich) { REFS[info.style] = st; return { kept: null }; }
    const entry = Object.assign({ asset_key: info.asset_key, type: info.type, category: info.category, subcategory: info.subcategory || null, asset: info.asset, look: info.style, look_name: info.style_name }, o.enrich ? old : {}, ref);
    if (!o.enrich && !entry.review_focus) { const f = focusForStore(info, ref); if (f) entry.review_focus = f; } // v1.5.44: the focus travels with the picture's prompt
    if (old && o.replace) (st.backups[info.asset_key] = st.backups[info.asset_key] || []).unshift(Object.assign({}, old, { replaced_at: new Date().toISOString() }));
    else if (!old && o.replace && o.was) (st.backups[info.asset_key] = st.backups[info.asset_key] || []).unshift(Object.assign({}, o.was, { replaced_at: new Date().toISOString() }));
    st.items[info.asset_key] = entry;
    await E.storage.set(key, st);
    REFS[info.style] = st;
    return { stored: entry };
  });
  refChain = job.catch(() => {});
  return job;
}
/* SHA-256 in plain JS (a sandboxed frame may have no crypto.subtle) and a picture's pixel size from its header. */
const SHA_K = new Uint32Array([0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2]);
function sha256Hex(m) {
  const n = m.length, nb = ((n + 9 + 63) >> 6) << 6, buf = new Uint8Array(nb); buf.set(m); buf[n] = 0x80;
  const dv = new DataView(buf.buffer); dv.setUint32(nb - 4, (n * 8) >>> 0); dv.setUint32(nb - 8, Math.floor(n / 0x20000000));
  const h = new Uint32Array([0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19]), w = new Uint32Array(64);
  for (let o = 0; o < nb; o += 64) {
    for (let i = 0; i < 16; i++) w[i] = dv.getUint32(o + i * 4);
    for (let i = 16; i < 64; i++) { const x = w[i - 15], y = w[i - 2]; w[i] = w[i - 16] + ((x >>> 7 | x << 25) ^ (x >>> 18 | x << 14) ^ x >>> 3) + w[i - 7] + ((y >>> 17 | y << 15) ^ (y >>> 19 | y << 13) ^ y >>> 10); }
    let a = h[0], b = h[1], c = h[2], d = h[3], e = h[4], f = h[5], g = h[6], hh = h[7];
    for (let i = 0; i < 64; i++) {
      const t1 = (hh + ((e >>> 6 | e << 26) ^ (e >>> 11 | e << 21) ^ (e >>> 25 | e << 7)) + ((e & f) ^ (~e & g)) + SHA_K[i] + w[i]) | 0;
      const t2 = (((a >>> 2 | a << 30) ^ (a >>> 13 | a << 19) ^ (a >>> 22 | a << 10)) + ((a & b) ^ (a & c) ^ (b & c))) | 0;
      hh = g; g = f; f = e; e = (d + t1) | 0; d = c; c = b; b = a; a = (t1 + t2) | 0;
    }
    h[0] += a; h[1] += b; h[2] += c; h[3] += d; h[4] += e; h[5] += f; h[6] += g; h[7] += hh;
  }
  return Array.from(h, x => x.toString(16).padStart(8, "0")).join("");
}
function picDims(u) { // PNG, JPEG or WebP header → { w, h } or null
  const be16 = i => (u[i] << 8) | u[i + 1], be32 = i => ((u[i] << 24) | (u[i + 1] << 16) | (u[i + 2] << 8) | u[i + 3]) >>> 0, le16 = i => u[i] | (u[i + 1] << 8);
  if (u.length > 24 && u[0] === 0x89 && u[1] === 0x50 && u[2] === 0x4e && u[3] === 0x47) return { w: be32(16), h: be32(20) };
  if (u.length > 4 && u[0] === 0xff && u[1] === 0xd8) {
    for (let i = 2; i + 9 < u.length;) {
      if (u[i] !== 0xff) { i++; continue; }
      const mk = u[i + 1]; if (mk === 0xff) { i++; continue; }
      if (mk >= 0xc0 && mk <= 0xcf && mk !== 0xc4 && mk !== 0xc8 && mk !== 0xcc) return { w: be16(i + 7), h: be16(i + 5) };
      if (mk === 0xd8 || (mk >= 0xd0 && mk <= 0xd7) || mk === 0x01) { i += 2; continue; }
      i += 2 + be16(i + 2);
    }
    return null;
  }
  if (u.length > 30 && u[0] === 0x52 && u[1] === 0x49 && u[8] === 0x57 && u[9] === 0x45) {
    const c = String.fromCharCode(u[12], u[13], u[14], u[15]);
    if (c === "VP8X") return { w: 1 + (u[24] | (u[25] << 8) | (u[26] << 16)), h: 1 + (u[27] | (u[28] << 8) | (u[29] << 16)) };
    if (c === "VP8 ") return { w: le16(26) & 0x3fff, h: le16(28) & 0x3fff };
    if (c === "VP8L") { const v = u[21] | (u[22] << 8) | (u[23] << 16) | (u[24] << 24); return { w: (v & 0x3fff) + 1, h: ((v >>> 14) & 0x3fff) + 1 }; }
  }
  return null;
}
// The original file's facts: SHA-256, bytes, pixel size, type. {} when the tab can't read project files.
async function picFacts(path) {
  const E = window.evani; if (!E || !E.files || typeof E.files.read !== "function") return {};
  const rel = typeof projectRel === "function" ? projectRel(path) || path : path;
  const r = await E.files.read(rel, "base64");
  const bin = atob(String(r && r.base64 || "")), u = new Uint8Array(bin.length);
  for (let i = 0; i < bin.length; i++) u[i] = bin.charCodeAt(i);
  const f = { sha256: sha256Hex(u), bytes: u.length, mime: (r && r.mime) || "" }, d = picDims(u);
  if (d) { f.width = d.w; f.height = d.h; }
  return f;
}
/* Durable copies (v1.3.1, when the host offers files.copy): each stored reference picture is also copied, once and never over anything,
   to .evani/tabs/asset-studio/refs/<category>/<item>/<style>/ref-<sha12>.<ext>, and the copy's path and SHA-256 are written into the entry
   (safe_path, safe_sha256). A target that already exists ("exists") counts as done when its content has the entry's SHA-256. */
const copyOn = () => { const E = window.evani, m = ABIL && ABIL.files && ABIL.files.methods; return !!(E && E.files && typeof E.files.copy === "function" && Array.isArray(m) && m.includes("copy")); };
let copying = false; const COPY_RETRY = {};
async function copyRefs() {
  if (copying || !VIEW || !copyOn() || !refsOn()) return; copying = true;
  try {
    for (const look of Object.keys(REFS)) {
      const items = (REFS[look] && REFS[look].items) || {};
      for (const ak of Object.keys(items)) {
        const e = items[ak], rk = look + "|" + ak;
        if (!e || !e.path || e.safe_sha256 || e.stored_by === "bundled" || Date.now() < (COPY_RETRY[rk] || 0)) continue;
        let f = {}, sha = e.sha256;
        try { if (!sha) { f = await picFacts(e.path); sha = f.sha256; } } catch (x) { COPY_RETRY[rk] = Date.now() + 300000; continue; }
        if (!sha) { COPY_RETRY[rk] = Date.now() + 300000; continue; }
        const ext = (/\.(png|jpe?g|webp)$/i.exec(e.path) || [0, "png"])[1].toLowerCase();
        const from = typeof projectRel === "function" ? projectRel(e.path) || e.path : e.path;
        const to = ".evani/tabs/asset-studio/refs/" + slug(e.category || "misc") + "/" + slug(e.asset || ak) + "/" + slug(look) + "/ref-" + sha.slice(0, 12) + "." + ext;
        let done = null;
        try { const r = await window.evani.files.copy(from, to); done = { safe_path: String((r && r.path) || to), safe_sha256: String((r && r.sha256) || sha) }; }
        catch (x) {
          if (x && x.data && x.data.reason === "exists") { try { const r = await window.evani.files.read(to, "base64"), bin = atob(String((r && r.base64) || "")), u = new Uint8Array(bin.length); for (let i = 0; i < bin.length; i++) u[i] = bin.charCodeAt(i); if (sha256Hex(u) === sha) done = { safe_path: to, safe_sha256: sha }; } catch (y) { /* not readable: tried again later */ } }
        }
        if (!done) { COPY_RETRY[rk] = Date.now() + 300000; continue; }
        await storeRef({ asset_key: ak, style: look }, Object.assign({ path: e.path }, f.sha256 ? f : {}, done), { enrich: true });
      }
    }
  } catch (x) { /* tried again at the next check */ } finally { copying = false; }
}
/* References saved in the old place (state.refs, by workers) and then pictures made before v1.3.1 (left for the worker to save) go into
   the store, once, never over an existing entry (a worker-saved one wins over the same column's unsaved picture). Then a live column still "making ref" with a stored reference moves on to round 1 (VIEW only). */
async function adoptRefs() {
  await loadRefStore();
  const infoFor = (key, look) => { const k = S.cols.find(c => assetKey(c) === key && c.style === look); if (k) return assetInfo(k);
    const mat = /^material\.([^.]*)\.([^.]*)\.(.*)$/.exec(key); return { asset_key: key, style: look, style_name: styleName(look), type: mat ? "Material" : "Procedure", category: mat ? mat[1] : key.split("-")[0], subcategory: mat ? mat[2] || null : null, asset: mat ? mat[3] : key.split("-").slice(1).join("-") }; };
  for (const key of Object.keys(S.refs || {})) {
    const i = key.lastIndexOf("|"), ak = key.slice(0, i), look = key.slice(i + 1), r = S.refs[key];
    if (i < 1 || !r || !r.path || (REFS[look] && REFS[look].items[ak])) continue;
    let f = {}; try { f = await picFacts(r.path); } catch (e) { f = {}; }
    await storeRef(infoFor(ak, look), Object.assign({ path: String(r.path), source_path: String(r.path), source_model: r.generator || "", generator: r.generator || "", prompt: r.prompt || "", at: +r.at || Date.now(), created_at: new Date(+r.at || Date.now()).toISOString(), stored_by: "migrated" }, f));
  }
  for (const k of S.cols) {
    const m = k.madeRef; if (!m || !m.path || storedRef(k)) continue;
    let f; try { f = await picFacts(m.path); } catch (e) { continue; } // the file is gone: nothing to keep
    await storeRef(assetInfo(k), Object.assign({ path: String(m.path), source_path: String(m.path), source_model: m.generator || GENERATOR, generator: m.generator || GENERATOR, prompt: m.prompt || refPrompt(k), at: +m.at || Date.now(), created_at: new Date(+m.at || Date.now()).toISOString(), stored_by: "tab", column: k.id }, f));
  }
}
// A live column still "making ref" whose reference is now stored moves on to round 1 (the warning goes). VIEW only.
function refsReady() {
  let moved = false;
  S.cols.forEach(k => {
    const R = storedRef(k); if (!(R && k.mode === "live" && k.st === "running" && k.phase === "getref")) return;
    acceptReference(k, R); moved = true;
    const L = typeof lc === "function" && loopCol(k) ? lc(k) : null;
    if (L && !L.id && !L.pending && !L.starting) L.pending = "start"; // no author yet: the loop starts one (the clock or the next Go)
  });
  return moved;
}
function refFor(k) {
  if (k && k.t === "Mechanic") return typeof mechRef === "function" ? mechRef(k) : { path: "catalog/mechanics/mechanics.json", code: true, generator: "none (a code item)" }; // v1.5.95: a mechanic is code: no picture is ever made or stored for it
  const st = storedRef(k);
  if (st) { const old = S.refs[assetKey(k) + "|" + k.style]; return old && old.img && !st.img && old.path === st.path ? Object.assign({}, st, { img: old.img }) : st; }
  if (k.t === "Mine" && typeof mineRef === "function") { const m = mineRef(k); if (m) return m; } // My items: the item's own picture (Evani.App's record, every project)
  const own = S.refs[assetKey(k) + "|" + k.style];
  if (own) return own;
  if (k.style === "photoreal" && k.t === "Procedure") {
    const b = D.refs[assetKey(k)];
    if (b) return { path: b.path, img: b.img, generator: "Evani Cloud picture (realism pass)", bundled: true };
  }
  return null;
}
function refPath(k) { return ".evani/refs/" + slug(assetKey(k)) + "/" + k.style + "/best.png"; }
function refPrompt(k) {
  if (k && k.t === "Mechanic") return typeof mechPrompt === "function" ? mechPrompt(k) : "A code item."; // v1.5.95: a mechanic's spec, never a picture prompt (and never the owner's saved wording)
  const own = savedRefPrompt(k); if (own) return own; // v1.5.43: the owner's saved wording (tree explorer: Edit reference prompt…)
  if (k.t === "Mine" && typeof minePrompt === "function") return minePrompt(k); // My items: a studio still of the owner's own item
  if (k.t === "Mix" && typeof mixPrompt === "function") { const m = mixPrompt(k); if (m) return m; } // v1.5.71: a mix, from its note and links (blocks.js)
  const what = k.n + " (" + catName(k) + (k.t === "Material" ? ", " + pretty(subOf(k) || "") + " material" : "") + ")";
  const byClass = typeof classPrompt === "function" ? classPrompt(k, what) : null; if (byClass) return byClass; // reference classes (refclass.js): a scene or behaviour asset
  const lead = k.style === "photoreal" ? "Studio photo of " + what : stylePromptWord(k.style) + " render of " + what;
  return lead + ", whole object in frame, three-quarter view, neutral grey backdrop, soft key light, no text. " + stylePromptWord(k.style) + " reference for a 3D " + (k.t === "Material" ? "material" : "procedural asset") + ".";
}
function newCol(t, c, n, style, agent) {
  const k = { id: S.nextId++, t, c, n, style: t === "Mechanic" ? "code" : style || "photoreal", /* v1.5.95: a mechanic's style is always "code" */ agent: agent && agent !== "default" ? agent : S.settings.defAgent, mode: "live", st: "idle", phase: "", steps: [], rounds: [], lastScore: null, final: null, stepNote: "" };
  S.cols.push(k); return k;
}

/* ---------- the loop ---------- */
function stopRule(k, r) {
  if (typeof catGoalMet === "function" ? catGoalMet(k, r) : r.score >= goal(k)) { k.st = "done"; // v1.5.36: a categories round reads its total /100 (goal x 20)
    k.final = "ok"; k.phase = ""; return true; }
  if (r.n >= roundCapOf(k)) { k.st = "max"; k.final = "max"; k.phase = ""; return true; } // v1.5.122: the run's own cap (finished rounds + Max rounds at its start; v1.5.103's series count for a column without one)
  if (typeof blocksHold === "function" && blocksHold(k)) return true; // v1.5.119: every round of a composite waits for its building blocks (blocks.js), not only its first
  if (typeof trialStops === "function" && trialStops(k)) return true; // v1.5.27: a capped trial's last round (plateau.js)
  if (typeof catStops === "function" && catStops(k)) return true; // v1.5.29: categories scoring: no new best in 4 rounds (categories.js)
  if (typeof plateauStops === "function" && plateauStops(k)) return true; // v1.5.20: 4 rounds without a gain stop the column (robust.js)
  if (typeof finishStops === "function" && finishStops(k, r)) return true; // v1.5.6: Stop all after this round
  return false;
}
function openRound(k) { k.rounds.push({ n: k.rounds.length + 1, score: null, steps: null, userNotes: [], seed: k.id + k.rounds.length, openedAt: Date.now() }); k.st = "running"; k.phase = "work"; }
function fixListFor(r) { return (r.fixes || []).concat((r.userNotes || []).map(x => "Your note: " + x)); }
// v1.5.41: a Go the tab turns away leaves its plain reason on the column (paint draws k.goWhy); a Go that starts clears it.
function goRefused(k, why) { k.goWhy = { at: Date.now(), why: String(why || "") }; }
function begin(k) {
  if (k.st === "running" || k.st === "queued") return;
  if (typeof mineBeforeGo === "function" && mineBeforeGo(k)) return; // My items: the picture comes into this project first, then Go carries on
  if (typeof holdBlocks === "function" && holdBlocks(k)) { k.refNote = "Paused until its new reference is saved (Make new reference): " + k.n + " is judged " + (refClass(k) === "scene" ? "from the player's camera" : "by its effect on a test scene") + ", not as a studio object."; return; } // reference classes
  if (typeof blocksGate === "function" && blocksGate(k)) return; // v1.5.26 building blocks (blocks.js): a new run waits until its blocks reach the goal
  if (typeof allHeld === "function" && allHeld()) { goRefused(k, "Hold all is on: nothing new starts. Lift the hold at the top to carry on."); return; } // v1.5.125 (hold.js)
  if (typeof finishOn === "function" && finishOn() && !k.refResume) { k.stepNote = FIN_WHY + ": switch it off (the button at the top) to carry on."; goRefused(k, finishGoWhy()); return; } // v1.5.6; v1.5.41: the reason shows on the column
  if (k.mode === "live" && agentsOn() && colBusy(k)) { goRefused(k, "this column's author is still on its last turn (or starting). Go comes back by itself once it is free."); return; } // a worker is live or a start is on its way: Go / Run again / Go all start nothing new
  delete k.goWhy;
  capSet(k); // v1.5.122: the run's cap (finished rounds + Max rounds), before canResume reads it: a stopped column carries on, never cleared
  clearTimeout(k.timer);
  if (typeof autoResetCol === "function" && agentsOn()) autoResetCol(k); // v1.3.3: the owner's Go on a column: a fresh count of tries
  if (canResume(k)) { resumeCol(k); startWorker(k); return; } // v1.3.0: Go on a stopped live column carries on from its last finished round
  k.mode = "live"; k.rounds = []; k.lastScore = null; k.final = null; k.stepNote = ""; k.refNote = ""; delete k.seriesFrom;
  k.roundCap = { to: k.roundCap.add, from: 0, add: k.roundCap.add, at: k.roundCap.at }; // v1.5.122: a fresh series from round 1: Max rounds from nothing
  S.queue = S.queue.filter(q => q.col !== k.id);
  const ref = refFor(k);
  if (ref) { k.steps = [ref.code && typeof mechStep === "function" ? mechStep(k) /* v1.5.95: a mechanic is code: its spec, never a picture */ : { txt: "Reference image found: <b>" + esc(ref.path) + "</b>", cls: "ok" }]; openRound(k); }
  else { k.steps = [{ txt: "No reference image for this asset in " + esc(styleName(k.style)), cls: "warn" }, { txt: "Create reference image (OpenAI)", cls: "act" }]; k.st = "running"; k.phase = "getref"; }
  k.madeRef = null;
  if (agentsOn() && k.phase === "getref" && typeof lc === "function") { const L0 = lc(k); L0.refTries = 0; L0.refFail = ""; L0.refLost = 0; L0.refGen = null; } // v1.3.9: a fresh Go gives the picture fresh asks
  if (agentsOn()) { if (k.phase === "getref" && imagesOn()) makeRefThenStart(k); else startWorker(k); } else liveGo(k);
}
/* Resume (v1.3.0): a live column that was stopped (Stop, over budget, its author stopped) keeps every round and score. Go reopens it
   where it stood: a round posted but not scored goes back to the reviewer, an open round stays open, else the round after the last
   finished one opens. Only a column that reached its goal or max rounds (or has no rounds) starts a fresh series. */
function canResume(k) {
  if (k.mode !== "live" || S.settings.mode !== "live" || !agentsOn() || !k.rounds.length || !refFor(k)) return false;
  if (k.final === "ok" || k.final === "max" || k.st === "done" || k.st === "max") return false;
  const r = cur(k);
  return !(r && r.score != null && r.n >= roundCapOf(k)); // v1.5.122: the run's cap
}
// v1.5.103: the rounds before the column's current series (an agent's restart_column after max rounds or the goal starts a new series
// in the same column and keeps every earlier round; restartcol.js). 0 for a column that never had one.
// A base past the column's rounds (its rounds were cleared by a fresh start) counts as none.
function seriesBase(k) { const b = k && +k.seriesFrom; return b > 0 && Number.isInteger(b) && b <= ((k && k.rounds) || []).length ? b : 0; }
function resumeCol(k) {
  if (typeof plateauResume === "function") plateauResume(k); // v1.5.20: the owner's Go after a plateau stop counts afresh
  S.queue = S.queue.filter(q => q.col !== k.id);
  const r = cur(k), scored = k.rounds.filter(x => x.score != null), last = scored[scored.length - 1];
  k.final = null; k.stepNote = ""; k.lastScore = last ? last.score : null;
  if (r.score == null && r.steps != null) { k.st = "queued"; k.phase = "queue"; S.queue.push({ col: k.id, round: r.n }); }
  else if (r.score == null) { k.st = "running"; k.phase = "work"; }
  else openRound(k);
  k.steps = (k.steps || []).filter(s => !/^Resumed after round/.test(s.txt)).concat([{ txt: "Resumed after round " + (last ? last.n + " (score " + (typeof scoreText === "function" ? scoreText(last) : last.score.toFixed(1)) + ")" : "0") + ": round " + cur(k).n + (k.st === "queued" ? " goes back to the reviewer" : " is next"), cls: "ok" }]);
}
// The column's reference now exists (stored by the tab): the "No reference image" warning goes and round 1 opens.
function acceptReference(k, ref) {
  if (k.phase === "getref") {
    k.steps = [{ txt: "Reference created by <b>" + esc(ref.source_model || ref.generator || GENERATOR) + "</b>, saved as <b>" + esc(ref.path) + "</b>" + (ref.width ? " (" + ref.width + "×" + ref.height + ")" : ""), cls: "ok" }];
    openRound(k);
  }
}
function acceptRound(k, a) {
  const r = cur(k);
  r.steps = a.steps; r.pic = a.pic || null; r.capture = a.capture || ""; r.worker = a.worker || agentName(k); r.postedAt = Date.now();
  if (typeof amRecord === "function") amRecord(k, r, a); // v1.5.72: the helper that authored THIS round and its model, from the tab's own record (authorsend.js)
  k.st = "queued"; k.phase = "queue";
  S.queue.push({ col: k.id, round: r.n });
}
function acceptReview(k, a) {
  const r = cur(k);
  r.score = a.exact ? a.score : Math.round(a.score * 10) / 10; r.wrong = a.wrong; r.fixes = a.fixes || []; r.summary = a.summary || a.wrong[0] || ""; // v1.5.27: a trial's averaged score stays as it is (0.05 steps); v1.5.29: fixes and summary were inside that comment and got lost
  r.reviewer = { model: a.model, account: a.account }; r.reviewedAt = Date.now();
  { const Rv = typeof LOOP === "object" && LOOP && LOOP.revs ? LOOP.revs[k.id] : null; if (Rv && typeof Rv.id === "string" && Rv.id) r.reviewerId = Rv.id; } // v1.5.49: the column's own reviewer helper whose score this is (review_agent, commons.js reviewAgentOf)
  k.lastScore = r.score;
  S.queue = S.queue.filter(q => !(q.col === k.id && q.round === r.n));
  S.feed.unshift({ col: k.id, asset: k.n, style: k.style, round: r.n, score: r.score, note: r.summary, model: a.model, account: a.account });
  if (S.feed.length > 200) S.feed.length = 200;
  if (!stopRule(k, r)) openRound(k);
  if (typeof trialAfter === "function") trialAfter(k);
}

/* ---------- live: Next steps hand-off ---------- */
function nsModel(agent) {
  const m = /^(Opus|Fable|Sonnet|Haiku)\b.*?\b(low|medium|high|xhigh)$/i.exec(agent || "");
  return m ? { model: m[1].toLowerCase(), effort: m[2].toLowerCase() } : {};
}
async function addNextStep(title, detail, agent) {
  const op = Object.assign({ op: "add", title: title.slice(0, 120), detail: detail.slice(0, 400), size: "M" }, nsModel(agent));
  const res = await window.evani.callTool("next_steps_update", { ops: [op] });
  if (res && res.isError) throw new Error((res.content && res.content[0] && res.content[0].text) || "Next steps refused it");
  return true;
}
function whyFailed(e) {
  const c = e && e.code;
  if (c === -32002) return "the tab's tools aren't allowed yet (use the Allow button on the tab)";
  if (c === -32003) return "this tab is hidden in this project";
  if (c === -32005) return "too many calls, try again in a moment";
  return (e && e.message) || "unknown error";
}
async function liveGo(k) {
  const job = k.phase === "getref" ? "create the reference image (OpenAI, generate_image), save it to " + refPath(k) + " and call set_reference; then do round 1" : "do round 1";
  const title = "Evani.commons · Column " + k.id + ": " + k.n + " · " + styleName(k.style);
  const ag = workerLabel(agentName(k));
  const detail = "Worker job from the Evani.commons tab" + (nsModel(ag).model ? "" : " (run on " + ag + ")") + ": custom_tab_read asset-studio jobs, column " + k.id + ". " + job +
    ", report with custom_tab_call asset-studio submit_round. Keep going round by round until the column stops (a total of " + Math.round(goal(k) * 20) + "/100 or round " + roundCapOf(k) + ", the last round of this run).";
  k.stepNote = "Adding a Next step for the worker…";
  try { await addNextStep(title, detail, ag); k.stepNote = "Added to Next steps: send “" + title + "” to a worker."; }
  catch (e) { k.stepNote = "Not added to Next steps: " + whyFailed(e) + ". Agents can still pick this job up with custom_tab_read asset-studio jobs."; }
  await save(); paint(k);
}
async function askReviewer(manual) {
  const title = "Evani.commons · Reviewer (professional material and 3D artist)";
  const detail = "Shared reviewer for the Evani.commons tab (run on " + revLabel() + ", " + S.settings.revAcc + "): custom_tab_read asset-studio review_queue; score each round in five categories (0-20 each, a short reason first, then the number; the tab works out the total out of 100) against its reference image as a " +
    PERSONA.toLowerCase() + "; reply per round with custom_tab_call asset-studio submit_review, giving your model and account.";
  S.settings.lastRevAsk = Date.now();
  try { await addNextStep(title, detail, revLabel()); $("#revAskNote").textContent = "Added to Next steps."; }
  catch (e) { $("#revAskNote").textContent = (manual ? "" : "Reviewer not added to Next steps: ") + whyFailed(e) + "."; }
  save();
}
