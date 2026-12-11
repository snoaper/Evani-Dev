// node --test tools/studio/scene-look-check.test.mjs
import test from 'node:test';
import assert from 'node:assert/strict';
import { compare, lookStats, layoutGrid, layoutDiff, region, LIMITS, LAYOUT_LIMIT } from './scene-look-check.mjs';

/** A w x h picture filled by `px(x, y)` -> [r, g, b]. */
function picture(w, h, px) {
  const data = new Uint8Array(w * h * 4);
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
    const [r, g, b] = px(x, y);
    data.set([r, g, b, 255], (y * w + x) * 4);
  }
  return { width: w, height: h, data };
}

const ink = picture(40, 20, (x, y) => ((x + y) % 4 < 2 ? [60, 62, 68] : [170, 172, 178]));

test('a two-panel round picture is read on its left panel', () => {
  assert.deepEqual(region(1774, 885), { x: 0, y: 0, w: 887, h: 885 });
  assert.equal(region(1264, 900).w, 1264);
  assert.equal(region(1774, 885, 'whole').w, 1774);
});

test('the same look passes', () => {
  const s = lookStats(ink);
  assert.ok(s.luma > 0.3 && s.luma < 0.5 && s.sat < 0.15 && s.spread > 0.1, JSON.stringify(s));
  assert.equal(compare(s, s).ok, true);
});

test('a white-out, a flat grey wall and full colour each fail against an ink-wash round', () => {
  const round = lookStats(ink);
  const white = lookStats(picture(40, 20, () => [245, 245, 248]));
  const grey = lookStats(picture(40, 20, () => [118, 119, 124]));
  const green = lookStats(picture(40, 20, (x, y) => ((x + y) % 4 < 2 ? [40, 120, 30] : [90, 200, 60])));
  const w = compare(white, round);
  assert.equal(w.ok, false);
  assert.match(w.fails.join(' '), /brighter/);
  assert.match(compare(grey, round).fails.join(' '), /flatter/);
  assert.match(compare(green, round).fails.join(' '), /colourful/);
  assert.equal(LIMITS.luma, 0.15);
});

test('the layout grid catches another camera the colour stats miss (fly sites, 2026-12-09)', () => {
  // A bright sky over dark ground, and the same seen tilted down: the same colours, another layout.
  const sky = picture(64, 36, (x, y) => (y < 18 ? [200, 205, 215] : [40, 42, 48]));
  const tilted = picture(64, 36, (x, y) => (y < 6 ? [200, 205, 215] : y < 30 ? [40, 42, 48] : [200, 205, 215]));
  const a = { ...lookStats(sky), grid: layoutGrid(sky) };
  const b = { ...lookStats(tilted), grid: layoutGrid(tilted) };
  assert.equal(compare(a, a, { ...LIMITS, layout: LAYOUT_LIMIT }).ok, true);
  assert.equal(compare(a, a, { ...LIMITS, layout: LAYOUT_LIMIT }).diff.layout, 0);
  const c = compare(a, b, { ...LIMITS, layout: LAYOUT_LIMIT });
  assert.equal(c.ok, false);
  assert.match(c.fails.join(' '), /layout differs/);
  // Off unless asked: the old guard is unchanged.
  assert.equal(compare(a, b).diff.layout, undefined);
  assert.equal(layoutDiff([0.5], [0.5, 0.5]), null);
});

test('two nearly flat pictures are not failed on their detail ratio (the distance fog, 2026-12-09)', () => {
  const a = { luma: 0.6, sat: 0, spread: 0.14, detail: 0.003 };
  const b = { luma: 0.6, sat: 0, spread: 0.13, detail: 0.001 };
  assert.equal(compare(a, b).ok, true);
  assert.match(compare({ ...a, detail: 0.03 }, { ...b, detail: 0.01 }).fails.join(' '), /less drawn detail/);
});

test('the pattern grid catches another drawn pattern with the same colours and layout (the Gothic foam, 2026-12-09)', async () => {
  const { patternGrid, patternDiff, PATTERN_LIMIT } = await import('./scene-look-check.mjs');
  // A net of thin light lines over dark water, and scattered light islands: the same mean light, other shapes.
  const net = picture(96, 54, (x, y) => (x % 8 < 2 || y % 6 < 2 ? [190, 192, 198] : [50, 60, 70]));
  const islands = picture(96, 54, (x, y) => (Math.floor(x / 24 + y / 18) % 2 === 0 && (x % 24) < 14 ? [190, 192, 198] : [50, 60, 70]));
  const a = { ...lookStats(net), pattern: patternGrid(net) };
  const b = { ...lookStats(islands), pattern: patternGrid(islands) };
  const limits = { ...LIMITS, pattern: PATTERN_LIMIT };
  assert.equal(compare(a, a, limits).ok, true);
  assert.equal(compare(a, a, limits).diff.pattern, 0);
  const c = compare(a, b, limits);
  assert.ok(c.diff.pattern > PATTERN_LIMIT, JSON.stringify(c.diff));
  assert.match(c.fails.join(' '), /shapes differ/);
  // The same picture a little brighter (a later moment's light) keeps its pattern.
  const lit = picture(96, 54, (x, y) => (x % 8 < 2 || y % 6 < 2 ? [205, 207, 213] : [60, 70, 80]));
  assert.ok(patternDiff(patternGrid(net), patternGrid(lit)) < 0.01);
  // Off unless asked; a flat grid against anything is unrelated.
  assert.equal(compare(a, b).diff.pattern, undefined);
  assert.equal(patternDiff([0.5, 0.5], [0.1, 0.9]), 1);
});

test('the worst cell catches a local gap the mean layout hides (the Gothic tram, 2026-12-10)', async () => {
  const { layoutMax, TILE_LIMIT, LAYOUT_LIMIT: L } = await import('./scene-look-check.mjs');
  // The same street, one patch of it darker (heavier ink drawn at a smaller size).
  const street = picture(64, 36, (x, y) => (y < 18 ? [190, 195, 205] : [110, 115, 125]));
  const patch = picture(64, 36, (x, y) => (y < 18 ? [190, 195, 205] : x >= 24 && x < 28 && y >= 24 && y < 28 ? [70, 72, 80] : [110, 115, 125]));
  const a = { ...lookStats(street), grid: layoutGrid(street) };
  const b = { ...lookStats(patch), grid: layoutGrid(patch) };
  const limits = { ...LIMITS, layout: L, tile: TILE_LIMIT };
  const c = compare(b, a, limits);
  assert.ok(c.diff.layout < L, `the mean passes: ${c.diff.layout}`);
  assert.ok(c.diff.tile > TILE_LIMIT, `the cell fails: ${c.diff.tile}`);
  assert.match(c.fails.join(' '), /one cell/);
  assert.equal(compare(a, a, limits).diff.tile, 0);
  assert.equal(compare(b, a).diff.tile, undefined, 'off unless asked');
  assert.equal(layoutMax([0.1, 0.5], [0.1, 0.4]), 0.1);
  assert.equal(layoutMax([0.5], [0.5, 0.5]), null);
});

test('a near-uniform frame fails on its own, even against a flat round (the live Gothic waterfall, 2026-12-10)', async () => {
  const { uniformFail, UNIFORM_SPREAD } = await import('./scene-look-check.mjs');
  // A grey fog wall with faint noise: luma spread ~0.02, the live waterfall page's old generic build.
  const fog = lookStats(picture(64, 36, (x, y) => { const v = 136 + ((x * 7 + y * 13) % 11) - 5; return [v, v, v + 3]; }));
  assert.ok(fog.spread < UNIFORM_SPREAD, JSON.stringify(fog));
  const c = compare(fog, lookStats(ink));
  assert.equal(c.ok, false);
  assert.match(c.fails.join(' '), /near-uniform/);
  assert.equal(c.diff.spread, fog.spread);
  // Against a round just as flat every older check passes; the new one still fails it.
  assert.deepEqual(compare(fog, fog).fails.filter((f) => !/near-uniform/.test(f)), []);
  assert.match(compare(fog, fog).fails.join(' '), /near-uniform/);
  // The distance fog's real start frames (spread 0.128 to 0.146) and the ink round pass it.
  assert.equal(uniformFail({ spread: 0.128 }), null);
  assert.equal(uniformFail(lookStats(ink)), null);
  assert.equal(compare({ luma: 0.6, sat: 0, spread: 0.14, detail: 0.003 }, { luma: 0.6, sat: 0, spread: 0.13, detail: 0.001 }).ok, true);
  // Its limit can be set (the CLI's --min-spread).
  assert.equal(compare(fog, fog, { ...LIMITS, uniform: 0.01 }).ok, true);
  assert.equal(UNIFORM_SPREAD, 0.04);
});
