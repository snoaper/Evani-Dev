// Shared headless-Chrome helpers for the Evani.Dev runners (the bench runner
// and the converter's quality-gate runner, tools/convert-runner): find a
// Chrome, start it muted and headless on a throwaway profile, and talk raw
// CDP over a small WebSocket client of our own (tools/live-check/cdp-socket.mjs: Node's
// built-in WebSocket drops any DevTools message over 4 MiB, such as a big screenshot).
// Node built-ins only, no npm packages.
//
// Safety: `startChrome` hands back a `stop()` that only ever kills the Chrome
// it started itself (by its own PID, with its children).

import { spawn, spawnSync } from 'node:child_process';
import { once } from 'node:events';
import { existsSync, mkdtempSync, readdirSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { waitDevToolsUrl } from '../live-check/devtools-port.mjs';
import { CdpSocket } from '../live-check/cdp-socket.mjs';
import { acquireGpuLock } from './gpu-lock.mjs';

export const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

/** Chrome (or Edge, or Playwright's headless shell): `explicit`, EVANI_CHROME, then the usual places. */
export function findChrome(explicit) {
  const candidates = [explicit, process.env.EVANI_CHROME];
  const pf = [process.env.ProgramFiles, process.env['ProgramFiles(x86)'], process.env.LOCALAPPDATA];
  for (const base of pf) {
    if (base) candidates.push(join(base, 'Google', 'Chrome', 'Application', 'chrome.exe'));
  }
  for (const base of pf) {
    if (base) candidates.push(join(base, 'Microsoft', 'Edge', 'Application', 'msedge.exe'));
  }
  const pw = join(process.env.LOCALAPPDATA ?? '', 'ms-playwright');
  if (existsSync(pw)) {
    const dirs = readdirSync(pw)
      .filter((d) => d.startsWith('chromium_headless_shell-'))
      .sort()
      .reverse();
    for (const d of dirs) {
      candidates.push(join(pw, d, 'chrome-headless-shell-win64', 'chrome-headless-shell.exe'));
    }
  }
  return candidates.find((c) => c && existsSync(c));
}

/** Minimal CDP client over one WebSocket. */
export class Cdp {
  constructor(ws) {
    this.ws = ws;
    this.id = 0;
    this.pending = new Map();
    this.handlers = [];
    ws.addEventListener('message', (ev) => {
      const msg = JSON.parse(ev.data);
      if (msg.id !== undefined) {
        const p = this.pending.get(msg.id);
        if (p) {
          this.pending.delete(msg.id);
          if (msg.error) p.reject(new Error(`${p.method}: ${msg.error.message}`));
          else p.resolve(msg.result);
        }
      } else {
        for (const h of this.handlers) h(msg);
      }
    });
    ws.addEventListener('close', (ev) => {
      // Say why: a message over the client's size limit (close code 1009) names its size.
      const why = ev && ev.reason ? ` (close code ${ev.code}: ${ev.reason})` : ev && ev.code && ev.code !== 1006 && ev.code !== 1000 ? ` (close code ${ev.code})` : '';
      for (const p of this.pending.values()) p.reject(new Error('browser connection closed' + why));
      this.pending.clear();
    });
  }
  static async connect(url) {
    const ws = new CdpSocket(url);
    await new Promise((resolve, reject) => {
      ws.addEventListener('open', resolve, { once: true });
      ws.addEventListener('error', () => reject(new Error('cannot connect to ' + url)), { once: true });
    });
    return new Cdp(ws);
  }
  send(method, params = {}, sessionId, timeoutMs = 60000) {
    const id = ++this.id;
    return new Promise((resolve, reject) => {
      const timer = setTimeout(() => {
        this.pending.delete(id);
        reject(new Error(method + ": no answer from the browser in " + Math.round(timeoutMs / 1000) + " s"));
      }, timeoutMs);
      this.pending.set(id, {
        resolve: (v) => { clearTimeout(timer); resolve(v); },
        reject: (e) => { clearTimeout(timer); reject(e); },
        method,
      });
      this.ws.send(JSON.stringify({ id, method, params, ...(sessionId ? { sessionId } : {}) }));
    });
  }
  on(handler) {
    this.handlers.push(handler);
  }
  off(handler) {
    this.handlers = this.handlers.filter((h) => h !== handler);
  }
}

// The page must never grab the real pointer or keyboard in a test run.
export const STUBS = `(() => {
  const noop = () => Promise.resolve();
  try { Element.prototype.requestPointerLock = noop; } catch (e) {}
  try { Element.prototype.requestFullscreen = noop; } catch (e) {}
  try { Document.prototype.exitPointerLock = function () {}; } catch (e) {}
  try { if (typeof Keyboard !== 'undefined') Keyboard.prototype.lock = noop; } catch (e) {}
  try { if (navigator.keyboard) navigator.keyboard.lock = noop; } catch (e) {}
})();`;

/**
 * True when this process already runs inside an outer sandbox that contains
 * Chrome: Codex's MXC Windows sandbox (`EVANI_SANDBOX=mxc`) or any AppContainer
 * (LOCALAPPDATA ends in `\Packages\<name>\AC`). Chrome's own sandbox cannot
 * start in there (it exits 0xFFFF7001 or 0x80000003 before CDP), so the
 * launcher turns it off. Never true on a normal seat.
 */
export function insideOuterSandbox(env = process.env) {
  if (env?.EVANI_SANDBOX === 'mxc') return true;
  return /\\Packages\\[^\\]+\\AC$/i.test(String(env?.LOCALAPPDATA ?? '').replace(/[\\/]+$/, ''));
}

/** The Chrome command line: the common flags, plus `--no-sandbox` only inside an outer sandbox. */
export function chromeArgs({ profile, width = 1920, height = 1080, flags = [], isShell = false, env = process.env } = {}) {
  const all = [
    `--user-data-dir=${profile}`,
    '--remote-debugging-port=0',
    '--no-first-run',
    '--no-default-browser-check',
    '--mute-audio',
    '--enable-unsafe-webgpu',
    '--enable-webgpu-developer-features',
    '--disable-background-timer-throttling',
    '--disable-renderer-backgrounding',
    '--disable-backgrounding-occluded-windows',
    `--window-size=${width},${height}`,
    ...flags,
    'about:blank',
  ];
  if (!isShell) all.unshift('--headless=new');
  if (insideOuterSandbox(env) && !all.includes('--no-sandbox')) all.unshift('--no-sandbox');
  return all;
}

// On POSIX, detached starts a new session and process group led by this Chrome.
// Only ever address that group, including helpers that outlive the browser.
const grouped = process.platform !== 'win32';
function chromeTree(child) {
  const { pid } = child;
  if (!Number.isInteger(pid) || pid <= 1 || pid === process.pid) throw new Error('Invalid Chrome PID');
  const exited = () => child.exitCode !== null || child.signalCode !== null;
  let gone = false;
  function signalGroup(signal) {
    if (gone) return false;
    try {
      return process.kill(-pid, signal);
    } catch (e) {
      if (e.code !== 'ESRCH') throw e;
      gone = true; // Never revisit a vanished group, even if its ID is reused.
      return false;
    }
  }
  async function waitForExit(ms) {
    for (let left = ms; ; left -= 100) {
      if (exited() && (!grouped || !signalGroup(0))) return true;
      if (left <= 0) return false;
      await sleep(100);
    }
  }
  // gpu-lock exits synchronously on interruption. A detached Chrome would
  // survive it, so stop our group before the lock's own exit/signal handlers.
  const events = grouped ? ['exit', 'SIGINT', 'SIGTERM', 'SIGHUP'] : [];
  function unhook() {
    for (const event of events) process.off(event, interrupted);
  }
  function interrupted() {
    unhook();
    try { signalGroup('SIGKILL'); } catch { /* already exiting */ }
  }
  for (const event of events) process.prependOnceListener(event, interrupted);

  async function close(cdp) {
    try {
      if (cdp) {
        try {
          if (!exited() && cdp.ws.readyState === CdpSocket.OPEN) {
            await cdp.send('Browser.close', {}, undefined, 5000);
          }
        } catch { /* closing may drop the socket before answering */ }
        try { cdp.ws.close(); } catch { /* socket already gone */ }
      }
      if (await waitForExit(cdp ? 5000 : 0)) return;
      if (grouped) {
        if (!signalGroup('SIGTERM') || await waitForExit(1500)) return;
        signalGroup('SIGKILL');
      } else {
        spawnSync('taskkill', ['/PID', String(pid), '/T', '/F'], { stdio: 'ignore' });
      }
      if (!await waitForExit(3000)) console.error(`Chrome PID ${pid} did not stop after forced shutdown`);
    } finally {
      unhook();
    }
  }
  return { exited, close };
}

/**
 * Start a headless, muted Chrome with WebGPU on a throwaway profile and
 * connect to it. `flags` are added to the common ones. Returns
 * `{ cdp, path, version, pid, stop }`; `stop()` closes its own process tree
 * and removes the profile.
 */
export async function startChrome({ chrome, width = 1920, height = 1080, flags = [], prefix = 'evani-chrome-' } = {}) {
  const path = findChrome(chrome);
  if (!path) throw new Error('no Chrome found (set EVANI_CHROME or pass --chrome)');
  // One rendering Chrome at a time on this PC: wait for the GPU capture lock
  // (tools/bench-runner/gpu-lock.mjs); stop() gives it back.
  const releaseGpu = await acquireGpuLock(prefix);
  let profile, tree, cdp, stopping;
  const stop = () => stopping ??= Promise.resolve().then(cleanup);
  async function cleanup() {
    try {
      await tree?.close(cdp);
    } catch (e) {
      console.error('Chrome shutdown failed:', e.message);
    } finally {
      try {
        if (profile) rmSync(profile, { recursive: true, force: true, maxRetries: 2 });
      } catch { /* leftover temp profile */ }
      releaseGpu();
    }
  }
  try {
    const isShell = /headless_shell|chrome-headless-shell/.test(path);
    profile = mkdtempSync(join(tmpdir(), prefix));
    const all = chromeArgs({ profile, width, height, flags, isShell });
    if (all.includes('--no-sandbox')) {
      console.log("asset-shoot: inside an outer sandbox (mxc); Chrome's own sandbox off");
    }
    const proc = spawn(path, all, { stdio: 'ignore', windowsHide: true, detached: grouped });
    await once(proc, 'spawn'); // rejects on asynchronous launch errors, before we trust the PID
    tree = chromeTree(proc);
    proc.once('exit', stop); // promptly retire the group even if Chrome crashes mid-run
    const wsUrl = await waitDevToolsUrl(profile, { exited: tree.exited });
    if (!wsUrl) throw new Error('Chrome did not open its debugging port');
    cdp = await Cdp.connect(wsUrl);
    const ver = await cdp.send('Browser.getVersion');
    return { cdp, path, version: ver.product, pid: proc.pid, stop };
  } catch (e) {
    await stop();
    throw e;
  }
}
