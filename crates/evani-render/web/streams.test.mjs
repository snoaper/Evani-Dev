import test from 'node:test'
import assert from 'node:assert/strict'
import {BufferGeometry,InstancedBufferGeometry,Float32BufferAttribute,Uint16BufferAttribute,InstancedBufferAttribute,InterleavedBuffer,InterleavedBufferAttribute} from './buffers.mjs'
import {InstancedMesh,Mesh,Points,PerspectiveCamera} from './nodes.mjs'
import {BoxGeometry} from './primitives.mjs'
import {Frustum} from './spatial.mjs'
import {Matrix4,Vector3} from './math.mjs'
import {Streams,drawRange,nativePoints} from './streams.mjs'
import {InstancePass,instanceRequest,instancePayload} from './instance-pass.mjs'
import {shadowPass} from './scene.mjs'
import {Replay} from './replay.mjs'

function harness(limit=16){
 const writes=[],retired=[]
 const queue={writeBuffer(buffer,offset,data,start=0,size){
  const bytes=ArrayBuffer.isView(data)?new Uint8Array(data.buffer,data.byteOffset,data.byteLength):new Uint8Array(data,start,size)
  assert.equal(bytes.byteLength%4,0)
  assert.equal(offset%4,0)
  buffer.bytes.set(bytes,offset)
  writes.push({buffer,offset,size:bytes.byteLength})
 }}
 const device={limits:{maxVertexBuffers:limit},queue,
  createBuffer:({size,usage})=>({bytes:new Uint8Array(size),usage,destroy(){this.dead=true}})}
 const streams=new Streams(device,b=>retired.push(b))
 return {streams,writes,retired}
}
const prog=(...names)=>({id:1,attributes:names.map((name,location)=>({name,type:'vec3',location}))})
const numbers=buffer=>[...new Float32Array(buffer.bytes.buffer)]
const pos=()=>new Float32BufferAttribute([1,2,3,4,5,6,7,8,9],3)

test('one GPU pose serves all draws until release or an authored matrix edit',()=>{
 const {streams,writes}=harness()
 const g=new BoxGeometry(),a=new InstancedMesh(g,{},8),b=new InstancedMesh(g,{},8)
 const layout=streams.describe(prog('position','instanceMatrix'),a,g)
 const attr=a.instanceMatrix,gpu={},next={},refs=[]
 streams.changed(layout,g,refs)
 const raw=refs[1],before=writes.length
 streams.displayMatrices(attr,gpu)
 assert.equal(streams.changed(layout,g,refs),true)
 assert.equal(refs[1],gpu)
 assert.equal(streams.changed(layout,g,refs),false)
 assert.equal(writes.length,before)
 streams.clearMatrices()
 streams.displayMatrices(b.instanceMatrix,next)
 assert.equal(streams.changed(layout,g,refs),true)
 assert.equal(refs[1],raw)
 streams.displayMatrices(attr,next)
 assert.equal(streams.changed(layout,g,refs),true)
 assert.equal(refs[1],next)
 attr.needsUpdate=true
 assert.equal(streams.changed(layout,g,refs),true)
 assert.notEqual(refs[1],next)
 assert.equal(writes.length,before+1)
 streams.dispose()
})

test('implicit and interleaved strides, normalized bytes, integer skin indices and morph normals',()=>{
 const {streams,writes}=harness()
 const g=new BufferGeometry(),o=new Mesh(g)
 const position=pos()
 delete position.stride;delete position.offset
 const paint={itemSize:4,array:new Uint8Array(12),count:3,normalized:true,version:0}
 const skin=new Uint16BufferAttribute([0,5,9,10,1,1,2,0,4,0,1,3],4)
 const data=new InterleavedBuffer(new Float32Array(24),8)
 g.setAttribute('position',position).setAttribute('paint',paint).setAttribute('skinIndex',skin)
 g.setAttribute('left',new InterleavedBufferAttribute(data,3,0))
 g.setAttribute('right',new InterleavedBufferAttribute(data,3,5))
 g.morphAttributes.normal=[pos()]
 const layout=streams.describe(prog('position','paint','skinIndex','left','right','evMorphNormal0'),o,g)
 assert.deepEqual(layout.buffers.map(b=>b.arrayStride),[12,4,16,32,12])
 assert.deepEqual(layout.buffers.map(b=>b.attributes[0].format),['float32x3','unorm8x4','float32x4','float32x3','float32x3'])
 assert.deepEqual(layout.buffers[3].attributes.map(a=>a.offset),[0,20])
 assert.equal(layout.slots.at(-1).source,g.morphAttributes.normal[0])
 streams.preload(o)
 assert.equal(writes.length,5)
 const refs=[]
 streams.changed(layout,g,refs)
 assert.equal(writes.length,5)
 assert.deepEqual(numbers(refs[2]),[...skin.array])
 assert.equal(streams.buffers.get(skin).packed,undefined)
})

test('one zero-stride stream supplies all absent inputs and invalidates when paint appears',()=>{
 const {streams}=harness(2)
 const g=new BufferGeometry().setAttribute('position',pos()),o=new Mesh(g)
 const p=prog('position','normal','color','uv','aPaint')
 const a=streams.describe(p,o,g),refs=[]
 streams.changed(a,g,refs)
 assert.equal(a.buffers.length,2)
 assert.equal(a.buffers[1].arrayStride,0)
 assert.deepEqual(a.buffers[1].attributes.map(b=>b.offset),[16,32,0,0])
 assert.deepEqual(numbers(refs[1]).slice(0,12),[0,0,0,1,0,0,1,0,1,1,1,1])
 g.setAttribute('aPaint',pos())
 const b=streams.describe(p,o,g)
 assert.notEqual(a,b)
 assert.equal(b.buffers[0].attributes.length,3)
})

test('one to four per-instance morph weights skip the base influence and preserve updates',()=>{
 for(let n=1;n<=4;n++){
  const {streams}=harness()
  const g=new BoxGeometry(),o=new InstancedMesh(g,undefined,2)
  const a=[.5,.25,.125,.0625].slice(0,n),b=a.map(x=>-x)
  const tex=o.morphTexture={image:{width:n+1,data:new Float32Array([1,...a,1,...b])},version:0}
  const layout=streams.describe(prog('evMorphWeights'),o,g),refs=[]
  const offset=layout.buffers[0].attributes[0].offset/4,stride=layout.buffers[0].arrayStride/4
  assert.equal(layout.buffers[0].stepMode,'instance')
  const row=i=>numbers(refs[0]).slice(i*stride+offset,i*stride+offset+4)
  streams.changed(layout,g,refs)
  assert.deepEqual(row(0),[...a,...Array(4-n).fill(0)])
  assert.deepEqual(row(1),[...b,...Array(4-n).fill(0)])
  tex.image.data[1]=.75;tex.version++;streams.sequence++
  streams.changed(layout,g,refs)
  assert.equal(row(0)[0],.75)
 }
})

test('narrow layouts preserve normalized bytes, interleaved pairs and mutations',()=>{
 const {streams}=harness(1)
 const g=new BufferGeometry(),o=new Mesh(g)
 const values=new InterleavedBuffer(new Float32Array([1,2,3,4,5,6,7,8]),4)
 const colour={array:new Uint8Array([255,255,255,255,2,3,4,127]),itemSize:4,normalized:true,count:2,version:0}
 g.setAttribute('position',new InterleavedBufferAttribute(values,3,0))
 g.setAttribute('opacity',new InterleavedBufferAttribute(values,1,3))
 g.setAttribute('color',colour)
 const a=streams.describe(prog('position','opacity','color'),o,g),refs=[]
 streams.changed(a,g,refs)
 assert.deepEqual(a.buffers[0].attributes.map(b=>[b.offset,b.format]),[[0,'float32x3'],[12,'float32'],[16,'unorm8x4']])
 assert.equal(a.buffers[0].arrayStride,20)
 assert.deepEqual([...refs[0].bytes.slice(16,20)],[255,255,255,255])
 assert.deepEqual([...refs[0].bytes.slice(36,40)],[2,3,4,127])
 values.array[7]=19;values.needsUpdate=true
 streams.sequence++
 streams.changed(a,g,refs)
 assert.equal(numbers(refs[0])[8],19)
})

test('a replaced array gets a full upload even when the new source declares a subrange',()=>{
 const {streams,writes}=harness()
 const g=new BufferGeometry(),o=new Mesh(g),a=pos()
 g.setAttribute('position',a)
 const layout=streams.describe(prog('position'),o,g),refs=[]
 streams.changed(layout,g,refs)
 streams.sequence++
 a.array=new Float32Array(9).fill(7)
 a.addUpdateRange(3,3);a.needsUpdate=true
 streams.changed(layout,g,refs)
 assert.deepEqual(numbers(refs[0]),Array(9).fill(7))
 assert.equal(writes.at(-1).size,36)
})

test('surface disposal frees live stream allocations and detaches geometry listeners',()=>{
 const {streams,retired}=harness(),g=new BoxGeometry()
 const o=new InstancedMesh(g,undefined,16)
 const p=prog('position','instanceMatrix')
 const a=streams.describe(p,o,g),refs=[]
 streams.changed(a,g,refs)
 o.dispose()
 assert.deepEqual(retired,[refs[1]])
 assert.equal(streams.registrations.size,1)
 streams.dispose()
 assert.equal(refs[0].dead,true)
 assert.equal(refs.index.dead,true)
 assert.equal(streams.registrations.size,0)
 g.dispose()
 assert.deepEqual(retired,[refs[1]])
})

test('preloading another instance group skips the shared geometry and reuses compiled buffers',()=>{
 for(const compiled of [true,false]){
  const {streams,writes}=harness()
  const g=new BoxGeometry(),a=new InstancedMesh(g,{},8),b=new InstancedMesh(g,{},5)
  b.morphTexture={image:{data:new Float32Array(15),width:3},version:0}
  const p=prog('position','evMorphWeights','instanceMatrix')
  if(compiled)streams.describe(p,b,g)
  streams.preloadInstances(b)
  assert.deepEqual(writes.map(x=>x.size).sort((a,b)=>a-b),[80,320])
  streams.preload(a)
  const before=writes.length
  streams.preloadInstances(b)
  const layout=streams.describe(p,b,g)
  streams.changed(layout,g,[])
  assert.equal(writes.length,before)
  assert.equal(streams.buffers.get(b.instanceMatrix).buffer.bytes.byteLength,320)
 }
})

test('repeated attributes preserve instance IDs and the entire draw count on narrow adapters',()=>{
 for(const limit of [2,8]){
  const {streams}=harness(limit)
  const g=new InstancedBufferGeometry(),o=new Mesh(g)
  const a=new InstancedBufferAttribute(new Float32Array([1,2,3,4]),2,false,3)
  const b=new InstancedBufferAttribute(new Float32Array([5,6,7]),1,false,2)
  g.setAttribute('position',pos()).setAttribute('heading',a).setAttribute('size',b)
  g.instanceCount=9
  const layout=streams.describe(prog('position','heading','size'),o,g)
  const refs=[]
  assert.equal(drawRange(g,o,null).instances,6)
  assert.equal(layout.buffers[1].stepMode,'instance')
  streams.changed(layout,g,refs)
  if(limit===2)assert.deepEqual(numbers(refs[1]),[1,2,5,1,2,5,1,2,6,3,4,6,3,4,7,3,4,7])
  else{
   assert.deepEqual(numbers(refs[1]),[1,2,1,2,1,2,3,4,3,4,3,4])
   assert.deepEqual(numbers(refs[2]),[5,5,6,6,7,7])
  }
  streams.sequence++
  a.setX(0,27);a.needsUpdate=true
  streams.changed(layout,g,refs)
  assert.equal(numbers(refs[1])[0],27)
 }
})

test('instanced point lighting preserves two vertices per fibre, ordinary point sprites expand into quads',()=>{
 const {streams}=harness()
 const g=new InstancedBufferGeometry(),lock=new Points(g)
 g.setAttribute('position',new Float32BufferAttribute([0,.12,0,0,.85,0],3))
 g.setAttribute('dir',new InstancedBufferAttribute(new Float32Array(1024),4))
 g.instanceCount=256
 assert(nativePoints(lock))
 const a=streams.describe(prog('position','dir'),lock,g)
 assert.deepEqual(a.buffers.map(b=>b.stepMode),['vertex','instance'])
 assert.deepEqual(drawRange(g,lock,null),{start:0,count:2,instances:256})
 const dust=new Points(new BufferGeometry().setAttribute('position',pos()))
 assert(!nativePoints(dust))
 assert.equal(streams.describe(prog('position'),dust,dust.geometry).buffers[0].stepMode,'instance')
})

test('dynamic four-component groups reuse conversion memory across frames',()=>{
 const {streams}=harness()
 const g=new InstancedBufferGeometry().setAttribute('position',pos())
 const a=new InstancedBufferAttribute(new Float32Array([0,2,-3,.5,4,0,6,-.25]),4,false,3)
 a.usage=35048
 g.setAttribute('heading',a)
 const layout=streams.describe(prog('position','heading'),new Mesh(g),g),refs=[]
 streams.changed(layout,g,refs)
 const scratch=streams.buffers.get(a).packed
 assert.deepEqual(numbers(refs[1]),[0,2,-3,.5,0,2,-3,.5,0,2,-3,.5,4,0,6,-.25,4,0,6,-.25,4,0,6,-.25])
 streams.sequence++
 a.array[7]=19;a.needsUpdate=true
 streams.changed(layout,g,refs)
 assert.equal(streams.buffers.get(a).packed,scratch)
 assert.deepEqual(numbers(refs[1]).slice(-12),[4,0,6,19,4,0,6,19,4,0,6,19])
})

test('batch selection preserves custom camera order, matrix updates and byte offsets',()=>{
 const {streams,writes}=harness()
 const image=n=>({image:{data:new Float32Array(n)},version:0})
 const matrix=image(128)
 const o={isBatchedMesh:true,geometry:new BoxGeometry(),_multiDrawCount:5,
  _multiDrawStarts:[0,12,12,12,24],_multiDrawCounts:[6,6,6,6,0],
  _matricesTexture:matrix,_colorsTexture:image(32),
  _indirectTexture:{image:{data:new Uint32Array([4,2,3,7,1])}}}
 const p=prog('position','batchingMatrix','batchingColor')
 p.attributes[2].location=5
 const a=streams.describe(p,o,o.geometry)
 assert.deepEqual(a.buffers[1].attributes.map(v=>v.offset),[0,16,32,48])
 assert.deepEqual(a.buffers.slice(1).map(b=>[b.arrayStride,b.stepMode]),[[64,'instance'],[16,'instance']])
 streams.preload(o)
 const n=writes.length
 matrix.version++
 matrix.image.data[32]=42
 matrix.updateRanges=[{start:32,count:16}]
 streams.sequence++
 streams.changed(a,o.geometry,[])
 assert.equal(writes.length,n+1)
 assert.equal(writes.at(-1).offset,128)
 assert.equal(writes.at(-1).size,64)
 const emitted=[],stats={calls:0,triangles:0}
 streams.drawBatch({drawIndexed:(...args)=>emitted.push(args)},o,stats)
 assert.deepEqual(emitted,[[6,1,0,0,4],[6,2,6,0,2],[6,1,6,0,7]])
 assert.deepEqual(stats,{calls:3,triangles:8})
})

test('batch replay checks per-camera IDs, index ranges, buffer changes and rendered statistics',()=>{
 const {streams}=harness()
 const g=new BoxGeometry(),o={isBatchedMesh:true,geometry:g,matrixWorld:new Matrix4(),
  _multiDrawStarts:new Int32Array([0,0,12]),_multiDrawCounts:new Int32Array([6,6,9]),_multiDrawCount:3,
  _matricesTexture:{image:{data:new Float32Array(128)},version:0},
  _indirectTexture:{image:{data:new Uint32Array([1,2,7])}}}
 const p={...prog('position','batchingMatrix'),pack:{fields:[{name:'modelMatrix',offset:0}],bytes:64}}
 const layout=streams.describe(p,o,g),stats={calls:0,triangles:0},commands=[],texture={},record={pipeline:{}}
 let built=0
 const r={options:{bundles:true},streams,arena:{bind:()=>({})},programs:{textures:()=>texture},
  device:{queue:{writeBuffer(){}},createBuffer:()=>({}),createRenderBundleEncoder(){
   const draws=[]
   return {setPipeline(){},setBindGroup(){},setVertexBuffer(){},setIndexBuffer(){},drawIndexed(...args){draws.push(args)},
    finish:()=>({id:++built,draws})}
  }},info:{render:stats}}
 const cache=new Replay(r),cam={},other={}
 function frame(eye=cam){
  const v={eye,width:320,depthOnly:true,destination:{depth:true,formats:[],samples:1},
   pass:{executeBundles(items){commands.push(...items)}}}
  cache.begin(v)
  const used=cache.draw(v,o,{},g,p,layout,record,drawRange(g,o,null),null)
  cache.end(v);cache.flush(true)
  streams.sequence++
  return used
 }
 assert(frame())
 o._matricesTexture.version++
 assert(frame())
 assert.deepEqual(commands.map(x=>x.id),[1,1])
 assert.deepEqual(commands[0].draws,[[6,2,0,0,1],[9,1,6,0,7]])
 assert.deepEqual(stats,{calls:4,triangles:14})
 o._indirectTexture.image.data[0]=6
 assert(frame(other))
 o._indirectTexture.image.data[0]=1
 assert(frame())
 assert.deepEqual(commands.slice(-2).map(x=>x.id),[2,1])
 o._multiDrawStarts[2]=18;assert(frame())
 o._multiDrawCounts[2]=3;assert(frame())
 o._indirectTexture.image.data[1]=5;assert(frame())
 o._multiDrawCount=2;assert(frame())
 g.setIndex([0,1,2,3,4,5]);assert(frame())
 assert.deepEqual(commands.slice(-5).map(x=>x.id),[3,4,5,6,7])
 assert.equal(cache.batchBuilt,7)
 assert.equal(cache.batchHits,2)
 r.options.batchBundles=false;assert(!frame())
 r.options.batchBundles=true;o._indirectTexture=null;assert(!frame())
})

test('shared skin streams survive sibling disposal, all alternate index buffers are retired',()=>{
 const {streams,retired}=harness()
 const v=pos(),g=new BufferGeometry().setAttribute('position',v).setIndex([0,1,2])
 const h=new BufferGeometry().setAttribute('position',v).setIndex(g.index)
 const a=new Mesh(g),b=new Mesh(h)
 const p=prog('position'),first=streams.describe(p,a,g)
 streams.describe(p,b,h)
 streams.preload(a);streams.preload(b)
 const bindings=[]
 g.setIndex([1,0,2])
 streams.changed(first,g,bindings)
 g.dispose()
 assert.deepEqual(retired,[bindings.index])
 const more=[]
 streams.changed(streams.describe(p,b,h),h,more)
 assert.equal(more[0],bindings[0])
 h.dispose()
 assert.deepEqual(new Set(retired),new Set([bindings.index,more[0],more.index]))
})

test('local frustum planes, stable ordinals and invalidation after visibility changes',()=>{
 const g=new BoxGeometry(),o=new InstancedMesh(g,undefined,2048)
 o.gpuInstances=true
 o.gpuInstanceIdStream=new InstancedBufferAttribute(Float32Array.from({length:2048},(_,i)=>i),1)
 o.material={}
 assert.equal(instancePayload(o),o.gpuInstanceIdStream)
 o.matrixWorld.set(1.7,-.31,0,24,0,.82,.22,6,0,0,-.7,-18,0,0,0,1)
 const cam=new PerspectiveCamera(65,1.77,.12,240)
 cam.position.set(1.2,2,3);cam.rotation.y=.35;cam.updateMatrixWorld()
 const buf=new ArrayBuffer(128),batch={f:new Float32Array(buf),u:new Uint32Array(buf),words:1}
 instanceRequest(o,cam,batch)
 const frustum=new Frustum().setFromProjectionMatrix(new Matrix4().multiplyMatrices(cam.projectionMatrix,cam.matrixWorldInverse))
 const p=new Vector3(3,5,7),world=p.clone().applyMatrix4(o.matrixWorld)
 frustum.planes.forEach((plane,i)=>{
  const k=4*i,f=batch.f,d=f[k]*p.x+f[k+1]*p.y+f[k+2]*p.z+f[k+3]
  assert(Math.abs(plane.distanceToPoint(world)-d)<1e-5)
 })
 Object.assign(batch,{matrix:o.instanceMatrix,matrixVersion:o.instanceMatrix.version,color:o.instanceColor,
  index:g.index,extra:o.gpuInstanceIdStream,extraVersion:0})
 const range=drawRange(g,o,null)
 const valid=()=>InstancePass.prototype.matches(batch,o,range,{})
 assert(valid())
 assert(!InstancePass.prototype.matches(batch,o,range,{payload:o.gpuInstanceIdStream.clone()}))
 range.count-=3;assert(!valid());range.count+=3
 o.instanceMatrix.needsUpdate=true;assert(!valid())
})

test('fully visible banks stay direct and eligibility uses active instances',()=>{
 const g=new BoxGeometry(),o=new InstancedMesh(g,{},2048)
 const eye=new PerspectiveCamera(65,1.77,.12,240)
 eye.updateMatrixWorld()
 o.gpuInstances=true
 o.computeBoundingSphere()
 o.matrixWorld.makeTranslation(0,0,-12)
 o.gpuMinIndices=72000
 const pass=new InstancePass({options:{gpuInstances:true}})
 assert.equal(instancePayload(o),null)
 assert.equal(pass.select([{object:o}],eye),undefined)
 assert.equal(pass.dispatches,0)
 assert.equal(pass.kernel,undefined)
 o.count=1024
 assert.equal(instancePayload(o),false)
 o.count=2048
 o.morphTexture={}
 assert.equal(instancePayload(o),false)
})

test('asynchronous compaction warmup leaves direct draws active and ignores stale devices',async()=>{
 const o=new InstancedMesh(new BoxGeometry(),{},2048)
 o.gpuInstances=true
 const cam=new PerspectiveCamera(65,1.77,.12,240)
 cam.updateMatrixWorld()
 for(const phase of ['live','disposed','surface','lost','newDevice','error','lostError','syncError']){
  let resolve,reject,pipelines=0,buffers=0,deletes=0,reports=0
  const device={
   createShaderModule(){
    if(phase==='syncError')throw Error('compile')
    return {}
   },
   createComputePipelineAsync(desc){
    pipelines++
    assert.equal(desc.compute.entryPoint,'visible')
    return new Promise((ok,fail)=>{resolve=ok;reject=fail})
   },
   createComputePipeline(){assert.fail('synchronous compilation during warmup')},
   createBuffer(){buffers++;return {destroy(){deletes++}}}
  }
  const r={options:{gpuInstances:false},device,reportShader(label,source,[error]){
   assert.match(label,/compaction/);assert.match(source,/fn visible/);assert.equal(error.message,'compile')
   reports++
  }}
  const filter=new InstancePass(r)
  assert.equal(filter.warm(),undefined)
  assert.equal(pipelines,0)
  r.options.gpuInstances=true
  const ready=filter.warm()
  assert.equal(filter.warm(),ready)
  assert.equal(pipelines,phase==='syncError'?0:1)
  assert.equal(filter.select([{object:o}],cam),undefined)
  assert.equal(buffers,0)
  if(phase==='disposed')filter.dispose()
  if(phase==='surface')r.disposed=true
  if(phase==='lost'||phase==='lostError')r.lost=true
  if(phase==='newDevice')r.device={}
  const pipeline={}
  if(phase==='error'||phase==='lostError')reject(Error('compile'))
  else resolve?.(pipeline)
  await ready
  assert.equal(buffers,+(phase==='live'))
  assert.equal(reports,+(phase==='error'||phase==='syncError'))
  if(phase==='live'){
   assert.equal(filter.kernel,pipeline)
   assert.equal(filter.warm(),ready)
  }else{
   assert(!filter.kernel)
   assert(!filter.select([{object:o}],cam))
  }
  filter.dispose();filter.dispose()
  assert.equal(deletes,buffers)
  assert.equal(filter.warm(),undefined)
  assert.equal(filter.select([{object:o}],cam),null)
 }
})

test('a rigid shelf with a wide sphere is clipped using the actual local box',()=>{
 const g=new BoxGeometry(200,1,1),o=new Mesh(g)
 o.userData.tight=true
 const volume=new Frustum().setFromProjectionMatrix(new Matrix4())
 const seen=[]
 function view(y){
  o.position.y=y;o.updateMatrixWorld()
  assert(volume.intersectsObject(o))
  shadowPass({casters:[o]},1,volume,n=>seen.push(n))
 }
 view(5)
 assert.equal(seen.length,0)
 view(1.4)
 assert.equal(seen.length,1)
 o.userData.tight=false
 view(5)
 assert.equal(seen.length,2)
})
