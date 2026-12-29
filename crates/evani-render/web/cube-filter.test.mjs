import test from 'node:test'
import assert from 'node:assert/strict'
import {CubeFilter} from './cube-filter.mjs'
import {sceneProbe} from './capture.mjs'
import {probeLevels,cubeLight} from './cube-lights.mjs'
import {Vector3} from './math.mjs'
import {Programs} from './programs.mjs'
import {Mesh} from './nodes.mjs'
import {BoxGeometry} from './primitives.mjs'
import {MeshStandardMaterial,MeshPhysicalMaterial,MeshLambertMaterial} from './surfaces.mjs'

const close=(actual,expected,eps=1e-5)=>assert.ok(Math.abs(actual-expected)<eps,actual+' != '+expected)

function rig(){
 const calls=[],copies=[],retired=[],draws=[],warm=[]
 let target={},face=4,mip=2
 const tex=desc=>({...desc,createView(opts){return {texture:this,...opts}}})
 const raw=tex({label:'capture'})
 const pipe=desc=>({id:desc.compute.entryPoint,getBindGroupLayout:()=>({})})
 const device={
  createTexture:tex,
  createBuffer({size}){
   const data=new ArrayBuffer(size)
   return {getMappedRange:()=>data,f:new Float32Array(data),u:new Uint32Array(data),unmap(){}}
  },
  createShaderModule:({code})=>({code}),
  createComputePipeline:pipe,
  async createComputePipelineAsync(desc){warm.push(desc.compute.entryPoint);return pipe(desc)},
  createBindGroup:({entries})=>Object.fromEntries(entries.map(e=>[e.binding,e.resource]))
 }
 const encoder={
  beginComputePass(){
   return {setPipeline(p){this.id=p.id},setBindGroup(_,group){this.group=group},
    dispatchWorkgroups(x,y,z){calls.push({id:this.id,group:this.group,x,y,z})},end(){}}
  },
  copyTextureToTexture(...args){copies.push(args)}
 }
 const maps={
  sampler:()=>({}),retire:g=>retired.push(g),wrap:(texture,_,dimension)=>({texture,dimension}),
  target:()=>({colors:[{texture:raw}]})
 }
 return {device,maps,calls,copies,retired,draws,warm,
  commands:()=>encoder,getRenderTarget:()=>target,getActiveCubeFace:()=>face,getActiveMipmapLevel:()=>mip,
  setRenderTarget(t,f=0,m=0){target=t;face=f;mip=m},
  render(_world,camera){camera.updateMatrixWorld();draws.push({face,camera})},
  async compileAsync(){assert.equal(target.faces,6)}
 }
}

test('probe preserves capture orientation, parent face and mip across every yield',async()=>{
 const r=rig(),probe=new CubeFilter(r),was=r.getRenderTarget()
 await probe.ready({})
 const job=probe.bake({})
 for(let i=0;i<3;i++){
  assert.equal(job.next().done,false)
  assert.equal(r.draws.length,2*(i+1))
  assert.equal(r.getRenderTarget(),was)
  assert.equal(r.getActiveCubeFace(),4)
  assert.equal(r.getActiveMipmapLevel(),2)
 }
 const facing=[[1,0,0],[-1,0,0],[0,1,0],[0,-1,0],[0,0,1],[0,0,-1]]
 for(let i=0;i<6;i++){
  const {face,camera}=r.draws[i]
  assert.equal(face,i)
  close(camera.getWorldDirection(new Vector3()).distanceTo(new Vector3(...facing[i])),0)
  assert.deepEqual(camera.up.toArray(),i===2?[0,0,1]:i===3?[0,0,-1]:[0,-1,0])
 }
 assert.equal(r.calls.length,0)
 assert.equal(r.copies.length,0)
})

test('six filtered roughness levels publish together with cached resources and no partial writes',async()=>{
 const r=rig(),filter=new CubeFilter(r)
 await filter.ready({})
 await filter.ready({})
 assert.deepEqual(r.warm,['lobe','broad','shrink'])
 const record=filter.texture.externalGPU
 assert.equal(record.dimension,'cube')
 assert.equal(record.texture.format,'rgba16float')
 assert.equal(record.texture.mipLevelCount,6)
 const job=filter.bake({})
 for(let i=0;i<16;i++){job.next();assert.equal(r.copies.length,0)}
 assert.equal(job.next().done,false)
 assert.equal(r.copies.length,6)
 assert.equal(job.next().done,true)
 assert.equal(r.draws.length,6)
 for(let lod=0;lod<6;lod++){
  const [src,dest,extent]=r.copies[lod]
  assert.equal(src.mipLevel,lod)
  assert.equal(dest.texture,record.texture)
  assert.equal(dest.mipLevel,lod)
  assert.deepEqual(extent,[256>>lod,256>>lod,6])
 }
 const count=r.calls.length,first=r.calls[0].group
 const later=filter.bake({})
 for(let i=0;i<12;i++)later.next()
 assert.equal(r.copies.length,6)
 assert.equal(r.calls[count].group,first)
 assert.equal([...filter.bake({})].length,17)
 assert.equal(filter.texture.externalGPU,record)
 assert.equal(r.copies.length,12)
 assert.equal(later.next().done,true)
 const cancelled=filter.bake({})
 for(let i=0;i<8;i++)cancelled.next()
 const resources=filter.resources.length
 filter.dispose()
 filter.dispose()
 assert.equal(cancelled.next().done,true)
 await assert.rejects(filter.ready({}),/Disposed/)
 assert.equal(r.retired.length,resources)
 assert.equal(filter.texture.externalGPU,null)
})

test('GGX and Gaussian kernels conserve flat light and cover each slice once',()=>{
 const r=rig(),filter=new CubeFilter(r)
 assert.equal([...filter.bake({})].length,17)
 const seen=Array.from({length:6},()=>new Array(6).fill(0))
 let blur=0,reduction=0
 for(const {group:g,id,x,y,z} of r.calls){
  assert.equal(x,y)
  const lod=g[2].baseMipLevel
  if(id==='shrink'){
   assert.equal(g[4].texture,g[2].texture)
   assert.equal(g[4].baseMipLevel,lod-1)
   assert.equal(z,6)
   reduction++
   continue
  }
  const {u,f}=g[3].buffer
  const start=u[0],n=u[1]
  assert.equal(x,32>>lod)
  assert.equal(n,!lod?20:lod<=2?256:768)
  if(!lod)blur++
  else for(let j=start;j<start+z;j++)seen[lod][j]++
  let sum=0
  for(let i=0;i<n;i++){
   const [a,b,c,d]=f.subarray(4+i*4,8+i*4)
   close(Math.hypot(a,b,c),1)
   assert.ok(d>=0&&Number.isFinite(d))
   if(id==='lobe')sum+=lod?c:d
  }
  if(id==='lobe')close(sum*f[3],1)
  else {
   assert.equal(f[3],4)
   close(f[2],(1-Math.sqrt(1-lod/5))**4)
  }
 }
 assert.equal(blur,2)
 assert.equal(reduction,8)
 assert.ok(seen.slice(1).flat().every(n=>n===1))
})

test('unblurred capture, cancellation, validation and recovery preserve the output contract',async()=>{
 const r=rig(),probe=new CubeFilter(r,{sigma:0,size:64})
 assert.throws(()=>new CubeFilter(r,{size:96}),RangeError)
 assert.throws(()=>new CubeFilter(r,{sigma:-.001}),RangeError)
 assert.throws(()=>probe.camera.update(r,{},4,3),RangeError)
 const old=probe.bake({})
 old.next()
 const prior=probe.texture.externalGPU
 r.device=rig().device
 assert.equal(old.next().done,true)
 assert.equal(r.copies.length,0)
 await probe.ready({})
 assert.notEqual(probe.texture.externalGPU,prior)
 assert.ok([...probe.bake({})].length)
 assert.equal(r.copies.length,5)
 assert.equal(r.copies[0][0].texture.label,'capture')
 assert.equal(probe.texture.mipmaps.length,4)
 assert.equal(r.calls.filter(c=>c.id==='lobe').length,0)
})

test('only prefiltered cubes request hardware mip interpolation',()=>{
 assert.equal(probeLevels(null),0)
 assert.equal(probeLevels({isCubeTexture:true}),0)
 assert.equal(probeLevels({isPMREMTexture:true}),0)
 assert.throws(()=>cubeLight(0),RangeError)
 for(const size of [64,128,256,512,1024]){
  const {texture,last}=new CubeFilter(rig(),{size})
  assert.equal(probeLevels(texture),last)
  assert.match(cubeLight(last),/uniform samplerCube evProbe;/)
  assert.ok(cubeLight(last).includes('*'+last+'.;'))
 }
})

test('standard shader keys track the cube layout without invalidating ordinary or authored programs',()=>{
 const create=entry=>entry
 function programs(materialLayers){
  const device={features:new Set(['float32-filterable']),createBindGroupLayout:create,
   createPipelineLayout:create,createShaderModule:create}
  const renderer={options:{materialLayers},device,properties:{get:()=>({})}}
  return new Programs(renderer,{material:source=>source})
 }
 const medium=new CubeFilter(rig()).texture,large=new CubeFilter(rig(),{size:512}).texture
 for(const Surface of [MeshStandardMaterial,MeshPhysicalMaterial,MeshLambertMaterial]){
  const mesh=new Mesh(new BoxGeometry(),new Surface()),bank=programs()
  const find=(environment,cache=bank)=>cache.find(mesh,mesh.material,mesh.geometry,{world:{environment}})
  const kind=program=>program.textures.find(f=>f.name==='evProbe')?.dimension
  const plain=find(null),cube=find(medium)
  assert.equal(kind(plain),'2d-array')
  assert.equal(kind(cube),'cube')
  assert.equal(find({}),plain)
  assert.equal(find({...medium}),cube)
  assert.notEqual(find(large),cube)
  assert.equal(bank.cache.size,3)
  assert.ok([...bank.cache.keys()][0].startsWith('268435456|'))
  const authored=programs(()=>({mode:'custom',flags:{},uniforms:{},
   vs:'void main(){gl_Position=vec4(position,1.);}',
   fs:'uniform samplerCube evProbe;void main(){gl_FragColor=textureLod(evProbe,vec3(0.,1.,0.),5.);}'}))
  assert.equal(find(null,authored),find(medium,authored))
  assert.equal(kind(find(large,authored)),'cube')
  assert.ok([...authored.cache.keys()][0].startsWith('268435456|'))
 }
})

test('capture failure restores the earlier framebuffer',()=>{
 const r=rig(),filter=new CubeFilter(r),was=r.getRenderTarget()
 r.render=()=>{throw Error('capture aborted')}
 assert.throws(()=>filter.bake({}).next(),/capture aborted/)
 assert.equal(r.getRenderTarget(),was)
 assert.equal(r.getActiveCubeFace(),4)
 assert.equal(r.getActiveMipmapLevel(),2)
 assert.equal(r.copies.length,0)
})

test('panorama conversion restores a nested cubemap face and mip',()=>{
 const r=rig(),was=r.getRenderTarget()
 r.flush=()=>{}
 const texture=sceneProbe(r,{},{resolution:64})
 assert.equal(r.draws.length,7)
 assert.equal(texture.image.width,256)
 assert.equal(texture.image.height,128)
 assert.equal(r.getRenderTarget(),was)
 assert.equal(r.getActiveCubeFace(),4)
 assert.equal(r.getActiveMipmapLevel(),2)
})

test('a cut or teardown during pipeline warmup never replaces the live probe',async()=>{
 const r=rig(),filter=new CubeFilter(r)
 const pending=filter.ready({})
 const slices=[...filter.bake({})]
 const record=filter.texture.externalGPU
 await pending
 assert.equal(slices.length,17)
 assert.equal(filter.texture.externalGPU,record)
 const cancelled=new CubeFilter(r),warm=cancelled.ready({})
 cancelled.dispose()
 await warm
 assert.equal(cancelled.texture.externalGPU,null)
 assert.equal(cancelled.resources,null)
})
