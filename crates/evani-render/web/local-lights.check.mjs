import {localLightGrid, localLightsWGSL, uploadLocalLights} from './local-lights.mjs'

// Optional browser readback. Cross a cell edge, invert a lobe and verify
// that the finite cutoff, hemisphere selection and empty grid all work.
export async function checkLocalLights(device) {
    device.pushErrorScope('validation')
    const module = device.createShaderModule({code:localLightsWGSL(0,0)+`
        @group(0) @binding(1) var<storage, read_write> result: array<vec4f>;
        @compute @workgroup_size(1)
        fn testLight(@builtin(global_invocation_id) gid:vec3u) {
            let p = array<vec3f,7>(vec3f(-.0001,0.,0.), vec3f(.0001,0.,0.), vec3f(0.,4.,0.),
                vec3f(0.,-15.,0.), vec3f(0.,0.,1.), vec3f(0.,0.,2.5), vec3f(0.,0.,-2.5));
            let n = vec3f(0.,1.,0.);
            let s = evaniLocalLight(p[gid.x], n, n, .33, .2);
            result[gid.x]=vec4f(s.diffuse,s.specular.r);
        }
    `})
    const validation = await module.getCompilationInfo()
    for (const message of validation.messages) if (message.type==='error') throw Error(message.message)
    const pipeline = await device.createComputePipelineAsync({layout:'auto',compute:{module,entryPoint:'testLight'}})
    const size = 16 * 7
    const out = device.createBuffer({size,usage:GPUBufferUsage.STORAGE | GPUBufferUsage.COPY_SRC})
    const read = device.createBuffer({size,usage:GPUBufferUsage.MAP_READ | GPUBufferUsage.COPY_DST})
    async function sample(lights) {
        const sources = uploadLocalLights(device,localLightGrid(lights,1))
        try {
            const bind = device.createBindGroup({layout:pipeline.getBindGroupLayout(0),entries:[
                {binding:0,resource:{buffer:sources}}, {binding:1,resource:{buffer:out}},
            ]})
            const encoder=device.createCommandEncoder()
            const pass=encoder.beginComputePass()
            pass.setPipeline(pipeline)
            pass.setBindGroup(0,bind)
            pass.dispatchWorkgroups(7)
            pass.end()
            encoder.copyBufferToBuffer(out,0,read,0,size)
            device.queue.submit([encoder.finish()])
            await read.mapAsync(GPUMapMode.READ)
            const values=[...new Float32Array(read.getMappedRange())]
            read.unmap()
            if (!values.every(Number.isFinite)) throw Error('Invalid local light response')
            return values
        } finally { sources.destroy() }
    }
    try {
        const tube={center:[0,2,0],color:[5,3,2],reach:6,axis:[0,0,1.5],normal:[0,-1,0]}
        const [line,point,back,empty]=[
            await sample([tube]),await sample([{...tube,axis:[0,0,0]}]),
            await sample([{...tube,normal:[0,1,0]}]),await sample([])]
        const errors = await device.popErrorScope()
        if (errors) throw errors
        if (!(line[0] > line[1] && line[1] > line[2] && line[2] > 0 && line[3] > 0)) throw Error('Emitter color or reflection failed')
        if (Math.abs(line[0]-line[4])>.0001 || Math.abs(line[20]-line[24])>.0001) throw Error('Discontinuous finite light')
        if (line[8] || line[12] || back[0] || empty.some(x=>x!==0)) throw Error('Light crossed the source, cutoff or scene')
        if (!(point[0] > line[0] && line[19] > point[19])) throw Error('Expected an extended reflection along the tube')
        return {line:line.slice(0,4),point:point.slice(0,4),edge:line[20]}
    } finally { out.destroy();read.destroy() }
}
