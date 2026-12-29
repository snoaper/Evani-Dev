import test from 'node:test'
import assert from 'node:assert/strict'
import {InstancedBufferAttribute} from './buffers.mjs'
import {InstancePass} from './instance-pass.mjs'
import {InstancedMesh,PerspectiveCamera} from './nodes.mjs'
import {BoxGeometry} from './primitives.mjs'
import {InstanceRegions} from './regions.mjs'
import {Streams} from './streams.mjs'
import {MeshBasicMaterial} from './surfaces.mjs'

function bank(){
 const o=new InstancedMesh(new BoxGeometry(),new MeshBasicMaterial(),64)
 o.gpuInstances=true
 o.gpuMinIndices=0
 return o
}

test('ordinary and region compaction use the fitted caster mask even when the eye uses other layers',()=>{
 const pass=new InstancePass({options:{gpuInstances:true}})
 const eye=new PerspectiveCamera(),list=[bank(),bank()]
 eye.layers.mask=1
 eye.casterVolume={}
 list[1].gpuRegions=new InstanceRegions([64])
 const tested=[]
 for(const o of list){
  o.layers.mask=8
  o.intersectsFrustum=v=>{assert.equal(v,eye.casterVolume);tested.push(o);return false}
 }
 eye.casterMask=8
 assert.equal(pass.select(list,eye,true),undefined)
 assert.deepEqual(tested,list)
 eye.layers.mask=8
 eye.casterMask=0
 assert.equal(pass.select(list,eye,true),undefined)
 assert.equal(tested.length,2)
})

function setup(t){
 const writes=[]
 const device={createBuffer:d=>({...d,destroy(){}}),createBindGroup:d=>d,
  queue:{writeBuffer(buffer,offset,data){if(buffer.usage&64)writes.push(data.slice())}}}
 const streams=new Streams(device,()=>{}),pass=new InstancePass({device,streams,garbage:[]})
 pass.initialize({getBindGroupLayout:()=>({})})
 t.after(()=>pass.dispose())
 const o=bank(),eye=new PerspectiveCamera()
 const ordinal=o.gpuInstanceIdStream=new InstancedBufferAttribute(Float32Array.from({length:o.count},(_,i)=>i),1)
 const request=()=>{streams.sequence++;return pass.request(o,eye,ordinal)}
 const matches=batch=>pass.matches(batch,o,{start:0,count:o.geometry.index.count,instances:o.count},{payload:ordinal})
 return {o,ordinal,writes,request,matches}
}

test('only changed local planes or margins upload uniforms for an ordinal bank',t=>{
 const {o,ordinal,writes,request}=setup(t)
 o.matrixWorld.set(1.7,-.31,0,24,0,.82,.22,6,0,0,-.7,-18,0,0,0,1)
 request()
 assert.equal(writes[0][29],1)
 ordinal.needsUpdate=true
 request()
 assert.equal(writes.length,1)
 o.matrixWorld.elements[12]++
 request()
 assert.notDeepEqual(writes[1],writes[0])
 o.worldMargin=.25
 request()
 assert.notDeepEqual(writes[2],writes[1])
 request()
 assert.equal(writes.length,3)
})

test('replacement arrays invalidate compaction during upload and after selection even at equal versions',t=>{
 for(const field of ['instanceMatrix','instanceColor','gpuInstanceIdStream']){
  const {o,request,matches}=setup(t)
  o.setColorAt(0,o.material.color)
  const stream=o[field]
  const replace=()=>{stream.array=stream.array.slice()}
  stream.onUpload(replace)
  assert.equal(request(),null,field)
  stream.onUpload(()=>{})
  const batch=request()
  assert.ok(matches(batch),field)
  replace()
  assert.ok(!matches(batch),field)
  assert.ok(matches(request()),field)
 }
})
