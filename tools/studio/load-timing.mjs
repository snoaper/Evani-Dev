// Load in Evani.dev, measured (load-anywhere and load-open, 2026-11-18; the owner: "a block should load up within 30 seconds but more like 15 seconds and
// the evani loader should come up within 1 second"). Serves a built Evani Library folder (`cargo xtask library build --out <dir>`) on its
// own 127.0.0.1 port (never 8096, the owner's Evani.dev tab), opens its page at the start address in a hidden, muted Chrome on the graphics
// card, and records, from the navigation: when the Evani loading screen is on screen, when the named item is open, and when the loading
// screen has gone; with pictures at those moments. Nothing is built or changed.
//
//   node tools/studio/load-timing.mjs --dir <library folder> (--open <material id> | --asset <asset key>) [--loader <evani-loader.js>]
//        [--port 8181] [--shots <folder>] [--runs 2] [--timeout 60000]
//
// --loader serves that evani-loader.js beside the page and makes it the page's first script (what a game page carries; the standard-loader
// job puts it into the viewer's page itself). Without it the page is measured as built. The first run is cold (an empty browser cache);
// later runs reuse it, as Evani.App's own page would. Prints one JSON line per run and a summary.
import http from "node:http";
import fs from "node:fs";
import path from "node:path";
import { spawn } from "node:child_process";
import { fileURLToPath } from "node:url";
import { CHROME_PATH, killTree } from "./commons-tab-test/browser.mjs";
import { CdpSocket } from "../live-check/cdp-socket.mjs";

const HERE = path.dirname(fileURLToPath(import.meta.url));
const PROJECT = path.resolve(HERE, "..", "..");
const argv = process.argv.slice(2), opt = (k, d) => { const i = argv.indexOf(k); return i >= 0 && argv[i + 1] ? argv[i + 1] : d; };
const DIR = opt("--dir") && path.resolve(opt("--dir"));
const OPEN = opt("--open"), ASSET = opt("--asset"), LOADER = opt("--loader") && path.resolve(opt("--loader"));
const PORT = +opt("--port", "8181"), RUNS = +opt("--runs", "2"), TIMEOUT = +opt("--timeout", "60000");
const SHOTS = path.resolve(opt("--shots", path.join(PROJECT, ".evani", "shots", "load-timing")));
if (!DIR || !fs.existsSync(path.join(DIR, "index.html")) || !(OPEN || ASSET)) { console.error("usage: --dir <library folder with index.html> (--open <material id> | --asset <asset key>) [--loader <file>]"); process.exit(2); }
if (PORT === 8096) { console.error("8096 is the owner's Evani.dev tab port: pick another"); process.exit(2); }
fs.mkdirSync(SHOTS, { recursive: true });
const PROFILE = path.join(PROJECT, ".evani", "tmp", "load-timing", "chrome-profile");
fs.mkdirSync(PROFILE, { recursive: true });

const MIME = { ".html": "text/html", ".js": "text/javascript", ".wasm": "application/wasm", ".json": "application/json", ".css": "text/css", ".png": "image/png", ".jpg": "image/jpeg", ".glb": "model/gltf-binary", ".ktx2": "image/ktx2", ".txt": "text/plain" };
const server = http.createServer((req, res) => {
  let p = decodeURIComponent(new URL(req.url, "http://x").pathname); // the query is the page's, never the server's (as Evani.App's serveLibrary)
  if (p === "/") p = "/index.html";
  if (LOADER && p === "/evani-loader.js") { res.writeHead(200, { "content-type": MIME[".js"] }); return res.end(fs.readFileSync(LOADER)); }
  const f = path.join(DIR, ...p.split("/").filter(Boolean));
  if (!f.startsWith(DIR) || !fs.existsSync(f) || fs.statSync(f).isDirectory()) { res.writeHead(404); return res.end(); }
  let body = fs.readFileSync(f);
  if (p === "/index.html" && LOADER) body = Buffer.from(String(body).replace(/<head>/i, '<head>\n  <script src="evani-loader.js"></script>'));
  res.writeHead(200, { "content-type": MIME[path.extname(f).toLowerCase()] || "application/octet-stream" });
  res.end(body);
});
await new Promise((r, j) => { server.once("error", j); server.listen(PORT, "127.0.0.1", r); });

// Hidden, muted, on the graphics card with WebGPU (SAFE-17); its own full-path profile; stopped by its PID.
const chrome = spawn(CHROME_PATH, ["--headless=new", "--mute-audio", "--enable-gpu", "--enable-unsafe-webgpu", "--remote-debugging-port=0", `--user-data-dir=${PROFILE}`, "--no-first-run", "--no-default-browser-check", "--disable-extensions", "--window-size=1280,800", "about:blank"], { stdio: ["ignore", "ignore", "pipe"], windowsHide: true });
const stop = () => { try { killTree(chrome.pid); } catch (e) { /* gone */ } };
process.on("exit", stop);
const wsUrl = await new Promise((r, j) => { let buf = ""; const t = setTimeout(() => j(new Error("Chrome didn't start")), 30000); chrome.stderr.on("data", d => { buf += d; const m = /DevTools listening on (ws:\S+)/.exec(buf); if (m) { clearTimeout(t); r(m[1]); } }); });
const ws = new CdpSocket(wsUrl);
await new Promise(r => ws.addEventListener("open", r, { once: true }));
let seq = 0; const pending = new Map();
ws.addEventListener("message", m => { const d = JSON.parse(m.data); if (d.id && pending.has(d.id)) { const p = pending.get(d.id); pending.delete(d.id); d.error ? p.j(new Error(d.error.message)) : p.r(d.result); } });
const cdp = (method, params = {}, sessionId) => new Promise((r, j) => { const id = ++seq; pending.set(id, { r, j }); ws.send(JSON.stringify({ id, method, params, ...(sessionId ? { sessionId } : {}) })); });
const { targetId } = await cdp("Target.createTarget", { url: "about:blank" });
const { sessionId } = await cdp("Target.attachToTarget", { targetId, flatten: true });
const S = (m, p) => cdp(m, p, sessionId);
await S("Page.enable"); await S("Runtime.enable");
await S("Emulation.setDeviceMetricsOverride", { width: 1280, height: 800, deviceScaleFactor: 1, mobile: false });
const ev = async expr => { try { const r = await S("Runtime.evaluate", { expression: expr, returnByValue: true }); return r.result && r.result.value; } catch (e) { return null; } };
const shot = async name => { const { data } = await S("Page.captureScreenshot", { format: "png" }); const f = path.join(SHOTS, name + ".png"); fs.writeFileSync(f, Buffer.from(data, "base64")); return f; };
const pause = ms => new Promise(r => setTimeout(r, ms));

// A material is open when the view's label names it and the viewer says it stayed on screen (load-open, 2026-11-18: the row could
// open for a frame and close again, so the viewer's word alone was not enough).
const NAME = OPEN ? (JSON.parse(fs.readFileSync(path.join(PROJECT, "catalog", "materials", "materials.json"), "utf8")).rows.find(r => r.id === OPEN) || {}).name || OPEN : null;
const PROBE = `(() => { const L = document.getElementById("evani-loader"); const cs = L && getComputedStyle(L);
  const loader = !!L && cs.display !== "none" && cs.visibility !== "hidden" && +cs.opacity > 0.05;
  const open = ${OPEN ? `window.__evaniStartOpened === ${JSON.stringify(OPEN)} && ((document.getElementById("mv-hud") || {}).innerText || "").includes(${JSON.stringify(NAME)})` : `window.__evaniStartOpened === ${JSON.stringify(ASSET)} && document.body.classList.contains("studio-on")`};
  return { loader, open, gpu: !!navigator.gpu }; })()`;
const url = `http://127.0.0.1:${PORT}/index.html?${OPEN ? "open=" + encodeURIComponent(OPEN) : "asset=" + encodeURIComponent(ASSET)}`;
const runs = [];
for (let i = 1; i <= RUNS; i++) {
  if (i === 1) await S("Network.clearBrowserCache").catch(() => {});
  await S("Page.navigate", { url: "about:blank" }); await pause(300);
  const t0 = Date.now(); await S("Page.navigate", { url });
  const R = { run: i, cache: i === 1 ? "cold" : "warm", url, loader_ms: null, open_ms: null, loader_gone_ms: null, gpu: null };
  let shotLoader = false;
  while (Date.now() - t0 < TIMEOUT) {
    const p = await ev(PROBE); const t = Date.now() - t0;
    if (p) {
      R.gpu = p.gpu;
      if (p.loader && R.loader_ms == null) { R.loader_ms = t; if (!shotLoader) { shotLoader = true; R.shot_loader = await shot(`run${i}-loader`); } }
      if (p.open && R.open_ms == null) R.open_ms = t;
      if (R.loader_ms != null && !p.loader && R.loader_gone_ms == null) R.loader_gone_ms = t;
      if (R.open_ms != null && (!LOADER || R.loader_gone_ms != null)) break;
    }
    await pause(50);
  }
  // The browser's own first paint (the loading screen is the page's first content): exact, whereas the probe above only sees the
  // page when its main thread is free.
  R.first_paint_ms = await ev(`(() => { const e = performance.getEntriesByName("first-contentful-paint")[0]; return e ? Math.round(e.startTime) : null; })()`);
  await pause(1200); R.shot_item = await shot(`run${i}-item`);
  // Where the page stands at the end (to tell a slow start from an address that wasn't taken).
  R.final = await ev(`(() => ({ body: document.body.className, search: location.search, row: (document.querySelector(${JSON.stringify(OPEN ? `[data-cat-open=${JSON.stringify(OPEN)}]` : "[data-act=lib-open]")}) || {}).className || null, loader: !!document.getElementById("evani-loader"), frames: window.__evaniFrames || null }))()`);
  runs.push(R); console.log(JSON.stringify(R));
}
const painted = r => r.first_paint_ms ?? r.loader_ms;
const ok = runs.every(r => r.open_ms != null && (!LOADER || (painted(r) != null && painted(r) <= 1000)) && r.open_ms <= 30000);
console.log(`summary: ${runs.map(r => `${r.cache}: first paint ${r.first_paint_ms ?? "-"} ms, loader seen ${r.loader_ms ?? "-"} ms, item open ${r.open_ms ?? "never"} ms, loader gone ${r.loader_gone_ms ?? "-"} ms`).join("; ")} -> ${ok ? "within the targets (loader <= 1 s, item <= 30 s)" : "MISSES a target"}`);
ws.close(); stop(); server.close();
process.exitCode = ok ? 0 : 1;
