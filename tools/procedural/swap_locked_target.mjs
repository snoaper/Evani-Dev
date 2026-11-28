// Swap a locked target picture for its staged replacement, all in one go, only once Evani.app locks the new one.
//
// Why: Evani.app locks each Official item's reference picture by its SHA-256, the tab scores a column against the
// website's locked picture (tools/evani-commons-tab/lockref.js), and the server and the packer refuse a round scored
// against any other picture. So the catalogue's picture and the website's lock must change together: a local picture
// that differs from the website's lock makes every pack of that item refuse ("made against a different reference").
// This tool is the Evani.Dev half. The website half is the owner's (docs/BLOCK_TREE_AUDIT.md, "Replacing the two
// locked targets"); this tool never reads or writes anything on Evani.app.
//
//   node tools/procedural/swap_locked_target.mjs --manifest <targets.json> --locked <asset>=<sha256> [--locked ...] [--apply]
//   node tools/procedural/swap_locked_target.mjs --manifest <targets.json> --seed <out.json>
//
// --locked gives the reference_sha256 Evani.app shows for the item now (its public item card). For each asset given:
//   - the website still locks the old picture: refused, nothing changes (replace it on Evani.app first);
//   - it locks another picture than the staged one: refused;
//   - it locks the staged picture: the old catalogue picture is copied byte for byte to <manifest dir>/superseded/,
//     the staged picture is written to the catalogue path byte for byte (so its SHA-256 is the lock's, as the tab and
//     the packer look it up), the asset's note in catalog/procedural/references.json (and its realism note and
//     reference_status in library.json, when it has a realism entry) are set to the manifest's "after" words, and
//     the manifest marks the target active. Nothing else in any file changes; every edit is checked after it is made.
// Without --apply it prints what it would do and changes nothing. Run twice, it says "already active".
// --seed writes the owner's seed file for Evani.App's commons-admin `reference` and `kinds` commands (the staged
// pictures, their corrected prompts, name, category, generator and date, and each item's kind and render size, below);
// it changes nothing here.
// --root <dir> runs against another checkout (the tests).
import fs from "node:fs";
import path from "node:path";
import crypto from "node:crypto";
import { fileURLToPath } from "node:url";

const sha = b => crypto.createHash("sha256").update(b).digest("hex");
const HEX = /^[0-9a-f]{64}$/;

export function parseArgs(argv) {
  const o = { locked: {}, apply: false, manifest: "", root: "", seed: "" };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i], v = () => { const x = argv[++i]; if (x == null) throw new Error(a + " needs a value"); return x; };
    if (a === "--apply") o.apply = true;
    else if (a === "--manifest") o.manifest = v();
    else if (a === "--root") o.root = v();
    else if (a === "--seed") o.seed = v();
    else if (a === "--locked") { const m = /^([a-z0-9-]+)=([0-9a-fA-F]{64})$/.exec(v()); if (!m) throw new Error("--locked takes <asset>=<sha256 of 64 hex>"); o.locked[m[1]] = m[2].toLowerCase(); }
    else throw new Error("unknown argument " + a);
  }
  if (!o.manifest) throw new Error("--manifest <targets.json> is needed");
  return o;
}

// Replace the JSON string value of `field` inside the object that starts at `objStart` (a text edit, so the file keeps
// its layout); the caller checks the parsed result.
function setField(text, objStart, field, value) {
  const key = '"' + field + '": ', at = text.indexOf(key, objStart);
  if (at < 0) return null;
  const vs = at + key.length; if (text[vs] !== '"') return null;
  let i = vs + 1; while (i < text.length && text[i] !== '"') i += text[i] === "\\" ? 2 : 1;
  return text.slice(0, vs) + JSON.stringify(value) + text.slice(i + 1);
}
const eol = t => (t.includes("\r\n") ? "\r\n" : "\n");
const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);

// references.json: { assets: { <asset>: { note } } }
function editReferences(text, asset, note) {
  const t = text.replace(/\r\n/g, "\n"), start = t.indexOf('\n  "' + asset + '": {');
  if (start < 0) throw new Error("references.json has no entry for " + asset);
  const out = setField(t, start, "note", note); if (out == null) throw new Error("references.json: " + asset + " has no note");
  const want = JSON.parse(t); want.assets[asset].note = note;
  if (!same(JSON.parse(out), want)) throw new Error("references.json: the edit of " + asset + " changed more than its note");
  return eol(text) === "\r\n" ? out.replace(/\n/g, "\r\n") : out;
}
// library.json: the asset whose "feature" is <asset>; its realism.note and realism.reference_status, when it has them.
function editLibrary(text, asset, note, status) {
  const t = text.replace(/\r\n/g, "\n"), f = t.indexOf('"feature": "' + asset + '"');
  if (f < 0) throw new Error("library.json has no asset " + asset);
  const next = t.indexOf('"id":', f), body = t.slice(f, next < 0 ? t.length : next), r = body.indexOf('"realism": {');
  if (r < 0) return { text, changed: false };
  let out = t;
  const at = f + r;
  if (note != null) { const x = setField(out, at, "note", note); if (x == null) throw new Error("library.json: " + asset + "'s realism has no note"); out = x; }
  if (status != null) { const x = setField(out, at, "reference_status", status); if (x == null) throw new Error("library.json: " + asset + "'s realism has no reference_status"); out = x; }
  const find = j => j.categories.flatMap(c => c.assets).find(a => a.feature === asset);
  const want = JSON.parse(t), got = JSON.parse(out), w = find(want);
  if (note != null) w.realism.note = note;
  if (status != null) w.realism.reference_status = status;
  if (!same(got, want)) throw new Error("library.json: the edit of " + asset + " changed more than its realism note and reference status");
  return { text: eol(text) === "\r\n" ? out.replace(/\n/g, "\r\n") : out, changed: out !== t };
}

export function plan(o) {
  const root = path.resolve(o.root || path.join(path.dirname(fileURLToPath(import.meta.url)), "..", ".."));
  const mf = path.resolve(root, o.manifest), dir = path.dirname(mf), M = JSON.parse(fs.readFileSync(mf, "utf8"));
  const assets = Object.keys(o.locked);
  if (!assets.length) throw new Error("give --locked <asset>=<sha256> for each asset to swap: the reference_sha256 Evani.app locks for it now");
  const steps = [], refused = [], done = [];
  for (const asset of assets) {
    const T = M.targets && M.targets[asset];
    if (!T) { refused.push(asset + ": not in " + o.manifest); continue; }
    const lock = o.locked[asset], cat = path.join(root, T.old.catalogue), staged = path.join(dir, T.staged);
    const sb = fs.readFileSync(staged);
    if (sha(sb) !== T.sha256) { refused.push(asset + ": the staged picture's SHA-256 is " + sha(sb).slice(0, 12) + ", not the manifest's " + T.sha256.slice(0, 12)); continue; }
    const cb = fs.existsSync(cat) ? fs.readFileSync(cat) : null, csha = cb ? sha(cb) : "";
    // old.lock: what Evani.app locked for the old picture when it differs from the catalogue's copy (a later re-encode of the
    // same picture, made smaller for the Material library's cap); old.sha256 is always the catalogue file's own fingerprint.
    const oldLock = T.old.lock || T.old.sha256;
    if (lock === oldLock || lock === T.old.sha256) { refused.push(asset + ": Evani.app still locks the old picture (" + lock.slice(0, 12) + "). Replace it there first (the owner's step), then run this again with the new lock."); continue; }
    if (lock !== T.sha256) { refused.push(asset + ": Evani.app locks " + lock.slice(0, 12) + ", which is neither the staged picture (" + T.sha256.slice(0, 12) + ") nor the old one (" + oldLock.slice(0, 12) + "). Nothing is changed."); continue; }
    if (csha === T.sha256 && T.status === "active") { done.push(asset + ": already active (the catalogue picture is the locked " + T.sha256.slice(0, 12) + ")"); continue; }
    if (csha !== T.old.sha256 && csha !== T.sha256) { refused.push(asset + ": the catalogue picture changed since it was staged (" + (csha ? csha.slice(0, 12) : "missing") + ", expected " + T.old.sha256.slice(0, 12) + "). Nothing is changed."); continue; }
    const sup = path.join(dir, "superseded", path.basename(T.old.catalogue));
    steps.push({ asset, T, cat, staged, sb, cb: csha === T.old.sha256 ? cb : null, sup });
  }
  return { root, mf, M, steps, refused, done };
}

export function apply(P) {
  const refF = path.join(P.root, "catalog/procedural/references.json"), libF = path.join(P.root, "catalog/procedural/library.json");
  let refs = fs.readFileSync(refF, "utf8"), lib = fs.readFileSync(libF, "utf8");
  // every text edit first (a refusal leaves every file as it was), then the files
  for (const s of P.steps) {
    refs = editReferences(refs, s.asset, s.T.after.references_note);
    lib = editLibrary(lib, s.asset, s.T.after.references_note, s.T.after.reference_status ?? null).text;
  }
  for (const s of P.steps) {
    if (s.cb) {
      fs.mkdirSync(path.dirname(s.sup), { recursive: true });
      if (fs.existsSync(s.sup) && sha(fs.readFileSync(s.sup)) !== s.T.old.sha256) throw new Error(s.sup + " exists and is another picture: nothing is overwritten");
      fs.writeFileSync(s.sup, s.cb);
      if (sha(fs.readFileSync(s.sup)) !== s.T.old.sha256) throw new Error("the old picture's copy in " + s.sup + " does not match its SHA-256");
    }
    fs.writeFileSync(s.cat, s.sb);
    if (sha(fs.readFileSync(s.cat)) !== s.T.sha256) throw new Error(s.T.old.catalogue + " does not hold the staged picture after the write");
  }
  fs.writeFileSync(refF, refs); fs.writeFileSync(libF, lib);
  const mt = fs.readFileSync(P.mf, "utf8");
  for (const s of P.steps) { P.M.targets[s.asset].status = "active"; P.M.targets[s.asset].superseded = path.relative(path.dirname(P.mf), s.sup).replace(/\\/g, "/"); }
  fs.writeFileSync(P.mf, JSON.stringify(P.M, null, 1).replace(/\n/g, eol(mt)) + eol(mt));
}

// Evani.App's render size for a reference picture (its server's commonsStudio.ts shotSizeFor and SHOT_SIZE_LIMITS):
// 1536 wide in the picture's own shape, the height made even; each side 256 to 2048 px, at most 1536 x 1536 px in all.
// Every view the server renders for the item is this size, so a reference of another shape needs it in the seed (the
// item's size otherwise stays 1536x1024, a 3:2 frame against a wider picture).
export function shotSize(w, h) {
  const H = Math.round((1536 * h) / w / 2) * 2;
  if (!(w > 0 && h > 0) || H < 256 || H > 1536) throw new Error("a " + w + "x" + h + " picture gives no usable render size");
  return "1536x" + H;
}
const pngSize = b => (b.length > 24 && b.readUInt32BE(0) === 0x89504e47 ? [b.readUInt32BE(16), b.readUInt32BE(20)] : null);

// Evani.App's kind rules (its protocol/commons.ts KindRules, as its readKindRules keeps them) for a scene-class asset
// whose reference is a still from a standing player's camera: judged as a scene, with the camera its picture was made
// with in catalog/procedural/ref_classes.json (the asset's staged camera, else its own, else its category's), so the
// website's kind and the project's reference class agree. Evani.App's own seed maker reads only an asset's plain camera
// words and the category's, never the staged ones (for Short grass and Scree slopes it gives "horizon on the upper
// third", a near-level camera at pitch -7.3), so these are written here.
// - horizon: where the words put it, as a share of the height from the bottom; the pitch is then solved from it for this
//   render size, the field of view being horizontal (Evani.App's pitchForHorizon, the same geometry).
// - "above the top of the frame" (a ground cover looking down, no sky): the format has no "no horizon", so horizon 1,
//   its top edge; the pitch comes from the aim ("pitched down about N degrees") and is checked to put the horizon above
//   the frame at this render size. Evani.App's reviewer line reads the horizon; the pitch aims the server's camera.
// - words longer than the server keeps (400 characters) are cut at the last "; " or ". " inside them.
const KEEP = 400;
const fit = (x, what) => {
  if (x.length <= KEEP) return x;
  const i = Math.max(x.lastIndexOf("; ", KEEP), x.lastIndexOf(". ", KEEP));
  if (i < 0) throw new Error(what + " is longer than " + KEEP + " characters with no \"; \" or \". \" to cut at");
  return x.slice(0, i);
};
const HORIZON_WORDS = [[/above the top of the frame/, 1], [/bottom tenth/, 0.1], [/bottom (?:fifth|5th)/, 0.2], [/bottom quarter/, 0.25], [/bottom third|lower third/, 1 / 3], [/upper third|top third/, 2 / 3], [/upper quarter|top quarter/, 0.75], [/near the middle|middle|centre|center|level/, 0.5]];
export function horizonShare(words) {
  const w = String(words || "").toLowerCase();
  const n = /(\d+(?:\.\d+)?)\s*%/.exec(w); // "about 12% up the frame", as Evani.App's horizonOf reads it
  if (n) return Math.min(0.98, Math.max(0.02, Number(n[1]) / 100));
  for (const [re, h] of HORIZON_WORDS) if (re.test(w)) return h;
  return null;
}
const deg = r => (r * 180) / Math.PI, rad = d => (d * Math.PI) / 180, r1 = x => Math.round(x * 10) / 10;
// The camera's pitch (degrees, + up, one decimal) that puts a flat world's horizon at `horizon` (share of the height from
// the bottom) for this horizontal field of view and render size: Evani.App's pitchForHorizon, the same geometry.
export function pitchFor(fov, horizon, size = WORDS_SIZE) {
  const [w, h] = String(size).split("x").map(Number), tanV = Math.tan(rad(fov) / 2) / (w / h);
  return -r1(deg(Math.atan((2 * horizon - 1) * tanV))) || 0;
}
// The size the tab's words are worked out at when no picture gives one (the 16:9 frame the scene pictures are made in).
export const WORDS_SIZE = "1536x864";
// How the scene template says the camera points ({aim} in ref_classes.json classes.scene.template): the camera's own aim
// words when it has them, else from the pitch its horizon needs: "level" when that is under a degree, otherwise "tilted up
// about N degrees" or "tilted down about N degrees" (N whole degrees). A kept pitch (the website's) gives the words itself.
export function aimWords(cam = {}, size = WORDS_SIZE, pitch = null) {
  if (typeof cam.aim === "string" && cam.aim.trim()) return cam.aim.trim();
  let p = pitch;
  if (p == null) {
    const share = horizonShare(cam.horizon);
    if (share == null || share >= 1) return "level";
    p = pitchFor(Number(cam.fov ?? 60), share, size);
  }
  const n = Math.round(Math.abs(Number(p)));
  return n < 1 ? "level" : "tilted " + (p > 0 ? "up" : "down") + " about " + n + " degree" + (n === 1 ? "" : "s");
}
// opt.words "player" reads the asset's own player-camera words (camera, show, time; never the staged ones), as the scene
// template does (sceneWords); opt.horizon, opt.show and opt.time replace those words; opt.pitch keeps a pitch the website
// already holds instead of solving it.
export function websiteKind(root, asset, size, opt = {}) {
  const R = JSON.parse(fs.readFileSync(path.join(root, "catalog/procedural/ref_classes.json"), "utf8"));
  const L = JSON.parse(fs.readFileSync(path.join(root, "catalog/procedural/library.json"), "utf8"));
  const cat = L.categories.find(c => c.assets.some(a => a.feature === asset));
  if (!cat) throw new Error(asset + ": not in library.json");
  const cls = cat.assets.find(a => a.feature === asset).ref_class ?? cat.ref_class;
  if (cls !== "scene") throw new Error(asset + ": its reference class is " + cls + ", not scene");
  const A0 = R.assets[asset] || {}, C = R.categories[cat.id] || {}, player = opt.words === "player";
  const A = player ? { camera: { ...(C.camera || {}), ...(A0.camera || {}), ...(opt.horizon ? { horizon: opt.horizon } : {}) }, show: opt.show || A0.show, time: opt.time || A0.time } : A0;
  const st = player ? null : A.staged || null;
  const cam = (st && st.camera) || A.camera || C.camera || {}, from = st && st.camera ? "staged" : A.camera ? "asset" : "category";
  const fov = Number(cam.fov ?? C.camera?.fov ?? 60);
  const horizon = horizonShare(cam.horizon);
  if (horizon == null) throw new Error(asset + ": its " + from + " camera's horizon words give no place in the frame (" + JSON.stringify(cam.horizon) + ")");
  const [w, h] = size.split("x").map(Number), tanV = Math.tan(rad(fov) / 2) / (w / h);
  let pitch;
  if (horizon === 1) {
    const down = /pitched down about (\d+(?:\.\d+)?) degrees/.exec(cam.aim || "");
    if (!down) throw new Error(asset + ": a horizon above the frame needs an aim \"pitched down about N degrees\" (" + JSON.stringify(cam.aim) + ")");
    pitch = -Number(down[1]);
    const horizonAt = 0.5 + (0.5 * Math.tan(rad(-pitch))) / tanV; // share of the height from the bottom
    if (horizonAt <= 1) throw new Error(asset + ": pitched down " + -pitch + " degrees at " + size + " the horizon would be " + Math.round(horizonAt * 100) + "% up the frame, inside the picture");
  } else pitch = pitchFor(fov, horizon, size);
  if (opt.pitch != null) { if (horizon === 1 || !Number.isFinite(Number(opt.pitch))) throw new Error(asset + ": a kept pitch needs a horizon inside the frame and a number"); pitch = Number(opt.pitch); }
  const show = (st && st.show) || A.show || C.show, time = (st && st.time) || A.time || C.time;
  const review = (R.classes.scene.review || []).filter(x => typeof x === "string").map(x => x.slice(0, KEEP)).slice(0, 8);
  return { refClass: "scene", framing: "scene", views: 1, ...(review.length ? { review } : {}), scene: { fov, horizon: Math.round(horizon * 1000) / 1000, pitch, eye: 1.7, ...(show ? { show: fit(show, asset + "'s show") } : {}), ...(time ? { time: fit(time, asset + "'s time") } : {}) } };
}

// The owner's seed file for Evani.App's `commons-admin.ts reference --file <seed>` (pictures relative to the seed file),
// with each item's kind and render size, so `reference` sets them with the picture and `kinds` finds them.
export function seed(o) {
  const root = path.resolve(o.root || path.join(path.dirname(fileURLToPath(import.meta.url)), "..", ".."));
  const mf = path.resolve(root, o.manifest), M = JSON.parse(fs.readFileSync(mf, "utf8")), out = path.resolve(root, o.seed);
  const items = Object.entries(M.targets).map(([asset, T]) => {
    const pic = path.join(path.dirname(mf), T.staged), b = fs.readFileSync(pic), wh = pngSize(b);
    if (sha(b) !== T.sha256) throw new Error(asset + ": the staged picture does not match the manifest's SHA-256");
    if (!wh || wh[0] !== T.width || wh[1] !== T.height) throw new Error(asset + ": the staged picture is " + (wh ? wh.join("x") : "not a PNG") + ", not the manifest's " + T.width + "x" + T.height);
    const size = shotSize(wh[0], wh[1]);
    return { asset, style: M.style, name: T.name, category: T.category, prompt: T.prompt, reference: path.relative(path.dirname(out), pic).replace(/\\/g, "/"), generator: T.generator, made: T.made, kind: websiteKind(root, asset, size), size };
  });
  fs.mkdirSync(path.dirname(out), { recursive: true });
  fs.writeFileSync(out, JSON.stringify({ items }, null, 1) + "\n");
  return items;
}

function main() {
  let o; try { o = parseArgs(process.argv.slice(2)); } catch (e) { console.error("swap_locked_target: " + e.message); process.exit(2); }
  if (o.seed) { const it = seed(o); console.log("seed file " + o.seed + ": " + it.map(x => x.asset + "@" + x.style + " (judged as a " + x.kind.framing + ", pitch " + x.kind.scene.pitch + ", horizon " + x.kind.scene.horizon + ", size " + x.size + ")").join(", ")); return; }
  let P; try { P = plan(o); } catch (e) { console.error("swap_locked_target: " + e.message); process.exit(2); }
  P.done.forEach(x => console.log("ok      " + x));
  P.refused.forEach(x => console.log("REFUSED " + x));
  P.steps.forEach(s => console.log((o.apply ? "swap    " : "would   ") + s.asset + ": " + s.T.old.catalogue + " " + s.T.old.sha256.slice(0, 12) + " -> " + s.T.sha256.slice(0, 12) + (s.cb ? "; old kept as " + path.relative(P.root, s.sup).replace(/\\/g, "/") : "") + "; references.json note" + (s.T.after.reference_status ? ", library.json realism note and reference_status" : "")));
  if (P.refused.length) { console.log("Nothing was changed."); process.exit(1); }
  if (!P.steps.length) return;
  if (!o.apply) { console.log("Dry run: add --apply to do it."); return; }
  apply(P);
  console.log("Done. Next: cargo xtask check; the tab finds the new locked picture by its hash and re-scores the rounds scored against the old one (lockaudit.js).");
}
if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) main();
