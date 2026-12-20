import {test} from 'node:test'
import assert from 'node:assert/strict'
import {SimulationClock,PoseHistory} from './motion.mjs'
import {Vector3,Group} from './index.mjs'

test('a 60 Hz simulation advances the same duration at 60, 120 and 240 displays',()=>{
 for(const rate of [60,120,240]){
  const clock=new SimulationClock()
  let ticks=0,elapsed=0
  for(let i=0;i<rate*4;i++){
   elapsed+=clock.advance(1/rate,dt=>{ticks++;return dt})
   assert(clock.alpha>=0&&clock.alpha<=1)
  }
  assert.equal(ticks,240)
  assert(Math.abs(elapsed-4)<1e-9)
  assert(clock.carry<1e-10)
 }
})
test('late frames retain fractions and never lose time at a rate change',()=>{
 const clock=new SimulationClock()
 let input=0,output=0
 for(let i=0;i<900;i++){
  const dt=.003+(i%13)*.003
  input+=dt;output+=clock.advance(dt,t=>t)
  assert(Math.abs(input-output-clock.carry)<1e-9)
 }
})
test('intermediate model poses are smooth, reversible and ignore discontinuities',()=>{
 const p=new PoseHistory(),node=new Group(),anchor=new Vector3()
 p.next();p.save(node,anchor)
 node.position.x=2;anchor.x=2;node.rotation.y=1
 const q=node.quaternion.clone()
 p.blend(node,.25)
 assert.equal(node.position.x,.5);assert.equal(anchor.x,.5)
 assert(Math.abs(node.rotation.y-.25)<1e-6)
 p.restore()
 assert.equal(node.position.x,2);assert.equal(anchor.x,2);assert(node.quaternion.equals(q))
 node.position.x=20;p.blend(node,.5);assert.equal(node.position.x,20)
 p.reset();p.blend(node,.5);assert.equal(node.position.x,20)
})
