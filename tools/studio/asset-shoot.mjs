// Headless, muted pictures of one proof-game scene (examples/proc-field, a dev
// scene feature such as cube, pebbles or cone) for an Asset Studio round.
// The one capture script behind docs/ASSET_STUDIO_GUIDE.md.
//
//   node tools/studio/asset-shoot.mjs --dist <trunk dist folder> --out <folder>
//        [--size 1536x1024] [--tier high]  (the tier the engine starts at: shoot-tier.mjs answers the engine's own
//                                           saved-tier entry, `evani:<game>:render.tier`, whatever the game is called.
//                                           Each shot records the tier the engine says it drew, `tier`, beside the
//                                           one asked for, `tier_asked`, in shot-state.json and in the --stats file;
//                                           a picture or a count at another tier than asked is not taken: exit 9)
//        [--view-param kit.proc_field.cube_view]
//        [--shots "0:round.png,1:close.png"]   (view value : file name, comma separated)
//        [--params '{"kit.proc_field.cube_wear":0.5}']  (set before the first shot)
//        [--shots-file shots.json]  ([{"view":0,"file":"a.png","params":{"k":v}}], overrides --shots)
//        [--settle-ms 3000] [--frames 40] [--timeout-s 420]  (the whole run; default the ready ceiling + 120 s, at least 240)
//        [--warm-ms 0]  (an extra wait before the first shot: a minimum, whatever the build; a build without the ready
//                        signal needs the long fixed one, 40000 for a heavy page: docs/EVANI_COMMONS.md "Ready to shoot")
//        [--ready-timeout-s 300]  (a build with window.__engine.readyToShoot(): before every shot, wait until the engine
//                                 says the picture is final (every build, upload, shader and param of the shot drawn,
//                                 30 frames in a row with nothing pending), up to this ceiling, and also for the page to
//                                 start; past it no picture is taken: "asset-shoot: <file>: not ready to shoot after N s
//                                 (still: <what it waited for>)" on stderr and exit 6. Each shot's readyState() (what it
//                                 waited for, the staging and backdrop it drew, the seconds it took) and its params go
//                                 to shot-state.json in --out (asset-pair-check.mjs staging reads it))
//        [--busy-timeout-s 180]  (a build WITHOUT the ready signal: before every shot, wait while
//                                window.__engine.pipelinesBusy() says shaders or pipelines are still building: a look param
//                                that changes a shader body, such as the grey studio sweep's haze, only shows once its
//                                rebuild is in, tens of seconds on a big shader; a build without either hook is shot after
//                                the settle as before)
//        [--stats <file.json>]  (the commons-render app only: sets kit.proc_field.stats and writes the asset's
//                               mesh stats {triangles, vertices, assets, bbox_min, bbox_max} from its console line)
//        [--offscreen-dist <dist>]  (the backup: a build of the same app and features plus `live`; default
//                                    <dist>-offscreen when that folder exists; not needed when <dist> has `live`)
//        [--force-primary-fail] [--force-offscreen-fail]  (tests only: treat that path's picture as unusable)
//        [--refuse-sky]  (exit 5 before shooting if a shot sets kit.proc_field.staging 2, the outdoor sky; every
//                         shot's camera, studio and staging are logged either way)
//        [--measure <file.json>]  (the commons-render app only, with kit.proc_field.test_scene set in --params:
//                                 sets kit.proc_field.measure and writes the test scene's measures
//                                 {"<spec id>": number|null} from its `evani-field-measure` console line)
//
// Serves <dist> on a free 127.0.0.1 port, opens it in headless Chrome (a fresh
// profile under TEMP, --mute-audio, closed by its own PID; the graphics card,
// never a software renderer), sets params through the dev build's
// window.__engine.paramSet (a build with the dev hooks: every scene feature
// has them), hides the engine overlay and saves a PNG per shot at the
// window's own size (original quality). Only synthetic CDP input: never the
// real mouse or keyboard. A shot's params (the view param, --params, the
// shot's own) go in ONE call, so they land in the same frame: one call each
// let a frame fall between a sky view's camera and its staging, which put
// the grey sweep up for that frame (staging-lost, 2026-11-14).
//
// Every picture is checked (tools/studio/visual-review.mjs `usable`): the right size, not blank, black or one
// flat colour (a shot with kit.proc_field.subject_off 1 hides the asset on purpose: it may be one flat colour, but
// is still size-checked and never black). An unusable browser screenshot (or one that throws) is retaken by the engine itself: its own
// off-screen read-back of the frame it drew (`capture.frame` through window.evani.live, the render `capture`
// feature; docs/LIVE_API.md 6.14), with the same camera, params and size: on the same page when the build has
// `live`, else on a page of --offscreen-dist. capture-paths.json in --out records which path made each
// picture ({"<file>": {"path": "browser" | "offscreen", "primary_problem"?}}); visual-review.mjs copies it into
// the notes as capture_path. Both paths failing: {"path": "failed", "why"}, the reason on stderr
// ("asset-shoot: no usable picture for <file>: browser: ...; offscreen: ...") and exit 4.
//
// An asset the render app can't draw (its `evani-field-refused` console line or the stats line's `refused`, since
// 7d112b21): "asset-shoot: refused by the render app: <its reason>", refused.json in --out, no picture, exit 8
// (tools/studio/field-refused.mjs).
//
// A run that takes no picture for a reason of its own (not the asset, not its staging) says so and exits 10
// (NO_PICTURE_EXIT): the browser didn't start, the page never started, the run stalled with nothing left to wait for, or
// it ended before its last shot. "asset-shoot: no picture taken: <why> (during <step>)" on stderr, whatever the cause;
// a run never ends 0 without every picture (2026-11-15: about one run in 10-20 under load ended 0 after taking the GPU
// lock, with no line and no picture, and its caller read a missing picture as a staging or asset fault). The 10 is a
// run that may simply be tried again; the time limit keeps its own 3, "not ready to shoot" its 6.
//
// A build that says which tier it draws (readyState().notes.tier: the proof game's kit does) and draws another one than
// --tier: "asset-shoot: <file>: drawn at the <x> tier, not the <y> tier it was asked for; no picture taken", exit 9
// (TIER_EXIT). A build that says no tier is shot as before, its tier recorded as unknown (null) and said once on stderr
// (2026-11-23, BUGS F-49: --tier used to write a name the engine never read, and shots came out at Medium unnoticed).
import { createServer } from "node:http";
import { readFileSync, existsSync, mkdirSync, writeFileSync } from "node:fs";
import { join, extname, resolve } from "node:path";
import { startChrome, STUBS, sleep } from "../bench-runner/chrome.mjs";
import { usable } from "./visual-review.mjs";
import { REFUSED_HOOK, REFUSED_EXIT, reasonOfLine, reasonOfStats, refusedMessage } from "./field-refused.mjs";
import { tierScript, tierRecord, tierProblem } from "./shoot-tier.mjs";

const arg = (k, d) => {
  const i = process.argv.indexOf("--" + k);
  return i > 0 && process.argv[i + 1] !== undefined && !process.argv[i + 1].startsWith("--") ? process.argv[i + 1] : d;
};
const dist = arg("dist");
const out = arg("out");
if (!dist || !out) {
  console.error("usage: node tools/studio/asset-shoot.mjs --dist <dist> --out <folder> [--shots \"0:round.png\"] [--view-param <name>] [--params <json>] [--size WxH]");
  process.exit(2);
}
const [W, H] = arg("size", "1536x1024").split("x").map(Number);
const tier = arg("tier", "high");
// The source that makes the engine start at --tier (shoot-tier.mjs), and the exit code of a picture or a count the
// engine says it drew at another tier.
const TIER_EXIT = 9;
let TIER_SCRIPT;
try { TIER_SCRIPT = tierScript(tier); } catch (e) { console.error("asset-shoot: --tier: " + e.message); process.exit(2); }
const viewParam = arg("view-param", "");
const extra = JSON.parse(arg("params", "{}"));
const settle = Number(arg("settle-ms", "3000"));
const nFrames = Number(arg("frames", "40"));
const statsFile = arg("stats", "");
const warm = Number(arg("warm-ms", "0"));
const measureFile = arg("measure", "");
const busyTimeout = Number(arg("busy-timeout-s", "180")) * 1000;
const readyTimeout = Number(arg("ready-timeout-s", "300")) * 1000;
const runLimitS = Number(arg("timeout-s", String(Math.max(240, readyTimeout / 1000 + 120))));
// Exit code when a page never says it is ready to shoot within --ready-timeout-s (no picture taken).
const NOT_READY_EXIT = 6;
// One in-page wait of up to `ms` for the engine's ready answer, checked every drawn frame; resolves with readyState().
const READY_WAIT = "(ms) => new Promise((r) => { const t0 = performance.now(); const f = () => { const s = window.__engine.readyState(); if ((s && s.ready) || performance.now() - t0 > ms) r(s); else requestAnimationFrame(f); }; requestAnimationFrame(f); })";
// The commons-render app writes one console line `evani-field-stats {json}` while kit.proc_field.stats is 1.
const STATS_HOOK = ";(()=>{const o=console.log;console.log=function(){try{const s=String(arguments[0]);if(s.startsWith('evani-field-stats '))window.__fieldStats=s.slice(18)}catch(e){}return o.apply(this,arguments)}})()";
// ... and, for the player camera, `evani-field-eye {json}` whenever its eye moves (where it stands and what is under
// and round it): with --stats, each picture gets `<name>.eye.json` beside it (asset-pair-check.mjs's standing check).
const EYE_HOOK = ";(()=>{const o=console.log;console.log=function(){try{const s=String(arguments[0]);if(s.startsWith('evani-field-eye '))window.__fieldEye=s.slice(16)}catch(e){}return o.apply(this,arguments)}})()";
// ... and `evani-field-measure {json}` once while kit.proc_field.measure is 1 (a test scene's own probes).
const MEASURE_HOOK = ";(()=>{const o=console.log;console.log=function(){try{const s=String(arguments[0]);if(s.startsWith('evani-field-measure '))window.__fieldMeasure=s.slice(20)}catch(e){}return o.apply(this,arguments)}})()";
const shots = arg("shots-file")
  ? JSON.parse(readFileSync(arg("shots-file"), "utf8"))
  : arg("shots", "0:round.png").split(",").map((s) => { const [view, file] = s.split(":"); return { view: Number(view), file }; });
// The camera, studio and staging each shot asks for (commons-render's object views), logged; --refuse-sky (server-views
// passes it for a build with the grey studio sweep) refuses, before any browser starts, a shot staged on the outdoor
// sky (kit.proc_field.staging 2): the 2026-11-11 Pebbles fault, when the website showed the sky. Exit 5.
const refuseSky = process.argv.includes("--refuse-sky");
{
  const P = "kit.proc_field.";
  let sky = 0;
  for (const s of shots) {
    const p = { ...extra, ...(s.params || {}) };
    if (!(P + "cam_free" in p) && !(P + "staging" in p)) continue;
    const g = (k) => p[P + k];
    const n = (k) => g(k) ?? "-";
    const st = g("staging") === 2 ? "sky (2)" : g("staging") === 1 ? "grey sweep (1)" : "auto";
    console.error(`asset-shoot: ${s.file}: camera yaw ${n("cam_yaw_deg")} pitch ${n("cam_pitch_deg")} distance ${n("cam_dist_scale")} aim ${n("cam_aim_y")} lens ${n("cam_lens_deg")}; studio ${n("studio_backdrop")}/${n("studio_floor")}/${n("studio_warmth")}; staging ${st}`);
    if (g("staging") === 2) sky++;
  }
  if (refuseSky && sky) {
    console.error(`asset-shoot: refused (--refuse-sky): ${sky} shot(s) staged on the outdoor sky (kit.proc_field.staging 2) with a build that has the grey studio sweep`);
    process.exit(5);
  }
}
// Where the run is (said when it ends early), and whether it reached its end.
let step = "starting";
let finished = false;
let taken = 0;
const NO_PICTURE_EXIT = 10;
const noPicture = (why) => `asset-shoot: no picture taken: ${why} (during ${step}; ${taken} of ${shots.length} picture(s) taken)`;
// Nothing left to wait for (a browser answer that will never come): never a silent end.
process.on("beforeExit", () => {
  if (finished) return;
  console.error(noPicture("the run stalled with nothing left to wait for"));
  finished = true;
  process.exit(NO_PICTURE_EXIT);
});
// Any other early end (an exit from elsewhere, a crash outside the run's own catch): said, and never 0.
process.on("exit", (c) => {
  if (finished) return;
  console.error(noPicture(`the run ended early (exit ${c})`));
  if (!c) process.exitCode = NO_PICTURE_EXIT;
});
const root = resolve(dist);
mkdirSync(out, { recursive: true });
const offDist = arg("offscreen-dist", existsSync(root + "-offscreen") ? root + "-offscreen" : "");
const forcePrimaryFail = process.argv.includes("--force-primary-fail");
const forceOffscreenFail = process.argv.includes("--force-offscreen-fail");
const pathsFile = join(out, "capture-paths.json");
const paths = (() => { try { return JSON.parse(readFileSync(pathsFile, "utf8")); } catch { return {}; } })();
// What the engine said at each shot (a build with the ready signal): {"<file>": {ready, settled, need, frame, waiting,
// notes, waited_s, params}}.
const stateFile = join(out, "shot-state.json");
const states = (() => { try { return JSON.parse(readFileSync(stateFile, "utf8")); } catch { return {}; } })();
let failed = 0;
// How these pictures were shot, so Evani.App's backup hook (tools/studio/review-backup.mjs, named in
// .vibedeck/visual-capture.json) can shoot the same views again into its own folder.
{
  const recipeFile = join(out, "capture-recipe.json");
  const old = (() => { try { return JSON.parse(readFileSync(recipeFile, "utf8")); } catch { return null; } })();
  const same = old && old.dist === root && old.size === `${W}x${H}` && JSON.stringify(old.params) === JSON.stringify(extra) && old.view_param === viewParam && old.tier === tier;
  const keep = same ? (old.shots || []).filter((s) => !shots.some((n) => n.file === s.file)) : [];
  writeFileSync(recipeFile, JSON.stringify({ tool: "tools/studio/asset-shoot.mjs", dist: root, offscreen_dist: offDist ? resolve(offDist) : "", size: `${W}x${H}`, tier, view_param: viewParam, params: extra, settle_ms: settle, frames: nFrames, warm_ms: warm, shots: [...keep, ...shots] }, null, 1) + "\n");
}

const MIME = { ".html": "text/html", ".js": "text/javascript", ".wasm": "application/wasm", ".css": "text/css", ".png": "image/png", ".jpg": "image/jpeg", ".json": "application/json" };
const srv = createServer((q, r) => {
  let p = decodeURIComponent(q.url.split("?")[0]);
  // /offscreen/... serves the backup build (--offscreen-dist).
  const base = offDist && p.startsWith("/offscreen/") ? resolve(offDist) : root;
  if (base !== root) p = p.slice("/offscreen".length);
  if (p.endsWith("/")) p += "index.html";
  const f = join(base, p);
  if (!f.startsWith(base) || !existsSync(f)) { r.writeHead(404); r.end(); return; }
  r.writeHead(200, { "content-type": MIME[extname(f)] || "application/octet-stream" });
  r.end(readFileSync(f));
});
step = "serving the build";
await new Promise((ok) => srv.listen(0, "127.0.0.1", ok));
const url = `http://127.0.0.1:${srv.address().port}/`;
step = "starting the headless browser (after the GPU capture lock)";
const chrome = await startChrome({ width: W, height: H, flags: [], prefix: "evani-assetshoot-" }).catch((e) => {
  console.error(noPicture(`the browser didn't start: ${String((e && e.message) || e).slice(0, 300)}`));
  finished = true;
  srv.close();
  process.exit(NO_PICTURE_EXIT);
});
const { cdp, stop } = chrome;
const limit = setTimeout(() => { console.error(`asset-shoot: time limit reached during ${step}; stopping`); finished = true; stop().finally(() => process.exit(3)); }, runLimitS * 1000);
let code = 0;
try {
  // One page of a build: the scene loaded and --params set.
  const openPage = async (pageUrl, hooks) => {
    const { targetId } = await cdp.send("Target.createTarget", { url: "about:blank" });
    const { sessionId: s } = await cdp.send("Target.attachToTarget", { targetId, flatten: true });
    const send = (m, p) => cdp.send(m, p, s, 120000);
    await send("Page.enable");
    await send("Runtime.enable");
    await send("Emulation.setDeviceMetricsOverride", { width: W, height: H, deviceScaleFactor: 1, mobile: false });
    await send("Page.addScriptToEvaluateOnNewDocument", { source: STUBS + TIER_SCRIPT + hooks });
    const ev = async (expr) => {
      const r = await send("Runtime.evaluate", { expression: expr, awaitPromise: true, returnByValue: true });
      if (r.exceptionDetails) throw new Error(expr.slice(0, 80) + ": " + JSON.stringify(r.exceptionDetails).slice(0, 300));
      return r.result.value;
    };
    const setParam = async (k, v) => {
      const ok = await ev(`window.__engine.paramSet(${JSON.stringify(k)}, ${JSON.stringify(v)})`);
      if (!ok) console.error("param not set:", k);
    };
    // Every param of a step in one call: they land in the same frame.
    const setParams = async (ps) => {
      const list = Object.entries(ps);
      if (!list.length) return;
      const missed = await ev(`(() => { const m = []; for (const [k, v] of ${JSON.stringify(list)}) if (!window.__engine.paramSet(k, v)) m.push(k); return m; })()`);
      for (const k of missed || []) console.error("param not set:", k);
    };
    const frames = (n) => ev(`new Promise(r => { let k = 0; const f = () => { if (++k >= ${n}) r(k); else requestAnimationFrame(f); }; requestAnimationFrame(f); })`);
    step = `opening the page ${pageUrl}`;
    await send("Page.navigate", { url: pageUrl });
    // The page starts (the dev hooks appear): a heavy page on a busy PC can take minutes, so up to the ready ceiling.
    const startMs = Math.max(60000, readyTimeout);
    const t0 = Date.now();
    let up = false;
    while (!up && Date.now() - t0 < startMs) { up = await ev(`!!(window.__engine && window.__engine.paramSet)`); if (!up) await sleep(500); }
    if (!up) throw Object.assign(new Error(`the page never started (no window.__engine.paramSet in ${Math.round(startMs / 1000)} s; is this a dev scene build?)`), { noPicture: true });
    // The engine's ready-to-shoot answer (evani-render shot_ready.rs; a build before it has none).
    const ready = await ev(`typeof window.__engine.readyToShoot === 'function' && typeof window.__engine.readyState === 'function'`);
    if (!ready) await sleep(6000);
    await setParams(extra);
    if (warm > 0) await sleep(warm);
    const live = await ev(`!!(window.evani && window.evani.live && window.evani.live.call)`);
    return { send, ev, setParam, setParams, frames, live, ready };
  };
  const hideOverlay = (pg) => pg.ev(`(() => { const o = document.getElementById('evani-overlay'); if (o) o.style.visibility = 'hidden'; return true; })()`);
  // Wait until the engine says the picture is final (a build with the ready signal), up to the ceiling from `since`.
  // Never shoots early: past the ceiling it throws (exit 6, "not ready to shoot").
  const waitReady = async (pg, file, since) => {
    for (;;) {
      const left = readyTimeout - (Date.now() - since);
      const s = left > 0 ? await pg.ev(`(${READY_WAIT})(${Math.min(10000, left)})`) : await pg.ev(`window.__engine.readyState()`);
      if (s && s.ready) return s;
      if (Date.now() - since >= readyTimeout) {
        const still = (s && s.waiting && s.waiting.length ? s.waiting.join("; ") : `${(s && s.settled) || 0} of ${(s && s.need) || 30} quiet frames drawn`);
        states[file] = { ...(s || {}), waited_s: Math.round((Date.now() - since) / 100) / 10 };
        const msg = `asset-shoot: ${file}: not ready to shoot after ${Math.round(readyTimeout / 1000)} s (still: ${still}); no picture taken`;
        throw Object.assign(new Error(msg), { exit: NOT_READY_EXIT, plain: msg });
      }
    }
  };
  // The same view staged on a page: the view param and the shot's params in one call; then, with the ready signal,
  // the engine's own word that the picture is final; without it settle, the shader wait and frames drawn.
  const stage = async (pg, view, params, file) => {
    const t0 = Date.now();
    await pg.setParams({ ...(viewParam ? { [viewParam]: Number(view) } : {}), ...params });
    if (pg.ready) {
      await hideOverlay(pg);
      const s = await waitReady(pg, file, t0);
      if (Date.now() - t0 > 5000) console.error(`asset-shoot: ${file}: ready after ${Math.round((Date.now() - t0) / 1000)} s`);
      return { t0, s };
    }
    await sleep(settle);
    // Shaders still building (a slot rebuild the params asked for): wait until the engine has been idle for 20 frames.
    const tb = Date.now();
    let idle = 0;
    while (Date.now() - tb < busyTimeout) {
      const busy = await pg.ev(`(window.__engine && typeof window.__engine.pipelinesBusy === 'function') ? window.__engine.pipelinesBusy() : null`);
      if (busy === null) break;
      idle = busy ? 0 : idle + 1;
      if (idle >= 20) break;
      await pg.frames(1);
    }
    if (idle < 20 && Date.now() - tb >= busyTimeout) console.error(`asset-shoot: shaders still building after ${busyTimeout / 1000} s; shooting anyway`);
    else if (Date.now() - tb > 2000) console.error(`asset-shoot: waited ${Math.round((Date.now() - tb) / 1000)} s for shaders`);
    await hideOverlay(pg);
    await pg.frames(nFrames);
    return null;
  };
  // A picture the engine vouches for (a build with the ready signal): ready before it is taken and still ready after,
  // with no frame between that restarted the count; else wait again and take it again, inside the same ceiling.
  const vouched = async (pg, file, staged, sent, take) => {
    let s = staged.s;
    for (;;) {
      rightTier(file, s);
      const buf = await take();
      const after = await pg.ev(`window.__engine.readyState()`);
      if (after && after.ready && after.settled - s.settled === after.frame - s.frame) {
        states[file] = { ...after, ...rightTier(file, after), waited_s: Math.round((Date.now() - staged.t0) / 100) / 10, params: sent };
        return buf;
      }
      console.error(`asset-shoot: ${file}: the picture changed while it was taken (${(after && after.waiting || []).join("; ") || "the count restarted"}); waiting again`);
      s = await waitReady(pg, file, staged.t0);
    }
  };
  const notReady = (e) => e && e.exit === NOT_READY_EXIT;
  // The tier the engine says a frame is drawn at, beside the one asked for (shoot-tier.mjs). Another tier than asked:
  // nothing is taken (exit 9). A build that says none: unknown, said once, never taken for the tier asked for.
  let tierUnknownSaid = false;
  const rightTier = (what, readyState) => {
    const rec = tierRecord(tier, readyState);
    const why = tierProblem(rec);
    if (why) {
      const msg = `asset-shoot: ${what}: ${why}; ${what.endsWith(".png") ? "no picture taken" : "not written"}`;
      throw Object.assign(new Error(msg), { exit: TIER_EXIT, plain: msg });
    }
    if (rec.tier === null && !tierUnknownSaid) {
      tierUnknownSaid = true;
      console.error(`asset-shoot: this build doesn't say which tier it draws (no readyState().notes.tier): the tier is recorded as unknown, not as the ${tier} tier asked for`);
    }
    return rec;
  };
  const wrongTier = (e) => e && e.exit === TIER_EXIT;
  // The engine's own off-screen read-back of the frame it draws (capture.frame), at the full canvas size.
  const engineShot = async (pg) => {
    const r = await pg.ev(`(async () => { try { const x = await window.evani.live.call('capture.frame', { width: ${W}, hide_overlay: true }); return { png: x.png_base64 }; } catch (e) { return { error: String((e && e.message) || e) }; } })()`);
    if (r.error) throw new Error("capture.frame: " + r.error);
    return Buffer.from(r.png, "base64");
  };
  step = "starting the page";
  const page = await openPage(url, REFUSED_HOOK + (statsFile ? STATS_HOOK + EYE_HOOK : "") + (measureFile ? MEASURE_HOOK : ""));
  // The player camera's eye for the picture just taken (a build without the report writes none).
  const saveEye = async (file) => {
    if (!statsFile) return;
    const line = await page.ev(`window.__fieldEye || null`);
    if (line) writeFileSync(join(out, file.replace(/\.png$/i, "") + ".eye.json"), JSON.stringify(JSON.parse(line), null, 1) + "\n");
  };
  const { ev, setParam } = page;
  let offPage = null; // the --offscreen-dist page, opened the first time it is needed
  // The render app's own plain reason for an asset it can't draw (field-refused.mjs): said and stopped on (exit 8).
  let refused = reasonOfLine(await ev(`window.__fieldRefused || null`));
  if (statsFile && !refused) {
    await setParam("kit.proc_field.stats", 1);
    let line = null;
    for (let i = 0; i < 60 && !line; i++) { line = await ev(`window.__fieldStats || null`); if (!line) await sleep(500); }
    if (!line) throw new Error("no evani-field-stats line in 30 s (--stats needs the commons-render app)");
    // The count is of the tier the page draws: said beside it, and a count at another tier than asked is not written.
    const counted = rightTier("the stats", await ev(`typeof window.__engine.readyState === 'function' ? window.__engine.readyState() : null`));
    writeFileSync(statsFile, JSON.stringify({ ...JSON.parse(line), ...counted }, null, 1) + "\n");
    console.error("stats", statsFile);
    refused = reasonOfStats(JSON.parse(line));
  }
  if (refused) {
    console.error(refusedMessage(refused));
    try { writeFileSync(join(out, "refused.json"), JSON.stringify({ refused }, null, 1) + "\n"); } catch { /* the line above says it */ }
    throw Object.assign(new Error(refusedMessage(refused)), { exit: REFUSED_EXIT });
  }
  if (measureFile) {
    await setParam("kit.proc_field.measure", 1);
    let line = null;
    for (let i = 0; i < 120 && !line; i++) { line = await ev(`window.__fieldMeasure || null`); if (!line) await sleep(500); }
    if (!line) throw new Error("no evani-field-measure line in 60 s (--measure needs the commons-render app and a kit.proc_field.test_scene)");
    writeFileSync(measureFile, JSON.stringify(JSON.parse(line), null, 1) + "\n");
    console.error("measure", measureFile);
  }
  const want = { width: W, height: H };
  for (const { view, file, params = {} } of shots) {
    // The server's asset-mask shot hides the asset (subject_off 1), so its picture is rightly one flat colour:
    // size and not-black are still checked, the flat-colour verdicts are waived for it alone.
    const flatOk = Number(params["kit.proc_field.subject_off"]) === 1;
    // Every param in force for this shot (shot-state.json; asset-pair-check.mjs staging reads them).
    const sent = { ...extra, ...(viewParam ? { [viewParam]: Number(view) } : {}), ...params };
    step = `shooting ${file}`;
    // 1. The browser's screenshot of the window.
    let primary;
    try {
      const staged = await stage(page, view, params, file);
      const take = async () => Buffer.from((await page.send("Page.captureScreenshot", { format: "png" })).data, "base64");
      if (!staged) rightTier(file, null);
      const buf = staged ? await vouched(page, file, staged, sent, take) : await take();
      const u = forcePrimaryFail ? { ok: false, why: "forced to fail (--force-primary-fail)" } : usable(buf, want, { allowFlat: flatOk });
      primary = u.ok ? { buf } : { why: u.why };
    } catch (e) {
      if (notReady(e) || wrongTier(e)) throw e;
      primary = { why: String((e && e.message) || e).slice(0, 300) };
    }
    if (primary.buf) {
      writeFileSync(join(out, file), primary.buf);
      taken++;
      paths[file] = { path: "browser" };
      console.error("shot", join(out, file));
      await saveEye(file);
      continue;
    }
    // 2. The engine draws the same view and reads its own frame back.
    console.error(`asset-shoot: the browser picture for ${file} is unusable (${primary.why}); taking it off-screen through the engine`);
    let backup;
    try {
      let pg = page;
      if (!page.live) {
        if (!offDist) throw new Error("this build has no `live` module, and no --offscreen-dist (the same app and features plus `live`, or <dist>-offscreen) was given");
        if (!offPage) {
          offPage = await openPage(url + "offscreen/", "");
          if (!offPage.live) throw new Error(`--offscreen-dist ${offDist} has no \`live\` module (window.evani.live)`);
        }
        pg = offPage;
      }
      // Staged again on the backup page; on the same page, the engine's word again before its own read-back.
      const staged = pg !== page ? await stage(pg, view, params, file) : pg.ready ? { t0: Date.now(), s: await waitReady(pg, file, Date.now()) } : null;
      const buf = staged ? await vouched(pg, file, staged, sent, () => engineShot(pg)) : await engineShot(pg);
      const u = forceOffscreenFail ? { ok: false, why: "forced to fail (--force-offscreen-fail)" } : usable(buf, want, { allowFlat: flatOk });
      backup = u.ok ? { buf } : { why: u.why };
    } catch (e) {
      if (notReady(e) || wrongTier(e)) throw e;
      backup = { why: String((e && e.message) || e).slice(0, 300) };
    }
    if (backup.buf) {
      writeFileSync(join(out, file), backup.buf);
      taken++;
      paths[file] = { path: "offscreen", primary_problem: primary.why };
      console.error("shot (offscreen)", join(out, file));
      await saveEye(file);
    } else {
      failed++;
      const why = `browser: ${primary.why}; offscreen: ${backup.why}`;
      paths[file] = { path: "failed", why };
      console.error(`asset-shoot: no usable picture for ${file}: ${why}`);
    }
  }
  if (failed) code = 4;
  else if (taken < shots.length) {
    console.error(noPicture("the shots ended before every picture was taken"));
    code = NO_PICTURE_EXIT;
  }
} catch (e) {
  if (e && e.exit === REFUSED_EXIT) code = REFUSED_EXIT;
  else if (e && e.noPicture) {
    console.error(noPicture(e.message));
    code = NO_PICTURE_EXIT;
  }
  else if (notReady(e)) {
    // Never a half-drawn picture: none taken, the plain reason said.
    console.error(e.plain);
    code = NOT_READY_EXIT;
  } else if (wrongTier(e)) {
    // Never a picture or a count of another tier than the one asked for.
    console.error(e.plain);
    code = TIER_EXIT;
  } else {
    console.error(String((e && e.stack) || e));
    code = 1;
  }
} finally {
  finished = true;
  clearTimeout(limit);
  if (Object.keys(paths).length) { try { writeFileSync(pathsFile, JSON.stringify(paths, null, 1) + "\n"); } catch (e) { console.error("capture-paths.json: " + e.message); } }
  if (Object.keys(states).length) { try { writeFileSync(stateFile, JSON.stringify(states, null, 1) + "\n"); } catch (e) { console.error("shot-state.json: " + e.message); } }
  await stop();
  srv.close();
  process.exit(code);
}
