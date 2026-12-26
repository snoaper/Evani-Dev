// Attribute and index storage. Typed streams keep their original GPU
// formats when possible. Unsupported three-channel packed formats are
// expanded once at upload, leaving the collision buffers untouched.
const vertex=32,index=16,upload=8,storage=128
const round=n=>Math.ceil(n/4)*4
function resolve(a,o,g){
 if(a.name==='instanceMatrix')return o.instanceMatrix
 if(a.name==='instanceColor')return o.instanceColor
 if(a.name.startsWith('evMorph'))return g.morphAttributes.position[+a.name.slice(7)]
 return g.attributes[a.name]
}
function describe(attribute,a,points){
 const data=attribute.data??attribute
 const n=attribute.itemSize,bytes=data.array.BYTES_PER_ELEMENT
 const step=attribute.stride??data.stride??n
 const slots=n===16?4:1
 let base='',expanded=!!points&&n===16
 if(data.array instanceof Float32Array)base='float32'
 else if(attribute.normalized&&[1,2].includes(bytes)&&[2,4].includes(n)&&step*bytes%4===0){
  base=(data.array instanceof Int16Array||data.array instanceof Int8Array?'snorm':'unorm')+String(bytes*8)
 }else if(!attribute.normalized&&a.type.startsWith('u')&&data.array instanceof Uint32Array)base='uint32'
 else {base='float32';expanded=true}
 const stride=expanded?n*4:step*bytes,offset=expanded?0:(attribute.offset??0)*bytes
 const stepMode=points||data.isInstancedInterleavedBuffer||data.isInstancedBufferAttribute?'instance':'vertex'
 const format=base+(slots>1?'x4':n>1?'x'+n:'')
 const attrs=[]
 for(let i=0;i<slots;i++)attrs.push({shaderLocation:a.location+i,offset:offset+16*i,format})
 return {source:expanded?attribute:data,stepMode,stride,attrs,attribute,expanded,bytes}
}
function uploadBytes(q,buffer,data,offset=0,length=data.byteLength-offset){
 if(!length)return
 const lo=offset-offset%4,hi=round(offset+length)
 if(hi<=data.byteLength){
  q.writeBuffer(buffer,lo,data.buffer,data.byteOffset+lo,hi-lo)
 }else{
  const packed=new Uint8Array(hi-lo)
  packed.set(new Uint8Array(data.buffer,data.byteOffset+lo,data.byteLength-lo))
  q.writeBuffer(buffer,lo,packed)
 }
}
// Keep nearby edits in one queue call. For a few disjoint updates avoid
// copying large untouched gaps. Bound both sorting work and queue traffic.
function uploadRanges(q,buffer,array,ranges){
 const bytes=array.BYTES_PER_ELEMENT
 let splits=ranges.length<=64&&array.byteLength>16384?7:0
 if(splits)for(let i=1;i<ranges.length;i++)if(ranges[i].start<ranges[i-1].start){
  ranges=ranges.slice().sort((a,b)=>a.start-b.start);break
 }
 let start=Infinity,end=0
 for(const r of ranges){
  const lo=Math.max(0,r.start),hi=Math.min(array.length,r.start+r.count)
  if(!(hi>lo))continue
  if(splits&&end&&(lo-end)*bytes>=16384){
   uploadBytes(q,buffer,array,start*bytes,(end-start)*bytes)
   splits--;start=lo
  }
  start=Math.min(start,lo);end=Math.max(end,hi)
 }
 if(end>start)uploadBytes(q,buffer,array,start*bytes,(end-start)*bytes)
}

export function drawRange(g,node,group){
 const start=Math.max(group?.start??0,g.drawRange.start,0)
 const end=Math.min(g.index?.count??g.attributes.position?.count??0,g.drawRange.start+g.drawRange.count,group?group.start+group.count:Infinity)
 const instances=node.isInstancedMesh?node.count:g.isInstancedBufferGeometry?Math.min(g.instanceCount,g._maxInstanceCount??Infinity):1
 if(!(instances>0&&Number.isFinite(instances)&&end>start))return null
 return {start,count:end-start,instances}
}

export class Streams{
 buffers=new WeakMap();layouts=new WeakMap();constants=new Map();owners=new WeakMap();sequence=0
 constructor(device,retire){this.device=device;this.retire=retire}
 constant(name){
  const k=name==='color'||name==='instanceColor'?'color':name==='normal'?'normal':'zero'
  if(!this.constants.has(k)){
   const buffer=this.device.createBuffer({size:64,usage:vertex|upload})
   this.device.queue.writeBuffer(buffer,0,new Float32Array(k==='color'?[1,1,1,1]:k==='normal'?[0,0,1,0]:[0,0,0,1]))
   this.constants.set(k,{buffer})
  }
  return this.constants.get(k)
 }
 describe(program,node,g){
  let graph=this.layouts.get(g)
  if(!graph){graph=new WeakMap();this.layouts.set(g,graph)}
  const key=node.isInstancedMesh?node:g
  let map=graph.get(key)
  if(!map){map=new Map();graph.set(key,map)}
  const previous=map.get(program.id)
  if(previous){
   if(previous.version!==undefined&&previous.version===g.layoutVersion&&
     previous.matrix===node.instanceMatrix&&previous.color===node.instanceColor&&!node.morphTargetInfluences)return previous
   let valid=true
   for(const a of previous.checks)if(resolve(a.input,node,g)!==a.attr){valid=false;break}
   if(valid){previous.version=g.layoutVersion;return previous}
  }
  const slots=[],checks=[],packed=new Map()
  let objects
  for(const a of program.attributes){
   if(a.perObject){
    objects??={arrayStride:0,attributes:[],stepMode:'instance'}
    const n=a.type==='mat3'?3:4
    for(let i=0;i<a.size/n;i++){
     objects.attributes.push({shaderLocation:a.location+i,offset:objects.arrayStride,format:'float32x'+n})
     objects.arrayStride+=n*4
    }
    continue
   }
   const attr=resolve(a,node,g)
   checks.push({input:a,attr})
   if(!attr){
    const attrs=[]
    for(let i=0;i<(a.size===16?4:1);i++)attrs.push({shaderLocation:a.location+i,offset:i*16,format:'float32x4'})
    slots.push({constant:this.constant(a.name),attrs,stride:0,stepMode:'vertex'})
    continue
   }
   const slot=describe(attr,a,node.isPoints)
   if(slot.stepMode==='instance'&&g.isInstancedBufferGeometry)g._maxInstanceCount=Math.min(g._maxInstanceCount??Infinity,attr.count)
   const existing=packed.get(slot.source)
   if(existing){
    existing.attrs.push(...slot.attrs)
   }else{
    packed.set(slot.source,slot);slots.push(slot)
   }
  }
  // The packed object stream needs a real slot even though it lives in
  // the uniform arena and is bound by the caller.
  const limit=this.device.limits.maxVertexBuffers-(objects?1:0)
  if(slots.length>limit)this.interleave(slots,limit)
  const buffers=slots.map(({attrs,stride,stepMode})=>({attributes:attrs,arrayStride:stride,stepMode}))
  if(objects)buffers.push(objects)
  const result={slots,buffers,checks,key:JSON.stringify(buffers),version:g.layoutVersion,objectStride:objects?.arrayStride,
   matrix:node.instanceMatrix,color:node.instanceColor}
  map.set(program.id,result)
  if(!this.owners.has(g)){
   const dispose=()=>{
    g.removeEventListener('dispose',dispose)
    for(const entry of map.values())for(const slot of entry.slots)if(slot.source)this.release(slot.source)
    this.release(g.index)
    this.layouts.delete(g);this.owners.delete(g)
   }
   this.owners.set(g,dispose);g.addEventListener('dispose',dispose)
  }
  return result
 }
 interleave(slots,limit){
  for(const stepMode of ['vertex','instance']){
   const list=slots.filter(s=>s.stepMode===stepMode&&!s.constant&&!s.attribute.isInterleavedBufferAttribute&&s.attribute.itemSize<=4)
   if(list.length<2)continue
   const stride=list.reduce((n,s)=>n+s.attribute.itemSize,0),count=Math.min(...list.map(s=>s.attribute.count))
   const array=new Float32Array(stride*count),attrs=[]
   let offset=0
   for(const s of list){
    const n=s.attribute.itemSize
    attrs.push({shaderLocation:s.attrs[0].shaderLocation,offset:4*offset,format:'float32'+(n>1?'x'+n:'')})
    s.packedOffset=offset;offset+=n
    slots.splice(slots.indexOf(s),1)
   }
   slots.push({source:{version:0,array},packed:list,stepMode,stride:stride*4,attrs})
   if(slots.length<=limit)break
  }
  if(slots.length>limit)throw Error('Vertex input exceeds device stream limit')
 }
 release(source){
  if(!source)return
  const r=this.buffers.get(source)
  if(!r)return
  r.retired=true;r.scratch=null
  for(const b of r.buffers)this.retire(b)
  this.buffers.delete(source)
 }
 get(source,usage,expanded=false){
  const attr=source,data=source.data??source,version=data.version
  let rec=this.buffers.get(source)
  const src=data.array
  if(rec&&rec.version===version&&rec.src===src){rec.seen=this.sequence;return rec.buffer}
  const widen=!expanded&&usage===index&&src instanceof Uint8Array
  const size=Math.max(4,round(expanded?attr.count*attr.itemSize*4:widen?src.length*2:src.byteLength))
  if(!rec||rec.size!==size){
   if(rec)this.release(source)
   rec={size,buffers:[],frame:-1,seen:-1,version:-1,slot:-1}
   this.buffers.set(source,rec)
  }
  // writeBuffer snapshots its input synchronously. Reuse CPU conversion
  // storage on repeated updates, without retaining a copy of static data.
  let array=src
  if(expanded||widen){
   const Type=expanded?Float32Array:Uint16Array
   array=rec.scratch instanceof Type?rec.scratch:new Type(size/Type.BYTES_PER_ELEMENT)
   if(rec.buffer)rec.scratch=array
   if(expanded){
    const n=attr.itemSize
    for(let i=0;i<attr.count;i++)for(let j=0;j<n;j++)array[i*n+j]=attr.getComponent(i,j)
   }else{
    array.set(src)
    if(src.length<array.length)array[src.length]=0
   }
  }
  // The first view may have read last frame's buffer without an upload.
  // Reserve that slot and give each later edit a distinct snapshot until submit.
  if(rec.frame!==this.sequence){
   rec.frame=this.sequence;rec.next=0
   rec.pinned=rec.seen===this.sequence?rec.slot:-1
  }
  const slot=rec.next===rec.pinned?rec.next+1:rec.next
  let buf=rec.buffers[slot]
  // Widening preserves element indices, unlike repacking an interleaved attribute.
  const partial=buf&&slot===rec.slot&&rec.src===src&&!expanded&&data.updateRanges?.length
  if(!buf){
   buf=this.device.createBuffer({size,usage:usage|upload|(usage===index||source.isInstancedBufferAttribute||source.isInstancedInterleavedBuffer?storage:0)})
   rec.buffers[slot]=buf
  }
  if(partial)uploadRanges(this.device.queue,buf,array,data.updateRanges)
  else uploadBytes(this.device.queue,buf,array)
  rec.slot=slot;rec.next=slot+1;rec.buffer=buf;rec.version=version;rec.src=src
  data.clearUpdateRanges?.();data.onUploadCallback?.()
  return buf
 }
 // Layout slots already own their attribute identity. Remember the live
 // allocation as well so a repeated view does not search weak tables once
 // per channel. Always re-check the stream version, CPU array, and disposal.
 resolve(slot,source,usage,expanded=false){
  const rec=slot.stream
  const data=source.data??source
  if(rec&&!rec.retired&&slot.owner===source&&rec.version===data.version&&rec.src===data.array){
   rec.seen=this.sequence;return rec.buffer
  }
  const buffer=this.get(source,usage,expanded)
  slot.owner=source;slot.stream=this.buffers.get(source)
  return buffer
 }
 changed(layout,g,prior,compact){return this.bind(null,layout,g,prior,compact)}
 bind(pass,layout,g,prior,compact){
  let changed=false
  const slots=layout.slots
  for(let i=0;i<slots.length;i++){
   const slot=slots[i]
   if(slot.packed){
    for(const p of slot.packed){
     const a=p.attribute
     if(p.last===a.version&&p.array===a.array)continue
     const array=slot.source.array,stride=slot.stride/4
     for(let k=0;k<array.length/stride;k++)for(let c=0;c<a.itemSize;c++)array[stride*k+p.packedOffset+c]=a.getComponent(k,c)
     p.last=a.version;p.array=a.array;slot.source.version++
    }
   }
   const b=compact&&slot.stepMode==='instance'?(slot.source===layout.matrix?compact.output:slot.source===layout.color?compact.tint:compact.payload):
    slot.constant?.buffer??this.resolve(slot,slot.source,vertex,slot.expanded)
   if(prior[i]!==b){pass?.setVertexBuffer(i,b);prior[i]=b;changed=true}
  }
  if(g.index){
   const b=this.resolve(layout,g.index,index)
   if(prior.index!==b){pass?.setIndexBuffer(b,g.index.array instanceof Uint32Array?'uint32':'uint16');prior.index=b;changed=true}
  }
  return changed
 }
}
