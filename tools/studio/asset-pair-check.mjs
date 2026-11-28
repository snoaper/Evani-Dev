// The with/without check: the Evani.commons server finds an asset by shooting every view twice, with the asset and
// without it (kit.proc_field.subject_off 1), and refuses a round whose view 0 differs on under 1% of its pixels ("The
// server's render shows almost nothing of the asset in the reference view."). Our own shoots only ever took the
// picture with the asset, so on 2026-11-14 every sky round was refused: the render app drew the sky module's dome,
// discs, light and land in both pictures (module-drawn assets aren't placed meshes, and subject_off hid only those).
// This tool takes both pictures as the server does and fails when they are too alike, so it can't come back.
//
//   node tools/studio/asset-pair-check.mjs shoot --dist <commons-render dist> --out <folder> --asset <feature>
//        [--size 1536x864] [--fov 60] [--horizon 0.12 | --pitch 13.9] [--sun-pitch 2] [--warm-ms 12000]
//        the server's scene views of a module-drawn (or any scene) asset: view0 and the light change, each with and
//        without the asset (`<name>.png`, `<name>-off.png`), through asset-shoot.mjs; then `measure` on them.
//        The camera defaults to the asset's catalog/procedural/ref_classes.json camera (its own over its
//        category's), as the server reads it; the sun to the server's (in front at the reference's height when its
//        words give one, else 110 degrees round and 35 up).
//        [--stand 1] [--yaw 0] [--eye 1.7] [--extra '{"kit.proc_field.stage_set":1}']  the set-up's player values.
//        It also checks where the player camera stands (`eyeProblems`, from the render app's `evani-field-eye` report,
//        `<name>.eye.json`): the eye under the drawn surface, inside a volume, or off the asset at a stand of 1 or
//        less fails (2026-11-14: the eye stood inside the cloud and under the shoreline's sand and the scree's stones).
//   node tools/studio/asset-pair-check.mjs measure --dir <folder> [--names view0,light] [--json <file>] [--need-eye]
//        the share of pixels that differ (any channel by more than 14 of 255, the server's maskOf) per pair, a
//        difference picture `<name>-diff.png` (changed pixels red over the dimmed picture) and exit 1, with a plain
//        message, when a pair is under the server's 1% floor; and the standing check of each `<name>.eye.json`
//        there (`--need-eye`: a picture without one fails).
//   node tools/studio/asset-pair-check.mjs repeat --dist <commons-render dist> --out <folder>
//        (--asset <feature> | --shots-file <shots.json>) [--runs 2] [--size 1536x864] [--params <json>]
//        [--warm-ms 12000] [--timeout-s 240] [--fov ..] [--horizon ..|--pitch ..] [--sun-pitch ..]
//        the repeat check: the same views shot again and again, each run a fresh page through asset-shoot.mjs
//        (`run-1/`, `run-2/`, ...; by default the server's view0 and light change with the asset, as `shoot`), and
//        exit 1 with a plain message when any picture differs from run 1 by a single pixel value: the same set-up
//        must always give the same picture, or the maker's and the server's can never match (2026-11-14: the sky
//        dome's clouds and the distance fog's wisps drifted with the time the page had run). Exit 8 when the
//        build can't draw the asset (refused). `<name>-repeat-<run>.png` shows where it differs.
//   node tools/studio/asset-pair-check.mjs measure-repeat --a <folder> --b <folder> [--names a.png,b.png] [--json f]
//        the same comparison of two folders already shot (every PNG in both when --names is left out).
//   node tools/studio/asset-pair-check.mjs first-view --dist <commons-render dist> --out <folder> [--items a,b]
//        [--live-items <live-scene-items.json>] [--ready-timeout-s 300]
//        every item's first view, shot as the server shoots it, item by item, and judged by the server's floor
//        (2026-11-15: a sweep shot 22 many-asset pages with one camera framing the whole row and read "view 0 shows
//        nothing"; the server builds one asset per page). Each item's view 0 is the server's for it: an object on the
//        orbit camera with its references.json camera and studio, a scene from the player's camera with its card's
//        shot (--live-items, the website's own) or the catalogue's, a two-view scene as its two half-width panels;
//        each with and without the asset, at the item's size. A many-asset build shows one item at a time
//        (kit.proc_field.only, from the stats line's `items`); a one-asset build (the server's) needs --items <its
//        feature>. Every item gets a row in first-view.json and first-view.md: pass, or fail with the reason (under
//        the server's 1% floor, no picture because view 0 was one flat colour, wrong staging), refused (the render
//        app's own reason), behaviour (judged by its test scene's motion, not coverage) or no-picture (the shooter
//        never took it: exit 10, a run to try again). Exit 1 when any item fails, else 10 when any had no picture,
//        8 when every item was refused, else 0. Never needs a retake with the asset hidden.
//
// The rule copies Evani.App's server (platform/server/src/commonsMeasure.ts maskOf; protocol/commons.ts
// MIN_COVERAGE, pitchForHorizon, horizonOf, sceneSun; server/src/commons.ts drawPlan "scene"). Headless, muted
// Chrome through asset-shoot.mjs (it closes its own browser). Run it through run-low.mjs.
import { spawnSync } from "node:child_process";
import { readFileSync, writeFileSync, existsSync, mkdirSync, readdirSync, rmSync } from "node:fs";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { decodePng, encodePng } from "./visual-review.mjs";
import { buildText, warmFor, itemShot, setupFor, view0Params } from "./scene-setup.mjs";

/** The server's floor: the asset must cover at least this share of view 0 (commons.ts MIN_COVERAGE). */
export const MIN_COVERAGE = 0.01;
/** A pixel is the asset's when any channel differs by more than this (commonsMeasure.ts maskOf). */
export const DIFF_THRESHOLD = 14;
export const PLAYER_EYE_M = 1.7;

/** The share of pixels that differ between two decoded pictures ({width, height, data} RGBA). */
export function pairCoverage(a, b, threshold = DIFF_THRESHOLD) {
  if (a.width !== b.width || a.height !== b.height) throw new Error("the two pictures of a view differ in size");
  const n = a.width * a.height;
  let k = 0;
  for (let i = 0; i < n; i++) {
    const o = i * 4;
    const d = Math.max(Math.abs(a.data[o] - b.data[o]), Math.abs(a.data[o + 1] - b.data[o + 1]), Math.abs(a.data[o + 2] - b.data[o + 2]));
    if (d > threshold) k++;
  }
  return n ? k / n : 0;
}

/** The server's light-swap floor: the asset's mean brightness change when the sun moves (commons.ts MIN_LIGHT_SWAP). */
export const MIN_LIGHT_SWAP = 0.03;

const lum = (d, o) => (0.2126 * d[o] + 0.7152 * d[o + 1] + 0.0722 * d[o + 2]) / 255;

/** commonsMeasure.ts measureViews' light swap: the mean brightness change between view 0 and the light change (both
 *  with the asset) over the pixels that are the asset's in either (each pair's mask). */
export function lightSwap(v0, v0off, light, lightOff, threshold = DIFF_THRESHOLD) {
  const n = v0.width * v0.height;
  let sum = 0;
  let k = 0;
  for (let i = 0; i < n; i++) {
    const o = i * 4;
    const m = (a, b) => Math.max(Math.abs(a.data[o] - b.data[o]), Math.abs(a.data[o + 1] - b.data[o + 1]), Math.abs(a.data[o + 2] - b.data[o + 2])) > threshold;
    if (m(v0, v0off) || m(light, lightOff)) {
      sum += Math.abs(lum(v0.data, o) - lum(light.data, o));
      k++;
    }
  }
  return k ? sum / k : 0;
}

/** The plain reason the light change fails the server's floor, or null. */
export function swapProblem(swap, floor = MIN_LIGHT_SWAP) {
  if (swap >= floor) return null;
  return `light: moving the sun changed the asset's brightness by ${swap.toFixed(3)} on average, under the server's ${floor}: the server would refuse it as "the light is painted on, not real" (does the render app honour kit.proc_field.sun_pitch_deg for this asset?).`;
}

/** How two shots of the same set-up differ, exactly (no threshold): the pixels where any channel differs, their
 *  share and the largest channel difference (0 of 255: identical). */
export function repeatDiff(a, b) {
  if (a.width !== b.width || a.height !== b.height) throw new Error("the two runs' pictures differ in size");
  const n = a.width * a.height;
  let k = 0;
  let max = 0;
  for (let i = 0; i < n; i++) {
    const o = i * 4;
    const d = Math.max(Math.abs(a.data[o] - b.data[o]), Math.abs(a.data[o + 1] - b.data[o + 1]), Math.abs(a.data[o + 2] - b.data[o + 2]));
    if (d > 0) {
      k++;
      if (d > max) max = d;
    }
  }
  return { differing_px: k, differing_pct: n ? Math.round((k / n) * 10000) / 100 : 0, max_channel_diff: max };
}

/** The plain reason a picture isn't repeatable, or null when run `run` matches run 1 exactly. */
export function repeatProblem(name, run, d) {
  if (d.differing_px === 0) return null;
  return `${name}: run ${run} differs from run 1 on ${d.differing_px} pixels (${d.differing_pct}%), by up to ${d.max_channel_diff} of 255, with the same set-up: the render app's picture is not a pure function of its params (something in it moves with the clock or is random), so the maker's and the server's pictures can never match.`;
}

/** Where two runs differ: red, brighter the bigger the difference, over the first run's picture dimmed. */
export function repeatPicture(a, b) {
  const out = Buffer.alloc(a.width * a.height * 4);
  for (let i = 0; i < a.width * a.height; i++) {
    const o = i * 4;
    const d = Math.max(Math.abs(a.data[o] - b.data[o]), Math.abs(a.data[o + 1] - b.data[o + 1]), Math.abs(a.data[o + 2] - b.data[o + 2]));
    if (d > 0) out.set([Math.min(255, 96 + d * 8), 24, 24, 255], o);
    else out.set([a.data[o] >> 2, a.data[o + 1] >> 2, a.data[o + 2] >> 2, 255], o);
  }
  return out;
}

/** Compare every picture `names` of folder `b` (run `run`) with folder `a` (run 1); writes `<name>-repeat-<run>.png`
 *  into `out` when it differs. */
export function compareRuns(a, b, names, { run = 2, out = "" } = {}) {
  return names.map((file) => {
    // A run without the picture took none (asset-shoot says why): never read as a picture that differs.
    const gone = [a, b].find((d) => !existsSync(join(d, file)));
    if (gone) return { name: file, run, no_picture: true, problem: `${file}: run ${gone === a ? 1 : run} took no picture (the shoot's own reason is above): a run to repeat, not a fault of the asset or its staging` };
    const x = toRgba(decodePng(readFileSync(join(a, file))));
    const y = toRgba(decodePng(readFileSync(join(b, file))));
    const d = repeatDiff(x, y);
    if (out && d.differing_px) writeFileSync(join(out, `${file.replace(/[.]png$/, "")}-repeat-${run}.png`), encodePng(x.width, x.height, repeatPicture(x, y)));
    return { name: file, run, ...d, problem: repeatProblem(file, run, d) };
  });
}

function reportRepeat(rows, jsonFile) {
  for (const r of rows) console.log(`${r.name} run ${r.run}: ${r.no_picture ? "no picture taken" : r.differing_px ? `${r.differing_pct}% of the pixels differ from run 1 (up to ${r.max_channel_diff} of 255) FAIL` : "identical to run 1 ok"}`);
  if (jsonFile) writeFileSync(jsonFile, JSON.stringify({ rule: "every picture of a run identical to run 1's (no threshold)", pictures: rows }, null, 2));
  const bad = rows.filter((r) => r.problem);
  for (const r of bad) console.error(`asset-pair-check: ${r.problem}`);
  return bad.length ? 1 : 0;
}

// ---- The staging check (staging-lost, 2026-11-14) ----
// About one heavy page in three was shot with the whole studio staging missing: the engine's near-black clear colour
// and no haze where the grey sweep or the look's sky should be, while the page said it was idle. The kit's take-down of
// the sweep reset its params to the engine's registered defaults, and the shooter sent each param in its own call, so a
// sky view's camera landed a frame before its staging and put the sweep up for that frame. The repeat check compared
// runs only with each other, so pictures wrong the same way in every run passed. This check compares each picture with
// what its params asked for, and asks whether the engine said it was ready when it was shot (shot-state.json).

/** The engine's default clear colour as a picture shows it (crates/evani-render lib.rs render.clear_color 0.02, 0.025,
 *  0.035): the staging lost. Any corner this dark and blue-black is bare. */
export const BARE = [3, 13, 26];
export const isBare = (c) => c[0] < 20 && c[1] < 30 && c[2] < 45;
/** The sweep's own backdrop as the picture shows it (studio_backdrop 0), and how far a corner may be from the grey asked. */
export const SWEEP_GREY = 136;
export const GREY_TOL = 12;

const P = (k) => `kit.proc_field.${k}`;
const num = (p, k, d = 0) => (Number.isFinite(Number(p[P(k)])) ? Number(p[P(k)]) : d);
/** commons.rs `mode`: the camera mode of cam_free. */
const camMode = (v) => (v < 0.5 ? 0 : v < 1.5 ? 1 : v < 2.5 ? 2 : 3);
/** commons.rs `stage_set_for`. */
export const stageSetFor = (v, scene) => (scene >= 1 || !Number.isFinite(v) ? 0 : Math.min(2, Math.max(0, Math.round(v))));
/** commons.rs `sweep_wanted`. */
export const sweepWanted = (staging, mode, preset, scene) => (staging === 1 ? true : staging === 2 ? false : mode === 1 && preset === 0 && scene === 0);

/** The staging a set of params asks for (the params in force on the page: every shot's, in order), in the words of the
 *  render app's readyState().notes.staging (commons.rs `staging_word`): sweep, sky, isolated or skyfield. */
export function wantedStaging(p) {
  const scene = Math.min(4, Math.max(0, Math.round(num(p, "test_scene"))));
  const open = stageSetFor(num(p, "stage_set"), scene);
  if (open === 1) return "isolated";
  if (open === 2) return "skyfield";
  return sweepWanted(Math.round(num(p, "staging")), camMode(num(p, "cam_free")), Math.round(num(p, "view_preset")), scene) ? "sweep" : "sky";
}

/** The mean colour of a w x w block at the top-left and top-right of a picture (RGBA). */
export function topCorners(img, w = 24) {
  const at = (x0) => {
    const c = [0, 0, 0];
    for (let y = 0; y < w; y++) for (let x = x0; x < x0 + w; x++) { const o = (y * img.width + x) * 4; for (let k = 0; k < 3; k++) c[k] += img.data[o + k]; }
    return c.map((v) => Math.round(v / (w * w)));
  };
  return [at(0), at(img.width - w)];
}

/** The plain reasons one picture's staging is wrong (none when right): `p` the params in force when it was shot, `state`
 *  the engine's readyState() at the shot (shot-state.json; null when the shooter or build recorded none), `corners`
 *  its top corners. */
export function stagingProblems(name, p, state, corners) {
  const out = [];
  const want = wantedStaging(p);
  if (!state) out.push(`${name}: no ready state was recorded at the shot (a build or shooter without the ready signal): nothing says the picture was final when it was taken`);
  else {
    if (!state.ready) out.push(`${name}: the engine said it wasn't ready when this was shot (still: ${(state.waiting || []).join("; ") || "counting quiet frames"})`);
    const drawn = state.notes?.staging;
    if (drawn && drawn !== want) out.push(`${name}: the render app staged "${drawn}" but the shot's params ask for "${want}"`);
    if (want === "sweep" && state.notes?.haze) {
      const [near, far] = String(state.notes.haze).split(",").map(Number);
      if (!(near > 0 && far > near)) out.push(`${name}: the grey sweep is staged without its haze (near ${near}, far ${far}): its floor won't fade into the backdrop`);
    }
  }
  for (const [i, c] of corners.entries()) {
    const side = i ? "top-right" : "top-left";
    if (isBare(c)) {
      out.push(`${name}: the ${side} corner is (${c.join(", ")}), the engine's bare background (${BARE.join(", ")}): the "${want}" staging the params ask for is missing`);
      continue;
    }
    // The sweep's grey as the picture shows it (at the set-up's exposure 1: another exposure scales it).
    if (want === "sweep" && Math.abs(num(p, "exposure", 1) - 1) < 1e-6) {
      const grey = num(p, "studio_backdrop") > 0 ? num(p, "studio_backdrop") : SWEEP_GREY;
      const luma = Math.round(0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]);
      if (Math.abs(luma - grey) > GREY_TOL) out.push(`${name}: the ${side} corner's grey is ${luma} (${c.join(", ")}), not the sweep's backdrop ${grey} (±${GREY_TOL})`);
    }
  }
  return out;
}

/** Check every picture of a folder against its params: `shots` in the order they were shot ({file, params}); the params
 *  persist on the page, so each picture's are every earlier shot's merged with its own. */
export function stagingRows(dir, shots, states, { extra = {} } = {}) {
  const rows = [];
  let inForce = { ...extra };
  for (const s of shots) {
    inForce = { ...inForce, ...(s.params || {}) };
    const f = join(dir, s.file);
    if (!existsSync(f)) {
      rows.push({ name: s.file, measure: "staging", problem: `${s.file}: no picture was taken` });
      continue;
    }
    const corners = topCorners(toRgba(decodePng(readFileSync(f))));
    const state = states?.[s.file] ?? null;
    const problems = stagingProblems(s.file, inForce, state, corners);
    rows.push({ name: s.file, measure: "staging", want: wantedStaging(inForce), drawn: state?.notes?.staging ?? null, ready: state ? !!state.ready : null, waited_s: state?.waited_s ?? null, corners, problem: problems.length ? problems.join("; ") : null });
  }
  return rows;
}

function reportStaging(rows, jsonFile) {
  for (const r of rows) console.log(`${r.name} staging: asked ${r.want ?? "?"}, drawn ${r.drawn ?? "not reported"}, ${r.ready === null ? "no ready state" : r.ready ? `ready${r.waited_s != null ? ` after ${r.waited_s} s` : ""}` : "NOT ready"}, corners ${(r.corners || []).map((c) => `(${c.join(",")})`).join(" ")} ${r.problem ? "FAIL" : "ok"}`);
  if (jsonFile) writeFileSync(jsonFile, JSON.stringify({ rule: "each picture shows the staging its params ask for (never the engine's bare background) and was shot when the engine said ready", pictures: rows }, null, 2));
  const bad = rows.filter((r) => r.problem);
  for (const r of bad) console.error(`asset-pair-check: ${r.problem}`);
  return bad.some((r) => !r.no_picture) ? 1 : bad.length ? SHOOT_NO_PICTURE : 0;
}

/** shot-state.json of a folder (asset-shoot.mjs), or null. */
function statesOf(dir) {
  try { return JSON.parse(readFileSync(join(dir, "shot-state.json"), "utf8")); } catch { return null; }
}

/** The standing check (2026-11-14: the player camera stood inside the cloud, under the shoreline's sand and under the
 *  scree's stones, and two routes through that same camera matched, so nothing caught it). `eye` is the render app's
 *  `evani-field-eye` report for a player-camera picture (`<name>.eye.json`, asset-shoot.mjs with --stats): where the eye
 *  is, the highest surface of any placed asset straight under it (`surface`), the highest ground within the player's
 *  footprint (`ground`, sky items left out), whether any asset is ground (`standable`), and the sky items' boxes where
 *  they are drawn (`volumes`). The plain reasons the eye stands wrong; none when it is right:
 *  - under: the eye is less than its height over the drawn surface under it (the floor at least);
 *  - inside: the eye is inside the box of a volume up in the air (a cloud drawn round the player; a fog lying on the
 *    ground is meant to be stood in);
 *  - off: a standing point of 1 or less ("1 = the edge") that isn't on the asset (the player beside it on the floor). */
export function eyeProblems(name, eye, { tol = 0.05 } = {}) {
  if (!eye || !Array.isArray(eye.eye)) return [`${name}: the render app reported no eye (evani-field-eye) for this picture: this build can't show where its player camera stands`];
  const out = [];
  const y = eye.eye[1];
  const under = Math.max(0, eye.surface ?? -Infinity, eye.ground ?? -Infinity);
  const eyeM = Number(eye.eye_m) || PLAYER_EYE_M;
  if (y < under + eyeM - tol) out.push(`${name}: the eye is ${(y - under).toFixed(2)} m over the surface under it, under its ${eyeM} m: it stands under or in the asset`);
  if (eye.inside) out.push(`${name}: the eye is inside the asset's volume (a sky item drawn round the player instead of in the air in front of it)`);
  if (Number(eye.stand) <= 1 + 1e-3 && eye.standable && eye.ground == null) out.push(`${name}: the player stands off the asset (stand ${eye.stand}, where 1 is its edge): beside it on the floor, below its surface`);
  return out;
}

/** The plain reason a pair fails the server's floor, or null. */
export function pairProblem(name, coverage, floor = MIN_COVERAGE) {
  if (coverage >= floor) return null;
  return `${name}: the pictures with and without the asset differ on ${(coverage * 100).toFixed(2)}% of the pixels, under the server's ${(floor * 100).toFixed(0)}% floor: the server would refuse it as "shows almost nothing of the asset". The picture without the asset still draws it (a module-drawn asset must be left out with kit.proc_field.subject_off 1), or the asset really is too small in this view.`;
}

/** Changed pixels in red over the picture with the asset, dimmed. */
export function diffPicture(a, b, threshold = DIFF_THRESHOLD) {
  const out = Buffer.alloc(a.width * a.height * 4);
  for (let i = 0; i < a.width * a.height; i++) {
    const o = i * 4;
    const d = Math.max(Math.abs(a.data[o] - b.data[o]), Math.abs(a.data[o + 1] - b.data[o + 1]), Math.abs(a.data[o + 2] - b.data[o + 2]));
    if (d > threshold) out.set([255, 32, 32, 255], o);
    else out.set([a.data[o] >> 2, a.data[o + 1] >> 2, a.data[o + 2] >> 2, 255], o);
  }
  return out;
}

/** protocol/commons.ts horizonOf: a horizon's words as a share of the height from the bottom, or the pitch they give. */
export function horizonOf(words) {
  const w = String(words ?? "").toLowerCase();
  const up = /looks? up at (?:about )?(\d+(?:\.\d+)?)\s*deg/.exec(w);
  if (up) return { pitch: Number(up[1]) };
  const down = /looks? down at (?:about )?(\d+(?:\.\d+)?)\s*deg/.exec(w);
  if (down) return { pitch: -Number(down[1]) };
  const n = /(\d+(?:\.\d+)?)\s*%/.exec(w);
  if (n) return { horizon: Math.min(0.98, Math.max(0.02, Number(n[1]) / 100)) };
  const parts = [
    [/bottom (?:fifth|5th)/, 0.2],
    [/bottom quarter/, 0.25],
    [/bottom third|lower third/, 0.33],
    [/upper third|top third/, 0.667],
    [/upper quarter|top quarter/, 0.75],
    [/near the top|top fifth/, 0.85],
    [/middle|centre|center|level/, 0.5],
  ];
  for (const [re, h] of parts) if (re.test(w)) return { horizon: h };
  return { horizon: 0.5 };
}

/** protocol/commons.ts pitchForHorizon: the pitch (+ up) that puts a flat world's horizon at `horizon`. */
export function pitchForHorizon(fovH, aspect, horizon) {
  const tanV = Math.tan((fovH * Math.PI) / 360) / Math.max(0.1, aspect);
  return -Math.round(((Math.atan((2 * horizon - 1) * tanV) * 180) / Math.PI) * 10) / 10;
}

/** protocol/commons.ts sceneSun: the sun's height when the reference's words show the sun and give it. */
export function sceneSun(show, time) {
  if (!/\bthe sun\b/i.test(show ?? "")) return null;
  const re = /\bsun\b[^.;]*?\b(\d{1,2}(?:\.\d+)?)\s*deg(?:rees?)?\s+above the horizon/i;
  const m = re.exec(time ?? "") ?? re.exec(show ?? "");
  const deg = m ? Number(m[1]) : NaN;
  return Number.isFinite(deg) && deg >= 1 && deg <= 89 ? { pitch: deg } : null;
}

/** The asset's scene framing from ref_classes.json (its own camera over its category's), as the server reads it. */
export function sceneOf(refClasses, feature, size) {
  const cat = String(feature).split("-")[0];
  const c = refClasses?.categories?.[cat] ?? {};
  const a = refClasses?.assets?.[feature] ?? {};
  const cam = { ...(c.camera ?? {}), ...(a.camera ?? {}) };
  const fov = Number.isFinite(Number(cam.fov)) && cam.fov >= 20 && cam.fov <= 150 ? Number(cam.fov) : 60;
  const h = horizonOf(cam.horizon);
  const [w, hh] = size.split("x").map(Number);
  const horizon = "horizon" in h ? h.horizon : 0.5;
  const pitch = "pitch" in h ? h.pitch : pitchForHorizon(fov, w / hh, horizon);
  return { fov, horizon, pitch, show: a.show ?? c.show ?? "", time: a.time ?? c.time ?? "" };
}

/** The server's scene views view0 and light (drawPlan "scene"; a volume asset's player stands at the centre), each
 *  with and without the asset. The light change's random sun is fixed here at the middle of the server's ranges. */
export function pairShots(sc, { camYaw = 0, stand = 0, extra = {} } = {}) {
  const shown = sceneSun(sc.show, sc.time);
  const sun0 = shown ? { yaw: camYaw + 180, pitch: shown.pitch } : { yaw: camYaw + 110, pitch: 35 };
  if (Number.isFinite(sc.sunPitch)) sun0.pitch = sc.sunPitch;
  const r1 = (v) => Math.round(v * 10) / 10;
  const player = (sunYaw, sunPitch) => ({
    "kit.proc_field.cam_free": 2,
    "kit.proc_field.sun_free": 1,
    "kit.proc_field.cam_yaw_deg": r1(camYaw),
    "kit.proc_field.cam_pitch_deg": r1(sc.pitch),
    "kit.proc_field.cam_fov_deg": r1(sc.fov),
    "kit.proc_field.cam_eye_m": PLAYER_EYE_M,
    "kit.proc_field.cam_stand": stand,
    "kit.proc_field.sun_yaw_deg": r1(sunYaw),
    "kit.proc_field.sun_pitch_deg": r1(sunPitch),
    ...extra,
  });
  const views = [
    ["view0", player(sun0.yaw, sun0.pitch)],
    ["light", player(sun0.yaw + 120, 35)],
  ];
  return views.flatMap(([name, params]) => [
    { view: 0, file: `${name}.png`, params: { ...params, "kit.proc_field.subject_off": 0 } },
    { view: 0, file: `${name}-off.png`, params: { ...params, "kit.proc_field.subject_off": 1 } },
  ]);
}

/** The repeat check's default views: the server's view0 and light change, with the asset only. */
export function repeatShots(sc, opts) {
  return pairShots(sc, opts).filter((s) => s.params["kit.proc_field.subject_off"] === 0);
}

/** A decoded picture as 4 channels a pixel (visual-review.mjs decodePng keeps an RGB PNG's 3; the server's decoder
 *  gives RGBA, and the rule reads 4 a pixel). */
export function toRgba(img) {
  if (!img) throw new Error("a picture can't be read (8-bit RGB or RGBA PNG only)");
  if ((img.bpp ?? 4) === 4) return img;
  const n = img.width * img.height;
  const data = Buffer.alloc(n * 4);
  for (let i = 0; i < n; i++) {
    data[i * 4] = img.data[i * 3];
    data[i * 4 + 1] = img.data[i * 3 + 1];
    data[i * 4 + 2] = img.data[i * 3 + 2];
    data[i * 4 + 3] = 255;
  }
  return { width: img.width, height: img.height, bpp: 4, data };
}

/** Measure every `<name>.png` / `<name>-off.png` pair in `dir`; writes `<name>-diff.png`. */
export function measureDir(dir, names) {
  const rows = [];
  for (const name of names) {
    const a = toRgba(decodePng(readFileSync(join(dir, `${name}.png`))));
    const b = toRgba(decodePng(readFileSync(join(dir, `${name}-off.png`))));
    const coverage = pairCoverage(a, b);
    writeFileSync(join(dir, `${name}-diff.png`), encodePng(a.width, a.height, diffPicture(a, b)));
    rows.push({ name, coverage, problem: pairProblem(name, coverage) });
  }
  return rows;
}

/** Every with-asset picture's standing check (`<name>.eye.json`); `need`: a missing report fails too (a player view
 *  shot by a build that should report it), else only the reports found are checked. */
export function standRows(dir, names, need) {
  const rows = [];
  for (const name of names) {
    const f = join(dir, `${name}.eye.json`);
    if (!existsSync(f) && !need) continue;
    const eye = existsSync(f) ? JSON.parse(readFileSync(f, "utf8")) : null;
    const problems = eyeProblems(name, eye);
    rows.push({ name: `${name} stand`, measure: "stand", eye, problem: problems.length ? problems.join("; ") : null });
  }
  return rows;
}

/** Every pair's coverage, plus the light swap when both view0 and light are there, plus each standing check. */
export function measureAll(dir, names, { needEye = false } = {}) {
  const rows = [...measureDir(dir, names), ...standRows(dir, names, needEye)];
  if (names.includes("view0") && names.includes("light")) {
    const read = (f) => toRgba(decodePng(readFileSync(join(dir, f))));
    const swap = lightSwap(read("view0.png"), read("view0-off.png"), read("light.png"), read("light-off.png"));
    rows.push({ name: "light swap", coverage: swap, measure: "light_swap", problem: swapProblem(swap) });
  }
  return rows;
}

// ---------- first-view: every item's view 0 as the server shoots it ----------

/** asset-shoot.mjs's exits: the render app refused the asset; not ready within the ceiling; no picture taken. */
export const SHOOT_REFUSED = 8;
export const SHOOT_NOT_READY = 6;
export const SHOOT_NO_PICTURE = 10;
/** The render app's own defaults of every set-up param a first view can set (src/commons.rs knobs): each shot sends
 *  them all with its own over them, so nothing one item's view set stays on the page for the next (the server shoots
 *  each item on a fresh page). */
export const FIRST_VIEW_RESET = Object.freeze({
  [P("cam_dist_scale")]: 1, [P("cam_aim_y")]: 0, [P("cam_lens_deg")]: 50, [P("cam_stand")]: 0, [P("cam_eye_m")]: 1.7, [P("cam_fov_deg")]: 60,
  [P("staging")]: 0, [P("studio_backdrop")]: 0, [P("studio_floor")]: 0, [P("studio_warmth")]: 0, [P("stage_set")]: 0, [P("exposure")]: 1,
  [P("view_preset")]: 0, [P("test_scene")]: 0,
});

/** commons.ts drawPlan's half-width panel size of a two-view scene (`sizeOf(W / 2, H)`). */
export function halfSize(size) {
  const [w, h] = String(size).split("x").map(Number);
  return `${Math.max(64, Math.round(w / 2 / 2) * 2)}x${Math.max(64, Math.round(h / 2) * 2)}`;
}

/** An item's first view as the server shoots it, from its shot (scene-setup.mjs itemShot: the card's, else the
 *  catalogue's) and the set-up its maker submits (setupFor: the reference's own values; view0Params maps it as the
 *  server's planFromSetup + drawPlan view 0): `parts` are the pictures view 0 is made of (one; a two-view scene's two
 *  half-width panels, the overview on the orbit camera 45 degrees down and the inside from the player's camera, as
 *  drawPlan's view0-a and view0-b). A behaviour has none: the server judges it by its test scene's motion. */
export function firstViewPlan(root, feature, { card = null } = {}) {
  const item = itemShot(root, feature, { card });
  const base = { feature, framing: item.framing, source: item.source, size: item.size };
  if (item.framing === "behaviour") return { ...base, parts: [], skip: "a behaviour: the server judges it by the motion in its test scene, not by how much of view 0 it covers" };
  const v0 = view0Params(setupFor(item));
  if (item.framing === "scene" && item.views === 2) {
    const keep = (k) => (P(k) in v0 ? { [P(k)]: v0[P(k)] } : {});
    const over = { [P("cam_free")]: 1, [P("sun_free")]: 1, [P("cam_yaw_deg")]: v0[P("cam_yaw_deg")], [P("cam_pitch_deg")]: 45, [P("cam_dist_scale")]: 1, [P("sun_yaw_deg")]: v0[P("sun_yaw_deg")], [P("sun_pitch_deg")]: v0[P("sun_pitch_deg")], ...keep("stage_set"), ...keep("exposure") };
    const size = halfSize(item.size);
    return { ...base, views: 2, parts: [{ name: "a", size, params: over }, { name: "b", size, params: v0 }] };
  }
  return { ...base, views: 1, parts: [{ name: "view0", size: item.size, params: v0 }] };
}

const safeName = (f) => String(f).replace(/[^A-Za-z0-9_.-]/g, "_");
/** The picture names of an item's part: with the asset, and without it. */
export const partFiles = (feature, part) => [`${safeName(feature)}.${part}.png`, `${safeName(feature)}.${part}-off.png`];

/** The shots of a set of planned items at one size: per item and part, with and without the asset, every reset param
 *  under the part's own, and `only` (its place in the build's list, 1-based) on a many-asset build. */
export function firstViewShots(plans, size, onlyOf = () => 0) {
  const shots = [];
  for (const p of plans)
    for (const part of p.parts.filter((x) => x.size === size)) {
      const [w, off] = partFiles(p.feature, part.name);
      const params = { ...FIRST_VIEW_RESET, ...part.params, ...(onlyOf(p.feature) ? { [P("only")]: onlyOf(p.feature) } : {}) };
      shots.push({ view: 0, file: w, params: { ...params, [P("subject_off")]: 0 } }, { view: 0, file: off, params: { ...params, [P("subject_off")]: 1 } });
    }
  return shots;
}

/** Whether the asset covers a top corner (the pictures with and without it differ there). */
function cornerIsAsset(a, b) {
  const [ca, cb] = [topCorners(a), topCorners(b)];
  return ca.some((c, i) => Math.max(...c.map((v, k) => Math.abs(v - cb[i][k]))) > DIFF_THRESHOLD);
}

/** One item's row from the pictures in `dir`: its view 0's coverage (a two-view scene's two panels together, as the
 *  sheet the server puts together) against the floor, each picture's staging, and why a picture is missing. `paths`
 *  capture-paths.json, `states` shot-state.json, `runs` per size the shoot's exit and what it said. */
export function firstViewRow(dir, plan, { paths = {}, states = {}, runs = {} } = {}) {
  const row = { feature: plan.feature, framing: plan.framing, source: plan.source, size: plan.size, views: plan.views ?? 0 };
  if (plan.skip) return { ...row, status: "behaviour", note: plan.skip };
  let diff = 0;
  let total = 0;
  const problems = [];
  let missing = null;
  for (const part of plan.parts) {
    const [w, off] = partFiles(plan.feature, part.name);
    const run = runs[part.size] || {};
    const have = (f) => existsSync(join(dir, f));
    for (const f of [w, off]) {
      if (have(f)) continue;
      const why = paths[f]?.why;
      // The shooter refused a one-colour picture of the item: view 0 shows nothing of it.
      if (f === w && why) problems.push(`${part.name}: view 0 shows nothing of the asset (the shooter refused its picture: ${why.replace(/; offscreen:.*$/, "")})`);
      else missing = missing || `${f}: ${run.said || `the shoot ended (exit ${run.code ?? "?"}) without it`}`;
    }
    if (!have(w) || !have(off)) continue;
    const a = toRgba(decodePng(readFileSync(join(dir, w))));
    const b = toRgba(decodePng(readFileSync(join(dir, off))));
    const n = a.width * a.height;
    diff += Math.round(pairCoverage(a, b) * n);
    total += n;
    const st = stagingProblems(w, { ...FIRST_VIEW_RESET, ...part.params, [P("subject_off")]: 0 }, states[w] ?? null, topCorners(a));
    // A corner the asset itself covers is the asset, not the backdrop: there only the bare background and the engine's word count.
    problems.push(...st.filter((x) => !/corner's grey is/.test(x) || !cornerIsAsset(a, b)));
  }
  if (problems.length) return { ...row, status: "fail", coverage: total ? diff / total : 0, problem: problems.join("; ") };
  if (missing) return { ...row, status: "no-picture", problem: missing };
  const coverage = total ? diff / total : 0;
  const under = pairProblem("view 0", coverage);
  return { ...row, status: under ? "fail" : "pass", coverage, ...(under ? { problem: under } : {}) };
}

/** The table and the exit: 1 when any item fails, else 10 when any had no picture, 8 when all were refused, else 0. */
export function firstViewReport(rows, out) {
  const pct = (r) => (r.coverage === undefined ? "-" : `${(r.coverage * 100).toFixed(2)}%`);
  const lines = ["| item | framing | size | coverage | result | why |", "|---|---|---|---|---|---|"];
  for (const r of rows) lines.push(`| ${r.feature} | ${r.framing ?? "-"}${r.views === 2 ? " (two views)" : ""} | ${r.size ?? "-"} | ${pct(r)} | ${r.status} | ${String(r.problem ?? r.refused ?? r.note ?? "").replace(/\|/g, "/").slice(0, 400)} |`);
  const count = (s) => rows.filter((r) => r.status === s).length;
  const sum = `${rows.length} items: ${count("pass")} pass, ${count("fail")} fail, ${count("no-picture")} no picture, ${count("refused")} refused, ${count("behaviour")} behaviour`;
  if (out) {
    writeFileSync(join(out, "first-view.json"), JSON.stringify({ floor: MIN_COVERAGE, threshold: DIFF_THRESHOLD, summary: sum, items: rows }, null, 1) + "\n");
    writeFileSync(join(out, "first-view.md"), [sum, "", ...lines, ""].join("\n"));
  }
  for (const r of rows) console.log(`${r.feature}: ${r.status}${r.coverage !== undefined ? ` ${pct(r)}` : ""}${r.problem ? `: ${r.problem}` : r.refused ? `: ${r.refused}` : ""}`);
  console.log(sum);
  if (count("fail")) return 1;
  if (count("no-picture")) return SHOOT_NO_PICTURE;
  if (rows.length && count("refused") === rows.length) return SHOOT_REFUSED;
  return 0;
}

/** The first line of a shoot's stderr that says why it took no picture (or refused, or wasn't ready). */
export function shootSaid(text) {
  const l = String(text || "").split(/\r?\n/);
  return l.find((x) => /no picture taken|not ready to shoot|refused by the render app|time limit reached/.test(x))?.replace(/^asset-shoot: /, "") ?? null;
}

/** Whether the listing shoot ended for its own reasons (no picture, a crash), neither listed nor refused. */
export const listingFailed = (code) => code !== 0 && code !== SHOOT_REFUSED;

/** Whether first-view must stop after listing the build's items, and why: `null` to go on. A listing that took no
 *  picture is said as such (exit 10, a run to repeat), never mistaken for a one-asset build (2026-11-15: two 30-item
 *  pages were reported as "a one-asset build" when the listing shoot had ended without its stats line). */
export function firstViewListing({ code, said = null, list = null, items = null }) {
  const want = items || list;
  if (want && (list || want.length === 1)) return null;
  if (code === SHOOT_REFUSED) return { exit: SHOOT_REFUSED, why: `the render app refused the build${said ? `: ${said}` : ""}` };
  if (listingFailed(code))
    return { exit: SHOOT_NO_PICTURE, why: `no picture taken while listing the build's items (${said || `the shoot ended with exit ${code}`}), twice: a run to repeat, not a fault of any item` };
  return { exit: 2, why: "first-view needs --items <the feature> for a one-asset build (its stats line lists no items)" };
}

/** first-view's run (see the header): list the build's items, plan each, shoot per size, judge each. */
function firstView(dist, out, { items = null, liveItems = null, readyS = "300" } = {}) {
  const root = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");
  const shooter = join(root, "tools", "studio", "asset-shoot.mjs");
  mkdirSync(out, { recursive: true });
  const shoot = (shotsFile, size, more = []) => {
    const r = spawnSync(process.execPath, [shooter, "--dist", dist, "--out", out, "--size", size, "--shots-file", shotsFile, "--warm-ms", String(warmFor(buildText(dist))), "--ready-timeout-s", readyS, ...more], { encoding: "utf8", windowsHide: true, maxBuffer: 64 << 20 });
    process.stderr.write(r.stderr || "");
    return { code: r.status, said: shootSaid(r.stderr) };
  };
  // 1. What the build lists (the stats line's `items`; a one-asset build: --items).
  const none = join(out, "list-shots.json");
  writeFileSync(none, "[]");
  const readStats = () => { try { return JSON.parse(readFileSync(join(out, "stats.json"), "utf8")); } catch { return {}; } };
  rmSync(join(out, "stats.json"), { force: true });
  // A shoot that ended 0 without writing its stats (seen 2026-11-15 on two heavy pages: nothing on stderr after the GPU
  // lock) is a lost run too, never a build without items.
  const listOnce = () => {
    const r = shoot(none, "640x360", ["--stats", join(out, "stats.json")]);
    const lost = r.code === 0 && !existsSync(join(out, "stats.json"));
    return lost ? { code: SHOOT_NO_PICTURE, said: "the shoot ended (exit 0) without its stats line" } : r;
  };
  let listed = listOnce();
  let stats = readStats();
  // A listing that took no picture (the shooter's own failure, not the build's) is a run to repeat: once.
  if (listingFailed(listed.code)) {
    console.error(`asset-pair-check: listing the build's items took no picture (${listed.said || `the shoot ended with exit ${listed.code}`}); trying once more`);
    listed = listOnce();
    stats = readStats();
  }
  const list = Array.isArray(stats.items) && stats.items.length ? stats.items : null;
  const want = items || list;
  const stop = firstViewListing({ code: listed.code, said: listed.said, list, items });
  if (stop) {
    console.error(`asset-pair-check: ${stop.why}`);
    return stop.exit;
  }
  if (listed.code === SHOOT_REFUSED) {
    const why = (() => { try { return JSON.parse(readFileSync(join(out, "refused.json"), "utf8")).refused; } catch { return listed.said; } })();
    return firstViewReport(want.map((f) => ({ feature: f, status: "refused", refused: why })), out);
  }
  if (listed.code !== 0) return firstViewReport(want.map((f) => ({ feature: f, status: "no-picture", problem: `listing the build's items: ${listed.said || `the shoot ended (exit ${listed.code})`}` })), out);
  for (const f of want) if (list && !list.includes(f)) console.error(`asset-pair-check: ${f} is not in this build (it lists ${list.length} items)`);
  const cards = (() => { try { return Object.fromEntries((JSON.parse(readFileSync(liveItems, "utf8")).items || []).map((c) => [c.asset, c])); } catch { return {}; } })();
  const plans = want.filter((f) => !list || list.includes(f)).map((f) => firstViewPlan(root, f, { card: cards[f] ?? null }));
  const onlyOf = (f) => (list ? list.indexOf(f) + 1 : 0);
  // An earlier run's pictures of these items never count for this one.
  for (const p of plans) for (const part of p.parts) for (const f of partFiles(p.feature, part.name)) rmSync(join(out, f), { force: true });
  // 2. One shoot per picture size (the window is the picture).
  const runs = {};
  for (const size of [...new Set(plans.flatMap((p) => p.parts.map((x) => x.size)))]) {
    const shots = firstViewShots(plans, size, onlyOf);
    const f = join(out, `shots-${size}.json`);
    writeFileSync(f, JSON.stringify(shots, null, 1));
    console.log(`asset-pair-check: first-view ${shots.length / 2} picture pair(s) at ${size}`);
    runs[size] = shoot(f, size);
  }
  const read = (n) => { try { return JSON.parse(readFileSync(join(out, n), "utf8")); } catch { return {}; } };
  const [paths, states] = [read("capture-paths.json"), read("shot-state.json")];
  return firstViewReport(plans.map((p) => firstViewRow(out, p, { paths, states, runs })), out);
}

function arg(argv, k, d) {
  const i = argv.indexOf("--" + k);
  return i > 0 && argv[i + 1] !== undefined && !argv[i + 1].startsWith("--") ? argv[i + 1] : d;
}

function report(rows, jsonFile) {
  for (const r of rows)
    console.log(
      r.measure === "light_swap"
        ? `${r.name}: the asset's brightness changes by ${r.coverage.toFixed(3)} when the sun moves (floor ${MIN_LIGHT_SWAP}) ${r.problem ? "FAIL" : "ok"}`
        : r.measure === "stand"
          ? `${r.name}: eye ${r.eye ? `[${r.eye.eye.map((v) => v.toFixed(2)).join(", ")}], ground ${r.eye.ground ?? "none"}, surface ${r.eye.surface ?? "none"}${r.eye.inside ? ", inside a volume" : ""}` : "not reported"} ${r.problem ? "FAIL" : "ok"}`
          : `${r.name}: ${(r.coverage * 100).toFixed(2)}% of the pixels differ (floor ${(MIN_COVERAGE * 100).toFixed(0)}%) ${r.problem ? "FAIL" : "ok"}`
    );
  if (jsonFile) writeFileSync(jsonFile, JSON.stringify({ floor: MIN_COVERAGE, threshold: DIFF_THRESHOLD, pairs: rows }, null, 2));
  const bad = rows.filter((r) => r.problem);
  for (const r of bad) console.error(`asset-pair-check: ${r.problem}`);
  return bad.length ? 1 : 0;
}

export function main(argv) {
  const cmd = argv[0];
  if (cmd === "measure") {
    const dir = arg(argv, "dir");
    if (!dir) return (console.error("usage: asset-pair-check.mjs measure --dir <folder> [--names view0,light]"), 2);
    return report(measureAll(dir, arg(argv, "names", "view0").split(","), { needEye: argv.includes("--need-eye") }), arg(argv, "json"));
  }
  if (cmd === "measure-repeat") {
    const [a, b] = [arg(argv, "a"), arg(argv, "b")];
    if (!a || !b) return (console.error("usage: asset-pair-check.mjs measure-repeat --a <folder> --b <folder> [--names a.png,b.png]"), 2);
    const names = arg(argv, "names") ? arg(argv, "names").split(",") : readdirSync(a).filter((f) => f.endsWith(".png") && existsSync(join(b, f))).sort();
    if (!names.length) return (console.error("asset-pair-check: no picture is in both folders"), 2);
    return reportRepeat(compareRuns(a, b, names, { out: b }), arg(argv, "json"));
  }
  if (cmd === "staging") {
    const dir = arg(argv, "dir");
    if (!dir) return (console.error("usage: asset-pair-check.mjs staging --dir <folder> [--shots-file <shots.json>] [--params <json>] [--json <file>]"), 2);
    const states = statesOf(dir);
    // The shots in the order they were shot: the shots file, else shot-state.json's own (each with the params it sent).
    const shots = arg(argv, "shots-file") ? JSON.parse(readFileSync(arg(argv, "shots-file"), "utf8")) : Object.entries(states || {}).map(([file, s]) => ({ file, params: s.params || {} }));
    if (!shots.length) return (console.error(`asset-pair-check: no shots to check in ${dir} (no --shots-file and no shot-state.json)`), 2);
    return reportStaging(stagingRows(dir, shots, states, { extra: arg(argv, "params") ? JSON.parse(arg(argv, "params")) : {} }), arg(argv, "json"));
  }
  if (cmd === "repeat") {
    const [dist, out] = [arg(argv, "dist"), arg(argv, "out")];
    const asset = arg(argv, "asset");
    let shotsFile = arg(argv, "shots-file");
    if (!dist || !out || (!asset && !shotsFile)) return (console.error("usage: asset-pair-check.mjs repeat --dist <dist> --out <folder> (--asset <feature> | --shots-file <shots.json>) [--runs 2]"), 2);
    const root = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");
    const size = arg(argv, "size", "1536x864");
    const runs = Math.max(2, Number(arg(argv, "runs", "2")) || 2);
    mkdirSync(out, { recursive: true });
    if (!shotsFile) {
      const sc = sceneOf(JSON.parse(readFileSync(join(root, "catalog", "procedural", "ref_classes.json"), "utf8")), asset.split("@")[0], size);
      const [w, h] = size.split("x").map(Number);
      if (arg(argv, "fov")) sc.fov = Number(arg(argv, "fov"));
      if (arg(argv, "horizon")) sc.pitch = pitchForHorizon(sc.fov, w / h, Number(arg(argv, "horizon")));
      if (arg(argv, "pitch")) sc.pitch = Number(arg(argv, "pitch"));
      if (arg(argv, "sun-pitch")) sc.sunPitch = Number(arg(argv, "sun-pitch"));
      shotsFile = join(out, "repeat-shots.json");
      writeFileSync(shotsFile, JSON.stringify(repeatShots(sc), null, 1));
    }
    const shotList = JSON.parse(readFileSync(shotsFile, "utf8"));
    const names = shotList.map((s) => s.file);
    console.log(`asset-pair-check: repeat ${asset || shotsFile}: ${names.join(", ")} at ${size}, ${runs} runs`);
    const params = arg(argv, "params") ? JSON.parse(arg(argv, "params")) : {};
    const extra = [...(arg(argv, "params") ? ["--params", arg(argv, "params")] : []), ...(arg(argv, "timeout-s") ? ["--timeout-s", arg(argv, "timeout-s")] : []), "--ready-timeout-s", arg(argv, "ready-timeout-s", "300")];
    // The wait before the first shot: a short minimum when the build says when it is ready, else the measured 40 s.
    const warm = arg(argv, "warm-ms", String(warmFor(buildText(dist))));
    // Each run's pictures are also checked for the staging their params ask for and the engine's ready word: runs wrong
    // the same way every time (the bare background in every run) pass the repeat comparison, never this.
    const staged = [];
    for (let i = 1; i <= runs; i++) {
      const dir = join(out, `run-${i}`);
      const r = spawnSync(process.execPath, [join(root, "tools", "studio", "asset-shoot.mjs"), "--dist", dist, "--out", dir, "--size", size, "--shots-file", shotsFile, "--warm-ms", warm, ...extra], { stdio: "inherit", windowsHide: true });
      if (r.status === 8) return (console.error("asset-pair-check: the render app can't draw this asset (refused); nothing to repeat"), 8);
      if (r.status === 6) return (console.error(`asset-pair-check: run ${i}: the page was not ready to shoot within the ceiling (the reason is above); no picture taken`), 6);
      if (r.status === SHOOT_NO_PICTURE) return (console.error(`asset-pair-check: run ${i} took no picture (the shoot's reason is above): a run to repeat, not a fault of the asset or its staging`), SHOOT_NO_PICTURE);
      if (r.status !== 0) return (console.error(`asset-pair-check: run ${i}'s shoot failed (exit ${r.status})`), 3);
      staged.push(...stagingRows(dir, shotList, statesOf(dir), { extra: params }).map((x) => ({ ...x, name: `run-${i}/${x.name}`, problem: x.problem && `run ${i}: ${x.problem}` })));
    }
    const rows = [];
    for (let i = 2; i <= runs; i++) rows.push(...compareRuns(join(out, "run-1"), join(out, `run-${i}`), names, { run: i, out }));
    const a = reportRepeat(rows, join(out, "repeat-check.json"));
    const b = reportStaging(staged, join(out, "staging-check.json"));
    return a || b;
  }
  if (cmd === "first-view") {
    const [dist, out] = [arg(argv, "dist"), arg(argv, "out")];
    if (!dist || !out) return (console.error("usage: asset-pair-check.mjs first-view --dist <dist> --out <folder> [--items a,b] [--live-items <file>]"), 2);
    return firstView(dist, out, { items: arg(argv, "items") ? arg(argv, "items").split(",") : null, liveItems: arg(argv, "live-items"), readyS: arg(argv, "ready-timeout-s", "300") });
  }
  if (cmd === "shoot") {
    const [dist, out, asset] = [arg(argv, "dist"), arg(argv, "out"), arg(argv, "asset")];
    if (!dist || !out || !asset) return (console.error("usage: asset-pair-check.mjs shoot --dist <dist> --out <folder> --asset <feature>"), 2);
    const root = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");
    const size = arg(argv, "size", "1536x864");
    const sc = sceneOf(JSON.parse(readFileSync(join(root, "catalog", "procedural", "ref_classes.json"), "utf8")), asset.split("@")[0], size);
    const [w, h] = size.split("x").map(Number);
    if (arg(argv, "fov")) sc.fov = Number(arg(argv, "fov"));
    if (arg(argv, "horizon")) sc.pitch = pitchForHorizon(sc.fov, w / h, Number(arg(argv, "horizon")));
    if (arg(argv, "pitch")) sc.pitch = Number(arg(argv, "pitch"));
    if (arg(argv, "sun-pitch")) sc.sunPitch = Number(arg(argv, "sun-pitch"));
    // The set-up's own player values (the item card's `shot.scene`, the tab's `staging.setup`): where it stands, which
    // way it faces, its eye, and the backdrop (`--extra '{"kit.proc_field.stage_set":1}'`).
    const stand = Number(arg(argv, "stand", "0"));
    const camYaw = Number(arg(argv, "yaw", "0"));
    const extra = arg(argv, "extra") ? JSON.parse(arg(argv, "extra")) : {};
    if (arg(argv, "eye")) extra["kit.proc_field.cam_eye_m"] = Number(arg(argv, "eye"));
    mkdirSync(out, { recursive: true });
    const shotsFile = join(out, "pair-shots.json");
    writeFileSync(shotsFile, JSON.stringify(pairShots(sc, { camYaw, stand, extra }), null, 1));
    console.log(`asset-pair-check: ${asset} at fov ${sc.fov}, pitch ${sc.pitch}, stand ${stand}, yaw ${camYaw}, ${size}`);
    const r = spawnSync(process.execPath, [join(root, "tools", "studio", "asset-shoot.mjs"), "--dist", dist, "--out", out, "--size", size, "--shots-file", shotsFile, "--stats", join(out, "stats.json"), "--warm-ms", arg(argv, "warm-ms", String(warmFor(buildText(dist)))), "--ready-timeout-s", arg(argv, "ready-timeout-s", "300")], { stdio: "inherit", windowsHide: true });
    if (r.status !== 0) return (console.error(`asset-pair-check: the shoot failed (exit ${r.status})`), 3);
    if (!existsSync(join(out, "view0-off.png"))) return (console.error("asset-pair-check: no picture without the asset"), 3);
    return report(measureAll(out, ["view0", "light"], { needEye: true }), join(out, "pair-check.json"));
  }
  console.error("usage: node tools/studio/asset-pair-check.mjs shoot|measure|repeat|measure-repeat|staging|first-view ...");
  return 2;
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? "").href) process.exit(main(process.argv.slice(2)));
