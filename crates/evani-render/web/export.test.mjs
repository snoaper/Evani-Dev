import test from 'node:test'
import assert from 'node:assert/strict'
import * as E from './index.mjs'
import {GLTFExporter} from './export.mjs'
import {surfaceNet} from './field.mjs'

test('binary exports retain distinct nodes, affine transforms, vertex streams and morph weights',async()=>{
 const root=new E.Group(),g=new E.BoxGeometry(1,2,3),m=new E.MeshStandardMaterial({color:0x1eacdc,metalness:.8,roughness:.5})
 g.morphAttributes.position=[g.attributes.position.clone(),g.attributes.position.clone()]
 g.morphAttributes.position[0].name='open';g.morphAttributes.position[1].name='fold'
 const a=new E.Mesh(g,m);a.name='doors';a.position.set(1,2,3);root.add(a)
 const b=a.clone();root.add(b)
 const tracks=[new E.NumberKeyframeTrack(a.uuid+'.morphTargetInfluences',[0,1],[0,1,1,0]),new E.VectorKeyframeTrack(b.uuid+'.position',[0,1],[1,2,3,7,2,1])]
 const clip=new E.AnimationClip('drive',1,tracks)
 const bytes=await new GLTFExporter().parseAsync(root,{binary:true,animations:[clip]})
 const result=await new E.GLTFLoader().parseAsync(bytes)
 const [left,right]=result.scene.children[0].children
 assert.notEqual(left.name,right.name)
 assert.equal(left.material,right.material)
 assert.equal(left.material.color.getHex(),0x1eacdc)
 assert.deepEqual(left.geometry.index.array,g.index.array)
 assert.equal(left.morphTargetDictionary.open,0)
 const mixer=new E.AnimationMixer(result.scene)
 mixer.clipAction(result.animations[0]).play()
 mixer.setTime(.25)
 assert.deepEqual(left.morphTargetInfluences,[.25,.75])
 assert.deepEqual(right.position.toArray(),[2.5,2,2.5])
})

test('closed field output is finite, outward facing and joins across slices',()=>{
 const n=28,field=new Float32Array(n**3)
 for(let z=0;z<n;z++)for(let y=0;y<n;y++)for(let x=0;x<n;x++)field[x+n*(y+n*z)]=8.25-Math.hypot(x-14,y-14,z-14)
 const g=surfaceNet(field,n),x=new E.Vector3(),v=new E.Vector3(),p=g.attributes.position
 assert(g.index.count>3000)
 for(let i=0;i<p.count;i++){
  x.fromBufferAttribute(p,i);v.fromBufferAttribute(g.attributes.normal,i)
  assert(x.dot(v)>.52)
 }
 const edges=new Map()
 for(let i=0;i<g.index.count;i+=3)for(let k=0;k<3;k++){
  const a=g.index.array[i+k],b=g.index.array[i+(k+1)%3]
  const key=Math.min(a,b)*p.count+Math.max(a,b)
  edges.set(key,(edges.get(key)??0)+1)
 }
 assert([...edges.values()].every(n=>n===2))
})
