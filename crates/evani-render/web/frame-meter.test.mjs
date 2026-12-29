import test from 'node:test'
import assert from 'node:assert/strict'
import {FrameMeter} from './frame-meter.mjs'

test('rates count actual draws and carry the last boundary between windows',()=>{
  const meter=new FrameMeter()
  for(let i=0;i<75;i++)assert.equal(meter.end(i*1000/75,2),null)
  const first=meter.end(1000,2)
  assert.equal(first.rate,75)
  assert.equal(first.frames,75)
  assert.equal(first.cpu,2)
  assert.ok(Math.abs(first.p95-1000/75)<1e-6)
  assert.equal(first.gpu,null)
  for(let i=1;i<=120;i++)meter.end(1000+i*1000/120,3)
  assert.equal(meter.latest.rate,120)
  assert.equal(meter.latest.cpu,3)
})

test('long frames count, hidden tabs and clock resets clear the window',()=>{
  const meter=new FrameMeter()
  for(let i=0;i<=55;i++)meter.end(i*16,2)
  const s=meter.end(1000,5)
  assert.equal(s.longest,120)
  assert.equal(s.rate,56)
  assert.equal(s.p95,16)
  meter.reset()
  assert.equal(meter.latest,null)
  assert.equal(meter.end(30000,2),null)
  assert.equal(meter.end(30000,2),null)
  assert.equal(meter.end(500,2),null)
  assert.equal(meter.end(1500,2).rate,1)
  assert.equal(meter.end(NaN,2),null)
})

function fixture(t) {
  // Mock only the WebGPU interfaces used by the meter. Never create an
  // extra encoder, pass or device queue submission to read a timestamp.
  const calls=[]
  const event=k=>(...args)=>calls.push([k,...args])
  const data=new BigUint64Array([123456789123456789n,123456789131556789n])
  let release
  const read={destroy:event('destroy read'),mapState:'unmapped',
    mapAsync(){this.mapState='pending';return new Promise(ok=>{release=()=>{this.mapState='mapped';ok()}})},
    getMappedRange:()=>data.buffer,unmap(){this.mapState='unmapped'}}
  const result={destroy:event('destroy result')},pair={destroy:event('destroy pair')}
  const device={features:new Set(['timestamp-query']),createQuerySet:()=>pair,
    createBuffer:d=>d.usage&1?read:result}
  const encoder={resolveQuerySet:event('resolve'),copyBufferToBuffer:event('copy')}
  for(const [key,value] of Object.entries({GPUBufferUsage:{MAP_READ:1,COPY_SRC:4,COPY_DST:8,QUERY_RESOLVE:512},GPUMapMode:{READ:1}})){
    const before=Object.getOwnPropertyDescriptor(globalThis,key)
    Object.defineProperty(globalThis,key,{value,configurable:true})
    t.after(()=>before?Object.defineProperty(globalThis,key,before):delete globalThis[key])
  }
  return {calls,read,result,pair,device,encoder,data,release:()=>release()}
}

test('pacing bursts share the readout without allocating another query or waiting on the queue',async t=>{
  const f=fixture(t),m=new FrameMeter(),samples=[]
  const report=ms=>samples.push(ms)
  m.end(0,0)
  for(let i=0;i<5;i++){
    const now=2+12*i
    if(!i)m.begin(f.device,now)
    assert.ok(m.sample(f.device,now,report))
    const desc={}
    m.pass(desc,true)
    assert.equal(desc.timestampWrites.querySet,f.pair)
    assert.ok(m.resolve(f.encoder))
    const done=m.submitted()
    assert.ok(m.sample(f.device,now+1,report))
    assert.equal(m.active,false)
    f.release()
    await done
  }
  assert.deepEqual(samples,Array(5).fill(8.1))
  assert.equal(f.calls.length,10) // one resolve and one copy per pair
  assert.equal(m.end(1000,1).samples,1)
  m.dispose()
})

test('a clock request can fall back if timestamps are unavailable, slow or repeatedly empty',async t=>{
  const f=fixture(t),m=new FrameMeter(),report=()=>assert.fail('stale or invalid GPU time')
  assert.equal(m.sample({features:new Set()},0,report),false)
  f.data[1]=f.data[0]
  for(let i=0;i<2;i++){
    const now=500*i
    assert.ok(m.sample(f.device,now,report))
    m.pass({},true)
    m.resolve(f.encoder)
    const done=m.submitted()
    assert.equal(m.sample(f.device,now+300,report),false)
    f.release()
    await done
  }
  assert.equal(m.sample(f.device,1100,report),false)
  m.reset()
  assert.ok(m.sample(f.device,1101,report))
  m.dispose()
})

test('discard an old pacing callback across visibility changes',async t=>{
  const f=fixture(t),m=new FrameMeter()
  assert.ok(m.sample(f.device,25,()=>assert.fail('stale time after reset')))
  m.pass({},true)
  m.resolve(f.encoder)
  const done=m.submitted()
  m.reset()
  f.release()
  await done
  assert.equal(m.samples,0)
  m.dispose()
})

test('timestamps span the first through the screen pass, without mapping before submit',async t=>{
  const f=fixture(t),m=new FrameMeter()
  m.begin(f.device,0)
  const a={},b={},c={},d={}
  m.pass(a,false)
  m.pass(b,false)
  assert.equal(m.resolve(f.encoder),false)
  m.pass(c,true)
  m.pass(d,true)
  assert.deepEqual(a.timestampWrites,{querySet:f.pair,beginningOfPassWriteIndex:0})
  assert.deepEqual(b,{})
  assert.deepEqual(c.timestampWrites,{querySet:f.pair,endOfPassWriteIndex:1})
  assert.deepEqual(d,{})
  assert.ok(m.resolve(f.encoder))
  assert.equal(m.resolve(f.encoder),false)
  assert.deepEqual(f.calls,[['resolve',f.pair,0,2,f.result,0],['copy',f.result,0,f.read,0,16]])
  assert.equal(f.read.mapState,'unmapped')
  const done=m.submitted()
  m.end(0,1)
  m.begin(f.device,500)
  assert.equal(m.active,false)
  f.release()
  await done
  assert.equal(f.read.mapState,'unmapped')
  assert.equal(m.end(1000,1).gpu,8.1)
  assert.equal(m.latest.samples,1)
  m.dispose()
  assert.equal(f.calls.length,5)
})

test('no timestamp support leaves pass descriptors and encoders untouched',()=>{
  const m=new FrameMeter(),desc={}
  m.begin({features:new Set()},200)
  m.pass(desc,true)
  assert.deepEqual(desc,{})
  assert.equal(m.resolve(null),false)
  m.end(200,2)
  assert.equal(m.end(1200,2).gpu,null)
  m.dispose()
})

test('a late sample from before a pause cannot contaminate the next measurement',async t=>{
  const f=fixture(t),m=new FrameMeter(),pass={}
  m.begin(f.device,0)
  m.pass(pass,true)
  assert.deepEqual(pass.timestampWrites,{querySet:f.pair,beginningOfPassWriteIndex:0,endOfPassWriteIndex:1})
  assert.ok(m.resolve(f.encoder))
  const p=m.submitted()
  m.reset()
  f.release()
  await p
  assert.equal(f.read.mapState,'unmapped')
  m.end(0,1)
  assert.equal(m.end(1000,1).gpu,null)
  m.begin(f.device,1000)
  assert.equal(m.active,true)
  m.end(1010,2)
  m.begin(f.device,1099)
  assert.equal(m.active,false)
  m.dispose()
})
