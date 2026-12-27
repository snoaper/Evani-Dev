import test from 'node:test'
import assert from 'node:assert/strict'
import {Session} from './device.mjs'
import {Scene,PerspectiveCamera} from './nodes.mjs'
import {RenderTarget} from './surfaces.mjs'

function deferred(){
 const result={}
 result.promise=new Promise((resolve,reject)=>Object.assign(result,{resolve,reject}))
 return result
}
function gpu(){
 const events=[],fences=[],loss=deferred()
 let encoders=0
 return {
  events,fences,loss,lost:loss.promise,addEventListener(){},destroy(){events.push('destroy')},
  limits:{maxVertexBuffers:8},features:new Set(),createSampler:()=>({}),createBindGroupLayout:()=>({}),
  createPipelineLayout:()=>({}),createBuffer:()=>({destroy(){}}),
  createTexture:({format,mipLevelCount})=>({format,mipLevelCount,createView:()=>({}),destroy(){}}),
  createCommandEncoder(){
   const id=++encoders
   return {beginRenderPass:()=>({end(){}}),finish:()=>id}
  },
  queue:{
   writeBuffer(){},submit(buffers){events.push(...buffers)},
   onSubmittedWorkDone(){
    events.push('fence')
    const f=deferred();fences.push(f)
    return f.promise
   }
  }
 }
}
function surface(session){
 const context={configure(){},unconfigure(){},getCurrentTexture:()=>({createView:()=>({})})}
 const canvas=Object.assign(new EventTarget(),{width:128,height:128,getContext:()=>context})
 return session.create({canvas,antialias:false})
}
function setup(maxFramesInFlight){
 const errors=[],session=new Session(null,{transfer:false,maxFramesInFlight,error:e=>errors.push(e)})
 const device=session.device=gpu()
 session.format='bgra8unorm'
 return {session,device,errors}
}

test('ordinary renders defer to a microtask and unbounded draws never request fences',async()=>{
 for(const limit of [undefined,0]){
  const {session,device}=setup(limit),r=surface(session)
  r.clear()
  assert.deepEqual(device.events,[])
  await Promise.resolve()
  assert.deepEqual(device.events,[1])
  assert.equal(session.tryFrame(()=>r.clear()),true)
  assert.deepEqual(device.events,[1,2])
  assert.equal(session.framesInFlight,0)
  session.close()
 }
 for(const limit of [-1,1.2,'2',NaN,Infinity,null])assert.throws(()=>setup(limit),RangeError)
})

test('a session fences multiple passes, surfaces and explicit submits once, after the last encoder',async()=>{
 const {session,device}=setup(2),a=surface(session),b=surface(session)
 const scene=new Scene(),eye=new PerspectiveCamera(),target=new RenderTarget(32,32)
 const poses=[]
 function draw(stamp){
  poses.push(stamp)
  assert.equal(session.tryFrame(assert.fail),false)
  b.setRenderTarget(target);b.render(scene,eye);b.flush()
  b.setRenderTarget(null);b.render(scene,eye);b.render(scene,eye)
  a.render(scene,eye)
  device.queue.submit(['external'])
 }
 assert.equal(session.tryFrame(draw,14.125),true)
 assert.deepEqual(device.events,[1,'external',2,3,'fence'])
 assert.equal(session.tryFrame(draw,28.25),true)
 assert.equal(session.framesInFlight,2)
 for(let i=0;i<100;i++)assert.equal(session.tryFrame(draw,30+i),false)
 assert.deepEqual(poses,[14.125,28.25])
 assert.equal(device.fences.length,2)
 device.fences[0].resolve()
 await Promise.resolve()
 assert.equal(session.framesInFlight,1)
 assert.deepEqual(poses,[14.125,28.25])
 assert.equal(session.tryFrame(draw,140),true)
 assert.deepEqual(poses,[14.125,28.25,140])
 assert.equal(device.events.length,15)
 device.fences[1].resolve();device.fences[2].resolve()
 await Promise.resolve()
 assert.equal(session.framesInFlight,0)
 session.close()
})

test('failed draws abort unfinished encoders, cover earlier submits and allow the next draw',async()=>{
 const {session,device,errors}=setup(1),a=surface(session),b=surface(session)
 const interrupted=Error('draw interrupted'),failure=Error('GPU completion failed')
 assert.throws(()=>session.tryFrame(()=>{
  a.clear();a.flush();b.clear();throw interrupted
 }),interrupted)
 assert.equal(b.encoder,null)
 assert.equal(session.tryFrame(assert.fail),false)
 device.fences[0].reject(failure)
 await Promise.resolve()
 assert.deepEqual(device.events,[1,'fence'])
 assert.deepEqual(errors,[failure])
 assert.equal(session.framesInFlight,0)
 device.queue.onSubmittedWorkDone=()=>{throw failure}
 assert.equal(session.tryFrame(()=>b.clear()),true)
 assert.deepEqual(errors,[failure,failure])
 assert.equal(session.framesInFlight,0)
 assert.throws(()=>session.tryFrame(async()=>a.clear()),/synchronous/)
 assert.equal(a.encoder,null)
 session.close()
})

test('a submit failure clears that surface and aborts subsequent encoders before resuming',async()=>{
 const {session,device}=setup(1),a=surface(session),b=surface(session)
 const draw=()=>{a.clear();b.clear()}
 const {submit}=device.queue
 device.queue.submit=()=>{throw Error('submit failed')}
 assert.throws(()=>session.tryFrame(draw),/submit failed/)
 assert.equal(a.dirty,false)
 assert.equal(b.dirty,false)
 assert.equal(b.encoder,null)
 assert.deepEqual(device.events,['fence'])
 device.fences[0].resolve()
 await Promise.resolve()
 device.queue.submit=submit
 assert.equal(session.tryFrame(draw),true)
 assert.deepEqual(device.events,['fence',3,4,'fence'])
 session.close()
 device.fences[1].resolve()
 await Promise.resolve()
 assert.equal(session.framesInFlight,0)
 assert.equal(session.tryFrame(assert.fail),false)
})

test('loss, replacement and close detach old fences and cancel pending device requests',async t=>{
 const saved=Object.getOwnPropertyDescriptor(globalThis,'navigator')
 t.after(()=>{
  if(saved)Object.defineProperty(globalThis,'navigator',saved)
  else delete globalThis.navigator
 })
 const first=gpu(),second=gpu(),late=gpu(),replacement=deferred(),cancelled=deferred()
 const devices=[first,replacement.promise,cancelled.promise]
 const adapter={features:new Set(),limits:{},requestDevice:()=>devices.shift()}
 const api={requestAdapter:async()=>adapter,getPreferredCanvasFormat:()=>'bgra8unorm'}
 Object.defineProperty(globalThis,'navigator',{value:{gpu:api},configurable:true})
 const errors=[],session=new Session(null,{transfer:false,maxFramesInFlight:1,error:e=>errors.push(e)})
 assert.equal(session.tryFrame(assert.fail),false)
 await session.start()
 const r=surface(session),draw=()=>r.clear(),tick=()=>new Promise(resolve=>setImmediate(resolve))
 assert.equal(session.tryFrame(draw),true)
 first.loss.resolve({})
 await tick()
 assert(r.lost)
 assert.equal(session.framesInFlight,0)
 assert.equal(session.tryFrame(assert.fail),false)
 replacement.resolve(second)
 await tick()
 assert(!r.lost)
 assert.equal(session.tryFrame(draw),true)
 first.fences[0].reject(Error('retired device'))
 await tick()
 assert.equal(session.framesInFlight,1)
 assert.equal(session.tryFrame(assert.fail),false)
 second.loss.resolve({})
 await tick()
 assert.equal(devices.length,0)
 session.close()
 cancelled.resolve(late);second.fences[0].resolve()
 await tick()
 assert.deepEqual(late.events,['destroy'])
 assert.equal(session.device,null)
 assert.equal(session.framesInFlight,0)
 assert.equal(session.tryFrame(assert.fail),false)
 assert.deepEqual(errors,[])
})
