import test from 'node:test'
import assert from 'node:assert/strict'
import {readFile} from 'node:fs/promises'
import * as E from './index.mjs'
import {Programs} from './programs.mjs'
import {compilePair} from './compile.mjs'
import {specialize} from './shading.mjs'
import {Lights,lightBytes,writeDraw,writeLights} from './view.mjs'

// Inspect the linked shader and the actual parameter layout even on machines
// without the optional WASM compiler. The final test runs translation too.
const inspect={material:source=>source}
function pair(m,options={},o=new E.Mesh(new E.BoxGeometry(),m),api=inspect){
 const settings={screen:true,environment:false,shadows:false,...options}
 return compilePair(api,specialize(m,o,o.geometry,settings),settings)
}
const names=entries=>entries.map(e=>e.name)
function programCache(settings={}){
 const device={features:new Set(['float32-filterable']),createBindGroupLayout:x=>x,createPipelineLayout:x=>x,createShaderModule:x=>x}
 return new Programs({device,properties:{get:()=>({})},...settings},inspect)
}

test('stock surfaces omit unused streams, uniforms and varyings while keeping cutout and skinning inputs',()=>{
 const basic=pair(new E.MeshBasicMaterial())
 assert.deepEqual(names(basic.attributes),['position'])
 assert.equal(basic.interstage,0)
 assert(!names(basic.pack.fields).includes('toneMappingExposure'))
 const plain=pair(new E.MeshStandardMaterial())
 assert.deepEqual(names(plain.attributes),['position','normal'])
 assert.equal(plain.interstage,2)
 assert(plain.pack.bytes<=256)
 assert.deepEqual(plain.textures,[])
 assert.match(plain.frag,/evDome\*material\.diffuse/)
 assert.doesNotMatch(plain.frag,/evSky|evVisibility|directionalLights\[/)

 const m=new E.MeshDepthMaterial({alphaTest:.3,alphaMap:new E.Texture(),vertexColors:true})
 const o=new E.Mesh(new E.BoxGeometry(),m)
 o.geometry.setAttribute('color',new E.Float32BufferAttribute([1,1,1,.5],4))
 const cutout=pair(m,{depthOnly:true,screen:false},o)
 assert.deepEqual(names(cutout.attributes),['position','uv','color'])
 assert.deepEqual(names(cutout.textures),['alphaMap'])
 assert.match(cutout.frag,/diffuseColor\.a<alphaTest\)discard/)
 const skinned=pair(m,{depthOnly:true,screen:false},new E.SkinnedMesh(o.geometry,m))
 assert.match(skinned.vert,/evPose\*vec4\(transformed/)
 assert(names(skinned.pack.fields).includes('evBones'))
})

test('material cache tracks probe, shadow, surface orientation and packed maps across live edits',()=>{
 const r={shadowMap:{enabled:false}},programs=programCache(r)
 const orm=new E.Texture({width:4,height:4})
 const m=new E.MeshStandardMaterial({roughnessMap:orm,metalnessMap:orm,aoMap:orm})
 const o=new E.Mesh(new E.BoxGeometry(),m),v={world:new E.Scene(),screen:true}
 const find=()=>programs.find(o,m,o.geometry,v)
 const packed=find()
 assert.deepEqual(names(packed.textures),['roughnessMap'])
 assert.equal(packed.frag.match(/texture\(sampler2D\(/g).length,1)
 assert.match(packed.frag,/roughness\*evORM\.g/)
 assert.match(packed.frag,/metalness\*evORM\.b/)
 assert.match(packed.frag,/mix\(1\.,evORM\.r,aoMapIntensity\)/)
 m.aoMap=orm.clone()
 m.aoMap.channel=1
 m.aoMap.repeat.set(2,3)
 assert.equal(m.aoMap.image,orm.image)
 assert.deepEqual(names(find().textures),['roughnessMap','aoMap'])
 m.metalnessMap=orm.clone()
 m.metalnessMap.magFilter=E.NearestFilter
 assert.deepEqual(names(find().textures),['roughnessMap','metalnessMap','aoMap'])
 m.metalnessMap=m.aoMap=orm
 assert.equal(find(),packed)
 v.world.environment=new E.Texture()
 const withProbe=find()
 assert.deepEqual(names(withProbe.textures),['evProbe','roughnessMap'])
 assert.match(withProbe.frag,/evSkyUV\(normal\),8\./)
 assert.match(withProbe.frag,/evSky\(evReflection,material\.rough\*7\./)
 v.world.environment=new E.Texture()
 assert.equal(find(),withProbe)
 r.shadowMap.enabled=true
 assert.deepEqual(names(find().textures),['evAtlas','evProbe','roughnessMap'])
 v.world.environment=null
 assert.deepEqual(names(find().textures),['evAtlas','roughnessMap'])
 m.flatShading=true
 assert.match(find().frag,/normalize\(cross\(dFdx\(vViewPosition\)/)
 m.flatShading=false
 r.shadowMap.enabled=false
 assert.equal(find(),packed)
})

test('independent UV sets, derivative frames and live transforms survive packing and material reuse',()=>{
 const map=new E.Texture(),normalMap=new E.Texture(),orm=new E.Texture(),emissiveMap=new E.Texture()
 const m=new E.MeshStandardMaterial({map,normalMap,roughnessMap:orm,metalnessMap:orm,aoMap:orm,emissiveMap})
 const o=new E.Mesh(new E.PlaneGeometry(2,2),m)
 const v={eye:new E.PerspectiveCamera(),world:new E.Scene(),screen:true}
 const programs=programCache(),find=()=>programs.find(o,m,o.geometry,v)
 const ordinary=find()
 assert.equal(ordinary.interstage,3)
 assert(!ordinary.pack.fields.some(f=>f.uvMap||f.name==='mapTransform'))
 for(const name of ['uv1','uv2','uv3'])o.geometry.setAttribute(name,o.geometry.attributes.uv.clone())
 normalMap.channel=1
 normalMap.repeat.set(2,3)
 orm.channel=2
 emissiveMap.channel=3
 const shifted=find()
 assert.deepEqual(names(shifted.attributes).sort(),['normal','position','uv','uv1','uv2','uv3'])
 assert.deepEqual(names(shifted.textures),['map','normalMap','roughnessMap','emissiveMap'])
 assert.match(shifted.vert,/evST_normalMap=\(evUV_normalMap\*vec3\(uv1,1\.\)\)\.xy/)
 assert.match(shifted.frag,/dFdx\(evST_normalMap\),evT2=-dFdy\(evST_normalMap\)/)
 assert.match(shifted.frag,/evSampler_normalMap\),evST_normalMap/)
 assert.match(shifted.frag,/evSampler_roughnessMap\),evST_uv2/)
 assert.match(shifted.frag,/evSampler_emissiveMap\),evST_uv3/)
 assert.match(shifted.frag,/indirectSpecular\*=clamp\(bias\+gain\*material\.f0/)
 const field=shifted.pack.fields.find(f=>f.uvMap==='normalMap')
 const arena={floats:new Float32Array(shifted.pack.bytes/4)}
 const matrix=()=>{
  assert.equal(find(),shifted)
  writeDraw(arena,0,shifted.pack,shifted.uniforms,o,m,v,{})
  return [0,1,4,5,8,9].map(i=>arena.floats[field.offset+i]).map(x=>Math.abs(x)<1.e-6?0:x)
 }
 assert.deepEqual(matrix(),[2,0,0,3,0,0])
 normalMap.rotation=Math.PI/2
 normalMap.offset.set(.125,.375)
 assert.deepEqual(matrix(),[0,-3,2,0,.125,.375])
 normalMap.matrixAutoUpdate=false
 normalMap.matrix.setUvTransform(.5,.75,1,1,0,0,0)
 assert.deepEqual(matrix(),[1,0,0,1,.5,.75])
 m.aoMap=orm.clone()
 m.aoMap.channel=3
 assert.match(find().frag,/evSampler_aoMap\),evST_uv3/)
 m.aoMap=orm
 assert.equal(find(),shifted)
 m.normalMap=new E.Texture()
 orm.channel=emissiveMap.channel=0
 assert.equal(find(),ordinary)
 // Returning to identity removes the matrix uniform. Freezing the texture
 // after that draw must not bring back its previous translation.
 map.offset.x=.25
 const write=()=>{
  const p=find(),a={floats:new Float32Array(p.pack.bytes/4)}
  writeDraw(a,0,p.pack,p.uniforms,o,m,v,{})
  const field=p.pack.fields.find(f=>f.uvMap==='map')
  return field?a.floats[field.offset+8]:null
 }
 assert.equal(write(),.25)
 map.offset.x=0
 assert.equal(write(),null)
 map.matrixAutoUpdate=false
 assert.equal(write(),0)
})

test('orthographic lighting uses parallel view rays and clears the flag for perspective views',()=>{
 const lights=new Lights(),scene=new E.Scene(),data=new Float32Array(lightBytes/4)
 const ortho=new E.OrthographicCamera(-2,2,1,-1,.1,10),perspective=new E.PerspectiveCamera(60,2,.1,10)
 for(const camera of [ortho,perspective]){
  camera.updateMatrixWorld()
  writeLights(data,0,lights,camera,scene,false)
  const ray=x=>new E.Vector3(x,0,-.8).unproject(camera).sub(new E.Vector3(x,0,.8).unproject(camera)).normalize()
  const parallel=ray(-.75).dot(ray(.75))>.9999
  assert.equal(parallel,camera===ortho)
  assert.equal(data[71],Number(parallel))
  if(parallel)assert(ray(.75).z>.9999)
 }
 assert.match(pair(new E.MeshStandardMaterial()).frag,/evLower\.w>\.5\?vec3\(0\.,0\.,1\.\):normalize\(vViewPosition\)/)
})

test('fog and tone mapping can be toggled independently on a live material',()=>{
 const programs=programCache({toneMapping:1})
 const v={world:new E.Scene(),screen:true}
 v.world.fog={density:.2}
 for(const Surface of [E.MeshStandardMaterial,E.MeshPhysicalMaterial]){
  const m=new Surface(),o=new E.Mesh(new E.BoxGeometry(),m)
  const find=()=>programs.find(o,m,o.geometry,v)
  const first=find()
  for(const [fog,tone] of [[false,true],[false,false],[true,false],[true,true]]){
   m.fog=fog
   m.toneMapped=tone
   const fields=names(find().pack.fields)
   assert.equal(fields.includes('fogDensity'),fog)
   assert.equal(fields.includes('toneMappingExposure'),tone)
  }
  assert.equal(find(),first)
 }
})

const passThrough=s=>{s.fragmentShader+='\n// custom layer'}
test('forward and tiled stock materials reject out-of-range lamps before falloff',()=>{
 for(const Surface of [E.MeshLambertMaterial,E.MeshStandardMaterial,E.MeshPhysicalMaterial]){
  const m=new Surface(),forward=pair(m),tiled=pair(m,{tiled:true})
  assert.doesNotMatch(forward.frag,/evMask|evTileBits|evViewport/)
  assert.match(forward.frag,/evLocalCount=evPointCount\+int\(evLightCounts\.y\)/)
  assert.match(forward.frag,/for\(int evID=0;evID<evLocalCount;evID\+\+\)/)
  const loop=forward.frag.match(/LocalLight evLamp=evReadLamp\(evID\);[^}]+/)[0].trim()
  assert(tiled.frag.includes(loop))
  assert.match(loop,/evLamp\.distance>0\.&&dot\(evDelta,evDelta\)>=evLamp\.distance\*evLamp\.distance\)continue;/)
  assert.match(loop,/continue;\s*if\(evID>=evPointCount\)getSpotLightInfo/)
  assert.match(loop,/else getPointLightInfo\([^;]+;\s*if\(directLight\.visible\)RE_Direct/)
  // Authored layers can inspect directLight even after a zero contribution.
  m.onBeforeCompile=passThrough
  const authored=pair(m).frag
  assert.match(authored,/getPointLightInfo\( pointLight,/)
  assert.match(authored,/getSpotLightInfo\( spotLight,/)
  assert.doesNotMatch(authored,/evDelta/)
 }
})

test('packed lamp order and range test preserve the smooth cutoff and unlimited lights',()=>{
 const lights=new Lights(),data=new Float32Array(lightBytes/4)
 // Insertion order differs from draw order. Test just inside, exactly at,
 // and just outside a radius, plus an unlimited lamp beyond all three.
 for(const [Lamp,x,range] of [[E.SpotLight,5,5],[E.PointLight,4.999,5],[E.SpotLight,20,0],[E.PointLight,5.001,5]]){
  const lamp=new Lamp(0xffffff,1,range)
  lamp.position.set(x,0,0)
  lamp.updateMatrixWorld()
  lights.pushLight(lamp)
 }
 writeLights(data,0,lights,new E.PerspectiveCamera(),new E.Scene(),false)
 const [points,spots]=data.slice(56,58),survivors=[]
 for(let i=0;i<points+spots;i++){
  const j=104+16*i,r=data[j+3],d2=data[j]**2
  const cutoff=r>0?Math.max(0,1-(Math.max(d2,1e-6)/(r*r))**2):1
  if(r>0&&d2>=r*r)assert.equal(cutoff,0)
  else survivors.push([i>=points?'spot':'point',data[j]])
 }
 assert.deepEqual(survivors,[['point',Math.fround(4.999)],['spot',20]])
})

test('pass-through PBR hooks preserve hemisphere highlights on full metals and add probe lighting',()=>{
 for(const Surface of [E.MeshStandardMaterial,E.MeshPhysicalMaterial]){
  const m=new Surface({metalness:1})
  if(m.isMeshPhysicalMaterial)m.clearcoat=1
  m.onBeforeCompile=passThrough
  const out=pair(m)
  assert.deepEqual(names(out.textures),['evAtlas','evProbe'])
  assert.match(out.frag,/if\(evHemiAxis\.w>\.5\)/)
  assert.match(out.frag,/indirectSpecular\+=skySpec/)
  assert.match(out.frag,/indirectSpecular\+=evLobe\*evSpec/)
  assert.doesNotMatch(out.frag,/indirectSpecular=/)
  if(m.clearcoat)assert.match(out.frag,/evHorizon\(mirror,normal,material\.clearcoatRoughness\)/)
 }
 const lambert=new E.MeshLambertMaterial()
 lambert.onBeforeCompile=passThrough
 assert.doesNotMatch(pair(lambert).frag,/evHorizon/)
})

test('authored material layers retain their local variables and separate map bindings',()=>{
 const orm=new E.Texture()
 orm.channel=2
 orm.offset.set(.1,.2)
 const m=new E.MeshStandardMaterial({roughnessMap:orm,metalnessMap:orm,aoMap:orm})
 m.onBeforeCompile=s=>{
  s.fragmentShader=s.fragmentShader.replace('#include <opaque_fragment>',
   'outgoingLight+=vColor.rgb+evLobe+directionalLights[0].color+vec3(vUv,0.);\n#include <opaque_fragment>')
 }
 const out=pair(m)
 assert.deepEqual(names(out.textures),['evAtlas','evProbe','roughnessMap','metalnessMap','aoMap'])
 assert.match(out.vert,/vUv=uv/)
 assert.match(out.vert,/vMapUv=\(mapTransform\*vec3\(uv,1\.\)\)\.xy/)
 assert.match(out.vert,/vColor=vec4\(1\./)
 assert.match(out.frag,/Sun directionalLights\[4\]/)
 assert.match(out.frag,/vec3 evLobe=/)
})

test('hemisphere reflections use a live flag, independent of probe intensity or previous views',()=>{
 const camera=new E.PerspectiveCamera(),lights=new Lights(),scene=new E.Scene()
 const data=new Float32Array(lightBytes/4+4).fill(-1)
 const write=()=>writeLights(data,4,lights,camera,scene,false)
 camera.updateMatrixWorld()
 write()
 assert.equal(data[4+63],0)
 const sun=new E.HemisphereLight(0xff0000,0x0000ff,2)
 sun.position.set(1,0,0)
 sun.updateMatrixWorld()
 lights.pushLight(sun)
 write()
 assert.deepEqual([...data.slice(4+60,4+71)],[1,0,0,1,2,0,0,0,0,0,2])
 scene.environment=new E.Texture()
 scene.environmentIntensity=.25
 sun.intensity=0
 write()
 assert.equal(data[4+63],0)
 assert.equal(data[4+67],.25)
 sun.intensity=1
 write()
 assert.equal(data[4+63],1)
 lights.init()
 write()
 assert.equal(data[4+63],0)
 const pbr=pair(new E.MeshPhysicalMaterial({clearcoat:1}),{environment:true})
 assert.match(pbr.frag,/if\(evHemiAxis\.w>\.5\)/)
 assert.match(pbr.frag,/evHorizon\(mirror,normal,material\.clearcoatRoughness\)/)
 assert.match(pbr.frag,/indirectSpecular\+=evLobe\*evSpec/)
 assert.doesNotMatch(pair(new E.MeshLambertMaterial()).frag,/evHorizon/)
})

test('flat and tangent normals point along the plane axes on the screen and on render targets',()=>{
 const m=new E.MeshStandardMaterial({normalMap:new E.Texture(),flatShading:true,side:E.DoubleSide})
 const g=new E.PlaneGeometry(2,2),o=new E.Mesh(g,m)
 const cam=new E.PerspectiveCamera(60,1,.1,100)
 cam.position.z=4
 cam.updateMatrixWorld()
 const {position,normal,uv}=g.attributes
 const [a,b,c]=[0,1,2].map(i=>new E.Vector3().fromBufferAttribute(position,i))
 const n=new E.Vector3().fromBufferAttribute(normal,0)
 for(const screen of [true,false]){
  const {vert,frag}=pair(m,{screen},o)
  const clipSign=vert.includes('gl_Position.y=-gl_Position.y')?-1:1
  const [p,q,r]=[a,b,c].map(x=>x.clone().project(cam))
  // WebGPU maps increasing clip Y to decreasing framebuffer Y.
  const dx=q.x-p.x,dy=-(r.y-p.y)*clipSign
  const sign=re=>frag.match(re)[1]==='-'?-1:1
  const px=b.clone().sub(a).divideScalar(dx),py=c.clone().sub(a).divideScalar(dy)
  const geometric=px.clone().cross(py).multiplyScalar(sign(/cross\(dFdx\(vViewPosition\),(-?)dFdy/)).normalize()
  assert(geometric.dot(n)>.999)
  const du=(uv.getX(1)-uv.getX(0))/dx
  const dv=(uv.getY(2)-uv.getY(0))/dy*sign(/evT2=(-?)dFdy/)
  const tangent=py.multiplyScalar(sign(/evD2=(-?)dFdy/)).cross(n).multiplyScalar(du).normalize()
  const bitangent=n.clone().cross(px).multiplyScalar(dv).normalize()
  assert(tangent.x>.999&&bitangent.y>.999)
  assert.match(frag,/evBump\.xy\*=normalScale\*\(gl_FrontFacing\?1\.:-1\.\)/)
 }
 m.side=E.BackSide
 assert.match(pair(m,{back:true},o).frag,/evBump\.xy\*=-normalScale/)
})

test('shadow PCF keeps all five bilinear comparisons inside its own cascade',()=>{
 const {frag}=pair(new E.MeshStandardMaterial(),{shadows:true})
 assert.equal(frag.match(/evShadowTap\(p\.xy/g).length,5)
 assert.match(frag,/clamp\(uv\.x,span\.x,span\.y\)/)
 assert.match(frag,/vec2\(tile\+\.5\*evCascade\.y,tile\+evCascade\.x-\.5\*evCascade\.y\)/)
 for(const width of [2,1024,4096])for(const tile of [0,.5]){
  const lo=tile+.5/width,hi=tile+.5-.5/width
  for(const u of [tile-2/width,tile,tile+.25,tile+.5,tile+.5+2/width]){
   const texel=Math.max(lo,Math.min(hi,u))*width-.5
   assert(Math.floor(texel)>=tile*width&&Math.ceil(texel)<(tile+.5)*width)
  }
 }
})

test('WASM translates specialized and authored lighting, ORM, clearcoat and shadow comparisons',async t=>{
 let api
 try{api=await import('../../../target/browser-material/evani_web_shaders.js')}
 catch(e){if(e.code!=='ERR_MODULE_NOT_FOUND')throw e;t.skip('build the browser material tool to test WASM translation');return}
 api.initSync({module:await readFile(new URL('../../../target/browser-material/evani_web_shaders_bg.wasm',import.meta.url))})
 const orm=new E.Texture()
 const m=new E.MeshPhysicalMaterial({normalMap:new E.Texture(),roughnessMap:orm,metalnessMap:orm,aoMap:orm,clearcoat:1})
 for(const screen of [false,true])for(const environment of [false,true])for(const shadows of [false,true]){
  const {vert,frag}=pair(m,{screen,environment,shadows,tone:true,tiled:true},undefined,api)
  assert.match(vert,/@vertex/)
  assert.match(frag,/@fragment/)
  assert.equal(frag.includes('textureSampleCompareLevel('),shadows)
  assert.doesNotMatch(frag,/textureSampleCompare\(/)
  assert.equal(frag.includes('texture_2d_array<f32>'),environment)
  assert.equal(frag.match(/textureSample\(evImage_roughnessMap/g).length,1)
  assert.match(frag,/evCoat/)
  assert.equal(frag.includes('toneMappingExposure'),screen)
 }
 for(const surface of [new E.MeshStandardMaterial({metalness:1}),new E.MeshPhysicalMaterial({metalness:1,clearcoat:1}),new E.MeshLambertMaterial()]){
  surface.onBeforeCompile=passThrough
  const {frag}=pair(surface,{},undefined,api)
  assert.equal(frag.includes('evHorizon('),!surface.isMeshLambertMaterial)
  assert.match(frag,/evLobe/)
 }
 // A custom Response need only supply its own F0, without the built-in
 // roughness/metalness locals.
 m.onBeforeCompile=s=>{
  s.fragmentShader=s.fragmentShader.replace('#include <metalnessmap_fragment>','').replace('#include <roughnessmap_fragment>','')
   .replace('#include <lights_physical_fragment>','Response material=Response(vec3(.1),vec3(.5),.5,0.,.5);')
 }
 assert.match(pair(m,{},undefined,api).frag,/evHorizon\(/)
 const full=new E.MeshPhysicalMaterial({vertexColors:true,clearcoat:1,alphaTest:.5})
 const maps=['map','alphaMap','normalMap','roughnessMap','metalnessMap','aoMap','emissiveMap']
 for(const [i,name] of maps.entries()){
  const t=full[name]=new E.Texture()
  t.channel=i%4
  t.offset.x=.1*i+.1
 }
 const g=new E.BoxGeometry(),mesh=new E.InstancedMesh(g,full,1)
 g.setAttribute('color',new E.Float32BufferAttribute(new Float32Array(24*4),4))
 g.morphAttributes.position=Array(4).fill(g.attributes.position)
 mesh.morphTargetInfluences=[0,0,0,0]
 mesh.setColorAt(0,full.color)
 const max=pair(full,{fog:true,shadows:true,environment:true,instanced:true,tinted:true,sharedProjection:true},mesh,api)
 assert.equal(max.locations,16)
 assert(max.interstage<=16)
 assert.equal(max.textures.length,9)
 assert.equal(max.pack.fields.filter(f=>f.name.startsWith('evUV_')).length,7)
})
