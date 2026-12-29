import test from 'node:test'
import assert from 'node:assert/strict'
import {readFile} from 'node:fs/promises'
import {Mesh} from './nodes.mjs'
import {BoxGeometry} from './primitives.mjs'
import {Float32BufferAttribute} from './buffers.mjs'
import {MeshStandardMaterial,Texture,DoubleSide} from './surfaces.mjs'
import {specialize} from './shading.mjs'
import {compilePair} from './compile.mjs'

function pair(batch,kind,api={material:source=>source}){
 const g=new BoxGeometry(),normalMap=new Texture()
 const m=new MeshStandardMaterial({normalMap,side:DoubleSide,normalMapType:kind==='object'?1:0})
 if(kind!=='derived')g.setAttribute('tangent',new Float32BufferAttribute(new Float32Array(g.attributes.position.count*4),4))
 const settings={screen:true,sunOnly:true,batch}
 return compilePair(api,specialize(m,new Mesh(g,m),g,settings),settings)
}

test('object-space maps use a per-mesh normal matrix in batched fragments',()=>{
 const direct=pair(false,'object')
 assert.ok(direct.pack.fields.some(f=>f.name==='normalMatrix'))
 for(const batch of [true,'paint']){
  const p=pair(batch,'object')
  assert.ok(!p.pack.fields.some(f=>f.name==='normalMatrix'))
  assert.ok(p.attributes.some(a=>a.name==='normalMatrix'&&a.perObject&&a.size===9))
  assert.equal(p.interstage,direct.interstage+3+(batch==='paint'?2:0))
  const columns=[...p.vert.matchAll(/flat out vec3 (evVary\d+);/g)]
  assert.equal(columns.length,3)
  for(const [i,[,name]] of columns.entries()){
   assert.ok(p.vert.includes(name+'=normalMatrix['+i+'];'))
   assert.ok(p.frag.includes('flat in vec3 '+name+';'))
   assert.ok(p.frag.includes('normalMatrix['+i+']='+name+';'))
  }
  assert.match(p.frag,/normalMatrix\*evBump/)
  assert.equal(p.frag.includes('diffuse=evAlbedoRough.xyz;'),batch==='paint')
 }
})

test('tangent-space and derivative maps need no extra matrix varyings',()=>{
 for(const kind of ['tangent','derived'])for(const batch of [true,'paint']){
  const p=pair(batch,kind)
  assert.equal(p.interstage,pair(false,kind).interstage+(batch==='paint'?2:0))
  assert.equal(p.attributes.some(a=>a.name==='tangent'&&a.type==='vec4'),kind==='tangent')
  assert.ok(p.pack.fields.some(f=>f.name==='normalScale'&&f.type==='vec2'))
  assert.doesNotMatch(p.frag,/\bnormalMatrix\b/)
 }
})

test('WASM translates all three normal-map paths with batched transforms and paint',async t=>{
 let api
 try{api=await import('../../../target/browser-material/evani_web_shaders.js')}
 catch(e){if(e.code!=='ERR_MODULE_NOT_FOUND')throw e;t.skip('Build evani-web-shaders to run WGSL translation tests');return}
 api.initSync({module:await readFile(new URL('../../../target/browser-material/evani_web_shaders_bg.wasm',import.meta.url))})
 for(const batch of [true,'paint'])for(const kind of ['object','tangent','derived']){
  const p=pair(batch,kind,api)
  assert.match(p.vert,/@vertex/)
  assert.match(p.frag,/@fragment/)
 }
})
