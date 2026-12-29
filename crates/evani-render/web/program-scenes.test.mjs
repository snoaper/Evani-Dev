import test from 'node:test'
import assert from 'node:assert/strict'
import {Programs} from './programs.mjs'
import {Streams} from './streams.mjs'
import {warmScene} from './warm-scene.mjs'
import {encodeLibrary,snapshot,prime} from './library.mjs'
import {encodeMaterialArchive,materialArchive} from './material-archive.mjs'

const worldPass={signature:'rgba16float/world/1',formats:['rgba16float'],depth:true,samples:1}
const otherPass={signature:'rgba16float/world/4',formats:['rgba16float'],depth:true,samples:4}
function material(tint){
 return {version:0,tint,name:'paint'+tint,side:0,depthFunc:3,depthWrite:true,depthTest:true,
  colorWrite:true,blending:0,uniforms:{scale:{value:tint}}}
}
function surface(){
 const properties=new WeakMap(),errors=[]
 const device={
  features:new Set(['float32-filterable']),
  limits:{maxVertexBuffers:8,maxInterStageShaderVariables:16,maxVertexAttributes:16,
   maxSamplersPerShaderStage:16,maxSampledTexturesPerShaderStage:16},
  createShaderModule:({code})=>({code}),createBindGroupLayout:()=>({}),createPipelineLayout:()=>({}),
  createRenderPipeline:()=>({}),createRenderPipelineAsync:async()=>({})
 }
 const renderer={device,streams:new Streams(device),clippingPlanes:[],info:{programs:[]},
  reportShader:(...messages)=>errors.push(messages),
  properties:{get(m){if(!properties.has(m))properties.set(m,{});return properties.get(m)}},
  options:{materialLayers:m=>({
   flags:{},mode:'custom',uniforms:m.uniforms,
   vs:'void main(){gl_Position=vec4(position,1.);}',
   fs:'uniform float scale;void main(){gl_FragColor=vec4(scale*'+m.tint+'.);}'
  })}}
 const programs=renderer.programs=new Programs(renderer,{material:code=>code})
 const geometry={attributes:{position:{itemSize:3,array:new Float32Array(9),count:3}}}
 const mesh={geometry,visible:false,matrixWorld:{determinant:()=>1}}
 const find=m=>programs.find(mesh,m,geometry,{})
 function draw(m,pass=worldPass,prewarm=false,solid=false){
  const card=find(m),layout=renderer.streams.describe(card,mesh,geometry)
  const record=programs.pipeline(card,m,mesh,layout,pass,false,prewarm,solid)
  return {card,layout,record}
 }
 return {renderer,device,programs,mesh,find,draw,errors}
}

test('scene budgets are opt-in and protect both transition participants',()=>{
 const {programs:p,find}=surface()
 find(material(1))
 assert.equal(p.trimScenes(0),0)
 assert.equal(p.beginScene(),1)
 find(material(2))
 assert.equal(p.trimScenes(0),0)
 p.beginScene()
 find(material(3))
 assert.equal(p.trimScenes(),0)
 assert.equal(p.cache.size,3)
 assert.equal(p.trimScenes(0),1)
 assert.equal(p.cache.size,2)
 assert.equal(p.trimScenes(1),0)
 p.beginScene()
 p.beginScene()
 assert.equal(p.cache.size,2)
 assert.throws(()=>p.trimScenes(-1),RangeError)
 assert.throws(()=>p.trimScenes(.5),RangeError)
 assert.equal(p.trimScenes(0),2)
 assert.equal(p.evictions,3)
})

test('oldest use wins across fast card hits and different materials sharing a link',()=>{
 const {programs:p,find}=surface()
 const a=material(1),b=material(2),c=material(3)
 p.beginScene()
 const first=find(a),second=find(b)
 find(c)
 assert.equal(find(a),first)
 const alias=find(material(2))
 assert.equal(alias.id,second.id)
 assert.notEqual(alias.uniforms,second.uniforms)
 p.beginScene();find(material(4))
 p.beginScene();find(material(5))
 const ids=()=>Array.from(p.cache.values(),v=>v.id)
 assert.equal(p.trimScenes(4),1)
 assert.deepEqual(ids(),[0,1,3,4])
 assert.equal(p.trimScenes(3),1)
 assert.deepEqual(ids(),[1,3,4])
 assert.equal(p.trimScenes(0),1)
 assert.deepEqual(ids(),[3,4])
})

test('eviction releases pipelines and cards while preserving shared modules and live stream identities',()=>{
 const {programs:p,renderer,mesh,draw}=surface()
 const list=renderer.info.programs,a=material(1),alias=material(1),b=material(2)
 p.beginScene()
 const old=draw(a),oldAlias=draw(alias)
 const depth=draw(a,otherPass,false,true)
 renderer.properties.get(a).currentProgram=old.record
 assert.equal(oldAlias.record,old.record)
 assert.equal(oldAlias.layout,old.layout)
 assert.notEqual(depth.record,old.record)
 p.beginScene()
 const next=draw(b),otherDepth=draw(b,otherPass,false,true)
 const empty=otherDepth.record.desc.fragment.module
 assert.equal(empty,depth.record.desc.fragment.module)
 assert.equal(next.card.vertex,old.card.vertex)
 assert.equal(p.modules.size,4)
 p.beginScene()
 assert.equal(p.trimScenes(1),1)
 assert.equal(p.modules.size,3)
 assert.equal(p.modules.get(next.card.vert),next.card.vertex)
 assert.equal(p.modules.get(empty.code),empty)
 assert.equal(p.modules.has(old.card.frag),false)
 assert.equal(list,renderer.info.programs)
 assert.deepEqual(list,[next.record,otherDepth.record])
 assert.equal(p.pipelines.size,2)
 assert.equal(old.record.pipeline,null)
 assert.equal(old.record.desc,null)
 assert.equal(old.card.residency.cards,null)
 assert.throws(()=>p.pipeline(old.card,a,mesh,old.layout,worldPass,false),/Retired/)
 const fresh=draw(a),freshAlias=draw(alias)
 assert.ok(fresh.card.id>next.card.id)
 assert.notEqual(fresh.layout,old.layout)
 assert.notEqual(fresh.record,old.record)
 assert.equal(fresh.record,freshAlias.record)
 assert.equal(renderer.properties.get(a).currentProgram,undefined)
 assert.equal(draw(b).record,next.record)
 p.beginScene();p.beginScene()
 assert.equal(p.trimScenes(0),2)
 assert.equal(list.length,0)
 assert.equal(p.modules.size,0)
 assert.equal(p.pipelines.size,0)
})

test('warming invisible alternatives keeps their existing program cards and pipelines resident',async()=>{
 const {programs:p,renderer,mesh,draw}=surface()
 const active=mesh.material=material(1),hidden=material(2)
 mesh.warmMaterials=[active,hidden]
 const world={updateMatrixWorld(){},traverse(fn){fn(mesh)}}
 p.beginScene()
 const a=draw(active),b=draw(hidden)
 draw(material(3))
 p.beginScene()
 assert.equal(await warmScene(renderer,world,{},{target:worldPass,shadow:false,slice:Infinity}),2)
 p.beginScene()
 assert.equal(p.trimScenes(0),1)
 assert.equal(draw(active).record,a.record)
 assert.equal(draw(hidden).record,b.record)
 assert.equal(p.evictions,1)
})

test('a late successful or failed compiler job cannot repopulate a retired pipeline',async()=>{
 for(const failure of [false,true]){
  const {programs:p,device,draw,errors,renderer}=surface()
  let finish
  device.createRenderPipelineAsync=()=>new Promise((resolve,reject)=>{
   finish=()=>failure?reject(Error('obsolete job')):resolve({})
  })
  const m=material(1)
  p.beginScene()
  const old=draw(m,worldPass,true)
  assert.equal(old.record.isReady(),false)
  p.beginScene();p.beginScene()
  assert.equal(p.trimScenes(0),1)
  const current=draw(m)
  finish()
  await old.record.pending
  assert.equal(old.record.isReady(),true)
  assert.equal(old.record.pipeline,null)
  assert.equal(old.record.failure,undefined)
  assert.deepEqual(errors,[])
  assert.deepEqual(renderer.info.programs,[current.record])
  assert.deepEqual([...p.pipelines.values()],[current.record])
  assert.equal(draw(m).record,current.record)
 }
})

test('sparse ids snapshot densely and a repeated library warmup protects hidden hits',async()=>{
 const {programs:p,draw}=surface()
 const a=material(1),b=material(2),c=material(3)
 p.beginScene();draw(a);draw(b);draw(c)
 p.beginScene();draw(a);draw(c)
 p.beginScene()
 assert.equal(p.trimScenes(2),1)
 const src=snapshot(p)
 assert.equal(src.entries.length,2)
 assert.deepEqual(src.pipelines.map(s=>s.id),[0,1])
 assert.deepEqual([...p.cache.values()].map(s=>s.id),[0,2])
 const book=encodeLibrary(src)
 const other=surface(),q=other.programs
 q.beginScene();other.draw(b)
 q.beginScene()
 assert.equal((await prime(q,book,'rgba8unorm')).prepared,2)
 q.beginScene()
 assert.equal((await prime(q,book,'rgba8unorm')).prepared,0)
 q.beginScene()
 assert.equal(q.trimScenes(0),1)
 assert.deepEqual(snapshot(q),src)
 assert.equal(other.draw(c).card.id,2)
 assert.equal(q.pipelines.size,2)
})

test('a sliced library resumes with a fresh link when an earlier batch was evicted',async()=>{
 const src=surface(),m=material(1)
 src.draw(m);src.draw(m,otherPass)
 const book=encodeLibrary(snapshot(src.programs))
 const {programs:p,renderer}=surface()
 let turn=0
 p.beginScene()
 const result=await prime(p,book,'rgba8unorm',{slice:Infinity,available(){
  if(++turn===2){
   p.beginScene();p.beginScene()
   assert.equal(p.trimScenes(0),1)
  }
  return true
 }})
 assert.equal(result.prepared,2)
 assert.equal(renderer.info.programs.length,1)
 assert.equal(renderer.info.programs[0].programID,1)
 assert.equal(snapshot(p).pipelines[0].id,0)
 assert.match(snapshot(p).pipelines[0].signature,/world\/4/)
})

test('archive hits remain cumulative after an evicted material is reactivated',()=>{
 const src=surface(),m=material(4)
 src.draw(m)
 const [entry]=snapshot(src.programs).entries
 const {programs:p,draw,renderer}=surface()
 renderer.options.materialArchive=key=>key===entry.key?entry:null
 p.beginScene()
 const old=draw(m)
 p.beginScene();p.beginScene()
 p.trimScenes(0)
 const next=draw(m)
 assert.notEqual(old.card.id,next.card.id)
 assert.equal(p.archiveHits,2)
 assert.equal(p.cache.size+p.evictions,2)
})

test('only actual scene eviction trims the decoder and shared stages stay warm',()=>{
 const a=material(1),b=material(2),src=surface()
 src.find(a);src.find(b)
 const {renderer,find,programs:p}=surface()
 const lookup=materialArchive(encodeMaterialArchive(snapshot(src.programs)))
 const trim=lookup.trimDecoded,dropped=[]
 lookup.trimDecoded=keep=>dropped.push(trim(keep))
 renderer.options.materialArchive=lookup
 p.beginScene()
 const first=find(a)
 p.beginScene()
 const next=find(b)
 assert.equal(first.vertex,next.vertex)
 assert.equal(p.trimScenes(0),0)
 assert.deepEqual(dropped,[])
 p.beginScene()
 assert.equal(p.trimScenes(1),1)
 assert.deepEqual(dropped,[1])
 assert.equal(find(b),next)
 const restored=find(a)
 assert.notEqual(restored.id,first.id)
 assert.equal(restored.vertex,next.vertex)
 assert.equal(restored.frag,first.frag)
 assert.equal(p.archiveHits,3)
})

test('decoder retirement preserves exact archive keys, reflection and independent lookups',()=>{
 const src=surface()
 src.find(material(1));src.find(material(2))
 const data=encodeMaterialArchive(snapshot(src.programs))
 let reads=0
 const table=new Proxy(data.table,{get(target,key){reads++;return target[key]}})
 const lookup=materialArchive({...data,table}),other=materialArchive(data)
 const keys=[lookup.keyAt(0),lookup.keyAt(1)]
 const [a,b]=keys.map(lookup)
 assert.deepEqual(other(keys[0]),a)
 const cached=reads
 assert.equal(lookup.keyAt(0),keys[0])
 assert.equal(reads,cached)
 assert.equal(lookup.trimDecoded(new Set([a.vert,a.frag])),1)
 assert.equal(lookup.keyAt(0),keys[0])
 assert.ok(reads>cached)
 assert.equal(lookup(keys[0]).pack,a.pack)
 assert.equal(lookup.trimDecoded(),2)
 assert.equal(lookup.trimDecoded(),0)
 assert.deepEqual(lookup(keys[1]),b)
 assert.deepEqual(lookup(keys[0]),a)
 assert.equal(lookup(keys[0]+'!'),undefined)
 assert.equal(other.trimDecoded(),2)
})
