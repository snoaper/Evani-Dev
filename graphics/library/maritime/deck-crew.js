// Draws every man on deck. One posed figure in four levels of detail, one
// stream of stations for the whole formation, and a few numbers per ship. The
// limbs move in the vertex shader, so a crew costs the CPU one short loop.
import {CREW_BINS,CREW_LIMIT,CREW_STRIDE,OUTFITS,hats,hatTable,kitTable} from './rig-crew.js'
const {cos,sin,PI,hypot,min,max,abs,exp}=Math

export const Part=Object.freeze({trunk:0,head:1,hat:2,armL:3,armR:4,legL:5,legR:6,bootL:7,bootR:8,skirt:9,prop:10})
export const Region=Object.freeze({coat:0,legs:1,skin:2,hat:3,band:4,vest:5,boot:6,glove:7,cowl:8,prop:9,hair:10})
const R=Region
// Bodies are lofted along bones. Offsets are across the bone, t runs along
// it, and the vertex shader puts the bones where the duty needs them.
const trunkRings=[
  [0,.128,.102,0,-.004,R.legs],[.3,.17,.12,0,-.006,R.legs],[.62,.166,.116,0,-.004,R.legs],[.84,.156,.109,0,0,R.coat],
  [1.02,.153,.106,0,0,R.vest],[1.3,.168,.117,0,.004,R.vest],[1.58,.186,.127,0,.004,R.vest],[1.78,.192,.122,0,0,R.vest],
  [1.9,.183,.108,0,-.004,R.coat],[1.985,.142,.09,0,-.008,R.coat],[2.05,.082,.074,0,-.004,R.cowl],[2.12,.063,.064,0,.004,R.cowl],[2.32,.057,.06,0,.012,R.cowl]]
const armRings=[
  [-.14,.026,.028,0,0,R.coat],[-.05,.056,.06,0,0,R.coat],[.08,.064,.066,0,0,R.coat],[.35,.056,.058,0,0,R.coat],[.7,.05,.052,0,0,R.coat],
  [1,.049,.05,0,0,R.coat],[1.35,.047,.048,0,0,R.coat],[1.72,.039,.04,0,0,R.coat],[1.9,.039,.04,0,0,R.coat],
  [1.94,.027,.032,0,0,R.glove],[2.1,.026,.041,0,.004,R.glove],[2.26,.023,.045,0,.006,R.glove],[2.44,.019,.039,0,.004,R.glove],[2.6,.009,.018,0,.002,R.glove]]
const legRings=[
  [-.1,.07,.078,0,0,R.legs],[0,.093,.1,0,-.004,R.legs],[.32,.084,.09,0,0,R.legs],[.7,.067,.072,0,.002,R.legs],
  [1,.061,.066,0,.004,R.legs],[1.22,.06,.066,0,-.006,R.legs],[1.55,.053,.057,0,-.004,R.legs],[1.82,.056,.06,0,0,R.legs],[1.99,.06,.066,0,.004,R.legs]]
// Height, half breadth, reach to the face and to the back of the skull.
const headRings=[[-.128,.047,.05,.05],[-.114,.05,.08,.046],[-.09,.057,.09,.052],[-.06,.064,.093,.066],[-.03,.07,.095,.083],[-.004,.074,.092,.093],
  [.022,.076,.095,.098],[.05,.076,.095,.099],[.08,.069,.084,.089],[.104,.05,.058,.063],[.12,.004,.005,.005]]
const bootRings=[[-.082,.018,.028,.05],[-.06,.036,.004,.108],[.005,.042,0,.112],[.07,.046,0,.078],[.14,.048,0,.056],[.19,.04,0,.044],[.212,.02,.006,.026]]

function loft(out,part,rings,n,length,{start=0,cap=false}={}){
  const base=out.v.length/8
  for(const [i,[t,u,w,ou,ov]] of rings.entries()){
    const a=rings[max(0,i-1)],b=rings[min(rings.length-1,i+1)]
    const span=max(.004,length(b[0])-length(a[0])),slope=-((b[1]+b[2])-(a[1]+a[2]))*.5/span
    for(let k=0;k<n;k++){
      const q=start+2*PI*k/n,c=cos(q),s=sin(q),m=hypot(c/u,s/w,0)
      const nx=c/u/m,ny=s/w/m,l=hypot(nx,ny,slope)
      out.v.push(ou+u*c,ov+w*s,t,part+rings[i][5]*16,nx/l,ny/l,slope/l,0)
    }
  }
  stitch(out,base,rings.length,n)
  if(cap)for(const [ring,flip] of [[0,1],[rings.length-1,0]]){
    const at=base+ring*n
    for(let k=2;k<n;k++)out.i.push(at,at+(flip?k:k-1),at+(flip?k-1:k))
  }
}
// The first corner of both triangles lies on the lower ring, so a flat
// colour changes exactly at a cuff, a hem or a hat band.
function stitch(out,base,rows,n){
  for(let i=0;i<rows-1;i++)for(let k=0;k<n;k++){
    const a=base+i*n+k,b=base+i*n+(k+1)%n
    out.i.push(a,b,b+n,a,b+n,a+n)
  }
}
const along=(first,second)=>t=>t<1?t*first:first+(t-1)*second
const pick=(rings,which)=>which?which.map(i=>rings.at(i)):rings

function headLoft(out,n,which,sculpt){
  const rings=pick(headRings,which),base=out.v.length/8,points=[]
  for(const [h,side,face,back] of rings)for(let k=0;k<n;k++){
    const q=2*PI*k/n,c=cos(q),s=sin(q)
    let r=1
    if(sculpt){
      const front=exp(-((min(q,2*PI-q)/.2)**2))
      r+=front*.25*exp(-(((h+.022)/.02)**2))+front*.1*exp(-(((h-.008)/.02)**2))
      r-=.07*exp(-(((min(q,2*PI-q)-.42)/.18)**2))*exp(-(((h-.016)/.014)**2))
      r+=.16*exp(-(((min(q,2*PI-q)-1.62)/.13)**2))*exp(-(((h+.006)/.026)**2))
    }
    points.push([c*(c>0?face:back)*r,s*side*r,h,q,h])
  }
  const rows=rings.length
  for(let i=0;i<rows;i++)for(let k=0;k<n;k++){
    const p=points[i*n+k],l=points[i*n+(k+n-1)%n],r=points[i*n+(k+1)%n],d=points[max(0,i-1)*n+k],u=points[min(rows-1,i+1)*n+k]
    const ax=r[0]-l[0],ay=r[1]-l[1],az=r[2]-l[2],bx=u[0]-d[0],by=u[1]-d[1],bz=u[2]-d[2]
    let x=ay*bz-az*by,y=az*bx-ax*bz,z=ax*by-ay*bx
    const m=hypot(x,y,z)||1
    const turned=min(p[3],2*PI-p[3])
    const region=turned<1.22?R.skin:p[2]>-.012?R.hair:R.cowl
    out.v.push(p[0],p[1],p[2],Part.head+region*16,x/m,y/m,z/m,0)
  }
  stitch(out,base,rows,n)
}
// Headgear keeps only the angle and the ring. The profile comes from a table,
// so a helmet, a cap and a hood are the same triangles.
function hatLoft(out,n,which){
  const base=out.v.length/8
  for(const ring of which)for(let k=0;k<n;k++){
    const q=2*PI*k/n
    out.v.push(cos(q),sin(q),ring,Part.hat+(ring<2?R.band:R.hat)*16,0,0,0,0)
  }
  stitch(out,base,which.length,n)
}
function bootLoft(out,part,n,which){
  const rings=pick(bootRings,which),base=out.v.length/8
  for(const [x,w,lo,hi] of rings)for(let k=0;k<n;k++){
    const q=2*PI*k/n,y=w*cos(q),up=(hi+lo)*.5+(hi-lo)*.5*max(-1,min(1,1.25*sin(q)))
    const m=hypot(cos(q),sin(q))
    out.v.push(x,y,up,part+R.boot*16,x>.17?.6:x<-.06?-.6:0,cos(q)/m,sin(q)/m,0)
  }
  stitch(out,base,rings.length,n)
  for(const [ring,flip] of [[0,1],[rings.length-1,0]]){
    const at=base+ring*n
    for(let k=2;k<n;k++)out.i.push(at,at+(flip?k:k-1),at+(flip?k-1:k))
  }
}
function skirtLoft(out,n,rows){
  const base=out.v.length/8
  for(let j=0;j<=rows;j++)for(let k=0;k<n;k++){
    const q=2*PI*k/n
    out.v.push(cos(q),sin(q),j/rows,Part.skirt+R.coat*16,cos(q),sin(q),-.12,0)
  }
  stitch(out,base,rows+1,n)
}
function propLoft(out,n,stations){
  for(const tube of [0,1]){
    const base=out.v.length/8
    for(const t of stations)for(let k=0;k<n;k++){
      const q=2*PI*k/n
      out.v.push(cos(q),sin(q),t,Part.prop+R.prop*16,cos(q),sin(q),0,tube)
    }
    stitch(out,base,stations.length,n)
    for(const [ring,flip] of [[0,1],[stations.length-1,0]]){
      const at=base+ring*n
      for(let k=2;k<n;k++)out.i.push(at,at+(flip?k:k-1),at+(flip?k-1:k))
    }
  }
}
const recipes=[
  {trunk:[14],head:[18,null,true],hat:[20,[0,1,2,3,4,5,6,7]],arm:[9],leg:[9],boot:[8],skirt:[14,4],prop:[10,[0,.08,.5,.92,1]]},
  {trunk:[8,[0,1,3,5,7,9,10,-1]],head:[8,[0,2,4,6,8,10]],hat:[10,[0,1,3,4,5,7]],arm:[5,[1,3,5,7,9,11,13]],leg:[6,[0,1,3,4,6,8]],boot:[6,[1,3,6]],skirt:[8,2],prop:[6,[0,1]]},
  {trunk:[5,[0,1,4,7,9,-1]],head:[5,[0,4,8]],hat:[6,[1,4,7]],arm:[3,[1,5,8,13]],leg:[4,[1,4,8]],boot:[4,[1,6]],skirt:[5,1],prop:[4,[0,1]]},
  {trunk:[4,[0,4,8,10]],head:[3,[0,8]],hat:[4,[1,4,7]],arm:[3,[1,5,11]],leg:[3,[1,4,8]]}
]
export const FIGURES=recipes.length
export function figureMesh(level){
  const {trunk,head,hat,arm,leg,boot,skirt,prop}=recipes[level],out={v:[],i:[]}
  loft(out,Part.trunk,pick(trunkRings,trunk[1]),trunk[0],along(.22,.4))
  headLoft(out,head[0],head[1],head[2])
  hatLoft(out,...hat)
  for(const part of [Part.armL,Part.armR])loft(out,part,pick(armRings,arm[1]),arm[0],along(.285,.255),{start:.3})
  for(const part of [Part.legL,Part.legR])loft(out,part,pick(legRings,leg[1]),leg[0],along(.425,.42))
  if(boot)for(const part of [Part.bootL,Part.bootR])bootLoft(out,part,...boot)
  if(skirt)skirtLoft(out,...skirt)
  if(prop)propLoft(out,...prop)
  return {v:new Float32Array(out.v),i:new Uint16Array(out.i)}
}

// Projected height in pixels at which each level takes over. A man under
// three pixels is a speck against his ship and is not drawn.
const steps=[150,44,14,3]
export function figureLevel(pixels,detail=1){
  const p=pixels*(.55+.45*detail)
  for(let i=0;i<steps.length;i++)if(p>=steps[i])return i
  return -1
}
