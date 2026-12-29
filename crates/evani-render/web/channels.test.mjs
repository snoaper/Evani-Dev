import test from 'node:test'
import assert from 'node:assert/strict'
import {packChannels} from './channels.mjs'
import {Maps} from './maps.mjs'
import {Texture,HalfFloatType,RGFormat,RepeatWrapping} from './surfaces.mjs'

// CPU-only command recorder. Exercise the padded layout independently of
// the hardware checks for half-float sampling.
function fixture(t){
 for(const [key,value] of Object.entries({
  GPUTextureUsage:{COPY_SRC:1,COPY_DST:2,TEXTURE_BINDING:4},
  GPUBufferUsage:{COPY_SRC:4,COPY_DST:8,STORAGE:128}
 })){
  if(key in globalThis)continue
  globalThis[key]=value
  t.after(()=>delete globalThis[key])
 }
 const calls=[],retired=[],pipelines=[]
 const device={
  limits:{maxBufferSize:1<<28,maxStorageBufferBindingSize:1<<27},
  createSampler(opts){return opts},
  createTexture(opts){return {...opts,createView(){return {}}}},
  createBuffer(opts){return opts},
  createShaderModule(spec){return spec},
  createComputePipeline(spec){pipelines.push(spec);return {getBindGroupLayout(){return {}}}},
  createBindGroup(spec){return spec}
 }
 const enc={
  copyTextureToBuffer(...args){calls.push(['read',...args])},
  copyBufferToTexture(...args){calls.push(['write',...args])},
  beginComputePass(){
   return {setPipeline(){},setBindGroup(){},end(){},
    dispatchWorkgroups(x,y){calls.push(['pack',x,y])}}
  }
 }
 const maps=new Maps(device,r=>retired.push(r))
 const source=new Texture({width:131,height:9})
 source.wrapS=source.wrapT=RepeatWrapping;source.anisotropy=2;source.type=HalfFloatType
 const src={...source.image,format:'rgba16float',dimension:'2d',depthOrArrayLayers:1,
  mipLevelCount:8,sampleCount:1,usage:7,createView(){return {}}}
 source.externalGPU=maps.wrap(src,source)
 return {source,src,surface:{maps,commands:()=>enc},calls,retired,pipelines}
}

test('one integer dispatch packs every mip of an odd, non-square image without filtering',t=>{
 const {surface,source,src,calls,retired,pipelines}=fixture(t)
 const pair=packChannels(surface,source,'rb'),record=surface.maps.record(pair)
 assert.equal(pair.type,HalfFloatType);assert.equal(pair.format,RGFormat)
 assert.equal(record.sampler,source.externalGPU.sampler)
 assert.equal(record.format,'rg16float')
 assert.equal(record.texture.mipLevelCount,src.mipLevelCount)
 assert.deepEqual(record.texture.size,[131,9])
 assert.equal(calls.length,17)
 const shader=pipelines[0].compute.module.code
 assert.match(shader,/\.rb;/)
 assert.doesNotMatch(shader,/textureSample|textureLoad|f16|f32/)
 let end=0
 for(let i=0;i<8;i++){
  const [read,from,input,size]=calls[i],[write,output,to,rect]=calls[9+i]
  assert.equal(read,'read');assert.equal(write,'write')
  assert.equal(from.texture,src);assert.equal(to.texture,record.texture)
  assert.equal(from.mipLevel,i);assert.equal(to.mipLevel,i)
  assert.deepEqual(rect,[Math.max(1,131>>i),Math.max(1,9>>i)])
  assert.deepEqual(size,rect)
  assert.equal(output.offset,end)
  assert.equal(output.bytesPerRow%256,0);assert(output.bytesPerRow>=rect[0]*4)
  assert.equal(input.offset,2*end)
  assert.equal(input.bytesPerRow,2*output.bytesPerRow)
  assert.equal(input.buffer,retired[0]);assert.equal(output.buffer,retired[1])
  end+=output.bytesPerRow*size[1]
 }
 assert.deepEqual(calls[8],['pack',3,Math.ceil(end/(256*3))])
 assert.deepEqual(retired.map(b=>b.size),[end*2,end])
 pair.dispose();pair.dispose()
 assert.equal(pair.externalGPU,null)
 assert.equal(retired.length,3);assert.equal(retired[2],record.texture)
 assert.equal(surface.maps.record(source).texture,src)
})

test('pipelines are shared by swizzle and snapshots have independent lifetimes',t=>{
 const {surface,source,pipelines,retired}=fixture(t)
 const a=packChannels(surface,source,'rg'),b=packChannels(surface,source,'rg'),c=packChannels(surface,source,'ba')
 assert.equal(pipelines.length,2)
 assert.match(pipelines[0].compute.module.code,/\.rg;/)
 assert.match(pipelines[1].compute.module.code,/\.ba;/)
 assert.notEqual(a.externalGPU.texture,b.externalGPU.texture)
 a.dispose();assert(b.externalGPU)
 surface.maps.dispose()
 assert.equal(retired.length,9)
 assert.equal(b.externalGPU,null);assert.equal(c.externalGPU,null)
})

test('unsupported sources fail before creating GPU resources or recording copies',t=>{
 const {surface,source,src,calls,retired,pipelines}=fixture(t)
 for(const pair of ['r','RGB','Rg','rr;','rb\n',null])assert.throws(()=>packChannels(surface,source,pair),TypeError)
 for(const change of [{format:'rgba8unorm'},{sampleCount:4},{depthOrArrayLayers:2},{usage:4}]){
  source.externalGPU.texture={...src,...change}
  assert.throws(()=>packChannels(surface,source,'rb'),TypeError)
 }
 source.externalGPU.texture=src
 surface.maps.device.limits.maxStorageBufferBindingSize=1024
 assert.throws(()=>packChannels(surface,source,'rb'),RangeError)
 surface.current={pass:{}}
 assert.throws(()=>packChannels(surface,source,'rg'),/between render passes/)
 assert.deepEqual([calls.length,pipelines.length,retired.length],[0,0,0])
})
