// Load in Evani.dev's start address on a BUILT Evani Library (load-open, 2026-11-18): the page opens the item its address names and
// keeps it on screen. Serves the library folder (`cargo xtask library build --out <dir>`) on its own 127.0.0.1 port (never 8096, the
// owner's Evani.dev tab), opens it in a hidden, muted Chrome on the graphics card, and checks what the VIEW shows, not only the viewer's
// own word: a material's name in the view's label (#mv-hud), a library asset's name on its page; an unknown name gives one plain line
// and no hang; a second load while the first is still starting opens the second.
//
//   node tools/studio/load-open-test.mjs --dir <library folder> [--port 8190] [--timeout 90000]
//
// Before the fix (library 9d7c540fdfa5, engine 77d4ab28) the first case failed: Soil, dark loam opened for a frame, the studio leaving its
// first screen closed it again (studio_bridge.rs), and the view went on showing the art style's own materials.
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
const PORT = +opt("--port", "8190"), TIMEOUT = +opt("--timeout", "90000");
if (!DIR || !fs.existsSync(path.join(DIR, "index.html"))) { console.error("usage: --dir <library folder with index.html> [--port 8190]"); process.exit(2); }
if (PORT === 8096) { console.error("8096 is the owner's Evani.dev tab port: pick another"); process.exit(2); }
const rows = JSON.parse(fs.readFileSync(path.join(PROJECT, "catalog", "materials", "materials.json"), "utf8")).rows;
const nameOf = id => (rows.find(r => r.id === id) || {}).name;

const MIME = { ".html": "text/html", ".js": "text/javascript", ".wasm": "application/wasm", ".json": "application/json", ".css": "text/css", ".png": "image/png", ".glb": "model/gltf-binary", ".ktx2": "image/ktx2" };
const server = http.createServer((req, res) => {
  let p = decodeURIComponent(new URL(req.url, "http://x").pathname); // the query is the page's (as Evani.App's serveLibrary)
  if (p === "/") p = "/index.html";
  const f = path.join(DIR, ...p.split("/").filter(Boolean));
  if (!f.startsWith(DIR) || !fs.existsSync(f) || fs.statSync(f).isDirectory()) { res.writeHead(404); return res.end(); }
  res.writeHead(200, { "content-type": MIME[path.extname(f).toLowerCase()] || "application/octet-stream" });
  res.end(fs.readFileSync(f));
});
await new Promise((r, j) => { server.once("error", j); server.listen(PORT, "127.0.0.1", r); });

const PROFILE = path.join(PROJECT, ".evani", "tmp", "load-open-test", "chrome-profile-" + process.pid);
fs.mkdirSync(PROFILE, { recursive: true });
// Hidden, muted, on the graphics card with WebGPU; its own full-path profile; stopped by its PID.
const chrome = spawn(CHROME_PATH, ["--headless=new", "--mute-audio", "--enable-gpu", "--enable-unsafe-webgpu", "--remote-debugging-port=0", `--user-data-dir=${PROFILE}`, "--no-first-run", "--no-default-browser-check", "--disable-extensions", "--window-size=1280,800", "about:blank"], { stdio: ["ignore", "ignore", "pipe"], windowsHide: true });
const stop = () => { try { killTree(chrome.pid); } catch { /* gone */ } };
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
const ev = async expr => { try { const r = await S("Runtime.evaluate", { expression: expr, returnByValue: true }); return r.result && r.result.value; } catch { return null; } };
const pause = ms => new Promise(r => setTimeout(r, ms));
const go = q => S("Page.navigate", { url: `http://127.0.0.1:${PORT}/index.html?${q}` });

// What the page shows now.
const STATE = `(() => { const hud = (document.getElementById("mv-hud") || {}).innerText || "";
  const miss = document.getElementById("mv-start-missing");
  return { hud, body: document.body.className, text: document.body.innerText.slice(0, 4000), opened: window.__evaniStartOpened ?? null,
           missing: window.__evaniStartMissing ?? null, line: miss ? miss.textContent : null }; })()`;
async function until(test, ms = TIMEOUT) {
  const t0 = Date.now(); let s = null;
  while (Date.now() - t0 < ms) { s = await ev(STATE); if (s && test(s)) return { ok: true, ms: Date.now() - t0, s }; await pause(250); }
  return { ok: false, ms: Date.now() - t0, s };
}
// Shown = the view's label names it and it is still named a moment later (not a frame and gone).
async function shownMaterial(id) {
  const name = nameOf(id);
  const first = await until(s => s.hud.includes(name) && s.opened === id);
  if (!first.ok) return { ...first, why: `the view's label never named ${name} (label: ${JSON.stringify(first.s && first.s.hud)})` };
  await pause(3000);
  const still = await ev(STATE);
  return still && still.hud.includes(name) ? first : { ok: false, ms: first.ms, why: `${name} was shown, then closed again (label: ${JSON.stringify(still && still.hud)})` };
}
async function shownAsset(key, name) {
  const r = await until(s => s.opened === key && s.body.includes("studio-on") && s.text.includes(name));
  return r.ok ? r : { ...r, why: `the page never showed ${name} (opened: ${r.s && r.s.opened})` };
}

const results = [];
const check = (what, r) => { results.push({ what, ok: r.ok, ms: r.ms }); console.log(`${r.ok ? "ok  " : "FAIL"} ${what}${r.ok ? ` (${(r.ms / 1000).toFixed(1)} s)` : `: ${r.why || ""}`}`); };

for (const id of ["ground.soil.loam", "metal.copper.polished", "horse.coat.bay"]) {
  await go(`open=${id}`); check(`material ${nameOf(id)} opens and stays`, await shownMaterial(id));
}
await go("asset=rocks-pebbles"); check("library asset Pebbles (a model) opens", await shownAsset("rocks-pebbles", "Pebbles"));
await go("asset=terrain-rolling-hills"); check("library scene Rolling hills opens", await shownAsset("terrain-rolling-hills", "Rolling hills"));
for (const [q, key] of [["open=ground.soil.nope", "ground.soil.nope"], ["asset=not-a-real-asset", "not-a-real-asset"]]) {
  await go(q);
  const r = await until(s => s.missing === key && /isn't in this version of the Evani library/.test(s.line || ""), 60000);
  check(`unknown ${key}: one plain line, no hang`, r.ok ? r : { ...r, why: `no plain line (missing: ${r.s && r.s.missing}, line: ${r.s && r.s.line})` });
}
// A second load while the first is still starting: the second wins.
await go("open=ground.soil.loam"); await pause(800); await go("open=metal.copper.polished");
check("a second load while the first starts opens the second", await shownMaterial("metal.copper.polished"));

const failed = results.filter(r => !r.ok);
console.log(`load-open: ${results.length - failed.length}/${results.length} passed`);
ws.close(); stop(); server.close();
process.exitCode = failed.length ? 1 : 0;
