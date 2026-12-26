import test from 'node:test'
import assert from 'node:assert/strict'
import {UniformArena} from './programs.mjs'
import {lightBytes,writeDraw} from './view.mjs'
import {Color} from './math.mjs'

function fixture(){
 const buffers=[],writes=[]
 const device={
  createBuffer({size}){
   const buffer={size,destroy(){this.destroyed=true}}
   buffers.push(buffer)
   return buffer
  },
  createBindGroup({entries}){return entries.map(e=>e.resource)},
  queue:{writeBuffer(buffer,offset,data,start,length){
   assert.equal(buffer.size,data.byteLength)
   assert.ok(offset+length<=buffer.size&&start+length<=data.byteLength)
   writes.push([buffer,length])
  }}
 }
 return {buffers,writes,arena:new UniformArena(device,{})}
}

test('a small view fits one uniform page and a large first view stays bounded',()=>{
 for(const [draws,kib] of [[0,64],[5,64],[1025,576],[1000000,8192]]){
  const {arena,buffers}=fixture()
  arena.estimate(draws)
  assert.equal(buffers.length,0)
  const page=arena.allocate(lightBytes)
  assert.equal(page.buffer.size,kib*1024)
  for(let i=0;i<Math.min(draws,15000);i++)assert.equal(arena.allocate(512),page)
  arena.dispose()
  assert.ok(page.buffer.destroyed)
 }
})

test('unexpectedly large uniforms spill without moving old slots or their lighting',()=>{
 const {arena,buffers,writes}=fixture()
 const lights=arena.allocate(lightBytes)
 const first=arena.bind(lights,lights)
 const last=new Map()
 for(let i=0;i<1000;i++){
  const n=[164,256,432,16384][i%4],page=arena.allocate(n)
  const binding=arena.bind(page,lights)
  assert.equal(page.at%256,0)
  assert.ok(page.at+binding[0].size<=page.buffer.size)
  assert.equal(binding[0].buffer,page.buffer)
  assert.equal(binding[1].buffer,lights.buffer)
  assert.equal(binding,arena.bind(page,lights))
  assert.ok(page.at>=(last.get(page.buffer)??0))
  last.set(page.buffer,page.at+Math.ceil(n/256)*256)
 }
 assert.equal(arena.bind(lights,lights),first)
 assert.ok(buffers.length>1)
 arena.flush()
 assert.deepEqual(writes,[...last])
 assert.equal(arena.allocate(lightBytes),lights)
 assert.equal(lights.at,0)
 arena.flush()
 assert.deepEqual(writes.slice(last.size),[[lights.buffer,Math.ceil(lightBytes/256)*256]])
 arena.dispose()
 assert.ok(buffers.every(b=>b.destroyed))
})

test('live emissive and dielectric colours are scaled without mutating their sources',()=>{
 const arena={floats:new Float32Array(12).fill(-1)}
 const pack={fields:['emissive','evSpecular'].map((name,i)=>({name,type:'vec3',offset:i*4}))}
 const m={emissive:new Color(.5,.25,.125),emissiveIntensity:2,ior:3,
  specularColor:new Color(.5,.75,1),specularIntensity:2}
 const write=()=>writeDraw(arena,4,pack,{}, {},m,{},null)
 write()
 assert.deepEqual([...arena.floats.slice(4)],[1,.5,.25,-1,.25,.375,.5,-1])
 m.specularColor=null
 m.emissiveIntensity=4
 write()
 assert.deepEqual([...arena.floats.slice(4)],[2,1,.5,-1,.25,.25,.25,-1])
 assert.deepEqual(m.emissive.toArray(),[.5,.25,.125])
})
