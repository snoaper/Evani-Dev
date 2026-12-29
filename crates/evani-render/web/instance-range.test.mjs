import test from 'node:test'
import assert from 'node:assert/strict'
import {Surface} from './device.mjs'
import {InstancedMesh,PerspectiveCamera,Scene} from './nodes.mjs'
import {BoxGeometry} from './primitives.mjs'
import {InstancedBufferAttribute} from './buffers.mjs'
import {MeshDepthMaterial} from './surfaces.mjs'
import {Lights} from './view.mjs'
import {Replay} from './replay.mjs'
import {Streams} from './streams.mjs'
import {compilePair} from './compile.mjs'

// Use the real stream layouts, replay pages and submission code. Only the
// GPU device and the already-warmed program are replaced with recorders.
function fixture({indexed=true,bundles=false,depth=false,extra=false,limit=8}={}){
 const log=[],uploads=[],m=new MeshDepthMaterial(),g=new BoxGeometry(),o=new InstancedMesh(g,m,9)
 if(!indexed)g.setIndex(null)
 g.setDrawRange(3,12)
 o.count=3
 const shader={id:1,textures:[],attributes:[
  {name:'position',type:'vec3',location:0,size:3},
  {name:'instanceMatrix',type:'mat4',location:1,size:16}
 ],pack:{bytes:128,fields:[{name:'modelViewMatrix',offset:0},{name:'projectionMatrix',offset:16}]}}
 if(extra){
  g.setAttribute('coat',new InstancedBufferAttribute(new Float32Array(4),1,false,2))
  shader.attributes.push({name:'coat',type:'float',location:5,size:1})
 }
 const record={pipeline:{}},texture={},page={at:0,floats:new Float32Array(32)}
 function encoder(out){return {
  setPipeline(){},setBindGroup(){},setIndexBuffer(){},setVertexBuffer(){},
  drawIndexed(...args){out.push(args)},draw(...args){out.push(args)},
  drawIndexedIndirect(){out.push('indirect')},finish:()=>out
 }}
 const device={limits:{maxVertexBuffers:limit},queue:{writeBuffer:b=>uploads.push(b)},
  createBuffer:spec=>spec,createRenderBundleEncoder:()=>encoder([])}
 const v={depthOnly:depth,eye:new PerspectiveCamera(),world:{isScene:true},queue:{used:50},lights:new Lights(),
  width:512,streams:[],destination:{formats:[],depth:true,samples:1,signature:'test'},
  pass:{...encoder(log),executeBundles(list){for(const bundle of list)log.push(...bundle)}}}
 const r=Object.assign(Object.create(Surface.prototype),{
  device,options:{bundles},defaultDepth:m,streams:new Streams(device,()=>{}),
  current:v,info:{render:{calls:0,triangles:0}},shadowMap:{enabled:false},dynamicOffsets:new Uint32Array(2),
  programs:{find:()=>shader,pipeline:()=>record,textures:()=>texture},arena:{allocate:()=>page,bind:()=>({})}
 })
 r.replay=new Replay(r)
 function frame(first){
  o.firstInstance=first
  r.replay.begin(v)
  try{r.renderBufferDirect(v.eye,v.world,g,m,o,null)}
  finally{r.replay.end(v);r.replay.flush(true);r.streams.sequence++}
 }
 return {o,r,v,frame,log,uploads}
}

for(const indexed of [true,false])for(const mode of ['direct','colour','depth']){
 test(`${mode} ${indexed?'indexed':'plain'} draws preserve IDs when the first row changes but the count stays fixed`,()=>{
  const {o,r,frame,log,uploads}=fixture({indexed,bundles:mode!=='direct',depth:mode==='depth'})
  const input=o.instanceMatrix.array.slice(),starts=[0,2,2,6,6,undefined]
  for(const first of starts)frame(first)
  assert.deepEqual(log,starts.map(k=>indexed?[12,3,3,0,k??0]:[12,3,3,k??0]))
  assert.deepEqual(r.info.render,{calls:6,triangles:72})
  if(mode!=='direct')assert.equal(r.replay.built,4)
  assert.equal(r.replay.depthHits,mode==='depth'?2:0)
  assert.deepEqual(o.instanceMatrix.array,input)
  assert.equal(uploads.filter(b=>b.size===input.byteLength).length,1)
  o.count=0;frame(4)
  assert.equal(log.length,6)
 })
}

test('a late range bypasses preselected compact streams and keeps its absolute start',()=>{
 const {o,r,v,frame,log}=fixture()
 o.gpuInstances=true
 v.instances=new Map([[o,{}]])
 r.instances={matches(){assert.fail('stale GPU selection consulted')}}
 frame(3)
 assert.deepEqual(log,[[12,3,3,0,3]])
})

test('anchored shaders use the absolute GPU instance index without an offset uniform',()=>{
 let vertex
 compilePair({material:(source,vs)=>{if(vs)vertex=source;return source}},{
  mode:'custom',flags:{},
  vs:'void main(){gl_Position=vec4(position,float(gl_InstanceID));}',
  fs:'void main(){gl_FragColor=vec4(1.);}'
 },{instanced:true})
 assert.match(vertex,/float\(int\(gl_InstanceIndex\)\)/)
 assert.doesNotMatch(vertex,/firstInstance/)
})

test('invalid starts, matrix capacity and shorter expanded or packed streams fail before submission',()=>{
 const {o,frame,log}=fixture()
 for(const first of [-1,.5,Infinity,NaN,7])assert.throws(()=>frame(first),RangeError)
 o.count=10
 assert.throws(()=>frame(0),RangeError)
 assert.deepEqual(log,[])
 for(const limit of [8,2]){
  const f=fixture({extra:true,limit})
  f.frame(5)
  assert.throws(()=>f.frame(6),/exceeds vertex stream/)
  assert.equal(f.log.length,1)
 }
})

test('a depth hit rechecks capacity before replaying a fixed instance range',()=>{
 const {o,r,frame,log}=fixture({bundles:true,depth:true})
 frame(6);frame(6)
 assert.equal(r.replay.depthHits,1)
 const m=o.instanceMatrix
 m.array=m.array.slice(0,8*16)
 m.needsUpdate=true
 assert.throws(()=>frame(6),RangeError)
 assert.equal(log.length,2)
})

test('a failed material hook or caster submission restores the authored range before retry',()=>{
 class Recorder extends Surface{
  resetDevice(){
   this.arena={begin(){},allocate:()=>({floats:new Float32Array(4096),at:0})}
   this.streams={sequence:0}
   this.replay=new Replay(this)
  }
  screen(){return {screen:true,w:8,h:8,colors:[]}}
  commands(){return {beginRenderPass:()=>({end(){}})}}
  renderBufferDirect(){throw Error('caster interrupted')}
 }
 const r=new Recorder({options:{transfer:false},surfaces:new Set()},{canvas:{getContext:()=>({})}})
 const world=new Scene(),eye=new PerspectiveCamera(),m=new MeshDepthMaterial()
 const g=new BoxGeometry(),o=new InstancedMesh(g,m,9)
 o.frustumCulled=false;world.add(o)
 o.onBeforeRender=o.onBeforeShadow=()=>{o.firstInstance=3;o.count=2}
 o.onAfterRender=o.onAfterShadow=()=>{o.firstInstance=0;o.count=9}
 m.onBeforeRender=()=>{throw Error('material interrupted')}
 assert.throws(()=>r.render(world,eye),/material interrupted/)
 assert.deepEqual([o.firstInstance,o.count],[0,9])
 assert.throws(()=>r.caster(o,eye,eye,g,m,null),/caster interrupted/)
 assert.deepEqual([o.firstInstance,o.count],[0,9])
})
