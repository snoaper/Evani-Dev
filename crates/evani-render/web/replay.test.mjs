import test from 'node:test'
import assert from 'node:assert/strict'
import {Replay} from './replay.mjs'
import {Matrix4} from './math.mjs'

test('command replay updates dynamic matrices and preserves texture, stream and draw-range changes',()=>{
 let entries=[],writes=[],bundles=0,texture={},changes=false
 const r={
  options:{bundles:true},streams:{sequence:0,changed:()=>changes},
  arena:{bind:()=>({})},programs:{textures:()=>texture},
  device:{queue:{writeBuffer:(b,o,a)=>writes.push(new Float32Array(a).slice(0,1232))},
   createBuffer:()=>({}),createRenderBundleEncoder(){
    let n=0
    return {setPipeline(){},setBindGroup(){},setVertexBuffer(){},draw(count){n=count},
     finish:()=>({id:++bundles,n})}
   }},
  info:{render:{calls:0,triangles:0}}
 }
 const cache=new Replay(r),cam={},view={eye:cam,width:1024,depthOnly:true,destination:{depth:true,formats:[],samples:1},pass:{executeBundles(items){entries.push(...items)}}}
 const o={matrixWorld:new Matrix4()},p={pack:{fields:[{name:'modelMatrix',offset:0}],bytes:64}},layout={slots:[]},record={pipeline:{}}
 function frame(count){
  cache.begin(view)
  assert.ok(cache.draw(view,o,{}, {},p,layout,record,{start:0,count,instances:1}))
  cache.end(view);cache.flush(true)
  r.streams.sequence++
 }
 frame(9)
 o.matrixWorld.setPosition(7,8,9)
 frame(9)
 assert.equal(entries[0],entries[1])
 assert.equal(writes[1][1152+12],7)
 frame(12);texture={};frame(12);changes=true;frame(12)
 assert.deepEqual(entries.map(c=>c.id),[1,1,2,3,4])
 assert.equal(cache.hits,1);assert.equal(cache.built,4)
 assert.equal(r.info.render.triangles,18)
 // Same eye repeated in a frame must use the direct stream for the second
 // pass so the first pass does not pick up its matrix values.
 cache.begin(view);assert.ok(view.replay);cache.end(view)
 cache.begin(view);assert(!view.replay)
})
