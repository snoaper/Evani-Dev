import test from 'node:test'
import assert from 'node:assert/strict'
import {BufferAttribute,BufferGeometry} from './buffers.mjs'
import {Streams} from './streams.mjs'

function fixture(){
 const writes=[],retired=[]
 const device={limits:{maxVertexBuffers:8},createBuffer:({size})=>new Uint8Array(size),
  queue:{writeBuffer(buffer,offset,data,start=0,length=data.byteLength){
   assert.equal((offset|length)&3,0)
   const src=data.buffer??data
   buffer.set(new Uint8Array(src,(data.byteOffset??0)+start,length),offset)
   writes.push({offset,length,src})
  }}}
 return {streams:new Streams(device,b=>retired.push(b)),writes,retired}
}

test('ordinary and interleaved inputs can omit the attribute stride or offset',()=>{
 const {streams}=fixture(),g=new BufferGeometry()
 const data={array:new Int16Array(12),stride:6,version:0}
 g.setAttribute('position',{array:new Float32Array(6),itemSize:3,version:0})
 g.setAttribute('color',{array:new Uint8Array(8),normalized:true,itemSize:4,version:0})
 g.setAttribute('uv',{data,itemSize:2,normalized:true})
 g.setAttribute('uv1',{data,itemSize:2,offset:2,normalized:true})
 const attributes=Object.keys(g.attributes).map((name,location)=>({name,location,type:'vec4'}))
 const layout=streams.describe({id:0,attributes},{},g)
 assert.deepEqual(layout.buffers.map(b=>b.arrayStride),[12,4,12])
 assert.deepEqual(layout.buffers.flatMap(b=>b.attributes.map(a=>[a.offset,a.format])),
  [[0,'float32x3'],[0,'unorm8x4'],[0,'snorm16x2'],[4,'snorm16x2']])
 const refs=[]
 assert.ok(streams.changed(layout,g,refs))
 assert.equal(streams.changed(layout,g,refs),false)
})

test('distant ranges are aligned, merged locally and cleared before the callback',()=>{
 const {streams,writes}=fixture()
 const a=new BufferAttribute(new Uint16Array(50003).subarray(1,50002),1)
 let callbacks=0
 a.onUpload(()=>{callbacks++;assert.equal(a.updateRanges.length,0)})
 const gpu=streams.get(a,16)
 streams.sequence++
 a.array[50000]=19;a.array[1]=3;a.array[3]=11
 for(const [start,count] of [[50000,1],[2,2],[1,2],[2,1]])a.addUpdateRange(start,count)
 a.needsUpdate=true
 assert.equal(streams.get(a,16),gpu)
 assert.deepEqual(writes.slice(1).map(w=>[w.offset,w.length]),[[0,8],[100000,4]])
 assert.deepEqual(new Uint16Array(gpu.buffer),new Uint16Array([...a.array,0]))
 assert.equal(callbacks,2)
 // Ranges describe edits to the same array. A replacement needs a full copy.
 streams.sequence++
 a.array=a.array.slice().fill(42);a.addUpdateRange(3,1)
 streams.get(a,16)
 assert.equal(writes.at(-1).length,gpu.length)
 assert.equal(new Uint16Array(gpu.buffer)[49999],42)
})

test('a clean read carried into the next submission survives all later views',()=>{
 const {streams,writes,retired}=fixture()
 const a=new BufferAttribute(new Float32Array([0,2,3]),3),layout={slots:[{source:a}]},refs=[]
 const bind=()=>{streams.changed(layout,{},refs);return refs[0]}
 bind()
 for(let frame=1;frame<=16;frame++){
  streams.sequence++
  const views=[frame%2?bind():streams.get(a,32)]
  assert.equal(views[0],bind())
  for(let i=0;i<3;i++){
   a.array[0]++;a.needsUpdate=true;a.addUpdateRange(0,1)
   views.push(bind())
  }
  assert.equal(new Set(views).size,4)
  for(let i=0;i<views.length;i++)assert.deepEqual([...new Float32Array(views[i].buffer)],[(frame-1)*3+i,2,3])
 }
 assert.equal(writes.length,49)
 streams.release(a)
 assert.equal(new Set(retired).size,4)
 assert.ok(!retired.includes(bind()))
})

test('repeated normalized expansion and index widening reuse conversion storage',()=>{
 for(const expand of [true,false]){
  const {streams,writes}=fixture(),usage=expand?32:16
  const a=new BufferAttribute(new Uint8Array([0,128,255]),expand?3:1,expand)
  const first=streams.get(a,usage,expand)
  for(const n of [1,32,63]){
   a.array[0]=n;a.needsUpdate=true
   const gpu=streams.get(a,usage,expand)
   if(expand)assert.equal(new Float32Array(gpu.buffer)[0],Math.fround(n/255))
   else assert.deepEqual([...new Uint16Array(gpu.buffer)],[n,128,255,0])
  }
  assert.equal(first[0],0)
  assert.equal(writes[1].src,writes[3].src)
 }
})

test('sparse edits of widened indices use source elements and aligned destination bytes',()=>{
 const {streams,writes}=fixture(),a=new BufferAttribute(new Uint8Array(65535).fill(10),1)
 const gpu=streams.get(a,16)
 streams.sequence++
 a.array[1]=7;a.array[65534]=88
 a.addUpdateRange(1,1);a.addUpdateRange(65534,1);a.needsUpdate=true
 streams.get(a,16)
 assert.deepEqual(writes.slice(1).map(w=>[w.offset,w.length]),[[0,4],[131068,4]])
 const values=new Uint16Array(gpu.buffer)
 assert.deepEqual([...values.slice(0,3)],[10,7,10])
 assert.deepEqual([...values.slice(-3)],[10,88,0])
})

test('replacing the source in an upload callback cannot hide an update',()=>{
 const {streams}=fixture(),a=new BufferAttribute(new Float32Array([4]),1)
 a.onUpload(()=>{a.array=new Float32Array([9]);a.onUpload(null)})
 const first=streams.get(a,32),second=streams.get(a,32)
 assert.equal(new Float32Array(first.buffer)[0],4)
 assert.equal(new Float32Array(second.buffer)[0],9)
})
