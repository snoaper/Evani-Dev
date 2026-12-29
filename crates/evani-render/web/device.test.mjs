import test from 'node:test'
import assert from 'node:assert/strict'
import {readFile} from 'node:fs/promises'
import * as E from './index.mjs'
import {gpuFormat} from './maps.mjs'
import {drawRange} from './streams.mjs'
import {compilePair} from './compile.mjs'
import {specialize} from './shading.mjs'
import {prepareShadow,writeLights,Lights,lightBytes} from './view.mjs'

test('a nested lighting pass protects its atlas and restores the target after a failed lookup',()=>{
 const slot={target:{},face:4,mip:2,autoClear:true,
  shadowMap:{needsUpdate:true,autoUpdate:true},info:{autoReset:true},
  setRenderTarget:E.Surface.prototype.setRenderTarget,
  render:(world,eye,layers,run)=>{assert.equal(layers,undefined);run()}}
 const render=fn=>E.Surface.prototype.renderWithLightPass.call(slot,{},eye,fn)
 const eye={},target=slot.target
 const draw=r=>{
  assert.equal(r,slot)
  assert.equal(r.info.autoReset,false)
  assert.deepEqual(r.shadowMap,{needsUpdate:false,autoUpdate:false})
  r.setRenderTarget({});r.autoClear=false
 }
 for(const run of [draw,r=>{draw(r);throw Error('interrupted')},r=>{draw(r);return Promise.resolve()}]){
  if(run===draw)render(run)
  else assert.throws(()=>render(run),/interrupted|synchronous/)
  assert.equal(slot.target,target)
  assert.deepEqual([slot.face,slot.mip,slot.autoClear,slot.info.autoReset],[4,2,true,true])
  assert.deepEqual(slot.shadowMap,{needsUpdate:true,autoUpdate:true})
 }
})

test('shadow tiles keep independent bounds and stable texel centres',()=>{
 const light=new E.SunLight(),camera=new E.PerspectiveCamera(42,1.6,.12,650)
 light.position.set(-1,4,0);light.castShadow=true;light.updateMatrixWorld()
 light.shadow.mapSize.set(2048,2048)
 light.shadow.camera.far=108;light.shadow.camera.near=.23;light.shadow.camera.layers.enable(7)
 camera.position.set(1230,4,-751);camera.updateMatrixWorld()
 const s=prepareShadow(light,camera,4096)
 assert(!camera.layers.isEnabled(7))
 for(const c of s.cameras)assert(c.layers.isEnabled(7))
 assert.equal(s.map.width,4096);assert.equal(s.map.height,2048)
 const at=new E.Vector3(1230,4,-773)
 const a=at.clone().applyMatrix4(s.getMatrix(0)),b=at.clone().applyMatrix4(s.getMatrix(1))
 assert(a.x>0&&a.x<.5&&b.x>.5&&b.x<1)
 assert(s.getCamera(0).casterVolume.containsPoint(at))
 const l=new Lights();l.pushLight(light)
 l.pushLight(new E.PointLight(0xff0000,4,10));l.pushLight(new E.PointLight(0xffffff,0,10))
 const data=new Float32Array(lightBytes/4)
 writeLights(data,0,l,camera,new E.Scene(),true)
 assert.deepEqual([...data.slice(56,59)],[1,0,1])
 assert(data.every(Number.isFinite))
})
test('resident targets keep depth, float and integer formats distinct',()=>{
 const depth=new E.DepthTexture(2,2),t=new E.RenderTarget(2,2,{count:2,type:E.HalfFloatType,depthTexture:depth})
 t.textures[1].format=E.RGFormat
 assert.deepEqual(t.textures.map(gpuFormat),['rgba16float','rg16float'])
 assert.equal(gpuFormat(depth),'depth32float')
 assert.equal(gpuFormat(new E.DataTexture(new Uint32Array(2),1,1,E.RGIntegerFormat,E.UnsignedIntType)),'rg32uint')
 t.setSize(300,101)
 assert.equal(depth.image.width,300);assert.equal(t.texture.image.height,101)
})
test('page visibility respects the eye, explicit edits and original index units',()=>{
 const o=new E.BatchedMesh(2,48,72,new E.MeshStandardMaterial())
 const a=new E.BoxGeometry().translate(-1,0,-12),b=new E.BoxGeometry().translate(1,0,12)
 for(const g of [a,b])o.addInstance(o.addGeometry(g))
 const cam=new E.PerspectiveCamera()
 cam.updateMatrixWorld();o.onBeforeRender(null,null,cam)
 assert.equal(o._multiDrawCount,1);assert.equal(o._multiDrawStarts[0],0)
 cam.rotation.y=Math.PI;cam.updateMatrixWorld();o.onBeforeRender(null,null,cam)
 assert.equal(o._multiDrawCount,1);assert.equal(o._multiDrawStarts[0],72)
 o.setVisibleAt(1,false);o.onBeforeRender(null,null,cam)
 assert.equal(o._multiDrawCount,0)
 o.geometry.setDrawRange(3,27)
 assert.deepEqual(drawRange(o.geometry,o,{start:6,count:30}),{start:6,count:24,instances:1})
})
test('compiler link step preserves input locations, array stride and target count',()=>{
 const inputs=[]
 const api={material:(code,vs)=>{inputs.push(code);return vs?'@vertex':'@fragment'}}
 const scene=new E.InstancedMesh(new E.BoxGeometry(),new E.MeshStandardMaterial(),4)
 const spec=specialize(scene.material,scene,scene.geometry,{screen:false})
 const result=compilePair(api,spec,{instanced:true})
 assert.equal(inputs.length,2)
 assert.equal(result.attributes.find(x=>x.name==='instanceMatrix').size,16)
 assert(result.textures.some(t=>t.shadow))
 assert.match(inputs[0],/gl_Position\.y=-gl_Position\.y/)
 assert.match(inputs[0],/gl_Position\.z=\.5/)
 assert.equal(result.pack.bytes%16,0)
 const source={mode:'custom',flags:{},vs:'void main(){gl_Position=vec4(position,1.);}',fs:'uniform float m[7];layout(location=0) out vec4 first;layout(location=1) out vec4 second;void main(){first=vec4(m[1]);second=vec4(m[6]);}'}
 const copy=compilePair(api,source)
 assert.equal(copy.pack.bytes,112)
 assert.match(inputs[3],/location=1/)
})
test('Evani material compiler emits both WebGPU stages for each surface',async t=>{
 let api
 try{api=await import('../../../target/browser-material/evani_web_shaders.js')}
 catch(e){if(e.code!=='ERR_MODULE_NOT_FOUND')throw e;t.skip('build the browser material tool to test WASM translation');return}
 api.initSync({module:await readFile(new URL('../../../target/browser-material/evani_web_shaders_bg.wasm',import.meta.url))})
 const mesh=new E.InstancedMesh(new E.BoxGeometry(),new E.MeshStandardMaterial(),2)
 for(const m of [mesh.material,new E.MeshLambertMaterial(),new E.MeshBasicMaterial(),new E.MeshDepthMaterial(),new E.MeshPhysicalMaterial({clearcoat:1})]){
  const settings={screen:!m.isMeshDepthMaterial,tone:true,fog:true,instanced:true,depthOnly:!!m.isMeshDepthMaterial}
  const out=compilePair(api,specialize(m,mesh,mesh.geometry,settings),settings)
  assert.match(out.vert,/@vertex/);assert.match(out.frag,/@fragment/)
 }
 // Authored material transforms can read position in any helper, not just
 // inside the standard projection. Both passes see the same absolute pose.
 const hull=new E.BoxGeometry()
 const target=hull.attributes.position.clone()
 target.setY(0,target.getY(0)+4)
 hull.morphAttributes.position=[target]
 const actor=new E.Mesh(hull)
 actor.morphTargetInfluences[0]=.25
 assert.equal(actor.getVertexPosition(0,new E.Vector3()).y,hull.attributes.position.getY(0)+1)
 for(const m of [new E.MeshStandardMaterial(),new E.MeshDepthMaterial()]){
  let pair
  const settings={depthOnly:!!m.isMeshDepthMaterial,inspect:files=>pair=files}
  const out=compilePair(api,specialize(m,actor,hull,settings),settings)
  assert.match(out.vert,/@vertex/)
  assert.match(pair.vertex,/position\+=\(evMorph0-evBasePosition\)\*evWeights\[0\]/)
  assert(out.attributes.find(x=>x.name==='evMorph0'))
  assert(out.pack.fields.find(x=>x.name==='evWeights'))
 }
 const layer=compilePair(api,{
  mode:'custom',flags:{},vs:'void main(){gl_Position=vec4(position,1.);}',
  fs:`uniform sampler2D dirt,soil;
    vec4 layers(sampler2D a,sampler2D b,vec2 c){return texture2D(a,c)+texture2D(b,c);}
    void main(){gl_FragColor=layers(dirt,soil,vec2(sin(0.),cos(1.)));}`
 })
 assert.match(layer.frag,/layers\(evImage_dirt, evSampler_dirt, evImage_soil, evSampler_soil/)
 const depth=compilePair(api,{mode:'custom',flags:{},
  vs:'varying vec3 tint;void main(){tint=color;gl_Position=vec4(position,1.);}',
  fs:'uniform sampler2D z;varying vec3 tint;void main(){gl_FragColor=tint.x*textureLod(z,vec2(.5),0.);}'},
  {depthNames:new Set(['z']),colorSize:3})
 assert.match(depth.frag,/texture_depth_2d/)
 assert.match(depth.frag,/textureSampleLevel\(evImage_z, .*i32\(0f\)/)
 assert.equal(depth.attributes.find(a=>a.name==='color').size,3)
})

test('panorama capture uses six distinct outward cube views and restores the previous target',()=>{
 const cube=new E.CubeTarget(128,{type:E.HalfFloatType})
 const capture=new E.CubeCamera(.1,50,cube)
 capture.position.set(1,2,3)
 const faces=new Set(),directions=new Set()
 let active=null
 capture.update({
  getRenderTarget(){return active},
  setRenderTarget(target,side){active=target;if(active)faces.add(side)},
  render(s,c){
    assert.equal(active,cube)
    assert(c.position.equals(capture.position))
    directions.add(c.getWorldDirection(new E.Vector3()).round().toArray().join(','))
  }
 },new E.Scene())
 assert.equal(active,null)
 assert.equal(directions.size,6);assert.equal(faces.size,6)
})

test('resolved stream slots observe in-frame writes, release and new indices',async()=>{
 const {Streams}=await import('./streams.mjs')
 let allocations=0
 const uploads=[],retired=[]
 const streams=new Streams({
  createBuffer:()=>({id:++allocations}),
  queue:{writeBuffer:b=>uploads.push(b.id)}
 },b=>retired.push(b.id))
 const v=new E.Float32BufferAttribute([1,2,3],3)
 const g={index:new E.Uint16BufferAttribute([0,1,2],1)}
 const layout={slots:[{source:v}]},refs=[]
 const check=()=>streams.changed(layout,g,refs)
 assert(check())
 assert.deepEqual(uploads,[1,2])
 assert(!check())
 v.needsUpdate=true
 assert(check())
 assert.equal(refs[0].id,3)
 streams.sequence++
 assert(!check())
 v.needsUpdate=true
 assert(check())
 assert.equal(refs[0].id,1)
 streams.release(v)
 assert.deepEqual(retired,[1,3])
 assert(check())
 assert.equal(refs[0].id,4)
 g.index=g.index.clone()
 assert(check())
 assert.equal(refs.index.id,5)
 assert(!check())
 assert.deepEqual(uploads,[1,2,3,1,4,5])
})

test('parameter plans refresh material values, signed, unsigned, vector and matrix slots',async()=>{
 const {writeDraw}=await import('./view.mjs')
 const b=new ArrayBuffer(512),a={floats:new Float32Array(b),ints:new Int32Array(b),uints:new Uint32Array(b)}
 const eye=new E.PerspectiveCamera(),s=new E.Scene(),o=new E.Mesh(),m=new E.MeshStandardMaterial()
 const v={eye,world:s},pack={fields:[
  {name:'modelMatrix',offset:0},{name:'diffuse',offset:16},
  {name:'delta',type:'int',stride:1,offset:19},{name:'counter',type:'uint',stride:1,offset:20},
  {name:'offset',type:'vec2',stride:2,offset:22}]}
 const uniforms={delta:{value:-7},counter:{value:4294967294},offset:{value:new E.Vector2(2,3)}}
 writeDraw(a,4,pack,uniforms,o,m,v,{})
 assert.equal(a.ints[23],-7)
 assert.equal(a.uints[24],4294967294)
 assert.deepEqual([...a.floats.subarray(26,28)],[2,3])
 o.matrixWorld.setPosition(6,7,8)
 m.color.setRGB(.5,.25,.125)
 uniforms.delta.value=-11
 writeDraw(a,4,pack,uniforms,o,m,v,{})
 assert.deepEqual([...a.floats.subarray(16,19)],[6,7,8])
 assert.deepEqual([...a.floats.subarray(20,23)],[.5,.25,.125])
 assert.equal(a.ints[23],-11)
})

test('GPU compaction accepts one contiguous instance payload and keeps unsupported layouts direct',async()=>{
 const {instancePayload,instanceRequest}=await import('./instance-pass.mjs')
 const count=2400,g=new E.BoxGeometry()
 const batch=new E.InstancedMesh(g,new E.MeshStandardMaterial(),count)
 batch.gpuInstances=true
 assert.equal(instancePayload(batch),null)
 const data=new E.InstancedInterleavedBuffer(new Float32Array(count*18),18)
 g.setAttribute('signal',new E.InterleavedBufferAttribute(data,4,0))
 g.setAttribute('marks',new E.InterleavedBufferAttribute(data,4,12))
 assert.equal(instancePayload(batch),data)
 const b=new ArrayBuffer(128),slot={f:new Float32Array(b),u:new Uint32Array(b),words:18}
 const camera=new E.PerspectiveCamera()
 instanceRequest(batch,camera,slot)
 assert.equal(slot.u[29],18)
 const original=slot.f[3]
 batch.worldMargin=1.5
 instanceRequest(batch,camera,slot)
 assert(Math.abs(slot.f[3]-original-1.5)<.00001)
 g.setAttribute('temperature',new E.InstancedBufferAttribute(new Float32Array(count),1))
 assert.equal(instancePayload(batch),false)
 g.deleteAttribute('temperature')
 data.meshPerAttribute=2
 assert.equal(instancePayload(batch),false)
 data.meshPerAttribute=1
 batch.material.transparent=true
 assert.equal(instancePayload(batch),false)
})

test('instance regions keep stable prefixes and version only real changes',async()=>{
 const {InstanceRegions}=await import('./regions.mjs')
 assert.throws(()=>new InstanceRegions([]),RangeError)
 assert.throws(()=>new InstanceRegions([0,24]),RangeError)
 const a=new InstanceRegions([128,257,9])
 a.update()
 assert.deepEqual([...a.blocks],[0,128,128,128,256,128,384,1,385,9])
 const v=a.version
 a.set(1,257);a.update()
 assert.equal(a.version,v)
 a.set(0,0);a.set(1,129);a.update()
 assert.equal(a.version,v+1)
 assert.deepEqual([...a.blocks.slice(0,2*a.length)],[128,128,256,1,385,9])
 for(const n of [-1,.5,130,NaN])assert.throws(()=>a.set(0,n),RangeError)
})

test('sparse texture uploads include only changed rows or adjacent array layers',async()=>{
 const {Maps}=await import('./maps.mjs')
 const calls=[],r={texture:{},version:0}
 const target={device:{queue:{writeTexture:({origin},data,layout,size)=>calls.push({origin,length:data.byteLength,first:data[0],size})}}}
 const u=new Float32Array(24*32).map((_,i)=>i)
 const layer=new E.DataArrayTexture(u,4,6,32)
 layer.format=E.RedFormat;layer.type=E.FloatType
 for(const z of [8,2,4,3])layer.addLayerUpdate(z)
 Maps.prototype.upload.call(target,layer,r)
 assert.deepEqual(calls,[
   {origin:[0,0,2],length:288,first:48,size:[4,6,3]},
   {origin:[0,0,8],length:96,first:192,size:[4,6,1]}
 ])
 assert.equal(layer.layerUpdates.size,0)
 const map=new E.DataTexture(u,4,48,E.RGBAFormat,E.FloatType)
 map.addUpdateRange(17,2);map.addUpdateRange(47,4)
 Maps.prototype.upload.call(target,map,r)
 assert.deepEqual(calls.at(-1),{origin:[0,1],length:192,first:16,size:[4,3]})
 assert.equal(map.updateRanges.length,0)
})
