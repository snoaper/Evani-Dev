import test from 'node:test'
import assert from 'node:assert/strict'
import {Programs} from './programs.mjs'

// Exercise the actual material cache and shader translator inputs. No GPU is
// needed to verify the layout keys in previously compiled shader archives.
function fixture(){
 const inspected=[]
 const renderer={
  device:{
   features:new Set(['float32-filterable']),
   createShaderModule:()=>({getCompilationInfo:async()=>({messages:[]})}),
   createBindGroupLayout:()=>({}),createPipelineLayout:()=>({})
  },
  debugShaders:true,inspect(label,files){assert.equal(this,renderer);inspected.push({label,files})},
  info:{programs:[]},properties:{get:()=>({})},
  options:{materialLayers(m,o,g,settings){
   const value=m.onBeforeCompile?.(settings)??(m.defines.LITE?'.25':'.5')
   return {mode:'custom',flags:{...m.defines},uniforms:m.uniforms,
    vs:'void main(){gl_Position=vec4(position,1.);}',
    fs:'void main(){gl_FragColor=vec4('+value+');}'}
  }}
 }
 const p=new Programs(renderer,{material:code=>code})
 const m={name:'animated',version:0,uniforms:{},defines:{LITE:false}}
 const geometry={attributes:{position:{}},morphTargetsRelative:true,morphAttributes:{normal:[{}]}}
 const actor={geometry,isSkinnedMesh:true,skeleton:{bones:Array(3)},morphTargetInfluences:[.5,.4],morphTexture:{image:{width:4}}}
 const find=(view={},node=actor)=>p.find(node,m,node.geometry,view)
 const keys=()=>Array.from(p.cache.keys(),key=>key.split('|')[0])
 return {actor,m,p,find,keys,inspected}
}

test('animation layout keys retain the archive spelling across camera and pose changes',()=>{
 const {actor:a,find,keys,inspected}=fixture()
 const initial=find(),depth=find({depthOnly:true}),clip=find({clip:true})
 a.morphTargetInfluences[0]=.9
 assert.equal(find({eye:{position:{x:12}}}),initial)
 assert.equal(find({depthOnly:true}),depth)
 assert.equal(find({clip:true}),clip)
 assert.deepEqual(keys(),['0-3-2-1-1-I4','64-3-2-1-1-I4','32-3-2-1-1-I4'])
 assert.equal(inspected.length,3)
 assert.match(inspected[0].label,/animated/)
 assert.match(inspected[0].files.fragment,/vec4\(\.5\)/)
})

test('one material can specialize the colour pass of some meshes without changing the others or depth',()=>{
 const {actor:a,m,find,keys,inspected}=fixture()
 m.onBeforeCompile=({materialVariant:n})=>n===2?'.75':'.5'
 const base=find(),depth=find({depthOnly:true}),inside={...a,gpuMaterialVariant:2}
 const solid=find({},inside)
 assert.notEqual(solid,base)
 assert.match(inspected[2].files.fragment,/vec4\(\.75\)/)
 assert.equal(find({depthOnly:true},inside),depth)
 assert.equal(find(),base)
 assert.equal(find({},inside),solid)
 assert.deepEqual(keys(),['0-3-2-1-1-I4','64-3-2-1-1-I4','0-3-2-1-1-I4@2'])
 inside.gpuMaterialVariant=0
 assert.equal(find({},inside),base)
 for(const bad of [-1,0.2,Infinity,65536,'2',true]) {
  inside.gpuMaterialVariant=bad
  assert.throws(()=>find({},inside),/Invalid gpuMaterialVariant/)
 }
})

test('more animated passes than retained keys revisit the same programs in reverse order',()=>{
 const {actor:a,find,keys,inspected}=fixture()
 const views=[{}, {depthOnly:true}, {clip:true}, {world:{fog:{}}}, {screen:true}, {clip:true,screen:true}]
 const variants=views.map(v=>find(v))
 for(let i=views.length-1;i>=0;i--){
  a.morphTargetInfluences[1]=i/6
  assert.equal(find(views[i]),variants[i])
 }
 assert.deepEqual(keys(),[0,64,32,16,8,40].map(n=>n+'-3-2-1-1-I4'))
 assert.equal(inspected.length,views.length)
})

test('old layouts cannot leak into resized palettes, absolute morphs or instance textures',()=>{
 const {actor:a,find,keys}=fixture()
 const first=find(),other={...a,skeleton:{bones:Array(20)}}
 assert.notEqual(find({},other),first)
 assert.equal(find(),first)
 a.skeleton.bones.length=6;find()
 a.morphTargetInfluences.length=3;find()
 a.geometry.morphTargetsRelative=false;find()
 a.geometry.morphAttributes.normal=[];find()
 a.morphTexture.image.width=7;find()
 a.morphTexture=null;find()
 a.skeleton={bones:[],boneMatrices:new Float32Array(16*11),boneTexture:{}};find()
 a.skeleton.boneMatrices=new Float32Array(16*12);find()
 assert.deepEqual(keys(),['0-3-2-1-1-I4','0-20-2-1-1-I4','0-6-2-1-1-I4','0-6-3-1-1-I4',
  '0-6-3-0-1-I4','0-6-3-0-0-I4','0-6-3-0-0-I7','0-6-3-0-0','134217728-11-3-0-0','134217728-12-3-0-0'])
})

test('mobile quality, source hook replacement and scene eviction refresh animated bindings',()=>{
 const {m,p,find}=fixture()
 p.beginScene()
 const high=find()
 m.defines.LITE=true;m.version++
 const low=find()
 assert.notEqual(low.id,high.id)
 assert.match(low.frag,/vec4\(\.25\)/)
 m.onBeforeCompile=()=>'.75'
 const edited=find()
 assert.notEqual(edited.id,low.id)
 assert.match(edited.frag,/vec4\(\.75\)/)
 m.onBeforeCompile=undefined;m.defines.LITE=false;m.version++
 assert.equal(find().id,high.id)
 p.beginScene();p.beginScene()
 assert.equal(p.trimScenes(0),3)
 assert.equal(high.residency.cards,null)
 const restored=find()
 assert.notEqual(restored.id,high.id)
 assert.equal(restored.frag,high.frag)
 assert.equal(find(),restored)
})
