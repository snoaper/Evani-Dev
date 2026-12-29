import * as T from 'three'
import {mergeGeometries} from 'three/examples/jsm/utils/BufferGeometryUtils.js'

// What burns under the flames: logs that have turned to charcoal, split into
// blocks along and across the grain with the fire still alive in the cracks,
// on a bed of coals and ash. One geometry, one instance per fire.
const noise=`
 float woodHash(vec2 p){vec3 q=fract(vec3(p.xyx)*.1031);q+=dot(q,q.yzx+33.33);return fract((q.x+q.y)*q.z);}
 float woodNoise(vec2 p){
   vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);
   return mix(mix(woodHash(i),woodHash(i+vec2(1.,0.)),f.x),mix(woodHash(i+vec2(0.,1.)),woodHash(i+vec2(1.)),f.x),f.y);
 }
 // Distance to the nearest border between two blocks of charcoal.
 float woodCrack(vec2 p){
   vec2 i=floor(p),f=fract(p);float a=9.,b=9.;
   for(int y=-1;y<2;y++)for(int x=-1;x<2;x++){
     vec2 o=vec2(float(x),float(y));
     vec2 r=o+.12+.76*vec2(woodHash(i+o),woodHash(i+o+17.3))-f;
     float d=dot(r,r);
     if(d<a){b=a;a=d;}else if(d<b)b=d;
   }
   return sqrt(b)-sqrt(a);
 }`
function pile(){
 let seed=9127
 const rnd=()=>((seed=Math.imul(seed,1664525)+1013904223>>>0)/4294967296),parts=[]
 const m=new T.Matrix4(),q=new T.Quaternion(),e=new T.Euler(),v=new T.Vector3(),one=new T.Vector3(1,1,1)
 const finish=(g,at,spin,burnt)=>{
   m.compose(at,q.setFromEuler(spin),one);g.applyMatrix4(m);g.computeVertexNormals()
   const p=g.attributes.position,heat=new Float32Array(p.count)
   for(let i=0;i<p.count;i++)heat[i]=burnt(v.fromBufferAttribute(p,i))
   g.setAttribute('burnt',new T.BufferAttribute(heat,1));parts.push(g)
 }
 const near=p=>Math.max(0,Math.min(1,1.25-1.55*Math.hypot(p.x,p.z)))
 for(let i=0;i<8;i++){
   const len=.74+.42*rnd(),r=.045+.04*rnd(),g=new T.CylinderGeometry(r*(.7+.2*rnd()),r,len,11,12),p=g.attributes.position,uv=g.attributes.uv
   const bow=.05*(rnd()-.5),knot=rnd()*6
   for(let k=0;k<p.count;k++){
     const x=p.getX(k),y=p.getY(k),z=p.getZ(k),a=Math.atan2(z,x)
     // Burnt wood is never round: it shrinks between the splits.
     const w=1+.12*Math.sin(a*3+knot+y*7)+.08*Math.sin(a*7-y*23+knot)
     p.setXYZ(k,x*w+bow*Math.cos(y*3),y,z*w)
     uv.setXY(k,a*r+i*3.7,y+i*1.9)
   }
   const way=i*.785+.5*rnd(),tilt=1.18+.24*rnd(),out=.36+.1*rnd()
   finish(g,v.set(Math.sin(way)*out,.09+.05*rnd()+(i%3)*.045,Math.cos(way)*out).clone(),e.set(tilt,way,0,'YXZ').clone(),near)
 }
 for(let i=0;i<46;i++){
   const r=.018+.045*rnd()**1.6,g=new T.IcosahedronGeometry(r,1),p=g.attributes.position,uv=g.attributes.uv
   for(let k=0;k<p.count;k++){
     const x=p.getX(k),y=p.getY(k),z=p.getZ(k),w=1+.3*Math.sin(x*190+i)*Math.sin(z*170-i)
     p.setXYZ(k,x*w*1.25,y*w*.72,z*w)
     uv.setXY(k,x*1.4+i*.61,z*1.4+y+i*.37)
   }
   const a=rnd()*6.283,d=.5*Math.sqrt(rnd())
   finish(g.toNonIndexed(),v.set(Math.cos(a)*d,.018+.055*(1-d*1.7),Math.sin(a)*d).clone(),e.set(rnd()*3,rnd()*6,0).clone(),p=>.35+near(p))
 }
 const flat=parts.map(g=>g.index?g.toNonIndexed():g)
 const merged=mergeGeometries(flat)
 for(const g of parts)g.dispose()
 return merged
}
/** Logs and coals for a list of fires. Returns a clock for the glow. */
export function burntWood(root,fires){
 if(!fires.length)return null
 const age={value:0},mat=new T.MeshStandardMaterial({color:0xffffff,roughness:.94,metalness:0})
 mat.customProgramCacheKey=()=>'burnt-wood-1'
 mat.onBeforeCompile=shader=>{
   shader.uniforms.woodAge=age
   shader.vertexShader='attribute float burnt;varying float vBurnt,vUp;varying vec2 vGrain;\n'+shader.vertexShader.replace('#include <begin_vertex>','#include <begin_vertex>\n vBurnt=burnt;vGrain=uv;vUp=normal.y;')
   shader.fragmentShader='uniform float woodAge;varying float vBurnt,vUp;varying vec2 vGrain;\n'+noise+'\n'+shader.fragmentShader
     .replace('#include <color_fragment>',`#include <color_fragment>
       vec2 grain=vGrain*vec2(27.,15.);
       grain+=.35*vec2(woodNoise(grain*.7),woodNoise(grain*.7+9.));
       float gap=woodCrack(grain),speck=woodNoise(vGrain*170.),patchy=woodNoise(vGrain*9.+4.);
       float open=1.-smoothstep(.02,.17,gap);
       float charred=smoothstep(.06,.42,vBurnt+.3*(patchy-.5));
       // White ash lies on what has burnt through, on the side facing up.
       float ash=smoothstep(.42,.86,.55*patchy+.35*speck+.3*vUp)*smoothstep(.35,.95,vBurnt)*(1.-open);
       vec3 coal=mix(vec3(.013,.012,.011),vec3(.042,.039,.037),speck);
       diffuseColor.rgb=mix(mix(vec3(.105,.068,.041)*(.6+.8*speck),coal,charred),vec3(.36,.34,.32)*(.7+.5*speck),ash);
       diffuseColor.rgb*=1.-.75*open;`)
     .replace('#include <roughnessmap_fragment>','#include <roughnessmap_fragment>\n roughnessFactor=mix(.96,.62,charred*(1.-ash)*(.4+.6*speck));')
     .replace('#include <normal_fragment_maps>',`#include <normal_fragment_maps>
       {
         float h=.0032*smoothstep(0.,.26,gap)+.0007*speck;
         vec3 dx=dFdx(-vViewPosition),dy=dFdy(-vViewPosition),r1=cross(dy,normal),r2=cross(normal,dx);
         float det=dot(dx,r1);
         normal=normalize(abs(det)*normal-sign(det)*(dFdx(h)*r1+dFdy(h)*r2));
       }`)
     .replace('#include <emissivemap_fragment>',`#include <emissivemap_fragment>
       {
         // Draughts wander through the pile and wake one part after another.
         float draught=woodNoise(vGrain*6.+vec2(woodAge*.31,-woodAge*.23)),flick=woodNoise(vec2(woodAge*2.7,vGrain.x*3.));
         float live=smoothstep(.3,1.,vBurnt)*smoothstep(.22,.8,draught*.8+.32*flick);
         totalEmissiveRadiance+=vec3(1.,.17,.012)*open*live*46.+vec3(1.,.11,.006)*live*live*(1.-ash)*(3.+9.*speck)*smoothstep(.5,1.2,vBurnt);
       }`)
 }
 const mesh=new T.InstancedMesh(pile(),mat,fires.length),o=new T.Object3D()
 fires.forEach((f,i)=>{o.position.set(f.x,f.y,f.z);o.rotation.y=f.phase*6.283;o.scale.setScalar(f.size);o.updateMatrix();mesh.setMatrixAt(i,o.matrix)})
 mesh.name='Burning logs';mesh.castShadow=mesh.receiveShadow=true
 mesh.computeBoundingSphere();root.add(mesh)
 return t=>{age.value=t%512}
}
