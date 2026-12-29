// Optional hardware readback. A bundle with several commands must keep its
// transform on every draw, including on WebKit with nonzero arena addresses.
import {BufferGeometry,BufferAttribute,Float32BufferAttribute} from './buffers.mjs'
import {Mesh,PerspectiveCamera} from './nodes.mjs'
import {UniformArena} from './programs.mjs'
import {Replay} from './replay.mjs'
import {Lights} from './view.mjs'
import {Streams} from './streams.mjs'

export async function checkReplay(device){
 const width=128,height=2,format='rgba8unorm'
 const texture=device.createTexture({size:[width,height],format,usage:17})
 const read=device.createBuffer({size:width*height*4,usage:9})
 const streams=new Streams(device,b=>b.destroy())
 const draw=device.createBindGroupLayout({entries:[0,1].map(binding=>({
  binding,visibility:binding?2:3,buffer:{type:'uniform',hasDynamicOffset:true}
 }))})
 const maps=device.createBindGroupLayout({entries:[]})
 const textures=device.createBindGroup({layout:maps,entries:[]})
 const arena=new UniformArena(device,draw),stats={calls:0,triangles:0}
 const replay=new Replay({device,streams,arena,shadowMap:{enabled:false},options:{bundles:true},
  programs:{textures:()=>textures},info:{render:stats}})
 const shader=device.createShaderModule({code:`
  @group(0) @binding(0) var<uniform> model:mat4x4f;
  struct V { @builtin(position) pos:vec4f, @location(0) colour:vec4f }
  @vertex fn vs(@location(0) p:vec3f,@location(1) a:vec4f,@location(2) b:vec4f,
     @location(3) c:vec4f,@location(4) d:vec4f,@location(5) tint:vec4f)->V{
   return V(model*mat4x4f(a,b,c,d)*vec4f(p,1.),tint);
  }
  @fragment fn fs(v:V)->@location(0) vec4f{return v.colour;}`})
 const prog={id:1,attributes:[{name:'position',type:'vec3',location:0},
  {name:'batchingMatrix',type:'mat4',location:1},{name:'batchingColor',type:'vec4',location:5}],
  pack:{fields:[{name:'modelMatrix',offset:0}],bytes:64}}
 const camera=new PerspectiveCamera(),lights=new Lights(),checks=[]
 const quad=y=>[-1,y,0,1,y,0,-1,y+1,0,1,y,0,1,y+1,0,-1,y+1,0]
 const image=data=>({image:{data},version:0})
 try{
  for(const Type of [Uint16Array,Uint32Array,null]){
   const g=new BufferGeometry().setAttribute('position',new Float32BufferAttribute([...quad(0),...quad(-1)],3))
   if(Type)g.setIndex(new BufferAttribute(Type.from({length:12},(_,i)=>i),1))
   const matrix=new Float32Array(16*width),tint=new Float32Array(4*width),ids=new Uint32Array(width)
   for(let i=0;i<width;i++){
    matrix.set([1/width,0,0,0,0,1,0,0,0,0,1,0,(2*i+1)/width-1,0,0,1],i*16)
    tint.set([(i+1)/255,1,0,1],i*4)
   }
   const starts=new Uint32Array(width)
   const o=Object.assign(new Mesh(g),{isBatchedMesh:true,gpuDepthInstances:true,
    _multiDrawCount:width,_multiDrawStarts:starts,_multiDrawCounts:new Uint32Array(width).fill(6),
    _matricesTexture:image(matrix),_colorsTexture:image(tint),_indirectTexture:image(ids)})
   const layout=streams.describe(prog,o,g)
   const pipeline=await device.createRenderPipelineAsync({
    layout:device.createPipelineLayout({bindGroupLayouts:[draw,maps]}),
    vertex:{module:shader,entryPoint:'vs',buffers:layout.buffers},
    fragment:{module:shader,entryPoint:'fs',targets:[{format}]}
   })
   const record={pipeline},range={start:0,count:12,instances:1}
   for(const kind of ['alternating','runs','same index','same id','ordered','insertion','grouped','repeat']){
    const label=(Type?.name??'non-indexed')+' '+kind
    const expected=new Uint8Array(width*height*4)
    const depthOnly=kind==='grouped'||kind==='repeat'
    o.gpuOrderedBatches=kind==='ordered'||kind==='insertion'
    o._multiDrawCount=kind==='ordered'?width-1:width
    for(let i=0;i<o._multiDrawCount;i++){
     const id=kind==='same id'?i>>1:kind==='ordered'&&i>=5?i+1:i
     const row=kind==='same index'?0:kind==='runs'?(i>>2)&1:kind==='same id'?i&1:id&1
     ids[i]=id;starts[i]=row*6*(Type?.BYTES_PER_ELEMENT??1)
     expected.set([id+1,255,0,255],4*(row*width+id))
    }
    const encoder=device.createCommandEncoder()
    const pass=encoder.beginRenderPass({colorAttachments:[{view:texture.createView(),loadOp:'clear',
     storeOp:'store',clearValue:[0,0,0,0]}]})
    const v={eye:camera,width,depthOnly,lights,world:{isScene:true},queue:{used:50},
     destination:{formats:[format],depth:false,samples:1},pass}
    stats.calls=stats.triangles=0
    replay.begin(v)
    if(!v.replay||!replay.draw(v,o,{},g,prog,layout,record,range,null))throw Error('Missing replay '+label)
    replay.end(v);pass.end()
    encoder.copyTextureToBuffer({texture},{buffer:read,bytesPerRow:width*4},[width,height])
    replay.flush(true)
    device.queue.submit([encoder.finish()])
    streams.sequence++
    await read.mapAsync(1)
    try{
     const actual=new Uint8Array(read.getMappedRange())
     for(let i=0;i<actual.length;i++)if(actual[i]!==expected[i])
      throw Error(label+' at '+i+' got '+actual[i]+' expected '+expected[i])
    }finally{read.unmap()}
    if(stats.triangles!==2*o._multiDrawCount||depthOnly&&Type&&stats.calls!==2)
     throw Error('Incorrect command statistics '+label)
    checks.push(label)
   }
   g.dispose()
  }
  return checks
 }finally{
  replay.cameras.get(camera)?.buffer.destroy()
  streams.dispose();texture.destroy();read.destroy()
 }
}
