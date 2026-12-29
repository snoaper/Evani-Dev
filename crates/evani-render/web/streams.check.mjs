// Optional WebGPU readback test. Exercise the physical vertex layouts on
// a real device, including the fallback used on narrow mobile adapters.
import {BufferGeometry,Float32BufferAttribute,InstancedBufferAttribute,InstancedBufferGeometry} from './buffers.mjs'
import {InstancedMesh,Mesh,Points} from './nodes.mjs'
import {Streams,drawRange} from './streams.mjs'

export async function checkStreams(device){
 const texture=device.createTexture({size:[64,2],format:'rgba8unorm',usage:17})
 const read=device.createBuffer({size:512,usage:9})
 const narrow={limits:{maxVertexBuffers:3},queue:device.queue,createBuffer:d=>device.createBuffer(d)}
 const streams=new Streams(narrow,b=>b.destroy())
 const check=async(o,names,signature,body,expected)=>{
  const attributes=names.map((name,location)=>({name,location,type:'vec4'}))
  const layout=streams.describe({id:1,attributes},o,o.geometry)
  const module=device.createShaderModule({code:`
   struct Out { @builtin(position) pos:vec4f, @location(0) colour:vec4f }
   @vertex fn vs(@builtin(instance_index) i:u32,@location(0) p:vec3f,${signature})->Out{
    var out:Out;
    ${body}
    return out;
   }
   @fragment fn fs(v:Out)->@location(0) vec4f{return v.colour;}
  `})
  const pipeline=await device.createRenderPipelineAsync({
   layout:'auto',vertex:{module,entryPoint:'vs',buffers:layout.buffers},
   fragment:{module,entryPoint:'fs',targets:[{format:'rgba8unorm'}]},
   primitive:{topology:o.isPoints?'point-list':'triangle-list'}
  })
  const enc=device.createCommandEncoder()
  const pass=enc.beginRenderPass({colorAttachments:[{view:texture.createView(),loadOp:'clear',storeOp:'store',clearValue:[0,0,0,0]}]})
  pass.setPipeline(pipeline)
  streams.bind(pass,layout,o.geometry,[],null)
  const {count,instances}=drawRange(o.geometry,o,null)
  if(o.isBatchedMesh)streams.drawBatch(pass,o,{calls:0,triangles:0})
  else if(o.geometry.index)pass.drawIndexed(count,instances)
  else pass.draw(count,instances)
  pass.end()
  enc.copyTextureToBuffer({texture},{buffer:read,bytesPerRow:256},[64,2])
  device.queue.submit([enc.finish()])
  streams.sequence++
  await read.mapAsync(1)
  try{
   const bytes=new Uint8Array(read.getMappedRange())
   for(let p=0;p<bytes.length;p++){
    const want=expected(p>>2&63,p>>8)[p%4]
    if(bytes[p]!==want)throw Error(names.join(',')+' at byte '+p+' got '+bytes[p]+' expected '+want)
   }
  }finally{read.unmap()}
 }
 const blank=[0,0,0,0]
 const quad=()=>new BufferGeometry()
  .setAttribute('position',new Float32BufferAttribute([0,-1,0,1,-1,0,0,1,0,1,1,0],3))
  .setIndex([0,1,2,2,1,3])
 const image=(data,width)=>({image:{data,width},version:0})
 try{
  const fibres=new InstancedBufferGeometry()
  fibres.setAttribute('position',new Float32BufferAttribute([0,.5,0,0,-.5,0],3))
  fibres.setAttribute('phase',new InstancedBufferAttribute(new Float32Array([0,1]),1,false,2))
  fibres.setAttribute('pigment',new InstancedBufferAttribute(new Uint8Array([5,1,1,1,17,1,1,1,33,1,1,1,255,255,255,255]),4,true))
  fibres.instanceCount=4
  await check(new Points(fibres),['position','phase','pigment','normal','color','uv'],
   '@location(1) phase:f32,@location(2) paint:vec4f,@location(3) n:vec3f,@location(4) tint:vec3f,@location(5) uv:vec2f',
   'out.pos=vec4f((f32(i)+.5)/32.-1.,p.y,0.,1.); out.colour=vec4f(paint.x,phase,n.z+uv.x,tint.r);',
   x=>x<4?[[5,17,33,255][x],x<2?0:255,255,255]:blank)
  const fish=new InstancedMesh(quad(),undefined,2)
  fish.morphTexture=image(new Float32Array([0,1,0,0,0,1]),3)
  await check(fish,['position','evMorphWeights'],'@location(1) weights:vec4f',
   'out.pos=vec4f((f32(i)+p.x)/32.-1.,p.y,0.,1.); out.colour=weights;',
   x=>x===0?[255,0,0,0]:x===1?[0,255,0,0]:blank)
  const batch=new Mesh(quad()),m=new Float32Array(64)
  for(let i=0;i<4;i++){m[i*16]=1;m[i*16+12]=i}
  Object.assign(batch,{isBatchedMesh:true,_multiDrawCount:3,_multiDrawStarts:[0,0,0],_multiDrawCounts:[6,6,6],
   _matricesTexture:image(m),_colorsTexture:image(new Float32Array([1,0,0,1,0,1,0,1,0,0,1,1,1,1,0,1])),
   _indirectTexture:image(new Uint32Array([3,1,2]))})
  await check(batch,['position','batchingColor','batchingMatrix'],
   '@location(1) tint:vec4f,@location(2) a:vec4f,@location(3) b:vec4f,@location(4) c:vec4f,@location(5) d:vec4f',
   'out.pos=vec4f((d.x+a.x*p.x+b.x+c.x)/32.-1.,p.y,0.,1.); out.colour=tint;',
   x=>[blank,[0,255,0,255],[0,0,255,255],[255,255,0,255]][x]??blank)
  return {images:3,bytes:1536}
 }finally{streams.dispose();texture.destroy();read.destroy()}
}
