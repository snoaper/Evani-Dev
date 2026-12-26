// Collapse adjacent opaque meshes *after* visibility and sorting. The
// application's objects stay live and in order. Never cross a callback,
// group, winding, receive-shadow or binding boundary.
import {Object3D} from './nodes.mjs'
import {Material,Texture,MeshStandardMaterial} from './surfaces.mjs'
import {Matrix3,Matrix4} from './math.mjs'
import {stockSurface} from './shading.mjs'
import {drawRange} from './streams.mjs'

const before=Object3D.prototype.onBeforeRender,after=Object3D.prototype.onAfterRender
const prepare=Material.prototype.onBeforeRender,compile=Material.prototype.onBeforeCompile
const multiply=Matrix4.prototype.multiplyMatrices,normal=Matrix3.prototype.getNormalMatrix
const transform=Texture.prototype.updateMatrix
const channels=['map','alphaMap','normalMap','metalnessMap','roughnessMap','aoMap','emissiveMap']
export const batchMinimum=8
const maximum=16384

// Bundles are already an explicit submission policy. A caller can opt
// into both. Mixed frames drain the previous bundles before a direct run.
export function autoBatch(options){return options.autoBatch??!options.bundles}
function eligible(o){
 return o.isMesh&&!o.isInstancedMesh&&!o.isBatchedMesh&&!o.isSkinnedMesh&&!o.morphTargetInfluences&&
  !o.instanceColor&&!o.gpuRegions&&!o.gpuInstances&&o.onBeforeRender===before&&o.onAfterRender===after&&
  o.modelViewMatrix.multiplyMatrices===multiply&&o.normalMatrix.getNormalMatrix===normal
}
export function batchable(g,m,world){
 if(!g.attributes.position||g.isInstancedBufferGeometry||g.index?.onUploadCallback||
    m.transparent||m.transmission>0||!m.colorWrite||m.isShaderMaterial||
    !(m.isMeshBasicMaterial||m.isMeshStandardMaterial||m.isMeshLambertMaterial)||
    m.onBeforeRender!==prepare||m.onBeforeCompile!==compile||world.environment?.onUpdate||!stockSurface(m))return false
 if(m.defines)for(const key in m.defines)if(key!=='STANDARD'&&key!=='PHYSICAL')return false
 for(const name in g.attributes){
  const a=g.attributes[name],data=a.data??a
  if(data.isInstancedInterleavedBuffer||data.isInstancedBufferAttribute||data.onUploadCallback)return false
 }
 for(const name of channels){
  const t=m[name]
  if(t&&(t.onUpdate||t.externalGPU||t.matrixAutoUpdate&&t.updateMatrix!==transform))return false
 }
 return true
}

// A standard material's tint, emission, roughness and metalness can
// travel as flat attributes. All other state affecting the draw stays
// common, including texture identity and normal-map scale.
export function palette(m){
 return m.constructor===MeshStandardMaterial&&!m.isMeshPhysicalMaterial&&!m.isShaderMaterial&&
  !m.ior&&!m.specularColor&&!m.clearcoat&&!m.polygonOffset&&!m.transmission&&!!m.color&&!!m.emissive
}
export function compatible(a,b){
 if(!palette(b)||b.onBeforeRender!==prepare||b.onBeforeCompile!==compile||b.transparent||!b.colorWrite||
    a.map!==b.map||a.side!==b.side||a.vertexColors!==b.vertexColors||a.flatShading!==b.flatShading||
    a.depthFunc!==b.depthFunc||a.depthTest!==b.depthTest||a.depthWrite!==b.depthWrite||
    a.fog!==b.fog||a.toneMapped!==b.toneMapped||a.blending!==b.blending||
    a.normalMap!==b.normalMap||a.roughnessMap!==b.roughnessMap||a.metalnessMap!==b.metalnessMap||
    a.aoMap!==b.aoMap||a.emissiveMap!==b.emissiveMap||a.alphaMap!==b.alphaMap||
    a.alphaTest!==b.alphaTest||a.opacity!==b.opacity||a.envMapIntensity!==b.envMapIntensity||
    a.aoMapIntensity!==b.aoMapIntensity||a.normalMap&&(a.normalScale.x!==b.normalScale.x||a.normalScale.y!==b.normalScale.y))return false
 if(b.defines)for(const key in b.defines)if(key!=='STANDARD'&&key!=='PHYSICAL')return false
 return true
}

export function batchEnd(rows,start,mask,world,inverted,shapes){
 const last=start+batchMinimum-1
 if(last>=rows.length)return start
 const first=rows[start],g=first.geometry,m=first.material,o=first.object
 if(first.group||!eligible(o)||g!==o.geometry||!batchable(g,m,world)||!drawRange(g,o,null))return start
 const paint=rows[last].material!==m
 if(paint&&!palette(m))return start
 const flip=inverted(o.matrixWorld),end=Math.min(start+maximum,rows.length)
 let j=start+1
 for(;j<end;j++){
  const row=rows[j],item=row.object
  if(row.group||row.material!==m&&(!paint||!compatible(m,row.material))||
     !(mask&item.layers.mask)||!eligible(item)||
     item.receiveShadow!==o.receiveShadow||inverted(item.matrixWorld)!==flip)break
  const shape=row.geometry
  if(item.geometry!==shape)break
  if(shape!==g&&!shapes.has(shape)){
   if(paint||m.vertexColors&&!!shape.attributes.color!==!!g.attributes.color||!batchable(shape,m,world))break
   const range=drawRange(shape,item,null)
   if(!range)break
   shapes.set(shape,{range})
  }
 }
 return j>last?j:start
}

// Only for the first arena allocation. Long runs store a packed object
// stream instead of one aligned uniform block per mesh. Stop looking
// after 16 candidates on irregular scenes. A subsequent hook can still
// split a run, in which case the arena grows as for any other spill.
export function estimatePacked(arena,draws,rows,mask,world,inverted,shapes){
 let bytes=0
 for(let i=0,tries=0;i<rows.length&&tries<16;tries++){
  const end=batchEnd(rows,i,mask,world,inverted,shapes)
  shapes.clear()
  if(end===i){i++;continue}
  const count=end-i
  const painted=rows[i].material!==rows[i+batchMinimum-1].material
  bytes+=count*(painted?132:100)
  // Two regular draw estimates cover the shared header and alignment.
  draws-=count-2
  i=end
 }
 arena.estimate(draws,bytes)
}

// Different geometries can still use the same material constants, object
// stream and bindings. Preserve the sorted sequence, issuing one physical
// draw per contiguous geometry range, even when the sequence is A-B-A.
export function drawShapes(r,v,rows,first,end,prog,primary,range,pipeline,page,offset,flip){
 const {shapes,pass}=v,stats=r.info.render,m=rows[first].material
 const bytes=(end-first)*primary.objectStride
 shapes.set(rows[first].geometry,{range,layout:primary,pipeline})
 let lastSlot=-1
 for(let i=first;i<end;){
  const g=rows[i].geometry,item=shapes.get(g)
  let j=i+1
  while(j<end&&rows[j].geometry===g)j++
  if(!item.layout){
   const o=rows[i].object
   item.layout=r.streams.describe(prog,o,g)
   item.pipeline=r.programs.pipeline(prog,m,o,item.layout,v.destination,flip)
  }
  if(item.pipeline!==v.bound){
   pass.setPipeline(item.pipeline.pipeline);v.bound=item.pipeline
  }
  r.streams.bind(pass,item.layout,g,v.streams,null)
  const slot=item.layout.slots.length
  if(slot!==lastSlot){
   pass.setVertexBuffer(slot,page.buffer,offset,bytes)
   v.streams[slot]=null;lastSlot=slot
  }
  const {count,start}=item.range
  if(g.index)pass.drawIndexed(count,j-i,start,0,i-first)
  else pass.draw(count,j-i,start,i-first)
  stats.calls++;stats.triangles+=(j-i)*count/3;stats.batchedDraws+=j-i-1
  i=j
 }
}

// Packing at the final view keeps camera cuts, parent edits, shear,
// singular transforms and the observable public matrices equivalent to
// drawing each Mesh separately. A whole run uses one arena allocation.
export function packObjects(buf,w,rows,start,end,eye,stride){
 const view=eye.matrixWorldInverse
 for(let i=start;i<end;i++){
  const o=rows[i].object,mv=o.modelViewMatrix
  mv.multiplyMatrices(view,o.matrixWorld)
  o.normalMatrix.getNormalMatrix(mv)
  const a=mv.elements
  for(let k=0;k<16;k++)buf[w++]=a[k]
  if(stride>64){
   const b=o.normalMatrix.elements
   for(let k=0;k<9;k++)buf[w++]=b[k]
  }
  if(stride>100){
   const m=rows[i].material,c=m.color,e=m.emissive,s=m.emissiveIntensity??0
   buf[w++]=c.r;buf[w++]=c.g;buf[w++]=c.b;buf[w++]=m.roughness??0
   buf[w++]=e.r*s;buf[w++]=e.g*s;buf[w++]=e.b*s;buf[w++]=m.metalness??0
  }
 }
}
