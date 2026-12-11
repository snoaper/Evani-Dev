// A cheap look check for a flown scene (docs/SCENES.md "Free-fly", 2026-12-08):
// does the flown start view look like its round picture in brightness,
// colour and contrast? Not a likeness score: it catches the gross failures
// (a white-out, a grey wall, a black frame, full colour against an ink-wash
// round) that a person sees at a glance.
//
//   node tools/studio/scene-look-check.mjs <flown.png> <round.png>
//        [--panel auto|left|whole]   (the round picture's part to read: a round picture of
//                                     two panels side by side, the view and its close-up, is
//                                     read on its left panel, the view; auto: the left half
//                                     when it is at least 1.8 times as wide as tall)
//        [--max-luma 0.15] [--max-sat 0.15] [--max-contrast 1.8] [--max-detail 2.5]
//        [--max-layout 0.12]   (also where things are: each picture's luma on a 16 x 9
//                               grid of cells, the mean difference cell by cell; off
//                               unless given. A fly site's start frame is its round's
//                               view 0, so another camera or a missing scene shows here
//                               even when the colours agree; commons fly, 2026-12-09)
//        [--max-pattern 0.35]  (also the shapes the scene draws: each picture's luma on a 48 x 27
//                               grid, 1 minus their correlation; off unless given. The Gothic wave
//                               foam drawn in its ordinary look at its round's camera (scattered islands for a net)
//                               measured 0.647, the 26 live fly sites' start frames 0 to 0.13;
//                               two nearly flat pictures are not compared. 2026-12-09)
//        [--max-tile 0.075]    (also the worst single cell of the 16 x 9 layout grid: a local gap the
//                               mean hides; off unless given. The Gothic tram drawn smaller than its
//                               round measured 0.088, the other 25 live sites 0.001 to 0.064. 2026-12-10)
//        [--min-spread 0.04]   (always on: a flown picture whose luma spread is under this is a near-uniform
//                               frame (a fog wall, a blank, a grey page) and fails whatever its round is. The
//                               live Gothic waterfall's old generic page measured 0.021, the 26 fly sites'
//                               start frames and rounds 0.085 and up. 2026-12-10)
//
// The flown picture is read whole. Each picture's mean luma (0..1, Rec. 709
// on the sRGB values), mean saturation (HSV, 0..1), luma spread (standard
// deviation) and detail (the mean luma step between neighbouring samples:
// lines, hatching, texture); it fails when the means differ by more than
// --max-luma or --max-sat, or one picture's spread is over --max-contrast
// times the other's, or its detail over --max-detail times (a flat grey frame
// against a drawn one). The last line is one JSON object
// {ok, flown, round, diff, limits, fails}; exit 0 when it passes, 1 when it
// fails, 2 on a bad argument or picture. Node built-ins only.

import { readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
import { readPng } from '../nature/png-small.mjs';

/** The default limits. */
export const LIMITS = { luma: 0.15, sat: 0.15, contrast: 1.8, detail: 2.5 };
/** The layout limit a fly site's start frame is held to (`--max-layout`). */
export const LAYOUT_LIMIT = 0.12;
/** The pattern limit a fly site's start frame is held to (`--max-pattern`). */
export const PATTERN_LIMIT = 0.35;
/** The per-cell layout limit a fly site's start frame is held to (`--max-tile`):
 * 2026-12-10, the Gothic tram drawn smaller than its round measured 0.088, the
 * other 25 live sites' start frames 0.001 to 0.064. */
export const TILE_LIMIT = 0.075;
/** Below this mean luma step in both pictures, the detail ratio is not compared. */
export const DETAIL_FLOOR = 0.01;
/** A flown frame whose luma spread (standard deviation) is under this is a
 * near-uniform frame with no structure (a fog wall, a blank, a grey page) and
 * fails on its own, whatever its round looks like (`--min-spread`).
 * 2026-12-10: the live Gothic waterfall page (an old generic build, its camera
 * about 7 km away and 4 km up, inside the distance fog) measured 0.021; the 26 fly sites' start frames
 * and round pictures 0.085 to 0.263, the distance-fog scenes 0.128 to 0.146. */
export const UNIFORM_SPREAD = 0.04;

/** The near-uniform frame's failure line for `stats` (`lookStats`), or null. */
export function uniformFail(stats, min = UNIFORM_SPREAD) {
  if (!(stats && Number.isFinite(stats.spread)) || stats.spread >= min) return null;
  return `the flown view is near-uniform (luma spread ${stats.spread}, under ${min}): no scene structure shows, such as a fog wall, a blank or a grey page`;
}

/** The part of a `width` x `height` round picture read for `panel`. */
export function region(width, height, panel = 'auto') {
  const left = panel === 'left' || (panel === 'auto' && width >= height * 1.8);
  return { x: 0, y: 0, w: left ? Math.floor(width / 2) : width, h: height };
}

/** Mean luma, mean saturation, luma spread (standard deviation) and
 * detail (the mean luma step to the next sample right and below: drawn
 * lines, hatching, texture) of `img` ({width, height, data: RGBA}) inside
 * `r` ({x, y, w, h}), every second pixel each way. */
export function lookStats(img, r = { x: 0, y: 0, w: img.width, h: img.height }) {
  const lumaAt = (x, y) => {
    const i = (y * img.width + x) * 4;
    return (0.2126 * img.data[i] + 0.7152 * img.data[i + 1] + 0.0722 * img.data[i + 2]) / 255;
  };
  let n = 0, sl = 0, sl2 = 0, ss = 0, sd = 0, nd = 0;
  for (let y = r.y; y < r.y + r.h; y += 2) {
    for (let x = r.x; x < r.x + r.w; x += 2) {
      const i = (y * img.width + x) * 4;
      const [R, G, B] = [img.data[i] / 255, img.data[i + 1] / 255, img.data[i + 2] / 255];
      const l = lumaAt(x, y);
      const mx = Math.max(R, G, B), mn = Math.min(R, G, B);
      sl += l; sl2 += l * l; ss += mx > 0 ? (mx - mn) / mx : 0; n++;
      if (x + 2 < r.x + r.w && y + 2 < r.y + r.h) {
        sd += Math.abs(lumaAt(x + 2, y) - l) + Math.abs(lumaAt(x, y + 2) - l);
        nd += 2;
      }
    }
  }
  if (!n) return { luma: 0, sat: 0, spread: 0, detail: 0, samples: 0 };
  const luma = sl / n;
  const round = (v) => Math.round(v * 1000) / 1000;
  return { luma: round(luma), sat: round(ss / n), spread: round(Math.sqrt(Math.max(0, sl2 / n - luma * luma))), detail: round(nd ? sd / nd : 0), samples: n };
}

/** The luma of `img` inside `r` on a `cols` x `rows` grid of cells (each
 * cell's mean, every second pixel), row by row. */
export function layoutGrid(img, r = { x: 0, y: 0, w: img.width, h: img.height }, cols = 16, rows = 9) {
  const sum = new Float64Array(cols * rows), n = new Float64Array(cols * rows);
  for (let y = r.y; y < r.y + r.h; y += 2) {
    const cy = Math.min(rows - 1, Math.floor(((y - r.y) / r.h) * rows));
    for (let x = r.x; x < r.x + r.w; x += 2) {
      const cx = Math.min(cols - 1, Math.floor(((x - r.x) / r.w) * cols));
      const i = (y * img.width + x) * 4;
      sum[cy * cols + cx] += (0.2126 * img.data[i] + 0.7152 * img.data[i + 1] + 0.0722 * img.data[i + 2]) / 255;
      n[cy * cols + cx]++;
    }
  }
  return Array.from(sum, (v, k) => (n[k] ? v / n[k] : 0));
}

/** The mean difference of two layout grids, cell by cell (0..1). */
export function layoutDiff(a, b) {
  if (!a || !b || a.length !== b.length || !a.length) return null;
  let d = 0;
  for (let k = 0; k < a.length; k++) d += Math.abs(a[k] - b[k]);
  return Math.round((d / a.length) * 1000) / 1000;
}

/** The largest difference of two layout grids in any one cell (0..1): a local
 * gap the mean hides (2026-12-10: the Gothic tram drawn at a smaller size than
 * its round, darker in one patch of carriageway, 0.088 against a mean of 0.022). */
export function layoutMax(a, b) {
  if (!a || !b || a.length !== b.length || !a.length) return null;
  let m = 0;
  for (let k = 0; k < a.length; k++) m = Math.max(m, Math.abs(a[k] - b[k]));
  return Math.round(m * 1000) / 1000;
}

/** The pattern grid: the luma on a finer grid ([`PATTERN_COLS`] x
 * [`PATTERN_ROWS`]), where the light and dark shapes of a picture fall. */
export const PATTERN_COLS = 48;
export const PATTERN_ROWS = 27;
export function patternGrid(img, r = { x: 0, y: 0, w: img.width, h: img.height }) {
  return layoutGrid(img, r, PATTERN_COLS, PATTERN_ROWS);
}

/** How unlike two pattern grids are: 1 minus their correlation (0 the same
 * shapes, 1 unrelated, 2 inverted), each grid taken from its own mean and
 * spread, so the overall brightness and contrast (compared above) don't
 * count. A flat grid against anything is 1. */
export function patternDiff(a, b) {
  if (!a || !b || a.length !== b.length || !a.length) return null;
  const n = a.length;
  const mean = (g) => g.reduce((s, v) => s + v, 0) / n;
  const ma = mean(a), mb = mean(b);
  let sab = 0, saa = 0, sbb = 0;
  for (let k = 0; k < n; k++) {
    const x = a[k] - ma, y = b[k] - mb;
    sab += x * y; saa += x * x; sbb += y * y;
  }
  const r = saa > 1e-9 && sbb > 1e-9 ? sab / Math.sqrt(saa * sbb) : 0;
  return Math.round((1 - r) * 1000) / 1000;
}

/** Compare two pictures' stats against `limits`: {ok, diff, fails}. With
 * `limits.layout` and a `grid` on both (`layoutGrid`), where things are
 * is compared too; with `limits.pattern` and a `pattern` grid on both
 * (`patternGrid`), the shapes the scene draws (a foam net against scattered
 * islands, 2026-12-09). */
export function compare(flown, round, limits = LIMITS) {
  const diff = {
    luma: Math.round((flown.luma - round.luma) * 1000) / 1000,
    sat: Math.round((flown.sat - round.sat) * 1000) / 1000,
    contrast: Math.round((Math.max(flown.spread, round.spread) / Math.max(1e-3, Math.min(flown.spread, round.spread))) * 100) / 100,
    detail: Math.round((Math.max(flown.detail, round.detail) / Math.max(1e-3, Math.min(flown.detail, round.detail))) * 100) / 100,
  };
  const fails = [];
  // A near-uniform flown frame fails on its own (UNIFORM_SPREAD): even a round
  // that is itself flat never makes a structureless page pass.
  diff.spread = flown.spread;
  const uniform = uniformFail(flown, limits.uniform ?? UNIFORM_SPREAD);
  if (uniform) fails.push(uniform);
  if (limits.layout !== undefined && flown.grid && round.grid) {
    diff.layout = layoutDiff(flown.grid, round.grid);
    if (diff.layout === null || diff.layout > limits.layout) fails.push(`the flown view's layout differs from its round's by ${diff.layout} on a 16 x 9 grid (limit ${limits.layout}): another camera, or part of the scene missing`);
  }
  if (limits.tile !== undefined && flown.grid && round.grid) {
    diff.tile = layoutMax(flown.grid, round.grid);
    if (diff.tile === null || diff.tile > limits.tile) fails.push(`one cell of the flown view's 16 x 9 grid differs from its round's by ${diff.tile} (limit ${limits.tile}): a local gap, such as heavier ink or flecks in one patch`);
  }
  if (limits.pattern !== undefined && flown.pattern && round.pattern) {
    diff.pattern = patternDiff(flown.pattern, round.pattern);
    // Two nearly flat pictures (a fog staging) have no pattern to compare.
    const flat = Math.max(flown.detail ?? 1, round.detail ?? 1) < DETAIL_FLOOR;
    if (!flat && (diff.pattern === null || diff.pattern > limits.pattern)) fails.push(`the flown view's shapes differ from its round's by ${diff.pattern} on a ${PATTERN_COLS} x ${PATTERN_ROWS} grid (limit ${limits.pattern}): the scene draws another pattern (another look, tier or moment)`);
  }
  if (Math.abs(diff.luma) > limits.luma) fails.push(`the flown view is ${diff.luma > 0 ? 'brighter' : 'darker'} than its round by ${Math.abs(diff.luma)} (limit ${limits.luma})`);
  if (Math.abs(diff.sat) > limits.sat) fails.push(`the flown view is ${diff.sat > 0 ? 'more' : 'less'} colourful than its round by ${Math.abs(diff.sat)} (limit ${limits.sat})`);
  if (diff.contrast > limits.contrast) fails.push(`the ${flown.spread < round.spread ? 'flown view' : 'round'} is ${diff.contrast} times flatter than the other (limit ${limits.contrast})`);
  // Two nearly flat pictures (a fog staging: both under DETAIL_FLOOR) differ
  // in detail by noise and JPEG smoothing only: 0.003 against 0.001 is a
  // ratio of 3 and means nothing (the distance fog's fly sites, 2026-12-09).
  if (diff.detail > limits.detail && Math.max(flown.detail, round.detail) >= DETAIL_FLOOR) fails.push(`the ${flown.detail < round.detail ? 'flown view' : 'round'} has ${diff.detail} times less drawn detail than the other (limit ${limits.detail})`);
  return { ok: fails.length === 0, diff, fails };
}

function main(argv) {
  const files = [];
  const opt = {};
  for (let i = 0; i < argv.length; i++) {
    if (argv[i].startsWith('--')) opt[argv[i].slice(2)] = argv[++i];
    else files.push(argv[i]);
  }
  if (files.length !== 2) {
    console.error('usage: node tools/studio/scene-look-check.mjs <flown.png> <round.png> [--panel auto|left|whole] [--max-luma 0.15] [--max-sat 0.15] [--max-contrast 1.8] [--max-detail 2.5]');
    return 2;
  }
  const num = (k, d) => (opt[k] === undefined ? d : Number(opt[k]));
  const limits = { luma: num('max-luma', LIMITS.luma), sat: num('max-sat', LIMITS.sat), contrast: num('max-contrast', LIMITS.contrast), detail: num('max-detail', LIMITS.detail) };
  if (opt['max-layout'] !== undefined) limits.layout = num('max-layout', LAYOUT_LIMIT);
  if (opt['max-pattern'] !== undefined) limits.pattern = num('max-pattern', PATTERN_LIMIT);
  if (opt['max-tile'] !== undefined) limits.tile = num('max-tile', TILE_LIMIT);
  if (opt['min-spread'] !== undefined) limits.uniform = num('min-spread', UNIFORM_SPREAD);
  if (Object.values(limits).some((v) => !Number.isFinite(v))) {
    console.error('the limits must be numbers');
    return 2;
  }
  let a, b;
  try {
    a = readPng(readFileSync(files[0]));
    b = readPng(readFileSync(files[1]));
  } catch (e) {
    console.error(`can't read the pictures: ${e.message}`);
    return 2;
  }
  const panel = opt.panel || 'auto';
  const r = region(b.width, b.height, panel);
  const flown = lookStats(a);
  const round = { ...lookStats(b, r), panel: r.w === b.width ? 'whole' : 'left' };
  if (limits.layout !== undefined || limits.tile !== undefined) {
    flown.grid = layoutGrid(a);
    round.grid = layoutGrid(b, r);
  }
  if (limits.pattern !== undefined) {
    flown.pattern = patternGrid(a);
    round.pattern = patternGrid(b, r);
  }
  const out = { ...compare(flown, round, limits), flown: { ...flown, grid: undefined, pattern: undefined }, round: { ...round, grid: undefined, pattern: undefined }, limits };
  console.log(JSON.stringify(out));
  return out.ok ? 0 : 1;
}

if (import.meta.url === pathToFileURL(process.argv[1] || '').href) process.exitCode = main(process.argv.slice(2));
