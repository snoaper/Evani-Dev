import test from 'node:test'
import assert from 'node:assert/strict'
import {Mesh,PerspectiveCamera,Scene} from './nodes.mjs'
import {BoxGeometry} from './primitives.mjs'
import {MeshStandardMaterial} from './surfaces.mjs'
import {LightTiles} from './tile-lights.mjs'
import {Lights,lightBytes,writeLights} from './view.mjs'
import {Programs} from './programs.mjs'
import {encodeLibrary,prime,snapshot} from './library.mjs'

test('row and column masks fit the device limit and dispatch the longest axis',()=>{
 const maximum=16384
 let groups=0,dispatch,offset
 const device={
  limits:{maxTextureDimension2D:maximum},
  createBuffer:desc=>desc,
  createBindGroupLayout:desc=>desc,
  createComputePipeline:desc=>desc,
  createPipelineLayout:desc=>desc,
  createShaderModule:desc=>desc,
  createBindGroup:desc=>{groups++;return desc}
 }
 const encoder={beginComputePass:()=>({
  setPipeline(){},
  setBindGroup(index,group,offsets){offset=offsets[0]},
  dispatchWorkgroups(x,y=1,z=1){dispatch=[x,y,z]},
  end(){}
 })}
 const tiles=new LightTiles(device)
 assert.equal(tiles.buffer.size,8*(2*maximum/16+256))
 const eye=new PerspectiveCamera(),world=new Scene(),lights=new Lights(),lightPage={buffer:{}}
 const first=64,header=new Float32Array(lightBytes/4+first)
 // The dimensions vec4 precedes the final optional projection matrix.
 const dimensions=header.length-20
 for(const [width,height,depthBins,n] of [[9,1,true,4],[797,445,false,1],[1025,17,false,2],[9,4097,true,5],[16384,16384,true,16]]){
  const view={width,height,tiled:true,depthBins,lightPage,lightOffset:first*4}
  writeLights(header,first,lights,eye,world,false,view)
  const columns=Math.ceil(width/16),rows=Math.ceil(height/16)
  assert.deepEqual([...header.slice(dimensions,dimensions+4)],[width,height,columns,depthBins?columns+rows+1:1])
  tiles.encode(encoder,view)
  assert.deepEqual(dispatch,[n,1,1])
  assert.equal(offset,first*4)
  writeLights(header,first,lights,eye,world,false,{...view,tiled:false})
  assert.equal(header[dimensions+3],0)
 }
 assert.equal(groups,1)
})

test('old tiled shader books miss the material cache while current books restore it',async()=>{
 const device={
  features:new Set(['float32-filterable']),
  limits:{maxVertexBuffers:8,maxInterStageShaderVariables:16,maxVertexAttributes:16,
   maxSamplersPerShaderStage:16,maxSampledTexturesPerShaderStage:16},
  createBindGroupLayout:x=>x,createPipelineLayout:x=>x,createShaderModule:x=>x,createRenderPipelineAsync:async x=>x
 }
 const make=()=>new Programs({device,info:{programs:[]},options:{tiled:true},properties:{get:()=>({})}},{material:src=>src})
 const o=new Mesh(new BoxGeometry(),new MeshStandardMaterial()),view={screen:true,world:new Scene()}
 const find=p=>p.find(o,o.material,o.geometry,view)
 const fresh=make()
 const live=find(fresh)
 const book=snapshot(fresh)
 book.pipelines.push({id:0,signature:'rgba8unorm/screen/1',extra:':opaque',targets:[{format:'rgba8unorm'}],buffers:[]})
 const restored=make()
 await prime(restored,encodeLibrary(book),'rgba8unorm')
 assert.equal(find(restored).id,0)
 assert.equal(restored.cache.size,1)
 const entry=book.entries[0]
 entry.key=entry.key.replace(/evTileBits=evMask\[.*?;/,'evTileBits=evMask[evTile.x+evTile.y*uint(evDimensions.z)];')
 entry.frag='outdated lighting'
 const old=make()
 await prime(old,encodeLibrary(book),'rgba8unorm')
 const repaired=find(old)
 assert.equal(repaired.frag,live.frag)
 assert.notEqual(repaired.id,0)
 assert.equal(old.cache.size,2)
})
