// The owner's seed file that sets the right kind and locked prompt on Evani.app items whose reference picture stays as
// it is: a scene-class asset (catalog/procedural/library.json) whose picture on the website is already a still from the
// player's camera, while the website still judges it as a studio object because its locked prompt is the old
// "Studio photo of ..." wording (docs/BLOCK_TREE_AUDIT.md, "Website kinds that disagree with the project").
//
//   node tools/procedural/kind_fix_seed.mjs --manifest tools/procedural/audit/kind_fix_2026_11_13/kinds.json --seed <out.json>
//
// The manifest's "fix" lists the items, each with the reference_sha256 Evani.app locked for it when it was read ("lock")
// and what its picture was seen to show ("looked_at": a still from the player's camera; a studio still is never listed
// there, as the fingerprint alone can't tell). The catalogue picture
// (apps/material-view/assets/proc-refs/<asset>.jpg) must be that very picture, byte for byte, or the asset is refused:
// the seed names the same picture, so Evani.App's `commons-admin.ts reference --file <seed>` changes only the prompt,
// the kind and the render size (its "already has this reference" check compares the picture and the prompt). For each
// asset it writes:
//   - prompt: the scene template (ref_classes.json classes.scene, "Player-camera photo of ...", the same words as
//     Evani.App's copy of the tab) filled with the asset's player-camera words (scenePrompt); only an item whose picture
//     is the attribute's neutral staging ("words": "staged" with its words_why) takes the tab's staged description
//     (tools/studio/commons-tab-test/attribute-staging.mjs --show). "scene_words" replace words the picture contradicts and
//     "pin" keeps a value the website already holds (both with their pin_why); studio wording is refused;
//   - kind: judged as a scene from the same words (swap_locked_target.mjs websiteKind);
//   - each fix's "live" is what the website held when last read (read-only), so the tests show where the seed differs;
//   - size: the server's render size for the picture's shape (swap_locked_target.mjs shotSize);
//   - name, category, generator ("Evani realism pass (Evani.Dev catalogue)", what Evani.App's seed maker gave them).
// It changes nothing here and never reads or writes anything on Evani.app.
import fs from "node:fs";
import path from "node:path";
import crypto from "node:crypto";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { websiteKind, shotSize, aimWords, WORDS_SIZE } from "./swap_locked_target.mjs";

const sha = b => crypto.createHash("sha256").update(b).digest("hex");
const ROOT_DEFAULT = path.join(path.dirname(fileURLToPath(import.meta.url)), "..", "..");
export const GENERATOR = "Evani realism pass (Evani.Dev catalogue)";

export function parseArgs(argv) {
  const o = { manifest: "", seed: "", root: "" };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i], v = () => { const x = argv[++i]; if (x == null) throw new Error(a + " needs a value"); return x; };
    if (a === "--seed") o.seed = v();
    else if (a === "--manifest") o.manifest = v();
    else if (a === "--root") o.root = v();
    else throw new Error("unknown argument " + a);
  }
  if (!o.seed) throw new Error("--seed <out.json> is needed");
  if (!o.manifest) throw new Error("--manifest <kinds.json> is needed");
  return o;
}

// A PNG's or a baseline/progressive JPEG's pixel size from its header.
export function pictureSize(b) {
  if (b.length > 24 && b.readUInt32BE(0) === 0x89504e47) return [b.readUInt32BE(16), b.readUInt32BE(20)];
  if (b[0] !== 0xff || b[1] !== 0xd8) return null;
  for (let i = 2; i + 9 < b.length;) {
    if (b[i] !== 0xff) { i++; continue; }
    const m = b[i + 1];
    if (m >= 0xc0 && m <= 0xcf && m !== 0xc4 && m !== 0xc8 && m !== 0xcc) return [b.readUInt16BE(i + 7), b.readUInt16BE(i + 5)];
    i += 2 + b.readUInt16BE(i + 2);
  }
  return null;
}

// A picture's real format from its first bytes (its magic number), never from its name.
export function pictureFormat(b) {
  if (b.length > 8 && b.readUInt32BE(0) === 0x89504e47 && b.readUInt32BE(4) === 0x0d0a1a0a) return "png";
  if (b.length > 3 && b[0] === 0xff && b[1] === 0xd8 && b[2] === 0xff) return "jpg";
  if (b.length > 12 && b.toString("latin1", 0, 4) === "RIFF" && b.toString("latin1", 8, 12) === "WEBP") return "webp";
  return null;
}
const EXT_FORMAT = { ".png": "png", ".jpg": "jpg", ".jpeg": "jpg", ".webp": "webp" };
// Why a picture can't be named in a seed: its bytes are no known picture, or its name says another format than its bytes
// (Evani.App's side refuses a .jpg whose bytes are PNG). null when the name and the bytes agree.
export function nameBytesClash(file, b) {
  const f = pictureFormat(b), n = EXT_FORMAT[path.extname(file).toLowerCase()];
  if (!f) return path.basename(file) + " is not a PNG, JPEG or WebP picture by its bytes";
  if (n !== f) return path.basename(file) + " is named " + (n || path.extname(file) || "without a picture extension") + " but its bytes are " + f.toUpperCase();
  return null;
}

// The scene template: a scene-class item's locked prompt as a still from the player's camera. The words are the class's own
// in catalog/procedural/ref_classes.json (classes.scene.template, lead_photoreal "Player-camera photo of"), the same text
// Evani.App's copy of the tab carries (its classes.js), filled the way the tab fills it (refclass.js classPrompt) with the
// asset's player-camera words (its camera's fov and horizon, show, time; never the staged ones). w.what, w.horizon,
// w.show and w.time replace a word where the picture or the website needs another. {aim} says how the camera points
// (swap_locked_target.mjs aimWords): "level" only when its pitch is under a degree, else "tilted up/down about N degrees",
// worked out at the picture's render size w.size (the tab's copy at WORDS_SIZE), or from a kept pitch w.pitch, so the
// words agree with the kind's pitch.
export function scenePrompt(root, asset, style = "photoreal", w = {}) {
  const R = JSON.parse(fs.readFileSync(path.join(root, "catalog/procedural/ref_classes.json"), "utf8"));
  const L = JSON.parse(fs.readFileSync(path.join(root, "catalog/procedural/library.json"), "utf8"));
  const cat = L.categories.find(c => c.assets.some(a => a.feature === asset));
  if (!cat) throw new Error(asset + ": not in library.json");
  const info = cat.assets.find(a => a.feature === asset), C = R.classes.scene, A = R.assets[asset] || {}, K = R.categories[cat.id] || {};
  if ((info.ref_class ?? cat.ref_class) !== "scene") throw new Error(asset + ": not a scene-class asset");
  const sn = style === "photoreal" ? "Photoreal" : style.replace(/(^|-)([a-z])/g, (_, d, c) => (d ? " " : "") + c.toUpperCase());
  const fill = (t, v) => String(t).replace(/\{(\w+)\}/g, (m, k) => (v[k] != null ? String(v[k]) : m));
  const lead = fill(style === "photoreal" ? C.lead_photoreal : C.lead_other, { style: sn });
  const cam = { ...(K.camera || {}), ...(A.camera || {}) };
  const v = { lead, what: w.what || info.name + " (" + cat.name + ")", style: sn, show: w.show || A.show || K.show || "the asset in its place in the world", fov: cam.fov ?? 60, horizon: w.horizon || cam.horizon, time: w.time || A.time || K.time || "Daylight" };
  v.aim = aimWords({ ...cam, horizon: v.horizon }, w.size || WORDS_SIZE, w.pitch ?? null);
  if (!v.horizon) throw new Error(asset + ": no horizon words for the scene template");
  const s = fill(C.template, v).replace(/\s+/g, " ").replace(/\.\s*\./g, ".").trim();
  if (/\{\w+\}/.test(s)) throw new Error(asset + ": the scene template left a gap: " + s.match(/\{\w+\}/)[0]);
  return s;
}

// The corrected description the tab gives the asset's column today.
export function correctedPrompt(root, categoryId, name) {
  const r = spawnSync(process.execPath, [path.join(root, "tools/studio/commons-tab-test/attribute-staging.mjs"), "--show", categoryId + "|" + name], { cwd: root, encoding: "utf8", windowsHide: true, maxBuffer: 16 << 20 });
  const at = (r.stdout || "").indexOf("{");
  if (r.status !== 0 || at < 0) throw new Error(name + ": attribute-staging.mjs --show gave no texts (" + (r.stderr || "").trim().slice(0, 200) + ")");
  const p = JSON.parse(r.stdout.slice(at)).prompt;
  if (typeof p !== "string" || p.trim().length < 40) throw new Error(name + ": no corrected prompt");
  if (/studio photo of|neutral grey backdrop/i.test(p)) throw new Error(name + ": the corrected prompt is still studio wording");
  return p.trim();
}

export function build(o) {
  const root = path.resolve(o.root || ROOT_DEFAULT), out = path.resolve(root, o.seed);
  const L = JSON.parse(fs.readFileSync(path.join(root, "catalog/procedural/library.json"), "utf8"));
  const M = JSON.parse(fs.readFileSync(path.resolve(root, o.manifest), "utf8"));
  const items = [], refused = [], copies = [];
  for (const [asset, F] of Object.entries(M.fix || {})) {
    const lock = String(F.lock || "");
    if (!/^[0-9a-f]{64}$/.test(lock) || !String(F.looked_at || "").trim()) { refused.push(asset + ": the manifest needs its lock (a SHA-256) and what its picture was seen to show"); continue; }
    const cat = L.categories.find(c => c.assets.some(a => a.feature === asset));
    if (!cat) { refused.push(asset + ": not in library.json"); continue; }
    const info = cat.assets.find(a => a.feature === asset), pic = path.join(root, "apps/material-view/assets/proc-refs", asset + ".jpg");
    if (!fs.existsSync(pic)) { refused.push(asset + ": no catalogue picture"); continue; }
    const b = fs.readFileSync(pic);
    if (sha(b) !== lock) { refused.push(asset + ": the catalogue picture is " + sha(b).slice(0, 12) + ", not the website's lock " + lock.slice(0, 12) + "; this seed only fixes the kind and prompt of a picture that stays, so it is left out"); continue; }
    const wh = pictureSize(b);
    if (!wh) { refused.push(asset + ": the picture's size can't be read"); continue; }
    // The seed names a file whose name and bytes agree: a catalogue picture misnamed for its bytes (a PNG saved as .jpg)
    // gets a byte-for-byte copy beside the seed, named for its bytes; the website's lock is the same fingerprint.
    let ref = pic;
    const clash = nameBytesClash(pic, b);
    if (clash) {
      const f = pictureFormat(b);
      if (!f) { refused.push(asset + ": " + clash); continue; }
      ref = path.join(path.dirname(out), "kind-fix-refs", asset + "." + f);
      copies.push({ asset, from: pic, to: ref, why: clash });
    }
    if (nameBytesClash(ref, b)) { refused.push(asset + ": " + nameBytesClash(ref, b)); continue; }
    try {
      const size = shotSize(wh[0], wh[1]), style = M.style || "photoreal";
      // A scene-class item gets the scene template (a still from the player's camera) and a kind from the same words.
      // Only a picture made on the attribute's neutral staging says so in the manifest ("words": "staged", with why):
      // then the tab's staged description and the staged camera. Studio wording is never written.
      const staged = F.words === "staged";
      if (staged && !String(F.words_why || "").trim()) throw new Error("\"words\": \"staged\" needs its words_why");
      const W = F.scene_words || {}, pin = F.pin || {};
      if ((F.scene_words || F.pin) && !String(F.pin_why || "").trim()) throw new Error("scene_words and pin need their pin_why");
      const prompt = staged ? correctedPrompt(root, cat.id, info.name) : scenePrompt(root, asset, style, { what: pin.what, horizon: W.horizon, show: W.show, time: W.time, size, pitch: pin.pitch });
      if (/studio photo of|neutral grey backdrop|whole object in frame/i.test(prompt)) throw new Error("the prompt is studio wording");
      const kind = staged ? websiteKind(root, asset, size) : websiteKind(root, asset, size, { words: "player", horizon: W.horizon, show: W.show, time: W.time, pitch: pin.pitch });
      items.push({ asset, style, name: info.name, category: cat.id, prompt, reference: path.relative(path.dirname(out), ref).replace(/\\/g, "/"), generator: GENERATOR, kind, size });
    } catch (e) { refused.push(asset + ": " + e.message); }
  }
  return { out, items, refused, copies };
}

// Writes the copies and the seed. Before the seed is written every picture it names is read back from disk: it must be
// the website's lock, with a name that agrees with its bytes, or the seed is not written.
export function write(B, M) {
  for (const c of B.copies) { fs.mkdirSync(path.dirname(c.to), { recursive: true }); fs.copyFileSync(c.from, c.to); }
  const bad = [];
  for (const it of B.items) {
    const f = path.resolve(path.dirname(B.out), it.reference), b = fs.readFileSync(f);
    if (sha(b) !== M.fix[it.asset].lock) bad.push(it.asset + ": " + it.reference + " is not the website's lock");
    const clash = nameBytesClash(f, b);
    if (clash) bad.push(it.asset + ": " + clash);
  }
  if (bad.length) return bad;
  fs.mkdirSync(path.dirname(B.out), { recursive: true });
  fs.writeFileSync(B.out, JSON.stringify({ items: B.items }, null, 1) + "\n");
  return [];
}

function main() {
  let o; try { o = parseArgs(process.argv.slice(2)); } catch (e) { console.error("kind_fix_seed: " + e.message); process.exit(2); }
  const B = build(o);
  B.refused.forEach(x => console.log("REFUSED " + x));
  if (B.refused.length) { console.log("Nothing was written."); process.exit(1); }
  const M = JSON.parse(fs.readFileSync(path.resolve(path.resolve(o.root || ROOT_DEFAULT), o.manifest), "utf8"));
  const bad = write(B, M);
  bad.forEach(x => console.log("REFUSED " + x));
  if (bad.length) { console.log("The seed was not written."); process.exit(1); }
  B.copies.forEach(c => console.log("copy    " + c.asset + ": " + c.why + "; the seed names a byte-for-byte copy, " + path.relative(path.dirname(B.out), c.to).replace(/\\/g, "/")));
  B.items.forEach(x => console.log("seed    " + x.asset + "@" + x.style + ": judged as a " + x.kind.framing + ", fov " + x.kind.scene.fov + ", horizon " + x.kind.scene.horizon + ", pitch " + x.kind.scene.pitch + ", size " + x.size + "; the picture stays"));
  console.log("seed file " + o.seed);
}
if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) main();
