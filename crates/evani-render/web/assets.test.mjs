import test from 'node:test'
import assert from 'node:assert/strict'
import * as E from './index.mjs'
import {sharedOrm} from './shading.mjs'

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

// One embedded image and a triangle with four distinct UV streams. Stub only
// the browser image decoder so the loader and material assignments run normally.
async function loadSurfaces(materials,loader=new E.GLTFLoader()){
 const payload=new Float32Array(34)
 payload.set([0,0,0,1,0,0,0,1,0])
 const attributes={POSITION:0}
 const accessors=[{bufferView:0,componentType:5126,count:3,type:'VEC3',min:[0,0,0],max:[1,1,0]}]
 for(let i=0;i<4;i++){
  payload.set([i,0,i+1,0,i,1],9+6*i)
  attributes['TEXCOORD_'+i]=accessors.length
  accessors.push({bufferView:0,byteOffset:36+24*i,componentType:5126,count:3,type:'VEC2'})
 }
 const json=new TextEncoder().encode(JSON.stringify({
  asset:{version:'2.0'},extensionsUsed:['KHR_texture_transform'],
  buffers:[{byteLength:payload.byteLength}],bufferViews:[{buffer:0,byteLength:132},{buffer:0,byteOffset:132,byteLength:4}],
  accessors,images:[{bufferView:1,mimeType:'image/png'}],samplers:[{wrapS:33071}],
  textures:[{source:0},{source:0,sampler:0}],materials,
  meshes:materials.map((_,material)=>({primitives:[{attributes,material}]})),
  nodes:materials.map((_,mesh)=>({mesh})),scenes:[{nodes:materials.map((_,i)=>i)}]
 }))
 const n=(json.length+3)&~3,bytes=new Uint8Array(28+n+payload.byteLength)
 new Uint32Array(bytes.buffer,0,5).set([0x46546c67,2,bytes.length,n,0x4e4f534a])
 bytes.fill(32,20,20+n);bytes.set(json,20)
 new Uint32Array(bytes.buffer,20+n,2).set([payload.byteLength,0x004e4942])
 bytes.set(new Uint8Array(payload.buffer),28+n)
 let decoded=0
 loader.decodeImage=()=>{decoded++;return {width:4,height:4}}
 const {scene}=await loader.parseAsync(bytes)
 assert.equal(decoded,1)
 return scene.children
}
const transformed=(x,texCoord=0)=>({index:0,texCoord,extensions:{KHR_texture_transform:x}})
const orm=(mr,ao)=>({pbrMetallicRoughness:{metallicRoughnessTexture:mr},occlusionTexture:ao})

test('GLB references keep their own UV channel and transform overrides across materials',async()=>{
 const [a,b]=await loadSurfaces([
  {...orm({index:0,texCoord:1},{index:0,texCoord:3}),normalTexture:{index:0}},
  {normalTexture:transformed({texCoord:2},1),occlusionTexture:transformed({texCoord:0},3)}
 ])
 const m=a.material
 assert.deepEqual([m.normalMap.channel,m.roughnessMap.channel,m.aoMap.channel,b.material.normalMap.channel,b.material.aoMap.channel],[0,1,3,2,0])
 assert.equal(sharedOrm(m),1)
 const {uv,uv1,uv2,uv3}=a.geometry.attributes
 assert.deepEqual([uv,uv1,uv2,uv3].map(attr=>attr.getX(0)),[0,1,2,3])
 assert.equal(m.normalMap.image,m.aoMap.image)
 assert.notEqual(m.normalMap,m.aoMap)
})

test('GLB color and data uses share decoded pixels without changing each other',async()=>{
 const ref={index:0},loader=new E.GLTFLoader()
 const [a,b,c]=await loadSurfaces([
  {normalTexture:ref},
  {pbrMetallicRoughness:{baseColorTexture:ref},emissiveTexture:ref},
  orm(ref,ref)
 ],loader)
 const normal=a.material.normalMap,color=b.material.map,data=c.material.aoMap
 assert.equal(color.colorSpace,E.SRGBColorSpace)
 assert.equal(b.material.emissiveMap,color)
 assert.equal(normal.colorSpace,E.NoColorSpace)
 assert.equal(data.colorSpace,E.NoColorSpace)
 assert.equal(data.image,color.image)
 assert.notEqual(data,color)
 color.offset.set(.2,.3)
 assert.equal(data.offset.x,0)
 let disposed=0
 data.addEventListener('dispose',()=>disposed++)
 color.dispose()
 assert.equal(disposed,0)
 data.dispose()
 assert.equal(disposed,1)
 const [next]=await loadSurfaces([orm(ref,ref)],loader)
 assert.notEqual(next.material.aoMap,data)
 assert.notEqual(next.material.aoMap.image,data.image)
})

test('GLB packed ORM reuses equivalent KHR transforms and stays editable',async()=>{
 const transform={rotation:Math.PI/2,scale:[2,3],offset:[.25,.5]}
 const a=transformed({...transform,texCoord:1},2),b=transformed(transform,1)
 const [rotated,defaults]=await loadSurfaces([
  orm(a,{...b,strength:.4}),orm({index:0},transformed({offset:[0,0],rotation:0,scale:[1,1]}))
 ])
 const m=rotated.material,t=m.roughnessMap
 assert.equal(sharedOrm(m),2)
 assert.equal(sharedOrm(defaults.material),2)
 assert.equal(m.aoMapIntensity,.4)
 assert.equal(t.channel,1)
 assert.equal(t.flipY,false)
 assert(t.version>0)
 const point=tex=>new E.Vector2(.5,.25).applyMatrix3(tex.matrix)
 assert(point(t).distanceTo(new E.Vector2(1,-.5))<1e-8)
 m.aoMap=t.clone()
 m.aoMap.repeat.set(3,4);m.aoMap.updateMatrix()
 assert.equal(sharedOrm(m),1)
 assert(point(m.aoMap).distanceTo(new E.Vector2(1.25,-1))<1e-8)
 assert(point(t).distanceTo(new E.Vector2(1,-.5))<1e-8)
})

test('GLB packed ORM keeps distinct offsets, scales, rotations and samplers separate',async()=>{
 const variants=[transformed({offset:[0,.1]}),transformed({scale:[0,1]}),transformed({rotation:.1}),{index:1}]
 const meshes=await loadSurfaces(variants.map(ao=>orm({index:0},ao)))
 for(const {material:m} of meshes){
  assert.equal(sharedOrm(m),1)
  assert.equal(m.roughnessMap.image,m.aoMap.image)
 }
 const [offset,scale,rotation,sampler]=meshes.map(o=>o.material.aoMap)
 assert.equal(offset.offset.y,.1)
 assert.equal(scale.repeat.x,0)
 assert.equal(rotation.rotation,.1)
 assert.equal(sampler.wrapS,E.ClampToEdgeWrapping)
 assert.equal(meshes[3].material.roughnessMap.wrapS,E.RepeatWrapping)
})
