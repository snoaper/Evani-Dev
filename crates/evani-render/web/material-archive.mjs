import {encodeLibrary} from './library.mjs'

// A lazy material archive contains only portable WGSL, resource reflection
// and exact source keys. No pipeline state, live values or driver binaries.
// The render surface links a pair on its first draw or explicit warm-up.
const version=3

// Naga names temporary values _e123, _e124, ... A change early in a
// shader can shift hundreds of otherwise identical lines by a constant.
// Store relative numbers so those lines intern once. Escape literal dollar
// signs and leave arbitrary identifiers (including leading zeros) alone.
function relative(code){
 let index=0
 return code.replace(/\$|\b_e(0|[1-9]\d{0,9})\b/g,(_,n)=>{
  if(n===undefined)return '$$'
  const step=n-index
  index=Number(n)
  return '$'+step
 })
}
function restore(code){
 let index=0
 return code.replace(/\$(\$|-?\d+)/g,(_,n)=>n==='$'?'$':'_e'+(index+=Number(n)))
}

// New lines are interned in order. A block often contains long stretches
// of adjacent indices. Store [42,43,44,45] as [42,-3] and expand only the
// blocks actually used by the current view. Older blocks have no runs.
function runs(lines){
 const result=[]
 for(let i=0;i<lines.length;){
  result.push(lines[i++])
  let end=i
  while(end<lines.length&&lines[end]===lines[end-1]+1)end++
  if(end-i>=2){result.push(i-end);i=end}
 }
 return result
}
function readBlock(ids,table){
 const lines=[]
 for(let i=0;i<ids.length;i++){
  const n=ids[i]
  if(n>=0){lines.push(table[n]);continue}
  const start=ids[i-1]
  if(!(start>=0&&start-n<table.length))throw Error('Invalid material line run')
  for(let j=start+1;j<=start-n;j++)lines.push(table[j])
 }
 return lines.join('\n')
}

// Encode a library snapshot. A second dictionary stores repeated blocks
// of source lines between blank lines, typically declarations or functions.
// Keep keys, modules and reflection separate so gzip can see nearby repeats.
export function encodeMaterialArchive({entries}){
 const seen=new Map(),modules=[]
 // A family of surfaces often uses precisely the same texture slots,
 // vertex layout and camera parameters. Intern individual uniform fields
 // as well, so one extra parameter needn't duplicate the whole layout.
 const reflection=[],descriptors=new Map()
 function intern(value){
  const key=JSON.stringify(value)
  let id=descriptors.get(key)
  if(id===undefined){
   id=reflection.length
   descriptors.set(key,id)
   reflection.push(value)
  }
  return id
 }
 function module(code){
  let id=seen.get(code)
  if(id===undefined){
   id=modules.length
   seen.set(code,id)
   modules.push(relative(code))
  }
  return id
 }
 const records=entries.map(({key,vert,frag,pack,attributes,textures,locations,interstage,outputCount})=>({
  size:key.length,vert:module(vert),frag:module(frag),
  pack:intern({...pack,fields:pack.fields.map(intern)}),attributes:intern(attributes),textures:intern(textures),
  locations,interstage,outputCount
 }))
 const sources=entries.map(({key})=>key).concat(modules)
 const {table,shaders}=encodeLibrary({entries:sources.map(key=>({key,vert:'',frag:''})),pipelines:[]})
 const blocks=[],index=new Map()
 const code=shaders.map(({key})=>{
  const result=[]
  for(let i=0;i<key.length;){
   const start=i
   while(i<key.length&&table[key[i++]]!==''){}
   const part=key.slice(start,i),name=part.join(',')
   let id=index.get(name)
   if(id===undefined){
    id=blocks.length
    index.set(name,id)
    blocks.push(part)
   }
   result.push(id)
  }
  return result
 })
 // Keep similar declarations together inside gzip's sliding window.
 // The remapping is offline, so runtime lookups still index straight in.
 const packed=blocks.map(runs)
 const order=packed.map((_,i)=>i).sort((a,b)=>{
  const x=table[packed[a][0]],y=table[packed[b][0]]
  return x<y?-1:x>y?1:packed[a].length-packed[b].length
 })
 const remap=new Uint32Array(order.length)
 order.forEach((id,pos)=>{remap[id]=pos})
 for(const row of code)for(let i=0;i<row.length;i++)row[i]=remap[row[i]]
 return {version,table,blocks:order.map(id=>packed[id]),code,records,reflection}
}

export function materialArchive(data){
 if(data==null)return null
 const inline=data.version===1
 if((!inline&&((data.version!==2&&data.version!==version)||!Array.isArray(data.reflection)))||
    !['table','blocks','code','records'].every(k=>Array.isArray(data[k])))
  throw Error('Invalid material archive')
 const {table,blocks,code,records,reflection}=data
 const text=[],compiled=[],layouts=[],lengths=new Map()
 // Version 1 embedded each descriptor directly in the record. Keep it
 // readable for existing kits and previously published material packs.
 const descriptor=value=>inline?value:reflection[value]
 const layout=id=>inline?id:(layouts[id]??={...reflection[id],fields:reflection[id].fields.map(descriptor)})
 const block=i=>text[i]??=readBlock(blocks[i],table)
 const module=i=>compiled[i]??=restore(code[records.length+i].map(block).join('\n'))
 // Avoid reconstructing and retaining every expanded source on startup.
 // Length narrows the search. Match every character, including separators,
 // before reusing a compiled pair. Edited materials take the normal path.
 for(let i=0;i<records.length;i++){
  const n=records[i].size
  let group=lengths.get(n)
  if(!group)lengths.set(n,group=[])
  group.push(i)
 }
 const lookup=key=>{
  const candidates=lengths.get(key.length)
  if(!candidates)return
  next:for(const i of candidates){
   let at=0
   for(const id of code[i]){
    const word=block(id)
    if(!key.startsWith(word,at))continue next
    at+=word.length
    if(at<key.length&&key.charCodeAt(at++)!==10)continue next
   }
   if(at!==key.length)continue
   const {vert,frag,pack,attributes,textures,locations,interstage,outputCount}=records[i]
   // A device may require non-filtering bindings for some float textures.
   return {vert:module(vert),frag:module(frag),pack:layout(pack),attributes:descriptor(attributes),
    textures:descriptor(textures).map(t=>({...t})),locations,interstage,outputCount}
  }
 }
 // Offline validation can enumerate exact keys without knowing the
 // dictionary representation or expanding all modules at startup.
 lookup.keyAt=i=>code[i].map(block).join('\n')
 // A resident program already owns its source key and both WGSL strings.
 // Drop the expanded dictionary and keep decoded stages shared by live
 // programs. The original book and reflection stay usable for any revisit.
 lookup.trimDecoded=keep=>{
  text.length=0
  let dropped=0
  for(let i=0;i<compiled.length;i++){
   const source=compiled[i]
   if(source===undefined||keep?.has(source))continue
   compiled[i]=undefined
   dropped++
  }
  return dropped
 }
 return lookup
}
