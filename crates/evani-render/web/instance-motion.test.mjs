import {test} from 'node:test'
import assert from 'node:assert/strict'
import {InstanceMotion,instanceMotionShader} from './instance-motion.mjs'

function positions(count,x){
 const data=new Float32Array(count*16)
 for(let i=0;i<count;i++){
  const j=i*16
  data[j]=data[j+5]=data[j+10]=data[j+15]=1
  data[j+12]=x+i
 }
 return data
}

// Record bound data at dispatch. In particular writeBuffer must snapshot its
// input, since the game updates the very same arrays on the next tick.
function fixture(limits={}){
 const buffers=[],writes=[],dispatches=[],errors=[]
 const stats={passes:0,ends:0,groups:0,compiles:0}
 const kernel={getBindGroupLayout:i=>{assert.equal(i,0);return {}}}
 const device={
  limits,
  createShaderModule({code}){assert.equal(code,instanceMotionShader);return {}},
  async createComputePipelineAsync(desc){
   assert.equal(desc.compute.entryPoint,'samplePose');stats.compiles++
   return kernel
  },
  createBuffer({size,usage}){
   const buffer={size,usage,destroy(){assert(!this.dead);this.dead=true}}
   buffers.push(buffer);return buffer
  },
  createBindGroup({entries}){
   stats.groups++
   return entries.map(({binding,resource},i)=>{assert.equal(binding,i);return resource.buffer})
  },
  queue:{writeBuffer(dst,offset,src,first=0,length=src.length-first){
   assert(!dst.dead&&dst.usage&8)
   assert.equal(offset,0)
   assert(length*4<=dst.size)
   dst.data=src.slice(first,first+length)
   writes.push(dst)
  }}
 }
 const surface={device,garbage:[],reportShader(name,source,issues){errors.push(...issues)},
  commands(){
   return this.encoder??={beginComputePass(){
    stats.passes++
    let group
    return {
     setPipeline:p=>assert.equal(p,kernel),
     setBindGroup(i,g){assert.equal(i,0);group=g},
     dispatchWorkgroups(groups){
      const [input,bounds,previous,current,out]=group
      const [count,shared]=bounds.data
      assert.equal(groups,Math.ceil(count/64))
      assert(current.data.length>=count*16)
      assert(!shared||previous.data.length>=shared*16)
      dispatches.push({input:input.data,bounds:bounds.data,a:previous.data,b:current.data,out})
     },
     end(){stats.ends++}
    }
   }}
  },
  flush(){
   assert.equal(stats.passes,stats.ends)
   this.encoder=null
   for(const resource of this.garbage)resource.destroy()
   this.garbage.length=0
  }}
 return {surface,stats,device,buffers,writes,dispatches,errors,kernel,motion:new InstanceMotion(surface)}
}

test('one prepared pipeline, a single pass for multiple banks, no work for empty frames',async()=>{
 const {motion,surface,stats,buffers,dispatches,writes}=fixture()
 const a={},b={}
 assert(!motion.available&&!motion.begin(.5)&&!motion.warm(a,12))
 assert.equal(motion.ready(),motion.ready())
 assert(await motion.ready())
 assert(motion.available)
 assert(motion.begin(.5))
 motion.end()
 assert.equal(stats.passes+writes.length,0)
 assert(motion.warm(a,129)&&motion.warm(b,64)&&motion.warm(a,65))
 assert.equal(buffers.length,9)
 assert(motion.begin(.5))
 const prior=positions(129,1),live=positions(129,2)
 const outA=motion.mix(a,prior,live,1,129)
 const outB=motion.mix(b,prior,live,1,17,5)
 motion.end();surface.flush()
 assert.deepEqual(stats,{compiles:1,passes:1,ends:1,groups:4})
 assert.equal(writes.length,7)
 assert.deepEqual(dispatches[0].input,new Float32Array([.5,25]))
 assert.equal(dispatches[0].input,dispatches[1].input)
 assert.equal(dispatches[0].out,outA)
 assert.equal(dispatches[1].out,outB)
 assert.notEqual(outA,outB)
 assert.equal(outA.usage,128|32)
 assert.equal(outA.size,129*64)
 assert.deepEqual(dispatches[1].bounds,new Uint32Array([17,5]))
 assert.equal(dispatches[1].a.length,5*16)
 assert.equal(dispatches[1].b.length,17*16)
 motion.dispose()
 assert(buffers.every(b=>b.dead))
})

test('steady ticks upload one pose, intervening displays only a fraction, skipped versions restore both',async()=>{
 const {motion,surface,writes,dispatches,stats}=fixture()
 await motion.ready()
 const owner={},a=positions(65,0),b=positions(65,1)
 const run=(alpha,version,count=65,previousCount=count)=>{
  writes.length=0
  assert(motion.begin(alpha,3))
  const out=motion.mix(owner,a,b,version,count,previousCount)
  motion.end();surface.flush()
  assert.equal(out,dispatches[0].out)
  return [writes.filter(x=>x.usage&128).length,writes.length]
 }
 assert.deepEqual(run(0,10),[2,4])
 assert.deepEqual(run(.5,10),[0,1])
 assert.deepEqual(run(.5,10),[0,0])
 a.set(b);b.set(positions(65,2))
 assert.deepEqual(run(.5,11),[1,1])
 assert.deepEqual(dispatches.at(-1).a,a)
 assert.deepEqual(dispatches.at(-1).b,b)
 a.set(b);b.set(positions(65,3))
 assert.deepEqual(run(.5,12,17,65),[1,2])
 assert.deepEqual(dispatches.at(-1).bounds,new Uint32Array([17,17]))
 a.set(b);b.set(positions(65,4))
 assert.deepEqual(run(.5,13,65,17),[1,2])
 assert.deepEqual(dispatches.at(-1).a,a.slice(0,17*16))
 assert.deepEqual(dispatches.at(-1).bounds,new Uint32Array([65,17]))
 a.set(positions(65,-5));b.set(positions(65,-4))
 assert.deepEqual(run(1,18),[2,4])
 assert.deepEqual(dispatches.at(-1).a,a)
 assert.deepEqual(dispatches.at(-1).b,b)
 assert.deepEqual(dispatches.at(-1).input,new Float32Array([1,9]))
 assert.equal(stats.groups,2)
 motion.dispose()
})

test('new slots and a changed prefix never sample unwritten history',async()=>{
 const {motion,surface,writes,dispatches}=fixture()
 await motion.ready()
 const owner={},a=positions(15,9),b=positions(15,10)
 motion.warm(owner,15)
 assert(motion.begin(-1))
 const output=motion.mix(owner,null,b,8,7,0)
 assert(output)
 assert.deepEqual(dispatches[0].bounds,new Uint32Array([7,0]))
 assert.equal(dispatches[0].input[0],0)
 assert.equal(dispatches[0].a,undefined)
 motion.end();surface.flush()
 writes.length=0
 assert(motion.begin(2))
 assert.equal(motion.mix(owner,a,b,9,15,12),output)
 assert.deepEqual(dispatches[1].bounds,new Uint32Array([15,12]))
 assert.equal(dispatches[1].input[0],1)
 assert.equal(writes.filter(x=>x.usage&128).length,2)
 assert.deepEqual(dispatches[1].a,a.slice(0,12*16))
 assert.throws(()=>motion.mix(owner,a,b,9,15),/twice/)
 motion.end();surface.flush()
 motion.dispose()
})

test('resizing and release retire referenced buffers only after the surface submits',async()=>{
 const {motion,surface,buffers}=fixture()
 surface.debugReadback=true
 await motion.ready()
 const o={},a=positions(64,0)
 motion.begin(.5)
 const first=motion.mix(o,a,a,1,4)
 assert.equal(first.usage,128|32|4)
 motion.end()
 assert(motion.warm(o,64))
 assert.equal(surface.garbage.length,4)
 assert(!first.dead)
 surface.flush()
 assert(first.dead)
 motion.begin(.5)
 const second=motion.mix(o,a,a,2,64)
 motion.end()
 assert.notEqual(first,second)
 motion.release(o);motion.release(o)
 assert(!second.dead)
 assert.equal(surface.garbage.length,4)
 motion.dispose();motion.dispose()
 assert(!motion.available&&!motion.begin(.5))
 surface.flush()
 assert(buffers.every(b=>b.dead))
})

test('invalid inputs and device limits leave the ordinary vertex stream available',async()=>{
 const {motion,surface,buffers,stats}=fixture({maxStorageBufferBindingSize:64*8})
 await motion.ready()
 const owner={},a=positions(12,1)
 assert(!motion.warm(owner,9))
 assert.throws(()=>motion.begin(NaN),/interval/)
 assert(motion.begin(.5))
 assert.throws(()=>motion.begin(1),/open/)
 for(const args of [[a,a,1,9],[a,a,1,0],[a,a,1,-1],[a,a,1,1.1],[a,a,undefined,2],
  [a,new Uint32Array(16),1,1],[a,new Float32Array(15),1,1],[null,a,1,1],[a,a,1,1,-1]]){
  assert.equal(motion.mix(owner,...args),null)
 }
 motion.end()
 assert.equal(stats.passes,0)
 assert.equal(buffers.length,1)
 surface.lost=true
 assert(!motion.available&&!motion.begin(.5))
 surface.lost=false;surface.device={}
 assert(!motion.available)
 motion.dispose()
 assert(buffers[0].dead)
})

test('an unsupported, rejected or late compile cannot activate an abandoned device',async()=>{
 const missing=new InstanceMotion({device:{}})
 assert.equal(await missing.ready(),false)
 const bad=fixture()
 bad.device.createComputePipelineAsync=async()=>{throw Error('Missing kernel')}
 assert.equal(await bad.motion.ready(),false)
 assert.equal(bad.errors[0].message,'Missing kernel')
 assert.equal(bad.buffers.length,0)
 const late=fixture()
 let finish
 late.device.createComputePipelineAsync=()=>new Promise(resolve=>{finish=resolve})
 const pending=late.motion.ready()
 late.motion.dispose()
 finish(late.kernel)
 assert.equal(await pending,false)
 assert(!late.motion.available)
 assert.equal(late.buffers.length,0)
})

test('surface budgets are bounded, reusable and preserved after an allocation error',async()=>{
 const {motion,device,buffers,errors}=fixture()
 await motion.ready()
 const owners=Array.from({length:128},()=>({}))
 for(const owner of owners)assert(motion.warm(owner,1))
 assert(!motion.warm({},1))
 for(const owner of owners)motion.release(owner)
 const owner=owners[0]
 assert(motion.warm(owner,262144))
 assert(!motion.warm({},1))
 motion.release(owner)
 assert(motion.warm(owner,64))
 const live=buffers.slice(-4)
 device.createBindGroup=()=>{throw Error('Failed to bind instances')}
 assert(!motion.warm(owner,128))
 assert.equal(errors[0].message,'Failed to bind instances')
 assert(buffers.slice(-4).every(b=>b.dead))
 assert(live.every(b=>!b.dead))
 assert(motion.warm(owner,64))
 motion.dispose()
 assert(buffers.every(b=>b.dead))
})
