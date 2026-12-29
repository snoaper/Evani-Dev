import test from 'node:test'
import assert from 'node:assert/strict'
import {Vector3,Vector4,Matrix3,Matrix4} from './math.mjs'
import {Frustum} from './spatial.mjs'
import {SunLight,HemisphereLight,Scene,PerspectiveCamera,OrthographicCamera,Mesh} from './nodes.mjs'
import {MeshStandardMaterial,Texture} from './surfaces.mjs'
import {beginShadowPass,prepareShadow,Lights,lightBytes,writeLights,writeDraw} from './view.mjs'

// An externally fitted sun with two guard pixels on all tile edges.
function authoredSun(){
 const sun=new SunLight(0xff0000,3)
 sun.position.set(1,2,-3);sun.castShadow=true;sun.updateMatrixWorld()
 const cameras=[new OrthographicCamera(),new OrthographicCamera()]
 const matrices=[new Matrix4(),new Matrix4()],volumes=[new Frustum(),new Frustum()]
 const s=sun.shadow
 s.bias=-.0004;s.normalBias=.045;s.radius=2;s.intensity=.8
 s.mapSize.set(128,128)
 s.getViewportCount=()=>2
 s.getFrameExtents=()=>({x:2,y:1})
 s.getCamera=i=>cameras[i]
 s.getMatrix=i=>matrices[i]
 s.getFrustum=i=>volumes[i]
 s.getViewport=i=>({x:i+2/s.mapSize.x,y:2/s.mapSize.y,z:1-4/s.mapSize.x,w:1-4/s.mapSize.y})
 s._cascadeData=[new Vector4(-1e10,50,45,0),new Vector4(45,190,176,0)]
 s.updateMatrices=(_,cam)=>{
  for(let i=0;i<2;i++)matrices[i].makeTranslation(cam.position.x+i,cam.position.y,cam.position.z)
 }
 return sun
}

test('authored cascade matrices, volumes, guard bands, masks and retained depth change together',()=>{
 const sun=authoredSun(),eye=new PerspectiveCamera()
 const s=sun.shadow
 eye.layers.set(4)
 s.refreshFar=()=>false
 prepareShadow(sun,eye,512)
 assert.equal(s.renderCount,2)
 assert.equal(s.map.width,256);assert(s.map.depthOnly)
 assert.deepEqual(s.cameras.map(cam=>cam.evViewport),[[2,2,124,124],[130,2,124,124]])
 assert.equal(s.cameras[1].casterVolume,s.getFrustum(1))
 assert.equal(s.cameras[0].casterMask,eye.layers.mask)
 s.camera.layers.set(3)
 eye.position.x=9
 prepareShadow(sun,eye,512)
 assert.equal(s.renderCount,1)
 assert.equal(s.getMatrix(0).elements[12],9)
 assert.equal(s.getMatrix(1).elements[12],1)
 assert.equal(s.cameras[0].casterMask,8)
 const draws=[]
 const device={createShaderModule:()=>({}),createRenderPipeline:desc=>{
  assert.equal(desc.depthStencil.depthCompare,'always')
  assert.equal(desc.depthStencil.depthWriteEnabled,true)
  return {}
 }}
 const pass=(_,view,clearColor,clearDepth)=>{
  assert.equal(clearColor,false)
  draws.push(clearDepth?'clear':'load')
  return {setViewport:(...values)=>draws.push(values),setPipeline(){},draw:n=>draws.push(n)}
 }
 const view={width:256,height:128}
 beginShadowPass({device},view,s,pass)
 assert.deepEqual(draws,['load',[0,0,128,128,0,1],3])
 prepareShadow(sun,eye,128)
 assert.equal(s.renderCount,2)
 assert.equal(s.map.width,128)
 assert.equal(s.getMatrix(1).elements[12],10)
 beginShadowPass({device},view,s,pass)
 assert.equal(draws.at(-1),'clear')
})

function arena(words){
 const buffer=new ArrayBuffer(words*4)
 return {floats:new Float32Array(buffer),ints:new Int32Array(buffer),uints:new Uint32Array(buffer)}
}
function field(name,type,offset,stride,count=0){return {name,type,offset,stride,count}}
function same(data,index,array){
 assert.deepEqual([...data.slice(index,index+array.length)],Array.from(array,Math.fround))
}

test('custom draw light values stay in the requested space and reset for unlit views',()=>{
 const eye=new PerspectiveCamera(),world=new Scene(),lights=new Lights(),sun=authoredSun()
 const hemi=new HemisphereLight(0x0000ff,0x00ff00,1.5)
 const out=new Float32Array(lightBytes/4)
 world.environment=new Texture();world.environmentIntensity=.6;world.environmentRotation.y=.5
 eye.position.set(7,8,9);eye.rotation.y=.45;eye.updateMatrixWorld();hemi.updateMatrixWorld()
 lights.pushLight(sun);lights.pushLight(hemi)
 const s=prepareShadow(sun,eye,512)
 const m=new MeshStandardMaterial({envMapIntensity:.35}),mesh=new Mesh(undefined,m)
 mesh.receiveShadow=true
 const a=arena(96),data=a.floats,v={eye,world,lights}
 const pack={fields:[
  field('sunShadowMatrix','mat4',0,16,2),field('sunShadowCascade','vec4',32,4,2),
  field('evSunDirection','vec3',40,3),field('evSunColor','vec3',44,3),
  field('evHemisphereAxis','vec3',48,3),field('evSkyColor','vec3',52,3),
  field('evGroundColor','vec3',56,3),field('evShadowParams','vec4',60,4),
  field('receiveShadow','bool',64,1),field('envMapRotation','mat3',68,12),
  field('envMapIntensity','float',80,1)
 ]}
 const draw=()=>{
  writeLights(out,0,lights,eye,world,true)
  writeDraw(a,0,pack,{},mesh,m,v,{})
 }
 draw()
 same(data,0,s.getMatrix(0).elements)
 same(data,16,s.getMatrix(1).elements)
 same(data,32,[-1e10,50,45,0,45,190,176,0])
 same(data,40,sun.position.clone().transformDirection(eye.matrixWorldInverse).toArray())
 same(data,44,[3,0,0])
 same(data,48,hemi.position.clone().transformDirection(eye.matrixWorldInverse).toArray())
 same(data,52,[0,0,1.5]);same(data,56,[0,1.5,0])
 same(data,60,[-.0004,.045,2,.8])
 assert.equal(a.ints[64],1)
 const rotation=new Matrix3().setFromMatrix4(new Matrix4().makeRotationFromEuler(world.environmentRotation)).transpose()
 for(let i=0;i<3;i++)same(data,68+i*4,rotation.elements.slice(3*i,3*i+3))
 same(data,80,[.6])
 // Built-in view-space lighting still uses the per-surface scale.
 writeDraw(a,0,{fields:[field('envMapIntensity','float',80,1)]},{},mesh,m,v,{})
 same(data,80,[.35])
 lights.init();world.environment=null;mesh.receiveShadow=false
 draw()
 assert.equal(a.ints[64],0)
 assert(data.slice(0,40).every(x=>x===0))
 same(data,44,[0,0,0]);same(data,52,[0,0,0]);same(data,60,[0,0,0,0])
 assert.equal(data[80],0)
})

test('packed vector and matrix arrays respect std140 strides for flat and object sources',()=>{
 const a=arena(84),v={eye:new PerspectiveCamera()}
 const pack={fields:[
  field('weights','float',0,4,2),field('pairs','vec2',8,4,2),
  field('signed','ivec3',16,4,2),field('index','uvec3',24,4,2),
  field('matrix','mat3',32,12,2),field('axes','mat3',56,12,2)
 ]}
 const values=Float32Array.from({length:18},(_,i)=>i+1)
 const custom={
  weights:{value:[.125,.375]},pairs:{value:[1,2,3,4]},
  signed:{value:Int32Array.of(-1,-2,-3,-4,-5,-6)},
  index:{value:[new Vector3(1,2,3),new Vector3(4,5,0xffffffff)]},
  matrix:{value:values},axes:{value:[new Matrix3().fromArray(values),new Matrix3().fromArray(values,9)]}
 }
 writeDraw(a,0,pack,custom,{},{},v,{})
 same(a.floats,0,[.125,0,0,0,.375,0,0,0,1,2,0,0,3,4,0,0])
 assert.deepEqual([...a.ints.slice(16,24)],[-1,-2,-3,0,-4,-5,-6,0])
 assert.deepEqual([...a.uints.slice(24,32)],[1,2,3,0,4,5,0xffffffff,0])
 assert.deepEqual(a.floats.slice(32,56),a.floats.slice(56,80))
 for(let i=0;i<6;i++)same(a.floats,32+i*4,values.slice(i*3,i*3+3))
 custom.axes.value.pop()
 writeDraw(a,0,pack,custom,{},{},v,{})
 assert(a.floats.slice(68,80).every(x=>x===0))
})

test('shared skeletons update once per view and palette padding cannot overwrite adjacent fields',()=>{
 const palette=new Float32Array(64).fill(91)
 let updates=0
 const skeleton={bones:[{}],boneMatrices:palette,update(){this.boneMatrices[7]=++updates}}
 const mesh={skeleton,bindMatrix:new Matrix4().makeTranslation(3,4,5),bindMatrixInverse:new Matrix4().makeTranslation(-3,-4,-5)}
 const a=arena(80),v={drawNumber:1,eye:new PerspectiveCamera()},renderer={}
 const pack={fields:[field('bindMatrix','mat4',0,16),field('bindMatrixInverse','mat4',16,16),field('evBones','mat4',32,16,1)]}
 const draw=r=>writeDraw(a,0,pack,{},mesh,{},v,r)
 draw(renderer);draw(renderer)
 assert.equal(updates,1)
 same(a.floats,12,[3,4,5,1]);same(a.floats,28,[-3,-4,-5,1]);same(a.floats,32,palette.slice(0,16))
 assert.equal(a.floats[48],0)
 draw({});assert.equal(updates,2)
 v.drawNumber++;draw(renderer);assert.equal(updates,3)
 skeleton.bones.push({})
 assert.throws(()=>draw(renderer),/palette/)
})

test('view templates share one packing per layout without freezing overrides or material values',()=>{
 const eye=new PerspectiveCamera(),world=new Scene(),lights=new Lights(),sun=authoredSun()
 const v={eye,world,lights}
 const out=new Float32Array(lightBytes/4),page=arena(128)
 const pack={fields:[field('cameraPosition','vec3',0,3),field('evSunColor','vec3',4,3),
  field('weight','float',8,1),field('flags','uint',9,1),field('receiveShadow','bool',10,1),
  field('opacity','float',11,1),field('modelMatrix','mat4',12,16)]}
 let reads=0,weight=4
 const cells={weight:{get value(){reads++;return weight}},flags:{value:0xffffffff}}
 const renderer={options:{viewUniforms:cells}}
 const mesh=new Mesh(),material=new MeshStandardMaterial()
 lights.pushLight(sun)
 function begin(x){
  eye.position.set(x,0,1);eye.updateMatrixWorld()
  writeLights(out,0,lights,eye,world,false)
 }
 const draw=(at,custom)=>writeDraw(page,at,pack,custom,mesh,material,v,renderer)
 begin(1)
 draw(0,{...cells})
 mesh.receiveShadow=true;material.opacity=.25;mesh.matrixWorld.makeTranslation(4,5,6)
 draw(32,{...cells})
 assert.equal(reads,1)
 same(page.floats,32,[1,0,1]);same(page.floats,36,[3,0,0]);same(page.floats,40,[4])
 assert.equal(page.uints[41],0xffffffff)
 assert.equal(page.ints[10],0);assert.equal(page.ints[42],1)
 assert.equal(page.floats[43],.25)
 same(page.floats,56,[4,5,6,1])
 draw(64,{...cells,weight:{value:8}})
 assert.equal(page.floats[72],8)
 draw(64,cells)
 assert.equal(page.floats[72],4)
 assert.equal(reads,1)
 sun.intensity=2;weight=7
 begin(9);draw(96,cells)
 assert.equal(reads,2)
 same(page.floats,96,[9,0,1]);same(page.floats,100,[2,0,0]);same(page.floats,104,[7])
})

test('inheriting a caster layer leaves a one-camera directional light authorable',()=>{
 const light=authoredSun(),s=light.shadow,eye=new PerspectiveCamera()
 s.getViewportCount=()=>1;s.getFrameExtents=()=>({x:1,y:1})
 s.getCamera=()=>s.camera;s.getMatrix=undefined
 s.updateMatrices=()=>{};s.refreshFar=()=>false
 eye.layers.set(4)
 prepareShadow(light,eye,1024)
 assert.equal(s.cameras.length,1)
 assert.equal(s.renderCount,1)
 assert.equal(s.cameras[0].casterMask,16)
 assert.equal(s.camera.layers.mask,1)
 eye.layers.set(5)
 prepareShadow(light,eye,1024)
 assert.equal(s.cameras[0].casterMask,32)
 s.camera.layers.set(6)
 prepareShadow(light,eye,1024)
 assert.equal(s.cameras[0].casterMask,64)
})

test('the first shadow atlas and the first direct light stay paired',()=>{
 const lights=new Lights(),ambientSun=new SunLight(),first=authoredSun(),second=authoredSun()
 const eye=new PerspectiveCamera()
 for(const sun of [ambientSun,first,second]){
  lights.pushLight(sun)
  if(sun.castShadow)lights.pushShadow(sun)
 }
 prepareShadow(first,eye,512)
 writeLights(new Float32Array(lightBytes/4),0,lights,eye,new Scene(),true)
 assert.equal(lights.shadow,first.shadow)
 assert.equal(lights.direct[0],lights.state.shadowsArray[0])
})

test('animated palettes are written once between shared fields and follow panning',()=>{
 const world=new Scene(),eye=new PerspectiveCamera(),lights=new Lights(),v={eye,world,lights}
 const data=new Float32Array(lightBytes/4)
 const palette=new Float32Array(64).fill(13)
 const mesh={skeleton:{bones:Array(4),boneMatrices:palette,update(){}}}
 const cells={time:{value:3.5},code:{value:0xffffffff}}
 const renderer={options:{viewUniforms:cells}}
 const pack={fields:[field('cameraPosition','vec3',0,3),field('evBones','mat4',4,16,4),
  field('time','float',68,1),field('code','uint',69,1),field('opacity','float',70,1)]}
 const a=arena(256),copies=[],address=128
 const set=a.floats.set.bind(a.floats)
 a.floats.set=(array,offset)=>{copies.push([offset,array.length]);set(array,offset)}
 for(let i=1;i<=3;i++){
  v.drawNumber=i
  eye.position.set(i,2,i*10);eye.updateMatrixWorld()
  writeLights(data,0,lights,eye,world,false)
  cells.time.value=i/4
  palette[0]=i
  copies.length=0
  writeDraw(a,address,pack,cells,mesh,{opacity:i/8},v,renderer)
  same(a.floats,address,[i,2,i*10]);same(a.floats,address+4,palette)
  assert.equal(a.floats[address+68],i/4)
  assert.equal(a.uints[address+69],0xffffffff)
  assert.equal(a.floats[address+70],i/8)
  const poseWrites=copies.filter(([start,n])=>start<address+68&&start+n>address+4)
  assert.deepEqual(poseWrites,[[address+4,64]])
 }
 assert.equal(pack.fields[2].offset,68)
})

test('camera arrays can change eye without changing a shared light revision',()=>{
 const v={camera:{isArrayCamera:true},lights:new Lights(),world:new Scene()}
 const shared={time:{value:5}},r={options:{viewUniforms:shared}},a=arena(32)
 const pack={fields:[field('cameraPosition','vec3',0,3),field('time','float',3,1),field('projectionMatrix','mat4',4,16)]}
 for(const x of [-1,1]){
  v.eye=new PerspectiveCamera(50+x,1,.1,80)
  v.eye.position.x=x;v.eye.updateMatrixWorld()
  writeDraw(a,0,pack,shared,{},{},v,r)
  same(a.floats,0,[x,0,0,5]);same(a.floats,4,v.eye.projectionMatrix.elements)
 }
})

test('vector array packing supports changing vectors, mixed arrays and missing values',()=>{
 const pack={fields:[field('poses','vec4',0,4,4),field('axes','vec3',16,4,3)]}
 const custom={poses:{value:[new Vector4(1,2,3,4),[5,6,7,8],new Vector4(9,10,11,12)]},
  axes:{value:[new Vector3(3,4,5),[9,8,7]]}}
 const a=arena(32)
 a.floats.fill(-1)
 writeDraw(a,0,pack,custom,{},{},{},{})
 same(a.floats,0,[1,2,3,4,5,6,7,8,9,10,11,12,0,0,0,0])
 same(a.floats,16,[3,4,5,-1,9,8,7,-1,0,0,0])
 custom.poses.value[0].set(4,3,2,1)
 custom.axes.value[0].set(6,5,4)
 writeDraw(a,0,pack,custom,{},{},{},{})
 same(a.floats,0,[4,3,2,1]);same(a.floats,16,[6,5,4])
})
