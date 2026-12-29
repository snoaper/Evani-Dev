import test from 'node:test'
import assert from 'node:assert/strict'
import {batchEnd,batchMinimum,captureBatchStock,estimatePacked} from './auto-batch.mjs'
import {BufferGeometry,Float32BufferAttribute,InterleavedBuffer,InterleavedBufferAttribute} from './buffers.mjs'
import {Matrix3,Matrix4} from './math.mjs'
import {Mesh} from './nodes.mjs'
import {MeshStandardMaterial,MeshBasicMaterial,MeshLambertMaterial,Texture} from './surfaces.mjs'
import {batchWarmup} from './warm-scene.mjs'

// Give the host distinct hook identities without making the engine depend
// on Three. The render-compare suite also exercises the actual r188 classes.
class HostMesh extends Mesh {onBeforeRender(){} onAfterRender(){}}
class HostPaint extends MeshStandardMaterial {onBeforeCompile(){} onBeforeRender(){}}
class Attribute extends Float32BufferAttribute {onUploadCallback(){}}
class Interleaved extends InterleavedBuffer {onUploadCallback(){}}
const stock=captureBatchStock({
 REVISION:'188',Mesh:HostMesh,Object3D:HostMesh,Material:HostPaint,MeshStandardMaterial:HostPaint,
 MeshBasicMaterial,MeshLambertMaterial,Texture,Matrix3,Matrix4,
 BufferAttribute:Attribute,InterleavedBuffer:Interleaved,InterleavedBufferAttribute
})
const attribute=n=>new Attribute(3*n,n)
const shape=()=>new BufferGeometry().setAttribute('position',attribute(3)).setAttribute('color',attribute(3))
const row=(geometry,material)=>({geometry,material,object:new HostMesh(geometry,material)})
const upright=()=>false
const end=rows=>batchEnd(rows,0,1,{},upright,new Map(),stock)

test('trusted mixed shapes keep colour, tangent, callback and material variant boundaries',()=>{
 const a=shape(),b=shape(),m=new HostPaint({vertexColors:true,normalMap:new Texture()})
 const rows=Array.from({length:batchMinimum},(_,i)=>row(i%2?a:b,m))
 assert.equal(batchEnd(rows,0,1,{},upright,new Map()),0)
 assert.equal(end(rows),rows.length)
 b.setAttribute('color',attribute(4))
 assert.equal(end(rows),0)
 a.setAttribute('color',attribute(4))
 assert.equal(end(rows),rows.length)
 b.setAttribute('tangent',attribute(4))
 assert.equal(end(rows),0)
 a.setAttribute('tangent',attribute(4))
 assert.equal(end(rows),rows.length)
 rows.at(-1).object.gpuMaterialVariant=2
 assert.equal(end(rows),0)
 rows.at(-1).object.gpuMaterialVariant=undefined
 a.attributes.position.onUpload(()=>{})
 assert.equal(end(rows),0)
})

test('trusted paint estimation and submission obey the same normal-space and UV limits',()=>{
 const g=shape().setAttribute('tangent',attribute(4))
 const a=new HostPaint({vertexColors:true,normalMap:new Texture()}),b=a.clone()
 const rows=Array.from({length:batchMinimum},(_,i)=>row(g,i%2?a:b))
 function check(accepted){
  assert.equal(end(rows),accepted?rows.length:0)
  let estimate
  estimatePacked({estimate:(...args)=>{estimate=args}},rows.length,rows,1,{},upright,new Map(),stock)
  assert.deepEqual(estimate,accepted?[2,132*rows.length]:[rows.length,0])
 }
 check(true)
 b.normalMapType=1
 check(false)
 b.normalMapType=a.normalMapType
 for(const [i,name] of ['map','roughnessMap','emissiveMap'].entries()){
  a[name]=b[name]=new Texture()
  a[name].channel=i+1
  check(i<2)
 }
})

test('warm-up uses the same host identities for shared and painted commands',()=>{
 const g=shape(),a=new HostPaint(),b=a.clone(),pipeline={}
 for(const batchStock of [undefined,stock]){
  const modes=[]
  const batches=batchWarmup({batchStock},{},(o,m,mode)=>modes.push(mode))
  for(let i=0;i<batchMinimum;i++)batches.observe(new HostMesh(g,a),a,pipeline)
  batches.observe(new HostMesh(g,b),b,pipeline)
  batches.finish()
  assert.deepEqual(modes,batchStock?['paint',true]:[])
 }
})
