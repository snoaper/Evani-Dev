import test from 'node:test'
import assert from 'node:assert/strict'
import {BufferGeometry,DynamicDrawUsage,InstancedBufferAttribute,InstancedBufferGeometry} from './buffers.mjs'
import {Streams} from './streams.mjs'

function fixture(maxVertexBuffers=8){
 const writes=[],retired=[]
 const device={limits:{maxVertexBuffers},createBuffer:({size})=>new Uint8Array(size),
  queue:{writeBuffer(buffer,offset,data,start=0,length=data.byteLength){
   buffer.set(new Uint8Array(data.buffer??data,(data.byteOffset??0)+start,length),offset)
   writes.push([offset,length])
  }}}
 return {s:new Streams(device,b=>retired.push(b)),writes,retired}
}
const program=(...names)=>({id:1,attributes:names.map((name,location)=>({name,location,type:'vec4'}))})

test('discarding the CPU copy on upload preserves the full mesh across cameras and frames',()=>{
 const {s,writes,retired}=fixture()
 const discard=array=>({array,version:0,onUploadCallback(){this.array=new this.array.constructor(0)}})
 const source=discard(new Float32Array(9)),g={index:discard(new Uint32Array(2043))}
 for(let pass=0;pass<3;pass++){
  if(pass===2)s.sequence++
  const refs=[]
  s.changed({slots:[{source}]},g,refs)
  assert.equal(refs[0].byteLength,36)
  assert.equal(refs.index.byteLength,8172)
  assert.equal(source.array.length,0)
  assert.equal(g.index.array.length,0)
  assert.equal(s.buffers.get(source).src,source.array)
 }
 assert.equal(writes.length,2)
 assert.deepEqual(retired,[])
})

test('nonempty replacement in an upload callback is still data for the next view',()=>{
 const {s,writes}=fixture(),layout={slots:[]}
 const g={index:{array:new Uint32Array([0,1,2]),version:0,
  onUploadCallback(){this.array=new Uint32Array([2,1,0]);this.onUploadCallback=null}}}
 const a=[],b=[]
 s.changed(layout,g,a)
 s.changed(layout,g,b)
 assert.equal(writes.length,2)
 assert.deepEqual([...new Uint32Array(a.index.buffer)],[0,1,2])
 assert.deepEqual([...new Uint32Array(b.index.buffer)],[2,1,0])
})

test('explicit strides keep aligned normalized channels native and expand misaligned neighbours',()=>{
 const {s}=fixture(),g=new BufferGeometry(),refs=[]
 const data={array:new Uint8Array([0,255,0,1,2,0,255,3]),version:0}
 const channel=offset=>({data,offset,stride:4,itemSize:2,count:2,normalized:true,
  getComponent(i,j){return data.array[i*4+offset+j]/255}})
 g.setAttribute('left',channel(2)).setAttribute('right',channel(1))
 const layout=s.describe(program('left','right'),{},g)
 assert.deepEqual(layout.buffers.map(b=>[b.arrayStride,b.attributes[0].format,b.attributes[0].offset]),
  [[4,'unorm8x2',2],[8,'float32x2',0]])
 s.changed(layout,g,refs)
 assert.deepEqual(refs[0],data.array)
 assert.deepEqual([...new Float32Array(refs[1].buffer)],[1,0,0,1])
})

test('batch texture ranges skip untouched matrices but a second view gets a complete snapshot',()=>{
 const {s,writes}=fixture(),g=new BufferGeometry(),refs=[]
 const data=new Float32Array(8192),last=data.length-16
 const tex={image:{data},version:0,updateRanges:[],clearUpdateRanges(){this.updateRanges.length=0},
  onUpdate(){assert.equal(this.updateRanges.length,0)}}
 const o={geometry:g,isBatchedMesh:true,_matricesTexture:tex}
 const layout=s.describe(program('batchingMatrix'),o,g)
 s.preloadInstances(o)
 s.sequence++
 data[0]=2;data[last]=3;tex.version++
 tex.updateRanges.push({start:last,count:16},{start:0,count:16})
 s.changed(layout,g,refs)
 assert.deepEqual(writes.slice(1),[[0,64],[last*4,64]])
 const first=new Float32Array(refs[0].buffer)
 s.sequence++
 assert.equal(s.changed(layout,g,refs),false)
 data[0]=4;tex.version++;tex.updateRanges.push({start:0,count:1})
 assert.equal(s.changed(layout,g,refs),true)
 assert.deepEqual(writes.at(-1),[0,data.byteLength])
 assert.deepEqual([first[0],first[last]],[2,3])
 assert.deepEqual(new Float32Array(refs[0].buffer),data)
})

test('repeated vec4 instance edits preserve every copy across views and packed mobile layouts',()=>{
 for(const limit of [1,8]){
  const {s}=fixture(limit),g=new InstancedBufferGeometry(),refs=[]
  const a=new InstancedBufferAttribute(new Float32Array([1,2,3,4,5,6,7,8]),4,false,3).setUsage(DynamicDrawUsage)
  g.setAttribute('heading',a).setAttribute('size',new InstancedBufferAttribute(new Float32Array(6),1))
  const layout=s.describe(program('heading','size'),{},g)
  s.changed(layout,g,refs)
  const stride=layout.buffers[0].arrayStride/4
  const read=b=>Array.from({length:6},(_,i)=>new Float32Array(b.buffer)[i*stride+3])
  const prior=refs[0],packed=s.buffers.get(a)?.packed
  s.sequence++
  assert.equal(s.changed(layout,g,refs),false)
  a.array[7]=19;a.needsUpdate=true;a.addUpdateRange(7,1)
  assert.equal(s.changed(layout,g,refs),true)
  assert.deepEqual(read(prior),[4,4,4,8,8,8])
  assert.deepEqual(read(refs[0]),[4,4,4,19,19,19])
  if(limit===8){
   assert.ok(packed instanceof Float32Array)
   assert.equal(s.buffers.get(a).packed,packed)
  }
 }
})

test('switching from widened to 32-bit indices rebinds even when padded sizes match',()=>{
 const {s,retired}=fixture(),g=new BufferGeometry().setIndex(new Uint8Array([0,2,1])),refs=[]
 const layout=s.describe(program(),{},g)
 s.changed(layout,g,refs)
 const original=refs.index
 s.sequence++
 g.index.array=new Uint32Array([1,0]);g.index.count=2
 assert.equal(s.changed(layout,g,refs),true)
 assert.notEqual(refs.index,original)
 assert.deepEqual([...new Uint16Array(original.buffer)],[0,2,1,0])
 assert.deepEqual([...new Uint32Array(refs.index.buffer)],[1,0])
 assert.deepEqual(retired,[original])
 g.dispose()
 assert.deepEqual(retired,[original,refs.index])
})
