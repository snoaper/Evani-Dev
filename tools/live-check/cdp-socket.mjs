// A small WebSocket client for Chrome's DevTools port, shared by every script that talks
// raw CDP (tools/bench-runner/chrome.mjs and the live-check and picture tools).
//
// Why it exists: Node's built-in WebSocket (undici) always offers `permessage-deflate`
// and then refuses any message that unpacks to more than 4 MiB (a hard-coded default:
// `kDefaultMaxDecompressedSize = 4 * 1024 * 1024` in undici's permessage-deflate.js,
// no option, and the extension header cannot be changed from the page API). A PNG over
// about 3.1 MB becomes a base64 `Page.captureScreenshot` answer over 4 MiB, undici drops
// the socket (it reports close code 1006 after a 1009 of its own) and every pending call
// fails with "browser connection closed". This client offers no extension, so Chrome
// sends plain frames, and it reads them up to a limit of its own (default 1 GiB).
//
// Same surface as the part of WebSocket the scripts use: `addEventListener` /
// `removeEventListener` for open, message (`ev.data`, a string for text frames), close
// (`ev.code`, `ev.reason`, `ev.wasClean`) and error; `onopen` / `onmessage` / `onclose` /
// `onerror`; `send(string)`, `close()`, `readyState`. Node built-ins only.

import { connect } from 'node:net';
import { createHash, randomBytes } from 'node:crypto';

const GUID = '258EAFA5-E914-47DA-95CA-C5AB0DC85B11';
/** Largest single message accepted, in bytes. `EVANI_CDP_MAX_MESSAGE` (bytes) overrides it. */
export const DEFAULT_MAX_MESSAGE = 1024 * 1024 * 1024;
const MiB = (n) => (n / 1048576).toFixed(1) + ' MiB';

export class CdpSocket extends EventTarget {
  static CONNECTING = 0;
  static OPEN = 1;
  static CLOSING = 2;
  static CLOSED = 3;

  /** `url` is `ws://host:port/path`. `maxMessage` is in bytes. */
  constructor(url, { maxMessage = Number(process.env.EVANI_CDP_MAX_MESSAGE) || DEFAULT_MAX_MESSAGE } = {}) {
    super();
    const u = new URL(url);
    if (u.protocol !== 'ws:') throw new Error(`CdpSocket needs a ws:// address, got ${url}`);
    this.url = url;
    this.readyState = 0;
    this.extensions = '';
    this.protocol = '';
    this.maxMessage = maxMessage;
    this.onopen = this.onmessage = this.onclose = this.onerror = null;
    this._head = Buffer.alloc(0); // handshake text, then the start of a frame header
    this._handshook = false;
    this._need = 0; // payload bytes still to read for the current frame
    this._frame = null; // { fin, opcode, masked, mask, maskAt }
    this._parts = []; // payload chunks of the message in progress
    this._partsBytes = 0;
    this._msgOpcode = 0;
    this._closeCode = 1006;
    this._closeReason = '';
    this._closeSent = false;
    this._clean = false;
    this._dispatchedClose = false;
    this._key = randomBytes(16).toString('base64');
    this._sock = connect({ host: u.hostname, port: Number(u.port) || 80 });
    this._sock.setNoDelay(true);
    this._sock.on('connect', () => {
      const path = (u.pathname || '/') + (u.search || '');
      this._sock.write(
        `GET ${path} HTTP/1.1\r\nHost: ${u.host}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n` +
          `Sec-WebSocket-Key: ${this._key}\r\nSec-WebSocket-Version: 13\r\n\r\n`,
      );
    });
    this._sock.on('data', (c) => this._onData(c));
    this._sock.on('error', (e) => {
      if (this._dispatchedClose) return;
      this._closeReason = this._closeReason || String((e && e.message) || e);
      this._emit('error', { message: this._closeReason, error: e });
    });
    this._sock.on('close', () => this._finish());
  }

  _emit(type, props) {
    const ev = new Event(type);
    if (props) Object.assign(ev, props);
    const h = this['on' + type];
    if (typeof h === 'function') {
      try { h.call(this, ev); } catch (e) { queueMicrotask(() => { throw e; }); }
    }
    this.dispatchEvent(ev);
  }

  _finish() {
    if (this._dispatchedClose) return;
    this._dispatchedClose = true;
    this.readyState = 3;
    if (!this._handshook) this._emit('error', { message: 'WebSocket handshake failed' });
    this._emit('close', { code: this._closeCode, reason: this._closeReason, wasClean: this._clean });
  }

  _fail(code, reason) {
    this._closeCode = code;
    this._closeReason = reason;
    this._sendClose(code, reason);
    this._sock.destroy();
    this._finish();
  }

  _onData(chunk) {
    if (!this._handshook) {
      this._head = Buffer.concat([this._head, chunk]);
      const end = this._head.indexOf('\r\n\r\n');
      if (end < 0) {
        if (this._head.length > 65536) this._fail(1002, 'handshake answer too long');
        return;
      }
      const text = this._head.subarray(0, end).toString('latin1');
      const rest = this._head.subarray(end + 4);
      this._head = Buffer.alloc(0);
      const accept = /^sec-websocket-accept:\s*(.+)$/im.exec(text)?.[1]?.trim();
      const want = createHash('sha1').update(this._key + GUID).digest('base64');
      if (!/^HTTP\/1\.1 101/.test(text) || accept !== want) {
        this._closeReason = 'handshake refused: ' + text.split('\r\n')[0];
        this._sock.destroy();
        this._finish();
        return;
      }
      this._handshook = true;
      this.readyState = 1;
      this._emit('open');
      if (rest.length) this._parse(rest);
      return;
    }
    this._parse(chunk);
  }

  // Frames: a header (2 to 14 bytes) then the payload, which is kept as chunks (never
  // re-joined per TCP chunk, so a 40 MB message is not copied over and over).
  _parse(chunk) {
    let buf = chunk;
    while (buf.length && this.readyState !== 3) {
      if (this._need > 0) {
        const take = Math.min(this._need, buf.length);
        this._payload(buf.subarray(0, take));
        buf = buf.subarray(take);
        if (this._need === 0) this._frameDone();
        continue;
      }
      // Need a whole header first.
      this._head = this._head.length ? Buffer.concat([this._head, buf]) : buf;
      buf = Buffer.alloc(0);
      const h = this._head;
      if (h.length < 2) return;
      const b0 = h[0], b1 = h[1];
      let len = b1 & 0x7f, at = 2;
      if (len === 126) {
        if (h.length < 4) return;
        len = h.readUInt16BE(2); at = 4;
      } else if (len === 127) {
        if (h.length < 10) return;
        len = Number(h.readBigUInt64BE(2)); at = 10;
      }
      const masked = (b1 & 0x80) !== 0;
      if (masked) {
        if (h.length < at + 4) return;
        this._mask = h.subarray(at, at + 4);
        at += 4;
      }
      this._frame = { fin: (b0 & 0x80) !== 0, opcode: b0 & 0x0f, masked, len, got: 0 };
      const opcode = this._frame.opcode;
      const isControl = opcode >= 8;
      const sizeAfter = (isControl ? 0 : this._partsBytes) + len;
      if (b0 & 0x70) { this._fail(1002, 'a frame used a reserved bit (an extension nobody asked for)'); return; }
      if (sizeAfter > this.maxMessage) {
        const why = `the browser sent a message of ${sizeAfter} bytes (${MiB(sizeAfter)}), over this client's limit of ${this.maxMessage} bytes (${MiB(this.maxMessage)}; EVANI_CDP_MAX_MESSAGE raises it)`;
        this._fail(1009, why);
        return;
      }
      buf = h.subarray(at);
      this._head = Buffer.alloc(0);
      this._need = len;
      if (len === 0) this._frameDone();
    }
  }

  _payload(piece) {
    let p = piece;
    if (this._frame.masked) {
      p = Buffer.from(piece);
      for (let i = 0; i < p.length; i++) p[i] ^= this._mask[(this._frame.got + i) & 3];
    }
    this._frame.got += piece.length;
    this._need -= piece.length;
    if (this._frame.opcode >= 8) this._ctl = this._ctl ? Buffer.concat([this._ctl, p]) : p;
    else {
      this._parts.push(p);
      this._partsBytes += p.length;
    }
  }

  _frameDone() {
    const { fin, opcode } = this._frame;
    this._frame = null;
    if (opcode >= 8) {
      const body = this._ctl || Buffer.alloc(0);
      this._ctl = null;
      if (opcode === 8) {
        if (body.length >= 2) {
          this._closeCode = body.readUInt16BE(0);
          this._closeReason = body.subarray(2).toString('utf8');
        } else this._closeCode = 1005;
        this._clean = true;
        this._sendClose(this._closeCode === 1005 ? 1000 : this._closeCode, '');
        this._sock.end();
      } else if (opcode === 9) this._write(0xa, body);
      return;
    }
    if (opcode !== 0) this._msgOpcode = opcode;
    if (!fin) return;
    const whole = this._parts.length === 1 ? this._parts[0] : Buffer.concat(this._parts, this._partsBytes);
    this._parts = [];
    this._partsBytes = 0;
    this._emit('message', { data: this._msgOpcode === 1 ? whole.toString('utf8') : whole });
  }

  _write(opcode, payload) {
    if (this._sock.destroyed || !this._sock.writable) return;
    const n = payload.length;
    const head = n < 126 ? Buffer.alloc(6) : n < 65536 ? Buffer.alloc(8) : Buffer.alloc(14);
    head[0] = 0x80 | opcode;
    let at = 2;
    if (n < 126) head[1] = 0x80 | n;
    else if (n < 65536) { head[1] = 0x80 | 126; head.writeUInt16BE(n, 2); at = 4; }
    else { head[1] = 0x80 | 127; head.writeBigUInt64BE(BigInt(n), 2); at = 10; }
    const mask = randomBytes(4);
    mask.copy(head, at);
    const body = Buffer.from(payload);
    for (let i = 0; i < n; i++) body[i] ^= mask[i & 3];
    this._sock.write(Buffer.concat([head, body]));
  }

  _sendClose(code, reason) {
    if (this._closeSent) return;
    this._closeSent = true;
    const r = Buffer.from(String(reason).slice(0, 100), 'utf8');
    const body = Buffer.alloc(2 + r.length);
    body.writeUInt16BE(code, 0);
    r.copy(body, 2);
    this._write(8, body);
  }

  send(data) {
    if (this.readyState !== 1) throw new Error('WebSocket is not open');
    this._write(1, Buffer.from(String(data), 'utf8'));
  }

  close(code = 1000) {
    if (this.readyState >= 2) return;
    this.readyState = 2;
    this._closeCode = code;
    this._sendClose(code, '');
    // Chrome answers with its own close frame; do not wait forever for it.
    const t = setTimeout(() => this._sock.destroy(), 2000);
    t.unref();
  }
}
