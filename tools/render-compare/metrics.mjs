// Nearest-rank upper tail. Preserve every raw observation in the JSON file.
export function stats(values) {
  if (!values.length) return null;
  if (values.some(v => !Number.isFinite(v) || v < 0)) throw new Error('Invalid sample');
  const sorted = [...values].sort((a, b) => a - b);
  const n = sorted.length;
  return {
    n,
    mean: sorted.reduce((sum, v) => sum + v, 0) / n,
    median: (sorted[Math.floor((n - 1) / 2)] + sorted[Math.floor(n / 2)]) / 2,
    p95: sorted[Math.ceil(n * 0.95) - 1],
    p99: sorted[Math.ceil(n * 0.99) - 1],
    max: sorted[n - 1],
  };
}

// Keep exact misses separate from multi-frame stalls. At 60 Hz a 16.7 ms
// callback interval marginally exceeds budget without dropping a refresh.
export function budget(values, hz = 60) {
  const ms = 1000 / hz;
  const counts = threshold => {
    let total = 0, longest = 0, current = 0;
    for (const value of values) {
      if (value > threshold) {
        total++;
        longest = Math.max(longest, ++current);
      } else current = 0;
    }
    return { total, longest };
  };
  return { ms, over: counts(ms), stalls: counts(1.5 * ms) };
}

// Pool stall counts over the observed callback intervals. Never stitch
// consecutive stalls across independent documents. Preserve the worst
// trial even when a median across trials would hide it.
export function pacingSummary(runs) {
  const mode = runs[0]?.rafMode;
  if (!mode || runs.some(r => r.rafMode !== mode)) throw new Error('Expected one pacing mode');
  const median = fn => stats(runs.map(fn)).median;
  const worst = runs.reduce((a, b) => {
    const x = a.timings.rafMs, y = b.timings.rafMs;
    return y.p99 > x.p99 || y.p99 === x.p99 && y.max > x.max ? b : a;
  });
  const rafSamples = runs.reduce((sum, r) => sum + r.timings.rafMs.n, 0);
  const rafStalls = runs.reduce((sum, r) => sum + r.budget60Hz.rafMs.stalls.total, 0);
  return {
    rafMode: mode,
    rafSamples,
    rafCompletedFps: median(r => r.rafCompletedFps),
    rafDrainTailMs: median(r => r.rafDrainTailMs),
    rafTimestampP99Ms: median(r => r.timings.rafTimestampMs.p99),
    rafStalls,
    rafStallRatePct: 100 * rafStalls / rafSamples,
    rafLongestStall: Math.max(...runs.map(r => r.budget60Hz.rafMs.stalls.longest)),
    worstRafP99Round: worst.round,
    worstRafP99Ms: worst.timings.rafMs.p99,
    worstRafMaxMs: Math.max(...runs.map(r => r.timings.rafMs.max)),
    worstRafDrainTailMs: Math.max(...runs.map(r => r.rafDrainTailMs)),
    worstCpuP99Ms: Math.max(...runs.map(r => r.timings.cpuMs.p99)),
    minRafCompletedFps: Math.min(...runs.map(r => r.rafCompletedFps)),
    minCompletedFramesPerSecond: Math.min(...runs.map(r => r.completedFramesPerSecond)),
  };
}

export function pixels(a, b) {
  if (!a.length || a.length % 4 || a.length !== b.length) throw new Error('Mismatched RGBA images');
  const count = a.length / 4;
  let error = 0, over32 = 0, sum = 0, squares = 0, sumB = 0, squaresB = 0;
  for (let i = 0; i < a.length; i += 4) {
    const luma = (a[i] * 54 + a[i + 1] * 183 + a[i + 2] * 19) / 256;
    const lumaB = (b[i] * 54 + b[i + 1] * 183 + b[i + 2] * 19) / 256;
    sum += luma;
    squares += luma * luma;
    sumB += lumaB;
    squaresB += lumaB * lumaB;
    const r = Math.abs(a[i] - b[i]), g = Math.abs(a[i + 1] - b[i + 1]), blue = Math.abs(a[i + 2] - b[i + 2]);
    error += r + g + blue;
    if (Math.max(r, g, blue) > 32) over32++;
  }
  return {
    // Both composited frames need actual image content, even for one engine.
    lumaSD: Math.sqrt(Math.max(0, Math.min(squares / count - (sum / count) ** 2,
      squaresB / count - (sumB / count) ** 2))),
    mae: error / (count * 3),
    fractionOver32: over32 / count,
  };
}

export function visualMatch(delta) {
  return delta.lumaSD >= 10 && delta.mae <= 3 && delta.fractionOver32 <= 0.03;
}

// r188's full-screen sRGB output conversion submits one additional triangle.
export function verifyDraws(engine, workload, actual, autoBatch = false) {
  const post = engine === 'three' ? 1 : 0;
  const saved = actual.batchedDraws ?? 0;
  return Number.isInteger(saved) && saved >= 0 &&
    (saved === 0 || autoBatch && (engine === 'evani' || engine === 'base')) &&
    Number.isInteger(actual.draws) && actual.draws > 0 &&
    actual.draws + saved === workload.draws + workload.shadowDraws + post &&
    actual.triangles === workload.triangles + workload.shadowTriangles + post;
}

// Independently account for the commands in each *submitted* pass. Saving
// calls cannot excuse missing instances, changed meshes or a cheaper target.
export function verifyCommands({ engine, width, height, samples, autoBatch }, work, frame) {
  const expected = [];
  if (work.shadowDraws) expected.push({
    draws: work.shadowDraws, instances: work.shadowObjects, triangles: work.shadowTriangles,
    shapes: work.shadowShapes, manual: work.shadowManual, width: 1024, height: 1024, samples: 1,
  });
  expected.push({ draws: work.draws, instances: work.objects, triangles: work.triangles,
    shapes: work.shapes, manual: work.manual, width, height, samples });
  // r188 resolves the multisampled scene first and converts the resolved
  // colour to sRGB in a single-sample full-screen pass.
  if (engine === 'three') expected.push({ draws: 1, instances: 1, triangles: 1,
    shapes: { 1: 1 }, width, height, samples: 1 });
  if (frame.passes.length !== expected.length) return false;
  let draws = 0, triangles = 0;
  for (const [i, pass] of frame.passes.entries()) {
    const ref = expected[i];
    if (!Number.isInteger(pass.draws) || pass.draws < 1 || pass.draws > ref.draws || pass.instances !== ref.instances ||
        pass.triangles !== ref.triangles || pass.samples !== ref.samples ||
        (engine === 'webgl' ? pass.defaultFramebuffer !== (i === expected.length - 1) :
          pass.resolve !== (ref.samples > 1)) ||
        pass.width !== ref.width || pass.height !== ref.height ||
        JSON.stringify(pass.shapes) !== JSON.stringify(ref.shapes)) return false;
    for (const [key, count] of Object.entries(ref.manual ?? {})) {
      if ((pass.instanced?.[key] ?? 0) < count) return false;
    }
    draws += pass.draws;
    triangles += pass.triangles;
  }
  const counters = frame.rendererCounters;
  const cached = engine === 'three' && frame.bundles > 0 && counters.draws === 1 && counters.triangles === 1;
  return (cached || counters.draws === draws && counters.triangles === triangles) &&
    verifyDraws(engine, work, { draws, triangles, batchedDraws: counters.batchedDraws }, autoBatch);
}

export function order(engines, round) {
  // Reverse each pair of rounds. Rotate the first engine for the next pair.
  const shift = Math.floor(round / 2) % engines.length;
  const list = [...engines.slice(shift), ...engines.slice(0, shift)];
  return round % 2 ? list.reverse() : list;
}
