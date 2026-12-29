import test from 'node:test'
import assert from 'node:assert/strict'
import {depthBatches} from './depth-batches.mjs'
import {Replay} from './replay.mjs'
import {Streams} from './streams.mjs'
import {Matrix4} from './math.mjs'
import {BoxGeometry} from './primitives.mjs'
import {PerspectiveCamera} from './nodes.mjs'
import {Lights} from './view.mjs'
import {UniformArena,drawBytes} from './programs.mjs'

function setup(){
 const writes=[],draws=[],retired=[],group={}
 const device={limits:{maxVertexBuffers:8},queue:{
  writeBuffer(buffer,offset,data,start=0,size){
   if(buffer.label)return
   const bytes=ArrayBuffer.isView(data)?new Uint8Array(data.buffer,data.byteOffset,data.byteLength):
    new Uint8Array(data,start,size)
   buffer.data.set(bytes,offset)
   writes.push({buffer,offset,size:bytes.byteLength})
  }
 },createBuffer({size,label}){return {data:new Uint8Array(size),label,destroy(){this.dead=true}}},
 createRenderBundleEncoder(){
  const cmds=[],buffers=[],groups=[]
  return {setPipeline(){},setBindGroup(i,g,offsets){groups[i]={g,offsets}},setIndexBuffer(){},
   setVertexBuffer(i,b){buffers[i]=b},
   drawIndexed(...call){cmds.push(call)},finish(){return {cmds,buffers,groups}}}
 }}
 const streams=new Streams(device,b=>retired.push(b))
 device.createBindGroup=desc=>desc
 const r={options:{bundles:true},shadowMap:{enabled:false},streams,arena:new UniformArena(device,{}),programs:{textures:()=>group},device,info:{render:{calls:0,triangles:0}}}
 const g=new BoxGeometry(),n=48,idx=new Uint32Array(n)
 const image=size=>({version:0,image:{data:Float32Array.from({length:64*size},(_,i)=>i)}})
 const o={isBatchedMesh:true,gpuDepthInstances:true,geometry:g,matrixWorld:new Matrix4(),
  _multiDrawStarts:new Uint32Array(n),_multiDrawCounts:new Uint32Array(n),_multiDrawCount:n,
  _matricesTexture:image(16),_colorsTexture:image(4),_indirectTexture:{image:{data:idx}}}
 for(let i=0;i<n;i++){
  idx[i]=(i*7)%n
  o._multiDrawStarts[i]=12*(i%3)
  o._multiDrawCounts[i]=6
 }
 const prog={id:1,attributes:[{name:'position',type:'vec3',location:0},
  {name:'batchingMatrix',type:'mat4',location:1},{name:'batchingColor',type:'vec4',location:5}],
  pack:{fields:[{name:'modelMatrix',offset:0}],bytes:64}}
 const layout=streams.describe(prog,o,g),replay=new Replay(r),record={pipeline:{}}
 const cam=new PerspectiveCamera()
 function frame(depth=true,eye=cam){
  const v={eye,width:640,depthOnly:depth,destination:{depth:true,formats:[],samples:1},world:{isScene:true},
   lights:new Lights(),queue:{used:50},
   pass:{executeBundles(items){draws.push(...items)}}}
  replay.begin(v)
  assert(v.replay)
  assert(replay.draw(v,o,{},g,prog,layout,record,{start:0,count:36,instances:1},null))
  replay.end(v);replay.flush(true)
  streams.sequence++
  return draws.at(-1)
 }
 return {streams,g,o,idx,layout,writes,draws,replay,r,retired,frame,cam}
}

test('multi-command bundles keep a fixed uniform address across draws and list changes',()=>{
 const {o,frame,cam,r,replay}=setup()
 const first=frame(),page=replay.cameras.get(cam),slot=page.slots.get(o)[0]
 const fixed=first.groups[0]
 assert.deepEqual(fixed.offsets,[0,0])
 assert(slot.address>0)
 assert.deepEqual(fixed.g.entries[0].resource,{buffer:page.buffer,offset:slot.address,size:drawBytes})
 assert.equal(page.group.entries[0].resource.offset,0)
 assert.equal(r.arena.bind(page,page),page.group)
 o._multiDrawStarts[0]=12
 const next=frame()
 assert.notEqual(next,first)
 assert.equal(next.groups[0].g,fixed.g)
 assert.equal(frame(false).groups[0].g,fixed.g)
})

test('repeated shadow geometry shares one draw per range with the original transforms and tints',()=>{
 const {o,idx,r,frame,writes,replay,retired,g}=setup()
 const first=frame(),matrix=new Float32Array(first.buffers[1].data.buffer),color=new Float32Array(first.buffers[2].data.buffer)
 assert.deepEqual(first.cmds,[[6,16,0,0,0],[6,16,6,0,16],[6,16,12,0,32]])
 for(let i=0;i<48;i++){
  const id=idx[i],k=(i%3)*16+Math.floor(i/3)
  assert.equal(id,(i*7)%48)
  assert.equal(matrix[k*16+12],id*16+12)
  assert.equal(color[k*4+2],id*4+2)
 }
 assert.deepEqual(r.info.render,{calls:3,triangles:96})
 const n=writes.length
 assert.equal(frame(),first)
 assert.equal(writes.length,n)
 idx[0]=56
 assert.equal(frame(),first)
 assert.equal(matrix[12],56*16+12)
 assert.equal(color[2],56*4+2)
 o._matricesTexture.image.data[56*16+12]=999
 o._matricesTexture.version++
 assert.equal(frame(),first)
 assert.equal(matrix[12],999)
 assert.equal(replay.batchHits,3)
 o._multiDrawStarts[0]=12
 const next=frame()
 assert.notEqual(next,first)
 assert.deepEqual(next.cmds,[[6,15,0,0,0],[6,17,6,0,15],[6,16,12,0,32]])
 const other=frame(true,{})
 assert.notEqual(next.buffers[1],other.buffers[1])
 g.dispose()
 for(const b of [first.buffers[1],first.buffers[2],other.buffers[1],other.buffers[2]])assert(retired.includes(b))
})

test('colour order, unsupported ranges and opt-outs retain ordinary batch commands',()=>{
 const {o,r,frame,layout,streams,g,idx}=setup()
 const depth=frame()
 const ordinary=frame(false)
 assert.equal(ordinary.cmds.length,48)
 for(let i=0;i<48;i++)assert.equal(ordinary.cmds[i][4],idx[i])
 assert.deepEqual(frame().cmds,depth.cmds)
 r.options.depthInstances=false
 assert.equal(frame().cmds.length,48)
 r.options.depthInstances=true
 o._multiDrawCounts[0]=3
 assert.equal(frame().cmds.length,48)
 o._multiDrawCounts[0]=6
 assert.equal(frame().cmds.length,3)
 o.gpuDepthInstances=false
 assert.equal(frame().cmds.length,48)
 const item={batch:{length:48}}
 assert.equal(depthBatches(streams,item,o,g,{...layout,packedInstances:true}),null)
 const attr=layout.slots[2],slots=[...layout.slots,{...attr,source:{array:new Float32Array(48)}}]
 assert.equal(depthBatches(streams,item,o,g,{...layout,slots}),null)
})
