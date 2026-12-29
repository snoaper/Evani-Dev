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

test('depth replays refresh both matrices and invalidate changed buffers before normal submission',async()=>{
 const {Mesh,PerspectiveCamera}=await import('./nodes.mjs')
 const {BoxGeometry}=await import('./primitives.mjs')
 const {MeshDepthMaterial}=await import('./surfaces.mjs')
 const g=new BoxGeometry(),o=new Mesh(g),m=new MeshDepthMaterial()
 const p={textures:[],pack:{bytes:128,fields:[{name:'modelViewMatrix',offset:0},{name:'projectionMatrix',offset:16}]}}
 let serial=0,dirty=false
 const tex={},record={pipeline:{}},stats={calls:0,triangles:0}
 const r={options:{bundles:true},defaultDepth:m,streams:{sequence:0,changed(){
  const result=dirty
  dirty=false
  return result
 }},arena:{bind:()=>({})},programs:{textures:()=>tex},info:{render:stats},
 device:{queue:{writeBuffer(){}},createBuffer:()=>({}),createRenderBundleEncoder(){
  return {setPipeline(){},setBindGroup(){},setIndexBuffer(){},drawIndexed(){},finish:()=>++serial}
 }}}
 const v={eye:new PerspectiveCamera(),width:320,depthOnly:true,destination:{depth:true,formats:[],samples:1,signature:'sun'},
  pass:{executeBundles(items){assert.deepEqual(items,[serial])}}}
 const cache=new Replay(r),layout={slots:[]},range={start:0,count:g.index.count,instances:1}
 const draw=()=>cache.draw(v,o,m,g,p,layout,record,range,null)
 function end(){cache.end(v);cache.flush(true);r.streams.sequence++}
 cache.begin(v);assert(draw());end()
 cache.begin(v)
 o.modelViewMatrix.makeTranslation(7,11,13)
 v.eye.projectionMatrix.makeScale(2,3,4)
 assert(cache.depth(v,o,g,m))
 const item=v.replay.slots.get(o)[0],k=item.address/4
 assert.equal(v.replay.floats[k+13],11)
 assert.equal(v.replay.floats[k+21],3)
 end()
 cache.begin(v)
 const other=new MeshDepthMaterial()
 assert(!cache.depth(v,o,g,other))
 record.retired=true;assert(!cache.depth(v,o,g,m));record.retired=false
 m.alphaTest=.2;assert(!cache.depth(v,o,g,m));m.alphaTest=0
 g.drawRange.count=12;assert(!cache.depth(v,o,g,m));g.drawRange.count=Infinity
 dirty=true
 assert(!cache.depth(v,o,g,m))
 assert(draw())
 end()
 assert.equal(serial,2)
 assert.equal(cache.depthHits,1)
 assert.equal(stats.calls,3)
})
