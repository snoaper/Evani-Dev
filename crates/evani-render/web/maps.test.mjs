import test from 'node:test'
import assert from 'node:assert/strict'
import {Maps} from './maps.mjs'
import {Surface} from './device.mjs'
import {RenderTarget,DepthTexture,HalfFloatType,RedFormat,LinearMipmapLinearFilter} from './surfaces.mjs'

function harness(){
 const retired=[],created=[],copies=[],passes=[],mips=[]
 const device={
  features:new Set(),
  createSampler(opts){return opts},
  createTexture(opts){
   const [width,height,depthOrArrayLayers=1]=opts.size
   const texture={width,height,depthOrArrayLayers,mipLevelCount:1,...opts,createView(spec){return {texture,...spec}}}
   created.push(texture)
   return texture
  },
  createShaderModule(spec){return spec},
  createRenderPipeline(spec){return {...spec,getBindGroupLayout(){return {}}}},
  createBindGroup(desc){return desc}
 }
 const enc={
  beginRenderPass(desc){
   passes.push(desc)
   return {setPipeline(){},setBindGroup(){},draw(){},end(){}}
  },
  copyTextureToTexture(...args){copies.push(args)}
 }
 const maps=new Maps(device,t=>retired.push(t))
 maps.downsample=(_,r)=>mips.push(r.texture)
 return {maps,enc,created,retired,copies,passes,mips}
}

test('preallocation keeps mips for a striped upload and leaves the bound target alone',()=>{
 const {maps,enc,created,mips}=harness()
 const old=new RenderTarget(32,32)
 const t=new RenderTarget(3072,1648,{depthBuffer:false,generateMipmaps:true,minFilter:LinearMipmapLinearFilter})
 const r={maps,target:old}
 Surface.prototype.initRenderTarget.call(r,t)
 assert.equal(r.target,old)
 assert.equal(created.length,1)
 const texture=created[0]
 assert.equal(texture.mipLevelCount,12)
 for(let i=0;i<4;i++){
  t.texture.generateMipmaps=i===3
  const rt=maps.target(t)
  assert.equal(rt.colors[0].texture,texture)
  maps.finish(enc,rt)
  assert.equal(mips.length,i===3?1:0)
 }
 assert.deepEqual(mips,[texture])
 t.dispose();maps.dispose()
})

test('surface replacement drops old targets, shared coverage and placeholder listeners exactly once',()=>{
 const old=harness(),next=harness()
 const a=new RenderTarget(32,32,{type:HalfFloatType,samples:4})
 const b=new RenderTarget(32,32,{type:HalfFloatType,samples:4})
 b.shareSamples=a
 old.maps.target(b)
 old.maps.placeholder()
 next.maps.target(b)
 assert.equal(old.maps.listeners.size,2)
 old.maps.dispose()
 assert.equal(old.maps.listeners.size,0)
 assert.deepEqual(new Set(old.retired),new Set(old.created))
 assert.equal(old.retired.length,old.created.length)
 assert.equal(next.retired.length,0)
 a.dispose();b.dispose();old.maps.dispose()
 assert.equal(next.maps.listeners.size,0)
 assert.equal(next.retired.length,next.created.length)
 assert.equal(old.retired.length,old.created.length)
})

test('multisample coverage can be shared and survives either disposal order',()=>{
 for(const ownerFirst of [true,false]){
  const {maps,enc,created,retired,passes}=harness()
  const a=new RenderTarget(64,32,{type:HalfFloatType,samples:4,depthTexture:new DepthTexture(64,32)})
  const b=new RenderTarget(64,32,{type:HalfFloatType,samples:4})
  b.shareSamples=a
  const dst=maps.target(b),src=maps.target(a)
  assert.equal(dst.samples,4)
  assert.equal(dst.depth,src.depth)
  assert.notEqual(maps.record(a.depthTexture).texture,src.depth.texture)
  assert.equal(maps.record(a.depthTexture),src.depthResolve)
  assert.deepEqual(created.map(t=>t.sampleCount??1),[4,4,1,1,1])
  const colorA=maps.attachments(src,0,'clear',[0,0,0,0])[0]
  b.resolveColorBuffer=false;b.storeMultisampledColorBuffer=false
  const held=maps.attachments(dst,0,'clear',[1,0,0,1])[0]
  assert.equal(held.storeOp,'store')
  assert.equal(held.resolveTarget,undefined)
  b.resolveColorBuffer=true
  const colorB=maps.attachments(dst,0,'load')[0]
  assert.equal(colorA.view,colorB.view)
  assert.equal(colorB.storeOp,'discard')
  assert.notEqual(colorA.resolveTarget,colorB.resolveTarget)
  maps.finish(enc,src);maps.finish(enc,dst)
  assert.equal(passes.length,1)
  assert.equal(passes[0].depthStencilAttachment.view,src.depthResolve.view)
  const [first,second]=ownerFirst?[a,b]:[b,a]
  first.dispose()
  assert(!retired.includes(src.depth.texture))
  assert(!retired.includes(colorA.view.texture))
  second.dispose()
  assert.equal(retired.length,created.length)
  assert.equal(new Set(retired).size,created.length)
 }
})

test('incompatible multisample requests fail before allocating another image',()=>{
 const {maps,created}=harness()
 const a=new RenderTarget(32,32,{samples:2}),b=new RenderTarget(32,32,{samples:4})
 const rt=maps.target(a),count=created.length
 assert.equal(rt.samples,4)
 b.shareSamples=a
 b.texture.format=RedFormat
 assert.throws(()=>maps.target(b),/matching extent/)
 assert.equal(created.length,count)
 b.shareSamples=b
 assert.throws(()=>maps.target(b),/original multisample/)
})

test('single-sample copies keep full depth and reject invalid extents or formats',()=>{
 const {maps,enc,copies}=harness()
 const a=new RenderTarget(23,14),b=new RenderTarget(23,14)
 maps.copyTarget(enc,a,b,16,7)
 assert.deepEqual(copies.map(c=>c[2]),[[16,7],[23,14]])
 assert.equal(copies[1][0].texture.format,'depth32float')
 assert.throws(()=>maps.copyTarget(enc,a,b,24,7),RangeError)
 assert.throws(()=>maps.copyTarget(enc,a,a),/distinct/)
 assert.throws(()=>maps.copyTarget(enc,a,new RenderTarget(23,14,{samples:4})),/single-sample/)
})

test('cube capture waits until the last face and permits hand-authored mip chains',()=>{
 const {maps,enc,mips,retired}=harness()
 const t=new RenderTarget(64,64,{generateMipmaps:true})
 t.texture.isCubeTexture=true
 const rt=maps.target(t)
 assert.equal(rt.dim,'cube')
 for(let f=0;f<6;f++){
  const a=maps.attachments(rt,f,'clear')[0]
  assert.equal(a.view.baseArrayLayer,f)
  assert.equal(a.view.mipLevelCount,1)
  maps.finish(enc,rt,f)
  assert.equal(mips.length,+(f===5))
 }
 t.texture.mipmapsAutoUpdate=false
 maps.finish(enc,rt,5)
 assert.equal(mips.length,1)
 const lod=maps.target(t,3),layer=maps.attachments(lod,2,'clear')[0].view
 assert.equal(layer.baseMipLevel,3)
 assert.equal(layer.baseArrayLayer,2)
 assert.equal(lod.depth.texture.width,8)
 assert.equal(lod.depth.texture.height,8)
 assert.equal(maps.target(t,3),lod)
 assert.throws(()=>maps.target(t,7),RangeError)
 assert.throws(()=>maps.attachments(lod,6,'load'),RangeError)
 t.dispose()
 assert.equal(retired.length,3)
 t.texture.generateMipmaps=false
 t.texture.mipmaps=Array(3)
 assert.equal(maps.target(t).colors[0].texture.mipLevelCount,3)
})

test('a late volume bake reserves the full mip chain and addresses each depth slice',()=>{
 const {maps,enc,mips}=harness()
 const v=new RenderTarget(2,4,{depthBuffer:false,minFilter:LinearMipmapLinearFilter})
 v.depth=16;v.texture.isData3DTexture=true
 // Some scene importers have no reverse reference on replaced textures.
 delete v.texture.target
 const rt=maps.target(v),stored=maps.record(v.texture)
 assert.equal(stored.dimension,'3d')
 assert.equal(stored.texture.mipLevelCount,5)
 assert(stored.texture.usage&16)
 assert.equal(maps.attachments(rt,12,'clear')[0].depthSlice,12)
 maps.finish(enc,rt,15)
 assert.equal(mips.length,0)
 v.texture.generateMipmaps=true
 maps.finish(enc,rt,15)
 assert.deepEqual(mips,[stored.texture])
 assert.throws(()=>maps.attachments(maps.target(v,2),4,'load'),RangeError)
})

test('only writable, mipmapped RGBA fields use compute for 2D reduction',()=>{
 const {maps}=harness()
 const compute=options=>{
  const t=new RenderTarget(64,32,{depthBuffer:false,generateMipmaps:true,...options})
  const writable=!!(maps.target(t).colors[0].texture.usage&8)
  t.dispose()
  return writable
 }
 assert.equal(compute(),true)
 assert.equal(compute({type:HalfFloatType}),true)
 assert.equal(compute({colorSpace:'srgb'}),false)
 assert.equal(compute({format:RedFormat}),false)
 assert.equal(compute({generateMipmaps:false}),false)
 maps.computeMips=false
 assert.equal(compute({type:HalfFloatType}),false)
})

test('imported targets, external probes and sampler types agree with the material layout',()=>{
 const {maps}=harness()
 const t=new RenderTarget(64,8)
 delete t.texture.target
 t.texture.renderTarget=t
 assert.equal(maps.record(t.texture),maps.target(t).colors[0])
 const probe={externalGPU:{dimension:'cube'},isCubeTexture:true,isPMREMTexture:true,target:t}
 assert.equal(maps.environment(probe),probe.externalGPU)
 assert.equal(maps.placeholder('2d','unfilterable-float').sampler.minFilter,'nearest')
 assert.equal(maps.placeholder('2d','sint').format,'rgba8sint')
 assert.equal(maps.sampler({wrapT:1002},'rgba8unorm').addressModeV,'mirror-repeat')
 const old=maps.record(t.texture)
 t.setSize(32,24)
 assert.notEqual(maps.record(t.texture),old)
 assert.equal(maps.record(t.texture).texture.width,32)
})
