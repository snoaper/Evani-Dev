import {ocularWGSL} from './ocular.mjs'

// WebGPU numeric test for the optical helper. Use an existing device.
// No scene or browser globals other than the WebGPU constants are required.
export async function checkOcular(device) {
    const count = 256
    const code = ocularWGSL + /* wgsl */ `
        @group(0) @binding(0) var<storage,read_write> out:array<vec4f>;
        @compute @workgroup_size(64)
        fn main(@builtin(global_invocation_id) id:vec3u) {
            let j = id.x;
            let x = f32(j) / 255.;
            let c = 1. - x;
            let a = sqrt(max(0.,1.-c*c));
            let right = vec3f(a,0.,c);
            let left = vec3f(-a,0.,c);
            let test = evaniCornea(vec2f(0.),right,.71,.53);
            out[4u*j] = vec4f(test.iris,test.reflectance,test.transmission);
            let p = evaniCornea(vec2f(1.4*x,0.),right,.71,.53);
            let q = evaniCornea(vec2f(-1.4*x,0.),left,.71,.53);
            let z = evaniCornea(vec2f(0.,1.4*x),vec3f(0.,a,c),.71,.53);
            out[4u*j+1u] = vec4f(p.iris.x,q.iris.x,z.iris.y,p.transmission);
            out[4u*j+2u] = evaniIris(vec2f(1.25*x,0.),vec3f(.146,.072,.033),.312,.432,.012);
            out[4u*j+3u] = vec4f(
                evaniEyeHighlight(1.,.004,x),
                evaniEyeHighlight(.96,.004,x),
                evaniIris(vec2f(x,.3),vec3f(.102,.202,.209),.11,.35,.77).ra
            );
        }
    `
    const module = device.createShaderModule({code, label:'Evani ocular checks'})
    const {messages} = await module.getCompilationInfo()
    const errors = messages.filter(x => x.type === 'error')
    if (errors.length) throw Error(errors.map(x => x.lineNum+' '+x.message).join('\n'))
    const pipeline = await device.createComputePipelineAsync({layout:'auto',compute:{module,entryPoint:'main'}})
    const size = count*16*4
    const output = device.createBuffer({size,usage:GPUBufferUsage.STORAGE|GPUBufferUsage.COPY_SRC})
    const readback = device.createBuffer({size,usage:GPUBufferUsage.COPY_DST|GPUBufferUsage.MAP_READ})
    let maxError = 0
    function check(value,label,i) {
        if (!value) throw Error(label+' at sample '+i)
    }
    try {
        const group = device.createBindGroup({layout:pipeline.getBindGroupLayout(0),
            entries:[{binding:0,resource:{buffer:output}}]})
        const encoder = device.createCommandEncoder()
        const pass = encoder.beginComputePass()
        pass.setPipeline(pipeline)
        pass.setBindGroup(0,group)
        pass.dispatchWorkgroups(count/64)
        pass.end()
        encoder.copyBufferToBuffer(output,0,readback,0,size)
        device.queue.submit([encoder.finish()])
        await readback.mapAsync(GPUMapMode.READ)
        const samples = new Float32Array(readback.getMappedRange())
        for (let i=0;i<count;i++) {
            const k=i*16, s=samples.subarray(k,k+16)
            check(s.every(Number.isFinite),'non-finite sample',i)
            const c=1-i/(count-1), sinT=Math.sqrt(1-c*c)/1.376
            const cosT=Math.sqrt(1-sinT*sinT)
            const rs=(c-1.376*cosT)/(c+1.376*cosT)
            const rp=(1.376*c-cosT)/(1.376*c+cosT)
            const error=Math.max(Math.abs(s[0]+.53*sinT/cosT),Math.abs(s[1]),
                Math.abs(s[2]-.5*(rs*rs+rp*rp)),Math.abs(s[4]+s[5]),Math.abs(s[4]-s[6]))
            maxError=Math.max(maxError,error)
            check(error<.00008,'ray, symmetry or Fresnel mismatch',i)
            check(s[3]>=0&&s[7]>=0&&s[2]+s[3]<=1.00001&&s[2]+s[7]<=1.00001,'energy bound',i)
            check(s.subarray(8).every(x=>x>=0&&x<=1.00001),'pigment or highlight range',i)
            if (i<80) check(s[8]<.003&&s[11]>.99,'pupil',i)
            if (i>92&&i<186) check(s[8]>.039&&s[11]>.99,'exposed iris',i)
            if (i>211) check(s[11]<.001,'iris edge',i)
            check(s[12]>s[13]&&(!i||s[12]<=samples[k-4]+.00001),'filtered highlight',i)
        }
        return {samples:count,values:samples.length,maxError}
    } finally {
        if (readback.mapState==='mapped') readback.unmap()
        readback.destroy()
        output.destroy()
    }
}
