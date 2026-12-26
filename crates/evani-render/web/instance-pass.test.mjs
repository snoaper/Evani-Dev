import test from 'node:test'
import assert from 'node:assert/strict'
import {InstancePass} from './instance-pass.mjs'
import {InstanceRegions} from './regions.mjs'
import {Streams} from './streams.mjs'
import {BoxGeometry} from './primitives.mjs'
import {InstancedMesh,PerspectiveCamera} from './nodes.mjs'
import {MeshBasicMaterial} from './surfaces.mjs'

function setup(t){
 const writes=[],passes=[],buffers=[],garbage=[]
 const device={
  limits:{maxComputeWorkgroupsPerDimension:65535,maxStorageBufferBindingSize:1<<27},
  createBuffer(d){const b={...d,destroy(){}};buffers.push(b);return b},
  createShaderModule:d=>d,createBindGroupLayout:d=>d,createPipelineLayout:d=>d,
  createBindGroup:d=>d,createComputePipeline:d=>({...d,getBindGroupLayout:()=>({})}),
  queue:{writeBuffer(buffer,offset,data,start=0,size){
   assert.ok(buffer.usage&8)
   const bytes=(size??data.length??data.byteLength)*(data.BYTES_PER_ELEMENT??1)
   assert.ok(offset+bytes<=buffer.size)
   if(buffer.size===20)buffer.args=Array.from(data)
   writes.push(buffer)
  }}
 }
 const encoder={beginComputePass(){
  const calls=[]
  passes.push(calls)
  return {setPipeline(){},setBindGroup(){},dispatchWorkgroups(n){calls.push(n)},end(){}}
 }}
 const streams=new Streams(device,b=>garbage.push(b))
 const pass=new InstancePass({device,streams,garbage,options:{gpuInstances:true},commands:()=>encoder})
 const eye=new PerspectiveCamera()
 const next=()=>{streams.sequence++;writes.length=passes.length=0}
 t.after(()=>pass.dispose())
 return {pass,eye,next,writes,passes,buffers,garbage}
}

function mesh(regions){
 const o=new InstancedMesh(new BoxGeometry(),new MeshBasicMaterial(),2049)
 if(regions)o.gpuRegions=new InstanceRegions([2049])
 else o.gpuInstances=true
 return o
}

test('unchanged uniforms skip uploads while moving eyes, counts and bounds remain live',t=>{
 const {pass,eye,next,writes,passes}=setup(t)
 const props=mesh(false),atlas=mesh(true),list=[{object:props},{object:atlas}]
 const initial=pass.select(list,eye),a=initial.get(props),b=initial.get(atlas)
 assert.deepEqual(passes,[[1],[17,1,17]])
 assert.ok(writes.includes(a.input)&&writes.includes(b.input))
 assert.equal(pass.select(list,eye),undefined)
 next()
 props.instanceMatrix.needsUpdate=true
 atlas.gpuRegions.set(0,2000)
 pass.select(list,eye)
 assert.deepEqual(passes,[[1],[16,1,16]])
 assert.ok(writes.includes(a.pose)&&!writes.includes(a.input)&&writes.includes(b.input))
 next()
 props.count--
 pass.select(list,eye)
 assert.deepEqual(writes,[a.input])
 next()
 atlas.cullMargin=.25
 pass.select(list,eye)
 assert.deepEqual(writes,[b.input])
 next()
 eye.position.x=2;eye.updateMatrixWorld()
 pass.select(list,eye)
 assert.deepEqual(writes,[a.input,b.input])
})

test('hidden regions clear the live draw once and resume in the same buffers',t=>{
 const {pass,eye,next,writes,passes}=setup(t)
 const o=mesh(true),list=[{object:o}]
 const item=pass.select(list,eye).get(o)
 next()
 o.gpuRegions.set(0,0)
 assert.equal(pass.select(list,eye).get(o),item)
 assert.deepEqual(item.args.args,[36,0,0,0,0])
 assert.deepEqual(writes,[item.args])
 assert.equal(passes.length,0)
 next()
 pass.select(list,eye)
 assert.equal(writes.length+passes.length,0)
 next()
 o.gpuRegions.set(0,2049)
 assert.equal(pass.select(list,eye).get(o),item)
 assert.deepEqual(passes,[[17,1,17]])
 assert.ok(!writes.includes(item.input))
})

test('region output tint grows on first colour and cannot overwrite a repeated eye',t=>{
 const {pass,eye,next,garbage}=setup(t)
 const o=mesh(true),list=[{object:o}]
 const plain=pass.select(list,eye).get(o),blank=plain.tint
 assert.equal(blank.size,4)
 o.setColorAt(0,o.material.color)
 assert.equal(pass.select(list,eye),undefined)
 assert.equal(garbage.length,0)
 next()
 const coloured=pass.select(list,eye).get(o)
 assert.ok(garbage.includes(blank))
 assert.equal(coloured.tint.size,o.count*12)
 assert.equal(coloured.group.entries[7].resource.buffer,coloured.tint)
 assert.equal(coloured.u[34],1)
 const other=mesh(true),rows=[{object:other}]
 other.instanceMatrix.onUpload(()=>other.setColorAt(0,o.material.color))
 assert.equal(pass.select(rows,eye),undefined)
 next()
 assert.equal(pass.select(rows,eye).get(other).tint.size,other.count*12)
})

test('both instance paths skip shadow casters outside the light layer or volume',t=>{
 const {pass,eye,buffers,passes}=setup(t)
 const list=[mesh(false),mesh(true)]
 eye.casterVolume={}
 for(const o of list){
  o.layers.mask=2
  o.intersectsFrustum=()=>{throw Error('inactive layer')}
 }
 assert.equal(pass.select(list,eye,true),undefined)
 eye.layers.mask=2
 for(const o of list)o.material.visible=false
 assert.equal(pass.select(list,eye,true),undefined)
 for(const o of list){
  o.material.visible=true
  o.intersectsFrustum=volume=>{assert.equal(volume,eye.casterVolume);return false}
 }
 assert.equal(pass.select(list,eye,true),undefined)
 assert.equal(buffers.length+passes.length,0)
 for(const o of list)o.frustumCulled=false
 assert.equal(pass.select(list,eye,true).size,2)
 assert.deepEqual(passes,[[1],[17,1,17]])
})
