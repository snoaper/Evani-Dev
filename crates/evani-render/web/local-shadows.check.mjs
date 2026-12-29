import {localLightGrid,localLightsWGSL,uploadLocalLights} from './local-lights.mjs'
import {selectLocalShadows,packLocalShadows,localShadowWGSL} from './local-shadows.mjs'

// A knife edge on depth layer 1. Compare both light lobes with the clear
// layer, then move the blocker toward the lamp and measure the penumbra.
export async function checkLocalShadows(device) {
    const grid = localLightGrid([{center:[0,0,0],color:[4,3,2],radius:.1,reach:7}])
    const lamps = selectLocalShadows(grid,[0,0,-2],{extent:1.25})
    const {near,far} = lamps[0]
    const camera = packLocalShadows(lamps)
    const code = `
        @group(0) @binding(2) var shadows:texture_depth_2d_array;
        @group(0) @binding(3) var shadowSampler:sampler_comparison;
        @group(0) @binding(4) var<storage,read_write> samples:array<vec4f>;
        ${localShadowWGSL(0,1,{firstLayer:1})}
        ${localLightsWGSL(0,0,{shadows:true})}
        @compute @workgroup_size(64)
        fn main(@builtin(global_invocation_id) id:vec3u) {
            let x=(f32(id.x)-128.)/1024.;
            let p=vec3f(x,0.,-2.);
            let n=vec3f(0.,0.,1.);
            let out=evaniLocalLight(p,n,n,.3,.15);
            let visibility=evaniLocalVisibility(u32(evaniEmitters[1].z),p,n);
            let other=evaniLocalVisibility(98765u,p,n);
            samples[id.x]=vec4f(visibility,other,out.diffuse.r,out.specular.b);
        }`
    const module=device.createShaderModule({label:'Evani lamp edge check',code})
    const info=await module.getCompilationInfo()
    const errors=info.messages.filter(e=>e.type==='error')
    if(errors.length)throw Error(errors.map(e=>e.lineNum+' '+e.message).join('\n'))
    const pipeline=await device.createComputePipelineAsync({layout:'auto',compute:{module,entryPoint:'main'}})
    const edge=device.createShaderModule({code:`
        @vertex fn vs(@builtin(vertex_index) i:u32)->@builtin(position) vec4f{
            return vec4f(select(-1.,3.,i==1u),select(-1.,3.,i==2u),0.,1.);
        }
        override depthValue:f32;
        @fragment fn fs()->@builtin(frag_depth) f32 {return depthValue;}`})
    const size=256*16
    const lampsBuffer=uploadLocalLights(device,grid)
    const uniform=device.createBuffer({size:camera.byteLength,usage:GPUBufferUsage.UNIFORM|GPUBufferUsage.COPY_DST})
    device.queue.writeBuffer(uniform,0,camera)
    const target=device.createTexture({format:'depth24plus',size:[256,256,2],
        usage:GPUTextureUsage.TEXTURE_BINDING|GPUTextureUsage.RENDER_ATTACHMENT})
    const output=device.createBuffer({size,usage:GPUBufferUsage.STORAGE|GPUBufferUsage.COPY_SRC})
    const read=device.createBuffer({size,usage:GPUBufferUsage.MAP_READ|GPUBufferUsage.COPY_DST})
    const sampler=device.createSampler({compare:'less-equal',magFilter:'linear',minFilter:'linear'})
    const group=device.createBindGroup({layout:pipeline.getBindGroupLayout(0),entries:[
        {buffer:lampsBuffer},{buffer:uniform},target.createView(),sampler,{buffer:output},
    ].map((resource,binding)=>({resource,binding}))})
    async function measure(distance) {
        const depthValue=far*(distance-near)/(distance*(far-near))
        const occluder=device.createRenderPipeline({layout:'auto',vertex:{module:edge,entryPoint:'vs'},
            fragment:{module:edge,entryPoint:'fs',constants:{depthValue},targets:[]},
            depthStencil:{format:'depth24plus',depthWriteEnabled:true,depthCompare:'always'}})
        const encoder=device.createCommandEncoder()
        for(let i=0;i<2;i++){
            const view=target.createView({dimension:'2d',baseArrayLayer:i,arrayLayerCount:1})
            const pass=encoder.beginRenderPass({colorAttachments:[],depthStencilAttachment:{
                view,depthClearValue:1,depthLoadOp:'clear',depthStoreOp:'store'}})
            if(i){
                pass.setPipeline(occluder)
                pass.setScissorRect(0,0,128,256)
                pass.draw(3)
            }
            pass.end()
        }
        const test=encoder.beginComputePass()
        test.setPipeline(pipeline)
        test.setBindGroup(0,group)
        test.dispatchWorkgroups(4)
        test.end()
        encoder.copyBufferToBuffer(output,0,read,0,size)
        device.queue.submit([encoder.finish()])
        await read.mapAsync(GPUMapMode.READ)
        const result=new Float32Array(read.getMappedRange()).slice()
        read.unmap()
        if(!result.every(Number.isFinite)||result[0]>.001||result.at(-4)<.999||result[2]>.001||
            result[3]>.001||result.at(-2)<.1||result.at(-1)<.01)throw Error('Invalid local illumination')
        let width=0
        for(let i=0;i<256;i++){
            const v=result[4*i]
            if(result[4*i+1]!==1 || v<0 || v>1)throw Error('Visibility outside its emitter')
            if(v>.04 && v<.96)width++
        }
        return width
    }
    try {
        const contact=await measure(1.98), lifted=await measure(1.35)
        if(contact<1 || lifted<=contact*1.4)throw Error('Missing penumbra '+[contact,lifted])
        return {contact,lifted,samples:512}
    } finally {
        for(const item of [lampsBuffer,uniform,target,read,output])item.destroy()
    }
}
