import {Mesh,Object3D} from './nodes.mjs'
import {Matrix4,Quaternion,Vector3 as V} from './math.mjs'
import {Events,unique} from './buffers.mjs'

const tmp=new Matrix4(),source=new V(),point=new V()
export class Bone extends Object3D{type='Bone'}
Bone.prototype.isBone=true

export class Skeleton extends Events{
 constructor(bones=[],inverses){
  super()
  this.bones=bones
  this.boneInverses=inverses??bones.map(b=>b.matrixWorld.clone().invert())
  this.boneMatrices=new Float32Array(16*bones.length)
 }
 update(){
  const nodes=this.bones
  for(let i=0;i<nodes.length;i++)tmp.multiplyMatrices(nodes[i].matrixWorld,this.boneInverses[i]).toArray(this.boneMatrices,16*i)
 }
 clone(){return new Skeleton(this.bones.slice(),this.boneInverses)}
}
export class SkinnedMesh extends Mesh{
 type='SkinnedMesh';bindMatrix=new Matrix4();bindMatrixInverse=new Matrix4()
 bind(skeleton,m=this.matrixWorld){
  this.skeleton=skeleton;this.bindMatrix.copy(m);this.bindMatrixInverse.copy(m).invert()
 }
 updateMatrixWorld(force){
  super.updateMatrixWorld(force)
  this.bindMatrixInverse.copy(this.matrixWorld).invert()
 }
 copy(src,deep){super.copy(src,deep);this.skeleton=src.skeleton;this.bindMatrix.copy(src.bindMatrix);this.bindMatrixInverse.copy(src.bindMatrixInverse);return this}
 getVertexPosition(i,out){
  super.getVertexPosition(i,source).applyMatrix4(this.bindMatrix)
  const {skinIndex:joints,skinWeight:weights}=this.geometry.attributes
  out.setScalar(0)
  for(let j=0;j<4;j++){
   const k=joints.getComponent(i,j),w=weights.getComponent(i,j)
   if(!w)continue
   tmp.multiplyMatrices(this.skeleton.bones[k].matrixWorld,this.skeleton.boneInverses[k])
   out.addScaledVector(point.copy(source).applyMatrix4(tmp),w)
  }
  return out.applyMatrix4(this.bindMatrixInverse)
 }
}
SkinnedMesh.prototype.isSkinnedMesh=true

// A cloned actor has its own joints, matrices and animation state, and
// shares only the immutable bind pose and geometry with its source.
export function clone(root){
 const copy=root.clone(),mapping=new Map(),rigs=new Map()
 function pair(src,dst){mapping.set(src,dst);for(let i=0;i<src.children.length;i++)pair(src.children[i],dst.children[i])}
 pair(root,copy)
 for(const [src,dst] of mapping)if(src.isSkinnedMesh){
  const rig=src.skeleton
  if(!rigs.has(rig))rigs.set(rig,new Skeleton(rig.bones.map(b=>{
   const local=mapping.get(b)
   if(!local)throw Error('Skeleton joint outside cloned actor')
   return local
  }),rig.boneInverses))
  dst.bind(rigs.get(rig),src.bindMatrix)
 }
 return copy
}
class Track{
 constructor(name,times,values){
  this.name=name;this.times=times instanceof Float32Array?times:new Float32Array(times);this.values=values instanceof Float32Array?values:new Float32Array(values)
  this.interpolation='LINEAR'
 }
 getValueSize(){return this.values.length/(this.times.length*(this.interpolation==='CUBICSPLINE'?3:1))}
}
export class NumberKeyframeTrack extends Track{}
export class VectorKeyframeTrack extends Track{}
export class QuaternionKeyframeTrack extends Track{}
export class AnimationClip{
 constructor(name='',duration=-1,tracks=[]){
  this.uuid=unique();this.name=name;this.tracks=tracks
  this.duration=duration<0?tracks.reduce((d,t)=>Math.max(d,t.times.at(-1)),0):duration
 }
}
const q0=new Quaternion(),q1=new Quaternion(),pose=new Quaternion()
function mix(track,channel,time,weight){
 const keys=track.times,data=track.values,n=channel.size
 let a=0,b=keys.length-1
 if(time<=keys[0])b=0
 else if(time>=keys[b])a=b
 else while(a+1<b){const m=(a+b)>>1;if(keys[m]<=time)a=m;else b=m}
 const t=a===b||track.interpolation==='STEP'?0:(time-keys[a])/(keys[b]-keys[a])
 const r=weight/(channel.total+weight)
 channel.total+=weight
 const result=channel.value
 if(track.interpolation==='CUBICSPLINE'){
  // glTF stores [in tangent, value, out tangent] per key, with
  // derivatives expressed per second. Quaternion splines are normalized
  // after component interpolation and before the weighted pose blend.
  const u=(3*a+1)*n,v=(3*b+1)*n,dt=keys[b]-keys[a]
  const s=t*t*(3-2*t),p=dt*t*(1-t)*(1-t),q=dt*t*t*(t-1)
  const sample=channel.spline
  for(let j=0;j<n;j++)sample[j]=data[u+j]*(1-s)+data[v+j]*s+data[u+n+j]*p+data[v-n+j]*q
  if(channel.rotation){
   pose.fromArray(sample).normalize()
   if(r<1)pose.slerp(q0.fromArray(result),1-r)
   pose.toArray(result)
  }else for(let i=0;i<n;i++)result[i]=r===1?sample[i]:result[i]+(sample[i]-result[i])*r
 }else if(channel.rotation){
  q0.fromArray(data,n*a);q1.fromArray(data,n*b)
  pose.slerpQuaternions(q0,q1,t)
  if(r<1)pose.slerp(q0.fromArray(result),1-r)
  pose.toArray(result)
 }else for(let i=0;i<n;i++){
  const v=data[a*n+i]*(1-t)+data[b*n+i]*t
  result[i]=r===1?v:result[i]+(v-result[i])*r
 }
}

class Action{
 weight=1;time=0;enabled=true;playing=false;timeScale=1
 constructor(clip,links){this.clip=clip;this.links=links}
 play(){this.playing=true;return this}
 stop(){this.playing=false;this.time=0;return this}
 getClip(){return this.clip}
 setEffectiveWeight(v){this.weight=v;return this}
}
export class AnimationMixer{
 actions=new Map();channels=new Map();time=0
 constructor(root){
  this.nodes=new Map()
  root.traverse(n=>{this.nodes.set(n.uuid,n);if(n.name&&!this.nodes.has(n.name))this.nodes.set(n.name,n)})
 }
 clipAction(clip){
  if(this.actions.has(clip))return this.actions.get(clip)
  if(!clip)throw Error('Missing motion clip')
  const links=clip.tracks.map(track=>{
   if(this.channels.has(track.name))return this.channels.get(track.name)
   const k=track.name.lastIndexOf('.'),node=this.nodes.get(track.name.slice(0,k)),key=track.name.slice(k+1)
   if(!node||!node[key])return null
   const target=node[key],size=track.getValueSize()
   const c={target,size,rotation:key==='quaternion',total:0,value:new Float64Array(size),base:target.toArray?.()??target.slice()}
   c.spline=new Float64Array(size)
   this.channels.set(track.name,c)
   return c
  })
  const a=new Action(clip,links)
  this.actions.set(clip,a);return a
 }
 setTime(t){this.time=0;for(const a of this.actions.values())a.time=0;return this.update(t)}
 update(delta){
  this.time+=delta
  for(const a of this.actions.values()){
   if(!a.playing||!a.enabled)continue
   if(delta)a.time=(a.time+delta*a.timeScale)%(a.clip.duration||1)
   if(a.weight<=0)continue
   for(let j=0;j<a.links.length;j++)if(a.links[j])mix(a.clip.tracks[j],a.links[j],a.time,a.weight)
  }
  for(const c of this.channels.values()){
   if(c.total<1){
    if(c.rotation)pose.fromArray(c.base).slerp(q0.fromArray(c.value),c.total).toArray(c.value)
    else for(let j=0;j<c.size;j++)c.value[j]=c.base[j]*(1-c.total)+c.value[j]*c.total
   }
   if(c.target.fromArray)c.target.fromArray(c.value)
   else for(let j=0;j<c.size;j++)c.target[j]=c.value[j]
   c.total=0
  }
  return this
 }
 stopAllAction(){for(const a of this.actions.values())a.stop();return this}
 uncacheRoot(){this.channels.clear();this.actions.clear();this.nodes.clear()}
}
