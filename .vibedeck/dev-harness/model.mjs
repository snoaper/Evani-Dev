// Evani.Dev launcher for the Evani.Model tab (docs/EVANI_MODEL_TAB.md 4.2,
// with every rule of docs/LIVE_API.md 2.1).
//
// The tab runs:  <node> .vibedeck/dev-harness/model.mjs --port <P> --quiet [--models <folder>]
// with cwd = this folder, and waits up to 60 s for GET /live/status.
//
// Node built-ins only (the tab runs this with Electron's Node).
//
// 1. Engine root = ../.. from this file.
// 2. If target/debug/evani-live-bridge(.exe) is missing or older than the
//    bridge sources or Cargo.lock, answer /live/status (phase "building")
//    and / (a holding page) on the port while `cargo build` compiles the
//    bridge. Then free the port.
// 3. Run the bridge in model mode:
//      serve --root <root> --port <P> --game apps/model-view
//            --session .evani/live/model/session.json --models <folder> [--quiet]
//    (default port 8097, default folder .evani/model), stdio inherited, and
//    exit with its exit code. Stopping this process stops the bridge.

import { spawn } from "node:child_process";
import fs from "node:fs";
import http from "node:http";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, "..", "..");
const exe = path.join(root, "target", "debug", process.platform === "win32" ? "evani-live-bridge.exe" : "evani-live-bridge");

// ---- arguments (unknown flags are ignored) ---------------------------------------
let port = 8097;
let quiet = false;
let models = ".evani/model";
const argv = process.argv.slice(2);
for (let i = 0; i < argv.length; i++) {
  if (argv[i] === "--port" && argv[i + 1]) port = Number(argv[++i]) || 8097;
  else if (argv[i].startsWith("--port=")) port = Number(argv[i].slice(7)) || 8097;
  else if (argv[i] === "--models" && argv[i + 1] && !argv[i + 1].startsWith("--")) models = argv[++i];
  else if (argv[i].startsWith("--models=")) models = argv[i].slice(9) || models;
  else if (argv[i] === "--quiet") quiet = true;
}
const log = (msg) => { if (!quiet) console.log(`[evani-model] ${msg}`); };

// ---- is the prebuilt bridge current? ---------------------------------------------
function newestMtime(p) {
  let st;
  try { st = fs.statSync(p); } catch { return 0; }
  if (!st.isDirectory()) return st.mtimeMs;
  let newest = 0;
  for (const name of fs.readdirSync(p)) newest = Math.max(newest, newestMtime(path.join(p, name)));
  return newest;
}

function bridgeIsCurrent() {
  let built;
  try { built = fs.statSync(exe).mtimeMs; } catch { return false; }
  const sources = Math.max(
    newestMtime(path.join(root, "tools", "evani-live-bridge")),
    newestMtime(path.join(root, "crates", "evani-live")),
    newestMtime(path.join(root, "crates", "evani-core")),
    newestMtime(path.join(root, "Cargo.lock")),
  );
  return built >= sources;
}

// ---- holding server while cargo compiles the bridge ------------------------------
const holdingPage = `<!doctype html><html><head><meta charset="utf-8"><title>Evani.Model: starting</title>
<style>body{font:16px system-ui,sans-serif;background:#111;color:#ddd;display:grid;place-items:center;height:100vh;margin:0}
pre{max-width:90vw;white-space:pre-wrap;color:#f99;font-size:12px}</style></head>
<body><div><p id="m">Preparing the model viewer (first start compiles it, this can take a few minutes)...</p><pre id="e"></pre></div>
<script>
async function poll(){
  try{
    const s=await (await fetch('/live/status',{cache:'no-store'})).json();
    if(!s.launcher){location.reload();return;}
    if(s.phase==='error'){document.getElementById('m').textContent='The model viewer did not build.';document.getElementById('e').textContent=s.error||'';}
  }catch(_){}
  setTimeout(poll,1000);
}
poll();
</script></body></html>`;

function holdingStatus(phase, error) {
  return JSON.stringify({
    type: "live_hello", build: 0, url: null, phase, error, build_ms: 0,
    relay: `ws://localhost:${port}`, engine: "evani.dev", protocol: "evani-live/1",
    root, game: "model-view", engine_connected: false, tier: null,
    models: { folder: models, count: 0, latest: null },
    launcher: "building-bridge",
  });
}

function startHolding() {
  const state = { phase: "building", error: null };
  const server = http.createServer((req, res) => {
    const url = (req.url || "/").split("?")[0];
    if (url === "/live/status") {
      res.writeHead(200, { "content-type": "application/json", "cache-control": "no-store" });
      res.end(holdingStatus(state.phase, state.error));
    } else if (req.method === "GET" && url === "/") {
      res.writeHead(200, { "content-type": "text/html; charset=utf-8", "cache-control": "no-store" });
      res.end(holdingPage);
    } else {
      res.writeHead(503, { "content-type": "text/plain" });
      res.end("The model viewer is still starting.");
    }
  });
  return new Promise((resolve, reject) => {
    server.once("error", reject);
    server.listen(port, "127.0.0.1", () => resolve({ server, state }));
  });
}

function closeHolding(server) {
  return new Promise((resolve) => {
    server.close(() => resolve());
    server.closeAllConnections?.();
  });
}

// ---- child processes --------------------------------------------------------------
let child = null;
function stopChild() {
  if (child && child.exitCode === null) {
    try { child.kill(); } catch { /* already gone */ }
  }
}
for (const sig of ["SIGINT", "SIGTERM", "SIGBREAK", "SIGHUP"]) {
  try { process.on(sig, () => { stopChild(); process.exit(130); }); } catch { /* not on this OS */ }
}
process.on("exit", stopChild);

function belowNormal(pid) {
  try { os.setPriority(pid, os.constants.priority.PRIORITY_BELOW_NORMAL); } catch { /* best effort */ }
}

function buildBridge() {
  return new Promise((resolve) => {
    let tail = "";
    child = spawn("cargo", ["build", "-q", "-j", "4", "-p", "evani-live-bridge"], {
      cwd: root,
      stdio: ["ignore", "inherit", "pipe"],
      windowsHide: true,
    });
    belowNormal(child.pid);
    child.stderr.on("data", (d) => {
      if (!quiet) process.stderr.write(d);
      tail = (tail + d.toString()).slice(-4000);
    });
    child.on("error", (e) => resolve({ code: 1, tail: `cannot run cargo: ${e.message}` }));
    child.on("exit", (code) => resolve({ code: code ?? 1, tail }));
  });
}

async function main() {
  if (!bridgeIsCurrent()) {
    let holding;
    try {
      holding = await startHolding();
    } catch (e) {
      console.error(`[evani-model] port ${port} is busy (${e.code || e.message})`);
      process.exit(1);
    }
    log(`compiling the live bridge (holding page on http://127.0.0.1:${port}/)`);
    const { code, tail } = await buildBridge();
    child = null;
    if (code !== 0) {
      holding.state.phase = "error";
      holding.state.error = tail.trim() || `cargo build exited with ${code}`;
      console.error(`[evani-model] the bridge did not build:\n${holding.state.error}`);
      await new Promise((r) => setTimeout(r, 30_000));
      await closeHolding(holding.server);
      process.exit(code);
    }
    await closeHolding(holding.server);
  }

  const args = [
    "serve", "--root", root, "--port", String(port), "--game", "apps/model-view",
    "--session", ".evani/live/model/session.json", "--models", models,
  ];
  if (quiet) args.push("--quiet");
  log(`starting ${path.relative(root, exe)} ${args.join(" ")}`);
  child = spawn(exe, args, { cwd: root, stdio: "inherit", windowsHide: true });
  child.on("error", (e) => {
    console.error(`[evani-model] cannot start the bridge: ${e.message}`);
    process.exit(1);
  });
  child.on("exit", (code, signal) => process.exit(code ?? (signal ? 1 : 0)));
}

main();
