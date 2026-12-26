import { test } from 'node:test';
import assert from 'node:assert/strict';
import * as E from '../../crates/evani-render/web/index.mjs';
import * as T from 'three/webgpu';
import { makeScene, allScenes, gridSize } from './scenes.mjs';
import { budget, order, pacingSummary, pixels, stats, verifyDraws, verifyCommands, visualMatch } from './metrics.mjs';
import { checkedGlTimes, passTime } from './probes.mjs';
import { frameQueue, maxInFlight, measurePacing, renderGroups, webGlFence, webGpuFence } from './pacing.mjs';
import { inspectCommands, uploadBytes } from './commands.mjs';

test('GPU time merges overlapping intervals, excludes idle gaps and preserves raw precision', () => {
  const origin = 2n ** 57n;
  const spans = [5, 10, 4, 8, 6, 9, 2, 2, 12, 14, 14, 17, 7, 11];
  const ticks = BigUint64Array.from(spans, n => origin + BigInt(n));
  assert.deepEqual(passTime(ticks), {
    ms: 12 / 1e6,
    intervalsNs: [[0, 5], [-1, 3], [1, 4], [-3, -3], [7, 9], [9, 12], [2, 6]],
  });
  assert.equal(passTime([1n, 1n]).ms, 0);
  assert.throws(() => passTime([3n]));
  assert.throws(() => passTime([10n, 9n]));
});

test('the first pair runs in opposite directions and the next pair rotates', () => {
  const engines = ['base', 'evani', 'three', 'webgl'];
  assert.deepEqual(order(engines, 0), engines);
  assert.deepEqual(order(engines, 1), ['webgl', 'three', 'evani', 'base']);
  assert.deepEqual(order(engines, 2), ['evani', 'three', 'webgl', 'base']);
  assert.deepEqual(order(engines, 3), ['base', 'webgl', 'three', 'evani']);
});

test('summaries retain long stalls, distinguish missing data and reject invalid times', () => {
  assert.deepEqual(stats([900, 2, 1, 3]), { n: 4, mean: 226.5, median: 2.5, p95: 900, p99: 900, max: 900 });
  assert.equal(stats(Array.from({ length: 20 }, (_, i) => i + 1)).p95, 19);
  assert.equal(stats([]), null);
  assert.throws(() => stats([NaN]));
  assert.throws(() => stats([-1]));
});

test('comparison rejects blank output and small regions of high pixel error', () => {
  const dark = new Uint8Array(100 * 4);
  const a = dark.slice();
  a.fill(240, 200);
  assert.equal(visualMatch(pixels(dark, dark)), false);
  assert.equal(pixels(a, dark).lumaSD, 0);
  assert.equal(pixels(dark, a).lumaSD, 0);
  assert.equal(visualMatch(pixels(a, a)), true);
  const b = a.slice();
  for (let i = 0; i < 4; ++i) b[4 * i] = 50;
  assert.equal(pixels(a, b).fractionOver32, 0.04);
  assert.equal(visualMatch(pixels(a, b)), false);
  assert.throws(() => pixels(a, new Uint8Array(4)));
});

test('the output triangle cannot hide missing draws or a missing shadow pass', () => {
  const workload = { draws: 2, triangles: 10, shadowDraws: 1, shadowTriangles: 4 };
  assert.ok(verifyDraws('evani', workload, { draws: 3, triangles: 14 }));
  assert.ok(verifyDraws('three', workload, { draws: 4, triangles: 15 }));
  assert.ok(!verifyDraws('three', workload, { draws: 3, triangles: 11 }));
  assert.ok(!verifyDraws('webgl', workload, { draws: 3, triangles: 15 }));
});

test('batch savings apply only to Evani when enabled and never excuse changed physical work', () => {
  const options = { engine: 'evani', width: 960, height: 540, samples: 4, autoBatch: true };
  const { workload } = makeScene(T, 'draws', 16 / 9, { grid: 8 });
  const rendererCounters = { draws: 2, triangles: 780, batchedDraws: 63 };
  const pass = { draws: 2, triangles: 780, instances: 65, shapes: { 12: 65 },
    width: 960, height: 540, samples: 4, resolve: true };
  const frame = { passes: [pass], rendererCounters };
  assert.ok(verifyCommands(options, workload, frame));
  assert.ok(!verifyCommands(options, workload, { ...frame, rendererCounters: { ...rendererCounters, draws: 3 } }));
  assert.ok(!verifyCommands({ ...options, autoBatch: false }, workload, frame));
  assert.ok(!verifyDraws('webgl', workload, rendererCounters, true));
  for (const change of [{ draws: 1 }, { triangles: 779 }, { instances: 64 }, { shapes: { 11: 65 } },
    { samples: 1 }, { width: 959 }, { height: 541 }, { resolve: false }]) {
    assert.ok(!verifyCommands(options, workload, { ...frame, passes: [{ ...pass, ...change }] }));
  }
  for (const batchedDraws of [-1, 0, 62, 63.5, 64]) {
    assert.ok(!verifyCommands(options, workload, { ...frame, rendererCounters: { ...rendererCounters, batchedDraws } }));
  }
});

test('r188 resolves the main pass before its output triangle and the shadow target is checked separately', () => {
  const options = { engine: 'three', width: 960, height: 540, samples: 4 };
  const { workload: w } = makeScene(T, 'harbor', 16 / 9);
  const shadow = { draws: w.shadowDraws, instances: w.shadowObjects, triangles: w.shadowTriangles,
    shapes: w.shadowShapes, instanced: w.shadowManual, width: 1024, height: 1024, samples: 1, resolve: false };
  const scene = { draws: w.draws, instances: w.objects, triangles: w.triangles,
    shapes: w.shapes, instanced: w.manual, width: 960, height: 540, samples: 4, resolve: true };
  const post = { draws: 1, instances: 1, triangles: 1, shapes: { 1: 1 },
    width: 960, height: 540, samples: 1, resolve: false };
  const valid = passes => verifyCommands(options, w, { bundles: 1, rendererCounters: { draws: 1, triangles: 1 }, passes });
  assert.ok(valid([shadow, scene, post]));
  assert.ok(!valid([scene, post]));
  assert.ok(!valid([{ ...shadow, width: 512 }, scene, post]));
  assert.ok(!valid([shadow, { ...scene, instanced: {} }, post]));
  assert.ok(!valid([shadow, { ...scene, samples: 1 }, { ...post, samples: 4 }]));
});

test('WebGL byte ranges respect source view offsets and exclude storage allocations', () => {
  const data = new Float32Array(20).subarray(3, 18);
  assert.equal(uploadBytes(data), 60);
  assert.equal(uploadBytes(data, 3, 0), 48);
  assert.equal(uploadBytes(data, 3, 2), 8);
  assert.equal(uploadBytes(data.buffer, 5), 75);
  assert.equal(uploadBytes([1, 2, 3]), 12);
  assert.equal(uploadBytes(8192), 0);
});

test('only submitted WebGPU commands count, including repeated executions of the same bundle', async () => {
  class GPUTexture {
    width = 64;
    height = 32;
    sampleCount = 4;
    createView() { return {}; }
  }
  class GPURenderBundleEncoder {
    drawIndexed() {}
    setBindGroup() {}
    finish() { return {}; }
  }
  class GPURenderPassEncoder {
    draw() {}
    executeBundles() {}
  }
  class GPUCommandEncoder {
    beginRenderPass() { return new GPURenderPassEncoder(); }
    finish() { return {}; }
  }
  class GPUQueue { submit() {} }
  const api = { GPUTexture, GPURenderBundleEncoder, GPURenderPassEncoder, GPUCommandEncoder, GPUQueue };
  const original = GPURenderPassEncoder.prototype.draw;
  const queue = new GPUQueue();
  let descriptor, bundle;
  const frames = await inspectCommands(null, async () => {
    await Promise.resolve();
    descriptor = { colorAttachments: [{ view: new GPUTexture().createView(), resolveTarget: {} }] };
    const encoder = new GPURenderBundleEncoder();
    encoder.setBindGroup(0, {});
    encoder.drawIndexed(36, 10);
    bundle = encoder.finish();
  }, () => {
    const unused = new GPUCommandEncoder();
    unused.beginRenderPass(descriptor).draw(120);
    unused.finish();
    const encoder = new GPUCommandEncoder();
    const pass = encoder.beginRenderPass(descriptor);
    pass.executeBundles([bundle, bundle]);
    pass.draw(3);
    queue.submit([encoder.finish()]);
    return { draws: 1, triangles: 1 };
  }, api);
  assert.deepEqual(frames.map(f => f.tick), [0, 45, 90]);
  for (const f of frames) {
    assert.deepEqual([f.draws, f.instances, f.triangles, f.bundles], [3, 21, 241, 2]);
    assert.deepEqual(f.instanced, { '12x10': 2 });
    assert.equal(f.bindings.setBindGroup, 2);
    assert.equal(f.passes.length, 1);
    assert.equal(f.passes[0].samples, 4);
    assert.equal(f.passes[0].resolve, true);
  }
  assert.equal(GPURenderPassEncoder.prototype.draw, original);
  await assert.rejects(inspectCommands(null, () => {}, () => {
    const pass = new GPUCommandEncoder().beginRenderPass(descriptor);
    pass.executeBundles([{}]);
  }, api), /Missing GPU bundle/);
  assert.equal(GPURenderPassEncoder.prototype.draw, original);
  await assert.rejects(inspectCommands(null, async () => { throw new Error('preparation fence failed'); },
    () => assert.fail('Unexpected render'), api), /preparation fence failed/);
  assert.equal(GPURenderPassEncoder.prototype.draw, original);
});

test('WebGL diagnostic distinguishes framebuffer passes and accounts for uniform and buffer uploads', async () => {
  class WebGLRenderingContext {
    uniformMatrix4fv() {}
    bindFramebuffer() {}
    bufferSubData() {}
    drawElements() {}
    drawArraysInstanced() {}
  }
  class WebGL2RenderingContext extends WebGLRenderingContext {
    TRIANGLES = 4;
    FRAMEBUFFER = 1;
    VIEWPORT = 2;
    SAMPLES = 3;
    getParameter(key) { return key === this.VIEWPORT ? [0, 0, 960, 540] : key === this.SAMPLES ? 4 : null; }
  }
  const gl = new WebGL2RenderingContext();
  const frames = await inspectCommands(gl, () => {}, () => {
    gl.bindFramebuffer(gl.FRAMEBUFFER, {});
    gl.drawElements(gl.TRIANGLES, 6);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.uniformMatrix4fv({}, false, new Float32Array(16));
    gl.bufferSubData(0, 0, new Uint32Array(12), 1, 3);
    gl.drawArraysInstanced(gl.TRIANGLES, 0, 36, 10);
    return { draws: 2, triangles: 122 };
  }, { WebGLRenderingContext, WebGL2RenderingContext });
  for (const f of frames) {
    assert.equal(f.passes.length, 2);
    assert.deepEqual([f.draws, f.instances, f.triangles], [2, 11, 122]);
    assert.deepEqual([f.uniformBytes, f.writeBytes], [64, 12]);
    assert.equal(f.bindings.bindFramebuffer, 2);
  }
  assert.ok(!Object.hasOwn(gl, 'drawElements'));
});

test('WebGL elapsed queries that exceed completed wall time remain available only as rejected evidence', () => {
  const samples = [1, 2, 3];
  assert.deepEqual(checkedGlTimes(samples, 7).gpuMs, samples);
  assert.deepEqual(checkedGlTimes(samples, 5).gpuMs, []);
  assert.deepEqual(checkedGlTimes(samples, 5).rejectedGpuMs, samples);
  assert.deepEqual(checkedGlTimes(samples, 7, [1.5, 1.5, 4]).gpuMs, []);
  assert.deepEqual(checkedGlTimes([0], 5).gpuMs, []);
});

test('budget misses and consecutive stalls distinguish jitter from slow frames', () => {
  const values = [16.7, 16.6, 40, 35, 18, 30, 2];
  assert.deepEqual(budget(values), { ms: 1000 / 60,
    over: { total: 5, longest: 4 }, stalls: { total: 3, longest: 2 } });
  assert.equal(stats(Array.from({ length: 100 }, (_, i) => i + 1)).p99, 99);
});

test('paced rendering waits on the oldest frame and reports completion beyond the final callback', async () => {
  let time = 0, pending = 0, peak = 0;
  const ticks = [];
  const draw = frame => { ticks.push(frame); time++; };
  const fence = () => {
    peak = Math.max(peak, ++pending);
    const complete = time + 50;
    return async () => { time = Math.max(time, complete); pending--; };
  };
  const raf = async () => (time += 8);
  const result = await measurePacing({ warmup: 2, frames: 4 }, draw, fence, raf, () => time);
  assert.deepEqual(ticks, [-2, -1, 0, 1, 2, 3]);
  assert.equal(peak, 3);
  assert.equal(pending, 0);
  assert.deepEqual(result.cpuMs, [1, 1, 1, 1]);
  assert.deepEqual(result.rafMs, [9, 9, 41, 9]);
  assert.deepEqual(result.rafTimestampMs, result.rafMs);
  assert.equal(result.rafDrainTailMs, 42);
  assert.equal(result.rafFps, 4000 / 68);
  assert.equal(result.rafCompletedFps, 4000 / 110);
});

test('fixed-duration mode still observes the frame minimum and drains short trials', async () => {
  for (const [seconds, frames, expected] of [[0, 1, 1], [1, 2, 4], [1, 5, 5]]) {
    let time = 0, finished = 0;
    const result = await measurePacing({ warmup: 0, frames, seconds }, () => {}, () => async () => { finished++; },
      async () => (time += 250), () => time);
    assert.equal(result.rafMs.length, expected);
    assert.equal(finished, expected);
    assert.equal(result.rafDrainTailMs, 0);
    assert.equal(result.rafCompletedFps, 4);
  }
});

test('throughput and query groups drain at most three frames, including a partial final group', async () => {
  for (const count of [1, 3, 8, 60, 64]) {
    let outstanding = 0;
    const ticks = [], groups = [];
    await renderGroups(count, tick => {
      ticks.push(tick);
      assert.ok(++outstanding <= 3);
    }, async () => {
      await Promise.resolve();
      groups.push(outstanding);
      outstanding = 0;
    });
    assert.equal(outstanding, 0);
    assert.deepEqual(ticks, Array.from({ length: count }, (_, i) => i));
    assert.equal(groups.length, Math.ceil(count / maxInFlight));
    if (count === 8) assert.deepEqual(groups, [3, 3, 2]);
  }
  await assert.rejects(renderGroups(4, () => {}, async () => { throw new Error('device lost'); }), /device lost/);
});

test('WebGPU fences are issued on submit and surface early rejections when awaited', async () => {
  let issued = 0;
  const fence = webGpuFence({ queue: { onSubmittedWorkDone() {
    issued++;
    return issued === 1 ? Promise.reject(new Error('lost')) : Promise.resolve();
  } } });
  const queue = frameQueue(fence);
  await queue.submitted();
  assert.equal(issued, 1);
  await queue.submitted();
  await assert.rejects(queue.submitted(), /lost/);
  await queue.finish();
  assert.equal(issued, 3);
});

test('WebGL issues fences before polling, waits with zero timeout and deletes every sync', async t => {
  // The benchmark page normally owns these ports until its tab closes.
  // Node's MessagePort can keep a test worker alive after removing a listener.
  const channel = new MessageChannel();
  t.after(() => { channel.port1.close(); channel.port2.close(); });
  t.mock.method(globalThis, 'MessageChannel', function () { return channel; });
  let created = 0, flushed = 0;
  const deleted = [], polled = [];
  const gl = {
    SYNC_GPU_COMMANDS_COMPLETE: 1, ALREADY_SIGNALED: 2, CONDITION_SATISFIED: 3, TIMEOUT_EXPIRED: 4,
    fenceSync(kind, flags) {
      assert.equal(kind, this.SYNC_GPU_COMMANDS_COMPLETE);
      assert.equal(flags, 0);
      return ++created;
    },
    flush() { flushed++; },
    clientWaitSync(fence, flags, timeout) {
      assert.equal(flags, 0);
      assert.equal(timeout, 0);
      polled.push(fence);
      return polled.length === 1 ? this.TIMEOUT_EXPIRED : this.ALREADY_SIGNALED;
    },
    deleteSync(fence) { deleted.push(fence); },
  };
  const fence = webGlFence(gl);
  const queue = frameQueue(fence);
  await queue.submitted();
  await queue.submitted();
  assert.deepEqual(polled, []);
  await queue.submitted();
  assert.equal(flushed, 3);
  assert.deepEqual(deleted, [1]);
  await queue.finish();
  assert.deepEqual(polled, [1, 1, 2, 3]);
  assert.deepEqual(deleted, [1, 2, 3]);
  gl.clientWaitSync = () => -1;
  await assert.rejects(fence()(), /WebGL fence failed/);
  assert.deepEqual(deleted, [1, 2, 3, 4]);
});

test('pacing summaries weight stall rates by samples and retain bad rounds and isolated hitches', () => {
  const runs = [[16, 25, 30], [40, 35, 10, 10], [...Array(99).fill(16), 300]].map((values, i) => ({
    round: i + 1, rafMode: 'browser-paced',
    timings: { rafMs: stats(values), rafTimestampMs: stats(values), cpuMs: stats(values) },
    budget60Hz: { rafMs: budget(values) },
    rafCompletedFps: 60 - i, completedFramesPerSecond: 90 - i, rafDrainTailMs: i,
  }));
  assert.deepEqual(pacingSummary(runs), {
    rafMode: 'browser-paced', rafSamples: 107, rafCompletedFps: 59, rafDrainTailMs: 1, rafTimestampP99Ms: 30,
    rafStalls: 4, rafStallRatePct: 400 / 107, rafLongestStall: 2,
    worstRafP99Round: 2, worstRafP99Ms: 40, worstRafMaxMs: 300, worstRafDrainTailMs: 2,
    worstCpuP99Ms: 40, minRafCompletedFps: 58, minCompletedFramesPerSecond: 88,
  });
  assert.throws(() => pacingSummary([]));
  assert.throws(() => pacingSummary([...runs, { ...runs[0], rafMode: 'uncapped-requested' }]));
});

function elements(a, b) {
  assert.equal(a.length, b.length);
  for (let i = 0; i < a.length; ++i) {
    if (!(Math.abs(a[i] - b[i]) <= 1e-6)) assert.fail('Different elements at ' + i);
  }
}

function collect(scene) {
  const list = [];
  scene.traverse(obj => list.push(obj));
  return list;
}

test('bounded grids preserve default counts and camera framing while varying submissions', () => {
  assert.equal(gridSize('draws'), 32);
  assert.equal(gridSize('instances'), 128);
  assert.equal(gridSize('draws', 128), 128);
  assert.equal(gridSize('instances', 512), 512);
  for (const n of [7, 42.5, 129, Infinity, NaN]) assert.throws(() => gridSize('draws', n));
  assert.throws(() => gridSize('instances', 513));
  const a = makeScene(E, 'draws', 16 / 9, { grid: 15, hemisphere: true });
  const b = makeScene(T, 'instances', 16 / 9, { grid: 15, hemisphere: true });
  const c = makeScene(E, 'draws', 16 / 9, { grid: 8 });
  for (const setup of [a, b, c]) {
    setup.animate(1.25);
    setup.camera.updateMatrixWorld();
    setup.scene.updateMatrixWorld();
  }
  assert.equal(a.workload.objects, 226);
  assert.equal(a.workload.draws, 226);
  assert.equal(b.workload.draws, 2);
  assert.equal(a.workload.triangles, 226 * 12);
  assert.equal(b.workload.triangles, a.workload.triangles);
  assert.equal(a.workload.lights, 2);
  elements(a.camera.matrixWorld.elements, b.camera.matrixWorld.elements);
  elements(a.camera.matrixWorld.elements, c.camera.matrixWorld.elements);
  const individual = collect(a.scene).filter(o => o.isMesh).slice(1);
  const batch = collect(b.scene).find(o => o.isInstancedMesh);
  const pose = new T.Matrix4();
  individual.forEach((mesh, i) => {
    batch.getMatrixAt(i, pose);
    elements(mesh.matrixWorld.elements, pose.elements);
  });
});

test('new stress fixtures move objects or edit independent materials with no camera motion', () => {
  for (const name of ['moving', 'materials']) {
    const setup = makeScene(E, name, 16 / 9, { grid: 10 });
    const meshes = collect(setup.scene).filter(o => o.isMesh).slice(1);
    const view = t => {
      setup.animate(t);
      setup.camera.updateMatrixWorld();
      setup.scene.updateMatrixWorld();
      return {
        camera: [...setup.camera.matrixWorld.elements],
        transforms: meshes.map(o => [...o.matrixWorld.elements]),
        materials: meshes.map(o => [...o.material.color.toArray(), o.material.roughness]),
      };
    };
    const a = view(0), b = view(1.5);
    assert.deepEqual(a.camera, b.camera);
    if (name === 'moving') {
      assert.equal(new Set(meshes.map(o => o.geometry)).size, 3);
      assert.deepEqual(a.materials, b.materials);
      assert.ok(a.transforms.every((m, i) => m[13] !== b.transforms[i][13]));
    } else {
      assert.equal(new Set(meshes.map(o => o.material)).size, 100);
      assert.deepEqual(a.transforms, b.transforms);
      assert.ok(a.materials.every((m, i) => m[3] !== b.materials[i][3]));
    }
    assert.deepEqual(view(0), a);
  }
});

for (const name of allScenes) {
  test(name + ' matches Three r188 geometry, textures, materials, lights and animated transforms', () => {
    assert.equal(T.REVISION, '188');
    const a = makeScene(E, name, 16 / 9), b = makeScene(T, name, 16 / 9);
    assert.deepEqual(a.workload, b.workload);
    const left = collect(a.scene), right = collect(b.scene);
    assert.equal(left.length, right.length);
    const checked = new Set();
    for (const [i, x] of left.entries()) {
      const y = right[i];
      assert.equal(x.type, y.type);
      if (x.isLight) {
        elements(x.color.toArray(), y.color.toArray());
        assert.equal(x.intensity, y.intensity);
        assert.equal(x.castShadow, y.castShadow);
      }
      if (!x.isMesh) continue;
      assert.equal(x.frustumCulled, false);
      assert.equal(y.frustumCulled, false);
      for (const prop of ['castShadow', 'receiveShadow']) assert.equal(x[prop], y[prop]);
      for (const prop of ['instanceMatrix', 'instanceColor']) {
        if (x[prop] || y[prop]) elements(x[prop].array, y[prop].array);
      }
      const m = x.material, n = y.material;
      if (!checked.has(m)) {
        checked.add(m);
        elements(m.color.toArray(), n.color.toArray());
        for (const key of ['type', 'metalness', 'roughness', 'side']) assert.equal(m[key], n[key]);
        assert.equal(!!m.flatShading, !!n.flatShading); // absent on Three's unlit sky material
        for (const key of ['map', 'aoMap', 'roughnessMap', 'metalnessMap', 'normalMap']) {
          if (!m[key] && !n[key]) continue;
          assert.equal(m[key].colorSpace, n[key].colorSpace);
          for (const prop of ['minFilter', 'magFilter', 'wrapS', 'wrapT', 'generateMipmaps', 'flipY']) {
            assert.equal(m[key][prop], n[key][prop]);
          }
          elements(m[key].repeat.toArray(), n[key].repeat.toArray());
          assert.deepEqual(m[key].image.data, n[key].image.data);
        }
      }
      if (!checked.has(x.geometry)) {
        checked.add(x.geometry);
        elements(x.geometry.index.array, y.geometry.index.array);
        for (const key of ['position', 'normal', 'uv']) {
          elements(x.geometry.attributes[key].array, y.geometry.attributes[key].array);
        }
      }
    }
    for (const t of [0, 0.5, 1.5]) {
      for (const s of [a, b]) {
        s.animate(t);
        s.scene.updateMatrixWorld();
        s.camera.updateMatrixWorld();
      }
      elements(a.camera.matrixWorld.elements, b.camera.matrixWorld.elements);
      for (const [i, x] of left.entries()) {
        elements(x.matrixWorld.elements, right[i].matrixWorld.elements);
        if (x.isMesh && name === 'materials') {
          elements(x.material.color.toArray(), right[i].material.color.toArray());
          assert.equal(x.material.roughness, right[i].material.roughness);
        }
      }
    }
  });
}
