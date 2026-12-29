import {test} from 'node:test'
import assert from 'node:assert/strict'
import {Mesh} from './nodes.mjs'
import {BoxGeometry} from './primitives.mjs'
import {Float32BufferAttribute} from './buffers.mjs'
import {MeshStandardMaterial, Texture} from './surfaces.mjs'
import {autoBatch,batchEnd,batchMinimum,compatible,palette} from './auto-batch.mjs'

const run=(a,b,m,edit=()=>{})=>{
 const rows=Array.from({length:batchMinimum},(_,i)=>{
  const geometry=i?b:a,object=new Mesh(geometry,m)
  if(i)edit(object)
  return {geometry,object,material:m,group:null}
 })
 return batchEnd(rows,0,1,{},()=>false,new Map())
}
test('batch boundaries follow the selected material variant and signed tangent stream',()=>{
 const m=new MeshStandardMaterial({normalMap:new Texture()}),a=new BoxGeometry(),b=new BoxGeometry()
 const attribute=size=>new Float32BufferAttribute(new Float32Array(size*a.attributes.position.count),size)
 assert.equal(run(a,b,m),batchMinimum)
 b.setAttribute('tangent',attribute(4))
 assert.equal(run(a,b,m),0)
 a.setAttribute('tangent',attribute(4))
 assert.equal(run(a,b,m),batchMinimum)
 assert.equal(run(a,b,m,o=>{o.gpuMaterialVariant=2}),0)
 m.vertexColors=true
 a.setAttribute('color',attribute(3))
 b.setAttribute('color',attribute(4))
 assert.equal(run(a,b,m),0)
 a.setAttribute('color',attribute(4))
 assert.equal(run(a,b,m),batchMinimum)
})
test('paint respects per-material normal spaces and the portable vertex limit',()=>{
 const map=new Texture()
 const a=new MeshStandardMaterial({normalMap:map}),b=new MeshStandardMaterial({normalMap:map})
 assert.equal(compatible(a,b),true)
 b.normalMapType=1
 assert.equal(compatible(a,b),false)
 a.vertexColors=true
 a.map=new Texture();a.map.channel=1
 a.roughnessMap=new Texture();a.roughnessMap.channel=2
 assert.equal(palette(a),true)
 a.emissiveMap=new Texture();a.emissiveMap.channel=3
 assert.equal(palette(a),false)
})
test('custom per-object layer hooks have to opt into matrix packing',()=>{
 assert.equal(autoBatch({}),true)
 assert.equal(autoBatch({bundles:true}),false)
 for(const key of ['materialLayers','transformShader']){
  const custom={[key]:()=>{}}
  assert.equal(autoBatch(custom),false)
  assert.equal(autoBatch({...custom,autoBatch:true}),true)
 }
})
