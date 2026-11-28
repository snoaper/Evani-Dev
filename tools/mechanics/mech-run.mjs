// The automatic run of one starter mechanic in the 3D viewport
// (docs/MECHANICS.md): the mechanics zone built for the web with that one
// starter, opened in a headless, muted Chrome on the graphics card, playing the
// starter's own script (`kit.mechanics.autoplay` 1) while frames are saved,
// then the run's numbers held to the catalogue's marks. It plays the script
// more than once and the numbers must come out the same to the letter.
//
//   node tools/mechanics/mech-run.mjs --mechanic <id>
//        [--out <folder>]        (default .evani/shots/mechanics/<id>)
//        [--dist <folder>]       (default .evani/tmp/mechanics/dist/<id>; built there unless --no-build)
//        [--no-build]            (use the dist as it is)
//        [--runs 2] [--size 1280x800] [--every-s 2] [--timeout-s 300]
//
// Writes into --out: `run<r>-<nn>-t<seconds>.png` (the start, one every
// --every-s seconds of the script, the end), `telemetry-run<r>.json` and
// `run.json` (the marks, each run's numbers, whether they were the same,
// what failed). Exit 0: every run met the marks and they were the same;
// 1: a mark missed or the runs differ; 2: usage; 3: no run (build, browser
// or page).
//
// The server listens on its own free 127.0.0.1 port (never a fixed one) and
// is closed at the end; the browser is closed by its own PID. Only synthetic
// input: the script plays inside the game, the real mouse and keyboard are
// never used.
import { createServer } from "node:http";
import { spawnSync } from "node:child_process";
import { readFileSync, existsSync, mkdirSync, writeFileSync } from "node:fs";
import { join, extname, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { startChrome, STUBS, sleep } from "../bench-runner/chrome.mjs";
import { marksProblems, sameRun, entryOf, crateFeatures } from "./mech-check.mjs";

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");
const APP = join(ROOT, "examples", "mechanics", "apps", "mechanics-zone");
const arg = (k, d) => {
  const i = process.argv.indexOf("--" + k);
  return i > 0 && process.argv[i + 1] !== undefined && !process.argv[i + 1].startsWith("--") ? process.argv[i + 1] : d;
};
const flag = (k) => process.argv.includes("--" + k);
const id = arg("mechanic");
if (!id) {
  console.error("usage: node tools/mechanics/mech-run.mjs --mechanic <id> [--out <folder>] [--dist <folder>] [--no-build] [--runs 2] [--size 1280x800] [--every-s 2]");
  process.exit(2);
}
const catalogue = JSON.parse(readFileSync(join(ROOT, "catalog", "mechanics", "mechanics.json"), "utf8"));
const features = crateFeatures(readFileSync(join(ROOT, "crates", "evani-mechanics", "Cargo.toml"), "utf8"));
const found = entryOf(catalogue, id, features);
if (found.error) {
  console.error("mech-run: " + found.error);
  process.exit(2);
}
const marks = found.entry.run;
const out = resolve(arg("out", join(ROOT, ".evani", "shots", "mechanics", id)));
const dist = resolve(arg("dist", join(ROOT, ".evani", "tmp", "mechanics", "dist", id)));
const runs = Math.max(2, Number(arg("runs", "2")));
const [W, H] = arg("size", "1280x800").split("x").map(Number);
const everyS = Math.max(0.5, Number(arg("every-s", "2")));
const limitS = Number(arg("timeout-s", "300"));
mkdirSync(out, { recursive: true });

if (!flag("no-build")) {
  console.error(`mech-run: building the mechanics zone with \`${id}\` for the web`);
  const r = spawnSync("trunk", ["build", "--release", "--features", `evani-mechanics/${id}`, "--public-url", "./", "--dist", dist], { cwd: APP, stdio: ["ignore", "inherit", "inherit"], windowsHide: true, shell: process.platform === "win32" });
  if (r.status !== 0) {
    console.error(`mech-run: the web build failed (trunk exit ${r.status})`);
    process.exit(3);
  }
}
if (!existsSync(join(dist, "index.html"))) {
  console.error(`mech-run: no build at ${dist} (run without --no-build)`);
  process.exit(3);
}

const MIME = { ".html": "text/html", ".js": "text/javascript", ".wasm": "application/wasm", ".css": "text/css", ".png": "image/png", ".json": "application/json" };
const srv = createServer((q, r) => {
  let p = decodeURIComponent(q.url.split("?")[0]);
  if (p.endsWith("/")) p += "index.html";
  const f = join(dist, p);
  if (!f.startsWith(dist) || !existsSync(f)) { r.writeHead(404); r.end(); return; }
  r.writeHead(200, { "content-type": MIME[extname(f)] || "application/octet-stream" });
  r.end(readFileSync(f));
});
await new Promise((ok) => srv.listen(0, "127.0.0.1", ok));
const url = `http://127.0.0.1:${srv.address().port}/`;

let chrome;
try {
  chrome = await startChrome({ width: W, height: H, flags: ["--enable-gpu"], prefix: "evani-mechrun-" });
} catch (e) {
  console.error("mech-run: the browser didn't start: " + String((e && e.message) || e).slice(0, 300));
  srv.close();
  process.exit(3);
}
const { cdp, stop } = chrome;
let ended = false;
const end = async (code) => {
  if (ended) return;
  ended = true;
  clearTimeout(limit);
  await stop().catch(() => {});
  await new Promise((ok) => srv.close(ok));
  process.exit(code);
};
const limit = setTimeout(() => { console.error(`mech-run: time limit of ${limitS} s reached; stopping`); end(3); }, limitS * 1000);

const summary = { tool: "tools/mechanics/mech-run.mjs", mechanic: id, name: found.entry.name, marks, size: `${W}x${H}`, browser: chrome.version, gpu: null, runs: [], frames: [], page_errors: [], same_every_time: false, problems: [], pass: false };
// What went wrong on the page, if anything (an exception, a console error).
const pageErrors = [];
cdp.on((m) => {
  if (m.method === "Runtime.exceptionThrown") pageErrors.push(String(m.params?.exceptionDetails?.exception?.description || m.params?.exceptionDetails?.text || "exception").slice(0, 300));
  if (m.method === "Runtime.consoleAPICalled" && m.params?.type === "error") pageErrors.push(String((m.params.args || []).map((a) => a.value ?? a.description ?? "").join(" ")).slice(0, 300));
});

try {
  const texts = [];
  for (let r = 1; r <= runs; r++) {
    const { targetId } = await cdp.send("Target.createTarget", { url: "about:blank" });
    const { sessionId: s } = await cdp.send("Target.attachToTarget", { targetId, flatten: true });
    const send = (m, p) => cdp.send(m, p, s, 120000);
    await send("Page.enable");
    await send("Runtime.enable");
    await send("Emulation.setDeviceMetricsOverride", { width: W, height: H, deviceScaleFactor: 1, mobile: false });
    await send("Page.addScriptToEvaluateOnNewDocument", { source: STUBS });
    const ev = async (expr) => {
      const x = await send("Runtime.evaluate", { expression: expr, awaitPromise: true, returnByValue: true });
      if (x.exceptionDetails) throw new Error(expr.slice(0, 80) + ": " + JSON.stringify(x.exceptionDetails).slice(0, 300));
      return x.result.value;
    };
    const shot = async (n, t) => {
      const file = `run${r}-${String(n).padStart(2, "0")}-t${String(Math.round(t)).padStart(2, "0")}.png`;
      writeFileSync(join(out, file), Buffer.from((await send("Page.captureScreenshot", { format: "png" })).data, "base64"));
      summary.frames.push(file);
      return file;
    };
    await send("Page.navigate", { url });
    const t0 = Date.now();
    let up = false;
    while (!up && Date.now() - t0 < 90000) { up = await ev("!!(window.__engine && window.__engine.paramSet)"); if (!up) await sleep(250); }
    if (!up) throw new Error("the page never started (no window.__engine.paramSet in 90 s)");
    if (r === 1) summary.gpu = await ev("(async () => { try { const a = await navigator.gpu.requestAdapter(); const i = a && a.info ? a.info : {}; return { vendor: i.vendor || '', architecture: i.architecture || '', description: i.description || '', fallback: !!(a && (a.isFallbackAdapter || i.isFallbackAdapter)) }; } catch (e) { return { error: String(e) }; } })()");
    // The first frames drawn, the debug overlay out of the pictures.
    await ev("new Promise(r => { let k = 0; const f = () => { if (++k >= 30) r(k); else requestAnimationFrame(f); }; requestAnimationFrame(f); })");
    await ev("(() => { const o = document.getElementById('evani-overlay'); if (o) o.style.visibility = 'hidden'; return true; })()");
    let n = 0;
    await shot(n++, 0);
    if (!(await ev("window.__engine.paramSet('kit.mechanics.autoplay', 1)"))) throw new Error("kit.mechanics.autoplay was not set");
    let next = everyS;
    let text = "";
    let run = null;
    const tRun = Date.now();
    for (;;) {
      text = (await ev("typeof window.__mechanics === 'string' ? window.__mechanics : ''")) || "";
      run = null;
      try { run = text ? JSON.parse(text) : null; } catch { run = null; }
      if (run && run.autoplay) {
        const t = run.ticks / 60;
        if (run.done) { await shot(n++, t); break; }
        if (t >= next) { await shot(n++, t); next = (Math.floor(t / everyS) + 1) * everyS; }
      }
      if (Date.now() - tRun > 120000) throw new Error(`the script did not end in 120 s (run ${r}; last numbers: ${text.slice(0, 200)})`);
      await sleep(60);
    }
    texts.push(text);
    writeFileSync(join(out, `telemetry-run${r}.json`), text + "\n");
    summary.runs.push(run);
    for (const p of marksProblems(id, marks, run)) summary.problems.push(`run ${r}: ${p}`);
    console.error(`mech-run: ${id} run ${r}: moved ${Number(run.moved_m).toFixed(1)} m, ${run.boxes_knocked} of ${run.boxes} boxes knocked over, ${run.boxes_moved} moved, stood on a box: ${run.landed_on_box}, ${run.ticks} steps, checksum ${run.checksum}`);
    await cdp.send("Target.closeTarget", { targetId });
  }
  summary.same_every_time = texts.every((t) => sameRun(t, texts[0]));
  if (!summary.same_every_time) summary.problems.push("the runs did not give the same numbers: " + texts.map((t) => { try { return JSON.parse(t).checksum; } catch { return "?"; } }).join(" / "));
  summary.page_errors = pageErrors.slice(0, 20);
  if (pageErrors.length) summary.problems.push(`the page logged ${pageErrors.length} error(s): ${pageErrors[0]}`);
  if (summary.gpu && summary.gpu.fallback) summary.problems.push("the browser drew with a software adapter, not the graphics card");
  summary.pass = summary.problems.length === 0;
  writeFileSync(join(out, "run.json"), JSON.stringify(summary, null, 1) + "\n");
  console.log(`mech-run: ${id}: ${summary.pass ? "PASS" : "FAIL"} (${runs} runs, ${summary.same_every_time ? "the same numbers every time" : "the numbers differ"}; ${summary.frames.length} frames in ${out})`);
  for (const p of summary.problems) console.log("  - " + p);
  await end(summary.pass ? 0 : 1);
} catch (e) {
  summary.problems.push(String((e && e.message) || e).slice(0, 400));
  summary.page_errors = pageErrors.slice(0, 20);
  writeFileSync(join(out, "run.json"), JSON.stringify(summary, null, 1) + "\n");
  console.error("mech-run: no run: " + summary.problems[summary.problems.length - 1]);
  await end(3);
}
