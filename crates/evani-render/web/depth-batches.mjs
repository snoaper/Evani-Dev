// A shadow pass needs the nearest depth, independent of the order of the
// opaque casters. An author may opt in when the shader reads only matrix
// and colour per instance and never uses the original instance number.
// Each visible geometry then needs one draw, including its exact LOD.
const byStart=(a,b)=>a.start-b.start

function channel(streams,geometry,width){
 const data={array:new Float32Array(0),version:0,updateRanges:[{start:0,count:0}]}
 streams.track(geometry,data)
 return {data,width}
}

function bind(streams,field,slot,order,n,changed){
 const source=slot.source,data=field.data,width=field.width,src=source.array
 if(changed||field.version!==source.version||field.src!==src){
  if(data.array.length<n*width)data.array=new Float32Array(width*Math.ceil(n/64)*64)
  const dst=data.array
  for(let i=0,k=0;i<n;i++){
   const from=order[i]*width
   for(let j=0;j<width;j++)dst[k++]=src[from+j]
  }
  data.version++
  data.updateRanges[0].count=n*width
  field.version=source.version;field.src=src
 }
 const next=streams.get(data,32),moved=next!==field.buffer
 field.buffer=next
 return moved
}

class DepthBatches{
 table=new Map();groups=[];order=new Uint32Array(0);runs=new Uint32Array(0);serial=0
 // The draw-list snapshot belongs to Replay and includes (byte start,
 // index count, source instance) for this object in this camera.
 arrange(batch,divisor,capacity){
  const n=batch.length,a=batch.commands,table=this.table,groups=this.groups
  this.revision=batch.revision
  const serial=++this.serial
  groups.length=0
  for(let j=0;j<n*3;j+=3){
   const start=a[j],count=a[j+1]
   if(!count||start%divisor||a[j+2]>=capacity)return false
   let group=table.get(start)
   if(!group){group={start};table.set(start,group)}
   if(group.serial!==serial){
    group.serial=serial;group.count=count;group.size=0
    groups.push(group)
   }else if(group.count!==count)return false
   group.size++
  }
  // Mostly unique geometry has nothing to gain from repacking.
  if(groups.length*2>n)return false
  groups.sort(byStart)
  if(this.order.length<n)this.order=new Uint32Array(Math.ceil(n/64)*64)
  const words=groups.length*4
  if(this.runs.length<words)this.runs=new Uint32Array(Math.ceil(words/64)*64)
  const runs=this.runs
  this.dirty=this.words!==words
  this.words=words
  let offset=0,i=0
  for(const g of groups){
   const first=g.start/divisor
   if(runs[i]!==g.count||runs[i+1]!==g.size||runs[i+2]!==first||runs[i+3]!==offset)this.dirty=true
   runs[i++]=g.count;runs[i++]=g.size;runs[i++]=first;runs[i++]=offset
   g.cursor=offset
   offset+=g.size
  }
  for(let j=0;j<n*3;j+=3)this.order[table.get(a[j]).cursor++]=a[j+2]
  return true
 }
 draw(enc,stats){
  const a=this.runs
  for(let j=0;j<this.words;j+=4){
   enc.drawIndexed(a[j],a[j+1],a[j+2],0,a[j+3])
   stats.calls++;stats.triangles+=a[j]*a[j+1]/3
  }
 }
}

export function depthBatches(streams,item,o,g,layout){
 const batch=item.batch
 if(!g.index||batch.length<32||layout.packedInstances)return null
 if(item.depthBatches?.geometry!==g)item.depthBatches=new DepthBatches()
 const state=item.depthBatches
 state.geometry=g
 if(state.layout!==layout){
  let matrix=-1,color=-1
  for(let i=0;i<layout.slots.length;i++){
   const s=layout.slots[i]
   if(s.stepMode!=='instance')continue
   const data=s.source?.array
   if(!(data instanceof Float32Array)||s.expanded||s.packed)return null
   if(data===o._matricesTexture?.image?.data&&s.stride===64)matrix=i
   else if(data===o._colorsTexture?.image?.data&&s.stride===16)color=i
   else return null
  }
  if(matrix<0)return null
  state.matrix=matrix;state.color=color;state.layout=layout;state.revision=0
  state.pose??=channel(streams,g,16)
  if(color>=0)state.tint??=channel(streams,g,4)
 }
 const pose=layout.slots[state.matrix],tint=layout.slots[state.color],divisor=g.index.array.BYTES_PER_ELEMENT
 const capacity=Math.min(pose.source.count,tint?.source.count??Infinity)
 const changed=state.revision!==batch.revision||state.divisor!==divisor||state.capacity!==capacity
 state.dirty=false
 if(changed){
  state.divisor=divisor;state.capacity=capacity
  state.valid=state.arrange(batch,divisor,capacity)
 }
 if(!state.valid)return null
 if(bind(streams,state.pose,pose,state.order,batch.length,changed))state.dirty=true
 if(tint&&bind(streams,state.tint,tint,state.order,batch.length,changed))state.dirty=true
 return state
}
