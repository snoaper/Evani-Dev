import {Vector3,Quaternion} from './math.mjs'

// A render clock can run faster than game logic. Keep the simulation on
// its own time base, carry fractional seconds, and sample actual scene
// transforms between ticks. Never advance gameplay in a display callback
// that has not accumulated a full tick.
export class SimulationClock{
 carry=0;interval=0;alpha=1
 constructor(hz=60){
  if(!(hz>0&&Number.isFinite(hz)))throw RangeError('Expected positive simulation frequency')
  this.step=1/hz
 }
 reset(){this.carry=this.interval=0;this.alpha=1}
 advance(seconds,run){
  if(!(seconds>0&&Number.isFinite(seconds)))return 0
  const total=seconds+this.carry,step=this.step
  const n=Math.floor(total/step+1e-10)
  let spent=0
  if(n>0){
   // A late frame runs one accumulated interval. The application's
   // existing stepper still enforces its own stability and catch-up limits.
   this.interval=n*step
   this.carry=Math.max(0,total-this.interval)
   spent=run(this.interval)
  }else this.carry=total
  this.alpha=this.interval?1-Math.max(0,step-this.carry)/this.interval:1
  return spent
 }
}

// Apply render poses in place, then restore the authoritative data. Keep
// discontinuities (teleports, new entities and cuts) on the current pose.
export class PoseHistory{
 states=new WeakMap();changed=[];generation=0
 reset(){this.restore();this.states=new WeakMap();this.generation=0}
 next(){this.restore();this.generation++}
 save(o,anchor=null){
  let s=this.states.get(o)
  if(!s){
   s={p:new Vector3(),q:new Quaternion(),base:new Vector3(),live:new Vector3(),orientation:new Quaternion(),current:new Vector3(),rotation:o.rotation.clone()}
   this.states.set(o,s)
  }
  s.p.copy(o.position);s.q.copy(o.quaternion)
  s.generation=this.generation;s.parent=o.parent;s.anchor=anchor
  if(anchor)s.base.copy(anchor)
 }
 blend(o,alpha,maxDelta=5){
  const s=this.states.get(o)
  if(!s||s.generation!==this.generation||s.parent!==o.parent||alpha>=1||!o.visible||s.p.distanceToSquared(o.position)>maxDelta*maxDelta)return
  s.live.copy(o.position);s.orientation.copy(o.quaternion);s.rotation.copy(o.rotation)
  if(s.anchor){s.current.copy(s.anchor);s.anchor.lerpVectors(s.base,s.current,alpha)}
  o.position.lerpVectors(s.p,s.live,alpha)
  o.quaternion.slerpQuaternions(s.q,s.orientation,alpha)
  s.node=o;this.changed.push(s)
 }
 restore(){
  for(const s of this.changed){
   s.node.position.copy(s.live)
   const e=s.rotation,q=s.orientation
   s.node.quaternion.set(q.x,q.y,q.z,q.w,false)
   s.node.rotation.set(e.x,e.y,e.z,e.order,false)
   if(s.anchor)s.anchor.copy(s.current)
   s.node=null
  }
  this.changed.length=0
 }
}
