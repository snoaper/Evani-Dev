// Standalone hardware checks. Run with Node and Playwright's Chromium.
// Set EVANI_CHROMIUM to use another compatible browser executable.
// For native WebKit, set EVANI_WKHOST to a quiet WKWebView host that
// accepts URL width height timeout and prints messageHandlers.host output.
// Pass --profile on a quiet GPU for a matched command issue and drain comparison.
// The loopback server only exposes the browser modules under test.
import {createServer} from 'node:http'
import {readFile} from 'node:fs/promises'
import {createRequire} from 'node:module'
import {execFile} from 'node:child_process'
import {promisify} from 'node:util'

const wk=process.env.EVANI_WKHOST,profile=process.argv.includes('--profile')
const html='<!doctype html><meta charset="utf-8"><title>Evani attachment checks</title>'
const runner=wk?`<script type=module>
 const post=v=>window.webkit.messageHandlers.host.postMessage(v)
 ;(${checkAttachments})(${profile}).then(r=>post(JSON.stringify(r)),e=>post(JSON.stringify({error:e.message,stack:e.stack}))).finally(()=>post('quit'))
</script>`:''
const names=['maps','targets','maps-volume','surfaces','buffers','math','spatial']
const files=new Map(await Promise.all(names.map(async name=>['/'+name+'.mjs',await readFile(new URL('./'+name+'.mjs',import.meta.url))])))
const server=createServer((req,res)=>{
 if(req.url==='/')res.writeHead(200,{'Content-Type':'text/html'}).end(html+runner)
 else if(files.has(req.url))res.writeHead(200,{'Content-Type':'text/javascript'}).end(files.get(req.url))
 else res.writeHead(404).end()
})
await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve))
let browser
try{
 const url='http://127.0.0.1:'+server.address().port
 let report
 if(wk){
  const {stdout}=await promisify(execFile)(wk,[url,'128','128','60'],{timeout:65000})
  report=JSON.parse(stdout)
  if(report.error)throw Error(report.error+'\n'+report.stack)
 }else{
  const {chromium}=createRequire(import.meta.url)('playwright')
  browser=await chromium.launch({executablePath:process.env.EVANI_CHROMIUM,headless:true,args:['--enable-gpu','--mute-audio',...(process.platform==='darwin'?['--use-angle=metal']:[])]})
  const page=await browser.newPage()
  await page.goto(url)
  report=await page.evaluate(checkAttachments,profile)
 }
 console.log(JSON.stringify(report))
}finally{
 await browser?.close()
 server.close()
}

async function checkAttachments(profile){
  const E=await import('/surfaces.mjs'),{Maps}=await import('/maps.mjs')
  const adapter=await navigator.gpu?.requestAdapter({powerPreference:'high-performance'})
  if(!adapter||adapter.info?.isFallbackAdapter||adapter.isFallbackAdapter)throw Error('Requires hardware WebGPU')
  const d=await adapter.requestDevice(),errors=[],garbage=[],checks=[]
  d.addEventListener('uncapturederror',e=>errors.push(e.error.message))
  const maps=new Maps(d,resource=>garbage.push(resource))
  const assert=(ok,what)=>{if(!ok)throw Error(what)}
  async function check(name,run){
   d.pushErrorScope('validation')
   let failure
   try{await run()}catch(error){failure=error}
   const error=await d.popErrorScope()
   if(error)throw Error(name+' '+error.message)
   if(failure)throw failure
   for(const resource of garbage.splice(0))resource.destroy()
   checks.push(name)
  }
  function draw(enc,t,color,depth=1,face=0,lod=0){
   const rt=maps.target(t,lod)
   const desc={colorAttachments:maps.attachments(rt,face,color?'clear':'load',color??[0,0,0,0])}
   if(rt.depth)desc.depthStencilAttachment={view:rt.depth.view,depthLoadOp:color?'clear':'load',depthStoreOp:'store',depthClearValue:depth}
   enc.beginRenderPass(desc).end()
   maps.finish(enc,rt,face)
  }
  async function read(texture,bytes,mipLevel=0){
   const w=Math.max(1,texture.width>>mipLevel),h=Math.max(1,texture.height>>mipLevel)
   const n=Math.max(1,texture.depthOrArrayLayers>>(texture.dimension==='3d'?mipLevel:0))
   const stride=Math.ceil(w*bytes/256)*256,size=stride*h*n
   const buffer=d.createBuffer({size,usage:GPUBufferUsage.MAP_READ|GPUBufferUsage.COPY_DST})
   const enc=d.createCommandEncoder()
   enc.copyTextureToBuffer({texture,mipLevel},{buffer,bytesPerRow:stride,rowsPerImage:h},[w,h,n])
   d.queue.submit([enc.finish()])
   await buffer.mapAsync(GPUMapMode.READ)
   const view=new DataView(buffer.getMappedRange().slice(0));buffer.destroy()
   const at=(x,y,z)=>((z*h+y)*stride+x*bytes)
   return {
    byte:(x=0,y=0,z=0,c=0)=>view.getUint8(at(x,y,z)+c),
    half:(x=0,y=0,z=0,c=0)=>view.getUint16(at(x,y,z)+2*c,true),
    depth:(x=0,y=0,z=0)=>view.getFloat32(at(x,y,z),true)
   }
  }
  await check('shared multisample coverage, deferred colour and resolved depth',async()=>{
   const a=new E.RenderTarget(8,8,{type:E.HalfFloatType,samples:4,depthTexture:new E.DepthTexture(8,8)})
   const b=new E.RenderTarget(8,8,{type:E.HalfFloatType,samples:4})
   a.storeMultisampledColorBuffer=false;b.shareSamples=a
   const enc=d.createCommandEncoder()
   draw(enc,a,[.5,.25,2,1],.25)
   b.resolveColorBuffer=false
   draw(enc,b,[.125,1,2,1],.75)
   b.resolveColorBuffer=true;b.storeMultisampledColorBuffer=false
   draw(enc,b,null)
   d.queue.submit([enc.finish()])
   const colorA=await read(maps.record(a.texture).texture,8)
   const colorB=await read(maps.record(b.texture).texture,8)
   const depth=await read(maps.record(a.depthTexture).texture,4)
   assert(colorA.half()===0x3800&&colorA.half(0,0,0,2)===0x4000,'first HDR resolve')
   assert(colorB.half()===0x3000,'second HDR resolve')
   assert(depth.depth()===.25&&depth.depth(7,7)===.25,'depth resolve')
   a.dispose();b.dispose()
  })
  await check('depth resolve preserves the first sample on silhouettes',async()=>{
   const t=new E.RenderTarget(8,8,{samples:4,depthTexture:new E.DepthTexture(8,8)})
   t.depthOnly=true
   const rt=maps.target(t),enc=d.createCommandEncoder()
   assert(rt.colors.length===0&&rt.coverage.colors.length===0,'no colour allocation for depth-only pass')
   const module=d.createShaderModule({code:`
    @vertex fn corner(@builtin(vertex_index) n:u32)->@builtin(position) vec4f{
     return vec4f(vec2f(f32((n<<1u)&2u),f32(n&2u))*2.-1.,0.,1.);
    }
    @fragment fn depth(@builtin(sample_index) i:u32)->@builtin(frag_depth) f32{
     return vec4f(.625,.125,.25,.5)[i];
    }`})
   const p=d.createRenderPipeline({layout:'auto',multisample:{count:4},
    vertex:{module,entryPoint:'corner'},fragment:{module,entryPoint:'depth',targets:[]},
    depthStencil:{format:'depth32float',depthWriteEnabled:true,depthCompare:'always'}})
   const pass=enc.beginRenderPass({colorAttachments:[],depthStencilAttachment:{
    view:rt.depth.view,depthLoadOp:'clear',depthClearValue:1,depthStoreOp:'store'}})
   pass.setPipeline(p);pass.draw(3);pass.end()
   maps.finish(enc,rt)
   d.queue.submit([enc.finish()])
   const depth=await read(maps.record(t.depthTexture).texture,4)
   assert(depth.depth()===.625&&depth.depth(7,7)===.625,'sample zero depth')
   t.dispose()
  })
  await check('cropped colour and full depth copy',async()=>{
   const a=new E.RenderTarget(8,8),b=new E.RenderTarget(8,8),enc=d.createCommandEncoder()
   draw(enc,a,[1,0,0,1],.75);draw(enc,b,[0,1,0,1],.5)
   maps.copyTarget(enc,a,b,5,6)
   d.queue.submit([enc.finish()])
   const color=await read(maps.record(b.texture).texture,4),depth=await read(maps.target(b).depth.texture,4)
   assert(color.byte(4,5)===255&&color.byte(5,5)===0&&color.byte(4,6)===0,'copy area')
   assert(depth.depth(7,7)===.75,'full depth copy')
   a.dispose();b.dispose()
  })
  await check('sparse float rows and consecutive byte layers',async()=>{
   const w=17,h=5,n=w*h*4
   const data=new Float32Array(n).fill(.25),bytes=new Uint8Array(n*4).fill(10)
   const rows=new E.DataTexture(data,w,h,E.RGBAFormat,E.FloatType)
   const layers=new E.DataArrayTexture(bytes,w,h,4)
   const a=maps.record(rows),b=maps.record(layers)
   data.fill(.75);bytes.fill(255)
   rows.addUpdateRange(w*4*4,4);rows.addUpdateRange(w*4,4);rows.addUpdateRange(w*4+4,4)
   layers.addLayerUpdate(3);layers.addLayerUpdate(2)
   rows.needsUpdate=layers.needsUpdate=true
   assert(maps.record(rows)===a&&maps.record(layers)===b,'stable images')
   const row=await read(a.texture,16),layer=await read(b.texture,4)
   for(let j=0;j<h;j++)assert(row.depth(0,j)===(j===1||j===4 ? .75 : .25),'updated row '+j)
   for(let z=0;z<4;z++)assert(layer.byte(w-1,h-1,z)===(z<2?10:255),'updated layer '+z)
   assert(!rows.updateRanges.length&&!layers.layerUpdates.size,'update ranges consumed')
   rows.dispose();layers.dispose()
  })
  for(const k of [1,2])await check((k===1?'R8':'RG8')+' volume mips',async()=>{
   const w=512,h=8,z=4,values=new Uint8Array(w*h*z*k)
   for(let b=0;b<z;b++)for(let y=0;y<h;y++)for(let x=0;x<w;x++){
    const i=((b*h+y)*w+x)*k
    values[i]=(x%16)*8+y*4+b*8
    if(k===2)values[i+1]=255-values[i]
   }
   const t=new E.Data3DTexture(values,w,h,z)
   t.format=k===1?E.RedFormat:E.RGFormat
   t.minFilter=E.LinearMipmapLinearFilter;t.generateMipmaps=true;t.needsUpdate=true
   const tex=maps.record(t).texture,mip=await read(tex,k,1)
   for(let b=0;b<2;b++)for(let y=0;y<h/2;y++)for(let x=0;x<w/2;x++){
    const value=(x%8)*16+y*8+b*16+10
    assert(Math.abs(mip.byte(x,y,b)-value)<=1,'red volume '+[x,y,b,mip.byte(x,y,b),value])
    if(k===2)assert(Math.abs(mip.byte(x,y,b,1)+value-255)<=1,'green volume')
   }
   const end=await read(tex,k,9)
   assert(Math.abs(end.byte()-86)<=2,'final mip '+end.byte())
   t.dispose()
  })
  await check('128³ volume with late mips feeding 256×256×64 HDR slices',async()=>{
   const t=new E.RenderTarget(128,128,{depthBuffer:false,minFilter:E.LinearMipmapLinearFilter})
   t.depth=128;t.texture.isData3DTexture=true
   for(let from=0;from<128;from+=16){
    const enc=d.createCommandEncoder()
    for(let z=from;z<from+16;z++){
     if(z===127)t.texture.generateMipmaps=true
     draw(enc,t,[z<64?0:1,.25,.5,1],1,z)
    }
    d.queue.submit([enc.finish()])
   }
   const source=maps.record(t.texture),end=await read(source.texture,4,7)
   assert(Math.abs(end.byte()-128)<=1,'volume filter '+end.byte())
   const dst=new E.RenderTarget(256,256,{type:E.HalfFloatType,depthBuffer:false})
   dst.depth=64;dst.texture.isData3DTexture=true
   const rt=maps.target(dst)
   const module=d.createShaderModule({code:`
    @group(0) @binding(0) var field:texture_3d<f32>;
    @group(0) @binding(1) var linear:sampler;
    struct Corner { @builtin(position) clip:vec4f, @location(0) z:f32 }
    @vertex fn corner(@builtin(vertex_index) n:u32,@builtin(instance_index) z:u32)->Corner{
     return Corner(vec4f(vec2f(f32((n<<1u)&2u),f32(n&2u))*2.-1.,0.,1.),(f32(z)+.5)/64.);
    }
    @fragment fn sample(input:Corner)->@location(0) vec4f{
     let value=textureSampleLevel(field,linear,vec3f(input.clip.xy/256.,input.z),0.).r;
     return vec4f(.5*value,0.,1.-value,1.);
    }`})
   const p=d.createRenderPipeline({layout:'auto',vertex:{module,entryPoint:'corner'},
    fragment:{module,entryPoint:'sample',targets:[{format:rt.formats[0]}]}})
   const group=d.createBindGroup({layout:p.getBindGroupLayout(0),entries:[
    {binding:0,resource:source.view},{binding:1,resource:source.sampler}]})
   const enc=d.createCommandEncoder()
   for(let z=0;z<64;z++){
    const pass=enc.beginRenderPass({colorAttachments:maps.attachments(rt,z,'load')})
    pass.setPipeline(p);pass.setBindGroup(0,group);pass.draw(3,1,0,z);pass.end()
    maps.finish(enc,rt,z)
   }
   d.queue.submit([enc.finish()])
   const out=await read(maps.record(dst.texture).texture,8)
   for(let z=0;z<64;z++){
    assert(out.half(0,0,z)===(z<32?0:0x3800)&&out.half(255,255,z,2)===(z<32?0x3c00:0),'volume slice '+z)
   }
   t.dispose();dst.dispose()
  })
  await check('cube sides, generated and authored mips',async()=>{
   const t=new E.RenderTarget(8,8,{depthBuffer:false,generateMipmaps:true})
   t.texture.isCubeTexture=true
   const enc=d.createCommandEncoder()
   for(let z=0;z<6;z++)draw(enc,t,[z/5,1,0,1],1,z)
   t.texture.mipmapsAutoUpdate=false
   draw(enc,t,[0,0,1,1],1,3,1)
   d.queue.submit([enc.finish()])
   const tex=maps.record(t.texture).texture,last=await read(tex,4,3),manual=await read(tex,4,1)
   assert(manual.byte(1,1,3,2)===255&&manual.byte(1,1,2,2)===0,'manual face mip')
   for(let z=0;z<6;z++)assert(last.byte(0,0,z)===z*51,'generated cube mip')
   t.dispose()
  })
  await check('mixed half-float outputs',async()=>{
   const t=new E.RenderTarget(8,8,{type:E.HalfFloatType,count:2,depthBuffer:false,generateMipmaps:true})
   t.textures[0].format=E.RedFormat;t.textures[1].format=E.RGFormat
   const enc=d.createCommandEncoder()
   draw(enc,t,[.25,.5,.75,1])
   d.queue.submit([enc.finish()])
   const a=await read(maps.record(t.texture).texture,2,3),b=await read(maps.record(t.textures[1]).texture,4,3)
   assert(a.half()===0x3400&&b.half(0,0,0,1)===0x3800,'mip channel packing')
   t.dispose()
  })
  await check('active viewport depth resolve',async()=>{
   const t=new E.RenderTarget(8,8,{samples:4,depthTexture:new E.DepthTexture(8,8)})
   t.resolveViewport=true;t.viewport.set(1,2,4,3)
   const enc=d.createCommandEncoder()
   draw(enc,t,[0,0,0,1],.75)
   d.queue.submit([enc.finish()])
   const depth=await read(maps.record(t.depthTexture).texture,4)
   assert(depth.depth(0,0)===1&&depth.depth(1,2)===.75&&depth.depth(4,4)===.75&&depth.depth(4,5)===1,'partial depth resolve')
   t.dispose()
  })
  const results=[]
  async function compare(name,repeats,run){
   const times=[[],[]]
   for(let round=0;round<12;round++){
    for(let choice=0;choice<2;choice++){
     const mode=(round+choice)%2
     const enc=d.createCommandEncoder(),start=performance.now()
     for(let j=0;j<repeats;j++)run(enc,mode)
     d.queue.submit([enc.finish()])
     const issue=performance.now()-start
     await d.queue.onSubmittedWorkDone()
     if(round>=2)times[mode].push([issue/repeats,(performance.now()-start)/repeats])
    }
   }
   for(let mode=0;mode<2;mode++){
    const median=i=>+times[mode].map(v=>v[i]).sort((a,b)=>a-b)[5].toFixed(4)
    results.push({name:name[mode],issueMs:median(0),queueDrainedMs:median(1)})
   }
  }
  const fields=[[320,320],[512,512],[1720,694],[3072,1648,'byte']]
  for(const [size,height,kind='half'] of fields)await check(size+' '+kind+' mip parity',async()=>{
   const hdr=kind==='half',bytes=hdr?8:4
   const pixels=hdr?new Uint16Array(size*height*4):new Uint8Array(size*height*4)
   // Keep the sign and exponent fixed per channel. Include negative
   // field values and highlights above one as well as dark tones.
   const bands=[0xb800,0x3000,0x3c00,0x4400]
   for(let i=0;i<pixels.length;i++)pixels[i]=bands[i%4]|((Math.imul(i,1234567)>>>12)&1023)
   const make=useCompute=>{
    maps.computeMips=useCompute
    const t=new E.RenderTarget(size,height,{depthBuffer:false,type:hdr?E.HalfFloatType:E.UnsignedByteType,generateMipmaps:true})
    const rt=maps.target(t)
    assert(!!(rt.colors[0].texture.usage&GPUTextureUsage.STORAGE_BINDING)===useCompute,'mip technique')
    d.queue.writeTexture({texture:rt.colors[0].texture},pixels,{bytesPerRow:size*bytes},[size,height])
    return rt
   }
   const a=make(false),b=make(true)
   const enc=d.createCommandEncoder()
   maps.finish(enc,a);maps.finish(enc,b)
   d.queue.submit([enc.finish()])
   let maxDifference=0
   for(let i=1;i<a.colors[0].texture.mipLevelCount;i++){
    const left=(await read(a.colors[0].texture,bytes,i))[kind],right=(await read(b.colors[0].texture,bytes,i))[kind]
    const w=Math.max(1,size>>i),h=Math.max(1,height>>i)
    for(let y=0;y<h;y++)for(let x=0;x<w;x++)for(let k=0;k<4;k++){
     maxDifference=Math.max(maxDifference,Math.abs(left(x,y,0,k)-right(x,y,0,k)))
    }
   }
   assert(maxDifference<=(hdr?2:1),kind+' mip mismatch, ulp '+maxDifference)
   if(profile){
    results.push({size,maxDifference})
    await compare([size+' render-pass mips',size+' compute mips'],hdr?64:32,(enc,mode)=>maps.finish(enc,mode?b:a))
   }
   a.t.dispose();b.t.dispose()
  })
  if(profile)await check('full and half-resolution depth timing',async()=>{
   const w=3440,h=1388,t=new E.RenderTarget(w,h,{depthTexture:new E.DepthTexture(w,h),samples:4})
   t.depthOnly=true
   const rt=maps.target(t)
   t.viewport.set(0,0,w/2,h/2)
   const enc=d.createCommandEncoder()
   draw(enc,t,[0,0,0,1],.25)
   d.queue.submit([enc.finish()])
   await compare(['full depth','active depth'],48,(enc,mode)=>{t.resolveViewport=!!mode;maps.finish(enc,rt)})
   t.dispose()
  })
  await d.queue.onSubmittedWorkDone()
  d.destroy()
  if(errors.length)throw Error(errors.join('\n'))
  return {vendor:adapter.info?.vendor,architecture:adapter.info?.architecture,checks,results}
}
