import test from 'node:test'
import assert from 'node:assert/strict'
import {Maps} from './maps.mjs'
import {DataTexture,DataArrayTexture,Data3DTexture,Texture,RenderTarget,RedFormat,RGFormat,
 HalfFloatType,FloatType,LinearFilter,LinearMipmapLinearFilter,RepeatWrapping} from './surfaces.mjs'

function recorder(){
 const calls={writes:[],views:[],renders:[],commands:[],dispatches:[],retired:[],copies:[],shaders:[],passes:0,submits:0,layouts:0,groups:0}
 const pipeline=()=>({getBindGroupLayout(){calls.layouts++;return {}}})
 const device={
  features:new Set(),
  limits:{maxStorageBufferBindingSize:134217728,maxBufferSize:268435456},
  createTexture(d){
   const [width,height,depthOrArrayLayers]=d.size
   return {...d,width,height,depthOrArrayLayers,createView(v){calls.views.push(v);return v}}
  },
  createShaderModule(d){calls.shaders.push(d.code);return d},
  createBuffer:d=>d,createBindGroup(d){calls.groups++;return d},createSampler:d=>d,
  createBindGroupLayout:d=>d,createPipelineLayout:d=>calls.explicitLayout=d,
  createRenderPipeline:pipeline,createComputePipeline:pipeline,
  queue:{
   writeTexture({origin},data,layout,size){calls.writes.push({origin,data:[...data],size})},
   copyExternalImageToTexture(){},submit(){calls.submits++}
  },
  createCommandEncoder(){return {
   copyBufferToTexture({bytesPerRow},{mipLevel},size){calls.copies.push([bytesPerRow,mipLevel,...size])},
   beginRenderPass({colorAttachments:[{view,depthSlice,loadOp}]}){
    calls.renders.push([view.baseArrayLayer,view.baseMipLevel,depthSlice])
    const draws=[]
    calls.commands.push({loadOp,draws})
    let scissor
    return {setPipeline(){},setBindGroup(){},setScissorRect(...rect){scissor=rect},draw(){draws.push(scissor)},end(){}}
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

const full={loadOp:'clear',draws:[undefined]}
const clipped=(...draws)=>({loadOp:'load',draws})

test('only a warm layer loads its prior mips and clips the projected patch',()=>{
 const {maps,calls}=recorder()
 const t=new DataArrayTexture(null,512,256,3)
 t.partialMipmaps=t.generateMipmaps=true
 const source=new DataTexture(new Uint8Array(7*6*4),7,6)
 const copy=z=>{calls.commands.length=0;maps.copy(source,t,{x:125,y:59,z})}
 copy(2)
 assert.deepEqual(calls.commands,Array(9).fill(full))
 copy(2)
 assert.deepEqual(calls.commands,[
  clipped([62,29,4,4]),clipped([31,14,2,3]),clipped([15,7,2,2]),...Array(6).fill(full)
 ])
 assert.equal(calls.groups,9)
 copy(0)
 assert.deepEqual(calls.commands,Array(9).fill(full))
 // A full refresh after partial draws must reset the cached load operation.
 maps.updateMips(maps.record(t),[2])
 assert.deepEqual(calls.commands.slice(-9),Array(9).fill(full))
})

test('flipped sparse row edits project one box in destination order, wide gaps use full passes',()=>{
 const {maps,calls}=recorder()
 const w=256,t=new DataTexture(new Uint8Array(w*128),w,128,RedFormat)
 t.partialMipmaps=t.generateMipmaps=t.flipY=true
 maps.record(t)
 for(const [row,count] of [[15,1],[1,2],[9,1]])t.addUpdateRange(row*w,count*w)
 t.needsUpdate=true
 calls.commands.length=0
 maps.record(t)
 assert.deepEqual(calls.commands,[
  clipped([0,56,128,8]),clipped([0,28,64,4]),...Array(6).fill(full)
 ])
 assert.equal(calls.submits,2)
 assert.equal(t.updateRanges.length,0)
 t.addUpdateRange(0,w);t.addUpdateRange(125*w,w);t.needsUpdate=true
 maps.record(t)
 assert.deepEqual(calls.commands.slice(-8),Array(8).fill(full))
})

test('scattered edits keep one draw per level without skipping the last row',()=>{
 const {maps,calls}=recorder()
 const w=128,t=new DataTexture(new Uint8Array(w*512),w,512,RedFormat)
 t.partialMipmaps=t.generateMipmaps=true
 maps.record(t)
 for(let row=0;row<=72;row+=8)t.addUpdateRange(row*w+1,1)
 t.needsUpdate=true
 maps.record(t)
 assert.deepEqual(calls.commands[9],clipped([0,0,64,37]))
 assert.equal(calls.writes.length,11)
})

test('a one-pixel axis stays covered and non-power-of-two chains keep the area filter',()=>{
 for(const [w,h] of [[1,4096],[130,128]]){
  const {maps,calls}=recorder()
  const t=new DataTexture(new Uint8Array(w*h),w,h,RedFormat)
  t.partialMipmaps=t.generateMipmaps=true
  const r=maps.record(t)
  calls.commands.length=0
  maps.copy(new DataTexture(new Uint8Array(1),1,1,RedFormat),t,{y:h-1})
  if(w===1)assert.deepEqual(calls.commands.slice(0,2),[clipped([0,2047,1,1]),clipped([0,1023,1,1])])
  else assert.deepEqual(calls.commands,Array(r.texture.mipLevelCount-1).fill(full))
 }
})

test('ordered patches share one rebuild, clipping is opt-in and limited to the selected layer',()=>{
 const {maps,calls}=recorder()
 const t=new DataArrayTexture(null,256,256,3)
 t.generateMipmaps=true
 const a=new DataTexture(new Uint8Array(8).fill(17),2,1)
 const b=new DataTexture(new Uint8Array(4).fill(32),1,1)
 const edits=[{source:a,x:5,y:7},{source:b,x:6,y:7},{source:a,x:15,y:12}]
 maps.copyPatches([],t)
 assert.equal(calls.submits,0)
 for(let i=0;i<2;i++)maps.copyPatches(edits,t,2)
 assert.deepEqual(calls.commands,Array(16).fill(full))
 t.partialMipmaps=true
 maps.copyPatches(edits,t,2)
 assert.equal(calls.submits,3)
 assert.equal(calls.writes.length,9)
 assert.deepEqual(calls.writes.slice(-3).map(w=>[w.origin,w.data[0]]),[
  [[5,7,2],17],[[6,7,2],32],[[15,12,2],17]
 ])
 assert.deepEqual(calls.commands.slice(-8),[
  clipped([2,3,7,4]),clipped([1,1,4,3]),clipped([0,0,3,2]),...Array(5).fill(full)
 ])
 assert.ok(calls.renders.every(([z])=>z===2))
 maps.copyPatches(edits,t,1)
 assert.deepEqual(calls.commands.slice(-8),Array(8).fill(full))
})

test('invalid batches fail before any writes and mip-free batches need no render pass',()=>{
 const {maps,calls}=recorder()
 const t=new DataTexture(null,16,16),source=new DataTexture(new Uint8Array(16),2,2)
 const edits=[{source},{source,x:15}]
 assert.throws(()=>maps.copyPatches(edits,t),RangeError)
 edits[1].x=0
 assert.throws(()=>maps.copyPatches(edits,t,1),RangeError)
 assert.throws(()=>maps.copyPatches(edits,new Data3DTexture(null,16,16,2)),TypeError)
 const bad=new DataTexture(new Float32Array(16),2,2)
 assert.throws(()=>maps.copyPatches([{source},{source:bad}],t),TypeError)
 assert.equal(calls.writes.length,0)
 maps.copyPatches(edits,t)
 assert.equal(calls.writes.length,2)
 assert.equal(calls.submits,0)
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

test('2D compute and render mips keep separate pipelines and share odd-axis coverage',()=>{
 const {maps,calls}=recorder()
 const make=()=>maps.target(new RenderTarget(35,21,{depthBuffer:false,generateMipmaps:true}))
 const run=rt=>maps.finish(maps.device.createCommandEncoder(),rt)
 const a=make()
 assert.equal(a.colors[0].texture.usage&24,24)
 run(a)
 assert.equal(calls.passes,1)
 assert.deepEqual(calls.dispatches,[[3,2,1],[1,1,1],[1,1,1],[1,1,1],[1,1,1]])
 assert.match(calls.shaders[0],/texture_storage_2d<rgba8unorm,write>/)
 maps.computeMips=false
 const b=make()
 assert.equal(b.colors[0].texture.usage&24,16)
 run(b)
 assert.equal(calls.renders.length,5)
 assert.equal(calls.shaders.length,2)
 for(const code of calls.shaders)assert.match(code,/let odd=/)
 const views=calls.views.length
 run(a)
 assert.equal(calls.passes,2)
 assert.equal(calls.views.length,views)
 assert.equal(calls.layouts,2)
})

test('compact volumes keep packed copies for even chains and area-filter odd levels',()=>{
 for(const [format,channels] of [[RedFormat,1],[RGFormat,2]]){
  const {maps,calls}=recorder()
  function volume(width){
   const t=new Data3DTexture(new Uint8Array(width*8*4*channels),width,8,4)
   t.format=format;t.generateMipmaps=true
   return maps.record(t)
  }
  volume(16)
  assert.deepEqual(calls.copies,[[256,1,8,4,2],[256,2,4,2,1],[256,3,2,1,1],[256,4,1,1,1]])
  assert.equal(calls.retired.length,1)
  assert.equal(calls.renders.length,0)
  volume(12) // 12 -> 6 -> 3: an initially even extent can still lose a corner.
  assert.equal(calls.copies.length,4)
  assert.equal(calls.renders.length,4)
  assert.match(calls.shaders[1],/let odd=/)
  maps.device.limits.maxStorageBufferBindingSize=1024
  volume(16) // The 256-byte alignment raises the scratch requirement to 2048.
  assert.equal(calls.copies.length,4)
  assert.equal(calls.renders.length,9)
 }
})

test('a sparse R8 array and a packed R8 volume with the same extents keep distinct mip paths',()=>{
 const {maps,calls}=recorder()
 const array=new DataArrayTexture(null,8,8,8),volume=new Data3DTexture(null,8,8,8)
 for(const t of [array,volume]){t.format=RedFormat;t.generateMipmaps=true}
 const tile=new DataTexture(new Uint8Array(4),2,2,RedFormat)
 maps.copy(tile,array,{z:7})
 assert.deepEqual([calls.views.length,calls.groups,calls.copies.length],[5,3,0])
 maps.copy(tile,volume,{z:7})
 assert.deepEqual(calls.copies,[[256,1,4,4,4],[256,2,2,2,2],[256,3,1,1,1]])
 const {groups}=calls,views=calls.views.length
 maps.copy(tile,array,{z:7})
 assert.deepEqual([calls.views.length,calls.groups,calls.copies.length],[views,groups,3])
 const layer=[[7,1,undefined],[7,2,undefined],[7,3,undefined]]
 assert.deepEqual(calls.renders,[...layer,...layer])
})

test('mirrored address modes and nearest mip variants do not alias in the sampler cache',()=>{
 const {maps}=recorder()
 const modes=[1000,1001,1002],keys=new Set()
 for(const wrapS of modes)for(const wrapT of modes)for(const wrapR of modes){
  const t={wrapS,wrapT,wrapR,minFilter:1004}
  const point=maps.sampler(t,'rgba8unorm')
  assert.equal(point,maps.sampler(t,'rgba8unorm'))
  assert.equal(point.minFilter,'nearest')
  assert.equal(point.mipmapFilter,'nearest')
  const mixed=maps.sampler({...t,minFilter:1005},'rgba8unorm')
  assert.equal(mixed.minFilter,'nearest')
  assert.equal(mixed.mipmapFilter,'linear')
  keys.add(point);keys.add(mixed)
 }
 assert.equal(keys.size,54)
})

test('single-level targets share a view and retire illumination when resized',()=>{
 const {maps,calls}=recorder()
 const target=new RenderTarget(1,1,{depthBuffer:false}),t=target.texture
 const r=maps.record(t)
 assert.equal(r.view,r.first)
 assert.equal(calls.views.length,1)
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
