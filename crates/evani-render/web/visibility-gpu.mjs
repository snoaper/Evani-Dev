// Standalone Playwright hardware check. Copy next to visibility.mjs on a
// test host with Chromium. The page and all code are served on loopback.
import {createServer} from 'node:http'
import {readFile} from 'node:fs/promises'
import {chromium} from 'playwright'

const source = await readFile(new URL('./visibility.mjs', import.meta.url))
const server = createServer((req, res) => {
    if (req.url === '/visibility.mjs') {
        res.writeHead(200, {'Content-Type':'text/javascript'})
        res.end(source)
    } else {
        res.writeHead(200, {'Content-Type':'text/html'})
        res.end('<!doctype html><title>Evani hardware test</title>')
    }
})
await new Promise(resolve => server.listen(0, '127.0.0.1', resolve))
let browser
try {
    const args = ['--mute-audio', '--enable-gpu', '--disable-dev-shm-usage']
    if (process.platform === 'linux') args.push('--use-angle=vulkan', '--disable-vulkan-surface',
        '--ignore-gpu-blocklist', '--enable-unsafe-webgpu', '--enable-features=Vulkan,WebGPU')
    browser = await chromium.launch({channel:'chromium', headless:true, args})
    const page = await browser.newPage()
    page.on('console', m => { if (m.type() === 'error') console.error(m.text()) })
    await page.goto('http://127.0.0.1:' + server.address().port)
    // Let headless Chromium start the graphics process before WebGPU
    // adapter enumeration. The test only submits work through WebGPU.
    await page.evaluate(() => { document.createElement('canvas').getContext('webgl2') })
    await (await browser.newBrowserCDPSession()).send('SystemInfo.getInfo')
    const result = await page.evaluate(async () => {
        const {createVisibility, frustumPlanes} = await import('/visibility.mjs')
        const adapter = await navigator.gpu?.requestAdapter({powerPreference:'high-performance'})
        if (!adapter || adapter.info.isFallbackAdapter || adapter.isFallbackAdapter) throw Error('A hardware WebGPU adapter is required')
        const device = await adapter.requestDevice()
        const errors = []
        device.addEventListener('uncapturederror', e => errors.push(e.error.message))
        const assert = (ok, reason) => { if (!ok) throw Error(reason) }
        const engine = await createVisibility(device)
        // Each survivor draws one pixel at its compact slot. Preserve the
        // original instance ID as an integer, independent of colour conversion.
        const shader = device.createShaderModule({code:`
            struct Point {
                @builtin(position) p: vec4f,
                @location(0) @interpolate(flat) source: u32,
            }
            @vertex fn writeId(@builtin(instance_index) slot: u32,
                               @builtin(vertex_index) vertex: u32,
                               @location(0) id: u32) -> Point {
                let x = f32(slot % 256u) + 0.5;
                let y = f32(slot / 256u) + 0.5;
                return Point(vec4f(x / 128. - 1., 1. - y / 256., 0.5, 1.), id + 1u + vertex);
            }
            @fragment fn readId(point: Point) -> @location(0) u32 { return point.source; }
        `})
        const descriptor = {colorFormats:['r32uint']}
        const pipeline = await device.createRenderPipelineAsync({
            layout:'auto', primitive:{topology:'point-list'},
            vertex:{module:shader, entryPoint:'writeId', buffers:[
                {arrayStride:4, stepMode:'instance', attributes:[{format:'uint32',offset:0,shaderLocation:0}]},
            ]},
            fragment:{module:shader,entryPoint:'readId',targets:[{format:'r32uint'}]},
        })
        const index = device.createBuffer({size:4,usage:GPUBufferUsage.INDEX | GPUBufferUsage.COPY_DST})
        device.queue.writeBuffer(index, 0, new Uint16Array([23, 7]))
        const texture = device.createTexture({size:[256,512],format:'r32uint',
            usage:GPUTextureUsage.RENDER_ATTACHMENT | GPUTextureUsage.COPY_SRC})
        const target = {colorAttachments:[{view:texture.createView(),loadOp:'clear',storeOp:'store',clearValue:[0,0,0,0]}]}
        function bind(pass, view) {
            pass.setPipeline(pipeline)
            pass.setVertexBuffer(0, view.ids)
            pass.setIndexBuffer(index, 'uint16')
        }
        const count = 130051
        const data = new Float32Array(count * 4)
        let seed = 31572
        const random = () => (seed = Math.imul(seed, 1664525) + 1013904223 >>> 0) >>> 24
        for (let i=0; i<count; i++) {
            // Exact binary multiples leave no accidental sub-ulp ambiguities.
            data[i*4]=(random()-128)/64
            data[i*4+1]=(random()-128)/64
            data[i*4+2]=(random()-64)/128
            data[i*4+3]=(random()&7)/32
        }
        data.set([1.125,0,.5,.125, 0,0,0,0, -1.1,0,.5,.125, 0,0,-.125,.125])
        const planes = frustumPlanes([1,0,0,0, 0,1,0,0, 0,0,1,0, 0,0,0,1])
        const alt = planes.slice()
        alt[3] = 0
        alt[7] = 2
        const expected = new Uint32Array(count)
        function classify(p, n) {
            let size = 0
            next: for (let i=0; i<n; i++) {
                const j=i*4, x=data[j], y=data[j+1], z=data[j+2], r=data[j+3]
                if (p) for (let k=0; k<24; k+=4) {
                    if (p[k]*x+p[k+1]*y+p[k+2]*z+p[k+3] < -r) continue next
                }
                expected[size++] = i
            }
            return size
        }
        const stats = []
        let compared=0, draws=0
        const cpu = {ids:device.createBuffer({size:count*4,usage:GPUBufferUsage.VERTEX | GPUBufferUsage.COPY_DST})}
        for (const order of ['stable','unordered']) {
            const batch = engine.batch({bounds:data,indexCount:1,firstIndex:1,baseVertex:-7,threshold:128,margin:0,order})
            const view = batch.view(), other = batch.view()
            const packets = new Map([[view,[view.bundle(descriptor,bind)]],[other,[other.bundle(descriptor,bind)]]])
            async function check(views, n) {
                device.pushErrorScope('validation')
                const encoder = device.createCommandEncoder()
                const bytes = 256 * Math.max(1, Math.ceil(n / 256)) * 4
                const stride = 256 + 2 * bytes
                const read = device.createBuffer({size:stride*views.length,usage:GPUBufferUsage.COPY_DST|GPUBufferUsage.MAP_READ})
                for (const [v,p] of views) {
                    assert(v.encode(encoder,p,n)===(n>128 && p!==null),'Wrong dispatch path')
                }
                for (const [i,[v]] of views.entries()) {
                    const pass = encoder.beginRenderPass(target)
                    pass.executeBundles(packets.get(v))
                    pass.end()
                    const start=i*stride
                    encoder.copyBufferToBuffer(v.args,0,read,start,20)
                    if (n) encoder.copyBufferToBuffer(v.ids,0,read,start+256,n*4)
                    encoder.copyTextureToBuffer({texture},{buffer:read,offset:start+256+bytes,bytesPerRow:1024},[256,bytes/1024])
                }
                device.queue.submit([encoder.finish()])
                const error=await device.popErrorScope()
                if (error) throw Error(error.message)
                // No reads in the production binding or timed loops.
                await read.mapAsync(GPUMapMode.READ)
                const raw=read.getMappedRange()
                for (const [i,[v,p]] of views.entries()) {
                    const start=i*stride, args=new Uint32Array(raw,start,5)
                    const size=classify(n>128?p:null,n)
                    assert(args.join(',')===[1,size,1,(-7>>>0),0].join(','),order+' draw args at '+n+': '+args+' expected '+size)
                    const ids=new Uint32Array(raw,start+256,size)
                    const pixels=new Uint32Array(raw,start+256+bytes,bytes/4)
                    for (let j=0;j<size;j++) assert(pixels[j]===ids[j]+1,order+' rendered ID mismatch at '+n+' / '+j)
                    assert(pixels[size]===0 || size===pixels.length,'Unexpected extra fragment')
                    const sorted=order==='stable'?ids:ids.slice().sort()
                    for (let j=0;j<size;j++) assert(sorted[j]===expected[j],order+' visibility mismatch at '+n+' / '+j)
                    assert(packets.get(v)[0]===v.bundle(descriptor,bind),'Render bundle rebuilt')
                    draws++; compared+=size
                }
                read.unmap()
                read.destroy()
            }
            for (const n of [0,1,127,128,129,511,512,513,545,65537,count,127,0]) {
                await check([[view, planes], [other, alt]], n)
            }
            // Grow, shrink and extend a direct prefix after compaction.
            for (const n of [8193,37,8100,8194]) await check([[view, null]], n)
            const away=planes.slice()
            away[3]=-100
            await check([[view,away]], count)
            const original=data.slice(0,8)
            data.set([4,4,4,0, 2,0,.25,.125])
            batch.update(0,data.subarray(0,8))
            await check([[view,planes],[other,alt]], count)
            data.set(original)
            batch.update(0,original)
            // Same camera and count, different resident spheres.
            await check([[view,planes],[other,alt]], count)
            const frames=24
            async function time(mode,n) {
                await device.queue.onSubmittedWorkDone()
                let p=planes
                const t=performance.now()
                for (let i=0;i<n;i++) {
                    p=i%2?planes:alt
                    const encoder=device.createCommandEncoder()
                    let size
                    if (mode==='cpu') {
                        size=classify(p,count)
                        device.queue.writeBuffer(cpu.ids,0,expected,0,size)
                    } else view.encode(encoder,p,count)
                    const pass=encoder.beginRenderPass(target)
                    if (mode==='cpu') {
                        bind(pass,cpu)
                        pass.drawIndexed(1,size,1,-7)
                    } else pass.executeBundles(packets.get(view))
                    pass.end()
                    device.queue.submit([encoder.finish()])
                }
                const issued=performance.now()-t
                await device.queue.onSubmittedWorkDone()
                if (n===frames) stats.push({mode,instances:count,frames,cpuIssueMs:issued/n,wallMs:(performance.now()-t)/n})
            }
            if (order==='stable') await time('cpu',6)
            await time(order,6)
            await time('cpu',frames)
            await time(order,frames)
            await time(order,frames)
            await time('cpu',frames)
            batch.dispose()
        }
        engine.dispose()
        cpu.ids.destroy(); index.destroy(); texture.destroy()
        const info={vendor:adapter.info.vendor,architecture:adapter.info.architecture}
        device.destroy()
        if (errors.length) throw Error(errors.join('\n'))
        return {info,draws,compared,stats}
    })
    console.log(JSON.stringify({version:browser.version(),...result},null,2))
} finally {
    await browser?.close()
    server.close()
}
