import {cinematicResolve} from './cinematic.mjs'

// Optional browser check. A host may supply an existing WebGPU device. The
// synthetic scene contains a hard depth step and an isolated bright strip.
export async function checkCinematic(device) {
    const own = !device
    if (own) {
        const adapter = await navigator.gpu?.requestAdapter()
        if (!adapter) throw Error('WebGPU unavailable')
        device = await adapter.requestDevice()
    }
    const format = 'rgba8unorm'
    const slots = 'fn slot_tonemap(c: vec3f) -> vec3f { return c / (1. + c); }'
    const resolve = await cinematicResolve(device, {format, slots})
    const results = []
    const flags = GPUTextureUsage.RENDER_ATTACHMENT | GPUTextureUsage.TEXTURE_BINDING
    device.pushErrorScope('validation')
    const module = device.createShaderModule({code:`
        @vertex fn vs(@builtin(vertex_index) i:u32) -> @builtin(position) vec4f {
            return vec4f(select(-1.,3.,i==1u),select(-1.,3.,i==2u),0.,1.);
        }
        struct Result { @location(0) color:vec4f, @builtin(frag_depth) z:f32 }
        @fragment fn fs(@builtin(position) p:vec4f) -> Result {
            let c = select(.25, 12., p.x > 41. && p.x < 46.);
            return Result(vec4f(c,c,c,1.), select(.95, .947, p.x < 17.));
        }
        // Identical four-pixel lights on two perpendicular planes. The
        // nearer light ends precisely at the foreground silhouette.
        @fragment fn chart(@builtin(position) p:vec4f) -> Result {
            let front = p.x < 17.;
            let c = select(.25, 4., (front && p.x >= 13.) || (p.x >= 41. && p.x < 45.));
            return Result(vec4f(c,c,c,1.), select(.95095095, .5005005, front));
        }`})
    try {
        for (const samples of [1, 4]) {
            const size = [63, 47]
            const pipeline = await device.createRenderPipelineAsync({
                layout:'auto', vertex:{module}, fragment:{module, entryPoint:'fs', targets:[{format:'rgba16float'}]},
                depthStencil:{format:'depth24plus', depthWriteEnabled:true, depthCompare:'always'},
                multisample:{count:samples},
            })
            const chart = await device.createRenderPipelineAsync({
                layout:'auto', vertex:{module}, fragment:{module, entryPoint:'chart', targets:[{format:'rgba16float'}]},
                depthStencil:{format:'depth24plus', depthWriteEnabled:true, depthCompare:'always'},
                multisample:{count:samples},
            })
            const color = device.createTexture({size, format:'rgba16float', usage:flags})
            const msaa = samples === 1 ? null : device.createTexture({
                size, format:'rgba16float', sampleCount:samples, usage:GPUTextureUsage.RENDER_ATTACHMENT,
            })
            const depth = device.createTexture({size, format:'depth24plus', sampleCount:samples, usage:flags})
            const target = device.createTexture({size, format, usage:flags | GPUTextureUsage.COPY_SRC})
            const read = device.createBuffer({size:256 * size[1], usage:GPUBufferUsage.COPY_DST | GPUBufferUsage.MAP_READ})
            async function render(focus) {
                const encoder = device.createCommandEncoder()
                const attachment = {view:(msaa ?? color).createView(), loadOp:'clear', storeOp:'store'}
                if (msaa) attachment.resolveTarget = color.createView()
                const pass = encoder.beginRenderPass({
                    colorAttachments:[attachment], depthStencilAttachment:{
                        view:depth.createView(), depthLoadOp:'clear', depthClearValue:1, depthStoreOp:'store',
                    },
                })
                pass.setPipeline(focus ? chart : pipeline)
                pass.draw(3)
                pass.end()
                const passes = resolve.encode(encoder, {
                    output:target.createView(), color, depth, near:.1, far:100, fovY:.8,
                    contact:focus ? 0 : 1, clarity:0, grain:0, vignette:0, bloom:focus ? 0 : .36, focus,
                })
                encoder.copyTextureToBuffer({texture:target}, {buffer:read, bytesPerRow:256}, size)
                device.queue.submit([encoder.finish()])
                await read.mapAsync(GPUMapMode.READ)
                const pixels = new Uint8Array(read.getMappedRange())
                function column(x) {
                    let r = 0
                    for (let y = 4; y < 43; y++) {
                        const i = y * 256 + x * 4
                        if (pixels[i+3] !== 255) throw Error('Output lost its alpha')
                        r += pixels[i]
                    }
                    return Math.round(r / 39)
                }
                const columns = Array.from({length:size[0]}, (_, x) => column(x))
                read.unmap()
                return {passes, columns}
            }
            try {
                const {passes, columns} = await render()
                const flat = columns[6], edge = columns[17], halo = columns[39], light = columns[43]
                if (!(flat > edge && halo > flat && light > halo && light > 200 && flat > 40))
                    throw Error('Unexpected contact or bloom: ' + [flat,edge,halo,light])
                const near = await render({distance:.2, fStop:.9})
                const far = await render({distance:2, fStop:.9})
                const foreground = [near.columns[15], far.columns[15], near.columns[18], far.columns[18]]
                const distant = [far.columns[43], near.columns[43], far.columns[39], near.columns[39]]
                for (const [sharp, soft, dark, lit] of [foreground, distant]) {
                    if (!(sharp > 195 && sharp > soft + 6 && dark < 56 && lit > dark + 25))
                        throw Error('Unexpected thin lens profile: ' + [foreground,distant])
                }
                if (near.passes !== passes + 2 || far.passes !== near.passes) throw Error('Missing lens passes')
                results.push({samples, passes, flat, edge, halo, light, foreground, distant})
            } finally {
                for (const t of [color, depth, msaa, target, read]) t?.destroy()
            }
        }
    } finally {
        resolve.dispose()
        const validation = await device.popErrorScope()
        if (own) device.destroy()
        if (validation) throw Error(validation.message)
    }
    return results
}
