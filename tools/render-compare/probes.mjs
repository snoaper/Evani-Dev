// Separate diagnostic runs. No API interception or query readback occurs
// during the CPU, animation-frame or completed-batch measurements.

// Different passes can run at the same time. Merge overlap in integer
// nanoseconds before converting to milliseconds. Keep gaps out and retain
// the original command order and per-pass intervals for auditing.
export function passTime(ticks) {
  if (!ticks.length || ticks.length % 2) throw new Error('Incomplete timestamp pairs');
  const spans = [];
  for (let i = 0; i < ticks.length; i += 2) {
    const start = ticks[i], end = ticks[i + 1];
    if (end < start) throw new Error('Invalid pass timestamps');
    spans.push([start, end]);
  }
  const intervalsNs = spans.map(([a, b]) => [Number(a - ticks[0]), Number(b - ticks[0])]);
  spans.sort(([a], [b]) => a < b ? -1 : a > b ? 1 : 0);
  let total = 0n, until = 0n;
  for (const [a, b] of spans) {
    if (b <= until) continue;
    total += b - (a > until ? a : until);
    until = b;
  }
  return { ms: Number(total) / 1e6, intervalsNs };
}

export async function webGpuProbe(device, draw, frames) {
  const count = frames * 16; // up to eight passes per frame
  const querySet = device.features.has('timestamp-query')
    ? device.createQuerySet({ type: 'timestamp', count }) : null;
  let cursor = 0;
  const records = [];
  const undo = [];
  const wrap = (object, key, handler) => {
    const original = object[key];
    object[key] = function (...args) {
      handler(records.at(-1), args);
      return original.apply(this, args);
    };
    undo.push(() => { object[key] = original; });
  };
  try {
    for (const key of ['beginRenderPass', 'beginComputePass']) {
      wrap(GPUCommandEncoder.prototype, key, (sample, args) => {
        sample.passes.push(key);
        if (!querySet) return;
        if (args[0]?.timestampWrites || cursor + 2 > count) throw new Error('Timestamp query conflict');
        args[0] = { ...args[0], timestampWrites: {
          querySet, beginningOfPassWriteIndex: cursor++, endOfPassWriteIndex: cursor++,
        } };
      });
    }
    wrap(GPUQueue.prototype, 'submit', sample => { sample.submits++; });
    wrap(GPURenderPassEncoder.prototype, 'executeBundles', (sample, [bundles]) => {
      sample.bundles += bundles.length;
    });
    wrap(GPUQueue.prototype, 'writeTexture', sample => { sample.textureWrites++; });
    wrap(GPUQueue.prototype, 'writeBuffer', (sample, [, , data, offset = 0, size]) => {
      const stride = data.BYTES_PER_ELEMENT ?? 1;
      sample.writeCalls++;
      sample.writeBytes += size === undefined ? data.byteLength - offset * stride : size * stride;
    });
    for (let frame = 0; frame < frames; ++frame) {
      records.push({ first: cursor, submits: 0, writeCalls: 0, writeBytes: 0, textureWrites: 0, bundles: 0, passes: [] });
      draw(frame);
    }
  } finally {
    for (const restore of undo) restore();
  }
  if (records.some(r => !r.submits || !r.passes.length)) throw new Error('Missing GPU submission');
  const gpuMs = [];
  if (querySet) {
    const size = cursor * 8;
    const dest = device.createBuffer({ size, usage: GPUBufferUsage.QUERY_RESOLVE | GPUBufferUsage.COPY_SRC });
    const read = device.createBuffer({ size, usage: GPUBufferUsage.COPY_DST | GPUBufferUsage.MAP_READ });
    const encoder = device.createCommandEncoder();
    encoder.resolveQuerySet(querySet, 0, cursor, dest, 0);
    encoder.copyBufferToBuffer(dest, 0, read, 0, size);
    device.queue.submit([encoder.finish()]);
    await read.mapAsync(GPUMapMode.READ);
    const ticks = new BigUint64Array(read.getMappedRange());
    for (const record of records) {
      const { first, passes } = record;
      const { ms, intervalsNs } = passTime(ticks.subarray(first, first + passes.length * 2));
      record.intervalsNs = intervalsNs;
      gpuMs.push(ms);
    }
    read.unmap();
    read.destroy();
    dest.destroy();
    querySet.destroy();
  }
  return { gpuMs, timer: querySet ? 'union of WebGPU render and compute intervals' : 'unavailable', records };
}

// Yield to a new task before polling. WebGL cannot signal completion while
// the same script task is still running. MessageChannel avoids nested timer
// clamping and does not wait a full refresh for each completed batch.
export function webGlDrain(gl) {
  const channel = new MessageChannel();
  return async () => {
    const fence = gl.fenceSync(gl.SYNC_GPU_COMMANDS_COMPLETE, 0);
    if (!fence) throw new Error('Failed to create a WebGL fence');
    gl.flush();
    const deadline = performance.now() + 30000;
    try {
      for (;;) {
        await new Promise(resolve => {
          channel.port1.onmessage = resolve;
          channel.port2.postMessage(null);
        });
        const status = gl.clientWaitSync(fence, 0, 0);
        if (status === gl.ALREADY_SIGNALED || status === gl.CONDITION_SATISFIED) return;
        if (status !== gl.TIMEOUT_EXPIRED) throw new Error('WebGL fence failed');
        if (performance.now() > deadline) throw new Error('Timed out waiting for WebGL completion');
      }
    } finally {
      channel.port1.onmessage = null;
      gl.deleteSync(fence);
    }
  };
}

export function checkedGlTimes(samples, wallMs, frameWallMs) {
  const invalid = samples.some((ms, i) => !Number.isFinite(ms) || ms <= 0 || ms > frameWallMs?.[i]) ||
    samples.reduce((sum, ms) => sum + ms, 0) > wallMs;
  return invalid ? { timer: 'invalid WebGL2 elapsed times', gpuMs: [], rejectedGpuMs: samples, wallMs, frameWallMs } :
    { timer: 'WebGL2 EXT_disjoint_timer_query', gpuMs: samples, wallMs, frameWallMs };
}

export async function webGlProbe(gl, draw, frames, drain) {
  const ext = gl.getExtension('EXT_disjoint_timer_query_webgl2');
  const empty = { gpuMs: [], timer: 'unavailable', records: [] };
  if (!ext) return empty;
  const queries = [], frameWallMs = [];
  try {
    gl.getParameter(ext.GPU_DISJOINT_EXT);
    const start = performance.now();
    for (let frame = 0; frame < frames; ++frame) {
      const query = gl.createQuery();
      queries.push(query);
      const before = performance.now();
      gl.beginQuery(ext.TIME_ELAPSED_EXT, query);
      draw(frame);
      gl.endQuery(ext.TIME_ELAPSED_EXT);
      // Some ANGLE/Metal drivers charge overlapping time to consecutive
      // queries. Separate them with a fence and reject impossible results.
      await drain();
      frameWallMs.push(performance.now() - before);
    }
    const wallMs = performance.now() - start;
    for (let i = 0; i < 120; ++i) {
      if (gl.getParameter(ext.GPU_DISJOINT_EXT)) return { ...empty, timer: 'disjoint' };
      if (queries.every(q => gl.getQueryParameter(q, gl.QUERY_RESULT_AVAILABLE))) {
        const times = queries.map(q => gl.getQueryParameter(q, gl.QUERY_RESULT) / 1e6);
        return { ...checkedGlTimes(times, wallMs, frameWallMs), records: [] };
      }
      await new Promise(requestAnimationFrame);
    }
    return { ...empty, timer: 'timeout' };
  } finally {
    for (const query of queries) gl.deleteQuery(query);
  }
}
