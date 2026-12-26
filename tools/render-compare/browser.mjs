import { makeScene } from './scenes.mjs';
import { stats, budget, pixels, verifyDraws, verifyCommands } from './metrics.mjs';
import { webGpuProbe, webGlProbe } from './probes.mjs';
import { webGpuFence, webGlFence, measurePacing, renderGroups } from './pacing.mjs';
import { inspectCommands } from './commands.mjs';

const raf = () => new Promise(requestAnimationFrame);
const now = () => performance.now();

async function setup({ engine, width, height, samples, bundles, tiled, autoBatch, threeObjects }) {
  const canvas = document.querySelector('canvas');
  canvas.width = width;
  canvas.height = height;
  const opts = { canvas, alpha: false, antialias: samples === 4, powerPreference: 'high-performance' };
  let T, renderer, device, gl, session, actualSamples;
  if (engine === 'evani' || engine === 'base') {
    const url = '/' + engine + '/crates/evani-render/web/';
    T = threeObjects ? await import('/three/three.module.js') : await import(url + 'index.mjs');
    const { start } = await import(url + 'start.mjs');
    session = await start({ timestamps: true, tiled });
    renderer = session.create({ ...opts, bundles, autoBatch, batchStock: threeObjects ? T : undefined });
    device = session.device;
    actualSamples = renderer.antialias ? 4 : 1;
  } else if (engine === 'three') {
    T = await import('/three/three.webgpu.js');
    renderer = new T.WebGPURenderer(opts);
    if (tiled) {
      const { ClusteredLighting } = await import('/addons/lighting/ClusteredLighting.js');
      renderer.lighting = new ClusteredLighting();
    }
    await renderer.init();
    if (!renderer.backend.isWebGPUBackend) throw new Error('Three.js fell back to WebGL');
    // r188 otherwise treats multiple renders per rAF as one logical frame,
    // reusing the first shadow map despite moving casters in later renders.
    renderer.frameAutoUpdate = false;
    device = renderer.backend.device;
    actualSamples = renderer.samples || 1;
  } else if (engine === 'webgl') {
    T = await import('/three/three.module.js');
    renderer = new T.WebGLRenderer(opts);
    gl = renderer.getContext();
    if (!(gl instanceof WebGL2RenderingContext)) throw new Error('Expected WebGL2');
    actualSamples = gl.getParameter(gl.SAMPLES) || 1;
  } else throw new Error('Unknown renderer');
  if (actualSamples !== samples) throw new Error('MSAA mismatch, got ' + actualSamples);
  if ((!session || threeObjects) && T.REVISION !== '188') throw new Error('Unexpected Three revision ' + T.REVISION);
  renderer.setSize(width, height, false);
  renderer.info.autoReset = false;
  const info = device?.adapterInfo ?? session?.adapter.info;
  const debug = gl?.getExtension('WEBGL_debug_renderer_info');
  const gpu = gl ? gl.getParameter(debug?.UNMASKED_RENDERER_WEBGL ?? gl.RENDERER) :
    [info?.vendor, info?.architecture, info?.device, info?.description].filter(Boolean).join(' ');
  if (!gpu || info?.isFallbackAdapter || /swiftshader|llvmpipe|software/i.test(gpu)) {
    throw new Error('Missing hardware adapter ' + gpu);
  }
  return { T, renderer, device, session, gl, gpu };
}

function fixture(T, options) {
  const { engine, scene: name, width, height } = options;
  const result = makeScene(T, name, width / height, options);
  result.bundled = options.bundles && result.workload.draws >= 50 && engine !== 'webgl';
  if (result.bundled && engine === 'three') {
    const bundle = result.bundle = new T.BundleGroup();
    bundle.static = name === 'draws';
    for (const child of [...result.scene.children]) if (!child.isLight) bundle.add(child);
    result.scene.add(bundle);
  }
  return result;
}

export async function run(options) {
  if (!crossOriginIsolated || document.hidden || devicePixelRatio !== 1) throw new Error('Invalid test environment');
  const { engine, scene: name, width, height, batches, batchSize } = options;
  const warnings = [], preflight = [];
  if (options.uncapped) {
    // Chrome can throttle a completely unchanged page even with the two
    // switches enabled. Make a tiny visible change on each preflight tick.
    const swatch = document.createElement('div');
    swatch.style.cssText = 'position:fixed;inset:0 auto auto 0;width:8px;height:8px';
    document.body.append(swatch);
    await raf();
    let last = now();
    for (let i = 0; i < 16; ++i) {
      swatch.style.backgroundColor = i % 2 ? 'black' : 'white';
      await raf();
      const stamp = now();
      preflight.push(stamp - last);
      last = stamp;
    }
    swatch.remove();
  }
  const begin = now();
  const tiled = options.tiled && name === 'harbor' && engine !== 'webgl';
  const { T, renderer, session, device, gl, gpu } = await setup({ ...options, tiled });
  const initMs = now() - begin;
  const main = fixture(T, options);
  const { workload, bundled, bundle } = main;
  if (workload.shadowDraws) {
    renderer.shadowMap.enabled = true;
    renderer.shadowMap.type = T.PCFShadowMap;
  }
  const fence = device ? webGpuFence(device) : webGlFence(gl);
  const drain = () => fence()();
  const actual = { draws: 0, triangles: 0, batchedDraws: 0 };
  let badFrames = 0, cachedFrames = 0;
  const draw = (frame, source = main, auto = options.autoBatch) => {
    source.animate(frame / 60);
    renderer.info.reset();
    if (engine === 'three') renderer.updateFrame(1 / 60);
    renderer.render(source.scene, source.camera);
    // Evani normally defers submission to a microtask. Include this work.
    if (session) renderer.flush();
    const info = renderer.info.render;
    actual.draws = info.drawCalls ?? info.calls;
    actual.triangles = info.triangles;
    actual.batchedDraws = info.batchedDraws ?? 0;
    // r188 reports only freshly recorded draws. Check the contents of the
    // executed GPU bundles separately when only its output triangle remains.
    if (bundle && actual.draws === 1 && actual.triangles === 1) cachedFrames++;
    else if (!verifyDraws(engine, workload, actual, auto)) badFrames++;
    return actual;
  };
  const lost = [];
  if (device) device.lost.then(info => lost.push(info.message));
  const checkContext = () => {
    if (document.hidden || lost.length || gl?.isContextLost() || gl?.getError()) throw new Error('Invalid run ' + lost);
  };
  const coldStart = now();
  draw(0);
  await drain();
  const firstFrameMs = now() - coldStart;
  const checkDirect = !!session && options.autoBatch && renderer.info.render.batchedDraws !== undefined;
  if (session && options.autoBatch && renderer.info.render.batchedDraws === undefined) {
    warnings.push('This build has no automatic batching counter. Exact draw counts required.');
  }
  if (gl && options.bundles && workload.draws >= 50) warnings.push('WebGL2 has no render bundles');
  if (gl && options.tiled && name === 'harbor') warnings.push('WebGL2 uses forward lighting');
  const { cpuMs, rafMs, rafTimestampMs, rafFps, rafCompletedFps, rafDrainTailMs } =
    await measurePacing(options, draw, fence, raf, now);
  checkContext();
  const batchMs = [];
  // Include all waits, also in batches larger than the in-flight limit.
  for (let i = 0; i < batches; ++i) {
    const start = now();
    await renderGroups(batchSize, j => draw(i * batchSize + j), drain);
    batchMs.push((now() - start) / batchSize);
  }
  checkContext();
  const probe = device ? await webGpuProbe(device, draw, Math.min(60, cpuMs.length)) :
    await webGlProbe(gl, draw, Math.min(60, cpuMs.length), drain);
  const { gpuMs, timer, records, rejectedGpuMs, wallMs, frameWallMs } = probe;
  if (!gpuMs.length) warnings.push('GPU timer ' + timer);
  const activePasses = records.every(r =>
    r.passes.filter(p => p === 'beginRenderPass').length === 1 + Number(engine === 'three') + Number(name === 'harbor') &&
    r.passes.includes('beginComputePass') === tiled && r.writeCalls > 0);
  if (!activePasses) throw new Error('Missing GPU update or render pass ' + JSON.stringify(records[0]));
  const usesBundles = records.some(r => r.bundles > 0);
  if (records.some(r => (r.bundles > 0) !== bundled)) {
    if (!(bundled && session && actual.batchedDraws)) throw new Error('Unexpected bundle use');
    warnings.push('Some automatic batches bypassed bundle execution');
  }
  await drain();
  checkContext();
  const probeCounters = { ...actual };
  window.showFrame = async (frame, direct = false) => {
    await raf();
    if (direct) renderer.options.autoBatch = false;
    try {
      draw(frame, main, direct ? false : options.autoBatch);
      await drain();
      await raf();
      await raf();
      checkContext();
    } finally {
      if (direct) renderer.options.autoBatch = options.autoBatch;
    }
  };
  // Run after timings, heap and screenshots. A new camera and a resize force
  // fresh bundle recordings and attachment views on the same live device.
  window.auditCommands = async () => {
    const source = gl ? main : fixture(T, options);
    const commandFrames = await inspectCommands(gl, () => {
      if (gl) return;
      renderer.setSize(width + 1, height, false);
      draw(0, source);
      renderer.setSize(width, height, false);
      draw(0, source);
      if (source.bundle) source.bundle.needsUpdate = true;
      return drain();
    }, tick => draw(tick, source));
    await drain();
    checkContext();
    const countsMatch = badFrames === 0 && commandFrames.every(r =>
      (r.bundles > 0) === usesBundles && verifyCommands(options, workload, r));
    return { commandFrames, badFrames, countsMatch, actual: commandFrames.at(-1),
      rendererCounters: commandFrames.at(-1).rendererCounters,
      bundleProbe: usesBundles ? commandFrames : [] };
  };
  const raw = { cpuMs, rafMs, rafTimestampMs, batchMs, gpuMs };
  const timings = Object.fromEntries(Object.entries(raw).map(([k, values]) => [k, stats(values)]));
  if (options.uncapped && stats(preflight).median >= 12 && timings.rafMs.median >= 12) {
    warnings.push('Both rAF preflight and scene took at least 12 ms per tick. A frame cap remains possible.');
  }
  const budget60Hz = { cpuMs: budget(cpuMs), rafMs: budget(rafMs), rafTimestampMs: budget(rafTimestampMs), batchMs: budget(batchMs) };
  return {
    engine, scene: name, gpu, initMs, firstFrameMs, workload, probeCounters, checkDirect,
    tiled, bundled: usesBundles, cachedFrames, warnings, preflightRafMs: preflight, budget60Hz,
    timer, timings, raw, records, rejectedGpuMs, queryWallMs: wallMs, queryFrameWallMs: frameWallMs,
    completion: gl ? 'WebGL2 fenceSync + flush + clientWaitSync' : 'WebGPU queue.onSubmittedWorkDone',
    rafMode: options.uncapped ? 'uncapped-requested' : 'browser-paced',
    rafFps, rafCompletedFps, rafDrainTailMs,
    rafStallRatePct: 100 * budget60Hz.rafMs.stalls.total / rafMs.length,
    completedFramesPerSecond: 1000 / timings.batchMs.mean,
  };
}

// Read the *composited* Chrome screenshots. No readback in timed loops.
export async function compareImages(first, second, width, height) {
  async function decode(url) {
    const image = new Image();
    image.src = url;
    await image.decode();
    if (image.width !== width || image.height !== height) throw new Error('Screenshot size mismatch');
    const context = new OffscreenCanvas(width, height).getContext('2d');
    context.drawImage(image, 0, 0);
    return context.getImageData(0, 0, width, height).data;
  }
  return pixels(await decode(first), await decode(second));
}
