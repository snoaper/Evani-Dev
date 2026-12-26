import test from 'node:test'
import assert from 'node:assert/strict'
import * as E from './index.mjs'

function assertAutomatic(node){
 const local=new E.Matrix4().compose(node.position,node.quaternion,node.scale)
 const world=node.parent?new E.Matrix4().multiplyMatrices(node.parent.matrixWorld,local):local
 assert.deepEqual(node.matrix.elements,local.elements)
 assert.deepEqual(node.matrixWorld.elements,world.elements)
 assert.equal(node.matrixWorldNeedsUpdate,false)
}

test('automatic updates rebuild editable matrices even when the pose did not change',()=>{
 const scene=new E.Scene(),pivot=new E.Group(),mesh=new E.Mesh()
 scene.add(pivot);pivot.add(mesh)
 pivot.rotation.set(.3,.4,.7)
 pivot.scale.set(2,-1,.5)
 mesh.position.set(1,2,-0)
 mesh.rotation.set(.17,.8,-.25)
 mesh.visible=false
 scene.updateMatrixWorld()
 for(let i=0;i<16;i++){
  mesh.matrix.elements[i]=NaN
  pivot.matrixWorld.elements[15-i]=Infinity
  mesh.matrixWorld.elements[i]=99
  scene.updateMatrixWorld()
  assertAutomatic(pivot)
  assertAutomatic(mesh)
 }
 mesh.position.z=0
 mesh.quaternion.y+=.125
 mesh.scale.x=-2
 pivot.position.x=12
 scene.updateMatrixWorld()
 assertAutomatic(pivot)
 assertAutomatic(mesh)
 scene.add(mesh)
 scene.updateMatrixWorld()
 assertAutomatic(mesh)
})

test('manual branches honor force, explicit dirtiness and externally supplied world matrices',()=>{
 const parent=new E.Group(),mesh=new E.Mesh(),leaf=new E.Group()
 parent.add(mesh);mesh.add(leaf)
 parent.matrixAutoUpdate=parent.matrixWorldAutoUpdate=mesh.matrixAutoUpdate=false
 parent.matrixWorld.makeTranslation(4,5,6)
 parent.matrixWorld.elements[3]=.25
 mesh.matrix.makeScale(2,3,-4)
 mesh.matrix.elements[11]=-.5
 parent.updateMatrixWorld(true)
 const expected=()=>new E.Matrix4().multiplyMatrices(parent.matrixWorld,mesh.matrix)
 assert.deepEqual(mesh.matrixWorld.elements,expected().elements)
 mesh.position.x=42
 mesh.matrix.elements[12]=9
 mesh.matrixWorld.elements[12]=77
 parent.updateMatrixWorld()
 assert.equal(mesh.matrixWorld.elements[12],77)
 mesh.matrixWorldNeedsUpdate=true
 parent.updateMatrixWorld()
 assert.deepEqual(mesh.matrixWorld.elements,expected().elements)
 assertAutomatic(leaf)
 mesh.matrixWorldAutoUpdate=false
 mesh.matrixWorld.makeTranslation(0,0,-12)
 mesh.matrixWorldNeedsUpdate=true
 parent.updateMatrixWorld(true)
 assert.equal(mesh.matrixWorld.elements[14],-12)
 assert.equal(mesh.matrixWorldNeedsUpdate,false)
 assertAutomatic(leaf)
 mesh.matrixWorldAutoUpdate=mesh.matrixAutoUpdate=true
 parent.updateMatrixWorld()
 assertAutomatic(mesh)
 assertAutomatic(leaf)
})

test('world traversal respects overrides, inherited force and children added during an update',()=>{
 const scene=new E.Scene(),calls=[]
 class Hook extends E.Group{
  updateMatrixWorld(force){
   calls.push([this.name,force])
   super.updateMatrixWorld(force)
  }
 }
 const first=new Hook(),second=new Hook(),late=new Hook()
 first.name='first';second.name='second';late.name='late'
 scene.add(first,second)
 const superUpdate=E.Object3D.prototype.updateMatrix
 first.updateMatrix=function(){
  superUpdate.call(this)
  this.matrix.elements[12]=42
  if(!late.parent)scene.add(late)
 }
 const product=second.matrixWorld.multiplyMatrices
 second.matrixWorld.multiplyMatrices=function(a,b){
  product.call(this,a,b)
  this.elements[13]=17
  return this
 }
 scene.updateMatrixWorld()
 assert.deepEqual(calls,[['first',true],['second',true],['late',true]])
 assert.equal(first.matrixWorld.elements[12],42)
 assert.equal(second.matrixWorld.elements[13],17)
 calls.length=0
 scene.matrixAutoUpdate=false
 second.updateMatrixWorld=function(force){calls.push([this.name+' override',force])}
 scene.updateMatrixWorld()
 assert.deepEqual(calls,[['first',false],['second override',false],['late',false]])
 calls.length=0
 first.updateMatrixWorld=function(force){calls.push([this.name,force]);scene.remove(late)}
 scene.updateMatrixWorld(true)
 assert.deepEqual(calls,[['first',true],['second override',true]])
})

test('camera and skinned mesh hooks refresh their inverses after a parent moves',()=>{
 const root=new E.Group(),camera=new E.PerspectiveCamera(),actor=new E.SkinnedMesh()
 root.add(camera,actor)
 actor.position.set(1,2,3)
 camera.position.z=7
 for(const x of [3,-4,-4]){
  camera.matrixWorldInverse.elements.fill(0)
  actor.bindMatrixInverse.elements.fill(0)
  root.position.x=x
  root.updateMatrixWorld()
  assert.deepEqual(camera.matrixWorldInverse.elements,camera.matrixWorld.clone().invert().elements)
  assert.deepEqual(actor.bindMatrixInverse.elements,actor.matrixWorld.clone().invert().elements)
 }
})
