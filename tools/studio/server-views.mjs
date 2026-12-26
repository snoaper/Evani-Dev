// The Evani.commons server's own pictures of a studio-object asset, shot on this PC before a round is scored.
//
// Why (Pebbles, column 71, 2026-11-11): round 3 scored 76/100 on a picture from the asset's dev scene
// (examples/proc-field, feature `pebbles`: a 20 degree lens, a grey sweep, its own key light and contact
// passes). The server drops examples/proc-field/** from every package and shoots the asset alone in the
// render app examples/proc-field/apps/commons-render with its own orbit cameras and sun, so the published
// version showed smaller, darker stones under a sky band and scored 3.0. A round is now shot and scored
// through the server's staging instead (docs/ASSET_STUDIO_GUIDE.md "Server views").
//
//   node tools/studio/server-views.mjs build --root <worktree> --asset <library key> --dist <dist>
//        trunk build of commons-render with only that asset's library feature, as the server builds it.
//        --offscreen also builds <dist>-offscreen (the same plus `live`), the backup for shoot: when a
//        browser screenshot is unusable, asset-shoot.mjs retakes it through the engine's own read-back.
//   node tools/studio/server-views.mjs shoot --dist <dist> --out <folder> [--asset <key>] [--seed 1] [--size 1536x1024]
//        the six views of the server's object plan: view0 (the asset's reference camera, `camera` in
//        catalog/procedural/references.json, as the server holds it; none: yaw 0, pitch 20, the framing
//        distance, sun 135/40), low, behind, close, edge and light
//        (the sun moved), at the server's size, plus stats.json and sheet.png (all six, labelled)
//        --stats-only: stats.json only, no pictures (the triangle count of a round whose engine can't draw its studio)
//   node tools/studio/server-views.mjs plan [--asset <key>] [--seed 1] [--camera '{"cam_yaw_deg":0,...}'] [--studio '{...}']
//        prints the shots file only
//   node tools/studio/server-views.mjs check-set --picture <png> [--asset <key>] [--studio '{...}']
//        exit 5 when the picture's backdrop or floor is not the object's studio (references.json `studio`)
//
// The set is checked twice (2026-11-21, Pebbles round 3 again): a packer re-shot round 3 on the round's own commit,
// an engine from before the grey studio sweep (Evani.Dev 84f0be93), and shoot only said a NOTE and shot every view
// on the outdoor sky; the blue sky over a beige floor went in as the round's picture. Now shoot refuses (exit 5)
// a studio object on a build without the sweep before anything is shot (build again with the main branch merged
// in, or --stats-only for the count), and checks every picture it took against the studio's greys and warmth
// (`studioPictureProblems`, the owner's tolerances in tools/studio/studio-measure.py): a picture off the set is
// renamed `<view>.wrong-set.png`, so it can't be copied as a round picture, and shoot exits 5.
//
// Per-object studio (2026-11-11): an object's `studio` in references.json (its reference picture's backdrop and floor
// grey and warmth, measured with tools/studio/studio-measure.py) goes on every view as kit.proc_field.studio_backdrop,
// studio_floor and studio_warmth, and a camera's `cam_aim_y` and `cam_lens_deg` as kit.proc_field.cam_aim_y and
// cam_lens_deg, as the server passes them; an asset without them gets the same params as before.
//
// The plan copies Evani.App's drawPlan (platform/server/src/commons.ts, "object" kind) and its xorshift
// draws: view0 and the light family are the server's exactly; the hidden views' angles are drawn per job
// on the server, so a fixed seed here gives views from the same ranges, not the same angles.
// Headless, muted Chrome through asset-shoot.mjs and shot-sheet.mjs (each closes its own browser). Run it
// through run-low.mjs; its children inherit the low priority.
import { spawnSync } from "node:child_process";
import { mkdirSync, writeFileSync, existsSync, readFileSync, readdirSync, renameSync } from "node:fs";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
// The wait before the first shot (docs/EVANI_COMMONS.md "Ready to shoot"): the engine's ready signal, else 40 s.
import { buildText, warmFor } from "./scene-setup.mjs";
// The staging check's corner reader (one reading of a picture's backdrop for every tool) and the PNG reader.
import { topCorners, toRgba, GREY_TOL } from "./asset-pair-check.mjs";
import { decodePng } from "./visual-review.mjs";

/** The server's camera when it holds none for an item (commons.ts `DEFAULT_CAMERA`). */
export const DEFAULT_CAMERA = Object.freeze({ cam_yaw_deg: 0, cam_pitch_deg: 20, cam_dist_scale: 1, sun_yaw_deg: 135, sun_pitch_deg: 40 });
export const SERVER_BASE = DEFAULT_CAMERA;
/** The bounds a reference camera is held to (commons.ts `CAMERA_RANGES`; evani-guide's reference_cameras.rs).
 *  `cam_aim_y` (the aim above the asset's centre, in bounds radii) and `cam_lens_deg` (the vertical lens) are optional:
 *  left out, the render app's own (0 and 50) stand and no param is sent. */
export const CAMERA_RANGES = Object.freeze({
  cam_yaw_deg: [-360, 360],
  cam_pitch_deg: [-10, 85],
  cam_dist_scale: [0.3, 3],
  sun_yaw_deg: [-360, 360],
  sun_pitch_deg: [5, 89],
  cam_aim_y: [-1, 1],
  cam_lens_deg: [10, 90],
});
/** The camera keys a view only carries when the camera sets them, and their params. */
export const OPTIONAL_CAMERA = Object.freeze({ cam_aim_y: "kit.proc_field.cam_aim_y", cam_lens_deg: "kit.proc_field.cam_lens_deg" });

/** commons.ts `readCameraParams`: any of the params over the default; none, or one out of range: null. */
export function readCameraParams(raw) {
  if (!raw || typeof raw !== "object" || Array.isArray(raw)) return null;
  const out = { ...DEFAULT_CAMERA };
  let any = false;
  for (const [k, [lo, hi]] of Object.entries(CAMERA_RANGES)) {
    const v = raw[k];
    if (v === undefined) continue;
    if (typeof v !== "number" || !Number.isFinite(v) || v < lo || v > hi) return null;
    out[k] = v;
    any = true;
  }
  return any ? out : null;
}

/** The bounds an object's studio is held to (evani-guide's reference_cameras.rs `STUDIO_RANGES`): 8-bit greys as its
 *  reference shows them, and red minus blue. */
export const STUDIO_RANGES = Object.freeze({ backdrop_grey: [40, 230], floor_grey: [40, 230], warmth: [-40, 40] });
/** The render app's params for a studio's values. */
export const STUDIO_PARAMS = Object.freeze({ backdrop_grey: "kit.proc_field.studio_backdrop", floor_grey: "kit.proc_field.studio_floor", warmth: "kit.proc_field.studio_warmth" });

/** An object's studio: both greys (and the warmth, default 0) in range; anything else: null (the sweep's own). */
export function readStudio(raw) {
  if (!raw || typeof raw !== "object" || Array.isArray(raw)) return null;
  const out = { warmth: 0 };
  for (const [k, [lo, hi]] of Object.entries(STUDIO_RANGES)) {
    const v = raw[k];
    if (v === undefined && k === "warmth") continue;
    if (typeof v !== "number" || !Number.isFinite(v) || v < lo || v > hi) return null;
    out[k] = v;
  }
  for (const k of Object.keys(raw)) if (!(k in STUDIO_RANGES)) return null;
  return out;
}

/** A studio's view params (none for no studio). */
export function studioParams(studio) {
  const st = readStudio(studio);
  if (!st) return {};
  const r1 = (n) => Math.round(n * 10) / 10;
  return Object.fromEntries(Object.entries(STUDIO_PARAMS).map(([k, p]) => [p, r1(st[k])]));
}

/** The library feature of a key (`rocks-pebbles@photoreal` -> `rocks-pebbles`). */
export const featureOf = (key) => String(key).split("@")[0];

/** An asset's entry in catalog/procedural/references.json, or null. */
function referenceEntry(root, asset) {
  const file = join(resolve(root), "catalog", "procedural", "references.json");
  if (!asset || !existsSync(file)) return null;
  return JSON.parse(readFileSync(file, "utf8"))?.assets?.[featureOf(asset)] ?? null;
}
/** The reference camera catalog/procedural/references.json holds for an asset (as the server reads it), or null. */
export function referenceCamera(root, asset) {
  return readCameraParams(referenceEntry(root, asset)?.camera);
}
/** The studio catalog/procedural/references.json holds for an asset, or null. */
export function referenceStudio(root, asset) {
  return readStudio(referenceEntry(root, asset)?.studio);
}
/** The server's picture size for an item without its own (commons.ts drawPlan's `size`). */
export const SERVER_SIZE = "1536x1024";

/** A JPEG's or PNG's pixel size from its header, or null. */
export function pictureSize(buf) {
  if (buf.length > 24 && buf.readUInt32BE(0) === 0x89504e47) return [buf.readUInt32BE(16), buf.readUInt32BE(20)];
  if (buf[0] !== 0xff || buf[1] !== 0xd8) return null;
  let i = 2;
  while (i + 9 < buf.length) {
    if (buf[i] !== 0xff) return null;
    const m = buf[i + 1];
    if (m >= 0xc0 && m <= 0xcf && m !== 0xc4 && m !== 0xc8 && m !== 0xcc) return [buf.readUInt16BE(i + 7), buf.readUInt16BE(i + 5)];
    i += 2 + buf.readUInt16BE(i + 2);
  }
  return null;
}

/** The size an object is shot at: 1536 wide in its reference picture's shape (the cube's reference is 16:9:
 *  1536x864), else the server's default. Evani.App's seed carries it as the item's `size`. */
export function referenceShotSize(root, asset) {
  const ref = referenceEntry(root, asset)?.reference;
  if (!ref) return SERVER_SIZE;
  const assets = join(resolve(root), "apps", "material-view", "assets");
  const file = join(assets, ref);
  if (!existsSync(file)) {
    // The public export carries the server's shot sizes without the pictures.
    const index = join(assets, "proc-refs", "index.json");
    const size = existsSync(index) && JSON.parse(readFileSync(index, "utf8")).references?.[ref]?.size;
    return /^1536x[1-9]\d*$/.test(size) ? size : SERVER_SIZE;
  }
  const wh = pictureSize(readFileSync(file));
  if (!wh || !wh[0] || !wh[1]) return SERVER_SIZE;
  return `1536x${Math.round((1536 * wh[1]) / wh[0] / 2) * 2}`;
}
/** The order and names of the server's object views. */
export const VIEW_NAMES = ["view0", "low", "behind", "close", "edge", "light"];

/** The server's object plan: [{ name, params }], the same params and draw order as drawPlan; a studio's params and a
 *  camera's aim and lens on every view. */
export function objectPlan(seed = 1, camera = null, studio = null) {
  let x = seed >>> 0 || 1;
  const rnd = (lo, hi) => {
    x ^= x << 13;
    x >>>= 0;
    x ^= x >>> 17;
    x ^= x << 5;
    x >>>= 0;
    return lo + ((x % 10_000) / 10_000) * (hi - lo);
  };
  const r1 = (n) => Math.round(n * 10) / 10;
  // The server's base: the item's camera read as commons.ts reads it (missing values the default's), else the default.
  const base = readCameraParams(camera) ?? DEFAULT_CAMERA;
  const fixed = {
    ...Object.fromEntries(Object.entries(OPTIONAL_CAMERA).filter(([k]) => base[k] !== undefined).map(([k, p]) => [p, Math.round(base[k] * 1000) / 1000])),
    ...studioParams(studio),
  };
  const v = (p) => {
    const all = { ...base, ...p };
    return {
      "kit.proc_field.cam_free": 1,
      "kit.proc_field.sun_free": 1,
      "kit.proc_field.cam_yaw_deg": r1(all.cam_yaw_deg),
      "kit.proc_field.cam_pitch_deg": r1(all.cam_pitch_deg),
      "kit.proc_field.cam_dist_scale": Math.round(all.cam_dist_scale * 1000) / 1000,
      "kit.proc_field.sun_yaw_deg": r1(all.sun_yaw_deg),
      "kit.proc_field.sun_pitch_deg": r1(all.sun_pitch_deg),
      ...fixed,
    };
  };
  // The same calls in the same order as the server, so its draws line up.
  const low = (() => { const p = rnd(4, 12); return v({ cam_pitch_deg: p, cam_yaw_deg: base.cam_yaw_deg + rnd(-30, 30) }); })();
  const behind = v({ cam_yaw_deg: base.cam_yaw_deg + rnd(150, 210) });
  const close = (() => { const d = base.cam_dist_scale * rnd(0.55, 0.7); return v({ cam_dist_scale: d, cam_yaw_deg: base.cam_yaw_deg + rnd(-20, 20) }); })();
  const edge = v({ cam_yaw_deg: base.cam_yaw_deg + 90, cam_pitch_deg: Math.min(base.cam_pitch_deg, 8) });
  const light = (() => { const y = base.sun_yaw_deg + rnd(90, 150); return v({ sun_yaw_deg: y, sun_pitch_deg: rnd(20, 50) }); })();
  return [
    { name: "view0", params: v({}) },
    { name: "low", params: low },
    { name: "behind", params: behind },
    { name: "close", params: close },
    { name: "edge", params: edge },
    { name: "light", params: light },
  ];
}

/** Whether a commons-render build can stage the grey studio sweep: its kit's `kit.proc_field.staging` param name is in
 *  the built module (as Evani.App's commonsWorker.ts `renderCapabilities` reads it). No dist (or nothing readable): null. */
export function buildHasStaging(dist) {
  if (!dist || !existsSync(dist)) return null;
  let found = false, any = false;
  for (const f of readdirSync(dist)) {
    if (!f.endsWith(".wasm") && !f.endsWith(".js")) continue;
    any = true;
    if (readFileSync(join(dist, f)).toString("latin1").includes("kit.proc_field.staging")) found = true;
  }
  return any ? found : null;
}

/** What the server will shoot an object with, read from catalog/procedural/references.json as server-views reads it:
 *  { asset, camera (null: the server's default), tuned (the catalogue holds a camera for it), studio, size }. */
export function resolveObject(root, asset) {
  const entry = referenceEntry(root, asset);
  return { asset: featureOf(asset), camera: referenceCamera(root, asset), tuned: !!entry?.camera, studio: referenceStudio(root, asset), size: referenceShotSize(root, asset) };
}

/** The assets whose reference camera is tuned (references.json holds a `camera` for them). */
export function tunedAssets(root) {
  const file = join(resolve(root), "catalog", "procedural", "references.json");
  if (!existsSync(file)) return [];
  return Object.entries(JSON.parse(readFileSync(file, "utf8"))?.assets ?? {}).filter(([, a]) => a && a.camera).map(([k]) => k);
}

/** Why a plan would not show an object as its reference is made (the 2026-11-11 Pebbles fault: the website showed the
 *  server's default camera and the outdoor sky): a tuned camera falling back to the default, a view staged on the sky
 *  (`staging` 2), a held studio or aim missing from a view. [] when it is right. `want` is resolveObject's answer;
 *  `hasStaging` false (a build without the sweep) can't honour a studio at all: an object with one is a problem there
 *  (2026-11-21: such a build drew Pebbles round 3 on the outdoor sky, and that went in as the round's picture). */
export function stagingProblems(plan, want, hasStaging = true) {
  const out = [];
  if (hasStaging === false && readStudio(want.studio)) out.push(`${want.asset}: this build has no grey studio sweep (an engine before Evani.Dev 84f0be93), so every view would show the outdoor sky, not its studio (backdrop ${want.studio.backdrop_grey}, floor ${want.studio.floor_grey}): build it again from a checkout with the main branch merged in (--stats-only measures the triangle count without pictures)`);
  const v0 = plan.find((v) => v.name === "view0")?.params ?? {};
  const cam = want.camera;
  if (want.tuned && !cam) out.push(`${want.asset}: references.json holds a camera, but it doesn't read (out of range?): the server would use its default`);
  if (cam) {
    const at = (k) => v0["kit.proc_field." + k];
    const isDefault = ["cam_yaw_deg", "cam_pitch_deg", "cam_dist_scale"].every((k) => at(k) === DEFAULT_CAMERA[k]);
    const differs = ["cam_yaw_deg", "cam_pitch_deg", "cam_dist_scale", "sun_yaw_deg", "sun_pitch_deg"].filter((k) => Math.abs(at(k) - cam[k]) > (k === "cam_dist_scale" ? 0.0005 : 0.05));
    if (isDefault && ["cam_yaw_deg", "cam_pitch_deg", "cam_dist_scale"].some((k) => cam[k] !== DEFAULT_CAMERA[k])) out.push(`${want.asset}: view0 is the server's default camera (yaw ${at("cam_yaw_deg")}, pitch ${at("cam_pitch_deg")}, distance ${at("cam_dist_scale")}), not its tuned one`);
    else if (differs.length) out.push(`${want.asset}: view0's ${differs.join(", ")} differ from its tuned camera`);
    for (const [k, p] of Object.entries(OPTIONAL_CAMERA)) if (cam[k] !== undefined && plan.some((v) => v.params[p] === undefined)) out.push(`${want.asset}: its camera's ${k} is missing from a view`);
  }
  for (const v of plan) if (v.params["kit.proc_field.staging"] === 2) out.push(`${want.asset}: ${v.name} is staged on the outdoor sky (kit.proc_field.staging 2), not the grey studio`);
  if (hasStaging && want.studio) {
    const sp = studioParams(want.studio);
    for (const v of plan) for (const [p, x] of Object.entries(sp)) if (v.params[p] !== x) { out.push(`${want.asset}: ${v.name} lacks its studio's ${p.slice(16)} ${x}`); break; }
  }
  return out;
}

/** How far a picture's set may be from its studio: the backdrop's grey ±4 of 255 and its colour cast (red minus blue)
 *  ±4 of the studio's warmth (the owner's tolerances, tools/studio/studio-measure.py `TOL`, 2026-11-11); the floor's
 *  grey ±12 (asset-pair-check.mjs GREY_TOL: the floor holds the sun's pool and the contact shadow, so it reads a few
 *  greys over the reference's; Pebbles view 0: 146.4 against 142.5). */
export const SET_TOL = Object.freeze({ grey: 4, warmth: 4, floor: GREY_TOL });
const luma = (c) => 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];

/** The floor's grey as tools/studio/studio-measure.py measures a reference's `floor_grey`: the median luminance of the
 *  bottom 10% of the frame in the outer 8% of columns each side (the sun warms the floor, so only its grey is held). */
export function floorGrey(img) {
  const edge = Math.max(1, Math.floor(img.width * 0.08)), y0 = img.height - Math.max(1, Math.floor(img.height * 0.1));
  const v = [];
  for (let y = y0; y < img.height; y++) for (const x0 of [0, img.width - edge]) for (let x = x0; x < x0 + edge; x++) { const o = (y * img.width + x) * 4; v.push(luma([img.data[o], img.data[o + 1], img.data[o + 2]])); }
  v.sort((a, b) => a - b);
  return v[v.length >> 1];
}

/** Why a picture is not on its object's studio (none when it is): its top corners (topCorners, the staging check's
 *  reading) against the backdrop's grey and warmth, and with `floor` (view 0: the reference's framing) the floor's grey
 *  (floorGrey). `img` is a decoded picture ({width, height, data} RGBA), `studio` the references.json studio (none: no
 *  check). The outdoor sky (2026-11-21: blue 117, 149, 185 over a beige floor at 193) fails both. */
export function studioPictureProblems(name, img, studio, { floor = true } = {}) {
  const st = readStudio(studio);
  if (!st) return [];
  const out = [];
  for (const [i, c] of topCorners(img).entries()) {
    const side = i ? "top-right" : "top-left";
    const l = luma(c), w = c[0] - c[2];
    if (Math.abs(l - st.backdrop_grey) > SET_TOL.grey) out.push(`${name}: the ${side} corner's grey is ${l.toFixed(1)} (${c.join(", ")}), not the studio's backdrop ${st.backdrop_grey} (±${SET_TOL.grey})`);
    else if (Math.abs(w - st.warmth) > SET_TOL.warmth) out.push(`${name}: the ${side} corner's colour (${c.join(", ")}: red minus blue ${w}) is not the studio's warmth ${st.warmth} (±${SET_TOL.warmth})`);
  }
  if (floor) {
    const f = floorGrey(img);
    if (Math.abs(f - st.floor_grey) > SET_TOL.floor) out.push(`${name}: the floor's grey is ${f.toFixed(1)}, not the studio's floor ${st.floor_grey} (±${SET_TOL.floor})`);
  }
  return out;
}

/** studioPictureProblems for a PNG file. */
export function studioFileProblems(file, studio, opts) {
  return studioPictureProblems(file, toRgba(decodePng(readFileSync(file))), studio, opts);
}

/** One line saying what a plan's view0 resolves to: the camera, the studio and the staging. */
export function resolvedLine(asset, plan, hasStaging) {
  const p = plan.find((v) => v.name === "view0")?.params ?? {};
  const g = (k) => p["kit.proc_field." + k];
  const st = g("staging") === 2 ? "the outdoor sky (staging 2)" : g("staging") === 1 ? "the grey studio sweep (staging 1)" : hasStaging === false ? "the outdoor sky (this build has no grey studio sweep)" : "auto: the grey studio sweep for the orbit views";
  const studio = g("studio_backdrop") !== undefined ? `backdrop ${g("studio_backdrop")}, floor ${g("studio_floor")}, warmth ${g("studio_warmth")}` : "the sweep's own greys";
  return `${featureOf(asset ?? "?")}: view0 yaw ${g("cam_yaw_deg")}, pitch ${g("cam_pitch_deg")}, distance ${g("cam_dist_scale")}, aim ${g("cam_aim_y") ?? "0 (app's)"}, lens ${g("cam_lens_deg") ?? "50 (app's)"}, sun ${g("sun_yaw_deg")}/${g("sun_pitch_deg")}; studio ${studio}; staging ${st}`;
}

/** asset-shoot.mjs's shots file for a plan (each view with the asset; subject_off 0 as the server sets it). */
export function shotsFile(plan) {
  return plan.map((v) => ({ view: 0, file: `${v.name}.png`, params: { ...v.params, "kit.proc_field.subject_off": 0 } }));
}

const here = dirname(fileURLToPath(import.meta.url));
const arg = (k, d) => {
  const i = process.argv.indexOf("--" + k);
  return i > 0 && process.argv[i + 1] !== undefined && !process.argv[i + 1].startsWith("--") ? process.argv[i + 1] : d;
};
function run(cmd, args, cwd) {
  const r = spawnSync(cmd, args, { cwd, stdio: "inherit", windowsHide: true, shell: process.platform === "win32" && cmd === "trunk" });
  if (r.status !== 0) {
    console.error(`server-views: ${cmd} ${args.slice(0, 2).join(" ")} ... failed (${r.status ?? r.error})`);
    process.exit(1);
  }
}

function main() {
  const cmd = process.argv[2];
  const seed = Number(arg("seed", "1"));
  // --camera wins; else the asset's camera in references.json (--root, default this checkout); else the default.
  const camera = arg("camera") ? JSON.parse(arg("camera")) : referenceCamera(arg("root", join(here, "..", "..")), arg("asset"));
  if (arg("camera") && !readCameraParams(camera)) {
    console.error(`server-views: --camera is not a valid reference camera (${Object.entries(CAMERA_RANGES).map(([k, [lo, hi]]) => `${k} ${lo}..${hi}`).join(", ")})`);
    process.exit(2);
  }
  // --studio wins (`none`: the sweep's own); else the asset's studio in references.json; else none.
  const studio = arg("studio") ? (arg("studio") === "none" ? null : JSON.parse(arg("studio"))) : referenceStudio(arg("root", join(here, "..", "..")), arg("asset"));
  if (arg("studio") && arg("studio") !== "none" && !readStudio(studio)) {
    console.error(`server-views: --studio is not a valid studio (${Object.entries(STUDIO_RANGES).map(([k, [lo, hi]]) => `${k} ${lo}..${hi}`).join(", ")}; both greys)`);
    process.exit(2);
  }
  const root = arg("root", join(here, "..", ".."));
  // What the catalogue asks for this asset (the override flags replace its camera or studio, so their checks follow them).
  const want = () => ({ ...resolveObject(root, arg("asset")), ...(arg("camera") ? { camera: readCameraParams(camera), tuned: true } : {}), ...(arg("studio") ? { studio: readStudio(studio) } : {}) });
  if (cmd === "plan") {
    const plan = objectPlan(seed, camera, studio);
    console.error(`server-views: resolved ${resolvedLine(arg("asset"), plan, buildHasStaging(arg("dist")))}`);
    console.log(JSON.stringify(shotsFile(plan), null, 1));
  } else if (cmd === "resolve") {
    // The camera, studio and staging the server's object views resolve to for --asset (default: every tuned asset),
    // checked: exit 5 when one would show the default camera or the sky where the build has the grey studio.
    const assets = arg("asset") ? [arg("asset")] : tunedAssets(root);
    const hasStaging = buildHasStaging(arg("dist"));
    let bad = 0;
    const rows = assets.map((a) => {
      const w = arg("asset") ? want() : resolveObject(root, a);
      const plan = objectPlan(seed, w.camera, w.studio);
      const problems = stagingProblems(plan, w, hasStaging);
      bad += problems.length;
      console.error(`server-views: resolved ${resolvedLine(a, plan, hasStaging)}`);
      for (const p of problems) console.error(`server-views: PROBLEM ${p}`);
      return { asset: w.asset, camera: w.camera, studio: w.studio, size: w.size, build_has_staging: hasStaging, view0: plan[0].params, problems };
    });
    console.log(JSON.stringify(rows, null, 1));
    if (bad) process.exit(5);
  } else if (cmd === "build") {
    const root = arg("root"), asset = arg("asset"), dist = arg("dist");
    if (!root || !asset || !dist) return usage();
    const app = join(resolve(root), "examples", "proc-field", "apps", "commons-render");
    if (!existsSync(app)) {
      console.error(`server-views: no commons-render app in ${root}`);
      process.exit(2);
    }
    console.log(`server-views: building commons-render with evani-procedural-lib/${asset} (the server's build: no dev scene)`);
    run("trunk", ["build", "--release", "--no-default-features", "--features", `evani-procedural-lib/${asset}`, "--public-url", "./", "--dist", resolve(dist)], app);
    if (process.argv.includes("--offscreen")) {
      console.log(`server-views: building the off-screen backup ${resolve(dist)}-offscreen (the same plus live)`);
      run("trunk", ["build", "--release", "--no-default-features", "--features", `evani-procedural-lib/${asset},live`, "--public-url", "./", "--dist", resolve(dist) + "-offscreen"], app);
    }
  } else if (cmd === "shoot") {
    const dist = arg("dist"), out = arg("out");
    if (!dist || !out) return usage();
    const size = arg("size", referenceShotSize(arg("root", join(here, "..", "..")), arg("asset")));
    mkdirSync(out, { recursive: true });
    const plan = objectPlan(seed, camera, studio);
    const file = join(out, "server-views.json");
    writeFileSync(file, JSON.stringify(shotsFile(plan), null, 1));
    // The resolved camera, studio and staging, logged; a plan that would show the default camera or the sky for a tuned
    // object, or a studio object on a build that can't draw its studio, is refused (exit 5) before anything is shot.
    const hasStaging = buildHasStaging(dist);
    const statsOnly = process.argv.includes("--stats-only");
    console.log(`server-views: resolved ${resolvedLine(arg("asset"), plan, hasStaging)}`);
    if (hasStaging === false) console.log("server-views: NOTE this build has no grey studio sweep (kit.proc_field.staging): every view shows the outdoor sky, as the website did before Evani.Dev 84f0be93");
    const problems = arg("asset") || arg("camera") ? stagingProblems(plan, want(), hasStaging) : [];
    if (problems.length && !statsOnly) {
      for (const p of problems) console.error(`server-views: PROBLEM ${p}`);
      console.error("server-views: refused: these views wouldn't show the object as its reference is made (fix the camera or studio in catalog/procedural/references.json, the plan, or the build)");
      process.exit(5);
    }
    if (statsOnly) {
      // The triangle count only: the render app's stats line, no pictures (nothing here can become a round picture).
      writeFileSync(file, "[]");
      console.log("server-views: --stats-only: measuring the mesh, no pictures");
    } else console.log(`server-views: shooting ${plan.length} views at ${size} (seed ${seed}; view0 ${JSON.stringify(readCameraParams(camera) ?? DEFAULT_CAMERA)}; studio ${JSON.stringify(readStudio(studio) ?? "the sweep's own")})`);
    const shoot = spawnSync(process.execPath, [join(here, "asset-shoot.mjs"), "--dist", dist, "--out", out, "--size", size, "--shots-file", file, "--stats", join(out, "stats.json"), "--warm-ms", arg("warm-ms", String(warmFor(buildText(dist)))), "--ready-timeout-s", arg("ready-timeout-s", "300"), ...(hasStaging ? ["--refuse-sky"] : []), ...(arg("offscreen-dist") ? ["--offscreen-dist", arg("offscreen-dist")] : [])], { stdio: "inherit", windowsHide: true });
    if (shoot.status === 5) {
      console.error("server-views: asset-shoot refused a view staged on the outdoor sky");
      process.exit(5);
    }
    if (shoot.status === 4) {
      console.error(`server-views: no usable picture of some views by either path (browser or engine off-screen); the reasons are above and in ${join(out, "capture-paths.json")}`);
      process.exit(4);
    }
    if (shoot.status === 6) {
      console.error("server-views: the render app never said its picture was ready (the reason is above), so no picture was taken");
      process.exit(6);
    }
    if (shoot.status !== 0) {
      console.error(`server-views: asset-shoot.mjs failed (${shoot.status ?? shoot.error})`);
      process.exit(1);
    }
    if (statsOnly) {
      console.log(`server-views: done: ${join(out, "stats.json")} (stats only, no pictures)`);
      return;
    }
    // Every picture against its studio (view 0 with its floor): a picture off the set is renamed, so it can never be
    // copied in as a round picture, and the shoot fails.
    const st = arg("asset") || arg("studio") ? want().studio : null;
    const off = st ? plan.flatMap((v) => studioFileProblems(join(out, `${v.name}.png`), st, { floor: v.name === "view0" }).map((p) => ({ v: v.name, p }))) : [];
    writeFileSync(join(out, "set-check.json"), JSON.stringify({ rule: "every view shows the object's studio (references.json `studio`): the backdrop's grey and warmth, and view 0's floor grey", studio: st, tolerances: SET_TOL, problems: off.map((o) => o.p) }, null, 1) + "\n");
    if (off.length) {
      for (const o of off) console.error(`server-views: PROBLEM ${o.p}`);
      for (const name of new Set(off.map((o) => o.v))) renameSync(join(out, `${name}.png`), join(out, `${name}.wrong-set.png`));
      console.error(`server-views: refused: ${new Set(off.map((o) => o.v)).size} picture(s) are not on the object's studio (renamed *.wrong-set.png; see ${join(out, "set-check.json")})`);
      process.exit(5);
    }
    console.log(`server-views: set check: every view is on the studio (backdrop ${st ? readStudio(st).backdrop_grey : "the sweep's own"})`);
    const pics = plan.map((v) => join(out, `${v.name}.png`));
    run(process.execPath, [join(here, "shot-sheet.mjs"), "--out", join(out, "sheet.png"), "--cols", "3", "--width", "1800", "--title", "Server views (Evani.commons staging): view0, low, behind, close, edge, light", ...pics]);
    console.log(`server-views: done: ${join(out, "view0.png")} (the round picture), ${join(out, "sheet.png")}`);
  } else if (cmd === "check-set") {
    // One picture (a round picture before it is packed) against the object's studio: exit 5 when it is off the set.
    const pic = arg("picture");
    if (!pic || !existsSync(pic)) return usage();
    const st = want().studio;
    if (!readStudio(st)) {
      console.log(`server-views: check-set: ${featureOf(arg("asset") ?? "?")} has no studio in references.json: nothing to check`);
      return;
    }
    const problems = studioFileProblems(pic, st, { floor: !process.argv.includes("--no-floor") });
    for (const p of problems) console.error(`server-views: PROBLEM ${p}`);
    if (problems.length) process.exit(5);
    console.log(`server-views: check-set: ${pic} is on the studio (backdrop ${st.backdrop_grey}, floor ${st.floor_grey}, warmth ${st.warmth ?? 0})`);
  } else usage();
}
function usage() {
  console.error("usage: node tools/studio/server-views.mjs build --root <worktree> --asset <key> --dist <dist> | shoot --dist <dist> --out <folder> [--asset <key>] [--seed N] [--camera <json>] [--studio <json>|none] [--stats-only] | check-set --picture <png> [--asset <key>] [--studio <json>] [--no-floor] | plan [--asset <key>] [--seed N] [--camera <json>] [--studio <json>|none] | resolve [--asset <key>] [--dist <dist>]");
  process.exit(2);
}

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) main();
