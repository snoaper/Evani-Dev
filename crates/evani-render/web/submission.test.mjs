import test from 'node:test'
import assert from 'node:assert/strict'
import {Surface} from './device.mjs'
import {InstancePass} from './instance-pass.mjs'
import {Programs} from './programs.mjs'
import {Streams} from './streams.mjs'
import {ViewQueue} from './scene.mjs'
import {writeDraw,lightBytes} from './view.mjs'
import {Mesh,InstancedMesh,LineSegments,PointLight,PerspectiveCamera,Scene} from './nodes.mjs'
import {BoxGeometry} from './primitives.mjs'
import {DataTexture,MeshStandardMaterial,MeshBasicMaterial,CustomBlending,OneFactor,OneMinusSrcAlphaFactor} from './surfaces.mjs'

test('cached order follows camera cuts, material changes, stable ties and custom sorters',()=>{
 const q=new ViewQueue(),solid={id:1},glass={id:2,transparent:true}
 const nodes=Array.from({length:160},(_,id)=>({id,renderOrder:0}))
 for(let frame=0;frame<7;frame++){
  q.begin()
  for(let i=0;i<nodes.length;i++){
   const material=(i+(frame===3?1:0))%2?solid:glass
   const row=frame===5&&i===0?'unshift':'push'
   const object=frame===4?nodes[0]:nodes[i]
   q[row](object,null,material,0,frame===4?0:(frame===2?-i:i)%13,i)
  }
  const front=(a,b)=>a.z-b.z||a.id-b.id,back=(a,b)=>b.z-a.z||a.id-b.id
  const expected=q.opaque.slice().sort(frame===6?back:front)
  const translucent=q.transparent.slice().sort(frame===6?front:back)
  if(frame===6)q.sort(back,front)
  else q.sort()
  assert.deepEqual(q.opaque.map(r=>r.group),expected.map(r=>r.group))
  assert.deepEqual(q.transparent.map(r=>r.group),translucent.map(r=>r.group))
  q.end()
 }
 q.begin();q.end()
 assert(q.pool.every(row=>!row.object&&!row.material))
})

test('pipeline cache tracks blend factors, bias, winding, index width and unfinished prewarming',async()=>{
 const device={createBindGroupLayout:()=>({}),createRenderPipeline:()=>({}),createRenderPipelineAsync:async()=>({})}
 const programs=new Programs({device,info:{programs:[]}})
 const shader={id:1,bindingCache:new WeakMap()},layout={key:'box',buffers:[]}
 const target={signature:'rgba8unorm/screen/1',depth:true,formats:['rgba8unorm'],screen:true}
 const m=new MeshStandardMaterial({transparent:true}),o=new Mesh(new BoxGeometry(),m)
 const draw=(flip=false,warm=false)=>programs.pipeline(shader,m,o,layout,target,flip,warm)
 const pending=draw(false,true)
 assert.equal(pending.pipeline,undefined)
 const first=draw()
 assert.ok(first.pipeline)
 await pending.pending
 assert.equal(draw(),first)
 m.premultipliedAlpha=true
 const premultiplied=draw()
 assert.notEqual(premultiplied,first)
 assert.equal(premultiplied.desc.fragment.targets[0].blend.color.srcFactor,'one')
 m.blending=CustomBlending;m.blendSrc=OneFactor;m.blendDst=OneMinusSrcAlphaFactor
 const custom=draw()
 m.blendSrcAlpha=OneMinusSrcAlphaFactor
 const alpha=draw()
 assert.notEqual(custom,alpha)
 assert.equal(alpha.desc.fragment.targets[0].blend.alpha.srcFactor,'one-minus-src-alpha')
 m.polygonOffset=true;m.polygonOffsetUnits=3;m.polygonOffsetFactor=1.5
 assert.equal(draw().desc.depthStencil.depthBias,3)
 m.polygonOffsetFactor=2
 assert.equal(draw().desc.depthStencil.depthBiasSlopeScale,2)
 assert.equal(draw(true).desc.primitive.frontFace,'cw')
 o.isLine=o.isLineLoop=true
 assert.equal(draw().desc.primitive.stripIndexFormat,'uint16')
 o.geometry.setIndex(new Uint32Array([0,1,2]))
 assert.equal(draw().desc.primitive.stripIndexFormat,'uint32')
})

function surface(pass){
 const texture=({size,format,mipLevelCount})=>({width:size[0],height:size[1],depthOrArrayLayers:size[2],
  format,mipLevelCount,createView:()=>({}),destroy(){}})
 const device={limits:{maxVertexBuffers:8},features:new Set(),createSampler:()=>({}),createTexture:texture,
  createCommandEncoder:()=>({beginRenderPass:()=>pass,finish:()=>({})}),createBuffer:()=>({destroy(){}}),
  createBindGroupLayout:()=>({}),createPipelineLayout:()=>({}),createShaderModule:()=>({}),
  createBindGroup:d=>d,createRenderPipeline:d=>d,queue:{writeBuffer(){},writeTexture(){},submit(){}}}
 const context={configure(){},unconfigure(){},getCurrentTexture:()=>({createView:()=>({})})}
 const canvas={width:256,height:256,getContext:()=>context}
 return new Surface({device,format:'bgra8unorm',surfaces:new Set(),options:{transfer:false},
  compiler:{material:(_,vs)=>vs?'@vertex':'@fragment'}},{canvas,antialias:false})
}
function repeated(n,m=new MeshStandardMaterial()){
 const offsets=[],draws=[],addresses=[],scene=new Scene(),eye=new PerspectiveCamera()
 const g=new BoxGeometry()
 const r=surface({
  setBindGroup(){},setPipeline(){},setIndexBuffer(){},end(){},
  setVertexBuffer(i,buffer,offset,size){if(size)offsets.push({i,buffer,offset,size})},
  drawIndexed(count,instances,start,base,first=0){draws.push([count,instances,start]);addresses.push(first)},
  draw(count,instances,start,first=0){draws.push([count,instances,start]);addresses.push(first)}
 })
 r.sortObjects=false;eye.position.z=6
 for(let i=0;i<n;i++){
  const o=new Mesh(g,m)
  o.frustumCulled=false;o.position.x=i*.11
  o.rotation.y=.24*i;o.scale.y=1+.1*i
  scene.add(o)
 }
 const render=()=>{draws.length=offsets.length=addresses.length=0;r.render(scene,eye)}
 return {scene,eye,g,m,r,draws,offsets,addresses,render}
}

test('one opaque run preserves every public matrix and exact packed columns across repeated draws',async()=>{
 const {scene,eye,g,r,draws,offsets,render}=repeated(128)
 const [a,b]=scene.children
 a.matrixAutoUpdate=false;a.matrix.elements[4]=.44;a.matrixWorldNeedsUpdate=true
 b.scale.x=0
 r.device.createRenderPipelineAsync=async d=>d
 g.setDrawRange(3,27)
 await r.compileAsync(scene,eye)
 assert.equal(r.info.programs.length,2)
 render()
 assert.equal(r.info.programs.length,2)
 assert.deepEqual(draws,[[27,128,3]])
 assert.equal(r.info.render.triangles,1152)
 assert.equal(r.info.render.calls,1)
 assert.equal(r.info.render.batchedDraws,127)
 const slot=offsets[0]
 assert.equal(slot.size,128*100)
 const data=r.arena.pages.find(p=>p.buffer===slot.buffer).floats
 const packed=data.slice(slot.offset/4,(slot.offset+slot.size)/4)
 const fields=()=>scene.children.flatMap(o=>[...o.modelViewMatrix.elements,...o.normalMatrix.elements])
 const expected=fields()
 assert.deepEqual(packed,Float32Array.from(expected))
 r.options.autoBatch=false;render()
 assert.equal(r.info.render.calls,128)
 assert.equal(r.info.render.batchedDraws,0)
 assert.deepEqual(fields(),expected)
 r.options.autoBatch=true;eye.position.x=5;render()
 assert.notDeepEqual(fields(),expected)
 assert.deepEqual(data.slice(slot.offset/4,(slot.offset+slot.size)/4),packed)
 r.dispose()
})

test('flat material fields track emission, tint and both BRDF parameters without crossing binding changes',async()=>{
 const {scene,eye,r,m,draws,offsets,render}=repeated(24)
 r.device.createRenderPipelineAsync=async d=>d
 m.map=new DataTexture(new Uint8Array(4))
 for(const [i,o] of scene.children.entries()){
  const b=o.material=new MeshStandardMaterial({map:m.map,roughness:i/24,metalness:1-i/24,emissiveIntensity:2})
  b.color.setRGB(i/24,.5,.125);b.emissive.setRGB(.25,.5,i/26)
 }
 await r.compileAsync(scene,eye)
 const warm=r.info.programs.length
 render()
 assert.deepEqual(draws,[[36,24,0]])
 assert.equal(warm,r.info.programs.length)
 const verify=()=>{
  const {buffer,offset,size}=offsets[0]
  assert.equal(size,24*132)
  const data=r.arena.pages.find(p=>p.buffer===buffer).floats
  for(const [i,o] of scene.children.entries()){
   const at=offset/4+i*33+25,{color:c,emissive:e,roughness,metalness}=o.material
   assert.deepEqual(data.slice(at,at+8),Float32Array.of(c.r,c.g,c.b,roughness,2*e.r,2*e.g,2*e.b,metalness))
  }
 }
 verify();r.flush()
 const b=scene.children[8].material
 b.roughness=.91;b.color.setRGB(.42,.87,.01);render();verify()
 for(const [key,value] of [['map',m.map.clone()],['depthTest',false],['alphaTest',.4],['flatShading',true],
    ['metalnessMap',m.map],['toneMapped',false],['onBeforeRender',()=>{}],['polygonOffset',true]]){
  const saved=b[key];b[key]=value;render()
  assert.deepEqual(draws.map(d=>d[1]),[8,1,15],key)
  b[key]=saved
 }
 r.dispose()
})

test('prewarming covers mixed layouts, sparse sorted colours and both windings without a synchronous compile',async()=>{
 for(const variant of ['four each','one extra','mirror','depth','layers']){
  const {scene,eye,r,render}=repeated(variant==='four each'?8:variant==='one extra'?9:16)
  const other=new BoxGeometry().deleteAttribute('normal')
  const materials=scene.children.map(()=>new MeshStandardMaterial())
  for(const [i,o] of scene.children.entries()){
   if(variant==='four each'&&i<4||variant==='one extra'&&i===8)o.geometry=other
   if(variant==='mirror'&&i>=8)o.scale.x=-1
   if(variant==='depth'||variant==='layers'){
    o.material=materials[(i>>1)+(i%2)*8]
    o.material.depthWrite=i%2===0
    r.sortObjects=true
    if(variant==='layers'&&i%2)o.layers.set(1)
   }
  }
  r.device.createRenderPipelineAsync=async d=>d
  r.device.createRenderPipeline=()=>assert.fail('first draw compiled a pipeline for '+variant)
  await r.compileAsync(scene,eye)
  render()
  assert.equal(r.info.render.calls,variant==='layers'?1:2,variant)
  r.dispose()
 }
})

test('packed material defaults match direct scalar writes after live edits clear fields',()=>{
 const {scene,r,offsets,render}=repeated(8)
 const o=scene.children[7]
 o.material=new MeshStandardMaterial({emissive:0xffffff})
 o.material.roughness=undefined;o.material.metalness=null;o.material.emissiveIntensity=undefined
 render()
 const {buffer,offset}=offsets[0]
 const data=r.arena.pages.find(p=>p.buffer===buffer).floats,start=offset/4+7*33+28
 assert.deepEqual([...data.slice(start,start+5)],[0,0,0,0,0])
 r.dispose()
})

test('the object stream reserves its slot on narrow devices and packed attributes track new arrays',()=>{
 const {scene,r,offsets,render,g}=repeated(8)
 r.device.limits.maxVertexBuffers=2
 render()
 assert.equal(offsets[0].i,1)
 const [main]=r.info.programs
 assert.equal(main.desc.vertex.buffers.length,2)
 const a=g.attributes.position
 const [layout]=r.streams.layouts.get(g).get(g).values()
 const [slot]=layout.slots
 const index=slot.packed.find(p=>p.attribute===a).packedOffset
 assert.equal(slot.source.array[index],a.array[0])
 a.array=a.array.slice();a.array[0]=23
 render()
 assert.equal(slot.source.array[index],23)
 r.dispose()
})

test('mixed geometry keeps A-B-A order, ranges and first-instance offsets with one matrix upload',()=>{
 const {scene,r,g,addresses,draws,offsets,render}=repeated(32)
 const h=new BoxGeometry(),k=new BoxGeometry()
 h.setIndex(null);h.setDrawRange(6,9)
 k.setDrawRange(15,18)
 for(let i=3;i<15;i++)scene.children[i].geometry=h
 for(let i=20;i<28;i++)scene.children[i].geometry=k
 render()
 assert.deepEqual(addresses,[0,3,15,20,28])
 assert.deepEqual(draws,[[36,3,0],[9,12,6],[36,5,0],[18,8,15],[36,4,0]])
 assert.equal(offsets.length,1)
 assert.equal(r.info.render.triangles,12*12+3*12+6*8)
 assert.equal(r.info.render.batchedDraws,27)
 g.setDrawRange(0,0);render()
 assert.equal(r.info.render.triangles,3*12+6*8)
 g.setDrawRange(0,36);h.attributes.position.onUpload(()=>{});render()
 assert.equal(r.info.render.triangles,12*12+3*12+6*8)
 assert.equal(draws.filter(d=>d[0]===9).length,12)
 r.dispose()
})

test('first arena reservation counts packed bytes and grows safely if a hook breaks predicted batches',()=>{
 const group=repeated(4096)
 group.render()
 assert.equal(group.r.arena.pages.length,1)
 assert.equal(group.r.arena.pages[0].floats.byteLength,7*65536)
 assert.equal(group.r.info.render.calls,1)
 group.r.dispose()
 const plain=repeated(4096)
 plain.r.options.autoBatch=false
 plain.render()
 assert.equal(plain.r.arena.pages[0].floats.byteLength,33*65536)
 assert.equal(plain.r.info.render.calls,4096)
 plain.r.dispose()
 const late=repeated(1024)
 late.scene.children[0].onBeforeRender=()=>{late.r.options.autoBatch=false}
 late.render()
 assert.equal(late.r.arena.pages.length,2)
 assert.equal(late.r.info.render.calls,1024)
 assert.equal(late.r.info.render.triangles,12288)
 late.r.dispose()
})

test('a hook observes the preceding draw and can change later masks, winding and materials',()=>{
 const {scene,r,draws,m,render}=repeated(48)
 const list=scene.children,events=[]
 list[8].onBeforeRender=()=>{
  assert.equal(list[7].modelViewMatrix.elements[12],.11*7)
  list[9].layers.disableAll()
  list[18].matrixWorld.elements[0]*=-1
  list[18].matrixWorld.elements[2]*=-1
  list[27].receiveShadow=true
  list[36].onBeforeRender=()=>{m.color.set(0x887766);events.push('next')}
  events.push('before')
 }
 list[8].onAfterRender=()=>events.push('after')
 render()
 assert.deepEqual(events,['before','after','next'])
 assert.deepEqual(draws.map(d=>d[1]),[8,1,8,1,8,1,8,1,11])
 assert.equal(r.info.render.triangles,47*12)
 assert.equal(r.info.render.batchedDraws,47-draws.length)
 r.dispose()
})

test('only plain live meshes can batch, preserving callbacks and authored paths',()=>{
 for(const change of [
  ({m})=>{m.onBeforeCompile=()=>{}},
  ({m})=>{m.onBeforeRender=()=>{}},
  ({m})=>{m.transparent=true},
  ({g})=>g.attributes.position.onUpload(()=>{}),
  ({g})=>g.index.onUpload(()=>{}),
  ({m})=>{m.map=new DataTexture(new Uint8Array(4));m.map.onUpdate=()=>{}},
  ({scene,m})=>{scene.overrideMaterial=m},
  ({r})=>{r.renderBufferDirect=r.renderBufferDirect.bind(r)},
  ({scene,m})=>{for(const o of scene.children)o.material=Array(6).fill(m)}
 ]){
  const f=repeated(12)
  change(f)
  f.render()
  assert.equal(f.r.info.render.batchedDraws,0,String(change))
  assert.equal(f.r.info.render.triangles,144)
  f.r.dispose()
 }
})

test('non-indexed unlit batches spill safely after a small view and release prior streams',()=>{
 const {scene,r,g,draws,offsets,render}=repeated(2048,new MeshBasicMaterial())
 g.setIndex(null)
 for(let i=1;i<scene.children.length;i++)scene.children[i].visible=false
 render();r.flush()
 for(const o of scene.children)o.visible=true
 render()
 assert.deepEqual(draws,[[24,2048,0]])
 assert.equal(offsets[0].size,2048*64)
 const page=r.arena.pages.find(p=>p.buffer===offsets[0].buffer)
 assert.ok(page.used>=2048*64&&page.used<=page.floats.byteLength)
 assert.equal(r.info.render.triangles,2048*8)
 r.dispose()
})

test('adjacent materials share only live bindings across transforms, disposal and texture edits',()=>{
 const groups=[],faces=[]
 const r=surface({setBindGroup(i,g){if(i===1)groups.push(g)},setPipeline(p){faces.push(p.primitive.frontFace)},
  setIndexBuffer(){},setVertexBuffer(){},drawIndexed(){},end(){}})
 const map=new DataTexture(new Uint8Array(4)),scene=new Scene(),eye=new PerspectiveCamera()
 const g=new BoxGeometry(),a=new MeshStandardMaterial({map}),b=new MeshStandardMaterial({map,roughness:.5})
 eye.position.z=5;r.sortObjects=false
 for(const m of [a,b,a,b,a])scene.add(new Mesh(g,m))
 scene.children[1].scale.x=-1
 scene.children[3].onBeforeRender=()=>map.dispose()
 scene.children[4].onBeforeRender=()=>{a.map=new DataTexture(new Uint8Array(4))}
 r.render(scene,eye);r.flush()
 assert.deepEqual(faces,['ccw','cw','ccw'])
 assert.equal(groups.length,3)
 assert.notEqual(groups[0].entries[0].resource,groups[1].entries[0].resource)
 assert.notEqual(groups[1].entries[0].resource,groups[2].entries[0].resource)
 assert.equal(r.info.render.calls,5)
 r.dispose()
})

test('one light upload serves replay and direct draws without overwriting a repeated eye',()=>{
 const bindings=[],writes=new Map(),commands={setPipeline(){},setIndexBuffer(){},setVertexBuffer(){},drawIndexed(){}}
 const r=surface({...commands,executeBundles(){},end(){},setBindGroup(i,g){if(i===0)bindings.push(g.entries[1].resource.buffer)}})
 r.options.bundles=true
 r.device.createRenderBundleEncoder=()=>({...commands,setBindGroup(){},finish:()=>({})})
 r.device.queue.writeBuffer=(buffer,offset,data,start,size)=>{
  if(size>=lightBytes)writes.set(buffer,new Float32Array(data,start,size/4).slice())
 }
 const scene=new Scene(),eye=new PerspectiveCamera(),light=new PointLight(0xff0000,2)
 const g=new BoxGeometry(),m=new MeshStandardMaterial()
 eye.position.z=5
 scene.add(light)
 for(let i=0;i<64;i++)scene.add(new Mesh(g,m))
 r.render(scene,eye);r.flush()
 const page=r.replay.cameras.get(eye)
 assert.equal(writes.size,1)
 assert.equal(writes.get(page.buffer)[108],2)
 assert.equal(r.arena.pages.length,0)
 writes.clear()
 scene.add(new LineSegments(g,m))
 light.intensity=3;r.render(scene,eye)
 assert.equal(bindings.length,1)
 assert.equal(bindings[0],page.buffer)
 const repeatOffset=r.arena.pages[0].used/4
 light.intensity=4;r.render(scene,eye);r.flush()
 assert.equal(writes.size,2)
 assert.equal(writes.get(page.buffer)[108],3)
 assert.equal(writes.get(r.arena.pages[0].buffer)[repeatOffset+108],4)
 assert.equal(bindings.at(-1),r.arena.pages[0].buffer)
 writes.clear()
 const lines=new Scene()
 for(let i=0;i<64;i++)lines.add(new LineSegments(g,m))
 lines.add(light)
 light.intensity=5;r.render(lines,eye);r.flush()
 assert.equal(writes.get(page.buffer)[108],5)
 assert.equal(bindings.at(-1),page.buffer)
 r.dispose()
})

test('draw hooks changing instance colours fall back to live streams for both culling passes',()=>{
 for(const regions of [false,true]){
  const draws=[]
  const r=surface({setBindGroup(){},setPipeline(){},setIndexBuffer(){},setVertexBuffer(){},end(){},
   drawIndexed(){draws.push('direct')},drawIndexedIndirect(){draws.push('compact')}})
  const scene=new Scene(),eye=new PerspectiveCamera()
  const o=new InstancedMesh(new BoxGeometry(),new MeshStandardMaterial(),3)
  scene.add(o);o.frustumCulled=false
  if(regions)o.gpuRegions={ranges:[{start:0,count:3}]}
  else o.gpuInstances=true
  // Capture the real input streams before the draw hook. Only skip the GPU dispatch.
  r.instances.initialize({getBindGroupLayout:()=>({})})
  r.instances.select=()=>new Map([[o,r.instances.request(o,eye,null)]])
  for(const hook of [
   ()=>o.setColorAt(0,o.material.color),()=>{},()=>{o.instanceColor.needsUpdate=true},
   ()=>{o.instanceColor=o.instanceColor.clone()},()=>{o.instanceColor.array=o.instanceColor.array.slice()},()=>{}
  ]){
   o.onBeforeRender=hook
   r.render(scene,eye);r.flush()
  }
  assert.deepEqual(draws,['direct','compact','direct','direct','direct','compact'])
  r.dispose()
 }
})

test('nested texture uploads keep the parent bindings and a reordered view reuses the group',()=>{
 const layout={},textures=[{name:'map',binding:0},{name:'normalMap',binding:2}]
 const program=()=>({layout,textures,uniforms:{},sets:[]})
 const texture=()=>({isTexture:true,view:{},sampler:{}})
 const first=program(),second=program(),child=program()
 const maps={map:texture(),normalMap:texture()},inner={map:texture(),normalMap:texture()}
 const device={createBindGroupLayout:()=>({}),createBindGroup:d=>d}
 const programs=new Programs({device,maps:{record(t){
  if(t===maps.normalMap)programs.textures(child,inner,{})
  return t
 }}})
 const parent={},group=programs.textures(first,maps,parent)
 assert.equal(group.entries[0].resource,maps.map.view)
 assert.equal(group.entries[2].resource,maps.normalMap.view)
 assert.equal(programs.textures(second,maps,parent),group)
 assert.equal(programs.textures(second,maps,{}),group)
 assert.notEqual(programs.textures({...program(),layout:{}},maps,parent),group)
 maps.map.sampler={}
 const samplerEdit=programs.textures(first,maps,parent)
 assert.notEqual(samplerEdit,group)
 assert.equal(samplerEdit.entries[1].resource,maps.map.sampler)
 maps.map.view={}
 const viewEdit=programs.textures(second,maps,parent)
 assert.notEqual(viewEdit,samplerEdit)
 assert.equal(viewEdit.entries[0].resource,maps.map.view)
})

test('standard scalar writes respect material edits, uniform overrides and different field types',()=>{
 const data=new ArrayBuffer(128),arena={floats:new Float32Array(data),ints:new Int32Array(data)}
 const fields=['opacity','roughness','metalness','envMapIntensity','aoMapIntensity','alphaTest']
  .map((name,offset)=>({name,type:'float',stride:1,offset}))
 const m=new MeshStandardMaterial({opacity:.25,roughness:.75,alphaTest:.5}),custom={roughness:{value:.125}}
 const pack={fields}
 const write=()=>writeDraw(arena,0,pack,custom,{},m,{},null)
 write()
 assert.deepEqual([...arena.floats.slice(0,6)],[.25,.125,0,1,1,.5])
 custom.roughness.value=null;m.opacity=.875;m.metalness=.375
 write()
 assert.deepEqual([...arena.floats.slice(0,6)],[.875,.75,.375,1,1,.5])
 writeDraw(arena,0,{fields:[{name:'opacity',type:'int',stride:1,offset:0}]},{opacity:{value:-4}},{},m,{},null)
 assert.equal(arena.ints[0],-4)
})

test('instance colour storage grows on demand and a repeated eye keeps its prior snapshot',()=>{
 const device={createShaderModule:()=>({}),createComputePipeline:()=>({getBindGroupLayout:()=>({})}),
  createBuffer:({size})=>({size,destroy(){}}),createBindGroup:d=>d,queue:{writeBuffer(){}}}
 const r={device,streams:new Streams(device,()=>{}),garbage:[]}
 const pass=new InstancePass(r),o=new InstancedMesh(new BoxGeometry(),new MeshStandardMaterial(),2049)
 const camera=new PerspectiveCamera()
 pass.initialize()
 const plain=pass.request(o,camera,null)
 assert.equal(plain.tint.size,4)
 o.setColorAt(0,o.material.color)
 assert.equal(pass.request(o,camera,null),null)
 assert.equal(r.garbage.length,0)
 r.streams.sequence++
 const coloured=pass.request(o,camera,null)
 assert.equal(coloured.tint.size,2049*12)
 assert(r.garbage.includes(plain.tint))
 assert.equal(coloured.u[31],1)
 const other=new InstancedMesh(o.geometry,o.material,2049)
 other.instanceMatrix.onUpload(()=>other.setColorAt(0,o.material.color))
 assert.equal(pass.request(other,camera,null),null)
 r.streams.sequence++
 assert.equal(pass.request(other,camera,null).tint.size,2049*12)
 pass.dispose()
})

test('direct lit draws share the view projection until a hook edits the camera',async()=>{
 const bindings=[],pass={setPipeline(){},setIndexBuffer(){},setVertexBuffer(){},drawIndexed(){},end(){},
  setBindGroup(i,g,offsets){if(i===0)bindings.push(offsets[0]/4)}}
 const r=surface(pass),scene=new Scene(),eye=new PerspectiveCamera()
 r.device.createRenderPipelineAsync=async d=>d
 const g=new BoxGeometry(),m=new MeshStandardMaterial({
  map:new DataTexture(new Uint8Array(4)),normalMap:new DataTexture(new Uint8Array(4))
 })
 m.map.offset.y=.125
 eye.position.z=5
 const a=new Mesh(g,m),b=new Mesh(g,m),c=new Mesh(g,m)
 scene.add(a,b,c)
 r.sortObjects=false
 await r.compileAsync(scene,eye)
 assert.equal(r.info.programs.length,1)
 const original=Math.fround(eye.projectionMatrix.elements[0])
 b.onBeforeRender=()=>{eye.fov=75;eye.updateProjectionMatrix()}
 r.render(scene,eye)
 assert.equal(r.info.programs.length,2)
 const [shared,perDraw]=r.info.programs.map(p=>p.getUniforms().find(f=>f.name==='projectionMatrix'))
 assert.equal(shared,undefined)
 const data=r.arena.pages[0].floats,edited=Math.fround(eye.projectionMatrix.elements[0])
 assert.notEqual(edited,original)
 assert.equal(data[(lightBytes>>2)-16],original)
 assert.equal(bindings.length,3)
 for(const offset of bindings.slice(1))assert.equal(data[offset+perDraw.offset],edited)
 r.flush();r.dispose()
})

test('bundled lit projections prewarm once and follow edits before and during a pass',async()=>{
 const commands={setPipeline(){},setIndexBuffer(){},setVertexBuffer(){},setBindGroup(){},drawIndexed(){}}
 const r=surface({...commands,executeBundles(){},end(){}})
 r.options.bundles=true
 r.device.createRenderBundleEncoder=()=>({...commands,finish:()=>({})})
 r.device.createRenderPipelineAsync=async d=>d
 const scene=new Scene(),eye=new PerspectiveCamera()
 const g=new BoxGeometry(),m=new MeshStandardMaterial({map:new DataTexture(new Uint8Array(4))})
 m.map.offset.x=.125
 eye.position.z=5
 for(let i=0;i<64;i++)scene.add(new Mesh(g,m))
 await r.compileAsync(scene,eye)
 assert.equal(r.info.programs.length,1)
 assert(!r.info.programs[0].getUniforms().some(f=>f.name==='projectionMatrix'))
 const render=()=>{r.render(scene,eye);r.flush()}
 render()
 assert.equal(r.info.programs.length,1)
 const page=r.replay.cameras.get(eye)
 const shared=()=>page.floats[(lightBytes>>2)-16]
 const projected=()=>Math.fround(eye.projectionMatrix.elements[0])
 const initial=projected()
 assert.equal(shared(),initial)
 const edit=scene.children[32]
 edit.onBeforeRender=()=>{eye.fov=75;eye.updateProjectionMatrix()}
 render()
 assert.equal(shared(),initial)
 assert.notEqual(projected(),initial)
 const ordinary=page.slots.get(edit).find(s=>s.frame===page.frame)
 const projection=ordinary.record.getUniforms().find(f=>f.name==='projectionMatrix')
 assert.equal(page.floats[ordinary.address/4+projection.offset],projected())
 delete edit.onBeforeRender
 render()
 assert.equal(shared(),projected())
 assert.equal(r.info.programs.length,2)
 m.onBeforeCompile=()=>{};m.needsUpdate=true
 render()
 const hook=page.slots.get(edit).find(s=>s.frame===page.frame)
 assert(hook.record.getUniforms().some(f=>f.name==='projectionMatrix'))
 delete m.onBeforeCompile;m.needsUpdate=true
 const stereo=new PerspectiveCamera(),other=new PerspectiveCamera(38)
 stereo.position.z=other.position.z=5;other.updateMatrixWorld()
 stereo.isArrayCamera=true;stereo.cameras=[eye,other]
 r.render(scene,stereo);r.flush()
 for(const cam of stereo.cameras){
  const p=r.replay.cameras.get(cam),slot=p.slots.get(edit).find(s=>s.frame===p.frame)
  const field=slot.record.getUniforms().find(f=>f.name==='projectionMatrix')
  assert.equal(p.floats[slot.address/4+field.offset],Math.fround(cam.projectionMatrix.elements[0]))
 }
 edit.onBeforeRender=()=>{throw Error('interrupted draw')}
 assert.throws(render,/interrupted draw/)
 delete edit.onBeforeRender
 eye.fov=52;eye.updateProjectionMatrix();render()
 assert.equal(shared(),projected())
 r.dispose()
})

test('compact UV layouts keep their projection and larger lit layouts can share it',()=>{
 const r=surface({}),eye=new PerspectiveCamera(),world=new Scene()
 const g=new BoxGeometry(),map=new DataTexture(new Uint8Array(4))
 const m=new MeshStandardMaterial({map}),o=new Mesh(g,m)
 const view={eye,world,screen:true,sharedProjection:eye.projectionMatrix.clone()}
 const find=()=>r.programs.find(o,m,g,view)
 const local=p=>p.pack.fields.some(f=>f.name==='projectionMatrix')
 const small=find()
 assert(local(small))
 assert(small.pack.bytes<=256)
 map.channel=1
 assert(local(find()))
 map.channel=0
 const glow=new DataTexture(new Uint8Array(4))
 glow.repeat.x=2;m.emissiveMap=glow
 const wide=find()
 assert(!local(wide))
 assert(wide.pack.bytes<=256)
 glow.repeat.x=1;m.emissiveMap=null
 assert.equal(find(),small)
 m.normalMap=map;world.fog={}
 const fogged=find()
 assert(!local(fogged))
 view.sharedProjection=null
 assert(find().pack.bytes>256)
 r.dispose()
})
