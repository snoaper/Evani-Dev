// Stable command addresses for recurring views. Geometry, camera, light
// and per-object values remain live. A recorded command is invalidated on
// layout, geometry, draw-range, pipeline, texture, or buffer identity change.
// Keep an independent store per camera, including both light projections.
import {writeDraw,writeLights,lightBytes} from './view.mjs'

const pageBytes=2<<20,base=256*Math.ceil(lightBytes/256),tail=16384
// Stable slot addresses can leave large holes when the visible set changes.
// Track eight coarse regions, independent of draw order. A draw straddling
// a boundary contributes its full span to the region where it starts.
const regionShift=18,regions=pageBytes>>regionShift
class Page{
 slots=new WeakMap();bundles=[];end=base;frame=-1;reset=false;header=false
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
  this.bundles.length=0;this.frame=frame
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
 send(v){
  if(this.bundles.length){
   v.pass.executeBundles(this.bundles)
   this.bundles.length=0
   v.bound=v.group=null
   v.streams=[]
  }
 }
}
export class Replay{
 cameras=new WeakMap();active=[];hits=0;built=0;depthHits=0
 constructor(r){this.r=r}
 begin(v){
  const r=this.r
  if(!r.options.bundles||!v.depthOnly&&(!v.world?.isScene||v.queue.used<50)||v.width<=8)return
  let page=this.cameras.get(v.eye)
  if(!page){page=new Page(r);this.cameras.set(v.eye,page)}
  if(page.start(r,v,r.streams.sequence)){
   v.replay=page;this.active.push(page)
  }
 }
 end(v){v.replay?.send(v);v.replay=null}
 flush(submit){
  for(const page of this.active){
   if(submit)page.upload(this.r.device.queue)
   page.bundles.length=0
  }
  this.active.length=0
 }
 // Untextured depth bundles use only two matrices, a position stream,
 // an optional instance stream, and an index. Validate all of them before
 // taking the direct route. A different eye owns a different address book.
 depth(v,o,g,m){
  const page=v.replay,bank=page.slots.get(o)
  if(!bank||bank.length!==1)return false
  const item=bank[0],slot=item.depth
  if(!slot||item.frame===page.frame||slot.geometry!==g||slot.material!==m||m.version!==slot.version||
    m.alphaTest||m.alphaMap||m.map||m.side!==slot.side||m.polygonOffset||m.transparent||
    m.depthFunc!==slot.func||!m.depthWrite||!m.depthTest||!m.colorWrite||
    m.blending!==slot.blend||o.morphTargetInfluences||o.isSkinnedMesh||o.gpuRegions||
    slot.destination!==v.destination.signature||g.layoutVersion!==slot.layoutVersion||
    g.attributes.position!==slot.position||g.index!==slot.index||o.instanceMatrix!==slot.matrix||
    g.drawRange.start!==slot.start||g.drawRange.count!==slot.count||(g.index??g.attributes.position).count!==slot.limit||
    (o.isInstancedMesh?o.count:1)!==item.instances||slot.inverted!==(o.matrixWorld.determinant()<0))return false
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
  page.bundles.push(item.bundle)
  this.hits++;this.depthHits++
  const stats=this.r.info.render
  stats.calls++;stats.triangles+=item.instances*item.count/3
  return true
 }
 draw(v,o,m,g,prog,layout,record,range,compact){
  const r=this.r,p=v.replay
  const item=p.slot(o,record,prog.pack.bytes)
  if(!item)return false
  const textures=r.programs.textures(prog,m,v)
  writeDraw(p,item.address>>2,prog.pack,prog.uniforms,o,m,v,r)
  const changed=r.streams.changed(layout,g,item.refs,compact)
  const {start,count,instances}=range
  if(changed||item.layout!==layout||record!==item.record||item.textures!==textures||
      item.start!==start||item.count!==count||item.compact!==compact||!compact&&item.instances!==instances||!item.bundle){
   const enc=r.device.createRenderBundleEncoder(p.desc)
   enc.setPipeline(record.pipeline)
   enc.setBindGroup(0,p.group,[item.address,0])
   enc.setBindGroup(1,textures)
   for(let i=0;i<layout.slots.length;i++)enc.setVertexBuffer(i,item.refs[i])
   if(g.index){
    enc.setIndexBuffer(item.refs.index,g.index.array instanceof Uint32Array?'uint32':'uint16')
    if(compact)enc.drawIndexedIndirect(compact.args,0)
    else enc.drawIndexed(count,instances,start)
   }else enc.draw(count,instances,start)
   item.layout=layout;item.record=record;item.textures=textures
   item.start=start;item.count=count;item.instances=instances;item.compact=compact
   item.bundle=enc.finish();this.built++
   item.depth=null
   if(v.depthOnly&&m===r.defaultDepth&&!compact&&!g.isInstancedBufferGeometry&&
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
  }else this.hits++
  p.bundles.push(item.bundle)
  const stats=r.info.render
  stats.calls++;stats.triangles+=instances*count/3
  return true
 }
}
