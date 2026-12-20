import test from 'node:test'
import assert from 'node:assert/strict'
import * as E from './index.mjs'

test('all rotation orders, parented nodes and general inverses round trip',()=>{
 for(const order of ['XYZ','XZY','YXZ','YZX','ZXY','ZYX']){
  const parent=new E.Group(),child=new E.Mesh(new E.BoxGeometry())
  parent.rotation.set(.3,.4,.7,order);parent.position.set(6,7,8)
  const q=parent.quaternion
  const e=new E.Euler().setFromQuaternion(q,order)
  assert.ok(new E.Quaternion().setFromEuler(e).angleTo(q)<1e-6)
  parent.add(child);child.position.set(1,-2,4);child.scale.set(2,.7,3)
  const a=new E.Vector3(1,.125,3)
  assert.ok(child.worldToLocal(child.localToWorld(a.clone())).distanceTo(a)<1e-10)
 }
})
test('ray hits, layer selection and cloned index updates stay independent',()=>{
 const camera=new E.PerspectiveCamera(),shape=new E.BoxGeometry(),mesh=new E.Mesh(shape)
 mesh.position.z=-4;mesh.updateMatrixWorld()
 const cast=new E.Raycaster()
 cast.setFromCamera(new E.Vector2(.03,.02),camera)
 assert.ok(cast.intersectObject(mesh)[0].distance<3.51)
 mesh.layers.set(4);assert.equal(cast.intersectObject(mesh).length,0)
 const copy=shape.clone()
 copy.index.array.fill(0);assert(shape.index.array.some(x=>x>0))
 const floor=new E.Box3(new E.Vector3(-1,-1,-1),new E.Vector3(1,1,1))
 assert(floor.intersectsTriangle(new E.Triangle(new E.Vector3(0,0,-7),new E.Vector3(0,0,9),new E.Vector3(3,3,0))))
})
test('normal, position, UV and index buffers cover every generated triangle',()=>{
 const path=new E.CatmullRomCurve3([new E.Vector3(),new E.Vector3(0,0,3),new E.Vector3(0,1,4)])
 const box=new E.RoundedBoxGeometry(3,2,1,2,.07)
 const shape=new E.Shape([[0,0],[4,0],[4,4],[0,4]].map(p=>new E.Vector2(...p)))
 shape.holes.push(new E.Path([[1,1],[1,3],[3,3],[3,1]].map(p=>new E.Vector2(...p))))
 const sheet=new E.ShapeGeometry(shape)
 assert.equal(sheet.index.count,24)
 for(const g of [box,sheet,new E.TubeGeometry(path,12,.2,6),new E.SphereGeometry(),new E.CylinderGeometry(),new E.IcosahedronGeometry(3,2),new E.ExtrudeGeometry(shape)]){
  const n=g.attributes.position.count
  assert(n>0&&(!g.index||g.index.array.every(v=>v<n)))
  for(const key of ['position','normal','uv']){
   const attr=g.attributes[key]
   assert.equal(attr.count,n);assert(attr.array.every(Number.isFinite))
  }
  g.computeBoundingSphere();assert(g.boundingSphere.radius>0)
 }
})
test('sampled cubic motion respects incoming and outgoing slopes',()=>{
 const m=new E.Group();m.name='arm'
 const values=[0,0,0, 0,0,0, 2,0,0, 0,0,0, 1,0,0, 0,0,0]
 const track=new E.VectorKeyframeTrack('arm.position',[0,2],values)
 track.interpolation='CUBICSPLINE'
 const mixer=new E.AnimationMixer(m)
 mixer.clipAction(new E.AnimationClip('clip',2,[track])).play()
 mixer.setTime(1)
 assert.equal(m.position.x,1)
})
test('HDR loader decodes a run and rejects truncated records',()=>{
 const head=new TextEncoder().encode('#?RADIANCE\nFORMAT=32-bit_rle_rgbe\n\n-Y 1 +X 8\n')
 const input=Uint8Array.from([...head,2,2,0,8,136,255,136,0,136,0,136,128])
 const loader=new E.HDRLoader()
 assert.deepEqual([...loader.parse(input.buffer).data.slice(0,4)],[15360,0,0,15360])
 assert.throws(()=>loader.parse(input.slice(0,-2).buffer))
})
