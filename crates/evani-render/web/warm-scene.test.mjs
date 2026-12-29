import test from 'node:test'
import assert from 'node:assert/strict'
import {activatePipelines} from './activate-pipelines.mjs'
import {viewTarget,prepareDraw,warmScene,sceneLights,batchWarmup} from './warm-scene.mjs'
import {FrontSide,DoubleSide,BackSide,MeshStandardMaterial} from './surfaces.mjs'
import {Scene,Camera,Group,DirectionalLight,HemisphereLight,PointLight,InstancedMesh} from './nodes.mjs'
import {batchMinimum} from './auto-batch.mjs'
import {BoxGeometry} from './primitives.mjs'
import {Programs} from './programs.mjs'

function gpu(){
 const trace=[],resources=[],groups=[],passes=[]
 function resource(options){
  const r={options,destroyed:false,createView:()=>options.format,destroy(){this.destroyed=true}}
  resources.push(r)
  return r
 }
 const encoder={
  beginRenderPass(desc){
   passes.push(desc)
   return {
    setPipeline:p=>trace.push(p.id),setVertexBuffer(){},setBindGroup(){},
    draw:n=>assert.equal(n,3),end:()=>trace.push('end')
   }
  },
  finish:()=>42
 }
 const r={
  arena:{bind:()=>({})},
  programs:{emptyMapGroup:p=>{groups.push(p.layout);return {}}},
  device:{limits:{},queue:{submit:ids=>trace.push(ids)},createBuffer:resource,createTexture:resource,createCommandEncoder:()=>encoder},
 }
 return {r,passes,groups,trace,resources}
}
function record(id,layout,formats=['rgba16float'],samples=4){
 return {pipeline:{id},layout,textures:[],desc:{
  vertex:{buffers:[{},null,{}]},multisample:{count:samples},
  fragment:{targets:formats.map(format=>({format}))},depthStencil:{format:'depth32float'}
 }}
}
test('first-use draws share compatible targets, including depth-only, without touching the live view',()=>{
 const {r,passes,groups,trace,resources}=gpu()
 const items=[record(1,1),record(2,1),record(3,2,[],1),record(4,3,['rgba8unorm','rg16float'],1),{pending:true}]
 r.programs.pipelines=new Map(items.map((e,i)=>[i,e]))
 assert.equal(activatePipelines(r),4)
 assert.deepEqual(trace,[1,2,'end',3,'end',4,'end',[42]])
 assert.deepEqual(groups,[1,2,3])
 assert.deepEqual(passes.map(p=>p.colorAttachments.map(c=>c.view)),[['rgba16float'],[],['rgba8unorm','rg16float']])
 for(const p of passes)assert.equal(p.depthStencilAttachment.depthStoreOp,'discard')
 assert.equal(resources.length,7)
 assert.ok(resources.every(r=>r.destroyed))
 assert.equal(activatePipelines(r),0)
 assert.equal(resources.length,7)
 items[1].pipeline={id:5}
 assert.equal(activatePipelines(r),1)
 assert.deepEqual(trace.slice(-3),[5,'end',[42]])
})
test('warmup submission failures release allocations and leave every pipeline eligible for retry',()=>{
 const {r,resources}=gpu()
 const p=record(1,1)
 r.device.queue.submit=()=>{throw Error('interrupted')}
 assert.throws(()=>activatePipelines(r,[p]),/interrupted/)
 assert.equal(p.activated,undefined)
 assert.ok(resources.every(r=>r.destroyed))
})
function scene(){
 const g={attributes:{position:{}}},eye={}
 const m={side:DoubleSide,transparent:true},depth={side:FrontSide}
 const o={visible:false,isMesh:true,castShadow:true,material:m,geometry:g,matrixWorld:{determinant:()=>-1}}
 const world={updateMatrixWorld(){},traverse:visit=>{visit({});visit(o)}}
 const compiled=[],progress=[]
 const target={signature:'hdr4',depth:true,formats:['rgba16float']}
 const r={
  emptyWorld:{},defaultDepth:depth,clippingPlanes:[],maps:{target:()=>target},
  screen:()=>({signature:'screen',formats:['bgra8unorm'],screen:true}),
  properties:{get:()=>({})},streams:{describe:()=>[]},
  programs:{find:()=>({outputCount:1,frag:''}),
   pipeline(p,mat,node,streams,dst,flip,prewarm){
    compiled.push([mat.side,dst.signature,flip,prewarm])
    return {pipeline:{}}
   }}
 }
 return {g,eye,m,depth,o,world,compiled,r,target,progress}
}
test('hidden double-sided actors are prepared for both sides, distinct mirrors, and the light view',async()=>{
 const {eye,m,depth,world,compiled,r,target,progress}=scene()
 const mirror={signature:'hdr1',formats:['rgba16float'],depth:true}
 const count=await warmScene(r,world,eye,{target,additional:[target,mirror],progress:n=>progress.push(n)})
 assert.equal(count,5)
 assert.deepEqual(compiled,[[BackSide,'hdr4',true,true],[BackSide,'hdr1',true,true],
  [FrontSide,'hdr4',true,true],[FrontSide,'hdr1',true,true],[DoubleSide,'shadow',true,true]])
 assert.equal(m.side,DoubleSide)
 assert.equal(depth.side,FrontSide)
 assert.equal(progress.at(-1),1)
})
test('utility variants skip incompatible attachments and propagate shader failures',async()=>{
 const {g,eye,o,m,world,compiled,r,target}=scene()
 const screen=viewTarget(r,null)
 r.programs.find=()=>({outputCount:2})
 assert.equal(prepareDraw(r,o,m,g,eye,world,screen),undefined)
 r.programs.find=()=>({outputCount:1,frag:'@builtin(frag_depth)'})
 assert.equal(prepareDraw(r,o,m,g,eye,world,screen),undefined)
 assert.equal(compiled.length,0)
 r.programs.pipeline=()=>({failure:Error('invalid shader')})
 await assert.rejects(warmScene(r,world,eye,{target}),/invalid shader/)
 r.programs.pipeline=()=>{throw Error('shader linkage')}
 await assert.rejects(warmScene(r,world,eye,{target}),/shader linkage/)
 assert.equal(m.side,DoubleSide)
})
test('a fading actor warms both depth modes for all colour views without leaking state',async()=>{
 const {eye,world,r,target,m}=scene()
 m.userData={dynamicDepthWrite:true}
 m.depthWrite=false
 const modes=[]
 const mirror={signature:'hdr1',formats:['rgba16float'],depth:true}
 r.programs.pipeline=(_,mat,node,streams,dst)=>{
  modes.push([mat.side,mat.depthWrite,dst.signature])
  return {pipeline:{}}
 }
 assert.equal(await warmScene(r,world,eye,{target,additional:[mirror],shadow:false}),8)
 assert.deepEqual(modes,[BackSide,FrontSide].flatMap(side=>[false,true].flatMap(z=>['hdr4','hdr1'].map(id=>[side,z,id]))))
 assert.equal(m.depthWrite,false)
 r.programs.pipeline=()=>{if(m.depthWrite)throw Error('compile error');return {pipeline:{}}}
 await assert.rejects(warmScene(r,world,eye,{target,shadow:false}),/compile error/)
 assert.equal(m.side,DoubleSide)
 assert.equal(m.depthWrite,false)
})
test('a late reflection can flip winding without running its draw hook at load time',async()=>{
 const {eye,world,compiled,r,target,o,m}=scene()
 m.side=FrontSide
 o.userData={dynamicWinding:true}
 o.onBeforeRender=()=>assert.fail('actor changed by preparation')
 assert.equal(await warmScene(r,world,eye,{target,shadow:false}),2)
 assert.deepEqual(compiled,[[FrontSide,'hdr4',true,true],[FrontSide,'hdr4',false,true]])
})
test('alternative materials use the same authoring geometry and deduplicate the active choice',async()=>{
 const {eye,world,r,target,o,m,g}=scene()
 m.side=FrontSide
 const alternate={side:BackSide}
 o.warmMaterials=[alternate,m,alternate]
 const seen=[]
 r.programs.find=(node,mat,geo)=>{
  assert.equal(geo,g);assert.equal(node,o)
  seen.push(mat)
  return {outputCount:1,frag:''}
 }
 assert.equal(await warmScene(r,world,eye,{target,shadow:false}),2)
 assert.deepEqual(seen,[m,alternate])
 assert.equal(o.material,m)
})
test('offscreen-only objects warm their own format without an unused main pass',async()=>{
 const {eye,world,compiled,r,target,o,m}=scene()
 m.side=FrontSide
 o.warmTargets=[{signature:'rgba16float',formats:['rgba16float'],depth:false,samples:1}]
 assert.equal(await warmScene(r,world,eye,{target,additional:[target],shadow:false}),1)
 assert.deepEqual(compiled,[[FrontSide,'rgba16float',true,true]])
})
test('a depth prepass is compiled for the main attachments without running a draw',async()=>{
 const {eye,world,r,target,o,m,g}=scene()
 m.side=FrontSide
 const a={side:FrontSide,colorWrite:false},b={side:BackSide,colorWrite:false}
 let enabled=true
 o.warmPrepass=()=>enabled?a:null
 m.warmPrepass=node=>node===o&&enabled?b:null
 m.onBeforeRender=()=>assert.fail('preparation drew the live room')
 const seen=[]
 r.programs.find=(node,mat,geo,view)=>{
  assert.equal(geo,g);assert.equal(node,o)
  assert.equal(view.depthOnly,false)
  seen.push(mat)
  return {outputCount:1,frag:''}
 }
 assert.equal(await warmScene(r,world,eye,{target,shadow:false}),3)
 assert.deepEqual(seen,[a,b,m])
 enabled=false
 seen.length=0
 assert.equal(await warmScene(r,world,eye,{target,shadow:false}),1)
 assert.deepEqual(seen,[m])
})

test('warm lights use the camera layers and visible lamps, even when dimmed',()=>{
 const world=new Scene(),eye=new Camera(),group=new Group(),other=new HemisphereLight()
 group.visible=false
 group.add(new PointLight())
 other.layers.set(3)
 world.add(group,other,new DirectionalLight())
 const sun=sceneLights(world,eye)
 assert.equal(sun.sunOnly,true)
 assert.equal(sun.hemis.length,0)
 assert.equal(sun.direct.length,1)
 const lamp=new PointLight(0xffaa44,0)
 world.add(lamp)
 const dim=sceneLights(world,eye)
 assert.equal(dim.sunOnly,false)
 assert.equal(dim.points.length,0)
 world.add(new HemisphereLight())
 eye.layers.enable(3)
 assert.equal(sceneLights(world,eye).hemis.length,2)
})

test('warm draw flags match colour, override, array and shadow views including offline MSAA metadata',()=>{
 const {r,o,g,m}=scene(),world=new Scene(),eye=new Camera(),views=[]
 r.options={bundles:true,depthPrime:true}
 r.maps.target=()=>({formats:['rgba16float'],depth:true})
 const target=viewTarget(r,{samples:4})
 r.programs.find=(o,m,g,v,batch)=>{
  views.push(v)
  return {outputCount:1,frag:'',batch}
 }
 const primes=[]
 r.programs.pipeline=(p,m,o,streams,dst,flip,prewarm,solid,prime)=>{
  assert.equal(views.at(-1).destination,dst)
  primes.push(prime)
  return {pipeline:{}}
 }
 prepareDraw(r,o,m,g,eye,world,target)
 assert.equal(views[0].destination.samples,4)
 assert.equal(views[0].sunOnly,true)
 assert.equal(views[0].multiHemi,false)
 assert.equal(views[0].sharedProjection,eye.projectionMatrix)
 world.overrideMaterial=m
 prepareDraw(r,o,m,g,eye,world,target)
 assert.equal(views[1].sunOnly,false)
 world.overrideMaterial=null
 world.add(new HemisphereLight(),new HemisphereLight())
 eye.isArrayCamera=true
 prepareDraw(r,o,m,g,eye,world,target)
 assert.equal(views[2].multiHemi,true)
 assert.equal(views[2].sharedProjection,null)
 eye.isArrayCamera=false
 prepareDraw(r,o,m,g,eye,world,target,true)
 assert.equal(views[3].world,r.emptyWorld)
 assert.equal(views[3].sharedProjection,null)
 assert.equal(views[3].destination.signature,'shadow')
 assert.equal(views[3].destination.samples,1)
 prepareDraw(r,o,m,g,eye,world,target,false,false,sceneLights(world,eye),'paint')
 assert.deepEqual(primes,[true,false,true,false,false])
})

test('a recording surface collects both tint stages for the live fogged HDR scene and its single-sample mirror',async()=>{
 const {r}=scene(),world=new Scene(),eye=new Camera(),g=new BoxGeometry(),m=new MeshStandardMaterial()
 const node=new InstancedMesh(g,m,2)
 node.setColorAt(0,m.color)
 world.add(node,new HemisphereLight(),new HemisphereLight())
 world.fog={}
 r.options={bundles:true}
 r.maps.target=()=>({formats:['rgba16float'],depth:true})
 r.device={features:new Set(['float32-filterable']),createBindGroupLayout:x=>x,createPipelineLayout:x=>x,createShaderModule:x=>x}
 let translations=0
 const programs=r.programs=new Programs(r,{material:s=>{translations++;return s}})
 // An offline archive collects the specialised source, without creating
 // any native pipelines, attachments or command buffers.
 programs.pipeline=()=>{}
 const reflection={signature:'reflection',formats:['rgba16float'],samples:1,depth:true}
 await warmScene(r,world,eye,{target:{samples:4},additional:[reflection],shadow:false})
 const built=translations
 const find=samples=>programs.find(node,m,g,{world,eye,destination:{samples},
  multiHemi:true,sunOnly:false,sharedProjection:eye.projectionMatrix})
 assert.match(find(4).vert,/out vec4 vColor/)
 assert.match(find(1).vert,/flat out vec3 vColor/)
 assert.equal(translations,built)
 assert.equal(programs.cache.size,2)
})

test('batch collector distinguishes geometry runs, paint and ineligible meshes',()=>{
 const {r,g,world}=scene()
 const a=new MeshStandardMaterial(),b=new MeshStandardMaterial(),first={},second={},seen=[]
 r.options={bundles:true}
 assert.equal(batchWarmup(r,world,()=>{}),null)
 r.options.autoBatch=true
 assert.equal(batchWarmup(r,{overrideMaterial:a},()=>{}),null)
 const batches=batchWarmup(r,world,(o,m,mode)=>seen.push([m,mode,o.geometry]))
 const mesh=(m,geo=g)=>({isMesh:true,geometry:geo,material:m})
 const other={attributes:{position:{}}}
 for(let i=0;i<batchMinimum-1;i++)batches.observe(mesh(a),a,first)
 for(const field of ['isInstancedMesh','isBatchedMesh','isSkinnedMesh','instanceColor','morphTargetInfluences'])
  batches.observe({...mesh(b),[field]:true},b,first)
 batches.observe(mesh(a),b,first)
 batches.observe(mesh(b),b,undefined)
 batches.observe(mesh(a,other),a,second)
 assert.deepEqual(seen,[])
 batches.observe(mesh(b),b,first)
 batches.observe(mesh(b),b,first)
 batches.finish()
 assert.deepEqual(seen,[[b,'paint',g],[a,true,g],[a,true,other]])
})

test('each attachment warms its own direct and packed variants while respecting async failures',async()=>{
 const {r,g,world,target}=scene(),eye=new Camera(),m=new MeshStandardMaterial()
 m.userData.dynamicDepthWrite=true
 r.options={autoBatch:true,bundles:true,depthPrime:true}
 let count=batchMinimum-1,visits=0,fail=false
 world.traverseVisible=f=>{visits++;f(new HemisphereLight());f(new HemisphereLight())}
 world.traverse=f=>{
  for(let i=0;i<count;i++)f({geometry:g,material:m,isMesh:true,userData:{dynamicWinding:true},matrixWorld:{determinant:()=>1}})
 }
 const mirror={signature:'mirror',formats:['rgba16float'],depth:true,samples:1}
 const records=new Map()
 r.programs.find=(o,m,g,v,batch)=>{
  assert.equal(v.multiHemi,true)
  assert.equal(v.sharedProjection,eye.projectionMatrix)
  return {outputCount:1,frag:'',batch}
 }
 r.programs.pipeline=(p,m,o,layout,dst,flip,warm,solid,prime)=>{
  assert.equal(prime,!p.batch)
  const key=[dst.signature,p.batch,flip,m.depthWrite].join('/')
  if(records.has(key))return records.get(key)
  const job={}
  job.pending=Promise.resolve().then(()=>{
   if(fail&&p.batch)job.failure=Error('batch compile failed')
   else job.pipeline={}
  })
  records.set(key,job)
  return job
 }
 const run=()=>warmScene(r,world,eye,{target,additional:[target,mirror,mirror],shadow:false,slice:Infinity,maxPending:4})
 assert.equal(await run(),8)
 assert.equal(visits,1)
 assert.ok([...records.keys()].every(k=>k.includes('/false/false/')||k.includes('/false/true/')))
 count++
 assert.equal(await run(),16)
 assert.equal(visits,2)
 assert.ok([...records.values()].every(p=>p.pipeline))
 assert.equal(m.depthWrite,true)
 records.clear()
 fail=true
 await assert.rejects(run(),/batch compile failed/)
 assert.equal(m.depthWrite,true)
})
