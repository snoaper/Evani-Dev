import test from 'node:test'
import assert from 'node:assert/strict'
import {readFile} from 'node:fs/promises'
import * as E from './index.mjs'
import {Surface} from './device.mjs'
import {Programs} from './programs.mjs'
import {compilePair} from './compile.mjs'
import {specialize,hemiLimit,maxLamps} from './shading.mjs'
import {Lights,lightBytes,writeLights} from './view.mjs'

const almost=(a,b)=>assert(Math.abs(a-b)<2e-5, a+' != '+b)
const rgb=['r','g','b']
const start=12
const tail=i=>start+104+16*i+13
function write(lights,camera,data=new Float32Array(start+lightBytes/4+4).fill(-1)){
 camera.updateMatrixWorld()
 writeLights(data,start,lights,camera,new E.Scene(),false,{sharedProjection:camera.projectionMatrix})
 return data
}

test('AmbientLight adds uniform radiance to both hemispheres and resets between views',()=>{
 const camera=new E.PerspectiveCamera(),lights=new Lights()
 const a=new E.AmbientLight(0xff0000,2),b=a.clone()
 assert.equal(a.type,'AmbientLight')
 assert(a.isAmbientLight&&a.isLight&&b.isAmbientLight)
 assert.equal(b.intensity,2)
 b.color.set(0x0000ff)
 lights.pushLight(a);lights.pushLight(b)
 const data=write(lights,camera)
 const dome=()=>[...data.slice(start+63,start+71)]
 assert.deepEqual(dome(),[1,2,0,2,0,2,0,2])
 const h=new E.HemisphereLight(0x00ff00,0x0000ff,.5)
 h.updateMatrixWorld()
 lights.pushLight(h);b.intensity=0
 write(lights,camera,data)
 assert.deepEqual(dome(),[1,2,.5,0,0,2,0,.5])
 lights.init()
 write(lights,camera,data)
 assert.deepEqual(dome(),[0,0,0,0,0,0,0,0])
})

test('independent axes preserve diffuse irradiance and all 64 spot penumbras through overflow',()=>{
 const camera=new E.PerspectiveCamera()
 camera.rotation.set(.16,-.52,.04)
 const lights=new Lights(),ambient=new E.AmbientLight(0x4080cc,.4)
 lights.pushLight(ambient)
 for(let i=0;i<maxLamps;i++){
  const lamp=new E.SpotLight(0xffa780,1+i/64,10+i,.5,i/64,2)
  lamp.position.set(i,1,3)
  lamp.updateMatrixWorld()
  lights.pushLight(lamp)
 }
 const normals=[new E.Vector3(1,0,0),new E.Vector3(-1,0,0),new E.Vector3(.5,.4,.7).normalize()]
 const rows=tail(maxLamps-4)
 for(let i=0;i<hemiLimit+8;i++){
  const h=new E.HemisphereLight(i%2?0xa000ff:0x00a044,0x4084be,i>hemiLimit?1.5:.25)
  h.position.set(Math.sin(i),Math.cos(i),.3)
  h.updateMatrixWorld()
  lights.pushLight(h)
  if(![2,hemiLimit,hemiLimit+8].includes(i+1))continue
  const data=write(lights,camera)
  assert.equal(data[start+63],i+1)
  assert.equal(data[start+57],maxLamps)
  for(const [j,l] of lights.spots.entries()){
   almost(data[tail(j)-1],Math.cos(l.angle*(1-l.penumbra)))
   almost(data[tail(j)-2],Math.cos(l.angle))
   assert.equal(data[tail(j)-10],l.distance)
  }
  for(const n of normals){
   for(const [k,c] of rgb.entries()){
    let sum=ambient.color[c]*ambient.intensity
    for(const [j,l] of lights.hemis.entries()){
     const axis=l.position.clone().transformDirection(camera.matrixWorldInverse)
     const w=.5+.5*axis.dot(n)
     sum+=(w*l.color[c]+(1-w)*l.groundColor[c])*l.intensity
     if(j>0&&j<hemiLimit){
      const offset=tail(3*(j-1))
      almost(data[offset+k],axis.getComponent(k))
      almost(data[offset+16+k],l.color[c]*l.intensity)
      almost(data[offset+32+k],l.groundColor[c]*l.intensity)
     }
    }
    const p=rows+k
    almost(data[p]+n.x*data[p+16]+n.y*data[p+32]+n.z*data[p+48],sum)
   }
  }
  const projection=start+lightBytes/4-16
  assert.deepEqual(data.slice(projection,projection+16),new Float32Array(camera.projectionMatrix.elements))
  assert(data.slice(0,start).every(x=>x===-1)&&data.slice(projection+16).every(x=>x===-1))
  lights.hemis.reverse()
  assert.deepEqual(write(lights,camera).slice(rows,rows+3),data.slice(rows,rows+3))
  lights.hemis.reverse()
 }
 const data=write(lights,camera)
 for(const h of lights.hemis)h.intensity=0
 write(lights,camera,data)
 assert.equal(data[start+63],1)
 almost(data[rows],ambient.color.r*ambient.intensity)
 for(const j of [16,32,48])assert.deepEqual([...data.slice(rows+j,rows+j+3)],[0,0,0])
 ambient.intensity=0
 write(lights,camera,data)
 assert.equal(data[start+63],0)
})

test('prewarming respects a separate scene, visibility and camera layers with just two lighting variants',()=>{
 const device={features:new Set(['float32-filterable']),createBindGroupLayout:x=>x,createPipelineLayout:x=>x,createShaderModule:x=>x}
 const r={device,options:{},properties:{get:()=>({})},screen:()=>({formats:['rgba8unorm']}),
  clippingPlanes:[],streams:{describe:()=>({})}}
 const programs=r.programs=new Programs(r,{material:s=>s})
 programs.pipeline=p=>p
 const camera=new E.PerspectiveCamera(),world=new E.Scene(),group=new E.Group()
 const a=new E.HemisphereLight(),b=new E.HemisphereLight()
 const material=new E.MeshPhysicalMaterial({normalMap:new E.Texture(),clearcoat:1})
 const mesh=new E.Mesh(new E.BoxGeometry(),material)
 world.add(mesh,a,group,new E.AmbientLight())
 group.add(b)
 const warm=()=>[...Surface.prototype.compile.call(r,mesh,camera,world)][0]
 group.visible=false
 const single=warm()
 assert.doesNotMatch(single.frag,/evHorizonWeight/)
 group.visible=true;b.layers.set(2)
 assert.equal(warm(),single)
 camera.layers.enable(2)
 const multi=warm()
 assert.match(multi.frag,/evHorizonWeight/)
 assert.deepEqual(multi.pack,single.pack)
 assert.deepEqual(multi.textures,single.textures)
 b.intensity=0
 assert.equal(warm(),multi)
 b.visible=false
 assert.equal(warm(),single)
 assert.equal(programs.cache.size,2)
})

test('translated multi-hemisphere clearcoat and authored layers keep existing bindings',async t=>{
 let api
 try{api=await import('../../../target/browser-material/evani_web_shaders.js')}
 catch(e){if(e.code!=='ERR_MODULE_NOT_FOUND')throw e;t.skip('build the browser material tool to test WASM translation');return}
 api.initSync({module:await readFile(new URL('../../../target/browser-material/evani_web_shaders_bg.wasm',import.meta.url))})
 for(const m of [new E.MeshLambertMaterial(),new E.MeshStandardMaterial(),new E.MeshPhysicalMaterial({clearcoat:1})]){
  const mesh=new E.Mesh(new E.BoxGeometry(),m)
  if(m.isMeshPhysicalMaterial)m.onBeforeCompile=s=>{s.fragmentShader+='\n// authored'}
  const build=multiHemi=>{
   const config={screen:true,environment:true,shadows:true,tiled:true,multiHemi}
   return compilePair(api,specialize(m,mesh,mesh.geometry,config),config)
  }
  const one=build(false),multi=build(true)
  assert.equal(multi.vert,one.vert)
  assert.deepEqual(multi.textures,one.textures)
  assert.deepEqual(multi.pack,one.pack)
  assert.match(multi.frag,/evIrradiance/)
  assert.equal(multi.frag.includes('evHorizonWeight'),!m.isMeshLambertMaterial)
 }
})
