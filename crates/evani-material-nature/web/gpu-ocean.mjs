// Three deep-water bands in metres. X/Y are horizontal and Z points up.
// Sample both array views at xy / [512,96,16][layer] + 0.5/256, wrapping UV.
// Displacement = (Dx,Dy,Z,dZ/dt). Surface = (dZ/dX,dZ/dY,Jacobian,foam).
// Supply the contents of the Evani.Dev gpu-ocean/fft.wgsl shader and the
// caller's unsigned 32-bit world seed. No CPU-side texture data or readback.
export function makeFFT(device, oceanWGSL, seed) {
    if (!Number.isInteger(seed) || seed < 0 || seed > 0xffffffff) {
        throw new TypeError('An unsigned 32-bit ocean seed is required.');
    }
    const n = 256, layers = 3, levels = 9;
    const input = new Float32Array(16);
    new Uint32Array(input.buffer)[12] = seed;
    const uniforms = device.createBuffer({
        label: 'Ocean weather', size: input.byteLength,
        usage: GPUBufferUsage.UNIFORM | GPUBufferUsage.COPY_DST,
    });
    const scratch = device.createBuffer({
        label: 'Ocean row coefficients', size: n*n*layers*16, usage: GPUBufferUsage.STORAGE,
    });
    function arrayTexture(label, mipLevelCount) {
        return device.createTexture({
            label, size: [n,n,layers], format: 'rgba16float', mipLevelCount,
            usage: GPUTextureUsage.STORAGE_BINDING | GPUTextureUsage.TEXTURE_BINDING,
        });
    }
    const deformation = arrayTexture('Ocean displacement', 1);
    const displacement = deformation.createView({dimension:'2d-array'});
    const maps = [arrayTexture('Ocean surface A', levels), arrayTexture('Ocean surface B', levels)];
    const views = maps.map(t => t.createView({dimension:'2d-array'}));
    const slices = maps.map(t => Array.from({length:levels}, (_,baseMipLevel) =>
        t.createView({dimension:'2d-array',baseMipLevel,mipLevelCount:1})));

    const module = device.createShaderModule({label:'Directional ocean spectra', code:oceanWGSL});
    const pipeline = entryPoint => device.createComputePipeline({
        label:'Ocean '+entryPoint, layout:'auto', compute:{module,entryPoint},
    });
    const rowPipe = pipeline('rows'), columnPipe = pipeline('columns');
    const surfacePipe = pipeline('surface'), mipPipe = pipeline('mip');
    const bind = (pipe, resources) => device.createBindGroup({
        layout: pipe.getBindGroupLayout(0),
        entries: resources.map(([binding,resource]) => ({binding,resource})),
    });
    const rowGroup = bind(rowPipe, [[0,{buffer:uniforms}], [1,{buffer:scratch}]]);
    const columnGroup = bind(columnPipe, [[1,{buffer:scratch}], [2,displacement]]);
    const surfaceGroups = slices.map((chain,i) => bind(surfacePipe, [
        [0,{buffer:uniforms}], [3,displacement], [4,slices[1-i][0]], [5,chain[0]],
    ]));
    const mipGroups = slices.map(chain => chain.slice(1).map((out,i) =>
        bind(mipPipe, [[6,chain[i]], [7,out]])));

    let current = 0, lastTime = -Infinity;
    return {
        displacement,
        // Read this after step() so the shading pass sees the new history.
        get surface() { return views[current]; },
        step(encoder, w, dt, reset = false) {
            const clear = reset || w.time < lastTime || w.time - lastTime > 1;
            input[0] = w.time;
            input[1] = w.time === lastTime ? 0 : Math.min(.2, Math.max(0, dt));
            input[2] = w.wind;     input[3] = w.chop;
            input[4] = w.swell;    input[5] = w.swellPeriod;
            input[6] = w.foam;     input[7] = clear ? 1 : 0;
            input[8] = w.windX;    input[9] = w.windY;
            input[10] = w.swellX;  input[11] = w.swellY;
            device.queue.writeBuffer(uniforms, 0, input);
            lastTime = w.time;
            current = 1 - current;
            const pass = encoder.beginComputePass({label:'Ocean FFT, strain, foam and mip chain'});
            pass.setPipeline(rowPipe);
            pass.setBindGroup(0, rowGroup);
            pass.dispatchWorkgroups(n,layers);
            pass.setPipeline(columnPipe);
            pass.setBindGroup(0, columnGroup);
            pass.dispatchWorkgroups(n,layers);
            pass.setPipeline(surfacePipe);
            pass.setBindGroup(0, surfaceGroups[current]);
            pass.dispatchWorkgroups(n/8,n/8,layers);
            pass.setPipeline(mipPipe);
            for (let i=0; i<levels-1; i++) {
                const groups = Math.ceil((n >> (i+1))/8);
                pass.setBindGroup(0, mipGroups[current][i]);
                pass.dispatchWorkgroups(groups,groups,layers);
            }
            pass.end();
        },
        dispose() {
            uniforms.destroy();
            scratch.destroy();
            deformation.destroy();
            for (const map of maps) map.destroy();
        },
    };
}
