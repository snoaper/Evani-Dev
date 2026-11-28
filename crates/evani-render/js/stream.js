// Evani.Dev's `stream` shim (feature `models`, S3-4). The wasm
// side (src/model/stream.rs) decides what to fetch, in which order and for
// which tier; this file only does what needs the browser. Cache Storage is
// keyed by content hash under one shared name, so a file two games share is
// stored once. navigator.storage.persist() is asked only on Chromium
// browsers (S3-0: they never show a prompt; Firefox can), once.
let open;
let asked;
let noted;
// Cache Storage throws a SecurityError when it is read from a sandboxed
// frame without allow-same-origin (every published game runs in one). Any
// failure turns the cache off: models then stream plain, uncached.
const off = (e) => {
  if (!noted) {
    noted = 1;
    try {
      console.info('evani: model cache unavailable, streaming without it (' + (e && e.name ? e.name : e) + ')');
    } catch (_) {}
  }
  return null;
};
const store = () => {
  if (!open) {
    try {
      open = typeof caches !== 'undefined' && caches ? caches.open('evani-stream').catch(off) : Promise.resolve(null);
    } catch (e) {
      open = Promise.resolve(off(e));
    }
  }
  return open;
};
const key = (k) => new Request('/.evani-stream/' + k);
export async function cache_get(k) {
  try {
    const c = await store();
    const r = c && (await c.match(key(k)).catch(() => null));
    return r ? new Uint8Array(await r.arrayBuffer()) : undefined;
  } catch (e) {
    off(e);
    return undefined;
  }
}
export function cache_put(k, b) {
  try {
    b = b.slice();
    store()
      .then((c) => c && c.put(key(k), new Response(b)).catch(() => {}))
      .catch(() => {});
  } catch (e) {
    off(e);
  }
  try {
    if (!asked && navigator.userAgentData && navigator.storage && navigator.storage.persist) {
      asked = 1;
      navigator.storage.persist().catch(() => {});
    }
  } catch (_) {}
}
// A file that stops sending bytes for this long counts as stalled; a broken or
// stalled file is tried once more after RETRY_MS (the start-up script's numbers,
// tools/evani-guide/loader/evani-start.js).
const STALL_MS = 20000;
const RETRY_MS = 1500;
async function once(u, o, n, low) {
  const ctl = typeof AbortController === 'function' ? new AbortController() : null;
  let last = Date.now();
  let stalled = false;
  const dog = setInterval(() => {
    if (Date.now() - last > STALL_MS) { stalled = true; if (ctl) ctl.abort(); }
  }, 1000);
  try {
    const r = await fetch(u, { headers: o < 0 ? {} : { Range: `bytes=${o}-${o + n - 1}` }, priority: low ? 'low' : 'auto', signal: ctl ? ctl.signal : undefined });
    if (!r.ok) throw `${u}: HTTP ${r.status}`;
    last = Date.now();
    let b;
    const rd = r.body && r.body.getReader ? r.body.getReader() : null;
    if (rd) {
      const parts = [];
      let len = 0;
      for (;;) {
        const { done, value } = await rd.read();
        if (done) break;
        last = Date.now();
        parts.push(value);
        len += value.length;
      }
      b = new Uint8Array(len);
      let at = 0;
      for (const p of parts) { b.set(p, at); at += p.length; }
    } else {
      b = new Uint8Array(await r.arrayBuffer());
    }
    return o >= 0 && r.status == 200 ? b.slice(o, o + n) : b;
  } catch (e) {
    if (stalled) throw `${u}: stalled (no bytes for ${STALL_MS / 1000} s)`;
    throw typeof e === 'string' ? e : `${u}: ${(e && e.message) || e}`;
  } finally {
    clearInterval(dog);
  }
}
export async function get(u, o, n, low) {
  try {
    return await once(u, o, n, low);
  } catch (e) {
    if (/HTTP (404|410)\b/.test(e)) throw e; // not there: trying again will not help
    await new Promise((ok) => setTimeout(ok, RETRY_MS));
    return once(u, o, n, low);
  }
}
