// Tests for big DevTools messages (tools/bench-runner/chrome.mjs and tools/live-check/cdp-socket.mjs).
// Run with `node --test tools/bench-runner/chrome-large.test.mjs`.
//
// The fault: Node's built-in WebSocket refuses any message that unpacks to more than 4 MiB, so a
// screenshot PNG over about 3.1 MB (6.3 MB base64 at 1672x941 of noise) cut the connection with
// "browser connection closed". Two groups here:
//   1. a headless Chrome shoots a canvas of seeded noise (incompressible, so the PNG is big) at
//      1672x941 and 2560x1440 through startChrome and checks the PNG's size and pixels. Skipped, with
//      a message, when no Chrome is installed. 3840x2160 too when EVANI_TEST_4K=1.
//   2. no browser: a tiny WebSocket server on 127.0.0.1 sends big, fragmented, pinged and oversized
//      messages to the client, and the client's plain error for a message over its limit is checked.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import http from 'node:http';
import net from 'node:net';
import { createHash } from 'node:crypto';
import { mkdirSync, mkdtempSync, rmSync } from 'node:fs';
import { inflateSync } from 'node:zlib';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { Cdp, findChrome, startChrome } from './chrome.mjs';
import { CdpSocket } from '../live-check/cdp-socket.mjs';

const HERE = dirname(fileURLToPath(import.meta.url));
// Scratch files stay inside the project (SAFE-05): .evani/tmp/capture-large of the checkout.
const SCRATCH = join(HERE, '..', '..', '.evani', 'tmp', 'capture-large');
mkdirSync(SCRATCH, { recursive: true });
const MAX_B64 = 4 * 1024 * 1024; // undici's decompressed-message limit

// ---- seeded noise (same generator in the page and here) ----
function noiseBytes(w, h) {
  const a = new Uint8Array(w * h * 4);
  let s = 0x12345678;
  for (let i = 0; i < a.length; i += 4) {
    s ^= s << 13; s >>>= 0; s ^= s >>> 17; s ^= s << 5; s >>>= 0;
    a[i] = s & 255; a[i + 1] = (s >>> 8) & 255; a[i + 2] = (s >>> 16) & 255; a[i + 3] = 255;
  }
  return a;
}
const NOISE_PAGE = (w, h) => `<!doctype html><body style="margin:0;background:#000"><canvas id=c width=${w} height=${h} style="display:block"></canvas><script>
const c=document.getElementById('c'),x=c.getContext('2d'),d=x.createImageData(${w},${h}),a=d.data;let s=0x12345678;
for(let i=0;i<a.length;i+=4){s^=s<<13;s>>>=0;s^=s>>>17;s^=s<<5;s>>>=0;a[i]=s&255;a[i+1]=(s>>>8)&255;a[i+2]=(s>>>16)&255;a[i+3]=255}
x.putImageData(d,0,0);window.__done=1;</script>`;

// ---- a minimal PNG reader: 8-bit RGB or RGBA, non-interlaced, every filter ----
function readPng(buf) {
  assert.deepEqual([...buf.subarray(0, 8)], [137, 80, 78, 71, 13, 10, 26, 10], 'not a PNG');
  let at = 8, width = 0, height = 0, ch = 0;
  const idat = [];
  while (at < buf.length) {
    const len = buf.readUInt32BE(at), type = buf.toString('latin1', at + 4, at + 8);
    const body = buf.subarray(at + 8, at + 8 + len);
    if (type === 'IHDR') {
      width = body.readUInt32BE(0); height = body.readUInt32BE(4);
      assert.equal(body[8], 8, 'bit depth');
      assert.equal(body[12], 0, 'interlaced');
      ch = { 2: 3, 6: 4 }[body[9]];
      assert.ok(ch, 'colour type ' + body[9]);
    } else if (type === 'IDAT') idat.push(body);
    else if (type === 'IEND') break;
    at += 12 + len;
  }
  const raw = inflateSync(Buffer.concat(idat));
  const stride = width * ch;
  const px = Buffer.alloc(stride * height);
  for (let y = 0; y < height; y++) {
    const f = raw[y * (stride + 1)], src = y * (stride + 1) + 1, dst = y * stride;
    for (let i = 0; i < stride; i++) {
      const x = raw[src + i];
      const a = i >= ch ? px[dst + i - ch] : 0;
      const b = y ? px[dst - stride + i] : 0;
      const c = y && i >= ch ? px[dst - stride + i - ch] : 0;
      let v;
      if (f === 0) v = x;
      else if (f === 1) v = x + a;
      else if (f === 2) v = x + b;
      else if (f === 3) v = x + ((a + b) >> 1);
      else {
        const p = a + b - c, pa = Math.abs(p - a), pb = Math.abs(p - b), pc = Math.abs(p - c);
        v = x + (pa <= pb && pa <= pc ? a : pb <= pc ? b : c);
      }
      px[dst + i] = v & 255;
    }
  }
  return { width, height, ch, px };
}

// ---- 1. the browser ----
async function shootNoise(w, h) {
  const srv = http.createServer((q, r) => { r.writeHead(200, { 'content-type': 'text/html' }); r.end(NOISE_PAGE(w, h)); });
  await new Promise((ok) => srv.listen(0, '127.0.0.1', ok));
  const dir = mkdtempSync(join(SCRATCH, 'run-'));
  const prevTemp = [process.env.TEMP, process.env.TMP];
  process.env.TEMP = process.env.TMP = dir; // the browser's profile goes in our scratch folder (os.tmpdir() reads these at call time on Windows)
  let chrome;
  try {
    chrome = await startChrome({ width: w, height: h, prefix: 'evani-large-' });
    const { cdp } = chrome;
    const { targetId } = await cdp.send('Target.createTarget', { url: 'about:blank' });
    const { sessionId: s } = await cdp.send('Target.attachToTarget', { targetId, flatten: true });
    const send = (m, p) => cdp.send(m, p, s, 120000);
    await send('Page.enable');
    await send('Emulation.setDeviceMetricsOverride', { width: w, height: h, deviceScaleFactor: 1, mobile: false });
    await send('Page.navigate', { url: `http://127.0.0.1:${srv.address().port}/` });
    for (let i = 0; i < 100; i++) {
      const r = await send('Runtime.evaluate', { expression: 'window.__done === 1', returnByValue: true });
      if (r.result.value) break;
      await new Promise((r2) => setTimeout(r2, 100));
    }
    const shot = await send('Page.captureScreenshot', { format: 'png' });
    return { b64: shot.data.length, png: Buffer.from(shot.data, 'base64') };
  } finally {
    if (chrome) await chrome.stop();
    srv.close();
    [process.env.TEMP, process.env.TMP] = prevTemp;
    try { rmSync(dir, { recursive: true, force: true }); } catch { /* leftovers are harmless */ }
  }
}

const haveChrome = !!findChrome();
const sizes = [[1672, 941], [2560, 1440], ...(process.env.EVANI_TEST_4K === '1' ? [[3840, 2160]] : [])];
for (const [w, h] of sizes) {
  test(`a ${w}x${h} screenshot of incompressible noise comes through chrome.mjs whole and exact`, { skip: haveChrome ? false : 'no Chrome, Edge or headless shell found (set EVANI_CHROME): the browser shot test was skipped', timeout: 240000 }, async () => {
    const { b64, png } = await shootNoise(w, h);
    assert.ok(b64 > MAX_B64, `the answer (${b64} base64 chars) must be over undici's ${MAX_B64}-byte limit or this test proves nothing`);
    const img = readPng(png);
    assert.equal(img.width, w);
    assert.equal(img.height, h);
    const want = noiseBytes(w, h);
    // Corners, edges, the middle and a spread of other pixels: every channel exact.
    const pts = [[0, 0], [w - 1, 0], [0, h - 1], [w - 1, h - 1], [w >> 1, h >> 1], [1, 1], [w - 2, h - 2], [w >> 2, h >> 1], [(w * 3) >> 2, (h * 3) >> 2], [17, h - 40], [w - 33, 23]];
    for (const [x, y] of pts) {
      for (let c = 0; c < 3; c++) {
        assert.equal(img.px[(y * w + x) * img.ch + c], want[(y * w + x) * 4 + c], `pixel ${x},${y} channel ${c}`);
      }
    }
    // And a whole-image check: a wrong tile, seam or scale shows up as a share of wrong pixels.
    let bad = 0;
    for (let i = 0; i < w * h; i++) {
      if (img.px[i * img.ch] !== want[i * 4] || img.px[i * img.ch + 1] !== want[i * 4 + 1] || img.px[i * img.ch + 2] !== want[i * 4 + 2]) bad++;
    }
    assert.equal(bad, 0, `${bad} of ${w * h} pixels differ from the noise the page drew`);
  });
}

// ---- 2. no browser: a WebSocket server of our own ----
// `serve(handler)`: handler(sock, headers) after the upgrade; helpers write server frames (unmasked).
function frame(opcode, payload, { fin = true } = {}) {
  const n = payload.length;
  const head = n < 126 ? Buffer.from([(fin ? 0x80 : 0) | opcode, n]) : n < 65536 ? Buffer.from([(fin ? 0x80 : 0) | opcode, 126, n >> 8, n & 255]) : (() => { const b = Buffer.alloc(10); b[0] = (fin ? 0x80 : 0) | opcode; b[1] = 127; b.writeBigUInt64BE(BigInt(n), 2); return b; })();
  return Buffer.concat([head, payload]);
}
async function serve(onUpgrade) {
  const socks = new Set();
  const srv = net.createServer((sock) => {
    socks.add(sock);
    sock.on('close', () => socks.delete(sock));
    let head = '';
    sock.on('data', function first(c) {
      head += c.toString('latin1');
      if (!head.includes('\r\n\r\n')) return;
      sock.off('data', first);
      const key = /sec-websocket-key:\s*(.+)/i.exec(head)[1].trim();
      const accept = createHash('sha1').update(key + '258EAFA5-E914-47DA-95CA-C5AB0DC85B11').digest('base64');
      sock.write(`HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: ${accept}\r\n\r\n`);
      onUpgrade(sock, head);
    });
    sock.on('error', () => {});
  });
  await new Promise((ok) => srv.listen(0, '127.0.0.1', ok));
  return { url: `ws://127.0.0.1:${srv.address().port}/devtools/browser/x`, close: () => { srv.close(); for (const k of socks) k.destroy(); } };
}

test('the client offers no compression, so a browser never sends a message undici would refuse', async () => {
  let seen = '';
  const s = await serve((sock, head) => { seen = head; sock.end(); });
  const ws = new CdpSocket(s.url);
  await new Promise((ok) => ws.addEventListener('close', ok, { once: true }));
  s.close();
  assert.ok(!/sec-websocket-extensions/i.test(seen), 'must not offer an extension:\n' + seen);
});

test('a 40 MB answer sent in odd-sized pieces, with a ping and a fragment break, arrives whole', async () => {
  const big = JSON.stringify({ id: 1, result: { data: 'A'.repeat(40 * 1024 * 1024) } });
  const payload = Buffer.from(big);
  const s = await serve((sock) => {
    // two fragments with a ping between them, written in uneven TCP pieces
    const half = payload.length >> 1;
    const all = Buffer.concat([frame(1, payload.subarray(0, half), { fin: false }), frame(9, Buffer.from('hi')), frame(0, payload.subarray(half))]);
    let at = 0, sizes = [1, 3, 70000, 5, 1 << 20, 123457];
    const pump = () => {
      while (at < all.length) {
        const n = sizes[(at >> 7) % sizes.length];
        const ok = sock.write(all.subarray(at, at + n));
        at += n;
        if (!ok) { sock.once('drain', pump); return; }
      }
    };
    pump();
  });
  const ws = new CdpSocket(s.url);
  const msg = await new Promise((ok) => ws.addEventListener('message', (ev) => ok(ev.data), { once: true }));
  ws.close();
  s.close();
  assert.equal(typeof msg, 'string');
  assert.equal(msg.length, big.length);
  assert.equal(JSON.parse(msg).result.data.length, 40 * 1024 * 1024);
});

test('a message over the limit is refused with its size in plain words, not as a lost connection', async () => {
  const s = await serve((sock) => {
    // after the client's first request, answer with a 2 MiB message
    sock.once('data', () => sock.write(frame(1, Buffer.alloc(2 * 1024 * 1024, 0x41))));
  });
  const prev = process.env.EVANI_CDP_MAX_MESSAGE;
  process.env.EVANI_CDP_MAX_MESSAGE = String(1024 * 1024);
  let cdp;
  try {
    cdp = await Cdp.connect(s.url);
  } finally {
    if (prev === undefined) delete process.env.EVANI_CDP_MAX_MESSAGE; else process.env.EVANI_CDP_MAX_MESSAGE = prev;
  }
  const err = await cdp.send('Page.captureScreenshot', {}, undefined, 10000).then(() => null, (e) => e);
  cdp.ws.close();
  s.close();
  assert.ok(err, 'the call must fail');
  assert.match(err.message, /browser connection closed/);
  assert.match(err.message, /2097152 bytes/, err.message);
  assert.match(err.message, /limit of 1048576 bytes/, err.message);
  assert.match(err.message, /1009/, err.message);
});

test('a server that answers a normal call over the Cdp class works end to end', async () => {
  const s = await serve((sock) => {
    let got = Buffer.alloc(0);
    sock.on('data', (c) => {
      got = Buffer.concat([got, c]);
      // client frames are masked; read one small text frame
      if (got.length < 2) return;
      const len = got[1] & 0x7f;
      if (got.length < 6 + len) return;
      const mask = got.subarray(2, 6);
      const body = Buffer.from(got.subarray(6, 6 + len));
      for (let i = 0; i < len; i++) body[i] ^= mask[i & 3];
      const req = JSON.parse(body.toString('utf8'));
      sock.write(frame(1, Buffer.from(JSON.stringify({ id: req.id, result: { echoed: req.method } }))));
    });
  });
  const cdp = await Cdp.connect(s.url);
  const r = await cdp.send('Browser.getVersion');
  cdp.ws.close();
  s.close();
  assert.deepEqual(r, { echoed: 'Browser.getVersion' });
});
