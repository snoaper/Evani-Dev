import {samplingWGSL} from './sampling.mjs'

// Floating-point output catches NaNs which disappear when mapped to bytes.
export async function checkSampling(device) {
    const format = 'rgba32float'
    const module = device.createShaderModule({code:samplingWGSL + /* wgsl */ `
        @group(0) @binding(0) var one: texture_2d<f32>;
        @group(0) @binding(1) var swatch: texture_2d<f32>;
        @group(0) @binding(2) var filtered: sampler;
        @vertex fn vertex(@builtin(vertex_index) i:u32)->@builtin(position) vec4f{
          return vec4f(select(-1.,3.,i==1u), select(-1.,3.,i==2u),0.,1.);
        }
        @fragment fn pixel(@builtin(position) p:vec4f)->@location(0) vec4f{
          let uv = vec2f(p.x/9.,(p.x + 5.*p.y)/16.);
          let base = evaniAlbedo(one,filtered,vec2f(0.));
          let constantUV = evaniAlbedo(swatch,filtered,vec2f(.5625));
          let actual = evaniAlbedo(swatch,filtered,uv);
          let standard = textureSample(swatch,filtered,uv);
          let strip = evaniAlbedo(swatch,filtered,vec2f(p.x/7.,.75));
          if (p.y < 1.) { return base; }
          if (p.y < 2.) { return constantUV; }
          if (p.y < 4.) { return abs(actual-standard); }
          return strip;
        }
    `})
    const pipeline = await device.createRenderPipelineAsync({
        layout:'auto', vertex:{module}, fragment:{module,targets:[{format}]},
    })
    const texture = n => device.createTexture({format:'rgba8unorm',size:[n,n],
        usage:GPUTextureUsage.COPY_DST | GPUTextureUsage.TEXTURE_BINDING})
    const one = texture(1), swatch = texture(8)
    const target = device.createTexture({format,size:[16,6],
        usage:GPUTextureUsage.COPY_SRC | GPUTextureUsage.RENDER_ATTACHMENT})
    const size = 6*256
    const copy = device.createBuffer({size,usage:GPUBufferUsage.COPY_DST|GPUBufferUsage.MAP_READ})
    try {
        const fallback = [206,109,47,175], centre = [91,133,205,255]
        const bytes = Uint8Array.from({length:256},(_,i)=>31+(i*53)%193)
        bytes.set(centre,(4*8+4)*4)
        device.queue.writeTexture({texture:one},Uint8Array.from(fallback),{bytesPerRow:4},[1,1])
        device.queue.writeTexture({texture:swatch},bytes,{bytesPerRow:32},[8,8])
        const sampler = device.createSampler({minFilter:'linear',magFilter:'linear',
            mipmapFilter:'linear',maxAnisotropy:8,addressModeU:'repeat',addressModeV:'repeat'})
        const group = device.createBindGroup({layout:pipeline.getBindGroupLayout(0),
            entries:[one.createView(),swatch.createView(),sampler].map((resource,binding)=>({binding,resource}))})
        const encoder = device.createCommandEncoder()
        const pass = encoder.beginRenderPass({colorAttachments:[
            {view:target.createView(),loadOp:'clear',storeOp:'store'},
        ]})
        pass.setPipeline(pipeline)
        pass.setBindGroup(0,group)
        pass.draw(3)
        pass.end()
        encoder.copyTextureToBuffer({texture:target},{buffer:copy,bytesPerRow:256},[16,6])
        device.queue.submit([encoder.finish()])
        await copy.mapAsync(GPUMapMode.READ)
        const values = new Float32Array(copy.getMappedRange())
        let error = 0
        for(let i=0;i<values.length;i++){
            const row=Math.floor(i/64),value=values[i]
            if(!Number.isFinite(value))throw Error('Non-finite material channel at '+i)
            if(row<2){
                const want=(row===0?fallback:centre)[i%4]/255
                if(Math.abs(value-want)>.005)throw Error('Constant material changed at '+i+' to '+value)
            }else if(row<4)error=Math.max(error,value)
            else if(value<.1||value>1)throw Error('One-dimensional UV failed at '+i)
        }
        if(error>.012)throw Error('Projected texture changed by '+error)
        return {channels:values.length,anisotropy:8,maxDifference:error}
    } finally {
        copy.destroy()
        target.destroy()
        swatch.destroy()
        one.destroy()
    }
}
