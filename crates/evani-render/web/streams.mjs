// Attribute and index storage. Typed streams keep their original GPU
// formats when possible. Unsupported three-channel packed formats are
// expanded once at upload, leaving the collision buffers untouched.
const vertex=32,index=16,upload=8,storage=128
const round=n=>Math.ceil(n/4)*4

// A material may intentionally draw a set of one-pixel vertices for every
// instance, e.g. writing both ends of a moving fibre to a lighting atlas.
// Only ordinary point sprites use expanded quads.
export function nativePoints(o){return !!(o.isPoints&&o.geometry.isInstancedBufferGeometry)}

// Some scene authors store the transform and colour of each batch member
// as a tightly packed RGBA image. Expose that original memory to the
// vertex stage. Each pass can supply a different draw order using
// firstInstance without creating a sorted copy of either channel.
const channels=new WeakMap()
function channel(texture,itemSize,morph=false){
 if(!texture)return undefined
 let attr=channels.get(texture)
 if(!attr){
  // Morph rows start with a base coefficient. The shader blends deltas
  // and needs just the following influences. A short row is zero-padded
  // by expand(), a full four-weight row is bound directly with offset 4.
  attr={itemSize,morph,offset:morph?1:0,isInstancedBufferAttribute:true,meshPerAttribute:1,
   get array(){return texture.image.data},
   get stride(){return morph?texture.image.width:itemSize},
   get count(){return this.array.length/this.stride},
   getComponent(i,j){
    const c=j+this.offset
    return c<this.stride?this.array[i*this.stride+c]:0
   },
   get version(){return texture.version},
   get updateRanges(){return texture.updateRanges},
   clearUpdateRanges:()=>texture.clearUpdateRanges?.(),
   onUploadCallback:()=>texture.onUpdate?.(texture)}
  channels.set(texture,attr)
 }
 return attr
}
function resolve(a,o,g){
 if(a.name==='instanceMatrix')return o.instanceMatrix
 if(a.name==='instanceColor')return o.instanceColor
 if(a.name==='evInstanceOrdinal')return o.gpuInstanceIdStream
 if(a.name==='batchingMatrix')return channel(o._matricesTexture,16)
 if(a.name==='batchingColor')return channel(o._colorsTexture,4)
 if(a.name==='evMorphWeights')return channel(o.morphTexture,4,true)
 if(a.name.startsWith('evMorphNormal'))return g.morphAttributes.normal?.[+a.name.slice(13)]
 if(a.name.startsWith('evMorph'))return g.morphAttributes.position?.[+a.name.slice(7)]
 return g.attributes[a.name]
}
function describe(attribute,a,points){
 const data=attribute.data??attribute
 const n=attribute.itemSize,bytes=data.array.BYTES_PER_ELEMENT
 const step=attribute.stride??data.stride??n
 const slots=n===16?4:1
 // Plain attributes have an implicit stride and offset. Interleaved
 // attributes take their stride from the parent stream.
 const byteStride=step*bytes,byteOffset=(attribute.offset??0)*bytes
 const divisor=data.meshPerAttribute??1
 let base='',expanded=divisor>1||byteOffset+n*bytes>byteStride
 if(data.array instanceof Float32Array)base='float32'
 else if(attribute.normalized&&[1,2].includes(bytes)&&[2,4].includes(n)&&byteStride%4===0&&byteOffset%Math.min(4,n*bytes)===0){
  base=(data.array instanceof Int16Array||data.array instanceof Int8Array?'snorm':'unorm')+String(bytes*8)
 }else if(!attribute.normalized&&a.type.startsWith('u')&&data.array instanceof Uint32Array)base='uint32'
 else {base='float32';expanded=true}
 if(expanded)base='float32'
 const stride=expanded?n*4:byteStride,offset=expanded?0:byteOffset
 const stepMode=points||data.isInstancedInterleavedBuffer||data.isInstancedBufferAttribute?'instance':'vertex'
 const format=base+(slots>1?'x4':n>1?'x'+n:'')
 const attrs=[]
 for(let i=0;i<slots;i++)attrs.push({shaderLocation:a.location+i,offset:offset+16*i,format})
 return {source:expanded?attribute:data,stepMode,stride,attrs,attribute,expanded,bytes,divisor}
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
function expand(attr,prior){
 const n=attr.itemSize,repeat=(attr.data??attr).meshPerAttribute??1
 const total=attr.count*n*repeat
 const array=prior?.length===total?prior:new Float32Array(total)
 // Bone indices and compact integer paint channels feed float shader
 // inputs. The typed-array conversion is exact for every 8/16-bit value.
 if(repeat===1&&!attr.data&&!attr.offset&&!attr.normalized&&attr.array.length===total){
  array.set(attr.array)
  return array
 }
 // Dynamic vec4 instance fields are often repeated in groups, e.g.
 // positions, headings and phases for a school of fish. Keep the four
 // values live across copies instead of rereading the destination.
 if(repeat>1&&n===4&&!attr.data&&!attr.offset&&attr.array instanceof Float32Array){
  const src=attr.array
  for(let i=0,k=0;i<src.length;i+=4){
   const x=src[i],y=src[i+1],z=src[i+2],w=src[i+3]
   for(let j=0;j<repeat;j++){array[k++]=x;array[k++]=y;array[k++]=z;array[k++]=w}
  }
  return array
 }
 for(let i=0;i<attr.count;i++){
  const first=i*n*repeat
  for(let j=0;j<n;j++)array[first+j]=attr.getComponent(i,j)
  for(let j=first+n;j<first+n*repeat;j++)array[j]=array[j-n]
 }
 return array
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

// Keep normalized byte colours and interleaved inputs in their native
// formats on adapters with fewer buffer slots. Copy whole words so that
// even bit patterns that would represent a NaN as a float stay intact.
function repack(slot){
 const dst=slot.words,stride=slot.stride/4
 for(const p of slot.packed){
  const data=p.source.data??p.source
  if(p.last===data.version&&p.data===data.array)continue
  const src=p.expanded?expand(p.attribute):data.array
  const aligned=src.byteOffset%4===0
  const words=new Uint32Array(aligned?src.buffer:new Uint8Array(src.buffer,src.byteOffset,src.byteLength).slice().buffer,
   aligned?src.byteOffset:0,src.byteLength/4)
  const n=p.stride/4
  for(let i=p.packedOffset,j=0;i<dst.length;i+=stride,j+=n){
   for(let c=0;c<n;c++)dst[i+c]=words[j+c]
  }
  p.last=data.version;p.data=data.array;slot.source.version++
 }
}

export function drawRange(g,node,group){
 const start=Math.max(group?.start??0,g.drawRange.start,0)
 const end=Math.min(g.index?.count??g.attributes.position?.count??0,g.drawRange.start+g.drawRange.count,group?group.start+group.count:Infinity)
 const instances=node.isInstancedMesh?node.count:g.isInstancedBufferGeometry?Math.min(g.instanceCount,g._maxInstanceCount??Infinity):1
 if(!(instances>0&&Number.isFinite(instances)&&end>start))return null
 return {start,count:end-start,instances}
}

export class Streams{
 buffers=new WeakMap();layouts=new WeakMap();owners=new WeakMap();uses=new WeakMap();registrations=new Set();sequence=0
 constructor(device,retire){this.device=device;this.retire=retire}
 defaults(){
  if(!this.constants){
   const data=new Float32Array([0,0,0,1, 0,0,1,0, 1,1,1,1,
    1,0,0,0, 0,1,0,0, 0,0,1,0, 0,0,0,1])
   const buffer=this.device.createBuffer({size:data.byteLength,usage:vertex|upload})
   this.device.queue.writeBuffer(buffer,0,data)
   this.constants={buffer}
  }
  return this.constants
 }
 describe(program,node,g){
  let graph=this.layouts.get(g)
  if(!graph){graph=new WeakMap();this.layouts.set(g,graph)}
  const key=node.isInstancedMesh||node.isBatchedMesh?node:g
  let map=graph.get(key)
  if(!map){map=new Map();graph.set(key,map)}
  const previous=map.get(program.id)
  if(previous){
   if(previous.version!==undefined&&previous.version===g.layoutVersion&&
     previous.matrix===node.instanceMatrix&&previous.color===node.instanceColor&&previous.ordinal===node.gpuInstanceIdStream&&
     !node.morphTargetInfluences&&!node.morphTexture&&!node._matricesTexture)return previous
   let valid=true
   for(const a of previous.checks)if(resolve(a.input,node,g)!==a.attr){valid=false;break}
   if(valid){previous.version=g.layoutVersion;return previous}
  }
  const slots=[],checks=[],packed=new Map()
  let defaults,objects,maxInstances=Infinity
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
    if(!defaults){
     defaults=[]
     slots.push({constant:this.defaults(),attrs:defaults,stride:0,stepMode:'vertex'})
    }
    const color=a.name==='color'||a.name==='instanceColor'||a.name==='batchingColor'
    const offset=a.size===16?48:color?32:a.name==='normal'?16:0
    for(let i=0;i<(a.size===16?4:1);i++)defaults.push({shaderLocation:a.location+i,offset:offset+i*16,format:'float32x4'})
    continue
   }
   const slot=describe(attr,a,node.isPoints&&!nativePoints(node))
   if(slot.stepMode==='instance'&&g.isInstancedBufferGeometry)maxInstances=Math.min(maxInstances,attr.count*slot.divisor)
   const existing=packed.get(slot.source)
   if(existing){
    existing.attrs.push(...slot.attrs)
   }else{
    packed.set(slot.source,slot);slots.push(slot)
   }
  }
  if(maxInstances<Infinity)g._maxInstanceCount=maxInstances
  // The packed object stream needs a real slot even though it lives in
  // the uniform arena and is bound by the caller.
  const limit=this.device.limits.maxVertexBuffers-(objects?1:0)
  if(slots.length>limit)this.interleave(slots,limit)
  const buffers=slots.map(({attrs,stride,stepMode})=>({attributes:attrs,arrayStride:stride,stepMode}))
  if(objects)buffers.push(objects)
  const result={slots,buffers,checks,key:JSON.stringify(buffers),version:g.layoutVersion,objectStride:objects?.arrayStride,
   matrix:node.instanceMatrix,color:node.instanceColor,ordinal:node.gpuInstanceIdStream,
   packedInstances:slots.some(s=>s.packed&&s.stepMode==='instance')}
  if(node.isInstancedMesh)for(const slot of slots){
   if(slot.stepMode!=='instance'||slot.source===result.matrix||slot.source===result.color)continue
   if(result.payload)result.packedInstances=true
   result.payload=slot.source
  }
  map.set(program.id,result)
  for(const slot of slots)if(slot.source)this.track(g,slot.source,node,slot.packed&&slot.stepMode==='instance')
  this.track(g,g.index)
  return result
 }
 // Geometry variants (skins, coats, mirrored actors) often share streams.
 // Keep each stream live until the last geometry that used it has retired.
 track(g,source,node,packed){
  if(!source)return
  // A repeated mesh can leave the scene while the underlying geometry
  // remains in use by another mesh or by the next chapter.
  const owner=node?.isInstancedMesh&&node.addEventListener&&
   (source===node.instanceMatrix||source===node.instanceColor||source===node.gpuInstanceIdStream||source.morph||packed)?node:g
  if(!owner.addEventListener)return
  let record=this.owners.get(owner)
  if(!record){
   const owned=new Set(),ref=new WeakRef(owner)
   const dispose=()=>{
    owner.removeEventListener('dispose',dispose)
    for(const s of owned){
     const n=this.uses.get(s)-1
     if(n>0&&!this.disposing)this.uses.set(s,n)
     else {this.uses.delete(s);this.release(s)}
    }
    if(owner.isInstancedMesh)this.layouts.get(owner.geometry)?.delete(owner)
    else this.layouts.delete(owner)
    this.owners.delete(owner);this.registrations.delete(ref)
   }
   record={owned,dispose}
   this.registrations.add(ref);this.owners.set(owner,record);owner.addEventListener('dispose',dispose)
  }
  if(!record.owned.has(source)){
   this.uses.set(source,(this.uses.get(source)??0)+1)
   record.owned.add(source)
  }
 }
 // Warm the exact physical buffers the pipeline uses without submitting
 // a fake draw. Do this after compilation to include packed mobile layouts.
 preloadInstances(o){this.preload(o,true)}
 preload(o,instancesOnly=false){
  const g=o.geometry
  const layouts=this.layouts.get(g)?.get(o.isInstancedMesh||o.isBatchedMesh?o:g)
  if(layouts?.size){
   const bindings=[]
   for(const layout of layouts.values()){
    if(!instancesOnly){this.bind(null,layout,g,bindings,null);continue}
    for(const slot of layout.slots)if(slot.stepMode==='instance'&&slot.source){
     if(slot.packed)repack(slot)
     this.resolve(slot,slot.source,vertex,slot.expanded)
    }
   }
   return
  }
  const prepare=(name,attr)=>{
   if(!attr)return
   const slot=describe(attr,{name,type:'float',location:0},false)
   this.track(g,slot.source,o)
   this.get(slot.source,vertex,slot.expanded)
  }
  if(!instancesOnly){
   for(const name in g.attributes)prepare(name,g.attributes[name])
   for(const name in g.morphAttributes)for(const attr of g.morphAttributes[name])prepare(name,attr)
   if(g.index){this.track(g,g.index);this.get(g.index,index)}
  }
  prepare('instanceMatrix',o.instanceMatrix)
  prepare('instanceColor',o.instanceColor)
  prepare('evInstanceOrdinal',o.gpuInstanceIdStream)
  prepare('batchingMatrix',channel(o._matricesTexture,16))
  prepare('batchingColor',channel(o._colorsTexture,4))
  prepare('evMorphWeights',channel(o.morphTexture,4,true))
 }
 drawBatch(pass,o,stats){
  const ids=o._indirectTexture?.image.data
  const indexed=!!o.geometry.index
  const divisor=indexed?o.geometry.index.array.BYTES_PER_ELEMENT:1
  const starts=o._multiDrawStarts,counts=o._multiDrawCounts,n=o._multiDrawCount
  for(let i=0;i<n;){
   const start=starts[i],count=counts[i],first=ids?ids[i]:0
   let j=i+1
   // Merge only contiguous transforms of the same mesh. Draw order is
   // significant even for opaque geometry with repeated depth values.
   if(ids)while(j<n&&ids[j]===first+j-i&&starts[j]===start&&counts[j]===count)j++
   if(count>0){
    if(indexed)pass.drawIndexed(count,j-i,start/divisor,0,first)
    else pass.draw(count,j-i,start,first)
    stats.calls++;stats.triangles+=(j-i)*count/3
   }
   i=j
  }
 }
 interleave(slots,limit){
  for(const stepMode of ['vertex','instance']){
   const list=slots.filter(s=>s.stepMode===stepMode&&!s.constant)
   if(list.length<2)continue
   // Pack just enough inputs to fit. Prefer immutable, narrow channels so
   // an animated matrix upload need not also copy all the other fields.
   list.sort((a,b)=>+(a.source.usage===35048)-+(b.source.usage===35048)||a.stride-b.stride)
   list.length=Math.min(list.length,1+slots.length-limit)
   list.sort((a,b)=>slots.indexOf(a)-slots.indexOf(b))
   const stride=list.reduce((n,s)=>n+s.stride,0),count=Math.min(...list.map(s=>s.attribute.count*s.divisor))
   const words=new Uint32Array(stride/4*count),attrs=[]
   let offset=0
   for(const s of list){
    for(const a of s.attrs)attrs.push({...a,offset:offset+a.offset})
    s.packedOffset=offset/4;offset+=s.stride
    slots.splice(slots.indexOf(s),1)
   }
   // Preserve the float view of all-float streams for CPU readers. Repack
   // through the same memory as raw words, including mixed byte formats.
   const array=attrs.every(a=>a.format.startsWith('float32'))?new Float32Array(words.buffer):words
   slots.push({source:{version:0,array},words,packed:list,stepMode,stride,attrs})
   if(slots.length<=limit)break
  }
  if(slots.length>limit)throw Error('Vertex input exceeds device stream limit')
 }
 release(source){
  if(!source)return
  const r=this.buffers.get(source)
  if(!r)return
  r.retired=true;r.packed=null;r.scratch=null
  for(const b of r.buffers)if(this.disposing)b.destroy();else this.retire(b)
  this.buffers.delete(source)
 }
 get(source,usage,expanded=false){
  const attr=source,data=source.data??source,version=data.version
  let rec=this.buffers.get(source)
  const src=data.array
  if(rec&&rec.version===version&&rec.src===src){rec.seen=this.sequence;return rec.buffer}
  const widen=!expanded&&usage===index&&src instanceof Uint8Array
  // Expansion includes every repeated instance and any padded morph weights.
  let array=expanded?expand(attr,rec?.packed):src
  const size=Math.max(4,round(widen?src.length*2:array.byteLength))
  const indexBytes=usage===index?(widen?2:array.BYTES_PER_ELEMENT):0
  if(!rec||rec.size!==size||rec.indexBytes!==indexBytes){
   if(rec)this.release(source)
   rec={size,indexBytes,buffers:[],frame:-1,seen:-1,version:-1,slot:-1}
   this.buffers.set(source,rec)
  }
  // writeBuffer snapshots CPU memory synchronously. Retain conversion
  // storage for dynamic or repeatedly edited streams, not static scenery.
  if(expanded&&(rec.buffer||data.usage===35048))rec.packed=array
  if(widen){
   array=rec.scratch??new Uint16Array(size/2)
   array.set(src)
   if(src.length<array.length)array[src.length]=0
   if(rec.buffer||data.usage===35048)rec.scratch=array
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
  // Large static batches release the CPU copy on upload. Keep the GPU
  // allocation alive for the next view and let the old array be collected.
  // A real replacement or a new version still needs its own upload.
  const after=data.array
  if(after!==src&&after?.length===0&&after.constructor===src.constructor&&data.version===version)rec.src=after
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
 // A compute pass can supply a pose for this presentation only. The
 // simulation stream and its upload version stay untouched. Each shadow,
 // reflection, replay and colour draw consults the same override.
 displayMatrices(source,buffer){
  this.displayed=this.poses??=new WeakMap()
  let pose=this.poses.get(source)
  if(!pose){pose={};this.poses.set(source,pose)}
  pose.buffer=buffer;pose.version=source.version;pose.serial=this.poseSerial
 }
 poseSerial=0
 clearMatrices(){this.displayed=null;this.poseSerial++}
 bind(pass,layout,g,prior,compact){
  let changed=false
  const slots=layout.slots
  const pose=this.displayed&&layout.matrix&&!compact&&this.displayed.get(layout.matrix)
  const sampled=pose&&pose.serial===this.poseSerial&&pose.version===layout.matrix.version&&pose.buffer
  for(let i=0;i<slots.length;i++){
   const slot=slots[i]
   if(slot.packed)repack(slot)
   const b=compact&&slot.stepMode==='instance'?(slot.source===layout.matrix?compact.output:slot.source===layout.color?compact.tint:compact.payload):
    sampled&&slot.source===layout.matrix?sampled:
     slot.constant?.buffer??this.resolve(slot,slot.source,vertex,slot.expanded)
   if(prior[i]!==b){pass?.setVertexBuffer(i,b);prior[i]=b;changed=true}
  }
  if(g.index){
   if(layout.owner!==g.index)this.track(g,g.index)
   const b=this.resolve(layout,g.index,index)
   if(prior.index!==b){pass?.setIndexBuffer(b,g.index.array instanceof Uint32Array?'uint32':'uint16');prior.index=b;changed=true}
  }
  return changed
 }
 dispose(){
  // A reset can replace the device while the application still owns the
  // scene. Detach listeners so it cannot retain this surface indefinitely.
  this.disposing=true
  this.clearMatrices()
  this.poses=null
  for(const ref of this.registrations)this.owners.get(ref.deref())?.dispose()
  this.registrations.clear()
  this.disposing=false
  this.constants?.buffer.destroy()
  this.constants=null
 }
}
