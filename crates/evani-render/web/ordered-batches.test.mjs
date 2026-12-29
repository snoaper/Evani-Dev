import test from 'node:test'
import assert from 'node:assert/strict'
import {orderedBatches} from './ordered-batches.mjs'
import {Streams} from './streams.mjs'

test('ordered sections survive insertions and preserve contiguous draws across a boundary',()=>{
 const item={batch:{}},streams=new Streams({}),width=64
 let encoded=0
 function make(){
  const commands=[]
  encoded++
  return {drawIndexed(...args){commands.push(args)},finish(){return commands}}
 }
 function capture(rows,reset=false){
  const commands=new Uint32Array(rows.flat())
  Object.assign(item.batch,{commands,length:rows.length,calls:0,triangles:0})
  item.bundle=orderedBatches(item,make,width,4,reset)
  const expected=[],stats={calls:0,triangles:0}
  const obj={geometry:{index:{array:new Uint32Array(64)}},_multiDrawCount:rows.length,
   _multiDrawStarts:rows.map(r=>r[0]),_multiDrawCounts:rows.map(r=>r[1]),
   _indirectTexture:{image:{data:rows.map(r=>r[2])}}}
  streams.drawBatch({drawIndexed(...args){expected.push(args)}},obj,stats)
  assert.deepEqual(item.bundle.active.flat(),expected)
  assert.equal(item.batch.calls,stats.calls)
  assert.equal(item.batch.triangles,stats.triangles)
  return item.bundle.active.slice()
 }
 const rows=[[0,6,63],[0,6,64],[0,6,65],[24,3,68],[48,9,130],[24,3,150]]
 const first=capture(rows,true)
 assert.equal(encoded,3)
 assert.deepEqual(first[0],[[6,3,0,0,63]])
 rows.splice(0,0,[24,3,4])
 const second=capture(rows)
 assert.equal(encoded,4)
 assert.equal(second[1],first[1])
 assert.equal(second[2],first[2])
 rows[4][0]=60
 const third=capture(rows)
 assert.equal(encoded,5)
 assert.equal(third[0],second[0])
 assert.notEqual(third[1],second[1])
 const short=capture(rows.slice(0,4))
 assert.equal(short.length,1)
 assert.equal(short[0],third[0])
 capture(rows,true)
 assert.equal(encoded,8)
})
