import test from 'node:test'
import assert from 'node:assert/strict'
import {Matrix4,Vector3} from './math.mjs'
import {InstancedMesh} from './nodes.mjs'
import {BoxGeometry} from './primitives.mjs'
import {Sphere} from './spatial.mjs'

function reference(mesh){
 const result=new Sphere(),matrix=new Matrix4()
 for(let i=0;i<mesh.count;i++){
  mesh.getMatrixAt(i,matrix)
  result.union(mesh.geometry.boundingSphere.clone().applyMatrix4(matrix))
 }
 return result
}

test('instance bounds follow ordered sphere unions for live matrices and changing counts',()=>{
 const mesh=new InstancedMesh(new BoxGeometry(),undefined,4)
 mesh.geometry.boundingSphere=new Sphere(new Vector3(2,-1,.25),.75)
 mesh.setMatrixAt(0,new Matrix4().makeScale(1,-4,.5))
 mesh.setMatrixAt(1,new Matrix4().makeTranslation(17,0,-1))
 mesh.setMatrixAt(2,new Matrix4().set(0,2,0,9,-3,0,1,-2,1,1,4,0,.25,.5,-1,2))
 mesh.setMatrixAt(3,new Matrix4().makeScale(0,0,0))
 mesh.computeBoundingSphere()
 const original=mesh.boundingSphere
 assert.deepEqual(original,reference(mesh))
 mesh.instanceMatrix.array[12]=64
 for(const count of [4,2,0,1]){
  mesh.count=count
  mesh.computeBoundingSphere()
  assert.equal(mesh.boundingSphere,original)
  assert.deepEqual(original,reference(mesh))
 }
})

test('custom matrix readers still control instance bounds',()=>{
 const mesh=new InstancedMesh(new BoxGeometry(),undefined,3)
 let calls=0
 mesh.getMatrixAt=(i,m)=>{calls++;m.makeTranslation(i*8,0,0)}
 mesh.computeBoundingSphere()
 assert.equal(calls,3)
 assert.equal(mesh.boundingSphere.center.x,8)
 assert.deepEqual(mesh.boundingSphere,reference(mesh))
})
