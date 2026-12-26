import { test } from 'node:test';
import assert from 'node:assert/strict';
import * as T from 'three';
import { Surface } from '../../crates/evani-render/web/device.mjs';
import { makeScene } from './scenes.mjs';

// Real authored objects, transforms and rendering paths. Count physical
// commands (including replay), without requiring a GPU on the test host.
function surface(options) {
  const draws = [];
  const noop = () => {};
  const commands = list => ({
    setBindGroup: noop, setPipeline: noop, setIndexBuffer: noop, setVertexBuffer: noop,
    drawIndexed: (count, instances) => list.push([count, instances]), draw: noop,
  });
  const pass = { ...commands(draws), end: noop,
    executeBundles(bundles) { for (const list of bundles) draws.push(...list); } };
  const device = {
    limits: { maxVertexBuffers: 8 }, features: new Set(), createSampler: () => ({}),
    createTexture: ({ size, format, mipLevelCount }) => ({
      width: size[0], height: size[1], depthOrArrayLayers: size[2], format, mipLevelCount,
      createView: () => ({}), destroy: noop,
    }),
    createCommandEncoder: () => ({ beginRenderPass: () => pass, finish: noop }),
    createRenderBundleEncoder() {
      const list = [];
      return { ...commands(list), finish: () => list };
    },
    createBindGroupLayout: noop, createPipelineLayout: noop, createShaderModule: noop,
    createBuffer: () => ({ destroy: noop }), createBindGroup: d => d,
    createRenderPipeline: d => ({ ...d, getBindGroupLayout: noop }), createRenderPipelineAsync: async d => d,
    queue: { writeBuffer: noop, writeTexture: noop, submit: noop },
  };
  const context = { configure: noop, unconfigure: noop, getCurrentTexture: () => ({ createView: noop }) };
  const canvas = { width: 256, height: 256, getContext: () => context };
  const r = new Surface({ device, format: 'bgra8unorm', surfaces: new Set(), options: { transfer: false },
    compiler: { material: (_, vs) => vs ? '@vertex' : '@fragment' } }, { canvas, antialias: false, ...options });
  function render(scene, camera) {
    draws.length = 0;
    r.render(scene, camera);
    r.flush();
    assert.equal(r.info.render.calls, draws.length);
    return draws;
  }
  return { r, render };
}

test('pinned stock fixtures keep triangle counts, live matrices and warm pipelines with and without bundles', async () => {
  for (const bundles of [false, true]) {
    for (const name of ['draws', 'materials', 'moving', 'instances']) {
      const { scene, camera, animate, workload } = makeScene(T, name, 1, { grid: 16 });
      const { r, render } = surface({ bundles, batchStock: T, autoBatch: true });
      const matrices = () => scene.children.filter(o => o.isMesh)
        .flatMap(o => [...o.modelViewMatrix.elements, ...o.normalMatrix.elements]);
      animate(0);
      await r.compileAsync(scene, camera);
      const programs = r.info.programs.length;
      for (const p of r.info.programs) {
        for (const b of p.desc.vertex.buffers) {
          assert.ok(Number.isInteger(b.arrayStride) && b.arrayStride > 0);
          for (const a of b.attributes) assert.ok(Number.isInteger(a.offset) && a.offset >= 0);
        }
      }
      for (const t of [0, 0.75]) {
        animate(t);
        r.options.autoBatch = false;
        assert.equal(render(scene, camera).length, workload.draws);
        const direct = matrices();
        r.options.autoBatch = true;
        const commands = render(scene, camera);
        if (name === 'moving') assert.ok(commands.length < workload.draws);
        else assert.equal(commands.length, name === 'draws' ? 7 : 2);
        assert.equal(commands.reduce((n, [count, instances]) => n + count * instances, 0), 3 * workload.triangles);
        assert.equal(r.info.programs.length, programs);
        assert.deepEqual(matrices(), direct);
      }
      r.dispose();
    }
  }
});

function repeated(options) {
  const { r, render } = surface(options);
  const g = new T.BoxGeometry(), m = new T.MeshStandardMaterial();
  const scene = new T.Scene(), camera = new T.PerspectiveCamera();
  camera.position.z = 5;
  r.sortObjects = false;
  for (let i = 0; i < 17; i++) {
    const o = new T.Mesh(g, m);
    o.position.x = i * 0.01;
    scene.add(o);
  }
  return { g, m, r, objects: scene.children, draw: () => render(scene, camera).map(d => d[1]) };
}

test('stock identities are opt-in per surface and an unknown or incomplete namespace stays direct', () => {
  const trusted = repeated({ batchStock: T });
  for (const options of [{}, { autoBatch: true }, { batchStock: T, bundles: true },
    { batchStock: { ...T, REVISION: 'unknown' } }, { batchStock: { ...T, BufferAttribute: undefined } }]) {
    const other = repeated(options);
    assert.equal(other.draw().length, 17);
    assert.deepEqual(trusted.draw(), [17]);
    other.r.dispose();
  }
  trusted.r.dispose();
});

test('an authored callback splits the live run, including callbacks installed by earlier draws', () => {
  const { r, objects, draw } = repeated({ batchStock: T });
  const events = [];
  objects[8].onBeforeRender = () => {
    assert.equal(objects[7].modelViewMatrix.elements[12], 0.07);
    objects[9].onAfterRender = () => events.push('next');
    events.push('before');
  };
  objects[8].onAfterRender = () => events.push('after');
  assert.deepEqual(draw(), [8, 1, 1, 1, 1, 1, 1, 1, 1, 1]);
  assert.deepEqual(events, ['before', 'after', 'next']);
  r.dispose();
});

test('a warmed run stops at newly authored hooks and can resume after they are removed', () => {
  const { r, g, m, objects, draw } = repeated({ batchStock: T });
  const events = [];
  assert.deepEqual(draw(), [17]);
  objects[8].onAfterRender = () => events.push('after');
  assert.deepEqual(draw(), [8, 1, 8]);
  delete objects[8].onAfterRender;
  g.index.onUpload(() => events.push('upload'));
  g.index.needsUpdate = true;
  assert.equal(draw().length, 17);
  delete g.index.onUploadCallback;
  m.onBeforeRender = () => { events.push('prepare'); delete m.onBeforeRender; };
  assert.deepEqual(draw(), [1, 16]);
  assert.deepEqual(draw(), [17]);
  assert.deepEqual(events, ['after', 'upload', 'prepare']);
  r.dispose();
});

test('material, upload, UV and nested matrix overrides retain their original invocation counts', () => {
  for (const change of [
    ({ m }, hit) => { m.onBeforeRender = hit; },
    ({ m }, hit) => { m.onBeforeCompile = hit; },
    ({ g }, hit) => g.index.onUpload(hit),
    ({ g }, hit) => g.attributes.position.onUpload(hit),
    ({ g }, hit) => {
      const b = new T.InterleavedBuffer(g.attributes.position.array, 3);
      b.onUpload(hit);
      g.setAttribute('position', new T.InterleavedBufferAttribute(b, 3, 0));
    },
    ({ m }, hit) => {
      m.map = new T.DataTexture(new Uint8Array(4), 1, 1);
      m.map.needsUpdate = true;
      m.map.onUpdate = hit;
    },
    ({ m }, hit) => {
      m.map = new T.DataTexture(new Uint8Array(4), 1, 1);
      m.map.offset.x = 0.25;
      m.map.updateMatrix = hit;
    },
    ({ objects }, hit) => {
      for (const o of objects) o.normalMatrix.transpose = function () { hit(); return this; };
    },
  ]) {
    const counts = [false, true].map(autoBatch => {
      const f = repeated({ batchStock: T, autoBatch });
      let n = 0;
      change(f, () => { n++; });
      assert.equal(f.draw().length, 17, String(change));
      f.r.dispose();
      return n;
    });
    assert.ok(counts[0] > 0, String(change));
    assert.equal(counts[0], counts[1], String(change));
  }
});
