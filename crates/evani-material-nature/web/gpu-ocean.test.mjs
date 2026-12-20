import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { makeFFT } from './gpu-ocean.mjs';

const wgsl = readFileSync(new URL('../shaders/gpu-ocean/fft.wgsl', import.meta.url), 'utf8');

test('rejects missing and invalid seeds before using a device', () => {
    for (const seed of [undefined, -1, 0x100000000, 1.5]) {
        assert.throws(() => makeFFT(null, wgsl, seed), TypeError);
    }
});

test('one frame updates three fields and the entire current mip chain', t => {
    const calls = [], writes = [], released = [];
    // The test runner has no DOM. Supply only the WebGPU constants used by the host.
    for (const [name, flags] of Object.entries({
        GPUBufferUsage: { UNIFORM: 64, STORAGE: 128, COPY_DST: 8 },
        GPUTextureUsage: { STORAGE_BINDING: 8, TEXTURE_BINDING: 4 }
    })) {
        if (globalThis[name] === undefined) {
            globalThis[name] = flags;
            t.after(() => { delete globalThis[name]; });
        }
    }
    const resource = options => ({
        ...options,
        destroy() { released.push(options.label); },
        createView(view) { return { texture: this, ...view }; }
    });
    let pipeline, bindings;
    const device = {
        createBuffer: resource, createTexture: resource,
        createShaderModule({code}) { assert.equal(code, wgsl); return {}; },
        createComputePipeline({compute}) {
            return { name: compute.entryPoint, getBindGroupLayout() { return {}; } };
        },
        createBindGroup({entries}) {
            return Object.fromEntries(entries.map(e => [e.binding, e.resource]));
        },
        queue: { writeBuffer(buffer, offset, data) {
            assert.equal(buffer.size,64);
            assert.equal(offset,0);
            writes.push(data.slice());
        }}
    };
    const encoder = { beginComputePass() {
        return {
            setPipeline(p) { pipeline=p.name; },
            setBindGroup(index, b) { assert.equal(index,0); bindings=b; },
            dispatchWorkgroups(x,y,z=1) { calls.push({pipeline,bindings,x,y,z}); },
            end() {}
        };
    }};
    const fft=makeFFT(device,wgsl,0xfedcba98);
    const before=fft.surface;
    const weather={time:1,wind:12,chop:1,swell:2,swellPeriod:11,foam:1,windX:0,windY:1,swellX:1,swellY:0};
    fft.step(encoder,weather,1/60);
    assert.equal(new Uint32Array(writes[0].buffer)[12],0xfedcba98);
    assert.equal(writes[0][7],1);
    assert.notEqual(before,fft.surface);
    assert.equal(calls.length,11);
    assert.deepEqual(calls.map(c=>[c.pipeline,c.x,c.y,c.z]),[
        ['rows',256,3,1], ['columns',256,3,1], ['surface',32,32,3],
        ...[16,8,4,2,1,1,1,1].map(n=>['mip',n,n,3])
    ]);
    assert.equal(calls[2].bindings[4].texture,before.texture);
    assert.equal(calls[2].bindings[5].texture,fft.surface.texture);
    for(let i=0;i<8;i++){
        const {6:input,7:output}=calls[3+i].bindings;
        assert.equal(input.texture,fft.surface.texture);
        assert.equal(output.texture,input.texture);
        assert.equal(input.baseMipLevel,i);
        assert.equal(output.baseMipLevel,i+1);
    }
    fft.step(encoder,{...weather,time:1.04},.04);
    assert.equal(writes[1][7],0);
    assert.equal(fft.surface,before);
    fft.step(encoder,weather,.04);
    assert.equal(writes[2][7],1);
    fft.dispose();
    assert.equal(new Set(released).size,5);
});
