import test from 'node:test'
import assert from 'node:assert/strict'
import {BufferGeometry,Float32BufferAttribute} from './buffers.mjs'
import {Mesh,PerspectiveCamera,Scene} from './nodes.mjs'
import {MeshStandardMaterial,DataTexture,RGFormat,BackSide,DoubleSide} from './surfaces.mjs'
import {Programs} from './programs.mjs'
import {writeDraw} from './view.mjs'

// Inspect the actual material cache, GLSL input and parameter writes on CPU.
function fixture(){
 const renderer={options:{},properties:{get:()=>({})},device:{features:new Set(['float32-filterable']),
  createShaderModule:v=>v,createBindGroupLayout:v=>v,createPipelineLayout:v=>v}}
 const view={eye:new PerspectiveCamera(),world:new Scene()}
 const programs=new Programs(renderer,{material:code=>code})
 const normalMap=new DataTexture(new Uint8Array([128,128,255,255]))
 const m=new MeshStandardMaterial({normalMap,roughness:.695,metalness:0})
 m.normalScale.set(.66,.66)
 const mesh=tangent=>{
  const g=new BufferGeometry()
  g.setAttribute('position',new Float32BufferAttribute([0,0,0],3))
  g.setAttribute('normal',new Float32BufferAttribute([0,0,1],3))
  g.setAttribute('uv',new Float32BufferAttribute([1/128,1/128],2))
  if(tangent)g.setAttribute('tangent',new Float32BufferAttribute([1,0,0,-1],4))
  return new Mesh(g,m)
 }
 const find=o=>programs.find(o,m,o.geometry,view)
 function draw(o,p,uniforms=p.uniforms){
  const data=new ArrayBuffer(p.pack.bytes)
  const arena={floats:new Float32Array(data),ints:new Int32Array(data),uints:new Uint32Array(data)}
  writeDraw(arena,0,p.pack,uniforms,o,m,view,renderer)
  return name=>{
   const f=p.pack.fields.find(f=>f.name===name)
   return Array.from(arena.floats.subarray(f.offset,f.offset+f.stride),x=>x+0)
  }
 }
 return {m,mesh,find,draw}
}

test('sharing a material preserves signed tangents and derivative fallback in both cache orders',()=>{
 for(const first of [true,false]){
  const {m,mesh,find}=fixture()
  const a=mesh(first),b=mesh(!first)
  const pa=find(a),pb=find(b)
  assert.notEqual(pa.id,pb.id)
  assert.equal(find(a),pa)
  assert.equal(find(b),pb)
  const [authored,derived]=first?[pa,pb]:[pb,pa]
  assert.match(authored.vert,/cross\(vNormal,vTangent\)\*tangent\.w/)
  assert.match(authored.frag,/normalize\(vBitangent\)/)
  assert.doesNotMatch(authored.frag,/dFdx\(vNormalMapUv\)/)
  assert.match(derived.frag,/dFdx\(vNormalMapUv\)/)
  assert(!derived.attributes.some(a=>a.name==='tangent'))
  m.flatShading=true
  assert.match(find(a).frag,/dFdx\(vNormalMapUv\)/)
  assert.equal(find(a),find(b))
  m.flatShading=false
  m.normalMap=null
  assert.equal(find(a),find(b))
  assert(!find(a).textures.some(t=>t.name==='normalMap'))
 }
})

test('normal UV transform follows the live texture independently of colour and explicit uniform overrides',()=>{
 const {m,mesh,find,draw}=fixture(),o=mesh(true)
 m.map=new DataTexture()
 m.normalMap.repeat.set(2,4)
 m.normalMap.offset.set(.125,.375)
 const p=find(o),read=draw(o,p)
 assert.deepEqual(read('normalMapTransform'),[2,0,0,0,0,4,0,0,.125,.375,1,0])
 assert.deepEqual(read('mapTransform'),[1,0,0,0,0,1,0,0,0,0,1,0])
 assert.deepEqual(read('normalScale'),[Math.fround(.66),Math.fround(.66)])
 m.normalMap.offset.set(.25,.5)
 assert.deepEqual(draw(o,p)('normalMapTransform').slice(8,10),[.25,.5])
 m.normalMap.matrixAutoUpdate=false
 m.normalMap.offset.set(1,1)
 assert.deepEqual(draw(o,p)('normalMapTransform').slice(8,10),[.25,.5])
 const custom={normalMapTransform:{value:m.map.matrix},normalScale:{value:[.25,.5]}}
 assert.deepEqual(draw(o,p,custom)('normalMapTransform'),read('mapTransform'))
 m.normalMap=new DataTexture()
 m.normalScale.set(.5,.75)
 assert.equal(find(o),p)
 assert.deepEqual(draw(o,p)('normalMapTransform'),read('mapTransform'))
 m.side=BackSide
 const back=find(o)
 assert.deepEqual(draw(o,back)('normalScale'),[-.5,-.75])
 assert.deepEqual(draw(o,back,custom)('normalScale'),[.25,.5])
 assert.deepEqual(m.normalScale.toArray(),[.5,.75])
 m.side=DoubleSide
 assert.match(find(o).frag,/evBump\.xy\*=faceDirection/)
 assert.deepEqual(draw(o,find(o))('normalScale'),[.5,.75])
})

test('alternate UV streams, data encoding and object space select distinct shader variants',()=>{
 const {m,mesh,find}=fixture(),o=mesh(true),g=o.geometry
 m.map=new DataTexture()
 const first=find(o)
 g.setAttribute('uv1',g.attributes.uv.clone())
 g.setAttribute('uv2',g.attributes.uv.clone())
 m.normalMap.channel=1
 const second=find(o)
 assert.notEqual(first.id,second.id)
 assert.match(second.vert,/normalMapTransform\*vec3\(uv1,/)
 m.map.channel=2
 const third=find(o)
 assert.notEqual(second.id,third.id)
 assert.match(third.vert,/mapTransform\*vec3\(uv2,/)
 m.normalMap.format=RGFormat
 assert.match(find(o).frag,/evBump\.z=sqrt/)
 m.normalMapType=1
 const object=find(o)
 assert(!object.attributes.some(a=>a.name==='tangent'))
 assert.match(object.frag,/normalize\(normalMatrix\*evBump\)/)
})
