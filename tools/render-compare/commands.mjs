// Untimed command evidence. Renderer counters can omit work in bundles or
// report logical meshes. Follow the actual API calls through submission.
function totals() {
  return { draws: 0, instances: 0, triangles: 0, shapes: {}, instanced: {}, bindings: {}, bundles: 0 };
}

function draw(pass, count, instances = 1) {
  const shape = count / 3;
  if (!Number.isInteger(shape) || shape <= 0 || !Number.isInteger(instances) || instances <= 0) {
    throw new Error('Empty or partial triangle draw');
  }
  pass.draws++;
  pass.instances += instances;
  pass.triangles += shape * instances;
  pass.shapes[shape] = (pass.shapes[shape] ?? 0) + instances;
  if (instances > 1) {
    const key = shape + 'x' + instances;
    pass.instanced[key] = (pass.instanced[key] ?? 0) + 1;
  }
}

function append(dest, src) {
  for (const key of ['draws', 'instances', 'triangles', 'bundles']) dest[key] += src[key];
  for (const kind of ['shapes', 'instanced', 'bindings']) {
    for (const [key, count] of Object.entries(src[kind])) dest[kind][key] = (dest[kind][key] ?? 0) + count;
  }
}

function webgpu(hook, current, api) {
  const { GPUTexture, GPUCommandEncoder, GPURenderBundleEncoder, GPURenderPassEncoder, GPUQueue } = api;
  const views = new WeakMap(), commands = new WeakMap(), passes = new WeakMap(), bundles = new WeakMap();
  hook(GPUTexture.prototype, 'createView', (texture, [descriptor], view) => {
    const mip = descriptor?.baseMipLevel ?? 0;
    views.set(view, { width: Math.max(1, texture.width >> mip), height: Math.max(1, texture.height >> mip),
      format: texture.format, samples: texture.sampleCount });
  });
  hook(GPUCommandEncoder.prototype, 'beginRenderPass', (encoder, [desc], pass) => {
    const color = desc.colorAttachments[0];
    const target = views.get(color?.view ?? desc.depthStencilAttachment?.view);
    const record = { ...totals(), ...target, resolve: !!color?.resolveTarget };
    passes.set(pass, record);
    if (!commands.has(encoder)) commands.set(encoder, []);
    commands.get(encoder).push(record);
  });
  for (const proto of [GPURenderBundleEncoder.prototype, GPURenderPassEncoder.prototype]) {
    function record(pass) {
      if (!passes.has(pass)) passes.set(pass, totals());
      return passes.get(pass);
    }
    for (const key of ['setPipeline', 'setBindGroup', 'setVertexBuffer', 'setIndexBuffer']) {
      hook(proto, key, pass => {
        const bindings = record(pass).bindings;
        bindings[key] = (bindings[key] ?? 0) + 1;
      });
    }
    for (const key of ['draw', 'drawIndexed']) {
      hook(proto, key, (pass, [count, instances]) => draw(record(pass), count, instances));
    }
    for (const key of ['drawIndirect', 'drawIndexedIndirect']) {
      hook(proto, key, () => { throw new Error('Indirect commands require argument readback'); });
    }
  }
  hook(GPURenderBundleEncoder.prototype, 'finish', (encoder, _, bundle) => {
    bundles.set(bundle, passes.get(encoder) ?? totals());
  });
  hook(GPURenderPassEncoder.prototype, 'executeBundles', (pass, [list]) => {
    const dest = passes.get(pass);
    for (const bundle of list) {
      if (!bundles.has(bundle)) throw new Error('Missing GPU bundle recording');
      append(dest, bundles.get(bundle));
      dest.bundles++;
    }
  });
  hook(GPUCommandEncoder.prototype, 'finish', (encoder, _, buffer) => {
    commands.set(buffer, commands.get(encoder) ?? []);
  });
  hook(GPUQueue.prototype, 'submit', (_, [buffers]) => {
    for (const buffer of buffers) {
      if (!commands.has(buffer)) throw new Error('Unknown command buffer');
      current().passes.push(...commands.get(buffer));
    }
  });
}

// Offsets and lengths in WebGL2 are elements of the source typed array.
// A numeric bufferData size allocates storage without uploading client data.
export function uploadBytes(data, offset = 0, length = 0) {
  if (typeof data === 'number' || data == null) return 0;
  const stride = data.BYTES_PER_ELEMENT ?? 1;
  return length ? stride * length : (data.byteLength ?? data.length * 4) - stride * offset;
}

function webgl(gl, hook, current, api) {
  let target, pass;
  for (const name of ['bindBuffer', 'bindVertexArray', 'bindTexture', 'bindFramebuffer', 'useProgram']) {
    hook(gl, name, (_, [kind, value]) => {
      const counts = current().bindings;
      counts[name] = (counts[name] ?? 0) + 1;
      if (name === 'bindFramebuffer' && kind !== gl.READ_FRAMEBUFFER && target !== value) {
        target = value;
        pass = undefined;
      }
    });
  }
  for (const name of ['drawElements', 'drawElementsInstanced', 'drawArrays', 'drawArraysInstanced']) {
    hook(gl, name, (_, args) => {
      if (args[0] !== gl.TRIANGLES) throw new Error('Unexpected primitive');
      if (!pass || current().passes.at(-1) !== pass) {
        const [, , width, height] = gl.getParameter(gl.VIEWPORT);
        pass = { ...totals(), width, height, samples: gl.getParameter(gl.SAMPLES) || 1,
          defaultFramebuffer: gl.getParameter(gl.DRAW_FRAMEBUFFER_BINDING) === null };
        current().passes.push(pass);
      }
      draw(pass, args[name.includes('Elements') ? 1 : 2], name.endsWith('Instanced') ? args.at(-1) : 1);
    });
  }
  for (const name of ['bufferData', 'bufferSubData']) {
    hook(gl, name, (_, args) => {
      const data = args[name === 'bufferData' ? 1 : 2];
      current().writeCalls++;
      current().writeBytes += uploadBytes(data, args[3], args[4]);
    });
  }
  // Estimate the payload of ordinary uniforms separately. These are GL API
  // arguments, not a measurement of driver memory traffic.
  const names = [api.WebGLRenderingContext.prototype, api.WebGL2RenderingContext.prototype]
    .flatMap(Object.getOwnPropertyNames);
  for (const name of new Set(names)) {
    if (!/^uniform(?:Matrix)?[1-4](?:x[2-4])?(?:f|u?i)v?$/.test(name)) continue;
    hook(gl, name, (_, args) => {
      const i = name.includes('Matrix') ? 2 : 1;
      current().uniformCalls++;
      current().uniformBytes += name.endsWith('v') ?
        uploadBytes(args[i], args[i + 1], args[i + 2]) : (args.length - 1) * 4;
    });
  }
}

export async function inspectCommands(gl, prepare, render, api = globalThis) {
  const restore = [];
  function hook(object, name, fn) {
    const original = object[name];
    const own = Object.hasOwn(object, name);
    object[name] = function (...args) {
      const result = original.apply(this, args);
      fn(this, args, result);
      return result;
    };
    restore.push(() => {
      if (own) object[name] = original;
      else delete object[name];
    });
  }
  const fresh = () => ({ ...totals(), passes: [], ...gl && {
    writeCalls: 0, writeBytes: 0, uniformCalls: 0, uniformBytes: 0,
  } });
  let frame = fresh();
  try {
    if (gl) webgl(gl, hook, () => frame, api);
    else webgpu(hook, () => frame, api);
    // Layout changes can queue two preparation renders. Finish them before
    // submitting the three independent audit frames.
    await prepare();
    return [0, 45, 90].map(tick => {
      frame = fresh();
      frame.tick = tick;
      frame.rendererCounters = { ...render(tick) };
      for (const pass of frame.passes) append(frame, pass);
      return frame;
    });
  } finally {
    for (const undo of restore.reverse()) undo();
  }
}
