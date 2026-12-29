import {fragmentFor} from './programs.mjs'
// Portable WGSL and pipeline descriptions. No opaque driver binaries or
// application state. Keys include the full material source, defines, layouts
// and pass formats, so an edited surface misses the cache and compiles anew.
export const revision=1
const labels=['key','vert','frag']
export function snapshot(programs){
 // Runtime ids stay unique across scene changes. A portable library uses
 // dense local indices so discarded shaders leave no holes in the table.
 const entries=[],ids=new Map()
 for(const [key,p] of programs.cache){
  const {label,vert,frag,textures,pack,attributes,locations,interstage,outputCount}=p
  ids.set(p.id,entries.length)
  entries.push({label,key,vert,frag,textures,pack,attributes,locations,interstage,outputCount})
 }
 const pipelines=[]
 for(const [key,item] of programs.pipelines){
  const {desc,signature}=item
  const id=ids.get(item.programID??parseInt(key,10))
  if(item.failure||item.retired||id===undefined)continue
  pipelines.push({id,signature,extra:key.slice(key.indexOf(':')),buffers:desc.vertex.buffers,
   targets:desc.fragment.targets,primitive:desc.primitive,multisample:desc.multisample,depthStencil:desc.depthStencil})
 }
 return {entries,pipelines}
}

// Repeated functions, bind declarations and generated matrix expressions
// have identical lines across many surface permutations. Intern once before
// compressing so the transport need not retain a large dictionary window.
export function encodeLibrary(recording){
 const {entries,pipelines}=recording
 const table=[],ids=new Map()
 function lines(code){
  return code.split('\n').map(l=>{
   if(!ids.has(l)){ids.set(l,table.length);table.push(l)}
   return ids.get(l)
  })
 }
 const shaders=entries.map(e=>{
  const row={...e}
  for(const key of labels)row[key]=lines(row[key])
  return row
 })
 return {revision,table,shaders,pipelines}
}
function unpack(table,src){
 const result={...src}
 for(const k of labels){
  const names=src[k],words=new Array(names.length)
  for(let i=0;i<names.length;i++){
   const line=table[names[i]]
   if(typeof line!=='string')throw Error('Missing shader source line')
   words[i]=line
  }
  result[k]=words.join('\n')
 }
 return result
}

export async function prime(programs,data,format,{cancelled=()=>false,available=()=>true,slice=6}={}){
 const device=programs.device,limits=device.limits
 if(data.revision!==revision||!Array.isArray(data.table)||!Array.isArray(data.pipelines)||!Array.isArray(data.shaders))throw Error('Invalid pipeline library')
 // Material sampler constraints can differ on mobile adapters. The regular
 // compiler knows whether a device requires non-filtering float bindings.
 if(!device.features.has('float32-filterable'))return {prepared:0,skipped:data.pipelines.length}
 const jobs=[],linked=new Map()
 let until=performance.now()+slice,skipped=0
 for(const state of data.pipelines){
  if(performance.now()>until){
   await new Promise(resolve=>setTimeout(resolve,0))
   until=performance.now()+slice
  }
  while(!cancelled()&&!available())await new Promise(resolve=>setTimeout(resolve,150))
  if(cancelled())break
  const input=data.shaders[state.id]
  if(!input||state.buffers.length>limits.maxVertexBuffers||input.locations>limits.maxVertexAttributes||
     input.interstage>limits.maxInterStageShaderVariables||
     input.textures.length>Math.min(limits.maxSampledTexturesPerShaderStage,limits.maxSamplersPerShaderStage)){
   skipped++;continue
  }
  let program=linked.get(state.id)
  // A sliced or paused library can resume after a scene trim.
  if(!program||program.residency?.cards===null){
   const {key,label,...result}=unpack(data.table,input)
   program=programs.cache.get(key)
   if(!program){
    program=programs.link(result,label)
    programs.cache.set(key,program)
   }
   linked.set(state.id,program)
  }
  programs.touch?.(program)
  const screen=state.signature.includes('/screen/')
  const adjust=s=>screen?s.replace(/(?:rgba8unorm|bgra8unorm)\/screen\//,format+'/screen/'):s
  const signature=adjust(state.signature)
  const k=program.id+adjust(state.extra)
  if(programs.pipelines.has(k))continue
  const targets=screen?state.targets.map((t,i)=>i?t:{...t,format}):state.targets
  const desc={label:program.label,layout:program.pipelineLayout,
   vertex:{module:program.vertex,entryPoint:'main',buffers:state.buffers},
   fragment:{module:fragmentFor(programs,program,signature),entryPoint:'main',targets},
   primitive:state.primitive,depthStencil:state.depthStencil,multisample:state.multisample}
  const job=programs.prepare(k,signature,desc,program,true)
  jobs.push(job.pending.then(()=>{if(job.failure&&programs.pipelines.get(k)===job)programs.pipelines.delete(k)}))
 }
 await Promise.all(jobs)
 return {prepared:jobs.length,skipped}
}
