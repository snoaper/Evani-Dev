// Stable command addresses for recurring views. Geometry, camera, light
// and per-object values remain live. A recorded command is invalidated on
// layout, geometry, draw-range, pipeline, texture, or buffer identity change.
// Keep an independent store per camera, including both light projections.
import {writeDraw,writeLights,lightBytes} from './view.mjs'
import {depthBatches} from './depth-batches.mjs'
import {orderedBatches} from './ordered-batches.mjs'

const pageBytes=2<<20,base=256*Math.ceil(lightBytes/256),tail=16384
const fixedOffsets=[0,0]

// A direct instance window indexes the unmodified streams. Check the
// actual layout, including interleaved or divisor-expanded attributes,
// before encoding an explicit range or taking the depth replay shortcut.
export function checkInstanceRange(o,layout,first,n){
 const end=first+n
 if(!Number.isInteger(first)||first<0||!Number.isInteger(n)||n<0||end>0xffffffff||
    end>o.instanceMatrix.count||o.gpuRegions||o.isBatchedMesh||o.isPoints)
  throw new RangeError('Invalid firstInstance or instance count')
 for(const s of layout.slots)if(s.stepMode==='instance'){
  const capacity=s.expanded?s.attribute.count*s.divisor:s.source.array.byteLength/s.stride
  if(!(end<=capacity))throw new RangeError('Instance range exceeds vertex stream')
 }
}

// A batch's draw lists are mutable scratch shared by all cameras. A new
// LOD can replace an index range even when the visible IDs don't change.
// Compare the active triples exactly, in order, against this view's copy.
function sameBatch(batch,o){
 const n=o._multiDrawCount
 if(!batch||batch.length!==n)return false
 const starts=o._multiDrawStarts,counts=o._multiDrawCounts,ids=o._indirectTexture.image.data,a=batch.commands
 for(let i=0,j=0;i<n;i++,j+=3){
  if(a[j]!==starts[i]||a[j+1]!==counts[i]||a[j+2]!==ids[i])return false
 }
 return true
}
function captureBatch(item,o){
 const batch=item.batch??={},n=o._multiDrawCount
 if(!batch.commands||batch.commands.length<3*n)batch.commands=new Uint32Array(3*Math.ceil(n/32)*32)
 const starts=o._multiDrawStarts,counts=o._multiDrawCounts,ids=o._indirectTexture.image.data,a=batch.commands
 for(let i=0,j=0;i<n;i++,j+=3){
  a[j]=starts[i];a[j+1]=counts[i];a[j+2]=ids[i]
 }
 batch.length=n;batch.revision=(batch.revision??0)+1
 return batch
}

// Only bundle rebuilds need this factory. Defining it inside draw would
// capture the mesh and pass arguments on every successful replay as well.
function bundleEncoder(r,p,item,batch,record,layout,textures,grouped,g){
 // WebKit can lose a dynamic offset after the first command in a
 // multi-draw bundle. The slot is stable, so fix its address in the
 // binding once, including on every section of an ordered batch.
 const group=batch?(item.batchGroup??=r.arena.bind(p,p,item.address)):p.group
 const offsets=batch?fixedOffsets:[item.address,0]
 return (pipe=record)=>{
  const enc=r.device.createRenderBundleEncoder(p.desc)
  enc.setPipeline(pipe.pipeline)
  enc.setBindGroup(0,group,offsets)
  enc.setBindGroup(1,textures)
  for(let i=0;i<layout.slots.length;i++)enc.setVertexBuffer(i,
   grouped?.matrix===i?grouped.pose.buffer:grouped?.color===i?grouped.tint.buffer:item.refs[i])
  if(g.index)enc.setIndexBuffer(item.refs.index,g.index.array instanceof Uint32Array?'uint32':'uint16')
  return enc
 }
}

// Stable slot addresses can leave large holes when the visible set changes.
// Track eight coarse regions, independent of draw order. A draw straddling
// a boundary contributes its full span to the region where it starts.
const regionShift=18,regions=pageBytes>>regionShift
class Page{
 slots=new WeakMap();bundles=[];pending=0;end=base;frame=-1;reset=false;header=false
 colors=[];held=0
 first=new Uint32Array(regions);last=new Uint32Array(regions)
 constructor(r){
  const data=new ArrayBuffer(pageBytes)
  this.floats=new Float32Array(data);this.ints=new Int32Array(data);this.uints=new Uint32Array(data)
  this.groups=new Map()
  this.buffer=r.device.createBuffer({label:'Evani view command data',size:pageBytes,usage:64|8})
  this.group=r.arena.bind(this,this)
 }
 start(r,v,frame){
  if(this.frame===frame)return false
  if(this.reset){this.slots=new WeakMap();this.end=base;this.reset=false}
  if(this.pending)this.discard()
  this.frame=frame
  this.first.fill(pageBytes);this.last.fill(0)
  const p=v.destination
  this.desc={colorFormats:p.formats,depthStencilFormat:p.depth?'depth32float':undefined,sampleCount:p.samples}
  // Direct draws may read the header even when no draw can be bundled.
  this.header=!v.depthOnly
  if(this.header)writeLights(this.floats,0,v.lights,v.eye,v.world,r.shadowMap.enabled,v)
  return true
 }
 touch(address,bytes){
  const i=address>>regionShift
  this.first[i]=Math.min(this.first[i],address)
  this.last[i]=Math.max(this.last[i],address+bytes)
 }
 upload(queue){
  let lo=this.header?0:pageBytes,hi=this.header?base:0
  for(let i=0;i<regions;i++){
   if(!this.last[i])continue
   if(hi&&this.first[i]-hi>=65536){
    queue.writeBuffer(this.buffer,lo,this.floats.buffer,lo,hi-lo)
    lo=this.first[i]
   }else lo=Math.min(lo,this.first[i])
   hi=Math.max(hi,this.last[i])
  }
  if(hi)queue.writeBuffer(this.buffer,lo,this.floats.buffer,lo,hi-lo)
 }
 slot(node,record,size){
  let bank=this.slots.get(node)
  if(!bank){bank=[];this.slots.set(node,bank)}
  let item=null
  for(let i=0;i<bank.length;i++){
   const k=bank[i]
   if(k.frame===this.frame)continue
   if(k.record===record){item=k;break}
   if(this.frame-k.frame>12&&k.size>=size)item=k
  }
  if(!item){
   const bytes=Math.ceil(size/256)*256
   if(this.end+bytes+tail>pageBytes){this.reset=true;return null}
   item={address:this.end,size:bytes,frame:-1,refs:[]}
   bank.push(item);this.end+=bytes
  }
  item.frame=this.frame
  this.touch(item.address,size)
  return item
 }
 // Reuse storage as the camera pans. Only the active prefix is submitted.
 // Releasing each reference immediately also covers aborted passes.
 // Prime a contiguous run in the current pass. Flush its original
 // colours before *any* other command, including masked or blended
 // geometry. Less-equal preserves the original winner on depth ties.
 add(bundle,prime){
  if(prime){
   this.bundles[this.pending++]=prime
   this.colors[this.held++]=bundle
   return
  }
  if(this.held)this.finishPrime()
  this.bundles[this.pending++]=bundle
 }
 finishPrime(){
  for(let i=0;i<this.held;i++){
   this.bundles[this.pending++]=this.colors[i]
   this.colors[i]=null
  }
  this.held=0
 }
 discard(){
  if(this.held){this.colors.fill(null,0,this.held);this.held=0}
  this.bundles.fill(null,0,this.pending)
  this.pending=0
 }
 send(v){
  if(this.pending){
   if(this.held)this.finishPrime()
   this.bundles.length=this.pending
   try{v.pass.executeBundles(this.bundles)}finally{this.discard()}
   v.bound=v.group=null
   v.streams=[]
  }
 }
}
export class Replay{
 cameras=new WeakMap();secondary=new WeakMap();active=[];hits=0;built=0;depthHits=0;batchHits=0;batchBuilt=0;primed=0
 constructor(r){this.r=r}
 begin(v){
  const r=this.r
  if(!r.options.bundles||v.width<=8||!v.depthOnly&&!v.world?.isScene)return
  let pages=this.cameras,page=pages.get(v.eye)
  if(!v.depthOnly&&(v.queue.used<50||page?.frame===r.streams.sequence)){
   // A refraction view commonly reuses the camera after the first
   // world render. Never overwrite uniforms for that earlier view.
   if(!r.options.depthPrime||!v.queue.opaque?.some(wantsPrime))return
   if(page?.frame===r.streams.sequence){pages=this.secondary;page=pages.get(v.eye)}
  }
  if(!page){page=new Page(r);pages.set(v.eye,page)}
  if(page.start(r,v,r.streams.sequence)){
   v.replay=page;this.active.push(page)
  }
 }
 end(v){v.replay?.send(v);v.replay=null}
 flush(submit){
  for(const page of this.active){
   if(submit)page.upload(this.r.device.queue)
   if(page.pending)page.discard()
  }
  this.active.length=0
 }
 // Untextured depth bundles use only two matrices, a position stream,
 // an optional instance stream, and an index. Validate all of them before
 // taking the direct route. A different eye owns a different address book.
 depth(v,o,g,m){
  if(o.isBatchedMesh)return false
  const page=v.replay,bank=page.slots.get(o)
  if(!bank||bank.length!==1)return false
  const item=bank[0],slot=item.depth
  if(!slot||item.record?.retired||item.frame===page.frame||slot.geometry!==g||slot.material!==m||m.version!==slot.version||
    m.alphaTest||m.alphaMap||m.map||m.side!==slot.side||m.polygonOffset||m.transparent||
    m.depthFunc!==slot.func||!m.depthWrite||!m.depthTest||!m.colorWrite||
    m.blending!==slot.blend||o.morphTargetInfluences||o.isSkinnedMesh||o.gpuRegions||
    slot.destination!==v.destination.signature||g.layoutVersion!==slot.layoutVersion||
    g.attributes.position!==slot.position||g.index!==slot.index||o.instanceMatrix!==slot.matrix||
    g.drawRange.start!==slot.start||g.drawRange.count!==slot.count||(g.index??g.attributes.position).count!==slot.limit||
    (o.isInstancedMesh?o.count:1)!==item.instances||item.first!==(o.isInstancedMesh?o.firstInstance??0:0)||
    slot.inverted!==(o.matrixWorld.determinant()<0))return false
  if(o.isInstancedMesh&&o.firstInstance!==undefined)checkInstanceRange(o,item.layout,o.firstInstance,item.instances)
  if(this.r.streams.changed(item.layout,g,item.refs,null)){
   // The reference array now contains the new stream. The ordinary draw
   // must re-encode, even if its second check sees those same references.
   item.bundle=item.depth=null
   return false
  }
  item.frame=page.frame
  const word=item.address>>2
  o.modelViewMatrix.toArray(page.floats,word+slot.mv)
  v.eye.projectionMatrix.toArray(page.floats,word+slot.projection)
  page.touch(item.address,slot.bytes)
  page.add(item.bundle)
  this.hits++;this.depthHits++
  const stats=this.r.info.render
  stats.calls++;stats.triangles+=item.instances*item.count/3
  return true
 }
 draw(v,o,m,g,prog,layout,record,range,compact,first=0){
  const r=this.r,p=v.replay
  const batch=o.isBatchedMesh
  if(batch&&(r.options.batchBundles===false||compact||!o._indirectTexture?.image?.data||!o._multiDrawCount))return false
  const item=p.slot(o,record,prog.pack.bytes)
  if(!item)return false
  const textures=r.programs.textures(prog,m,v,o)
  writeDraw(p,item.address>>2,prog.pack,prog.uniforms,o,m,v,r)
  const changed=r.streams.changed(layout,g,item.refs,compact)
  const {start,count,instances}=range
  const listChanged=batch&&!sameBatch(item.batch,o)
  if(listChanged)captureBatch(item,o)
  const grouped=batch&&v.depthOnly&&o.gpuDepthInstances&&r.options.depthInstances!==false?
   depthBatches(r.streams,item,o,g,layout):null
  const width=batch&&!v.depthOnly&&g.index&&o.gpuOrderedBatches&&item.batch.length>=96&&r.options.batchSections!==false?64:0
  const reset=changed||item.layout!==layout||record!==item.record||item.textures!==textures||
      item.start!==start||item.count!==count||item.first!==first||item.compact!==compact||!compact&&item.instances!==instances||
      !item.bundle||item.width!==width||batch&&item.grouped!==grouped
  if(reset||batch&&(grouped?grouped.dirty:listChanged)){
   const make=bundleEncoder(r,p,item,batch,record,layout,textures,grouped,g)
   const enc=width?null:make()
   if(batch){
    item.grouped=grouped
    item.batch.calls=item.batch.triangles=0
    if(width)item.bundle=orderedBatches(item,make,width,g.index.array.BYTES_PER_ELEMENT,reset)
    else if(grouped)grouped.draw(enc,item.batch)
    else r.streams.drawBatch(enc,o,item.batch)
    this.batchBuilt++
   }else if(g.index){
    if(compact)enc.drawIndexedIndirect(compact.args,0)
    else enc.drawIndexed(count,instances,start,0,first)
   }else enc.draw(count,instances,start,first)
   item.layout=layout;item.record=record;item.textures=textures
   item.start=start;item.count=count;item.first=first;item.instances=instances;item.compact=compact
   item.width=width
   if(enc)item.bundle=enc.finish()
   item.prime=null
   if(record.prime&&!batch&&!compact){
    const depth=make(record.prime)
    if(g.index)depth.drawIndexed(count,instances,start,0,first)
    else depth.draw(count,instances,start,first)
    item.prime=depth.finish()
   }
   this.built++
   item.depth=null
   if(v.depthOnly&&m===r.defaultDepth&&!batch&&!compact&&!g.isInstancedBufferGeometry&&
      !o.isSkinnedMesh&&!o.morphTargetInfluences&&prog.textures?.length===0&&
      prog.pack.fields.length===2&&!m.alphaTest&&!m.alphaMap&&!m.map&&
      prog.pack.fields[0].name==='modelViewMatrix'&&prog.pack.fields[1].name==='projectionMatrix'&&
      m.depthWrite&&m.depthTest&&m.colorWrite&&!m.transparent&&!m.polygonOffset&&range.start===g.drawRange.start&&
      range.count===Math.min(g.drawRange.count,(g.index??g.attributes.position).count-g.drawRange.start)){
    item.depth={geometry:g,material:m,version:m.version,layoutVersion:g.layoutVersion,position:g.attributes.position,index:g.index,
     side:m.side,func:m.depthFunc,blend:m.blending,inverted:o.matrixWorld.determinant()<0,matrix:o.instanceMatrix,
     destination:v.destination.signature,start:g.drawRange.start,count:g.drawRange.count,limit:(g.index??g.attributes.position).count,
     mv:prog.pack.fields[0].offset,projection:prog.pack.fields[1].offset,bytes:prog.pack.bytes}
   }
  }else{
   this.hits++
   if(batch)this.batchHits++
  }
  if(item.width)for(const bundle of item.bundle.active)p.add(bundle)
  else p.add(item.bundle,item.prime)
  const stats=r.info.render
  if(item.prime){this.primed++;stats.calls++;stats.triangles+=instances*count/3}
  if(batch){stats.calls+=item.batch.calls;stats.triangles+=item.batch.triangles}
  else {stats.calls++;stats.triangles+=instances*count/3}
  return true
 }
}
function wantsPrime(item){return item.object?.gpuDepthPrime===true}
