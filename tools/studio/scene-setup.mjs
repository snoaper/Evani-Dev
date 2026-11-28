// The scene set-up of an Asset Studio round: shot in the server's own render app (commons-render) and recorded, so
// Evani's server sets the scene up the same way and its pictures match the maker's (commons.json staging.setup v1).
//
// The owner, 2026-11-14: "We still have the problem that the Server is not setting the scene up in the same way, it
// has a different background and different camera angle. this information should come from the submission so the
// server knows how to setup the scene". Evani.App's contract: its docs/evani-commons.md 2.4 and 4.2 ("The submitted
// scene set-up"), validator readSceneSetup (platform/protocol/commons.ts), setupProblemForItem / planFromSetup /
// setupNeeds (platform/server/src/commonsSetup.ts). docs/ASSET_STUDIO_GUIDE.md "Shoot the round in the render app".
//
//   node tools/studio/scene-setup.mjs plan  --asset <key> [--judged-as object|scene] [--item <card.json>] [--set k=v,...]
//        prints { item, setup, params }: the item's shot (Evani.app's card `shot`, else this checkout's catalogue), the
//        round's set-up v1 (the reference's own values, moved by --set within the server's allowance) and view 0's
//        render params, mapped exactly as the server maps a set-up (planFromSetup + drawPlan view 0).
//   node tools/studio/scene-setup.mjs shoot --dist <commons-render dist> --out <dir> --asset <key> [--name round3]
//        [--judged-as ...] [--item ...] [--set ...] [--offscreen-dist <dist>] [--warm-ms <ms>] [--ready-timeout-s 300]
//        refuses (exit 6) a set-up the server would refuse, naming the field, and (exit 7) one the build can't draw;
//        exit 9 when the render app never said its picture was ready (asset-shoot.mjs's "not ready to shoot": a build
//        with the ready signal is shot only once it says so, after --warm-ms 2000; an older build after 40000);
//        else shoots view 0 through asset-shoot.mjs (headless, muted) as <name>.png with its mesh stats
//        <name>-stats.json, and writes the record <name>-setup.json beside it: the values that picture was shot with.
//   node tools/studio/scene-setup.mjs from-setup --setup <commons.json | record> --dist <dist> --out <dir> [--name ...]
//        shoots view 0 from a package's staging.setup alone (what the server's view 0 is), for the end-to-end proof.
//   node tools/studio/scene-setup.mjs check --setup <commons.json | record> --asset <key> [--judged-as ...] [--item ...]
//        the packer's refusals, in JS (exit 6 with the field)
//
// The record (format evani-scene-setup-record/1) is what `cargo xtask commons export --setup <record>` packs: it is
// tied to its picture by SHA-256, so a set-up is never typed by hand or guessed from wording. A round without one
// (shot the old way, in a dev scene such as fogstage) is packed without a set-up and the server shoots it as before.
// Every check here mirrors the server's, case for case: tools/studio/scene-setup-cases.json (checked against Evani.App's
// real code) drives these and tools/xtask/src/commons_setup.rs alike (scene-setup.test.mjs).
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

export const RECORD_FORMAT = "evani-scene-setup-record/1";
export const RENDER_APP = "examples/proc-field/apps/commons-render";
const P = (k) => "kit.proc_field." + k;
const r1 = (n) => Math.round(n * 10) / 10;
const r3 = (n) => Math.round(n * 1000) / 1000;

// ---------- readSceneSetup (the server's checks, in its order) ----------
export const RANGES = Object.freeze({ yaw_deg: [-360, 360], orbit_pitch_deg: [-10, 85], player_pitch_deg: [-89, 89], dist_scale: [0.3, 3], aim_y: [-1, 1], lens_deg: [10, 90], fov_deg: [10, 140], stand: [0, 5], eye_m: [0.2, 50], backdrop_grey: [40, 230], floor_grey: [40, 230], warmth: [-40, 40], sun_yaw_deg: [-360, 360], sun_pitch_deg: [1, 89], exposure: [0.25, 4], pose_coord: [-100000, 100000], fov_y_deg: [5, 150], aspect: [0.2, 5] });
const KEYS = { top: ["v", "size", "camera", "backdrop", "light", "views"], camera: ["rig", "yaw_deg", "pitch_deg", "dist_scale", "aim_y", "lens_deg", "fov_deg", "stand", "eye_m", "pose"], pose: ["position", "target", "up", "fov_y_deg", "aspect"], backdrop: ["kind", "backdrop_grey", "floor_grey", "warmth"], light: ["sun_yaw_deg", "sun_pitch_deg", "exposure"] };
export const BACKDROPS = ["sweep", "sky", "isolated", "skyfield"];
export const VIEWS = ["view0", "close", "close2", "low", "behind", "edge", "light", "turn", "step", "tilt", "aerial", "inside"];
const isObj = (x) => !!x && typeof x === "object" && !Array.isArray(x);
const bad = (field, why) => ({ field, why });

export function sizeOf(size) {
  const m = typeof size === "string" ? /^([1-9][0-9]{2,3})x([1-9][0-9]{2,3})$/.exec(size) : null;
  return m ? [Number(m[1]), Number(m[2])] : null;
}

/** The first problem as { field, why }, or null for a usable set-up. */
export function readSceneSetup(raw) {
  if (!isObj(raw)) return bad("setup", "the set-up must be an object");
  const extra = (o, keys, at) => { const k = Object.keys(o).find((x) => !keys.includes(x)); if (k === undefined) return null; const f = at ? `${at}.${k}` : k; return bad(f, `\`${f}\` is no field of a scene set-up v1 (unknown fields are refused)`); };
  const num = (o, k, rng, at, req) => {
    const f = `${at}.${k}`, v = o[k];
    if (v === undefined) return req ? bad(f, `\`${f}\` is needed`) : null;
    if (typeof v !== "number" || !Number.isFinite(v)) return bad(f, `\`${f}\` must be a number`);
    const [lo, hi] = RANGES[rng];
    return v < lo || v > hi ? bad(f, `\`${f}\` is ${v}, outside ${lo} to ${hi}`) : null;
  };
  const first = (...xs) => xs.find((x) => x) || null;
  const top = extra(raw, KEYS.top, ""); if (top) return top;
  if (raw.v !== 1) return bad("v", "its version must be 1 (`v`)");
  const wh = sizeOf(raw.size);
  if (!wh) return bad("size", "`size` must look like 1536x1024");
  const [w, h] = wh;
  if (w < 256 || h < 256 || w > 2048 || h > 2048 || w % 2 || h % 2 || w * h > 1536 * 1536) return bad("size", `\`size\` ${raw.size} is outside the server's shots (even sides of 256 to 2048 px, at most 1536 x 1536 px)`);
  const c = raw.camera; if (!isObj(c)) return bad("camera", "it needs its camera");
  const cx = extra(c, KEYS.camera, "camera"); if (cx) return cx;
  if (c.rig !== "orbit" && c.rig !== "player") return bad("camera.rig", '`camera.rig` must be "orbit" or "player"');
  const orbit = c.rig === "orbit";
  const wrong = (orbit ? ["fov_deg", "stand", "eye_m"] : ["dist_scale", "aim_y", "lens_deg"]).find((k) => c[k] !== undefined);
  if (wrong) return bad(`camera.${wrong}`, `\`camera.${wrong}\` belongs to the ${orbit ? "player" : "orbit"} rig, not the ${c.rig} rig`);
  const cw = first(num(c, "yaw_deg", "yaw_deg", "camera", true), num(c, "pitch_deg", orbit ? "orbit_pitch_deg" : "player_pitch_deg", "camera", true), num(c, "dist_scale", "dist_scale", "camera", false), num(c, "aim_y", "aim_y", "camera", false), num(c, "lens_deg", "lens_deg", "camera", false), num(c, "fov_deg", "fov_deg", "camera", false), num(c, "stand", "stand", "camera", false), num(c, "eye_m", "eye_m", "camera", false));
  if (cw) return cw;
  if (c.pose !== undefined) {
    const p = c.pose; if (!isObj(p)) return bad("camera.pose", "`camera.pose` must be an object");
    const px = extra(p, KEYS.pose, "camera.pose"); if (px) return px;
    const vec = (k) => { const a = p[k], f = `camera.pose.${k}`; if (!Array.isArray(a) || a.length !== 3 || a.some((x) => typeof x !== "number" || !Number.isFinite(x))) return bad(f, `\`${f}\` must be three numbers`); const [lo, hi] = RANGES.pose_coord; return a.some((x) => x < lo || x > hi) ? bad(f, `\`${f}\` is outside ${lo} to ${hi} metres`) : null; };
    const pw = first(vec("position"), vec("target"), vec("up"), num(p, "fov_y_deg", "fov_y_deg", "camera.pose", true), num(p, "aspect", "aspect", "camera.pose", true)); if (pw) return pw;
    if (Math.hypot(p.target[0] - p.position[0], p.target[1] - p.position[1], p.target[2] - p.position[2]) < 1e-3) return bad("camera.pose.target", "`camera.pose` position and target are the same point");
    const len = Math.hypot(...p.up);
    if (len < 0.9 || len > 1.1 || p.up[1] / len < 0.98) return bad("camera.pose.up", "`camera.pose.up` must point straight up (the engine's cameras never roll)");
    if (Math.abs(p.aspect / (w / h) - 1) > 0.02) return bad("camera.pose.aspect", `\`camera.pose.aspect\` ${p.aspect} isn't the shape of its size ${raw.size}`);
  }
  const b = raw.backdrop; if (!isObj(b)) return bad("backdrop", "it needs its backdrop");
  const bx = extra(b, KEYS.backdrop, "backdrop"); if (bx) return bx;
  if (!BACKDROPS.includes(b.kind)) return bad("backdrop.kind", `\`backdrop.kind\` must be one of ${BACKDROPS.join(", ")}`);
  const g = ["backdrop_grey", "floor_grey", "warmth"].find((k) => b[k] !== undefined);
  if (g && b.kind !== "sweep") return bad(`backdrop.${g}`, `\`backdrop.${g}\` is only for the grey studio sweep`);
  if (b.backdrop_grey !== undefined && b.floor_grey === undefined) return bad("backdrop.floor_grey", "the sweep's backdrop_grey and floor_grey go together");
  if (b.backdrop_grey === undefined && b.floor_grey !== undefined) return bad("backdrop.backdrop_grey", "the sweep's backdrop_grey and floor_grey go together");
  if (b.warmth !== undefined && b.backdrop_grey === undefined) return bad("backdrop.warmth", "the sweep's warmth needs its backdrop_grey and floor_grey");
  const bw = first(num(b, "backdrop_grey", "backdrop_grey", "backdrop", false), num(b, "floor_grey", "floor_grey", "backdrop", false), num(b, "warmth", "warmth", "backdrop", false)); if (bw) return bw;
  const l = raw.light; if (!isObj(l)) return bad("light", "it needs its light");
  const lx = extra(l, KEYS.light, "light"); if (lx) return lx;
  const lw = first(num(l, "sun_yaw_deg", "sun_yaw_deg", "light", true), num(l, "sun_pitch_deg", "sun_pitch_deg", "light", true), num(l, "exposure", "exposure", "light", false)); if (lw) return lw;
  if (raw.views !== undefined) {
    if (!Array.isArray(raw.views) || raw.views.length > VIEWS.length || raw.views.some((x) => !VIEWS.includes(x))) return bad("views", `\`views\` must be names from: ${VIEWS.join(", ")}`);
    if (new Set(raw.views).size !== raw.views.length) return bad("views", "`views` names one view twice");
  }
  return null;
}

// ---------- what the item fixes (the server's ItemShot) ----------
export const DEFAULT_CAMERA = Object.freeze({ cam_yaw_deg: 0, cam_pitch_deg: 20, cam_dist_scale: 1, sun_yaw_deg: 135, sun_pitch_deg: 40 });
const CAMERA_RANGES = { cam_yaw_deg: [-360, 360], cam_pitch_deg: [-10, 85], cam_dist_scale: [0.3, 3], sun_yaw_deg: [-360, 360], sun_pitch_deg: [5, 89], cam_aim_y: [-1, 1], cam_lens_deg: [10, 90] };
export function readCamera(raw) {
  if (!isObj(raw)) return null;
  const out = { ...DEFAULT_CAMERA };
  let any = false;
  for (const [k, [lo, hi]] of Object.entries(CAMERA_RANGES)) {
    const v = raw[k]; if (v === undefined) continue;
    if (typeof v !== "number" || !Number.isFinite(v) || v < lo || v > hi) return null;
    out[k] = v; any = true;
  }
  return any ? out : null;
}
export function readStudio(raw) {
  if (!isObj(raw) || Object.keys(raw).some((k) => !["backdrop_grey", "floor_grey", "warmth"].includes(k))) return null;
  const ok = (v, lo, hi) => typeof v === "number" && Number.isFinite(v) && v >= lo && v <= hi;
  if (!ok(raw.backdrop_grey, 40, 230) || !ok(raw.floor_grey, 40, 230) || (raw.warmth !== undefined && !ok(raw.warmth, -40, 40))) return null;
  return { backdrop_grey: raw.backdrop_grey, floor_grey: raw.floor_grey, warmth: raw.warmth ?? 0 };
}
/** pitchForHorizon (protocol commons.ts; never -0, as Evani.App's fix/commons-scene-setup 98ea611a). */
export function pitchForHorizon(fovH, aspect, horizon) {
  const tanV = Math.tan((fovH * Math.PI) / 360) / Math.max(0.1, aspect);
  return -Math.round(((Math.atan((2 * horizon - 1) * tanV) * 180) / Math.PI) * 10) / 10 || 0;
}
/** horizonForPitch (protocol commons.ts): where a flat world's horizon sits (share from the bottom, 0..1) for a camera pitched `pitch`. */
export function horizonForPitch(fovH, aspect, pitch) {
  const tanV = Math.tan((fovH * Math.PI) / 360) / Math.max(0.1, aspect);
  return Math.round(Math.min(1, Math.max(0, (1 - Math.tan((pitch * Math.PI) / 180) / tanV) / 2)) * 1000) / 1000;
}
const HORIZON_PARTS = [[/bottom (?:tenth|10th)/, 0.1], [/bottom (?:eighth|8th)/, 0.125], [/bottom (?:seventh|7th)/, 0.14], [/bottom (?:sixth|6th)/, 0.167], [/bottom (?:fifth|5th)/, 0.2], [/bottom quarter/, 0.25], [/bottom third|lower third/, 0.33], [/upper third|top third/, 0.667], [/upper quarter|top quarter/, 0.75], [/near the top|top fifth/, 0.85], [/middle|centre|center|level/, 0.5]];
/** horizonOf (protocol commons.ts, with the fixed seed's named shares): { horizon } or { pitch }. */
export function horizonOf(words) {
  const w = String(words || "").toLowerCase();
  const up = /looks? up at (?:about )?(\d+(?:\.\d+)?)\s*deg/.exec(w); if (up) return { pitch: Number(up[1]) };
  const down = /looks? down at (?:about )?(\d+(?:\.\d+)?)\s*deg/.exec(w); if (down) return { pitch: -Number(down[1]) };
  const n = /(\d+(?:\.\d+)?)\s*%/.exec(w); if (n) return { horizon: Math.min(0.98, Math.max(0.02, Number(n[1]) / 100)) };
  for (const [re, h] of HORIZON_PARTS) if (re.test(w)) return { horizon: h };
  return { horizon: 0.5 };
}
/** Do these horizon words say where the horizon (or the tilt) is? "hidden by the cliff face, a strip of sky along the top of the frame" doesn't. */
export const placesHorizon = (words) => { const w = String(words || "").toLowerCase(); return /looks? (?:up|down) at (?:about )?\d/.test(w) || /\d\s*%/.test(w) || HORIZON_PARTS.some(([re]) => re.test(w)); };
/** The scene framing a catalogue camera gives at a picture's shape (aspect: one panel's W/H): its horizon words where they place it
 *  ("low in the frame, about 14% up from the bottom", "on the upper third"), else the tilt its aim words give ("pitched down about
 *  20 degrees": a ground cover, horizon above the frame), as Evani.App's kindRulesOf reads a locked prompt's camera clause. */
export function cameraFraming(cam, aspect) {
  const fov = Number.isFinite(Number(cam.fov)) && Number(cam.fov) >= 20 && Number(cam.fov) <= 150 ? Number(cam.fov) : 60;
  const words = typeof cam.horizon === "string" ? cam.horizon : "";
  const hz = horizonOf(words);
  const placed = placesHorizon(words);
  const tilt = !placed && /(?:tilted|pitched|looks?|looking) (up|down) (?:at )?(?:about )?(\d{1,2}(?:\.\d+)?)\s*deg/.exec(String(cam.aim || "").toLowerCase());
  if (tilt) { const pitch = (tilt[1] === "up" ? 1 : -1) * Number(tilt[2]); return { fov, horizon: horizonForPitch(fov, aspect, pitch), pitch }; }
  if ("pitch" in hz) return { fov, horizon: horizonForPitch(fov, aspect, hz.pitch), pitch: hz.pitch };
  return { fov, horizon: hz.horizon, pitch: pitchForHorizon(fov, aspect, hz.horizon) };
}
const SUN_HEIGHT_RE = /\bsun\b[^.;]*?\b(\d{1,2}(?:\.\d+)?)\s*deg(?:rees?)?\s+above the horizon/i;
/** sceneSun (protocol commons.ts): the sun's height when the reference shows it, else null. */
export function sceneSun(sc) {
  if (!sc || !/\bthe sun\b/i.test(sc.show ?? "")) return null;
  const m = SUN_HEIGHT_RE.exec(sc.time ?? "") ?? SUN_HEIGHT_RE.exec(sc.show ?? "");
  const d = m ? Number(m[1]) : NaN;
  return Number.isFinite(d) && d >= 1 && d <= 89 ? { pitch: d } : null;
}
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
export const shotSize = (wh) => (wh && wh[0] && wh[1] ? `1536x${Math.round((1536 * wh[1]) / wh[0] / 2) * 2}` : "1536x1024");
const STUDIO_MARKERS = ["studio photo of", "neutral grey backdrop", "studio-photo-"];

/** The item's shot: Evani.app's card `shot` (the server's own values) when the tab has it, else the catalogue the server
 *  was seeded from. framing: the card's judged_as, else the catalogue's class (an object for a studio-worded reference). */
export function itemShot(root, asset, { judgedAs = "", card = null } = {}) {
  const read = (p) => { try { return JSON.parse(readFileSync(join(resolve(root), p), "utf8")); } catch { return {}; } };
  const lib = read("catalog/procedural/library.json");
  let category = String(asset).split("-")[0], refClass = "object", libStaging = null;
  for (const c of lib.categories || []) for (const a of c.assets || []) if (a.feature === asset) { category = c.id || category; refClass = a.ref_class || c.ref_class || "object"; libStaging = a.staging || null; }
  const refs = read("catalog/procedural/references.json").assets?.[asset] || {};
  const studioWorded = STUDIO_MARKERS.some((m) => String(refs.prompt || "").toLowerCase().includes(m)) || (!refs.prompt && refClass !== "object" && !!refs.prompt_unknown && /studio wording/i.test(refs.prompt_unknown));
  const framing = ["object", "scene", "behaviour"].includes(judgedAs) ? judgedAs : ["object", "scene", "behaviour"].includes(card?.judged_as) ? card.judged_as : refClass !== "object" && studioWorded ? "object" : refClass;
  const rc = read("catalog/procedural/ref_classes.json");
  // two views: the card's reference_views, else the catalogue's own views (a two-view landform: overview | inside, one picture)
  const catViews = Array.isArray(rc.assets?.[asset]?.views) && rc.assets[asset].views.length === 2 ? 2 : 1;
  const views = card ? (card.reference_views === 2 ? 2 : card.reference_views === 1 ? 1 : catViews) : catViews;
  // the reference's staging: ref_classes.json staged.kind, else library.json's own staging (Distance fog: "isolated").
  // The server accepts any open-air backdrop for a scene; this keeps the round on the staging its reference shows.
  const staged = rc.assets?.[asset]?.staged?.kind || libStaging;
  const base = { asset, category, framing, views, staged_kind: ["isolated", "skyfield"].includes(staged) ? staged : null, source: "catalogue" };
  if (isObj(card?.shot)) {
    const s = card.shot;
    return { ...base, source: "card", camera: framing === "object" ? readCamera(s.camera) : null, studio: framing === "object" ? readStudio(s.studio) : null, size: sizeOf(s.size) ? s.size : "1536x1024", scene: framing === "scene" && isObj(s.scene) ? { fov: 60, horizon: 0.5, pitch: 0, eye: 1.7, ...s.scene } : null };
  }
  // The reference picture's real shape: ref_classes.json ref_sizes (measured: the website's locked picture, else the bundled one),
  // else the bundled picture's header; 1536 wide in that shape, as the server stores it.
  const file = refs.reference && join(resolve(root), "apps", "material-view", "assets", refs.reference);
  const measured = sizeOf(rc.ref_sizes?.[asset]?.size || "");
  const size = shotSize(measured || (file && existsSync(file) ? pictureSize(readFileSync(file)) : null));
  if (framing === "object") return { ...base, camera: readCamera(refs.camera), studio: readStudio(refs.studio), size, scene: null };
  if (framing !== "scene") return { ...base, camera: null, studio: null, size, scene: null };
  const ce = rc.categories?.[category] || {}, ae = rc.assets?.[asset] || {};
  // the item's player camera: a two-view inside panel's own horizon words (view_frame) where they place the horizon, as the server
  // reads its locked prompt's player clause first; else the asset's camera over the category's
  const vf = views === 2 ? ae.view_frame?.["player-inside"] || {} : {};
  const cam = { ...(ce.camera || {}), ...(ae.camera || {}), ...(placesHorizon(vf.horizon) ? { horizon: vf.horizon } : {}), ...(vf.fov != null ? { fov: vf.fov } : {}) };
  const [w, h] = sizeOf(size);
  const { fov, horizon, pitch } = cameraFraming(cam, w / h / views);
  const words = (k) => (typeof ae[k] === "string" && ae[k].trim() ? ae[k].trim() : typeof ce[k] === "string" && ce[k].trim() ? ce[k].trim() : undefined);
  return { ...base, camera: null, studio: null, size, scene: { fov, horizon, pitch, eye: 1.7, ...(words("show") ? { show: words("show") } : {}), ...(words("time") ? { time: words("time") } : {}) } };
}

// ---------- setupProblemForItem ----------
const yawGap = (a, b) => Math.abs(((((a - b) % 360) + 540) % 360) - 180);
const aspectOf = (s) => { const [w, h] = sizeOf(s) || [1536, 1024]; return w / h; };
export function problemForItem(setup, item) {
  const c = setup.camera, b = setup.backdrop, l = setup.light;
  const off = (f, got, ref, unit, tol) => bad(f, `\`${f}\` is ${r1(got)}${unit}, but the item's reference is shot at ${r1(ref)}${unit} (allowed ${tol}): the server refuses a set-up further from its reference`);
  if (Math.abs(aspectOf(setup.size) / aspectOf(item.size) - 1) > 0.02) return bad("size", `\`size\` ${setup.size} is another shape than the item's reference (${item.size}): the server shoots the reference's shape (within 2%)`);
  if (item.framing === "behaviour") return null;
  if (item.framing === "object") {
    if (c.rig !== "orbit") return bad("camera.rig", "`camera.rig` is the player's camera, but Evani.app judges this item as an object: a studio still on the orbit camera");
    if (b.kind !== "sweep") return bad("backdrop.kind", "`backdrop.kind` puts the object on the sky or a staging, but its reference is a studio still on the grey studio sweep");
    const r = item.camera;
    if (r) {
      if (yawGap(c.yaw_deg, r.cam_yaw_deg) > 10) return off("camera.yaw_deg", c.yaw_deg, r.cam_yaw_deg, "°", "±10°");
      if (Math.abs(c.pitch_deg - r.cam_pitch_deg) > 5) return off("camera.pitch_deg", c.pitch_deg, r.cam_pitch_deg, "°", "±5°");
      const d = c.dist_scale ?? 1;
      if (Math.max(d / r.cam_dist_scale, r.cam_dist_scale / d) > 1.25) return off("camera.dist_scale", d, r.cam_dist_scale, "", "within a factor of 1.25");
      if (Math.abs((c.aim_y ?? 0) - (r.cam_aim_y ?? 0)) > 0.15) return off("camera.aim_y", c.aim_y ?? 0, r.cam_aim_y ?? 0, "", "±0.15");
      if (Math.abs((c.lens_deg ?? 50) - (r.cam_lens_deg ?? 50)) > 5) return off("camera.lens_deg", c.lens_deg ?? 50, r.cam_lens_deg ?? 50, "°", "±5°");
      if (yawGap(l.sun_yaw_deg, r.sun_yaw_deg) > 30) return off("light.sun_yaw_deg", l.sun_yaw_deg, r.sun_yaw_deg, "°", "±30°");
      if (Math.abs(l.sun_pitch_deg - r.sun_pitch_deg) > 10) return off("light.sun_pitch_deg", l.sun_pitch_deg, r.sun_pitch_deg, "°", "±10°");
    }
    const s = item.studio;
    if (s && b.backdrop_grey !== undefined && b.floor_grey !== undefined) {
      if (Math.abs(b.backdrop_grey - s.backdrop_grey) > 15) return off("backdrop.backdrop_grey", b.backdrop_grey, s.backdrop_grey, "", "±15");
      if (Math.abs(b.floor_grey - s.floor_grey) > 15) return off("backdrop.floor_grey", b.floor_grey, s.floor_grey, "", "±15");
      if (Math.abs((b.warmth ?? 0) - s.warmth) > 10) return off("backdrop.warmth", b.warmth ?? 0, s.warmth, "", "±10");
    }
    return null;
  }
  if (c.rig !== "player") return bad("camera.rig", "`camera.rig` is the orbit camera, but Evani.app judges this item as a scene: from the player's camera, standing in it");
  if (b.kind === "sweep") return bad("backdrop.kind", "`backdrop.kind` puts the scene on the grey studio sweep, but Evani.app judges this item in the open");
  const sc = item.scene;
  if (sc) {
    if (c.fov_deg !== undefined && Math.abs(c.fov_deg - sc.fov) > 5) return off("camera.fov_deg", c.fov_deg, sc.fov, "°", "±5°");
    if (Math.abs(c.pitch_deg - sc.pitch) > 3) return off("camera.pitch_deg", c.pitch_deg, sc.pitch, "°", "±3°");
    if (c.eye_m !== undefined && Math.abs(c.eye_m - sc.eye) > 0.5) return off("camera.eye_m", c.eye_m, sc.eye, " m", "±0.5 m");
    const shown = sceneSun(sc);
    if (shown && Math.abs(l.sun_pitch_deg - shown.pitch) > 5) return off("light.sun_pitch_deg", l.sun_pitch_deg, shown.pitch, "°", "±5° of the sun its reference shows");
  }
  return null;
}

// ---------- setupNeeds and what a build draws ----------
export function needs(setup, framing) {
  if (framing === "behaviour") return [];
  const out = [], c = setup.camera;
  if (framing === "object") { out.push("staging"); if (setup.backdrop.backdrop_grey !== undefined || c.aim_y !== undefined || c.lens_deg !== undefined) out.push("studio"); } else out.push("player");
  if (setup.backdrop.kind === "isolated" || setup.backdrop.kind === "skyfield") out.push("stageSet");
  if (setup.light.exposure !== undefined) out.push("exposure");
  return out;
}
/** What a commons-render build draws, from the param words in its .wasm/.js (the server's renderCapabilities). */
export function capabilitiesOf(text) {
  const has = (w) => text.includes(P(w));
  return [has("cam_eye_m") && has("cam_fov_deg") && "player", has("staging") && "staging", has("studio_backdrop") && has("cam_aim_y") && has("cam_lens_deg") && "studio", has("stage_set") && "stageSet", has("exposure") && "exposure"].filter(Boolean);
}
export function buildText(dist) {
  let t = "";
  try { for (const f of readdirSync(dist)) if (f.endsWith(".wasm") || f.endsWith(".js")) t += readFileSync(join(dist, f)).toString("latin1"); } catch { /* none */ }
  return t;
}

// ---------- the round's set-up and view 0's params ----------
/** The round's set-up v1: the item's reference shot (the server's own values), rounded as the server rounds them.
 *  `over`: { "camera.yaw_deg": 40, ... } moves a value (still checked against the allowance). */
export function setupFor(item, over = {}) {
  let s;
  if (item.framing === "scene") {
    const sc = item.scene || { fov: 60, horizon: 0.5, pitch: 0, eye: 1.7 };
    const shown = sceneSun(sc);
    const yaw = 0;
    s = { v: 1, size: item.size, camera: { rig: "player", yaw_deg: yaw, pitch_deg: r1(sc.pitch), fov_deg: r1(sc.fov), stand: item.category === "sky" ? 0 : 1, eye_m: sc.eye }, backdrop: { kind: item.staged_kind || "sky" }, light: shown ? { sun_yaw_deg: r1(yaw + 180), sun_pitch_deg: r1(shown.pitch) } : { sun_yaw_deg: r1(yaw + 110), sun_pitch_deg: 35 } };
  } else {
    const cam = item.camera || DEFAULT_CAMERA;
    s = { v: 1, size: item.size, camera: { rig: "orbit", yaw_deg: r1(cam.cam_yaw_deg), pitch_deg: r1(cam.cam_pitch_deg), dist_scale: r3(cam.cam_dist_scale), ...(cam.cam_aim_y !== undefined ? { aim_y: r3(cam.cam_aim_y) } : {}), ...(cam.cam_lens_deg !== undefined ? { lens_deg: r3(cam.cam_lens_deg) } : {}) }, backdrop: { kind: "sweep", ...(item.studio ? { backdrop_grey: r1(item.studio.backdrop_grey), floor_grey: r1(item.studio.floor_grey), warmth: r1(item.studio.warmth) } : {}) }, light: { sun_yaw_deg: r1(cam.sun_yaw_deg), sun_pitch_deg: r1(cam.sun_pitch_deg) } };
  }
  for (const [path, v] of Object.entries(over)) { const ks = path.split("."); let o = s; for (const k of ks.slice(0, -1)) o = o[k] ??= {}; o[ks.at(-1)] = v; }
  s.views = ["view0"];
  return s;
}
/** View 0's render params for a set-up: the server's planFromSetup + drawPlan view 0, the same rounding. */
export function view0Params(setup) {
  const c = setup.camera, l = setup.light, b = setup.backdrop;
  const extra = { ...(b.kind === "isolated" ? { [P("stage_set")]: 1 } : b.kind === "skyfield" ? { [P("stage_set")]: 2 } : {}), ...(l.exposure !== undefined ? { [P("exposure")]: r3(l.exposure) } : {}) };
  if (c.rig === "orbit") {
    return {
      [P("cam_free")]: 1, [P("sun_free")]: 1, [P("cam_yaw_deg")]: r1(c.yaw_deg), [P("cam_pitch_deg")]: r1(c.pitch_deg), [P("cam_dist_scale")]: r3(c.dist_scale ?? 1), [P("sun_yaw_deg")]: r1(l.sun_yaw_deg), [P("sun_pitch_deg")]: r1(l.sun_pitch_deg),
      ...(c.aim_y !== undefined ? { [P("cam_aim_y")]: r3(c.aim_y) } : {}), ...(c.lens_deg !== undefined ? { [P("cam_lens_deg")]: r3(c.lens_deg) } : {}),
      ...(b.backdrop_grey !== undefined ? { [P("studio_backdrop")]: r1(b.backdrop_grey), [P("studio_floor")]: r1(b.floor_grey), [P("studio_warmth")]: r1(b.warmth ?? 0) } : {}),
      ...extra,
    };
  }
  return { [P("cam_free")]: 2, [P("sun_free")]: 1, [P("cam_yaw_deg")]: r1(c.yaw_deg), [P("cam_pitch_deg")]: r1(c.pitch_deg), [P("cam_fov_deg")]: r1(c.fov_deg ?? 60), [P("cam_eye_m")]: c.eye_m ?? 1.7, [P("cam_stand")]: r3(c.stand ?? 1), [P("sun_yaw_deg")]: r1(l.sun_yaw_deg), [P("sun_pitch_deg")]: r1(l.sun_pitch_deg), ...extra };
}

/** A two-view scene (overview | inside in one picture) is not in set-up v1: the server's view 0 for it is two half-width renders put
 *  together (the overview on the orbit camera about 45° down, the inside half from the player's camera), and Evani.App's set-up
 *  contract (commonsSetup.ts planFromSetup) doesn't say yet how a set-up maps onto those halves. Its round is shot the usual way
 *  (both panels, shot-sheet.mjs) and packed without a set-up. null for every other item. */
export function twoViewOut(item) {
  return item && item.framing === "scene" && item.views === 2 ? "this item's reference is two views in one picture (overview | inside): the scene set-up v1 shoots one view, so it has none for it yet. Shoot the round the usual way (both panels, tools/studio/shot-sheet.mjs) and pack it without --setup." : null;
}
/** The refusal (as { field, why }) for a set-up and item, or null. */
export function refusal(setup, item) {
  return readSceneSetup(setup) || problemForItem(setup, item);
}

// ---------- the CLI ----------
const here = dirname(fileURLToPath(import.meta.url));
const arg = (k, d) => { const i = process.argv.indexOf("--" + k); return i > 0 && process.argv[i + 1] !== undefined && !process.argv[i + 1].startsWith("--") ? process.argv[i + 1] : d; };
const sha = (b) => createHash("sha256").update(b).digest("hex");
const parseSet = (s) => Object.fromEntries(String(s || "").split(",").filter(Boolean).map((kv) => { const [k, v] = kv.split("="); return [k.trim(), /^-?\d+(\.\d+)?$/.test(v.trim()) ? Number(v) : v.trim()]; }));
function setupOfFile(f) {
  const j = JSON.parse(readFileSync(f, "utf8"));
  return j.format === RECORD_FORMAT ? j.setup : j.staging?.setup ?? j.setup ?? j;
}
// The wait before the shot (docs/EVANI_COMMONS.md "Ready to shoot"): a build whose render app says when its picture is
// final (window.__engine.readyToShoot) is shot once it says so (asset-shoot.mjs waits, up to --ready-timeout-s), after
// a short minimum; an older build gets the measured fixed wait (a heavy page still compiles its shaders after 12 s).
export const WARM_WITH_SIGNAL_MS = 2000;
export const WARM_FIXED_MS = 40000;
export const warmFor = (text) => (text.includes("readyToShoot") ? WARM_WITH_SIGNAL_MS : WARM_FIXED_MS);
// asset-shoot.mjs's exit when the page never said it was ready (no picture taken); this script's own 6 is a refusal.
const SHOOT_NOT_READY = 6;
export const NOT_READY_EXIT = 9;
function shootView0(dist, out, name, setup, extraArgs = []) {
  mkdirSync(out, { recursive: true });
  const shots = join(out, `${name}-shots.json`);
  writeFileSync(shots, JSON.stringify([{ view: 0, file: `${name}.png`, params: { ...view0Params(setup), [P("subject_off")]: 0 } }], null, 1));
  const warm = arg("warm-ms", String(warmFor(buildText(dist))));
  const r = spawnSync(process.execPath, [join(here, "asset-shoot.mjs"), "--dist", dist, "--out", out, "--size", setup.size, "--shots-file", shots, "--stats", join(out, `${name}-stats.json`), "--warm-ms", warm, "--ready-timeout-s", arg("ready-timeout-s", "300"), ...extraArgs], { stdio: "inherit", windowsHide: true });
  const code = r.status ?? 1;
  if (code === SHOOT_NOT_READY) {
    console.error("scene-setup: the render app never said its picture was ready (the reason is above), so none was taken; no record written");
    return NOT_READY_EXIT;
  }
  return code;
}
function main() {
  const cmd = process.argv[2];
  const root = arg("root", join(here, "..", ".."));
  const card = arg("item") ? JSON.parse(readFileSync(arg("item"), "utf8")) : null;
  const asset = arg("asset");
  if (cmd === "plan" || cmd === "shoot") {
    if (!asset) return usage();
    const item = itemShot(root, asset, { judgedAs: arg("judged-as", ""), card });
    const setup = setupFor(item, parseSet(arg("set")));
    const why = refusal(setup, item), two = twoViewOut(item);
    if (cmd === "plan") { console.log(JSON.stringify({ item, setup, params: view0Params(setup), refused: why, ...(two ? { not_in_v1: two } : {}) }, null, 1)); process.exit(why ? 6 : two ? 7 : 0); }
    if (why) { console.error(`scene-setup: refused: staging.setup ${why.field}: ${why.why}`); process.exit(6); }
    if (two) { console.error(`scene-setup: refused: ${two}`); process.exit(7); }
    const dist = arg("dist"), out = arg("out"), name = arg("name", "round");
    if (!dist || !out) return usage();
    const caps = capabilitiesOf(buildText(dist));
    const miss = needs(setup, item.framing).filter((n) => !caps.includes(n));
    if (miss.length) { console.error(`scene-setup: refused: this build of the render app can't draw ${miss.join(", ")} (it draws ${caps.join(", ") || "none of them"}): the server couldn't set this scene up either. Shoot on an engine commit whose commons-render draws it.`); process.exit(7); }
    console.error(`scene-setup: ${asset} judged as ${item.framing} (${item.source}): ${JSON.stringify(setup)}`);
    const code = shootView0(dist, out, name, setup, [...(item.framing === "object" && caps.includes("staging") ? ["--refuse-sky"] : []), ...(arg("offscreen-dist") ? ["--offscreen-dist", arg("offscreen-dist")] : [])]);
    if (code === NOT_READY_EXIT) process.exit(code);
    if (code !== 0) { console.error(code === 8 ? "scene-setup: the render app refused this asset (its reason is above); no record written" : `scene-setup: the shoot failed (asset-shoot exit ${code}); no record written`); process.exit(code); }
    const pic = readFileSync(join(out, `${name}.png`));
    const head = spawnSync("git", ["-C", resolve(root), "rev-parse", "HEAD"], { encoding: "utf8", windowsHide: true }).stdout.trim();
    const dirty = spawnSync("git", ["-C", resolve(root), "status", "--porcelain", "--", "crates", "examples/proc-field", "catalog/procedural/library.json"], { encoding: "utf8", windowsHide: true }).stdout.trim() !== "";
    const record = { format: RECORD_FORMAT, tool: "tools/studio/scene-setup.mjs", app: RENDER_APP, asset, framing: item.framing, item_source: item.source, engine_commit: head, uncommitted: dirty, picture: `${name}.png`, picture_sha256: sha(pic), params: view0Params(setup), setup };
    writeFileSync(join(out, `${name}-setup.json`), JSON.stringify(record, null, 1) + "\n");
    console.log(`scene-setup: ${join(out, `${name}.png`)} and its record ${join(out, `${name}-setup.json`)} (pack it with: cargo xtask commons export ... --picture <that png> --setup <that json>)`);
  } else if (cmd === "from-setup") {
    const f = arg("setup"), dist = arg("dist"), out = arg("out");
    if (!f || !dist || !out) return usage();
    const setup = setupOfFile(f);
    const why = readSceneSetup(setup);
    if (why) { console.error(`scene-setup: refused: staging.setup ${why.field}: ${why.why}`); process.exit(6); }
    process.exit(shootView0(dist, out, arg("name", "from-setup"), setup));
  } else if (cmd === "check") {
    const f = arg("setup"); if (!f || !asset) return usage();
    const setup = setupOfFile(f);
    const item = itemShot(root, asset, { judgedAs: arg("judged-as", ""), card });
    const why = refusal(setup, item);
    if (why) { console.error(`scene-setup: refused: staging.setup ${why.field}: ${why.why}`); process.exit(6); }
    console.log(`scene-setup: ${f} fits ${asset} (judged as ${item.framing}, ${item.source})`);
  } else usage();
}
function usage() {
  console.error("usage: node tools/studio/scene-setup.mjs plan|shoot|from-setup|check (see the header)");
  process.exit(2);
}
if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) main();
