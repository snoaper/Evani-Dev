import test from 'node:test'
import assert from 'node:assert/strict'
import {Programs} from './programs.mjs'
import {Replay} from './replay.mjs'
import {Scene,PerspectiveCamera,Mesh} from './nodes.mjs'
import {Material,CustomBlending} from './surfaces.mjs'
import {Lights} from './view.mjs'
import {primeable} from './depth-prime.mjs'
import {warmScene} from './warm-scene.mjs'

const destination={formats:['rgba16float'],depth:true,samples:4,signature:'hdr4'}
const vert='struct Out { @builtin(position) v: vec4<f32> }',frag='@fragment fn main() -> @location(0) vec4<f32>{return vec4f(0);}'
const shader=()=>({id:1,label:'glass',vert,frag,vertex:{code:vert},fragment:{code:frag},outputCount:1,
 bindingCache:new WeakMap(),textures:[],sets:[],uniforms:{},pack:{fields:[{name:'modelMatrix',type:'mat4',offset:0,stride:16}],bytes:64}})
const layout={key:'layout',buffers:[],slots:[]}

function fixture(){
 const runs=[],uploads=[],built=[]
 const device={createBindGroupLayout:()=>({}),createBindGroup:()=>({}),createBuffer:()=>({}),
  queue:{writeBuffer:(buffer,offset,data,start,length)=>uploads.push(new Float32Array(data.slice(start,start+length)))},
  createShaderModule:desc=>desc,
  createRenderPipeline:desc=>({desc}),createRenderPipelineAsync:async desc=>({desc}),
  createRenderBundleEncoder(desc){
   const b={desc}
   built.push(b)
   return {setPipeline(p){b.color=p.desc.fragment.targets[0].writeMask?'c':'d'},
    setBindGroup(n,g,offsets){if(n===0)b.at=offsets[0]/4;else b.textures=g},
    setIndexBuffer(){},drawIndexed(...a){b.indexed=a},draw(...a){b.direct=a},finish:()=>b}
  }}
 const r={device,options:{bundles:true,depthPrime:true},info:{programs:[],render:{calls:0,triangles:0}},
  streams:{sequence:0,changed:()=>false,describe:()=>layout},arena:{bind:()=>({})},
  shadowMap:{enabled:false},properties:{get:()=>({})},clippingPlanes:[]}
 const programs=r.programs=new Programs(r,{}),p=shader()
 programs.find=()=>p
 const replay=new Replay(r),world=new Scene(),eye=new PerspectiveCamera()
 const v={eye,world,width:320,queue:{used:1,opaque:[]},lights:new Lights(),destination,
  pass:{executeBundles(items){runs.push(items.slice())}}}
 const m=new Material(),geometry={attributes:{position:{}},index:{array:new Uint16Array(9)}}
 function mesh(prime=true){
  const o=new Mesh(undefined,m)
  o.geometry=geometry;o.gpuDepthPrime=prime
  v.queue.opaque.push({object:o});world.add(o)
  return o
 }
 const pipe=(o,prime=true)=>programs.pipeline(p,m,o,layout,destination,false,false,false,prime)
 function draw(o,start,count=3){
  assert.ok(replay.draw(v,o,m,o.geometry,p,layout,pipe(o),{start,count,instances:1},null))
 }
 function end(submit=true){
  if(submit)replay.end(v)
  replay.flush(submit)
  r.streams.sequence++
 }
 return {r,p,m,v,replay,runs,built,uploads,mesh,pipe,draw,end}
}

test('solid depth uses one invariant vertex module and limits itself to safe opaque programs',()=>{
 const {p,m,mesh,pipe}=fixture(),o=mesh(),ordinary=mesh(false)
 const color=pipe(o),depth=color.prime.desc
 assert.equal(pipe(o),color)
 assert.equal(pipe(ordinary).prime,undefined)
 assert.equal(pipe(o,false),pipe(ordinary))
 assert.equal(depth.vertex.module,color.desc.vertex.module)
 assert.match(depth.vertex.module.code,/@invariant @builtin\(position\)/)
 assert.equal(depth.fragment.targets[0].writeMask,0)
 assert.equal(color.desc.fragment.targets[0].writeMask,15)
 assert.equal(depth.depthStencil.depthCompare,'less-equal')
 assert.equal(depth.depthStencil,color.desc.depthStencil)
 assert.equal(depth.multisample.count,4)
 assert.equal(p.vert,vert)
 assert.ok(primeable(o,m,p,destination))
 for(const flags of [{colorWrite:false},{depthFunc:2},{depthWrite:false},{depthTest:false},{polygonOffset:true},
   {alphaTest:.1},{alphaMap:{}},{transparent:true},{blending:CustomBlending},{alphaToCoverage:true},{stencilWrite:true}]){
  assert.equal(primeable(o,{...m,...flags},p,destination),false)
 }
 for(const key of ['isBatchedMesh','morphTargetInfluences','isInstancedMesh','gpuRegions','isSkinnedMesh']){
  assert.equal(primeable({...o,[key]:true},m,p,destination),false)
 }
 for(const line of ['discard;','@builtin(frag_depth)','@builtin( sample_mask )','textureStore(a)','atomicAdd(a)','var<storage, read_write> b']){
  assert.equal(primeable(o,m,{...shader(),frag:line},destination),false)
 }
 assert.equal(primeable(o,m,p,{...destination,depth:false}),false)
 assert.equal(primeable(o,m,p,{...destination,formats:['r8unorm','r8unorm']}),false)
 m.depthFunc=2
 assert.equal(pipe(o).prime,undefined)
 m.depthFunc=3
 assert.equal(pipe(o),color)
})

test('warmup prepares both optional pipelines including async errors while clipped views stay ordinary',async()=>{
 const {r,v,mesh}=fixture()
 mesh()
 assert.equal(await warmScene(r,v.world,v.eye,{target:destination,shadow:false}),2)
 assert.equal(r.info.programs.length,2)
 assert.ok(r.info.programs.every(p=>p.pipeline))
 r.clippingPlanes=[{}]
 assert.equal(await warmScene(r,v.world,v.eye,{target:destination,shadow:false}),1)
 assert.equal(r.info.programs.length,3)
 const bad=fixture();bad.mesh()
 const run=bad.r.device.createRenderPipelineAsync
 bad.r.device.createRenderPipelineAsync=desc=>desc.fragment.targets[0].writeMask?run(desc):Promise.reject(Error('prime failed'))
 await assert.rejects(warmScene(bad.r,bad.v.world,bad.v.eye,{target:destination,shadow:false}),/prime failed/)
})

const labels=row=>row.map(b=>b.color+(b.indexed??b.direct)[2])
test('runs stop at other draws, layers and explicit sends, sharing dynamic uniform addresses on replay',()=>{
 const {r,v,replay,runs,built,uploads,mesh,draw,end}=fixture()
 const a=mesh(),b=mesh(),c=mesh(false),d=mesh(),e=mesh(),f=mesh()
 e.geometry={attributes:{}}
 function frame(){
  replay.begin(v);draw(a,0);draw(b,3);draw(c,6);draw(d,9);v.replay.finishPrime();draw(e,12)
  v.replay.send(v);draw(f,15);end()
 }
 frame();a.matrixWorld.makeTranslation(7,8,9);frame()
 assert.deepEqual(labels(runs[0]),['d0','d3','c0','c3','c6','d9','c9','d12','c12'])
 assert.deepEqual(labels(runs[1]),['d15','c15'])
 assert.equal(runs[0][0].at,runs[0][2].at)
 assert.equal(runs[0][0].textures,runs[0][2].textures)
 assert.equal(runs[0][0],runs[2][0])
 assert.equal(uploads[1][runs[2][2].at+12],7)
 assert.deepEqual(runs[0][7].direct,[3,1,12,0])
 assert.deepEqual(runs[0][0].indexed,[3,1,0,0,0])
 assert.equal(built.length,11)
 assert.equal(replay.primed,10)
 assert.equal(r.info.render.calls,22)
 assert.equal(r.info.render.triangles,22)
 replay.begin(v);draw(a,30,6);end()
 assert.deepEqual(labels(runs[4]),['d30','c30'])
 assert.deepEqual(runs[4][0].indexed,[6,1,30,0,0])
 assert.notEqual(runs[4][0],runs[0][0])
})

test('a late primed view owns a second page and abort releases both pending lists',()=>{
 const {v,replay,runs,uploads,mesh,draw,end}=fixture()
 const o=mesh()
 replay.begin(v);const page=v.replay;draw(o,0);replay.end(v)
 o.matrixWorld.makeTranslation(4,5,6)
 replay.begin(v);assert.notEqual(page,v.replay);draw(o,3);replay.end(v)
 replay.begin(v);assert.equal(v.replay,null);end()
 assert.equal(uploads.length,2)
 assert.equal(uploads[0][runs[0][0].at+12],0)
 assert.equal(uploads[1][runs[1][0].at+12],4)
 replay.begin(v);draw(o,6);end(false)
 assert.equal(page.held,0);assert.equal(page.pending,0)
 assert.ok(page.bundles.every(x=>x===null)&&page.colors.every(x=>x===null))
 replay.begin(v);draw(o,9);end()
 assert.deepEqual(labels(runs[2]),['d9','c9'])
})
