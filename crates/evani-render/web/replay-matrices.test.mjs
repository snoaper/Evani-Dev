import test from 'node:test'
import assert from 'node:assert/strict'
import {Replay} from './replay.mjs'
import {Streams} from './streams.mjs'
import {Matrix4} from './math.mjs'
import {PerspectiveCamera} from './nodes.mjs'
import {Lights,lightBytes} from './view.mjs'

// Record both the bytes actually sent and the order in which the pass
// consumes them. No GPU or scene construction is needed.
function fixture(depthOnly){
 const writes=[],draws=[],texture={}
 const device={createBuffer:({size,label})=>({label,data:new Uint8Array(size)}),
  queue:{writeBuffer(buffer,offset,data,start,size){
   buffer.data.set(new Uint8Array(data,start,size),offset)
   if(buffer.label)writes.push([offset,size])
  }},
  createRenderBundleEncoder(){
   const cmd={}
   return {setPipeline(p){cmd.pipeline=p},setBindGroup(i,g,offsets){if(!i)cmd.at=offsets[0]},
    setVertexBuffer(i,b){cmd.buffer=b},draw(count,n,start,first){cmd.first=first},finish:()=>cmd}
  }}
 const m={depthWrite:true,depthTest:true,colorWrite:true}
 const streams=new Streams(device,()=>{}),r={device,streams,defaultDepth:m,options:{bundles:true,depthPrime:true},
  arena:{bind:()=>({})},programs:{textures:()=>texture},shadowMap:{enabled:false},info:{render:{calls:0,triangles:0}}}
 const replay=new Replay(r),o={matrixWorld:new Matrix4(),modelViewMatrix:new Matrix4(),gpuDepthPrime:!depthOnly}
 const v={eye:new PerspectiveCamera(),width:640,height:480,depthOnly,world:{isScene:true},lights:new Lights(),
  queue:{used:1,opaque:[{object:o}]},destination:{depth:true,formats:[],samples:1,signature:'test'},
  pass:{executeBundles(items){draws.push(...items)}}}
 const g={attributes:{position:{count:3}},drawRange:{start:0,count:3}}
 const prog={textures:[],pack:{bytes:128,fields:[{name:'modelViewMatrix',offset:0},{name:'projectionMatrix',offset:16}]}}
 const record=depthOnly?{pipeline:'shadow'}:{pipeline:'colour',prime:{pipeline:'prime'}}
 const layout={slots:[]}
 function draw(){
  assert(replay.draw(v,o,m,g,prog,layout,record,{start:0,count:3,instances:o.count??1},null,o.firstInstance))
 }
 function flush(submit=true){
  replay.flush(submit)
  streams.sequence++
 }
 function warm(){
  replay.begin(v)
  // Reserve earlier slots for draws that disappear on subsequent frames.
  for(let i=0;i<20;i++)v.replay.slot({},record,16384)
  draw()
  replay.end(v);flush()
  const at=draws[0].at
  writes.length=draws.length=0
  return at
 }
 return {v,o,m,g,layout,replay,draw,warm,flush,writes,draws}
}

test('a late depth hit uploads both live matrices and pins its original instance stream for the next eye',()=>{
 const {v,o,m,g,layout,replay,draw,warm,flush,writes,draws}=fixture(true)
 const matrix={count:6,array:new Float32Array(6*16),version:0,isInstancedBufferAttribute:true}
 Object.assign(o,{isInstancedMesh:true,instanceMatrix:matrix,firstInstance:2,count:3})
 layout.slots.push({stepMode:'instance',source:matrix,stride:64})
 const at=warm()
 replay.begin(v)
 const page=v.replay
 o.modelViewMatrix.makeTranslation(7,8,9)
 v.eye.projectionMatrix.makeScale(2,3,4)
 assert(replay.depth(v,o,g,m))
 replay.end(v)
 matrix.array[32]=23;matrix.version++
 v.eye=new PerspectiveCamera()
 replay.begin(v);draw();replay.end(v);flush()
 assert.deepEqual(writes,[[at,128],[draws[1].at,128]])
 const values=new Float32Array(page.buffer.data.buffer,at,32)
 assert.equal(values[12],7);assert.equal(values[21],3)
 assert.deepEqual(draws.map(d=>d.first),[2,2])
 assert.notEqual(draws[0].buffer,draws[1].buffer)
 assert.equal(new Float32Array(draws[0].buffer.data.buffer)[32],0)
 assert.equal(new Float32Array(draws[1].buffer.data.buffer)[32],23)
})

test('cancelled prime runs leave no stale uploads and repeated eyes keep separate sparse data',()=>{
 const {v,o,replay,draw,warm,flush,writes,draws}=fixture(false)
 const at=warm(),base=Math.ceil(lightBytes/256)*256
 replay.begin(v);draw();flush(false)
 assert.deepEqual(writes,[]);assert.deepEqual(draws,[])
 replay.begin(v)
 const main=v.replay
 o.modelViewMatrix.makeTranslation(11,0,0)
 draw();replay.end(v)
 replay.begin(v)
 const second=v.replay
 o.modelViewMatrix.makeTranslation(22,0,0)
 draw();replay.end(v);flush()
 assert.deepEqual(writes,[[0,base],[at,128],[0,base+128]])
 assert.deepEqual(draws.map(d=>[d.pipeline,d.at]),[['prime',at],['colour',at],['prime',base],['colour',base]])
 assert.equal(new Float32Array(main.buffer.data.buffer,at)[12],11)
 assert.equal(new Float32Array(second.buffer.data.buffer,base)[12],22)
})
