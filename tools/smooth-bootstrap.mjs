// Packaging step for a folder built outside cargo xtask (docs/PUBLISHING.md; a Trunk game in its own
// repository runs it as a post_build hook): swaps the Trunk bootstrap in <folder>/index.html for the engine's
// smooth start, the same text `cargo xtask build` writes (evani_guide::loader::with_smooth_start, one source:
// tools/evani-guide/loader/evani-start.js). The smooth start downloads with a stall limit and one retry, and
// shows the reason with a Try again button when a game cannot load or crashes.
//   node smooth-bootstrap.mjs publish/kart-racer publish/match-3 ...
// Safe to run twice. Only the inline `import init ... TrunkApplicationStarted` module script changes.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const MARK = '// evani-smooth-start';
const here = path.dirname(fileURLToPath(import.meta.url));
const TEMPLATE = fs.readFileSync(path.join(here, 'evani-guide', 'loader', 'evani-start.js'), 'utf8').replace(/\r\n/g, '\n');
const IMPORT = "import init, * as bindings from '";
const INIT = "const wasm = await init({ module_or_path: '";
const STARTED = 'dispatchEvent(new CustomEvent("TrunkApplicationStarted", {detail: {wasm}}));';

/** The smooth start for the game's script `js` and wasm `wasm` (no boot-group wait). */
export function smoothBoot(js, wasm) {
  return TEMPLATE.replace('__EVANI_JS__', js).replace('__EVANI_WASM__', wasm).replace('/*__EVANI_BOOT_WAIT__*/', '').trimEnd();
}

/** `html` with Trunk's bootstrap swapped for the smooth start; null when it has none. */
export function withSmoothStart(html) {
  if (html.includes(MARK)) return html;
  const src = html.replace(/\r\n/g, '\n');
  const start = src.indexOf(IMPORT);
  if (start < 0) return null;
  const jsEnd = src.indexOf("';\n", start + IMPORT.length);
  const after = jsEnd + 3;
  if (jsEnd < 0 || !src.startsWith(INIT, after)) throw new Error('the Trunk bootstrap is not in the form the smooth start knows');
  const wasmStart = after + INIT.length;
  const wasmEnd = src.indexOf("' });", wasmStart);
  const started = src.indexOf(STARTED, wasmEnd);
  if (wasmEnd < 0 || started < 0) throw new Error('the Trunk bootstrap is not in the form the smooth start knows');
  const between = src.slice(wasmEnd + 5, started).replace('window.wasmBindings = bindings;', '');
  if (between.trim()) throw new Error('unexpected text in the Trunk bootstrap; the smooth start would drop it');
  return src.slice(0, start) + smoothBoot(src.slice(start + IMPORT.length, jsEnd), src.slice(wasmStart, wasmEnd)) + src.slice(started + STARTED.length);
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  for (const dir of process.argv.slice(2)) {
    const file = dir.replace(/[\\/]+$/, '') + '/index.html';
    const html = fs.readFileSync(file, 'utf8');
    if (html.includes(MARK)) { console.log(file + ': already done'); continue; }
    const out = withSmoothStart(html);
    if (out === null) throw new Error(file + ': the Trunk bootstrap was not found');
    fs.writeFileSync(file, out);
    console.log(file + ': bootstrap rewritten (smooth start with retry and reason screens)');
  }
}
