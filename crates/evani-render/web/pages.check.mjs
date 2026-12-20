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
