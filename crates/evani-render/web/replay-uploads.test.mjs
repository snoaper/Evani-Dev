import test from 'node:test'
import assert from 'node:assert/strict'
import {Replay} from './replay.mjs'
import {Matrix4} from './math.mjs'
import {PerspectiveCamera} from './nodes.mjs'
import {Lights,lightBytes} from './view.mjs'

test('replay uploads sparse live slots in address order without reordering draws',()=>{
 const writes=[],draws=[],texture={},record={pipeline:{}},layout={slots:[]}
 const r={options:{bundles:true},streams:{sequence:0,changed:()=>false},
  arena:{bind:()=>({})},programs:{textures:()=>texture},shadowMap:{enabled:false},info:{render:{calls:0,triangles:0}},
  device:{createBuffer:({size})=>new Uint8Array(size),
   queue:{writeBuffer(buffer,offset,data,start,size){
    assert.equal(start,offset)
    buffer.set(new Uint8Array(data,start,size),offset)
    writes.push([offset,size])
   }},
   createRenderBundleEncoder(){
    let address
    return {setPipeline(){},setBindGroup(i,g,offsets){if(!i)address=offsets[0]},draw(){},finish:()=>address}
   }}}
 const replay=new Replay(r),eye=new PerspectiveCamera()
 const view={eye,width:640,height:480,depthOnly:true,destination:{depth:true,formats:[],samples:1},
  world:{isScene:true},queue:{used:100},lights:new Lights(),pass:{executeBundles(items){draws.push(...items)}}}
 const nodes=Array.from({length:100},(_,i)=>({matrixWorld:new Matrix4().makeTranslation(i,0,0)}))
 const size=16384,p={pack:{fields:[{name:'modelMatrix',offset:0}],bytes:size}}
 const frame=(visible,submit=true)=>{
  writes.length=draws.length=0
  replay.begin(view)
  for(const i of visible)assert.ok(replay.draw(view,nodes[i],{},{},p,layout,record,{start:0,count:3,instances:1}))
  replay.end(view);replay.flush(submit);r.streams.sequence++
 }
 const base=Math.ceil(lightBytes/256)*256,late=base+96*size
 frame(nodes.keys())
 assert.deepEqual(writes,[[base,nodes.length*size]])
 const gpu=new Float32Array(replay.cameras.get(eye).buffer.buffer)
 nodes[96].matrixWorld.makeTranslation(77,1,1)
 frame([96,0],false)
 assert.deepEqual(writes,[])
 assert.equal(gpu[late/4+12],96)
 frame([96,0])
 assert.deepEqual(draws,[late,base])
 assert.deepEqual(writes,[[base,size],[late,size]])
 assert.equal(gpu[late/4+12],77)
 // A draw crossing the first region boundary still sends every byte.
 frame([15])
 assert.deepEqual(writes,[[base+15*size,size]])
 view.depthOnly=false
 frame([96])
 assert.deepEqual(writes,[[0,base],[late,size]])
 frame([])
 assert.deepEqual(writes,[[0,base]])
 // A cancelled color pass must not cause a stale light upload on a depth pass.
 frame([96],false)
 view.depthOnly=true
 frame([96])
 assert.deepEqual(writes,[[late,size]])
 assert.equal(replay.built,nodes.length)
})
