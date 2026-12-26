import {PagePass} from './pages.mjs'
import {Streams} from './streams.mjs'
import {BoxGeometry} from './primitives.mjs'
import {BatchedMesh,PerspectiveCamera} from './nodes.mjs'
import {MeshBasicMaterial} from './surfaces.mjs'

// Hand the same projection, packed source indices and page masks to the
// CPU reference and the actual hardware pass. Readback is test-only.
export async function checkPages(device){
 let compared=0,draws=0
 for(const wide of [false,true]){
  const n=257,mesh=new BatchedMesh(n,wide?70000:n*24,n*36,new MeshBasicMaterial())
  mesh.gpuPages=true;mesh.depthPrefix=26
  for(let i=0;i<n;i++){
   const x=i%16*4-32,z=11-Math.floor(i/16)*6
   mesh.addInstance(mesh.addGeometry(new BoxGeometry(2,3,2).translate(x,0,z)))
  }
  const renderer={device,streams:new Streams(device,b=>b.destroy()),commands:()=>encoder}
  const engine=new PagePass(renderer),alloc=engine.allocate.bind(engine)
  engine.allocate=(n,flags,src)=>alloc(n,flags|GPUBufferUsage.COPY_SRC,src)
  const eye=new PerspectiveCamera(66,1.66,.25,140)
  const bytes=mesh.geometry.index.count*4
  const read=device.createBuffer({size:bytes+40,usage:GPUBufferUsage.COPY_DST|GPUBufferUsage.MAP_READ})
  let encoder
  for(let i=0;i<6;i++){
   const index=mesh.geometry.index
   if(i===2){index.array.fill(0,0,1800);index.addUpdateRange(0,1800);index.needsUpdate=true}
   for(let j=0;j<n;j++)mesh.setVisibleAt(j,(i+j)%7!==0)
   eye.position.x=i*.25;eye.rotation.y=(i-2)*.22;eye.updateMatrixWorld()
   mesh.setCustomSort(list=>list.sort((a,b)=>a.z-b.z))
   mesh.onBeforeRender(renderer,null,eye)
   const expected=[]
   let near=0
   for(const p of mesh.visiblePages){
    expected.push(...index.array.subarray(p.start,p.start+p.limit))
    if(p.z<=mesh.depthPrefix+p.sphere.radius)near=expected.length
   }
   encoder=device.createCommandEncoder()
   const data=engine.prepare(mesh,eye)
   encoder.copyBufferToBuffer(data.args,0,read,0,40)
   encoder.copyBufferToBuffer(data.indices,0,read,40,bytes)
   device.queue.submit([encoder.finish()])
   await read.mapAsync(GPUMapMode.READ)
   const u=new Uint32Array(read.getMappedRange())
   if(u[0]!==expected.length||u[5]!==near||u[1]!==1||u[6]!==1)
    throw Error('Incorrect indirect counts '+[i,wide,u[0],expected.length,u[5],near])
   for(let k=0;k<expected.length;k++)if(u[10+k]!==expected[k])throw Error('Incorrect GPU index at '+k)
   compared+=expected.length;draws++
   read.unmap();renderer.streams.sequence++
  }
  read.destroy()
 }
 return {compared,draws}
}

import {InstancePass} from './instance-pass.mjs'
import {InstancedInterleavedBuffer,InterleavedBufferAttribute} from './buffers.mjs'
import {InstancedMesh} from './nodes.mjs'
import {Matrix4,Color} from './math.mjs'
import {Frustum,Sphere} from './spatial.mjs'

export async function checkInstances(device){
 const capacity=2049,g=new BoxGeometry(),obj=new InstancedMesh(g,new MeshBasicMaterial(),capacity)
 obj.gpuInstances=true;g.computeBoundingSphere()
 const eye=new PerspectiveCamera(65,1.77,.12,240),pv=new Matrix4(),clip=new Frustum()
 const pose=new Matrix4(),tint=new Color(),bounds=new Sphere()
 for(let i=0;i<capacity;i++){
  const x=i%91-45,z=(i*41)%193-145
  obj.setMatrixAt(i,pose.makeScale(.7,.7,.7).setPosition(x,.5,z))
  obj.setColorAt(i,tint.setRGB(i*.25,1,1))
 }
 let encoder
 const r={device,streams:new Streams(device,b=>b.destroy()),commands:()=>encoder,options:{gpuInstances:true},debugReadback:true,garbage:[]}
 const pass=new InstancePass(r),list=[{object:obj}]
 const stride=18,signals=new InstancedInterleavedBuffer(new Float32Array(capacity*stride),stride)
 for(let i=0;i<capacity;i++)for(let j=0;j<stride;j++)signals.array[stride*i+j]=i*32+j+.5
 const bytes=capacity*12,payload=signals.array.byteLength
 const read=device.createBuffer({size:bytes+payload+20,usage:GPUBufferUsage.MAP_READ|GPUBufferUsage.COPY_DST})
 let n=0
 for(let j=0;j<6;j++){
  const ids=[]
  eye.position.set(j*.11,1.6,4)
  eye.rotation.y=(j-2.5)*.417
  eye.updateMatrixWorld(true)
  clip.setFromProjectionMatrix(pv.multiplyMatrices(eye.projectionMatrix,eye.matrixWorldInverse))
  obj.count=capacity-j*43
  if(j===2){
   g.setAttribute('signal',new InterleavedBufferAttribute(signals,4,0))
   g.setAttribute('custom',new InterleavedBufferAttribute(signals,3,7))
  }
  if(j===4){signals.array.fill(-3.125,0,stride*200);signals.needsUpdate=true}
  if(j===3){obj.setMatrixAt(37,pose.makeTranslation(0,0,-12));obj.instanceMatrix.needsUpdate=true}
  for(let i=0;i<obj.count;i++){
   obj.getMatrixAt(i,pose)
   bounds.copy(g.boundingSphere).applyMatrix4(pose)
   if(clip.intersectsSphere(bounds))ids.push(i)
  }
  encoder=device.createCommandEncoder()
  const batch=pass.select(list,eye).get(obj)
  encoder.copyBufferToBuffer(batch.args,0,read,0,20)
  encoder.copyBufferToBuffer(batch.tint,0,read,20,bytes)
  if(j>=2)encoder.copyBufferToBuffer(batch.payload,0,read,20+bytes,payload)
  device.queue.submit([encoder.finish()])
  await read.mapAsync(GPUMapMode.READ)
  const data=read.getMappedRange(),args=new Uint32Array(data,0,5),colors=new Float32Array(data,20)
  if(args[0]!==36||args[1]<ids.length||args[1]>obj.count)throw Error('Incorrect visibility count '+args[1]+' '+ids.length)
  let k=0
  const extra=new Float32Array(data,20+bytes)
  for(let i=0;i<args[1];i++){
   const id=colors[3*i]*4
   if(i&&colors[3*i]<=colors[3*i-3])throw Error('Instance order changed')
   if(j>=2)for(let l=0;l<stride;l++){
    if(extra[stride*i+l]!==signals.array[stride*id+l])throw Error('Packed instance data changed at '+[j,id,l])
   }
   if(id===ids[k])k++
  }
  if(k!==ids.length)throw Error('Visible instance rejected at '+k)
  n+=k
  read.unmap();r.streams.sequence++
 }
 read.destroy();pass.dispose()
 return n
}

import {LightTiles} from './tile-lights.mjs'
import {Lights,lightBytes,writeLights} from './view.mjs'
import {PointLight,Scene} from './nodes.mjs'
import {Vector3} from './math.mjs'

// A projected point inside a lamp's sphere must never land in a tile
// that excludes that lamp, even at a partially occupied edge tile.
export async function checkLightTiles(device){
 const lights=new Lights(),width=797,height=445,cols=Math.ceil(width/16),rows=Math.ceil(height/16)
 const camera=new PerspectiveCamera(66,width/height,.2,300)
 camera.setViewOffset(width,height,12,7,width,height)
 const points=[],p=new Vector3()
 for(let i=0;i<64;i++){
  const lamp=new PointLight(0xfffbde,2,i===63?0:1+i%6)
  lamp.position.set((i*97)%41-20,((i*311)%21)-10,-(1+i*.7))
  lamp.updateMatrixWorld(true)
  points.push(lamp);lights.pushLight(lamp)
 }
 const floats=new Float32Array(lightBytes/4)
 writeLights(floats,0,lights,camera,new Scene(),false,{width,height,tiled:true,depthBins:true})
 const buffer=device.createBuffer({size:lightBytes,usage:GPUBufferUsage.UNIFORM|GPUBufferUsage.COPY_DST})
 device.queue.writeBuffer(buffer,0,floats)
 const enc=device.createCommandEncoder()
 const filter=new LightTiles(device,true)
 filter.encode(enc,{lightPage:{buffer},lightOffset:0,width,height})
 const result=device.createBuffer({size:(cols+rows+256)*8,usage:GPUBufferUsage.COPY_DST|GPUBufferUsage.MAP_READ})
 enc.copyBufferToBuffer(filter.buffer,0,result,0,result.size)
 device.queue.submit([enc.finish()])
 await result.mapAsync(GPUMapMode.READ)
 const values=new Uint32Array(result.getMappedRange())
 const mask=(x,y,j)=>values[2*x+j]&values[2*(cols+y)+j]
 let checked=0,masked=0
 for(let y=0;y<rows;y++)for(let x=0;x<cols;x++){
  if(!(mask(x,y,1)&0x80000000))throw Error('Infinite lamp cut')
  if((mask(x,y,0)>>>0)!==0xffffffff)masked++
 }
 for(let i=0;i<63;i++)for(let j=0;j<320;j++){
  const lamp=points[i]
  p.set(Math.cos(3.2*j),Math.sin(.25*j),Math.cos(6.7*j)).normalize().multiplyScalar(lamp.distance*.99).add(lamp.position)
  if(p.z>-.2)continue
  const z=Math.min(255,Math.max(0,Math.floor(64+16*Math.log2(-p.z))))
  p.project(camera)
  if(Math.abs(p.x)>=1||Math.abs(p.y)>=1)continue
  const x=Math.floor((p.x+1)*width/32),y=Math.floor((p.y+1)*height/32)
  if(!(mask(x,y,i>>5)&(1<<(i%32))))throw Error('Illuminated sample culled '+[i,x,y])
  if(!(values[2*(cols+rows+z)+(i>>5)]&(1<<(i%32))))throw Error('Illuminated depth slice culled '+[i,z])
  checked++
 }
 for(let z=0;z<256;z++){
   if(!(values[(cols+rows+z)*2+1]&0x80000000))throw Error('Infinite lamp cut in depth')
 }
 if(values[2*(cols+rows+255)]!==0)throw Error('Finite lamps survived the far slice')
 result.unmap();result.destroy();buffer.destroy()
 try{await checkLightViews(device,filter)}finally{filter.dispose()}
 if(masked!==cols*rows)throw Error('No effective tile-light rejection')
 return checked
}

// Reuse a single mask buffer across views recorded before submission. Infinite
// lamps set every live bit. Empty views must overwrite all previous bits.
async function checkLightViews(device,filter){
 const limit=device.limits.maxTextureDimension2D
 const views=[[limit,limit,65,true],[9,17,0,false],[17,limit,33,false],
  [limit,17,31,true],[9,1,1,true],[limit,limit,0,true]]
 const align=device.limits.minUniformBufferOffsetAlignment,stride=Math.ceil(lightBytes/align)*align
 const data=new Float32Array(stride*views.length/4)
 const buffer=device.createBuffer({size:data.byteLength,usage:GPUBufferUsage.UNIFORM|GPUBufferUsage.COPY_DST})
 const lightPage={buffer},camera=new PerspectiveCamera(),world=new Scene()
 const lamp=new PointLight(0xffffff,1,0),lights=new Lights()
 const size=(2*Math.ceil(limit/16)+256)*8
 const read=device.createBuffer({size:views.length*size,usage:GPUBufferUsage.COPY_DST|GPUBufferUsage.MAP_READ})
 const enc=device.createCommandEncoder()
 for(const [i,[width,height,count,depthBins]] of views.entries()){
  lights.init()
  for(let n=0;n<count;n++)lights.pushLight(lamp)
  const view={width,height,depthBins,tiled:true,lightPage,lightOffset:i*stride}
  writeLights(data,view.lightOffset/4,lights,camera,world,false,view)
  filter.encode(enc,view)
  enc.copyBufferToBuffer(filter.buffer,0,read,i*size,size)
 }
 device.queue.writeBuffer(buffer,0,data)
 device.queue.submit([enc.finish()])
 try{
  await read.mapAsync(GPUMapMode.READ)
  const values=new Uint32Array(read.getMappedRange())
  for(const [i,[width,height,count,depthBins]] of views.entries()){
   const masks=Math.ceil(width/16)+Math.ceil(height/16)+(depthBins?256:0)
   const lo=2**Math.min(32,count)-1,hi=2**Math.min(32,Math.max(0,count-32))-1
   for(let j=0;j<masks;j++){
    const at=i*size/4+j*2
    if(values[at]!==lo||values[at+1]!==hi)throw Error('Incorrect light mask in view '+i+' at '+j)
   }
  }
 }finally{read.destroy();buffer.destroy()}
}

import {InstanceRegions,RegionPass} from './regions.mjs'
import {Box3} from './spatial.mjs'

export async function checkRegions(device){
 const atlas=new InstanceRegions([127,1,345,65536,77]),n=atlas.capacity
 const g=new BoxGeometry(1,2,1.5),obj=new InstancedMesh(g,new MeshBasicMaterial(),n)
 obj.gpuRegions=atlas
 g.computeBoundingBox()
 const cam=new PerspectiveCamera(65,1.73,.12,450),pv=new Matrix4(),clip=new Frustum(),box=new Box3()
 const m=new Matrix4(),color=new Color()
 for(let i=0;i<n;i++){
  obj.setMatrixAt(i,m.makeScale(.4+i%5,.5,.5).setPosition(i%137-68,2+i%13,(i*43)%157-96))
  obj.setColorAt(i,color.setRGB(i*.25,1,1))
 }
 let encoder
 const r={device,streams:new Streams(device,b=>b.destroy()),commands:()=>encoder,options:{gpuInstances:true},debugReadback:true}
 const pass=new RegionPass(r),list=[{object:obj}]
 const bytes=12*n
 const read=device.createBuffer({size:bytes+20+64*n,usage:GPUBufferUsage.MAP_READ|GPUBufferUsage.COPY_DST})
 let total=0
 for(let j=0;j<7;j++){
  cam.position.set(j*7,6,6)
  cam.rotation.y=(j-2.5)*.417
  cam.updateMatrixWorld(true)
  clip.setFromProjectionMatrix(pv.multiplyMatrices(cam.projectionMatrix,cam.matrixWorldInverse))
  atlas.set(3,j===1?29017:j===3?1:65536)
  if(j===2){
   obj.setMatrixAt(17,m.makeTranslation(0,0,-12))
   obj.instanceMatrix.addUpdateRange(17*16,16);obj.instanceMatrix.needsUpdate=true
  }
  if(j===5||j===6)atlas.ranges.forEach((v,i)=>atlas.set(i,j===5?0:v.size))
  const expected=[]
  for(const a of atlas.ranges){
   for(let i=a.start;i<a.start+a.count;i++){
    obj.getMatrixAt(i,m)
    if(clip.intersectsBox(box.copy(g.boundingBox).applyMatrix4(m)))expected.push(i)
   }
  }
  encoder=device.createCommandEncoder()
  const batch=pass.select(list,cam).get(obj)
  if(pass.select(list,cam))throw Error('Repeated camera reused a live GPU slice')
  encoder.copyBufferToBuffer(batch.args,0,read,0,20)
  encoder.copyBufferToBuffer(batch.tint,0,read,20,bytes)
  encoder.copyBufferToBuffer(batch.output,0,read,20+bytes,64*n)
  device.queue.submit([encoder.finish()])
  await read.mapAsync(GPUMapMode.READ)
  const data=read.getMappedRange(),args=new Uint32Array(data,0,5),colors=new Float32Array(data,20,n*3),poses=new Float32Array(data,20+bytes)
  if(args[0]!==36||args[1]<expected.length||args[1]>expected.length+100||!expected.length&&args[1]!==0)throw Error('Region count '+[j,args[1],expected.length])
  let k=0
  for(let i=0;i<args[1];i++){
   const id=colors[3*i]*4
   if(i&&colors[3*i]<=colors[3*i-3])throw Error('Unstable region order')
   if(!atlas.ranges.some(row=>id>=row.start&&id<row.start+row.count))throw Error('Hidden region leaked')
   for(let c=0;c<16;c++)if(poses[i*16+c]!==obj.instanceMatrix.array[id*16+c])throw Error('Region transform mismatch')
   if(expected[k]===id)k++
  }
  if(k!==expected.length)throw Error('Visible part missing at '+[j,k,expected[k]])
  total+=k
  read.unmap();r.streams.sequence++
 }
 read.destroy();pass.dispose()
 return total
}
