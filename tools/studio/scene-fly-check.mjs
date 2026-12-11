#!/usr/bin/env node
// Scene free-fly check (docs/SCENES.md "Free-fly"): serves a scene's web
// build (`cargo xtask commons fly ... --out <dir>`, or a `scene compose`
// site) on a localhost port of its own, opens it in a headless, muted Chrome
// on WebGPU, and proves it loads into the free-fly camera: the Evani loader
// is first in the page, the `evani-fly {"mode":"free-fly","ready":true,...}`
// line arrives, and synthetic WASD, mouse and Esc events (CDP only, never the
// real mouse or keyboard; the pointer lock, fullscreen and keyboard lock are
// stubbed) move, turn and pause the camera (`window.__evaniFly`).
//
//   node tools/studio/scene-fly-check.mjs <site dir> [--port 8181] [--shot <png>] [--timeout 120]
//        [--params '{"kit.proc_field.style":16}']  (set through window.__engine.paramSet once ready, before
//                                                   the checks: the round's art style; only for a build with the
//                                                   dev hooks, as every scene build has)
//        [--near <png> --near-y <m> [--near-pitch -8] [--near-yaw 0] [--near-dive 35]]  (after the checks: look down
//                                                   --near-dive deg (85: straight down, so the eye lands over the start's own ground), fly
//                                                   (W, synthetic) until the eye is under --near-y m, look up
//                                                   to --near-pitch deg (turned --near-yaw deg) and shoot the
//                                                   scene close up, where its grass's blades draw)
//        [--near-heading start]  (dive along the start view's heading, not the one the mouse check left)
//        [--near-params '{json}']  (set after the camera has flown down, just before the close-up: a param that
//                                   changes the scene's measured bounds, such as the fog's reach, would frame the
//                                   start view again)
//        [--settle-ms 4000]  (the wait before each picture; then the engine's own ready-to-shoot answer,
//                             window.__engine.readyState(), up to [--ready-timeout 90] s: a page still busy
//                             then is a problem, never an early picture)
//        [--start <png>]  (the untouched start view, shot before the W and mouse checks move it; --shot is
//                          taken after them, turned and moved)
//        [--log <file>]  (every console line the page wrote, one per line: the look, hand-over and load lines)
//        [--size 1280x720]  (the window: a fly site built from its round is shot at its round picture's size, so
//                            the start frame is taken as the round's view 0 was; clicks and drags aim at its middle)
//        [--round <picture> --side <png>]  (with --start: the round's own picture (jpg or png) beside the start
//                            frame in one picture, and the likeness check (tools/studio/scene-look-check.mjs with
//                            its layout grid, --max-layout, default 0.12, and its 48 x 27 pattern grid, --max-pattern,
//                            default 0.35: the shapes the scene draws; and the layout grid's worst cell, --max-tile, default 0.075) on the pair: a gross mismatch is a
//                            problem. The round picture is also written at the start frame's size as
//                            <side>-round.png. --round-panel left: a two-view round sheet, view 0 its left half)
//   A site built from its round writes `evani-fly-start {"position":[..],"target":[..],"up":[..],"fov_y_deg":n}`
//   (the scene's own view-0 camera, before anyone flies): the last one before the start frame is `view0`.
//        [--max-mb <n>]  (fail a site whose folder is over n MB, 1,000,000 bytes; the upload rules' cap is 32)
//        [--live-hash sha256:<64 hex>]  (the stamp's package.content_hash must be exactly this: Evani.app's live one)
//        [--item <asset>@<style>]  (the stamp's item.key and item.style must be exactly these)
//        [--no-upload-rules]  (skip Evani.app's upload rules below: a local test build only)
//        [--cpu-throttle <n>]  (the page's main thread n times slower, CDP Emulation.setCPUThrottlingRate: a busy PC
//                               on purpose, to prove the start frame doesn't depend on load)
//        [--query <q>]  (added to the page address, e.g. hold=0: the start hold off, as before it)
//   A site with the start hold (docs/SCENES.md "The start hold") must still hold when the start frame is taken
//   (`window.__evaniFly.hold.held`; `start_hold` in the result); one that had let go is a problem.
//
// Evani.app's upload rules (2026-12-08; on unless --no-upload-rules), checked
// on the folder before the page opens: relative names only, each path part
// [A-Za-z0-9_][A-Za-z0-9._-]{0,79} (never only dots), at most 6 levels and
// 200 characters a path, no links; only the extensions in UPLOAD.ext; at most
// 200 files, 4 MB a file and 32 MB in all; index.html with the Evani loader
// first; evani-fly.json (`evani-fly-site/1`, entry index.html, free-fly, no
// character, item, package.content_hash "sha256:<64 hex>", engine {version,
// commit of 7-40 hex}); and no outside address in the files (http(s)://,
// ws(s):// or //host in an HTML src/href/srcset/poster/action/data, a <base>,
// a meta refresh, a CSS url()/@import, or a JS import/import()/importScripts/
// new Worker/fetch). The page then runs as the website runs it: under the
// sub-path /commons-play/<asset>/<style>/<hash12>/<site12>/, from an opaque
// origin (CSP sandbox allow-scripts allow-pointer-lock), with a CSP that
// allows scripts, styles, fonts and fetches only from that folder (images and
// media also data: and blob:, workers also blob:; scripts also
// 'wasm-unsafe-eval'; stricter than the website's page, which keeps
// 'unsafe-inline') and the files sent with Access-Control-Allow-Origin: *.
// A CSP violation the page hits is a problem (`csp_violations`).
//
// A site must be self-contained (2026-12-08, Evani.app's upload rule): every
// request the page makes is for a file in its own folder. Any other request
// (another host, a CDN, a font service; data:, blob: and about: are the
// page's own) fails the check and is listed under `outside_requests`; a file
// of its own folder the page asks for and doesn't find is `missing_files`.
//
// The last line is one JSON object: {ok, ready_ms, loader, start, after_w,
// after_mouse, paused, problems, bytes, files, outside_requests,
// missing_files, requests}. Exit 0 when ok, 1 otherwise.

import { createServer } from 'node:http';
import { readFileSync, readdirSync, statSync, lstatSync, writeFileSync, mkdirSync } from 'node:fs';
import { dirname, extname, join, resolve, sep } from 'node:path';
import { startChrome, sleep, STUBS } from '../bench-runner/chrome.mjs';
import { compare, lookStats, layoutGrid, patternGrid, uniformFail, LIMITS, PATTERN_LIMIT, TILE_LIMIT, UNIFORM_SPREAD } from './scene-look-check.mjs';
import { readPng } from '../nature/png-small.mjs';

const args = process.argv.slice(2);
const opt = (k, d) => { const i = args.indexOf(k); return i >= 0 && args[i + 1] ? args[i + 1] : d; };
const dir = args.find((a, i) => !a.startsWith('--') && (i === 0 || !args[i - 1].startsWith('--')));
if (!dir) {
  console.error('usage: node tools/studio/scene-fly-check.mjs <site dir> [--port 8181] [--shot <png>] [--timeout 120] [--params <json>] [--near <png> --near-y <m> [--near-pitch -8] [--near-yaw 0]] [--settle-ms 4000]');
  process.exit(2);
}
const root = resolve(dir);
const port = Number(opt('--port', '8181'));
if (port === 8096) { console.error('port 8096 is the owner\'s Evani.dev tab: pick another'); process.exit(2); }
const shot = opt('--shot', null);
const params = JSON.parse(opt('--params', '{}'));
const near = opt('--near', null);
const nearY = Number(opt('--near-y', '20'));
const nearPitch = Number(opt('--near-pitch', '-8'));
const nearYaw = Number(opt('--near-yaw', '0'));
const nearDive = Number(opt('--near-dive', '35'));
const nearHeading = opt('--near-heading', 'current');
const settleMs = Number(opt('--settle-ms', '4000'));
const nearParams = JSON.parse(opt('--near-params', '{}'));
const timeoutMs = Number(opt('--timeout', '120')) * 1000;
const logFile = opt('--log', null);
const startShot = opt('--start', null);
const uploadRules = !args.includes('--no-upload-rules');
const [W, H] = opt('--size', '1280x720').split('x').map(Number);
if (!(W >= 200 && H >= 200)) { console.error('--size: WxH, each at least 200'); process.exit(2); }
const [cx, cy] = [Math.round(W / 2), Math.round(H / 2)];
const roundPic = opt('--round', null);
const sideShot = opt('--side', null);
const maxLayout = Number(opt('--max-layout', '0.12'));
const maxPattern = Number(opt('--max-pattern', String(PATTERN_LIMIT)));
const maxTile = Number(opt('--max-tile', String(TILE_LIMIT)));
// A two-view round sheet holds view 0 in its left half (--round-panel left).
const roundPanel = opt('--round-panel', 'whole');
const UPLOAD = { ext: ['html', 'js', 'mjs', 'wasm', 'json', 'css', 'png', 'jpg', 'jpeg', 'webp', 'svg', 'ico', 'ktx2', 'glb', 'bin', 'ogg', 'mp3', 'wav', 'woff2', 'txt'], files: 200, fileBytes: 4e6, totalBytes: 32e6, depth: 6, pathChars: 200 };
const maxMb = opt('--max-mb', null) === null ? (uploadRules ? UPLOAD.totalBytes / 1e6 : null) : Number(opt('--max-mb', null));
const liveHash = opt('--live-hash', null);
const wantItem = opt('--item', null);
const cpuThrottle = Number(opt('--cpu-throttle', '1'));
const query = opt('--query', '');

const TYPES = { '.html': 'text/html', '.js': 'text/javascript', '.mjs': 'text/javascript', '.wasm': 'application/wasm', '.json': 'application/json', '.css': 'text/css', '.png': 'image/png', '.jpg': 'image/jpeg', '.jpeg': 'image/jpeg', '.webp': 'image/webp', '.svg': 'image/svg+xml', '.ico': 'image/x-icon', '.glb': 'model/gltf-binary', '.ktx2': 'image/ktx2', '.woff2': 'font/woff2', '.txt': 'text/plain' };
let stamp = null;
try { stamp = JSON.parse(readFileSync(join(root, 'evani-fly.json'), 'utf8')); } catch { /* checked below */ }
// The website's sub-path: /commons-play/<asset>/<style>/<hash12>/<site12>/.
const seg = (v, d) => (/^[A-Za-z0-9_][A-Za-z0-9._-]{0,79}$/.test(String(v || '')) ? String(v) : d);
const hash12 = String(stamp?.package?.content_hash || '').replace(/^sha256:/, '').slice(0, 12);
const base = uploadRules ? `/commons-play/${seg(stamp?.item?.key, 'asset')}/${seg(stamp?.item?.style, 'style')}/${seg(hash12, 'hash')}/site0000000/` : '/';
const folder = `http://127.0.0.1:${port}${base}`;
const CSP = `default-src 'none'; script-src ${folder} 'wasm-unsafe-eval'; connect-src ${folder}; style-src ${folder}; font-src ${folder}; img-src ${folder} data: blob:; media-src ${folder} data: blob:; worker-src ${folder} blob:; sandbox allow-scripts allow-pointer-lock`;
const server = createServer((req, res) => {
  const url = decodeURIComponent((req.url || '/').split('?')[0]);
  if (!url.startsWith(base)) { res.writeHead(404); res.end(); return; }
  const rel = url.slice(base.length);
  const file = resolve(join(root, rel === '' || rel.endsWith('/') ? rel + 'index.html' : rel));
  if (file !== root && !file.startsWith(root + sep)) { res.writeHead(403); res.end(); return; }
  const head = { 'cache-control': 'no-store', 'access-control-allow-origin': '*', 'cross-origin-resource-policy': 'cross-origin', ...(uploadRules ? { 'content-security-policy': CSP } : {}) };
  try {
    const body = readFileSync(file);
    res.writeHead(200, { 'content-type': TYPES[extname(file)] || 'application/octet-stream', ...head });
    res.end(body);
  } catch {
    res.writeHead(404, head); res.end();
  }
});

// Evani.app's upload rules on the folder (names, sizes, the stamp, no outside addresses).
function uploadProblems() {
  const out = [];
  const files = [];
  const visit = (d, rel, depth) => {
    for (const n of readdirSync(d)) {
      const p = join(d, n);
      const r = rel ? `${rel}/${n}` : n;
      const s = lstatSync(p);
      if (s.isSymbolicLink()) { out.push(`${r}: a link (links and junctions are refused)`); continue; }
      if (!/^[A-Za-z0-9_][A-Za-z0-9._-]{0,79}$/.test(n) || /^\.+$/.test(n)) out.push(`${r}: the name part "${n}" isn't allowed ([A-Za-z0-9_] then [A-Za-z0-9._-], at most 80)`);
      if (s.isDirectory()) { visit(p, r, depth + 1); continue; }
      files.push({ r, p, size: s.size });
      if (depth + 1 > UPLOAD.depth) out.push(`${r}: deeper than ${UPLOAD.depth} levels`);
      if (r.length > UPLOAD.pathChars) out.push(`${r}: longer than ${UPLOAD.pathChars} characters`);
      const ext = n.includes('.') ? n.split('.').pop().toLowerCase() : '';
      if (!UPLOAD.ext.includes(ext)) out.push(`${r}: the extension ".${ext}" isn't allowed`);
      if (s.size > UPLOAD.fileBytes) out.push(`${r}: ${(s.size / 1e6).toFixed(2)} MB, over the ${UPLOAD.fileBytes / 1e6} MB a file`);
    }
  };
  visit(root, '', 0);
  if (files.length > UPLOAD.files) out.push(`${files.length} files, over the ${UPLOAD.files} allowed`);
  // The stamp.
  const st = stamp;
  if (!st) out.push('evani-fly.json is missing or not JSON');
  else {
    if (st.format !== 'evani-fly-site/1') out.push(`evani-fly.json: format is ${JSON.stringify(st.format)}, not "evani-fly-site/1"`);
    if (st.entry !== 'index.html') out.push('evani-fly.json: entry is not "index.html"');
    if (st.mode !== 'free-fly' || st.character !== false) out.push('evani-fly.json: not mode "free-fly" with character false');
    if (!st.item || typeof st.item.key !== 'string' || typeof st.item.style !== 'string') out.push('evani-fly.json: no item.key and item.style');
    else if (wantItem && `${st.item.key}@${st.item.style}` !== wantItem) out.push(`evani-fly.json: item is ${st.item.key}@${st.item.style}, not ${wantItem}`);
    const h = st.package && st.package.content_hash;
    if (!/^sha256:[0-9a-f]{64}$/.test(String(h || ''))) out.push(`evani-fly.json: package.content_hash is ${JSON.stringify(h ?? null)}, not "sha256:<64 hex>"`);
    else if (liveHash && h !== liveHash) out.push(`evani-fly.json: package.content_hash ${h} is not the live ${liveHash}`);
    if (!st.engine || typeof st.engine.version !== 'string' || !st.engine.version || !/^[0-9a-f]{7,40}$/.test(String(st.engine.commit || ''))) out.push(`evani-fly.json: engine is ${JSON.stringify(st.engine ?? null)}, not {version, commit of 7-40 hex}`);
  }
  if (!files.some((f) => f.r === 'index.html')) out.push('no index.html');
  // Outside addresses in the files.
  const ABS = String.raw`(?:https?:|wss?:|\/\/)`;
  const rules = {
    html: [[new RegExp(String.raw`\s(?:src|href|srcset|poster|action|data)\s*=\s*["']?\s*${ABS}`, 'i'), 'an outside address in an HTML attribute'], [/<base[\s>]/i, 'a <base> element'], [/<meta[^>]+http-equiv\s*=\s*["']?refresh/i, 'a meta refresh']],
    css: [[new RegExp(String.raw`url\(\s*["']?\s*${ABS}`, 'i'), 'an outside CSS url()'], [new RegExp(String.raw`@import\s+(?:url\(\s*)?["']?\s*${ABS}`, 'i'), 'an outside CSS @import']],
    js: [[new RegExp(String.raw`(?:\bimport\s*\(|\bimport\s+(?:[\w*{}\s,]+\sfrom\s*)?|\bimportScripts\s*\(|\bnew\s+Worker\s*\(|\bfetch\s*\()\s*["'\x60]\s*${ABS}`), 'an outside JS import, worker or fetch']],
  };
  for (const f of files) {
    const ext = f.r.split('.').pop().toLowerCase();
    const kinds = ext === 'html' ? ['html', 'css', 'js'] : ext === 'css' ? ['css'] : ext === 'js' || ext === 'mjs' ? ['js'] : [];
    if (!kinds.length) continue;
    const text = readFileSync(f.p, 'utf8');
    for (const k of kinds) for (const [re, what] of rules[k]) { const m = re.exec(text); if (m) out.push(`${f.r}: ${what}: ${text.slice(m.index, m.index + 80).replace(/\s+/g, ' ')}`); }
  }
  return out;
}

function walk(d) {
  let files = 0, bytes = 0;
  for (const n of readdirSync(d)) {
    const p = join(d, n);
    const s = statSync(p);
    if (s.isDirectory()) { const w = walk(p); files += w.files; bytes += w.bytes; } else { files++; bytes += s.size; }
  }
  return { files, bytes };
}

const result = { ok: false, problems: [], ...walk(root), outside_requests: [], missing_files: [], requests: 0, csp_violations: [], upload_rules: uploadRules, base };
if (uploadRules) result.problems.push(...uploadProblems());
const logs = [];
if (maxMb !== null && result.bytes > maxMb * 1e6) result.problems.push(`the site is ${(result.bytes / 1e6).toFixed(2)} MB, over the ${maxMb} MB cap`);
// The page's own address: anything else it asks for is outside its folder.
const own = (u) => /^(data|blob|about|chrome-error|devtools):/.test(u) || u.startsWith(folder);
let chrome = null;
try {
  await new Promise((r, j) => { server.once('error', j); server.listen(port, '127.0.0.1', r); });
  chrome = await startChrome({ width: W, height: H, prefix: 'evani-scene-fly-' });
  const { cdp } = chrome;
  const { targetId } = await cdp.send('Target.createTarget', { url: 'about:blank' });
  const { sessionId } = await cdp.send('Target.attachToTarget', { targetId, flatten: true });
  const send = (m, p = {}) => cdp.send(m, p, sessionId);
  const evalJs = async (expr) => (await send('Runtime.evaluate', { expression: expr, returnByValue: true, awaitPromise: true })).result?.value;
  let ready = null;
  let view0 = null;
  cdp.on((msg) => {
    if (msg.sessionId !== sessionId || msg.method !== 'Runtime.consoleAPICalled') return;
    const text = (msg.params.args || []).map((a) => a.value ?? '').join(' ');
    logs.push(text);
    if (text.startsWith('evani-fly-start ')) { try { view0 = JSON.parse(text.slice('evani-fly-start '.length)); } catch { /* not a pose */ } }
    if (!ready && text.startsWith('evani-fly ')) ready = { at: Date.now(), line: text };
  });
  cdp.on((msg) => {
    if (msg.sessionId !== sessionId) return;
    if (msg.method === 'Network.requestWillBeSent') {
      const u = msg.params.request?.url || '';
      result.requests++;
      if (!own(u) && !result.outside_requests.includes(u)) result.outside_requests.push(u);
    } else if (msg.method === 'Network.responseReceived') {
      const r = msg.params.response || {};
      // (The browser's own favicon try is not the page's.)
      if (r.status === 404 && (r.url || '').startsWith(`http://127.0.0.1:${port}/`) && !/\/favicon\.ico$/.test(r.url) &&!result.missing_files.includes(r.url)) result.missing_files.push(r.url);
    }
  });
  cdp.on((msg) => {
    if (msg.sessionId !== sessionId || msg.method !== 'Log.entryAdded') return;
    const t = msg.params.entry?.text || '';
    logs.push(t);
    const where = msg.params.entry?.url ? ` (at ${String(msg.params.entry.url).split('/').pop()}:${msg.params.entry.lineNumber ?? '?'})` : '';
    if (/Content Security Policy|Refused to (load|execute|apply|compile|connect|create)/i.test(t) && result.csp_violations.length < 10) result.csp_violations.push(t.slice(0, 240) + where);
  });
  await send('Log.enable');
  await send('Network.enable');
  await send('Page.enable');
  await send('Runtime.enable');
  await send('Emulation.setDeviceMetricsOverride', { width: W, height: H, deviceScaleFactor: 1, mobile: false });
  await send('Page.addScriptToEvaluateOnNewDocument', { source: STUBS });
  // A busy PC on purpose (the start hold's proof): the page's main thread runs this many times slower.
  if (cpuThrottle > 1) { await send('Emulation.setCPUThrottlingRate', { rate: cpuThrottle }); result.cpu_throttle = cpuThrottle; }
  const t0 = Date.now();
  await send('Page.navigate', { url: `${folder}index.html${query ? (query.startsWith('?') || query.startsWith('#') ? query : `?${query}`) : ''}` });
  while (!ready && Date.now() - t0 < timeoutMs) await sleep(250);
  if (!ready) throw new Error(`no evani-fly line in ${timeoutMs / 1000} s; last console lines: ${logs.slice(-5).join(' | ')}`);
  result.ready_ms = ready.at - t0;
  result.ready_line = ready.line;
  result.loader = await evalJs(`(() => { const s = document.head.querySelector('script'); return s ? s.getAttribute('src') : null })()`);
  if (result.loader !== 'evani-loader.js') result.problems.push(`the first script in <head> is ${result.loader}, not the Evani loader`);
  const missed = await evalJs(`(() => { if (!window.__engine || !window.__engine.paramSet) return ['(no window.__engine.paramSet)']; const m = []; for (const [k, v] of ${JSON.stringify(Object.entries(params))}) if (!window.__engine.paramSet(k, v)) m.push(k); return m; })()`);
  if (Object.keys(params).length) result.params = params;
  if (missed && missed.length && Object.keys(params).length) result.problems.push(`params not set: ${missed.join(', ')}`);
  await sleep(1500);
  const fly = () => evalJs('window.__evaniFly ? JSON.parse(JSON.stringify(window.__evaniFly)) : null');
  result.start = await fly();
  if (!result.start || result.start.mode !== 'free-fly' || result.start.ready !== true || result.start.character !== false) result.problems.push('window.__evaniFly does not say free-fly, ready, no character');
  // 2026-12-08: a start view shot a fixed 4 s after the ready line caught the
  // Gothic hills half built (their painted land and oaks still being made:
  // "flat slabs, no oaks"). Each picture now waits, after the settle, for the
  // engine's own word that the picture is final (evani-render shot_ready.rs,
  // `window.__engine.readyState()`), up to --ready-timeout s; a page still
  // busy then is a problem, never a quiet early picture.
  const readyTimeoutMs = Number(opt('--ready-timeout', '90')) * 1000;
  result.shots_ready = {};
  const picture = async (file) => {
    await sleep(settleMs);
    const t = Date.now();
    const hasReady = await evalJs(`!!(window.__engine && typeof window.__engine.readyState === 'function')`);
    let state = null;
    while (hasReady && Date.now() - t < readyTimeoutMs) {
      state = await evalJs(`(() => { const s = window.__engine.readyState(); return s ? JSON.parse(JSON.stringify(s)) : null })()`);
      if (state && state.ready) break;
      await sleep(250);
    }
    const name = file.split(/[\\/]/).pop();
    result.shots_ready[name] = hasReady ? { ready: !!(state && state.ready), waited_ms: Date.now() - t, still: state && !state.ready ? state.waiting : undefined } : 'no ready signal in this build';
    if (hasReady && !(state && state.ready)) result.problems.push(`${name}: the page was not ready to shoot after ${readyTimeoutMs / 1000} s (still: ${JSON.stringify(state && state.waiting)})`);
    const { data } = await send('Page.captureScreenshot', { format: 'png' });
    mkdirSync(dirname(resolve(file)), { recursive: true });
    writeFileSync(resolve(file), Buffer.from(data, 'base64'));
    return resolve(file);
  };
  if (startShot) {
    const holdBefore = (await fly())?.hold ?? null;
    result.start_shot = await picture(startShot);
    result.start_pose = await fly();
    // A site with the start hold (docs/SCENES.md "The start hold") must still hold when its start frame is taken:
    // a picture after it let go is not the pinned frame.
    const holdAfter = result.start_pose?.hold ?? null;
    if (holdAfter) {
      result.start_hold = holdAfter;
      if (!holdAfter.held && !query.includes('hold=')) result.problems.push(`the start hold had let go (${holdAfter.by}) before the start frame was taken${holdBefore && holdBefore.held ? ' (it let go while the picture was taken)' : ''}`);
    }
    result.view0 = view0;
    result.size = [W, H];
    if (roundPic && sideShot) Object.assign(result, await sideBySide(result.start_shot, resolve(roundPic), resolve(sideShot)));
    else {
      // No round to compare with: a near-uniform start frame (a fog wall, a blank) still fails on its own
      // (scene-look-check's UNIFORM_SPREAD; 2026-12-10, the live Gothic waterfall's old generic page).
      const s = lookStats(readPng(readFileSync(result.start_shot)));
      result.start_structure = { spread: s.spread, detail: s.detail, min_spread: UNIFORM_SPREAD };
      const u = uniformFail(s);
      if (u) result.problems.push(`the start frame shows no scene: ${u}`);
    }
  }
  // The start frame beside the round's own picture, drawn by the browser in a
  // blank page of its own (no CSP there), and the likeness check on the pair.
  async function sideBySide(startFile, roundFile, sideFile) {
    const out = { round_picture: roundFile };
    const { targetId: t2 } = await cdp.send('Target.createTarget', { url: 'about:blank' });
    const { sessionId: s2 } = await cdp.send('Target.attachToTarget', { targetId: t2, flatten: true });
    const ev2 = async (expr) => (await cdp.send('Runtime.evaluate', { expression: expr, returnByValue: true, awaitPromise: true }, s2, 120000)).result?.value;
    const url = (f) => `data:${/\.jpe?g$/i.test(f) ? 'image/jpeg' : 'image/png'};base64,${readFileSync(f).toString('base64')}`;
    const made = await ev2(`(async () => {
      const load = (u) => new Promise((ok, no) => { const i = new Image(); i.onload = () => ok(i); i.onerror = () => no(new Error('bad picture')); i.src = u; });
      const [a, b] = await Promise.all([load(${JSON.stringify(url(startFile))}), load(${JSON.stringify(url(roundFile))})]);
      const w = a.naturalWidth, h = a.naturalHeight, label = 28;
      const r = document.createElement('canvas'); r.width = w; r.height = h; r.getContext('2d').drawImage(b, 0, 0, ${roundPanel === 'left' ? 'Math.floor(b.naturalWidth / 2)' : 'b.naturalWidth'}, b.naturalHeight, 0, 0, w, h);
      const c = document.createElement('canvas'); c.width = w * 2 + 12; c.height = h + label;
      const g = c.getContext('2d'); g.fillStyle = '#111'; g.fillRect(0, 0, c.width, c.height);
      g.drawImage(a, 0, label); g.drawImage(r, w + 12, label);
      g.fillStyle = '#fff'; g.font = '18px sans-serif';
      g.fillText('Fly site: start frame', 8, 20); g.fillText('Round picture (view 0)', w + 20, 20);
      return { side: c.toDataURL('image/png'), round: r.toDataURL('image/png'), round_size: [b.naturalWidth, b.naturalHeight] };
    })()`);
    await cdp.send('Target.closeTarget', { targetId: t2 });
    if (!made || !made.side) {
      out.likeness = { ok: false, fails: ['the side-by-side could not be drawn'] };
      result.problems.push('the side-by-side could not be drawn');
      return out;
    }
    mkdirSync(dirname(sideFile), { recursive: true });
    writeFileSync(sideFile, Buffer.from(made.side.split(',')[1], 'base64'));
    const roundPng = sideFile.replace(/\.png$/i, '') + '-round.png';
    writeFileSync(roundPng, Buffer.from(made.round.split(',')[1], 'base64'));
    out.side_by_side = sideFile;
    out.round_png = roundPng;
    out.round_size = made.round_size;
    out.round_panel = roundPanel;
    const a = readPng(readFileSync(startFile));
    const b = readPng(readFileSync(roundPng));
    const limits = { ...LIMITS, layout: maxLayout, pattern: maxPattern, tile: maxTile };
    const c = compare({ ...lookStats(a), grid: layoutGrid(a), pattern: patternGrid(a) }, { ...lookStats(b), grid: layoutGrid(b), pattern: patternGrid(b) }, limits);
    out.likeness = { ok: c.ok, diff: c.diff, fails: c.fails, limits, tool: 'tools/studio/scene-look-check.mjs' };
    if (!c.ok) result.problems.push(`the start frame doesn't look like its round picture: ${c.fails.join('; ')}`);
    return out;
  }
  const mouse = (type, x, y, extra = {}) => send('Input.dispatchMouseEvent', { type, x, y, button: 'left', clickCount: 1, ...extra });
  // Focus the canvas with a click (the page asks for the pointer lock: stubbed).
  await mouse('mousePressed', cx, cy);
  await mouse('mouseReleased', cx, cy);
  await sleep(300);
  const key = (type, code, keyName, vk) => send('Input.dispatchKeyEvent', { type, code, key: keyName, windowsVirtualKeyCode: vk, nativeVirtualKeyCode: vk });
  const before = await fly();
  await key('keyDown', 'KeyW', 'w', 87);
  await sleep(1200);
  await key('keyUp', 'KeyW', 'w', 87);
  await sleep(300);
  result.after_w = await fly();
  const moved = (a, b) => a && b && Math.hypot(a.eye[0] - b.eye[0], a.eye[1] - b.eye[1], a.eye[2] - b.eye[2]);
  result.w_moved_m = moved(before, result.after_w);
  if (!(result.w_moved_m > 1)) result.problems.push(`W did not fly the camera (moved ${result.w_moved_m} m)`);
  // Mouse look: the button held and moved (the pointer lock is stubbed in tests).
  await mouse('mousePressed', cx, cy);
  for (let i = 1; i <= 10; i++) { await mouse('mouseMoved', cx + i * 15, cy - i * 4, { buttons: 1 }); await sleep(30); }
  await mouse('mouseReleased', cx + 150, cy - 40);
  await sleep(300);
  result.after_mouse = await fly();
  result.mouse_turned_deg = result.after_mouse && result.after_w ? Math.abs(result.after_mouse.yaw - result.after_w.yaw) : null;
  if (!(result.mouse_turned_deg > 1)) result.problems.push(`the mouse did not turn the view (${result.mouse_turned_deg} deg)`);
  // Esc: the page lets go of the mouse; the fly camera pauses.
  await key('keyDown', 'Escape', 'Escape', 27);
  await sleep(150);
  await key('keyUp', 'Escape', 'Escape', 27);
  await sleep(300);
  result.paused = (await fly())?.paused === true;
  if (!result.paused) result.problems.push('Esc did not pause the flight');
  result.locked_after_esc = await evalJs('document.pointerLockElement !== null');
  if (shot || near) {
    // Unpause for the pictures.
    await key('keyDown', 'KeyP', 'p', 80); await key('keyUp', 'KeyP', 'p', 80);
    await sleep(500);
  }
  if (shot) result.shot = await picture(shot);
  if (near) {
    // Look down (the arrow keys turn the view), fly in until the eye is under
    // --near-y, then look up to --near-pitch and turn --near-yaw.
    const turn = async (code, keyName, vk, deg) => {
      const rate = 80; // fly look_rate, deg/s
      await key('keyDown', code, keyName, vk); await sleep(Math.max(0, deg) / rate * 1000); await key('keyUp', code, keyName, vk);
      await sleep(200);
    };
    let f = await fly();
    // --near-heading start: dive along the start view's heading (the mouse
    // check above turned it), so a far start's dive lands on the land it framed.
    if (nearHeading === 'start' && f && result.start) {
      const d = ((result.start.yaw - f.yaw + 540) % 360) - 180;
      if (Math.abs(d) > 0.5) await turn(d > 0 ? 'ArrowLeft' : 'ArrowRight', d > 0 ? 'ArrowLeft' : 'ArrowRight', d > 0 ? 37 : 39, Math.abs(d));
      f = await fly();
      result.near_heading = { start_yaw: result.start.yaw, yaw: f?.yaw };
    }
    if (f && f.pitch > -nearDive) await turn('ArrowDown', 'ArrowDown', 40, f.pitch + nearDive);
    const t1 = Date.now();
    await key('keyDown', 'KeyW', 'w', 87);
    while (Date.now() - t1 < 60000) { f = await fly(); if (!f || f.eye[1] <= nearY) break; await sleep(100); }
    await key('keyUp', 'KeyW', 'w', 87);
    await sleep(300);
    f = await fly();
    if (f) await turn('ArrowUp', 'ArrowUp', 38, nearPitch - f.pitch);
    if (nearYaw > 0) await turn('ArrowRight', 'ArrowRight', 39, nearYaw);
    if (Object.keys(nearParams).length) {
      const m = await evalJs(`(() => { const m = []; for (const [k, v] of ${JSON.stringify(Object.entries(nearParams))}) if (!window.__engine.paramSet(k, v)) m.push(k); return m; })()`);
      if (m && m.length) result.problems.push(`near params not set: ${m.join(', ')}`);
      result.near_params = nearParams;
    }
    result.near_pose = await fly();
    result.near = await picture(near);
  }
  result.errors = logs.filter((l) => /panicked|error/i.test(l)).slice(0, 5);
  // A module-drawn block nothing of which shows (the field's own line).
  result.undrawn = logs.filter((l) => l.startsWith('evani-field-undrawn ') || l.startsWith('evani-field-refused '));
  // Late requests (after the checks) count too.
  if (result.outside_requests.length) result.problems.push(`the page asked for ${result.outside_requests.length} file(s) outside its own folder (a site must be self-contained): ${result.outside_requests.slice(0, 5).join(', ')}`);
  if (result.csp_violations.length) result.problems.push(`the page broke the website's content security policy ${result.csp_violations.length} time(s): ${result.csp_violations[0]}`);
  if (result.missing_files.length) result.problems.push(`the page asked for ${result.missing_files.length} file(s) of its own folder that aren't there: ${result.missing_files.slice(0, 5).join(', ')}`);
  result.ok = result.problems.length === 0;
} catch (e) {
  result.problems.push(String(e && e.message || e));
} finally {
  if (chrome) await chrome.stop();
  server.close();
  if (logFile) {
    try {
      writeFileSync(logFile, `${logs.join('\n')}\n`);
      result.log = logFile;
    } catch (e) {
      result.problems.push(`--log ${logFile}: ${e.message}`);
    }
  }
}
console.log(JSON.stringify(result));
process.exit(result.ok ? 0 : 1);
