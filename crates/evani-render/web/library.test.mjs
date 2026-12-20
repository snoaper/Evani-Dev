import test from 'node:test'
import assert from 'node:assert/strict'
import {prime,snapshot,encodeLibrary} from './library.mjs'

const key='opaque\nlayer\n#include <colour>'
const state={id:0,signature:'rgba8unorm/screen/4/triangle-list',extra:':rgba8unorm/screen/4/triangle-list:[]',
 targets:[{format:'rgba8unorm',writeMask:15}],buffers:[],primitive:{},multisample:{count:4}}
function recording(){
 const shader={key,label:'chrome',vert:'fn vertex(){}\n',frag:'fn fragment(){}\n',textures:[],pack:{bytes:256},attributes:[],locations:1,interstage:2}
 return {entries:[shader],pipelines:[state]}
}
function setup(){
 const cache=new Map(),pipelines=new Map()
 const device={limits:{maxVertexBuffers:8,maxInterStageShaderVariables:16,maxVertexAttributes:16,
  maxSamplersPerShaderStage:16,maxSampledTexturesPerShaderStage:16},features:new Set(['float32-filterable'])}
 return {cache,pipelines,device,link:(a,label)=>({...a,label,id:cache.size}),
  prepare(k,signature,desc){
   const record={signature,desc,pending:Promise.resolve()}
   pipelines.set(k,record);return record
  }}
}
test('book restores exact program, render target and portable GPU byte layout',async()=>{
 const p=setup(),book=encodeLibrary(recording())
 assert.deepEqual(await prime(p,book,'bgra8unorm'),{prepared:1,skipped:0})
 assert.equal(p.cache.get(key).vert,'fn vertex(){}\n')
 assert.equal(p.pipelines.get('0:bgra8unorm/screen/4/triangle-list:[]').desc.fragment.targets[0].format,'bgra8unorm')
 assert.equal((await prime(p,book,'bgra8unorm')).prepared,0)
 const copy=snapshot(p)
 assert.equal(copy.entries[0].key,key)
 assert.equal(copy.pipelines[0].id,0)
 assert.equal(copy.pipelines[0].signature,'bgra8unorm/screen/4/triangle-list')
 assert.equal(book.pipelines[0].targets[0].format,'rgba8unorm')
})
test('unavailable features and excessive bindings leave the dynamic path active',async()=>{
 const p=setup(),book=encodeLibrary(recording())
 p.device.features.clear()
 assert.equal((await prime(p,book,'rgba8unorm')).skipped,1)
 p.device.features.add('float32-filterable')
 p.device.limits.maxVertexAttributes=0
 assert.equal((await prime(p,book,'rgba8unorm')).skipped,1)
 assert.equal(p.cache.size,0)
 assert.equal(p.pipelines.size,0)
 await assert.rejects(prime(p,{},'rgba8unorm'),/Invalid pipeline/)
})
test('a busy foreground can postpone work or retire a pending library without creating resources',async()=>{
 const p=setup(),book=encodeLibrary(recording())
 let paused=true,retired=false
 const options={available:()=>!paused,cancelled:()=>retired}
 const pending=prime(p,book,'rgba8unorm',options)
 assert.equal(p.cache.size,0)
 retired=true
 assert.deepEqual(await pending,{prepared:0,skipped:0})
 assert.equal(p.cache.size,0)
 retired=false
 const retry=prime(p,book,'rgba8unorm',options)
 assert.equal(p.pipelines.size,0)
 paused=false
 assert.deepEqual(await retry,{prepared:1,skipped:0})
 assert.equal(p.pipelines.size,1)
})

test('a solid depth-only fragment can be restored while other draws retain their exact material',async()=>{
 const {solidPrepass,fragmentFor}=await import('./programs.mjs')
 const p=setup(),book=encodeLibrary(recording())
 const row=book.pipelines[0]={...state,signature:state.signature+'/solid',extra:state.extra+'/solid'}
 row.targets=[{format:'rgba8unorm',writeMask:0}]
 const empty={}
 p.module=(s,label)=>{assert.match(s,/^@fragment fn main\(\) \{\}$/);return empty}
 const m={colorWrite:false,depthTest:true,depthWrite:true}
 const o={solidCoverage:true}
 assert(solidPrepass(o,m,false))
 for(const change of [{colorWrite:true},{alphaTest:.1},{depthTest:false},{depthWrite:false},{transparent:true},{alphaMap:{}},{alphaToCoverage:true}]){
   assert(!solidPrepass(o,{...m,...change},false))
 }
 assert(!solidPrepass(o,m,true))
 assert(!solidPrepass({},m,false))
 await prime(p,book,'rgba8unorm')
 assert.equal([...p.pipelines.values()][0].desc.fragment.module,empty)
 const filled={fragment:{}}
 assert.equal(fragmentFor(p,filled,state.signature),filled.fragment)
})

test('only the presentation attachment follows the host display format',async()=>{
 const p=setup(),src=recording()
 src.pipelines[0]={...state,signature:'rgba8unorm/screen/1/history/rgba16float',
  extra:':rgba8unorm/screen/1/history/rgba16float:[]',
  targets:[{format:'rgba8unorm'},{format:'rgba16float'}]}
 const book=encodeLibrary(src)
 await prime(p,book,'bgra8unorm')
 const entry=[...p.pipelines.values()][0]
 assert.deepEqual(entry.desc.fragment.targets.map(t=>t.format),['bgra8unorm','rgba16float'])
 assert.equal(entry.signature,'bgra8unorm/screen/1/history/rgba16float')
})
