import {skinWGSL} from './skin.mjs'

// Evaluate on the actual host WebGPU backend. Covers normal incidence,
// terminator width by wavelength, concave tissue and opposing light/view.
export async function checkSkin(device) {
    const module = device.createShaderModule({code:skinWGSL + /* wgsl */ `
        @group(0) @binding(0) var<storage,read_write> readings:array<vec4f>;
        @compute @workgroup_size(1)
        fn main(@builtin(global_invocation_id) id:vec3u){
            let x = f32(id.x) / 128. - 1.;
            let y = sqrt(max(0., 1. - x*x));
            let n = vec3f(0.,0.,1.);
            let l = vec3f(y,0.,x);
            let a = evaniSkin(n,n,n,l,.49,.48,76.,0.,1.);
            let b = evaniSkin(n,n,n,l,.49,.48,76.,0.,.24);
            let c = evaniSkin(n,n,n,l,.49,.48,76.,.115,1.);
            readings[id.x*2u] = vec4f(a.diffuse, a.gloss);
            readings[id.x*2u+1u] = vec4f(b.gloss,b.environment,c.gloss,c.environment);
        }`})
    const pipeline = await device.createComputePipelineAsync({layout:'auto', compute:{module}})
    const size = 257 * 32
    const storage = device.createBuffer({size, usage:GPUBufferUsage.STORAGE | GPUBufferUsage.COPY_SRC})
    const copy = device.createBuffer({size, usage:GPUBufferUsage.MAP_READ | GPUBufferUsage.COPY_DST})
    try {
        const encoder = device.createCommandEncoder()
        const pass = encoder.beginComputePass()
        pass.setPipeline(pipeline)
        pass.setBindGroup(0, device.createBindGroup({
            layout:pipeline.getBindGroupLayout(0), entries:[{binding:0,resource:{buffer:storage}}],
        }))
        pass.dispatchWorkgroups(257)
        pass.end()
        encoder.copyBufferToBuffer(storage, 0, copy, 0, size)
        device.queue.submit([encoder.finish()])
        await copy.mapAsync(GPUMapMode.READ)
        const f = new Float32Array(copy.getMappedRange())
        for (let i = 0; i < f.length; i += 8) {
            for (let j = 0; j < 8; j++) {
                const x = f[i+j]
                if (!(Number.isFinite(x) && x >= 0 && x <= 1.)) throw Error('Invalid skin channel at ' + (i+j))
            }
            if (f[i+4] || f[i+5]) throw Error('Unmasked crevice')
            if (i > 0 && f[i] < f[i-8] - .00001) throw Error('Reversed diffuse response')
        }
        const normal = Array.from(f.slice(-8))
        const horizon = Array.from(f.slice(1024,1028))
        if (!(horizon[0]>horizon[1] && horizon[1]>horizon[2] && horizon[2]>0)) throw Error('Terminator is not dispersed')
        if (!(normal[0]>.96 && normal[3]>normal[6] && normal[6]>0)) throw Error('Invalid direct response')
        return {normal,horizon}
    } finally {
        copy.destroy()
        storage.destroy()
    }
}
