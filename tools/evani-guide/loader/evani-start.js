// evani-smooth-start
// The smooth start (README "Loading screen", docs/PUBLISHING.md): the engine's start-up script, written into every
// page the engine builds in place of Trunk's bootstrap (tools/evani-guide/src/loader.rs smooth_boot, and
// tools/smooth-bootstrap.mjs for a folder built elsewhere). One source: this file.
// - The game's script and wasm are fetched and compiled at once (off the main thread), but the engine starts only
//   after the loader's logo has landed, and the loader is held until frames flow, so it fades to the game.
// - A download that breaks, or stalls (no bytes for STALL_MS), is tried once more after RETRY_MS. If that fails too,
//   the player sees why, with a Try again button, never an empty page (window.EvaniFail).
// - A crash (a wasm trap, out of memory) during or after start-up shows the same kind of screen.
const jsUrl = '__EVANI_JS__';
const wasmUrl = '__EVANI_WASM__';
const STALL_MS = 20000;
const RETRY_MS = 1500;
const loader = window.EvaniLoader;
const note = (t) => { try { if (loader && loader.note) loader.note(t); } catch (e) { /* an older loader */ } };
// The reason screen: the standard loader's own (v3 defines EvaniFail) or, without it, a plain one in its colours.
if (typeof window.EvaniFail !== 'function') {
  window.EvaniFail = (o) => {
    const d = document;
    if (d.getElementById('evani-message')) return;
    const box = d.createElement('div');
    box.id = 'evani-message';
    box.setAttribute('role', 'alert');
    box.style.cssText = 'position:fixed;inset:0;z-index:2147483647;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:14px;padding:24px;box-sizing:border-box;overflow:auto;background:#fff4d6;color:#111;text-align:center;font:600 clamp(15px,1.6vw,18px)/1.45 "Segoe UI",system-ui,-apple-system,Roboto,sans-serif';
    const add = (tag, text, css) => { const n = d.createElement(tag); n.textContent = text; n.style.cssText = css; box.appendChild(n); return n; };
    add('h1', o.title, 'margin:0;max-width:20em;font:clamp(24px,4vw,40px)/1.1 "Arial Black","Segoe UI Black",Impact,sans-serif;overflow-wrap:anywhere');
    add('p', o.reason, 'margin:0;max-width:34em');
    if (o.details) add('p', o.details, 'margin:0;max-width:44em;font:500 13px/1.4 ui-monospace,Consolas,monospace;color:#4a4a4a;overflow-wrap:anywhere');
    if (o.retry !== false) {
      const b = add('button', 'Try again', 'margin-top:6px;padding:10px 28px;border:3px solid #111;border-radius:999px;background:#ff4fa3;color:#111;font:800 18px/1.2 "Segoe UI",system-ui,sans-serif;cursor:pointer;box-shadow:4px 4px 0 #111');
      b.type = 'button';
      b.onclick = () => location.reload();
    }
    (d.body || d.documentElement).appendChild(box);
    d.documentElement.setAttribute('data-evani-fail', o.code || 'stopped');
  };
}
const failed = (o) => { try { window.EvaniFail(o); } catch (e) { console.error('evani: could not show the reason', e); } };
const file = (u) => String(u).split('?')[0].split('/').pop();
// What went wrong while downloading ({ stalled } | { status } | { error }), in words a player understands.
const why = (e) => {
  if (e.stalled) return { code: 'stalled', reason: 'The download stopped responding. Your connection may be slow or busy: try again in a moment.' };
  if (e.status) return { code: 'http', reason: e.status === 404 ? 'The game’s files were not found on the server (error 404). Try again later.' : 'The server did not send the game’s files (error ' + e.status + '). Try again in a moment.' };
  if (e.error instanceof WebAssembly.CompileError) return { code: 'damaged', reason: 'The game’s files arrived damaged. Try again.' };
  if (navigator.onLine === false) return { code: 'offline', reason: 'Your device is offline. Connect to the internet, then try again.' };
  return { code: 'dropped', reason: 'The connection dropped while the game was downloading. Check your connection, then try again.' };
};
// One try at the game's script and wasm, watched: no bytes for STALL_MS ends it.
const fetchOnce = (n) => new Promise((resolve, reject) => {
  const ctl = typeof AbortController === 'function' ? new AbortController() : null;
  let last = performance.now();
  let what = jsUrl;
  const bump = () => { last = performance.now(); };
  const dog = setInterval(() => {
    if (performance.now() - last < STALL_MS) return;
    clearInterval(dog);
    if (ctl) ctl.abort();
    reject({ stalled: true, what });
  }, 1000);
  const again = (u) => (n ? u + (u.includes('?') ? '&' : '?') + 'evani-retry=' + n : u);
  (async () => {
    const glue = await import(again(jsUrl));
    bump();
    what = wasmUrl;
    const res = await fetch(again(wasmUrl), ctl ? { signal: ctl.signal } : {});
    if (!res.ok) return Promise.reject({ status: res.status, what });
    bump();
    let body = res;
    if (res.body && typeof TransformStream === 'function') {
      body = new Response(res.body.pipeThrough(new TransformStream({ transform(c, out) { bump(); out.enqueue(c); } })), { headers: { 'content-type': 'application/wasm' } });
    }
    const module = WebAssembly.compileStreaming
      ? await WebAssembly.compileStreaming(body)
      : await WebAssembly.compile(await body.arrayBuffer());
    return { glue, module };
  })().then(
    (r) => { clearInterval(dog); resolve(r); },
    (e) => { clearInterval(dog); reject(e && e.what ? e : { error: e, what }); }
  );
});
// Two tries, RETRY_MS apart; then the reason (thrown).
const download = async () => {
  for (let n = 0; ; n++) {
    try {
      return await fetchOnce(n);
    } catch (e) {
      const r = why(e);
      console.error('evani: downloading ' + file(e.what) + ' failed (' + r.code + ', try ' + (n + 1) + ' of 2)', e.error || e);
      if (n >= 1) throw Object.assign(r, { title: 'Couldn’t load the game', details: file(e.what) + ' · ' + r.code + ' · tried twice' });
      note('The download had a hiccup. Trying again…');
      await new Promise((ok) => setTimeout(ok, RETRY_MS));
    }
  }
};
// A crash: a wasm trap (a panic or running out of memory inside the game) or a failed start.
let memory = null;
const crashed = (e) => {
  let oom = /memory/i.test(String(e && e.message)) || e instanceof RangeError;
  if (!oom && memory) { try { memory.grow(16); } catch (x) { oom = true; } }
  failed(oom
    ? { code: 'memory', title: 'Out of memory', reason: 'This device ran out of memory for the game. Close other tabs and apps, then try again.', details: String(e && e.message || e) }
    : { code: 'crash', title: 'The game stopped', reason: 'Something went wrong inside the game and it had to stop. Try again; if it keeps happening, tell the game’s maker.', details: String(e && e.message || e) });
};
const wasmError = (e) => e instanceof WebAssembly.RuntimeError || e instanceof WebAssembly.LinkError || e instanceof WebAssembly.CompileError;
addEventListener('error', (ev) => { if (wasmError(ev.error)) crashed(ev.error); });
addEventListener('unhandledrejection', (ev) => { if (wasmError(ev.reason)) crashed(ev.reason); });
const loading = download();
loading.catch(() => {}); // seen below, after the logo has landed
const release = loader && loader.landed && loader.hold ? loader.hold() : null;
const start = async () => {
  if (release) await loader.landed;
  let got;
  try {
    got = await loading;
  } catch (r) {
    return failed(r);
  }
  let wasm;
  try {
    wasm = await got.glue.default({ module_or_path: got.module });
  } catch (e) {
    console.error('evani: the game stopped while starting', e);
    return crashed(e);
  }
  memory = wasm && wasm.memory;
  window.wasmBindings = got.glue;
  dispatchEvent(new CustomEvent("TrunkApplicationStarted", {detail: {wasm}}));
  if (release) {
    await new Promise((done) => {
      const began = performance.now();
      let last = began;
      let smooth = 0;
      const step = (t) => {
        smooth = t - last < 34 ? smooth + 1 : 0;
        last = t;
        if ((smooth >= 5 && t - began > 400) || t - began > 4000) done();
        else requestAnimationFrame(step);
      };
      requestAnimationFrame(step);
      setTimeout(done, 4500);
    });
  }/*__EVANI_BOOT_WAIT__*/
};
try {
  await start();
} finally {
  if (release) release();
}
