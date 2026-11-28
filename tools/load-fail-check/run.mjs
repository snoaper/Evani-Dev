// No silent blank page, in a real browser (README "When a game cannot run"; the static half is
// tools/xtask/tests/reason_screens.rs). Serves a built game folder the way evani.app does (a sandboxed frame:
// scripts and pointer lock, no same origin; the CSP sandbox header), opens it in a headless, muted Chrome on the
// real GPU, breaks one thing per scenario and asserts the player is told why (a visible #evani-message with
// words, <html data-evani-fail="code">), never a blank or frozen page. Takes the pictures of each reason screen
// at a laptop, a half window, a wide screen and a phone.
//
//   node tools/load-fail-check/run.mjs <built game folder> [--out <shots dir>] [--port 8180]
//        [--only normal,cut,...] [--no-shots] [--top]   (--top: the page itself, not in a frame)
//
// Scenarios: normal (loads; time to start), retry (the first wasm download breaks, the retry loads it), cut
// (every wasm download breaks: "dropped" after the retry), stall (the wasm stops sending: "stalled"), again (Try
// again after cut, with the network back: loads), no-webgpu, no-adapter, device-refused, device-limit (an
// adapter below a needed limit), device-lost (lost twice), gpu-memory (out of graphics memory twice), crash (a
// wasm trap while starting), memory (out of memory while starting), store (first visit at the middle tier; the
// tier kept through the host page's storage and through a reload of the frame).
// Exit 0 when every scenario passed; the results are written to <out>/results.json.

import http from 'node:http';
import fs from 'node:fs';
import path from 'node:path';
import { startChrome, sleep, STUBS } from '../bench-runner/chrome.mjs';

const argv = process.argv.slice(2);
const opt = (k, d) => { const i = argv.indexOf(k); return i >= 0 && argv[i + 1] ? argv[i + 1] : d; };
const VALUED = ['--out', '--port', '--only'];
const DIST = path.resolve(argv.find((a, i) => !a.startsWith('--') && !VALUED.includes(argv[i - 1])) || '');
if (!DIST || !fs.existsSync(path.join(DIST, 'index.html'))) {
  console.error('usage: node tools/load-fail-check/run.mjs <built game folder with index.html> [--out dir] [--port 8180] [--only a,b] [--no-shots] [--top]');
  process.exit(2);
}
const PORT = Number(opt('--port', '8180'));
if (PORT === 8096) throw new Error('port 8096 is the owner\'s Evani.dev tab; pick another');
const OUT = path.resolve(opt('--out', path.join(DIST, '..', 'load-fail-check')));
const SHOTS = !argv.includes('--no-shots');
const TOP = argv.includes('--top');
const ALL = ['normal', 'retry', 'cut', 'again', 'stall', 'no-webgpu', 'no-adapter', 'device-refused', 'device-limit', 'device-lost', 'gpu-memory', 'crash', 'memory', 'store'];
const ONLY = (opt('--only', '') || ALL.join(',')).split(',').filter(Boolean);
const SIZES = [
  { name: '1280', width: 1280, height: 800, dpr: 1, mobile: false },
  { name: '700', width: 700, height: 800, dpr: 1, mobile: false },
  { name: '2560', width: 2560, height: 1440, dpr: 1, mobile: false },
  { name: 'phone', width: 390, height: 844, dpr: 3, mobile: true },
];
fs.mkdirSync(OUT, { recursive: true });

// ---------- The server: the game folder, a fault script first in <head>, and a host page ----------

const srv = { fault: '', wasm: 'normal', hits: {} };
const types = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript; charset=utf-8', '.mjs': 'text/javascript; charset=utf-8', '.wasm': 'application/wasm', '.json': 'application/json', '.glb': 'model/gltf-binary', '.png': 'image/png', '.ktx2': 'image/ktx2', '.woff2': 'font/woff2' };

// Runs in the game's page before anything else: the fault, a console and state feed to the host page, and the
// host's commands (lose the device, run out of memory, press Try again).
const FAULT_JS = (fault) => `<script>(() => {
  const F = ${JSON.stringify(fault)};
  const post = (m) => { try { if (parent !== window) parent.postMessage({ evaniTest: m }, '*'); else (window.__evaniTest = window.__evaniTest || []).push(m); } catch (e) {} };
  for (const k of ['log', 'info', 'warn', 'error']) {
    const o = console[k];
    console[k] = function (...a) { post({ log: k + ': ' + a.map((x) => (x && x.message) || String(x)).join(' ').slice(0, 400) }); return o.apply(this, a); };
  }
  ${STUBS}
  const devices = [];
  if (window.GPUAdapter) {
    const rd = GPUAdapter.prototype.requestDevice;
    GPUAdapter.prototype.requestDevice = function (d) {
      if (F === 'device-refused') return Promise.reject(new DOMException('test: the browser refused the device', 'OperationError'));
      return rd.call(this, d).then((dev) => { devices.push(dev); return dev; });
    };
    if (F === 'device-limit') {
      const desc = Object.getOwnPropertyDescriptor(GPUAdapter.prototype, 'limits');
      Object.defineProperty(GPUAdapter.prototype, 'limits', { configurable: true, get() {
        const l = desc.get.call(this);
        return new Proxy(l, { get: (t, k) => (k === 'maxTextureDimension2D' ? 4096 : (typeof t[k] === 'function' ? t[k].bind(t) : t[k])) });
      } });
    }
  }
  if (F === 'no-webgpu') { try { delete Navigator.prototype.gpu; } catch (e) {} }
  if (F === 'no-adapter' && window.GPU) GPU.prototype.requestAdapter = () => Promise.resolve(null);
  if (F === 'crash' || F === 'memory') {
    WebAssembly.instantiate = () => Promise.reject(F === 'crash'
      ? new WebAssembly.RuntimeError('unreachable (test: a trap while starting)')
      : new RangeError('WebAssembly.instantiate(): Out of memory: Cannot allocate Wasm memory for new instance (test)'));
  }
  addEventListener('message', (e) => {
    const c = e.data && e.data.evaniTestDo;
    if (!c) return;
    const dev = devices[devices.length - 1];
    if (c === 'lose' && dev) dev.destroy();
    if (c === 'oom' && dev) dev.dispatchEvent(new GPUUncapturedErrorEvent('uncapturederror', { error: new GPUOutOfMemoryError('test: out of graphics memory') }));
    if (c === 'reload') location.reload();
    if (c === 'again') { const b = document.querySelector('#evani-message button, #evani-loader button'); if (b) b.click(); }
  });
  const state = () => {
    const r = document.documentElement;
    const msg = document.getElementById('evani-message');
    const box = msg && (msg.closest('#evani-loader') || msg);
    const vis = !!(box && box.getBoundingClientRect().width > 0 && getComputedStyle(box).opacity !== '0' && getComputedStyle(box).visibility !== 'hidden');
    const h = box && (box.querySelector('h1, .evani-loader-title'));
    const c = document.getElementById('evani-canvas');
    const lb = document.querySelector('#evani-loader button');
    const e = window.__engine;
    // Inside the screen: nothing clipped or overlapping (each line inside the window, none on top of another).
    let fits = null;
    if (vis) {
      const parts = [...box.querySelectorAll('h1, p, button, .evani-loader-title')].filter((n) => n.getBoundingClientRect().height > 0);
      const rs = parts.map((n) => n.getBoundingClientRect());
      fits = rs.every((a) => a.left >= -1 && a.right <= innerWidth + 1 && a.width <= innerWidth) &&
        rs.every((a, i) => rs.every((b, j) => i >= j || a.bottom <= b.top + 1 || b.bottom <= a.top + 1)) &&
        parts.every((n) => n.scrollWidth <= n.clientWidth + 2);
    }
    return { fail: r.getAttribute('data-evani-fail'), loader: r.getAttribute('data-evani-loader'), shown: vis, fits,
      title: h ? h.textContent : null, msg: msg ? msg.textContent.slice(0, 600) : null,
      canvas: c ? c.width + 'x' + c.height : null, started: !!(e && e.started), engineError: e && e.error,
      // ready: the loader is done (or, an older loader without its state mark, gone) or offers "Click to play"
      ready: !!(lb && /play/i.test(lb.textContent)) || r.getAttribute('data-evani-loader') === 'done' || (!document.getElementById('evani-loader') && !!(e && e.started)),
      lost: r.getAttribute('data-evani-gpu-lost'), boot: r.getAttribute('data-evani-boot'), name: String(window.name).slice(0, 300) };
  };
  setInterval(() => post({ state: state() }), 200);
})();</script>`;

const HOST = (store, hash) => `<!doctype html><meta charset="utf-8"><title>host</title>
<style>html,body{margin:0;height:100%;background:#111}iframe{border:0;width:100vw;height:100vh;display:block}</style>
<iframe id="g" src="/index.html${hash}" sandbox="allow-scripts allow-pointer-lock" allow="fullscreen; gamepad; autoplay" referrerpolicy="no-referrer"></iframe>
<script>
  // What evani.app does with the game's settings (README "When a game cannot run").
  window.__s = { logs: [], state: null, store: ${JSON.stringify(store)} };
  addEventListener('message', (e) => {
    const m = e.data || {};
    if (m.evaniTest && m.evaniTest.log) __s.logs.push(m.evaniTest.log);
    if (m.evaniTest && m.evaniTest.state) __s.state = m.evaniTest.state;
    if (m.evaniStore && typeof m.evaniStore.all === 'string') __s.store = m.evaniStore.all;
  });
  window.__do = (c) => document.getElementById('g').contentWindow.postMessage({ evaniTestDo: c }, '*');
</script>`;

const server = http.createServer((req, res) => {
  const u = new URL(req.url, 'http://x');
  const p = decodeURIComponent(u.pathname);
  srv.hits[p] = (srv.hits[p] || 0) + 1;
  if (p === '/host.html') {
    res.writeHead(200, { 'content-type': 'text/html; charset=utf-8', 'cache-control': 'no-store' });
    const store = u.searchParams.get('store');
    const hash = store ? '#evani-store=' + encodeURIComponent(store) : '';
    return res.end(HOST(store, hash));
  }
  const f = path.join(DIST, p === '/' ? 'index.html' : p);
  if (!f.startsWith(DIST) || !fs.existsSync(f) || fs.statSync(f).isDirectory()) { res.writeHead(404); return res.end('not found'); }
  const h = { 'content-type': types[path.extname(f)] || 'application/octet-stream', 'cache-control': 'no-store', 'access-control-allow-origin': '*', 'cross-origin-resource-policy': 'cross-origin' };
  if (f.endsWith('.html')) {
    h['content-security-policy'] = 'sandbox allow-scripts allow-pointer-lock';
    const html = fs.readFileSync(f, 'utf8').replace(/<head>/i, (m) => m + FAULT_JS(srv.fault));
    res.writeHead(200, h);
    return res.end(html);
  }
  if (f.endsWith('.wasm') && srv.wasm !== 'normal') {
    const mode = srv.wasm;
    if (mode === 'cut-once') srv.wasm = 'normal';
    res.writeHead(200, h);
    const s = fs.createReadStream(f, { start: 0, end: 200 * 1024 });
    s.on('end', () => { if (mode !== 'stall') setTimeout(() => req.socket.destroy(), 50); /* stall: keep it open, send nothing */ });
    return s.pipe(res, { end: false });
  }
  res.writeHead(200, h);
  fs.createReadStream(f).pipe(res);
});
server.keepAliveTimeout = 1000;
await new Promise((ok) => server.listen(PORT, '127.0.0.1', ok));
const BASE = `http://127.0.0.1:${PORT}`;

// ---------- The browser ----------

const chrome = await startChrome({ width: 1280, height: 800, prefix: 'evani-loadfail-' });
const { cdp } = chrome;
const { targetId } = await cdp.send('Target.createTarget', { url: 'about:blank' });
const { sessionId } = await cdp.send('Target.attachToTarget', { targetId, flatten: true });
const s = (m, p, ms) => cdp.send(m, p, sessionId, ms);
await s('Page.enable');
await s('Runtime.enable');
const size = (z) => s('Emulation.setDeviceMetricsOverride', { width: z.width, height: z.height, deviceScaleFactor: z.dpr, mobile: z.mobile });
const evaluate = async (expression) => {
  const r = await s('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true });
  if (r.exceptionDetails) throw new Error('page: ' + (r.exceptionDetails.exception?.description ?? r.exceptionDetails.text));
  return r.result.value;
};
// The state the game's page posts (in a frame) or keeps (top level). Nothing while the page
// `open` is leaving is still there: Page.navigate returns before the new document replaces it.
const read = () => evaluate('window.__evaniLeaving ? { state: null, logs: [], store: null } : ' + (TOP
  ? '(() => { const q = window.__evaniTest || []; const st = [...q].reverse().find((m) => m.state); return { state: st ? st.state : null, logs: q.filter((m) => m.log).map((m) => m.log), store: null }; })()'
  : '({ state: window.__s && __s.state, logs: (window.__s && __s.logs) || [], store: window.__s && __s.store })'));
const command = (c) => evaluate(TOP ? `window.postMessage({ evaniTestDo: ${JSON.stringify(c)} }, '*')` : `__do(${JSON.stringify(c)})`);
const open = async (store) => {
  srv.hits = {};
  const url = TOP ? `${BASE}/index.html` : `${BASE}/host.html${store ? '?store=' + encodeURIComponent(store) : ''}`;
  // Mark the page being left, so a read before the new one arrives never sees the last scenario's game.
  await evaluate('window.__evaniLeaving = true').catch(() => {});
  await s('Page.navigate', { url });
  return Date.now();
};
const until = async (test, ms) => {
  const end = Date.now() + ms;
  let last = null;
  while (Date.now() < end) {
    last = await read().catch(() => null);
    if (last && last.state && test(last.state, last)) return last;
    await sleep(250);
  }
  return last;
};
const wasmHits = () => Object.entries(srv.hits).filter(([k]) => k.endsWith('.wasm')).reduce((a, [, v]) => a + v, 0);
const shoot = async (name) => {
  if (!SHOTS) return [];
  const files = [];
  for (const z of SIZES) {
    await size(z);
    await sleep(600);
    const st = (await read().catch(() => null))?.state;
    const { data } = await s('Page.captureScreenshot', { format: 'png' });
    const file = path.join(OUT, `${name}-${z.name}.png`);
    fs.writeFileSync(file, Buffer.from(data, 'base64'));
    files.push({ file, size: z.name, fits: st ? st.fits : null });
  }
  await size(SIZES[0]);
  return files;
};

// ---------- The scenarios ----------

const results = [];
const expectFail = (code, title) => async (r) => {
  const st = r && r.state;
  const ok = !!(st && st.fail === code && st.shown && st.msg && st.msg.trim().length > 20);
  return { ok, why: ok ? `"${st.title}": ${st.msg.slice(0, 160)}` : `wanted a "${code}" reason screen; got ${JSON.stringify(st).slice(0, 300)}`, title };
};
const loaded = (st) => st.started && st.ready && !st.fail;
const failedAny = (st) => !!st.fail;

async function scenario(name, run) {
  if (!ONLY.includes(name)) return;
  srv.fault = '';
  srv.wasm = 'normal';
  const t0 = Date.now();
  let r;
  try {
    r = await run();
  } catch (e) {
    r = { ok: false, why: 'the scenario broke: ' + e.message };
  }
  r.name = name;
  r.secs = +((Date.now() - t0) / 1000).toFixed(1);
  if (r.ok && r.shoot) r.shots = await shoot(name);
  if (r.shots && r.shots.some((x) => x.fits === false)) { r.ok = false; r.why += ' | does not fit at ' + r.shots.filter((x) => x.fits === false).map((x) => x.size).join(', '); }
  delete r.shoot;
  results.push(r);
  console.log(`${r.ok ? 'PASS' : 'FAIL'} ${name} (${r.secs} s): ${r.why}`);
}

await scenario('normal', async () => {
  const t = await open();
  const r = await until(loaded, 90000);
  const ms = Date.now() - t;
  const tier = (r?.logs || []).find((l) => /tier warm-up picked|tier: .* \(saved\)/.test(l)) || '';
  const ok = !!(r && loaded(r.state));
  return { ok, ms, tier, why: ok ? `started and ready in ${(ms / 1000).toFixed(1)} s; ${tier || 'no tier line yet'}; wasm downloads: ${wasmHits()}` : 'did not load: ' + JSON.stringify(r?.state), shoot: ok };
});

await scenario('retry', async () => {
  srv.wasm = 'cut-once';
  await open();
  const r = await until((st) => loaded(st) || failedAny(st), 90000);
  const ok = !!(r && loaded(r.state)) && wasmHits() >= 2;
  return { ok, why: ok ? `the first download broke, the retry loaded the game (wasm requests: ${wasmHits()})` : `wasm requests ${wasmHits()}, state ${JSON.stringify(r?.state)}` };
});

await scenario('cut', async () => {
  srv.wasm = 'cut';
  await open();
  const r = await until(failedAny, 60000);
  const v = await expectFail('dropped')(r);
  v.ok = v.ok && wasmHits() >= 2;
  v.why += ` (wasm requests: ${wasmHits()}: one retry)`;
  return { ...v, shoot: v.ok };
});

await scenario('again', async () => {
  srv.wasm = 'cut';
  await open();
  const r1 = await until(failedAny, 60000);
  if (!r1 || r1.state.fail !== 'dropped') return { ok: false, why: 'no failure screen to press Try again on' };
  srv.wasm = 'normal';
  await command('again');
  const r = await until(loaded, 90000);
  const ok = !!(r && loaded(r.state));
  return { ok, why: ok ? 'Try again reloaded the game and it started' : 'after Try again: ' + JSON.stringify(r?.state) };
});

await scenario('stall', async () => {
  srv.wasm = 'stall';
  await open();
  const r = await until(failedAny, 75000);
  const v = await expectFail('stalled')(r);
  v.ok = v.ok && wasmHits() >= 2;
  v.why += ` (wasm requests: ${wasmHits()})`;
  return { ...v, shoot: v.ok };
});

for (const [name, code] of [['no-webgpu', 'no-webgpu'], ['no-adapter', 'no-adapter'], ['device-refused', 'device-refused'], ['device-limit', 'device-refused'], ['crash', 'crash'], ['memory', 'memory']]) {
  await scenario(name, async () => {
    srv.fault = name;
    await open();
    const r = await until(failedAny, 60000);
    const v = await expectFail(code)(r);
    if (name === 'device-limit') v.ok = v.ok && /maxTextureDimension2D/.test(r.state.msg || '');
    return { ...v, shoot: v.ok };
  });
}

await scenario('device-lost', async () => {
  await open();
  const r0 = await until(loaded, 90000);
  if (!r0 || !loaded(r0.state)) return { ok: false, why: 'did not load first' };
  await command('lose');
  const r1 = await until((st) => st.lost === '1', 10000);
  await sleep(3000);
  const back = (await read()).state;
  const recovered = !back.fail && back.lost === '1';
  await command('lose');
  const r = await until(failedAny, 15000);
  const v = await expectFail('device-lost')(r);
  v.ok = v.ok && recovered && !!r1;
  v.why = (recovered ? 'recovered from the first loss; ' : 'did not recover from the first loss; ') + v.why;
  return { ...v, shoot: v.ok };
});

await scenario('gpu-memory', async () => {
  await open();
  const r0 = await until(loaded, 90000);
  if (!r0 || !loaded(r0.state)) return { ok: false, why: 'did not load first' };
  await command('oom');
  const r1 = await until((st, all) => all.logs.some((l) => /stepped down to tier/.test(l)), 10000);
  const stepped = !!r1;
  await sleep(1500);
  await command('oom');
  const r = await until(failedAny, 15000);
  const v = await expectFail('gpu-memory')(r);
  v.ok = v.ok && stepped;
  v.why = (stepped ? 'first stepped down to the lowest tier; ' : 'did not step down first; ') + v.why;
  return { ...v, shoot: v.ok };
});

await scenario('store', async () => {
  if (TOP) return { ok: true, why: 'skipped (--top: no host page)' };
  // 1. First visit, nothing saved: the warm-up starts at the middle tier.
  await open();
  const r1 = await until((st, all) => all.logs.some((l) => /tier warm-up picked/.test(l)) && all.store, 30000);
  const picked = (r1?.logs || []).find((l) => /tier warm-up picked/.test(l)) || '';
  const store1 = r1?.store;
  const startedMiddle = /picked (medium|low|lite)\b/.test(picked) && !/ultra|high/.test(picked.split('(work:')[1] || '');
  if (!store1) return { ok: false, why: 'the game never handed its settings to the host page: ' + picked };
  // 1b. A reload of the frame alone (Try again, a crash; no host help, no hash): kept in window.name.
  await evaluate('__s.logs = []');
  await command('reload');
  const r1b = await until((st, all) => all.logs.some((l) => /tier: .* \(saved\)|tier warm-up/.test(l)), 30000);
  const line1b = (r1b?.logs || []).find((l) => /tier: .* \(saved\)|tier warm-up/.test(l)) || '';
  // 2. Next visit: the host hands back what it kept: no warm-up, the kept tier.
  const kept = JSON.parse(store1);
  const key = Object.keys(kept).find((k) => k.endsWith(':render.tier'));
  await open(store1);
  const r2 = await until((st, all) => all.logs.some((l) => /tier: .* \(saved\)|tier warm-up/.test(l)), 30000);
  const line2 = (r2?.logs || []).find((l) => /tier: .* \(saved\)|tier warm-up/.test(l)) || '';
  // 3. The player chose another tier (Low) last time: kept on the next visit.
  const chosen = JSON.stringify({ ...kept, [key]: 'low' });
  await open(chosen);
  const r3 = await until((st, all) => all.logs.some((l) => /tier: .* \(saved\)|tier warm-up/.test(l)), 30000);
  const line3 = (r3?.logs || []).find((l) => /tier: .* \(saved\)|tier warm-up/.test(l)) || '';
  // 4. What the host handed in is kept in the frame too (window.name), for a reload of the frame alone.
  const nameKept = !!(r3?.state?.name || '').includes('render.tier');
  const ok = startedMiddle && /\(saved\)/.test(line1b) && /\(saved\)/.test(line2) && /tier: low \(saved\)/.test(line3) && nameKept;
  return { ok, why: `first visit: "${picked}"; the frame reloaded alone: "${line1b}"; next visit with the host's copy: "${line2}"; after choosing low: "${line3}"; the host's copy also kept in the frame: ${nameKept}; the host kept: ${store1}` };
});

await chrome.stop();
server.close();
const passed = results.every((r) => r.ok);
fs.writeFileSync(path.join(OUT, 'results.json'), JSON.stringify({ dist: DIST, framed: !TOP, passed, results }, null, 1));
console.log(`${passed ? 'all passed' : 'FAILED'}: ${results.filter((r) => r.ok).length}/${results.length} (results in ${path.join(OUT, 'results.json')})`);
process.exit(passed ? 0 : 1);
