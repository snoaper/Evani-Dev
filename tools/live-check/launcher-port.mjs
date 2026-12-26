// Launcher port test (no build, no real live server; fake servers on free ports):
//   node tools/live-check/launcher-port.mjs
//
// Copies .vibedeck/dev-harness/live.mjs into a temp engine folder and runs it with
// --check-port (step 0 of the launcher, LIVE_API.md 2.1) against fake occupants:
//   1. a free port is taken as is;
//   2. the holding status names the game being started, never a fixed "sandbox";
//   3. an earlier run of this launcher (a wrong-game server of ours) is stopped by its pid;
//   4. another program on the port is never stopped, even when the record names its pid;
//   5. an Evani.Dev live server this launcher did not start (a script's or a helper's) is left alone;
//   6. a launcher run for another engine folder is left alone;
//   7. stale records (pid gone) are removed.
// Every process it starts is stopped by its own pid at the end.
import { spawn, spawnSync } from "node:child_process";
import assert from "node:assert/strict";
import fs from "node:fs";
import net from "node:net";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
const source = path.resolve(here, "..", "..", ".vibedeck", "dev-harness", "live.mjs");
// Node resolves the copied launcher through symlinks (e.g. /var -> /private/var on macOS).
const tmp = fs.mkdtempSync(path.join(fs.realpathSync(os.tmpdir()), "evani-launcher-port-"));
const started = [];

const alive = (pid) => {
  try { process.kill(pid, 0); return true; } catch (e) { return e.code === "EPERM"; }
};
const stop = (pid) => {
  if (!alive(pid)) return;
  if (process.platform === "win32") spawnSync("taskkill", ["/PID", String(pid), "/T", "/F"], { windowsHide: true });
  else try { process.kill(pid, "SIGKILL"); } catch { /* gone */ }
};
const freePort = () => new Promise((resolve) => {
  const s = net.createServer();
  s.listen(0, "127.0.0.1", () => { const { port } = s.address(); s.close(() => resolve(port)); });
});
const until = async (what, ms) => {
  const end = Date.now() + ms;
  while (Date.now() < end) { if (await what()) return true; await new Promise((r) => setTimeout(r, 100)); }
  return what();
};

// A fake occupant: `node <file> <port> <status json|-> ` answering /live/status (or 404 for "-").
const fakeServer = `
import http from "node:http";
const [port, status] = process.argv.slice(2);
http.createServer((req, res) => {
  if (status !== "-" && req.url.startsWith("/live/status")) { res.writeHead(200, {"content-type":"application/json"}); res.end(status); }
  else { res.writeHead(404); res.end("not here"); }
}).listen(Number(port), "127.0.0.1", () => console.log("ready"));
`;
const fakes = path.join(tmp, "fakes");
fs.mkdirSync(path.join(fakes, "harness"), { recursive: true });
// Same file twice: one named like the launcher (an earlier tab launch), one not (a helper's script).
fs.writeFileSync(path.join(fakes, "harness", "live.mjs"), fakeServer);
fs.writeFileSync(path.join(fakes, "helper-server.mjs"), fakeServer);

function occupy(file, port, status) {
  return new Promise((resolve, reject) => {
    // The launcher spots its own runs by "live.mjs" and "--port <P>" in their command line.
    const child = spawn(process.execPath, [file, String(port), status ? JSON.stringify(status) : "-", "--port", String(port)], { stdio: ["ignore", "pipe", "inherit"], windowsHide: true });
    started.push(child.pid);
    child.stdout.once("data", () => resolve(child.pid));
    child.once("error", reject);
    child.once("exit", (c) => reject(new Error(`fake server exited (${c})`)));
  });
}

try {
  const engine = path.join(tmp, "engine");
  const harness = path.join(engine, ".vibedeck", "dev-harness");
  fs.mkdirSync(harness, { recursive: true });
  fs.copyFileSync(source, path.join(harness, "live.mjs"));
  const liveDir = path.join(engine, ".evani", "live");
  fs.mkdirSync(path.join(liveDir, "sessions"), { recursive: true });
  const launcher = path.join(harness, "live.mjs");
  const lockOf = (port) => path.join(liveDir, `launcher-${port}.json`);
  const writeLock = (port, pid, root = engine, game = "sandbox") =>
    fs.writeFileSync(lockOf(port), JSON.stringify({ pid, port, root, game, started_ms: Date.now(), launcher: "live.mjs" }));
  const check = (port, extra = ["--game", "apps/material-view"]) => {
    const r = spawnSync(process.execPath, [launcher, "--check-port", "--port", String(port), "--quiet", ...extra], { cwd: harness, encoding: "utf8", windowsHide: true, timeout: 60_000 });
    let out = null;
    try { out = JSON.parse(r.stdout.trim().split(/\r?\n/).pop()); } catch { /* checked below */ }
    assert.ok(out, `no JSON from --check-port: ${r.stdout} ${r.stderr}`);
    return { status: r.status, ...out };
  };
  const evaniStatus = (game, root = engine) => ({ type: "live_hello", engine: "evani.dev", protocol: "evani-live/1", game, root });
  let checks = 0;

  // 1. a free port
  let port = await freePort();
  let r = check(port);
  assert.equal(r.action, "free");
  assert.equal(r.status, 0);
  checks++;

  // 2. the holding status names the game being started
  const printed = (extra) => JSON.parse(spawnSync(process.execPath, [launcher, "--print-command", "--port", "8123", ...extra], { encoding: "utf8" }).stdout.trim()).game;
  assert.equal(printed(["--game", "apps/material-view"]), "material-view");
  assert.equal(printed(["--game", "kart-racer"]), "kart-racer");
  assert.equal(printed(["--app-dir", path.join(tmp, "Games", "mine")]), "mine");
  assert.equal(printed([]), "sandbox");
  const text = fs.readFileSync(source, "utf8");
  assert.ok(!/game:\s*"sandbox"/.test(text), "the holding status must not name a fixed game");
  checks++;

  // 3. an earlier launch of ours, serving another game: stopped by its pid, port taken
  port = await freePort();
  let pid = await occupy(path.join(fakes, "harness", "live.mjs"), port, evaniStatus("sandbox"));
  writeLock(port, pid);
  r = check(port);
  assert.equal(r.action, "replaced", r.message);
  assert.equal(r.status, 0);
  assert.match(r.message, /sandbox/);
  assert.match(r.message, /material-view/);
  assert.ok(await until(() => !alive(pid), 10_000), "the earlier launch is stopped");
  assert.ok(!fs.existsSync(lockOf(port)), "its record is gone");
  checks++;

  // 4. another program on the port, even with a record naming its pid: never stopped
  port = await freePort();
  pid = await occupy(path.join(fakes, "helper-server.mjs"), port, null);
  writeLock(port, pid);
  r = check(port);
  assert.equal(r.action, "refused");
  assert.equal(r.status, 3);
  assert.match(r.message, /another program/);
  assert.match(r.message, /left running/);
  assert.ok(alive(pid), "a foreign process is never stopped");
  stop(pid);
  checks++;

  // 5. an Evani.Dev live server that this launcher did not start (a helper's script): left alone
  port = await freePort();
  pid = await occupy(path.join(fakes, "helper-server.mjs"), port, evaniStatus("sandbox"));
  r = check(port);
  assert.equal(r.action, "refused");
  assert.equal(r.status, 3);
  assert.match(r.message, /another Evani\.Dev live server/);
  assert.match(r.message, /did not start/);
  assert.ok(alive(pid), "a helper's live server is never stopped");
  stop(pid);
  checks++;

  // 6. a launch of this launcher for another engine folder: left alone
  port = await freePort();
  const otherRoot = path.join(tmp, "other-engine");
  pid = await occupy(path.join(fakes, "harness", "live.mjs"), port, evaniStatus("sandbox", otherRoot));
  writeLock(port, pid, otherRoot);
  r = check(port);
  assert.equal(r.action, "refused");
  assert.match(r.message, /other-engine/);
  assert.ok(alive(pid), "another folder's server is never stopped");
  stop(pid);
  checks++;

  // 7. stale records: the pid is gone, the port is free
  port = await freePort();
  const gone = spawnSync(process.execPath, ["-e", "console.log(process.pid)"], { encoding: "utf8" });
  const deadPid = Number(gone.stdout.trim());
  assert.ok(!alive(deadPid));
  writeLock(port, deadPid);
  fs.writeFileSync(path.join(liveDir, "sessions", `${port}.json`), JSON.stringify({ pid: deadPid, game: "sandbox" }));
  r = check(port);
  assert.equal(r.action, "free");
  assert.match(r.message, /stale launcher record/);
  assert.match(r.message, /stale session file/);
  assert.ok(!fs.existsSync(lockOf(port)));
  assert.ok(!fs.existsSync(path.join(liveDir, "sessions", `${port}.json`)));
  checks++;

  console.log(`launcher-port: ok (${checks} checks)`);
} finally {
  for (const pid of started) stop(pid);
  fs.rmSync(tmp, { recursive: true, force: true });
}
