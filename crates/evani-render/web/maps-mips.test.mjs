import test from 'node:test'
import assert from 'node:assert/strict'
import {Maps} from './maps.mjs'
import {DataTexture,DataArrayTexture,Data3DTexture,Texture,RenderTarget,RedFormat,
 HalfFloatType,FloatType,LinearFilter,LinearMipmapLinearFilter,RepeatWrapping} from './surfaces.mjs'

function recorder(){
 const calls={writes:[],views:[],renders:[],dispatches:[],retired:[],passes:0,submits:0,layouts:0,groups:0}
 const pipeline=()=>({getBindGroupLayout(){calls.layouts++;return {}}})
 const device={
  features:new Set(),
  createTexture(d){
   const [width,height,depthOrArrayLayers]=d.size
   return {...d,width,height,depthOrArrayLayers,createView(v){calls.views.push(v);return v}}
  },
  createShaderModule:d=>d,createBindGroup(d){calls.groups++;return d},createSampler:d=>d,
  createBindGroupLayout:d=>d,createPipelineLayout:d=>calls.explicitLayout=d,
  createRenderPipeline:pipeline,createComputePipeline:pipeline,
  queue:{
   writeTexture({origin},data,layout,size){calls.writes.push({origin,data:[...data],size})},
   copyExternalImageToTexture(){},submit(){calls.submits++}
  },
  createCommandEncoder(){return {
   beginRenderPass({colorAttachments:[{view,depthSlice}]}){
    calls.renders.push([view.baseArrayLayer,view.baseMipLevel,depthSlice])
    return {setPipeline(){},setBindGroup(){},draw(){},end(){}}
   },
   beginComputePass(){
    calls.passes++
    return {setPipeline(){},setBindGroup(){},dispatchWorkgroups(...size){calls.dispatches.push(size)},end(){}}
   },
   finish(){}
  }}
 }
 return {maps:new Maps(device,t=>calls.retired.push(t)),calls}
}

test('mip generation follows sparse uploads only after all layers have been initialized',()=>{
 const {maps,calls}=recorder()
 const data=new Uint8Array(4*2*8).map((_,i)=>i)
 const t=new DataArrayTexture(data,4,2,8)
 t.format=RedFormat;t.flipY=true;t.generateMipmaps=true
 t.addLayerUpdate(3)
 const r=maps.record(t),views=calls.views.length
 assert.equal(r.texture.mipLevelCount,3)
 assert.equal(calls.renders.length,16)
 assert.equal(calls.layouts,1)
 assert.equal(calls.writes[0].data.length,data.length)
 assert.deepEqual(calls.writes[0].data.slice(0,8),[4,5,6,7,0,1,2,3])
 calls.writes.length=calls.renders.length=0
 for(const layer of [7,3,2,3])t.addLayerUpdate(layer)
 t.needsUpdate=true
 assert.equal(maps.record(t),r)
 assert.deepEqual(calls.renders,[
  [2,1,undefined],[2,2,undefined],[3,1,undefined],[3,2,undefined],[7,1,undefined],[7,2,undefined]
 ])
 assert.deepEqual(calls.writes,[
  {origin:[0,0,2],size:[4,2,2],data:[20,21,22,23,16,17,18,19,28,29,30,31,24,25,26,27]},
  {origin:[0,0,7],size:[4,2,1],data:[60,61,62,63,56,57,58,59]}
 ])
 assert.equal(t.layerUpdates.size,0)
 assert.equal(calls.views.length,views)
 assert.equal(maps.record(t),r)
 assert.equal(calls.submits,2)
 t.needsUpdate=true
 maps.record(t)
 assert.equal(calls.renders.length,6+16)
 t.image={data:new Uint8Array(8*2*8),width:8,height:2,depth:8}
 t.addLayerUpdate(1);t.needsUpdate=true
 const resized=maps.record(t)
 assert.equal(calls.renders.length,6+16+24)
 assert.deepEqual(calls.retired,[r.texture])
 t.dispose()
 assert.deepEqual(calls.retired,[r.texture,resized.texture])
})

test('inverted partial updates flip both row order and destination origin',()=>{
 const {maps,calls}=recorder()
 const data=new Uint8Array(16).map((_,i)=>i)
 const t=new DataTexture(data,2,8,RedFormat)
 t.flipY=true
 const r=maps.record(t)
 assert.equal(r.texture.usage&16,0)
 t.addUpdateRange(4,2);t.addUpdateRange(2,2);t.addUpdateRange(14,1);t.needsUpdate=true
 maps.record(t)
 assert.deepEqual(calls.writes.slice(1),[
  {origin:[0,5],size:[2,2],data:[4,5,2,3]},
  {origin:[0,0],size:[2,1],data:[14,15]}
 ])
 assert.equal(t.updateRanges.length,0)
 assert.equal(calls.submits,0)
})

test('copying into a blank texture refreshes the destination layer through its last mip',()=>{
 const {maps,calls}=recorder()
 const t=new DataArrayTexture(null,8,8,4)
 t.generateMipmaps=true
 maps.copy(new DataTexture(new Uint8Array(16),2,2),t,{x:3,y:2,z:1})
 assert.deepEqual(calls.writes[0].origin,[3,2,1])
 assert.deepEqual(calls.renders,[[1,1,undefined],[1,2,undefined],[1,3,undefined]])
 assert.equal(calls.submits,1)
 assert.throws(()=>maps.copy(new DataTexture(new Uint8Array(4)),t,{z:4}),RangeError)
 assert.equal(calls.writes.length,1)
})

test('a sparse array prepares mip bindings only for the layers actually touched',()=>{
 const {maps,calls}=recorder()
 const t=new DataArrayTexture(null,256,256,256)
 t.generateMipmaps=true
 const patch=new DataTexture(new Uint8Array(16),2,2)
 const r=maps.record(t)
 assert.equal(calls.views.length,1)
 for(const [z,n] of [[255,1],[255,1],[2,2],[255,2]]){
  maps.copy(patch,t,{z})
  assert.deepEqual([calls.views.length,calls.groups],[1+9*n,8*n])
  assert.deepEqual(calls.renders.slice(-8),Array.from({length:8},(_,i)=>[z,i+1,undefined]))
 }
 assert.equal(calls.layouts,1)
 assert.equal(calls.submits,4)
 t.dispose()
 assert.deepEqual(calls.retired,[r.texture])
})

test('a full upload fills gaps in a partially populated mip cache in layer order',()=>{
 const {maps,calls}=recorder()
 const t=new DataArrayTexture(null,4,4,4)
 t.generateMipmaps=true
 maps.copy(new DataTexture(new Uint8Array(4)),t,{z:1})
 t.image.data=new Uint8Array(4*4*4*4);t.needsUpdate=true
 maps.record(t)
 assert.deepEqual([calls.views.length,calls.groups],[13,8])
 assert.deepEqual(calls.renders.slice(2),[0,1,2,3].flatMap(z=>[[z,1,undefined],[z,2,undefined]]))
})

test('volume depth controls mip count, compute dispatches share one pass, narrow formats use slices',()=>{
 const {maps,calls}=recorder()
 const t=new Data3DTexture(new Uint16Array(2*2*32*4),2,2,32)
 t.type=HalfFloatType;t.generateMipmaps=true
 const r=maps.record(t)
 assert.equal(r.texture.mipLevelCount,6)
 assert.equal(r.texture.usage&8,8)
 assert.equal(calls.passes,1)
 assert.deepEqual(calls.dispatches,[[1,1,4],[1,1,2],[1,1,1],[1,1,1],[1,1,1]])
 const narrow=new Data3DTexture(new Uint8Array(4),1,1,4)
 narrow.format=RedFormat;narrow.generateMipmaps=true
 assert.equal(maps.record(narrow).texture.usage&24,16)
 assert.deepEqual(calls.renders,[[0,1,0],[0,1,1],[0,2,0]])
})

test('sampler changes replace the binding identity while retaining GPU storage',()=>{
 const {maps,calls}=recorder()
 const image=new Texture({width:4,height:4})
 const before=maps.record(image)
 assert.equal(before.texture.usage&16,16)
 image.wrapS=RepeatWrapping;image.anisotropy=32;image.needsUpdate=true
 const after=maps.record(image)
 assert.notEqual(after,before)
 assert.equal(after.texture,before.texture)
 assert.equal(after.view,before.view)
 assert.equal(after.chain,before.chain)
 assert.equal(after.sampler.addressModeU,'repeat')
 assert.equal(after.sampler.maxAnisotropy,16)
 assert.equal(before.sampler.addressModeU,'clamp-to-edge')
 image.needsUpdate=true
 assert.equal(maps.record(image),after)
 const t=new DataTexture(new Float32Array(4),1,1,undefined,FloatType)
 t.minFilter=LinearMipmapLinearFilter;t.magFilter=LinearFilter;t.anisotropy=8
 const point=maps.record(t).sampler
 assert.equal(point.minFilter,'nearest')
 assert.equal(point.maxAnisotropy,1)
 assert.equal(calls.retired.length,0)
})

test('single-level targets share a view and retire illumination when resized',()=>{
 const {maps,calls}=recorder()
 const target=new RenderTarget(1,1,{depthBuffer:false}),t=target.texture
 const r=maps.record(t)
 assert.equal(r.view,r.first)
 t.wrapT=RepeatWrapping;t.needsUpdate=true
 assert.equal(maps.record(t).sampler.addressModeV,'repeat')
 const probe=maps.environment(t)
 assert.equal(probe.texture.height,1)
 assert.equal(maps.environment(t),probe)
 target.setSize(4,2)
 assert.deepEqual(calls.retired,[r.texture,probe.texture])
 assert.notEqual(maps.environment(t),probe)
})

test('panoramas can arrive late, use core-only float32, and refresh after a patch',()=>{
 const {maps,calls}=recorder(),sky=new Texture()
 assert.equal(maps.environment(sky),maps.placeholder('2d-array'))
 assert.equal(calls.submits,0)
 sky.image={width:4,height:2};sky.needsUpdate=true
 const probe=maps.environment(sky)
 assert.equal(probe.texture.depthOrArrayLayers,9)
 maps.copy(new DataTexture(new Uint8Array(4)),sky)
 assert.deepEqual(calls.retired,[probe.texture])
 assert.notEqual(maps.environment(sky),probe)
 const hdr=new DataTexture(new Float32Array(4*2*4),4,2,undefined,FloatType)
 hdr.minFilter=hdr.magFilter=LinearFilter
 maps.environment(hdr)
 const {entries}=calls.explicitLayout.bindGroupLayouts[0]
 assert.equal(entries[0].texture.sampleType,'unfilterable-float')
 assert.equal(entries[1].sampler.type,'non-filtering')
 assert.equal(maps.record(hdr).sampler.magFilter,'nearest')
})
