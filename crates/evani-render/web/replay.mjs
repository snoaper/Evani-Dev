// Stable command addresses for recurring views. Geometry, camera, light
// and per-object values remain live. A recorded command is invalidated on
// layout, geometry, draw-range, pipeline, texture, or buffer identity change.
// Keep an independent store per camera, including both light projections.
import {writeDraw,writeLights,lightBytes} from './view.mjs'

const pageBytes=2<<20,base=256*Math.ceil(lightBytes/256),tail=16384
class Page{
 slots=new WeakMap();bundles=[];end=base;used=0;frame=-1;reset=false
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
  const p=v.destination
  this.desc={colorFormats:p.formats,depthStencilFormat:p.depth?'depth32float':undefined,sampleCount:p.samples}
  if(!v.depthOnly)writeLights(this.floats,0,v.lights,v.eye,v.world,r.shadowMap.enabled,v)
  return true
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
  this.used=Math.max(this.used,item.address+size)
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
 cameras=new WeakMap();active=[];hits=0;built=0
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
   if(submit&&page.used)this.r.device.queue.writeBuffer(page.buffer,0,page.floats.buffer,0,page.used)
   page.used=0;page.bundles.length=0
  }
  this.active.length=0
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
  }else this.hits++
  p.bundles.push(item.bundle)
  const stats=r.info.render
  stats.calls++;stats.triangles+=instances*count/3
  return true
 }
}
