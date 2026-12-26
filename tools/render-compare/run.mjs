// Run from the repository root or tools/render-compare. See README.md.
import { readFileSync, readdirSync, mkdirSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { parseArgs } from 'node:util';
import { createHash } from 'node:crypto';
import { tmpdir } from 'node:os';
import { startChrome } from '../bench-runner/chrome.mjs';
import { order, visualMatch, stats, pacingSummary } from './metrics.mjs';
import { maxInFlight } from './pacing.mjs';
import { scenes, allScenes, gridSize } from './scenes.mjs';

const here = fileURLToPath(new URL('.', import.meta.url));
const root = resolve(here, '../..');
const { values: args } = parseArgs({ options: {
  ...Object.fromEntries(['out', 'chrome', 'baseline', 'engines', 'scenes', 'width', 'height', 'rounds',
    'warmup', 'frames', 'seconds', 'batches', 'batch-size', 'samples', 'grid', 'cpu-rate', 'auto-batch']
    .map(key => [key, { type: 'string' }])),
  uncapped: { type: 'boolean' },
  'three-objects': { type: 'boolean' },
  bundles: { type: 'boolean' }, tiled: { type: 'boolean' }, smoke: { type: 'boolean' }, hemisphere: { type: 'boolean' },
} });
function number(key, fallback, max = 10000) {
  const value = Number(args[key] ?? fallback);
  if (!Number.isInteger(value) || value <= 0 || value > max) throw new Error('Invalid --' + key);
  return value;
}
function list(key, choices, defaults = choices) {
  const values = args[key]?.split(',') ?? defaults;
  if (new Set(values).size !== values.length || values.some(v => !choices.includes(v))) {
    throw new Error('Invalid --' + key + ', choose from ' + choices.join(','));
  }
  return values;
}
const smoke = args.smoke;
if (args['auto-batch'] !== undefined && !['true', 'false'].includes(args['auto-batch'])) {
  throw new Error('Use --auto-batch true or false');
}
const config = {
  maxInFlight,
  engines: list('engines', [...(args.baseline ? ['base'] : []), 'evani', 'three', 'webgl']),
  scenes: list('scenes', allScenes, scenes), width: number('width', 1280, 4096), height: number('height', 720, 4096),
  rounds: number('rounds', smoke ? 1 : 3, 100), samples: number('samples', 1),
  warmup: number('warmup', smoke ? 8 : 60), frames: number('frames', smoke ? 12 : 120),
  batches: number('batches', smoke ? 4 : 24), batchSize: number('batch-size', 8, 64),
  bundles: !!args.bundles, tiled: !!args.tiled, hemisphere: !!args.hemisphere,
  autoBatch: args['auto-batch'] === undefined ? !args.bundles : args['auto-batch'] === 'true',
  threeObjects: !!args['three-objects'],
  uncapped: !!args.uncapped,
  seconds: args.seconds === undefined ? 0 : number('seconds', 0, 120),
  grid: args.grid === undefined ? undefined : number('grid', 0, 512),
  cpuRate: Number(args['cpu-rate'] ?? 1),
};
if (![1, 4].includes(config.samples)) throw new Error('Use --samples 1 or 4');
if (!(config.cpuRate >= 1 && config.cpuRate <= 20)) throw new Error('Use --cpu-rate between 1 and 20');
if (config.grid && !config.scenes.some(s => gridSize(s))) {
  throw new Error('--grid requires draws, instances, moving or materials');
}
for (const scene of config.scenes) gridSize(scene, config.grid);
const out = resolve(args.out ?? join(tmpdir(), 'evani-compare-' + Date.now()));
mkdirSync(out, { recursive: true });
console.log('Writing results to ' + out);

// Snapshot only the scripts and compiler used by the comparison. The same
// immutable bytes are served on every round, even if a checkout is edited.
const files = new Map(), hashes = {};
function add(url, path) {
  const data = readFileSync(path);
  files.set(url, data);
  hashes[url] = createHash('sha256').update(data).digest('hex');
}
for (const name of ['browser.mjs', 'metrics.mjs', 'scenes.mjs', 'probes.mjs', 'commands.mjs', 'pacing.mjs']) {
  add('/' + name, join(here, name));
}
const web = 'crates/evani-render/web';
for (const [label, dir] of [['evani', root], ['base', args.baseline]]) {
  if (!config.engines.includes(label)) continue;
  const prefix = '/' + label + '/';
  for (const name of readdirSync(join(dir, web))) {
    if (/^[\w-]+\.mjs$/.test(name)) add(prefix + web + '/' + name, join(dir, web, name));
  }
  for (const file of ['evani_web_shaders.js', 'evani_web_shaders_bg.wasm']) {
    add(prefix + 'target/browser-material/' + file, join(dir, 'target/browser-material', file));
  }
  add(prefix + 'earcut.js', join(dir, web, 'node_modules/earcut/src/earcut.js'));
}
for (const file of ['three.webgpu.js', 'three.module.js', 'three.core.js', 'three.nodes.js', 'three.tsl.js']) {
  add('/three/' + file, join(here, 'node_modules/three/build', file));
}
for (const file of ['lighting/ClusteredLighting.js', 'tsl/lighting/ClusteredLightsNode.js']) {
  add('/addons/' + file, join(here, 'node_modules/three/examples/jsm', file));
}
files.set('/', Buffer.from('<!doctype html><meta charset="utf-8"><style>body{margin:0}canvas{display:block}</style>' +
  '<script type="importmap">{"imports":{"three/webgpu":"/three/three.webgpu.js","three/tsl":"/three/three.tsl.js"},' +
  '"scopes":{"/evani/":{"earcut":"/evani/earcut.js"},"/base/":{"earcut":"/base/earcut.js"}}}</script>' +
  '<link rel="icon" href="data:,"><canvas></canvas>'));
const server = createServer((request, response) => {
  const url = request.url, data = files.get(url);
  if (!data) return response.writeHead(404).end();
  response.writeHead(200, {
    'Cross-Origin-Opener-Policy': 'same-origin', 'Cross-Origin-Embedder-Policy': 'require-corp',
    'Cache-Control': 'no-store', 'Content-Type': url === '/' ? 'text/html' :
      url.endsWith('.wasm') ? 'application/wasm' : url.endsWith('.png') ? 'image/png' : 'text/javascript',
  });
  response.end(data);
});
await new Promise((done, reject) => server.once('error', reject).listen(0, '127.0.0.1', done));
const url = 'http://127.0.0.1:' + server.address().port + '/';
const flags = ['--enable-gpu', '--force-color-profile=srgb'];
if (config.uncapped) flags.push('--disable-frame-rate-limit', '--disable-gpu-vsync');
if (process.platform === 'darwin') flags.push('--use-angle=metal');
const report = { config, flags, hashes, created: new Date().toISOString(), runs: [], comparisons: [], instancingChecks: [] };
report.warnings = [];
if (config.seconds) {
  report.warnings.push('--seconds can produce different animation tick counts per renderer. Omit for fixed-tick comparisons.');
}
if (config.tiled && !config.scenes.includes('harbor')) {
  report.warnings.push('--tiled has no eligible scene. Only harbor uses local lights.');
}
if (config.bundles && config.scenes.every(s => s === 'instances' || s === 'surfaces')) {
  report.warnings.push('--bundles has no eligible scene. Each selected scene has fewer than 50 draws.');
}
if (args['auto-batch'] === 'true' && !config.engines.some(e => e === 'evani' || e === 'base')) {
  report.warnings.push('--auto-batch has no effect on Three.js renderers.');
}
if (config.threeObjects && !config.engines.some(e => e === 'evani' || e === 'base')) {
  report.warnings.push('--three-objects only changes the input scene for Evani.');
}
for (const warning of report.warnings) console.warn(warning);
report.runnerSha256 = createHash('sha256').update(readFileSync(fileURLToPath(import.meta.url))).digest('hex');
report.three = JSON.parse(readFileSync(join(here, 'package-lock.json'), 'utf8')).packages['node_modules/three'];
const write = () => writeFileSync(join(out, 'report.json'), JSON.stringify(report, null, 2) + '\n');
let chrome;
try {
  chrome = await startChrome({ chrome: args.chrome, width: config.width, height: config.height,
    flags, prefix: 'evani-compare-' });
  report.browser = chrome.version;
  const { cdp } = chrome;
  const { gpu } = await cdp.send('SystemInfo.getInfo');
  report.gpu = gpu.devices.map(({ vendorString, deviceString, driverVersion }) =>
    ({ vendorString, deviceString, driverVersion }));
  for (let round = 0; round < config.rounds; ++round) {
    const sameGrid = config.grid && ['draws', 'instances'].every(s => config.scenes.includes(s));
    const controls = new Map();
    for (const scene of config.scenes) {
      const trials = [];
      for (const engine of order(config.engines, round)) {
        const { targetId } = await cdp.send('Target.createTarget', { url: 'about:blank' });
        const { sessionId } = await cdp.send('Target.attachToTarget', { targetId, flatten: true });
        const send = (method, params) => cdp.send(method, params, sessionId, 240000);
        const errors = [];
        const onEvent = msg => {
          if (msg.sessionId !== sessionId) return;
          const { method, params } = msg;
          if (method === 'Runtime.exceptionThrown') errors.push(params.exceptionDetails.exception?.description);
          if (method === 'Runtime.consoleAPICalled' && params.type === 'error') {
            errors.push(params.args.map(a => a.value ?? a.description).join(' '));
          }
        };
        cdp.on(onEvent);
        const evaluate = async expression => {
          const answer = await send('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true });
          if (answer.exceptionDetails) throw new Error(answer.exceptionDetails.exception?.description ?? 'Page error');
          return answer.result.value;
        };
        try {
          await send('Runtime.enable');
          await send('Page.enable');
          await send('Emulation.setCPUThrottlingRate', { rate: config.cpuRate });
          await send('Emulation.setDeviceMetricsOverride', {
            width: config.width, height: config.height, deviceScaleFactor: 1, mobile: false,
          });
          await send('Emulation.setFocusEmulationEnabled', { enabled: true });
          const loaded = new Promise((done, reject) => {
            const timeout = setTimeout(() => {
              cdp.off(once);
              reject(new Error('Timed out loading the benchmark page'));
            }, 30000);
            const once = msg => {
              if (msg.sessionId === sessionId && msg.method === 'Page.loadEventFired') {
                clearTimeout(timeout);
                cdp.off(once);
                done();
              }
            };
            cdp.on(once);
          });
          await Promise.all([send('Page.navigate', { url }), loaded]);
          await send('Page.bringToFront');
          const options = JSON.stringify({ ...config, scene, engine });
          const result = await evaluate('import("/browser.mjs").then(m=>m.run(' + options + '))');
          await send('HeapProfiler.collectGarbage');
          result.heap = await send('Runtime.getHeapUsage');
          result.round = round + 1;
          const capture = async (frame, direct = false) => {
            await evaluate('window.showFrame(' + frame + ',' + direct + ')');
            const { data } = await send('Page.captureScreenshot', { format: 'png', fromSurface: true });
            const name = [scene, engine, result.round, frame].join('-') + (direct ? '-direct' : '') + '.png';
            const image = Buffer.from(data, 'base64');
            writeFileSync(join(out, name), image);
            files.set('/' + name, image);
            return '/' + name;
          };
          result.images = [await capture(0), await capture(90)];
          const compare = (a, b) => evaluate('import("/browser.mjs").then(m=>m.compareImages(' +
            JSON.stringify(a) + ',' + JSON.stringify(b) + ',' + config.width + ',' + config.height + '))');
          result.directDeltas = [];
          if (result.checkDirect) {
            for (const [i, frame] of [0, 90].entries()) {
              const reference = await capture(frame, true);
              result.directDeltas.push({ reference, ...await compare(result.images[i], reference) });
              files.delete(reference);
            }
          }
          Object.assign(result, await evaluate('window.auditCommands()'));
          if (errors.length) throw new Error(errors.join('\n'));
          result.motion = await compare(...result.images);
          result.valid = result.countsMatch && result.motion.lumaSD >= 10 && result.motion.mae > 0.1 &&
            result.directDeltas.every(d => visualMatch(d) && d.mae <= 0.2 && d.fractionOver32 <= 0.001);
          if (sameGrid && (scene === 'draws' || scene === 'instances')) {
            const prior = controls.get(engine);
            if (!prior) controls.set(engine, result);
            else {
              const deltas = [];
              for (const i of [0, 1]) deltas.push(await compare(result.images[i], prior.images[i]));
              const matched = result.valid && prior.valid && deltas.every(visualMatch) &&
                result.workload.objects === prior.workload.objects && result.workload.triangles === prior.workload.triangles;
              report.instancingChecks.push({ round: result.round, engine, matched, deltas });
              if (!matched) console.warn('Unmatched manual instancing control', engine, deltas);
              for (const key of prior.images) files.delete(key);
              controls.delete(engine);
            }
          }
          for (const prior of trials) {
            const deltas = [];
            for (const i of [0, 1]) deltas.push(await compare(result.images[i], prior.images[i]));
            const matched = result.valid && prior.valid && deltas.every(visualMatch) &&
              JSON.stringify(result.workload) === JSON.stringify(prior.workload);
            const sameTicks = result.timings.rafMs.n === prior.timings.rafMs.n;
            report.comparisons.push({ round: result.round, scene, a: prior.engine, b: engine, matched, sameTicks, deltas });
            if (!matched) console.warn('Unmatched', scene, prior.engine, engine, deltas);
          }
          trials.push(result);
          report.runs.push(result);
          write();
          const ms = stat => stat ? [stat.median, stat.p95, stat.p99].map(v => v.toFixed(3)).join('/') : 'n/a';
          const { cpuMs, gpuMs, rafMs, batchMs } = result.timings;
          console.log(result.round, scene, engine, 'CPU', ms(cpuMs), 'GPU', ms(gpuMs),
            'rAF', ms(rafMs), 'batch/frame', ms(batchMs), 'ms median/p95/p99',
            result.rafMode, 'FPS incl. tail', result.rafCompletedFps.toFixed(1),
            'batch FPS', result.completedFramesPerSecond.toFixed(1),
            'rAF >25ms', result.rafStallRatePct.toFixed(2) + '%', result.valid ? '' : 'INVALID');
          for (const warning of result.warnings) console.warn(scene, engine, warning);
          if (!result.valid) console.warn(result.workload, result.actual, result.motion, result.directDeltas, result.badFrames);
        } catch (error) {
          report.failure = { engine, scene, round: round + 1, errors, message: error.message };
          write();
          throw error;
        } finally {
          cdp.off(onEvent);
          await cdp.send('Target.closeTarget', { targetId });
        }
      }
      for (const run of trials) {
        if (controls.get(run.engine) !== run) for (const key of run.images) files.delete(key);
      }
    }
  }
  const lines = ['scene,engine,rounds,valid,allPairsMatched,cpuMedianMs,cpuP95Ms,gpuMedianMs,gpuP95Ms,rafMedianMs,rafP95Ms,batchMedianMs,batchP95Ms,rafFps,completedFramesPerSecond,usedHeapBytes,backingStorageBytes,' +
    'cpuP99Ms,rafP99Ms,batchP99Ms,physicalDraws,instances,triangles,batchedDraws,instancingMatched'];
  report.pacing = [];
  for (const scene of config.scenes) {
    for (const engine of config.engines) {
      const runs = report.runs.filter(run => run.engine === engine && run.scene === scene);
      const median = values => values.includes(undefined) ? '' : stats(values).median.toFixed(4);
      const times = ['cpuMs', 'gpuMs', 'rafMs', 'batchMs'].flatMap(key =>
        ['median', 'p95'].map(p => median(runs.map(run => run.timings[key]?.[p]))));
      const pairs = report.comparisons.filter(c => c.scene === scene && [c.a, c.b].includes(engine));
      const controls = report.instancingChecks.filter(c => c.engine === engine && ['draws', 'instances'].includes(scene));
      const pacing = pacingSummary(runs);
      report.pacing.push({ scene, engine, ...pacing });
      if (lines.length === 1) lines[0] += ',' + Object.keys(pacing).join(',');
      lines.push([scene, engine, runs.length, runs.every(r => r.valid), pairs.length ? pairs.every(c => c.matched) : '',
        ...times, median(runs.map(r => r.rafFps)), median(runs.map(r => r.completedFramesPerSecond)),
        median(runs.map(r => r.heap.usedSize)), median(runs.map(r => r.heap.backingStorageSize)),
        ...['cpuMs', 'rafMs', 'batchMs'].map(k => median(runs.map(r => r.timings[k].p99))),
        ...['draws', 'instances', 'triangles'].map(k => median(runs.map(r => r.actual[k]))),
        median(runs.map(r => r.rendererCounters.batchedDraws)), controls.length ? controls.every(c => c.matched) : '',
        ...Object.values(pacing).map(v => typeof v === 'number' && !Number.isInteger(v) ? v.toFixed(4) : v)].join(','));
    }
  }
  write();
  writeFileSync(join(out, 'summary.csv'), lines.join('\n') + '\n');
  if (report.runs.some(run => !run.valid) || report.comparisons.some(c => !c.matched) ||
      report.instancingChecks.some(c => !c.matched)) process.exitCode = 1;
} finally {
  server.close();
  await chrome?.stop();
}
