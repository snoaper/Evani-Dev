import test from 'node:test'
import assert from 'node:assert/strict'
import * as E from './index.mjs'
import {Surface} from './device.mjs'
import {Programs} from './programs.mjs'
import {Lights,lightBytes,writeLights} from './view.mjs'

function fixture(m=new E.MeshStandardMaterial()){
 const device={features:new Set(['float32-filterable']),createBindGroupLayout:x=>x,createPipelineLayout:x=>x,createShaderModule:x=>x}
 const r={device,options:{},shadowMap:{enabled:false},properties:{get:()=>({})},screen:()=>({formats:['rgba8unorm']}),
  clippingPlanes:[],streams:{describe:()=>({})}}
 const p=r.programs=new Programs(r,{material:s=>s})
 p.pipeline=program=>program
 const camera=new E.PerspectiveCamera(),scene=new E.Scene(),mesh=new E.Mesh(new E.BoxGeometry(),m)
 scene.add(mesh)
 const warm=()=>[...Surface.prototype.compile.call(r,mesh,camera,scene)][0]
 const find=(sunOnly,batch=false)=>p.find(mesh,m,mesh.geometry,{world:scene,screen:true,eye:camera,sunOnly},batch)
 return {r,p,m,camera,scene,warm,find}
}

test('zero through four directional lights use one stock shader and live counts',()=>{
 const {camera,p,scene,warm,find}=fixture()
 const stock=warm()
 assert.equal(find(true),stock)
 assert.doesNotMatch(stock.frag,/evReadLamp|evHorizon|evDome/)
 assert.match(stock.frag,/evLightCounts\.z/)
 assert.match(stock.frag,/evGGX\(/)
 const lights=new Lights(),data=new Float32Array(lightBytes/4)
 for(let i=0;i<5;i++){
  const sun=i===0?new E.SunLight():new E.DirectionalLight()
  sun.intensity=i*.25
  scene.add(sun)
  lights.pushLight(sun)
  assert.equal(lights.sunOnly,true)
  writeLights(data,0,lights,camera,scene,false)
  assert.equal(data[58],Math.min(i+1,4))
  assert.equal(warm(),stock)
  sun.visible=false
  assert.equal(warm(),stock)
  sun.visible=true
 }
 assert.equal(p.cache.size,1)
})

test('camera layers, overrides and disabled local lights prewarm the right path without intensity churn',()=>{
 const {camera,p,scene,m,warm,find}=fixture()
 const stock=warm(),group=new E.Group(),lights=new Lights()
 scene.add(group)
 for(const lamp of [new E.AmbientLight(),new E.HemisphereLight(),new E.PointLight(),new E.SpotLight()]){
  group.add(lamp)
  lamp.intensity=0
  lights.pushLight(lamp)
  assert.equal(lights.sunOnly,false)
  lights.init()
  assert.equal(lights.sunOnly,true)
  group.visible=false
  assert.equal(warm(),stock)
  group.visible=true
  lamp.layers.set(3)
  assert.equal(warm(),stock)
  camera.layers.enable(3)
  const general=warm()
  assert.equal(general,find(false))
  assert.match(general.frag,/evReadLamp/)
  assert.match(general.frag,/evHorizon/)
  lamp.intensity=1
  assert.equal(warm(),general)
  camera.layers.disable(3)
  group.remove(lamp)
 }
 scene.overrideMaterial=m
 assert.equal(warm(),find(false))
 scene.overrideMaterial=null
 assert.equal(warm(),stock)
 assert.equal(p.cache.size,2)
})

test('directional cache preserves batch keys, high UV bits, authored hooks, probes and shadows',()=>{
 const ao=new E.Texture()
 ao.channel=3
 ao.offset.set(.1,.2)
 const {m,r,scene,find}=fixture(new E.MeshPhysicalMaterial({aoMap:ao,clearcoat:1}))
 const direct=find(true),batch=find(true,true)
 assert.notEqual(batch,direct)
 assert.notEqual(batch,find(false,true))
 assert.notEqual(direct,find(false))
 assert.match(direct.vert,/uv3/)
 assert.match(direct.frag,/clearcoatRoughness/)
 ao.channel=0
 assert.notEqual(find(true),direct)
 ao.channel=3
 assert.equal(find(true),direct)
 r.shadowMap.enabled=true
 scene.environment=new E.Texture()
 const probe=find(true)
 assert.match(probe.frag,/evVisibility\(/)
 assert.match(probe.frag,/evSkyUV\(normal\)/)
 assert.doesNotMatch(probe.frag,/evReadLamp|evHorizon/)
 assert.deepEqual(probe.textures.map(t=>t.name),['evAtlas','evProbe','aoMap'])
 m.onBeforeCompile=s=>{s.fragmentShader+='\n// custom lighting'}
 m.needsUpdate=true
 const authored=find(true)
 assert.equal(authored,find(false))
 assert.match(authored.frag,/directionalLights\[4\]/)
 assert.match(authored.frag,/evReadLamp/)
 assert.match(authored.frag,/evHorizon/)
})
