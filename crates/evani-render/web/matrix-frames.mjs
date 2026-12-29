import {InstanceMotion} from './instance-motion.mjs'

// A bank opts in only when the same slot describes the same rigid object
// across fixed steps. Packing by visibility, sorting by distance or replacing
// an individual without a discontinuity requires a different history scheme.
function visible(mesh,root){
 for(let node=mesh;node;node=node.parent){
  if(!node.visible)return false
  if(node===root)return true
 }
 return false
}

export class MatrixFrames{
 banks=[];revision=0
 constructor(surface,motion=new InstanceMotion(surface)){
  this.surface=surface
  this.motion=motion
 }

 async prepare(scene){
  this.clear()
  const revision=this.revision,eligible=[]
  scene.traverse(m=>{
   const a=m.instanceMatrix
   if(m.sampleMatrices===true&&m.isInstancedMesh&&!m.gpuInstances&&a?.isInstancedBufferAttribute&&
      a.meshPerAttribute===1&&a.itemSize===16&&a.array instanceof Float32Array)eligible.push(m)
  })
  if(!eligible.length||!await this.motion.ready()||revision!==this.revision)return
  this.scene=scene
  for(const mesh of eligible){
   const a=mesh.instanceMatrix
   if(this.motion.warm(mesh,a.count))this.banks.push({
    mesh,a,previous:new Float32Array(a.array.length),serial:0,source:null,used:false
   })
  }
  // Some drivers defer the first dispatch. Trigger it behind the card
  // with one element, without installing a render override.
  if(this.banks.length&&this.motion.begin(1)){
   const {mesh,a}=this.banks[0]
   try{this.motion.mix(mesh,null,a.array,0,1,0)}
   finally{this.motion.end()}
   this.surface.flush()
  }
 }

 // Immediately before a fixed step, while each matrix is authoritative.
 capture(){
  for(const b of this.banks){
   const {mesh,a}=b
   b.used=mesh.instanceMatrix===a&&a.array.length===b.previous.length&&
    mesh.count>0&&mesh.count<=a.count&&visible(mesh,this.scene)
   if(!b.used){b.source=null;continue}
   // Consecutive serials permit the GPU to reuse the preceding current
   // stream. Skip a serial after a gap, source change or external edit.
   const continuous=b.source===a.array&&b.published===a.version&&b.length===mesh.count
   b.serial+=continuous?1:2
   b.source=a.array;b.version=a.version;b.count=mesh.count
   b.previous.set(a.array)
  }
 }

 // Once per display frame after any fixed steps. This writes vertex
 // buffers, never the transforms used by simulation or collision.
 apply(alpha){
  if(!this.banks.length||!this.motion.begin(alpha))return
  try{
   for(const b of this.banks){
    const {mesh,a}=b
    if(!b.used||a.version===b.version||mesh.instanceMatrix!==a||a.array!==b.source||
       mesh.count<=0||mesh.count>a.count||!visible(mesh,this.scene))continue
    if(b.last===b.serial&&(b.published!==a.version||b.length!==mesh.count))b.serial+=2
    const buffer=this.motion.mix(mesh,b.previous,a.array,b.serial,mesh.count,b.count)
    if(!buffer)continue
    b.last=b.serial;b.published=a.version;b.length=mesh.count
    this.surface.streams.displayMatrices(a,buffer)
   }
  }finally{this.motion.end()}
 }
 restore(){if(this.banks.length)this.surface.streams.clearMatrices()}

 clear(){
  this.revision++
  this.restore()
  for(const b of this.banks)this.motion.release(b.mesh)
  this.banks.length=0
  this.scene=null
 }
 dispose(){this.clear();this.motion.dispose()}
}
