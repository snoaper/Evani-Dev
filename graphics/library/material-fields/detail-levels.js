import * as T from 'three'
import {MeshoptSimplifier} from 'meshoptimizer/simplifier'

// Fewer triangles where nobody can tell. A heavy mesh gets a ladder of
// shorter triangle lists over its own vertices, each within a known distance
// of the full surface. Every pass then draws the coarsest rung whose error
// stays well below one of its own pixels, or texels in the sun's map. Paint,
// wear, UVs, animation and damage read the same vertices as before, and
// everything outside a draw keeps seeing the full model.
const steps=[.0011,.0022,.0044,.0088,.0176,.035,.07,.14]
const plain=new Set(['position','normal','uv','uv1','uv2','color','tangent'])
// Vehicle assemblies carry extra channels for wear, tracks and the gun.
// Their moving parts never share a corner with the hull.
const vehicle=new Set([...plain,'trim','surface','running','articulated','finishId'])
const known=(g,names)=>Object.keys(g.attributes).every(k=>names.has(k))

function triangles(g){return (g.index?g.index.count:g.attributes.position?.count||0)/3}

// Loose parts of a mesh, as the vertex list sees them. A rod that folds
// flat within the error of a rung would vanish while still a pixel wide.
// Such a part keeps the triangles of the rung before.
function parts(index,remap,n){
 const root=new Uint32Array(n)
 for(let i=0;i<n;i++)root[i]=i
 const find=i=>{while(root[i]!==i)i=root[i]=root[root[i]];return i}
 for(let i=0;i<index.length;i+=3){
   const a=find(remap[index[i]]),b=find(remap[index[i+1]]);if(a!==b)root[a]=b
   const c=find(remap[index[i+2]]),d=find(remap[index[i]]);if(c!==d)root[c]=d
 }
 const ids=new Uint32Array(n),names=new Map()
 for(let i=0;i<n;i++){
   const r=find(remap[i])
   if(!names.has(r))names.set(r,names.size)
   ids[i]=names.get(r)
 }
 return {ids,count:names.size}
}
function areas(index,p,ids,count){
 const out=new Float64Array(count)
 for(let i=0;i<index.length;i+=3){
   const a=3*index[i],b=3*index[i+1],c=3*index[i+2]
   const x=p[b]-p[a],y=p[b+1]-p[a+1],z=p[b+2]-p[a+2],u=p[c]-p[a],v=p[c+1]-p[a+1],w=p[c+2]-p[a+2]
   out[ids[index[i]]]+=Math.hypot(y*w-z*v,z*u-x*w,x*v-y*u)
 }
 return out
}

export function ladder(g){
 const at=g.attributes.position,n=at.count,simplify=MeshoptSimplifier
 const p=new Float32Array(3*n)
 for(let i=0;i<n;i++){p[3*i]=at.getX(i);p[3*i+1]=at.getY(i);p[3*i+2]=at.getZ(i)}
 const full=g.index?Uint32Array.from(g.index.array):Uint32Array.from({length:n},(_,i)=>i)
 if(!g.boundingSphere)g.computeBoundingSphere()
 const radius=g.boundingSphere.radius
 // Colour boundaries and hard folds count as errors too, so a flat plate
 // keeps the vertices that carry its paint.
 const {normal,color}=g.attributes,wide=(normal?3:0)+(color?3:0),extra=new Float32Array(n*wide)
 for(let i=0,k=0;i<n;i++){
   if(normal){extra[k++]=normal.getX(i);extra[k++]=normal.getY(i);extra[k++]=normal.getZ(i)}
   if(color){extra[k++]=color.getX(i);extra[k++]=color.getY(i);extra[k++]=color.getZ(i)}
 }
 const weights=[...(normal?[.0035,.0035,.0035]:[]),...(color?[.012,.012,.012]:[])]
 const flags=['ErrorAbsolute','Prune'];if(known(g,vehicle))flags.push('Permissive')
 const {ids,count}=parts(full,simplify.generatePositionRemap(p,3),n)
 const area=areas(full,p,ids,count),total=area.reduce((a,b)=>a+b,0)
 const low=new Float32Array(3*count).fill(Infinity),high=new Float32Array(3*count).fill(-Infinity)
 for(const i of full)for(let k=0;k<3;k++){const c=3*ids[i]+k,v=p[3*i+k];if(v<low[c])low[c]=v;if(v>high[c])high[c]=v}
 const size=Float32Array.from({length:count},(_,c)=>Math.hypot(high[3*c]-low[3*c],high[3*c+1]-low[3*c+1],high[3*c+2]-low[3*c+2]))
 const rungs=[],kept=[]
 let last=full,length=0
 for(const step of steps){
   const error=step*radius
   const [cut]=wide?simplify.simplifyWithAttributes(last,p,3,extra,wide,weights,null,0,error,flags):simplify.simplify(last,p,3,0,error,flags)
   const now=areas(cut,p,ids,count),hold=new Uint8Array(count)
   let lost=0,held=0
   for(let c=0;c<count;c++)if(now[c]<.8*area[c]){
     if(size[c]>2.2*error){hold[c]=1;held++}else lost+=area[c]-now[c]
   }
   // Specks that are the whole of a thing, such as leaves or bags, add up.
   if(lost>.07*total)break
   let next=cut
   if(held){
     const list=[]
     for(let i=0;i<cut.length;i+=3)if(!hold[ids[cut[i]]])list.push(cut[i],cut[i+1],cut[i+2])
     for(let i=0;i<last.length;i+=3)if(hold[ids[last[i]]])list.push(last[i],last[i+1],last[i+2])
     next=Uint32Array.from(list)
   }
   if(!next.length)break
   if(next.length<.82*(rungs.length?rungs[rungs.length-1].count:full.length)){
     rungs.push({start:length,count:next.length,error});kept.push(next);length+=next.length
   }else if(rungs.length)rungs[rungs.length-1].error=error*0+rungs[rungs.length-1].error
   last=next
 }
 if(!rungs.length)return null
 const index=new (n>65535?Uint32Array:Uint16Array)(length)
 let to=0;for(const k of kept){index.set(k,to);to+=k.length}
 const short=/** @type {any} */(new T.BufferGeometry())
 short.name=g.name;short.attributes=g.attributes
 short.boundingSphere=g.boundingSphere;short.boundingBox=g.boundingBox
 short.setIndex(new T.BufferAttribute(index,1))
 return {rungs,short,source:g.index,version:g.index?.version,center:g.boundingSphere.center.clone(),radius}
}

// Where the copies of an instanced mesh stand, in runs of 24, and how large
// the largest is. Only rebuilt when its matrices change.
function spread(o,made){
 const m=o.instanceMatrix.array,n=o.count,c=made.center,r=made.radius,boxes=[]
 let scale=0
 for(let i=0;i<n;i+=24){
   let x=Infinity,y=x,z=x,X=-x,Y=X,Z=X
   for(let j=i,k=i*16;j<Math.min(n,i+24);j++,k+=16){
     const s=Math.max(m[k]**2+m[k+1]**2+m[k+2]**2,m[k+4]**2+m[k+5]**2+m[k+6]**2,m[k+8]**2+m[k+9]**2+m[k+10]**2),R=r*Math.sqrt(s)
     const a=m[k]*c.x+m[k+4]*c.y+m[k+8]*c.z+m[k+12],b=m[k+1]*c.x+m[k+5]*c.y+m[k+9]*c.z+m[k+13],d=m[k+2]*c.x+m[k+6]*c.y+m[k+10]*c.z+m[k+14]
     if(s>scale)scale=s
     if(a-R<x)x=a-R;if(b-R<y)y=b-R;if(d-R<z)z=d-R;if(a+R>X)X=a+R;if(b+R>Y)Y=b+R;if(d+R>Z)Z=d+R
   }
   boxes.push(x,y,z,X,Y,Z)
 }
 return {version:o.instanceMatrix.version,count:n,scale:Math.sqrt(scale),boxes:Float32Array.from(boxes),busy:0}
}
const eye=new T.Vector3(),local=new T.Matrix4()
function nearest(o,made){
 let s=o.spread
 if(!s||s.version!==o.instanceMatrix.version||s.count<o.count){
   // A pool that moves on every frame is not worth measuring.
   if(s&&++s.busy>90)return 0
   const busy=s?.busy||0
   s=o.spread=spread(o,made);s.busy=busy
 }
 const b=s.boxes,e=o.matrixWorld.elements
 const p=(e[0]===1&&e[5]===1&&e[10]===1&&!e[12]&&!e[13]&&!e[14])?eye:near.copy(eye).applyMatrix4(local.copy(o.matrixWorld).invert())
 let best=Infinity
 for(let i=0;i<b.length;i+=6){
   const x=Math.max(b[i]-p.x,0,p.x-b[i+3]),y=Math.max(b[i+1]-p.y,0,p.y-b[i+4]),z=Math.max(b[i+2]-p.z,0,p.z-b[i+5]),d=x*x+y*y+z*z
   if(d<best)best=d
 }
 return Math.sqrt(best)/Math.max(s.scale,1e-6)
}
const near=new T.Vector3(),viewport=new T.Vector4()

// Every draw of every pass goes through renderBufferDirect. Choose there,
// for the camera at hand. Nothing in the scene is touched.
export function detailLevels(renderer){
 const direct=renderer.renderBufferDirect,frame=renderer.info.render
 const state={on:true,slack:.4,drawn:0}
 let camera=null,stamp=-1,flat=0,focal=0
 function tune(c){
   camera=c;stamp=frame.frame
   const p=c.projectionMatrix.elements,h=renderer.getCurrentViewport(viewport).w
   // One pixel, or one texel of the sun, at a distance of one metre.
   if(c.isOrthographicCamera){flat=1.5/(p[5]*Math.max(1,c.texels||h));focal=0}
   else{flat=0;focal=(c.slack||state.slack)/(Math.abs(p[5])*.5*h);eye.setFromMatrixPosition(c.matrixWorld)}
 }
 function choose(o,made){
   const e=o.matrixWorld.elements
   let error
   if(flat){
     if(o.isInstancedMesh&&!o.spread)nearest(o,made)
     const s=Math.sqrt(Math.max(e[0]**2+e[1]**2+e[2]**2,e[4]**2+e[5]**2+e[6]**2,e[8]**2+e[9]**2+e[10]**2))*(o.isInstancedMesh?o.spread.scale:1)
     error=flat/Math.max(s,1e-6)
   }else if(o.isInstancedMesh)error=nearest(o,made)*focal
   else{
     const c=made.center,s=Math.sqrt(Math.max(e[0]**2+e[1]**2+e[2]**2,e[4]**2+e[5]**2+e[6]**2,e[8]**2+e[9]**2+e[10]**2))
     const x=e[0]*c.x+e[4]*c.y+e[8]*c.z+e[12]-eye.x,y=e[1]*c.x+e[5]*c.y+e[9]*c.z+e[13]-eye.y,z=e[2]*c.x+e[6]*c.y+e[10]*c.z+e[14]-eye.z
     error=(Math.sqrt(x*x+y*y+z*z)/Math.max(s,1e-6)-made.radius)*focal
   }
   const rungs=made.rungs
   let i=rungs.length-1
   while(i>=0&&rungs[i].error>error)i--
   return i<0?null:rungs[i]
 }
 renderer.renderBufferDirect=function(c,scene,geometry,material,o,group){
   const made=geometry.ladder
   if(made&&state.on&&group===null&&geometry.drawRange.count===Infinity&&geometry.index===made.source&&made.source?.version===made.version&&o.isMesh&&!material.wireframe){
     if(c!==camera||frame.frame!==stamp)tune(c)
     const rung=choose(o,made)
     if(rung){geometry=made.short;geometry.drawRange.start=rung.start;geometry.drawRange.count=rung.count}
   }
   direct.call(renderer,c,scene,geometry,material,o,group)
 }
 return state
}

// Build the ladders of everything heavy that the scene holds, a few
// milliseconds at a time, while the graphics driver compiles.
export async function prepareLevels(root,extra=[]){
 await MeshoptSimplifier.ready
 const load=new Map()
 const add=o=>{
   const g=o.geometry,m=o.material
   if(!o.isMesh||o.isSkinnedMesh||o.isBatchedMesh||!g||g.ladder!==undefined||g.isInstancedBufferGeometry||Array.isArray(m)||!g.attributes.position||Object.keys(g.morphAttributes).length)return
   // Cut-out cards and see-through sheets are single layers, nothing to spare.
   if(!m||m.alphaTest>0||m.alphaHash||m.transparent||m.isShaderMaterial)return
   const n=triangles(g)
   if(n<60)return
   load.set(g,(load.get(g)||0)+n*(o.isInstancedMesh?Math.max(1,o.count):1))
 }
 root.traverse(add);for(const o of extra)o.traverse(add)
 let mark=performance.now(),built=0
 for(const [g,weight] of [...load].sort((a,b)=>b[1]-a[1])){
   if(weight<3500)break
   g.ladder=ladder(g);built++
   if(performance.now()-mark>9){await new Promise(r=>setTimeout(r,0));mark=performance.now()}
 }
 return built
}
