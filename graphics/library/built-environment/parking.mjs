import * as T from 'three'

const {cos,sin,PI,round,max}=Math

export const chalk=0xe9d9b9, stone=0xc7a487, brass=0xbc8142, bronze=0x523d39, graphite=0x2b303a

export const chrome=0xb0b4b5, amber=0xffa738, warm=0xffdea5, teal=0x32dedb, rose=0xff3561

export const pair=[-1,1]

function elevations(){
  const positions=[],colour=[],uv=[],pitch=[],finish=[],indices=[]
  const ink=new T.Color()
  let a=0,b=0,c=1,s=0,seed=0
  function pose(x,z,yaw,key){a=x;b=z;c=cos(yaw);s=sin(yaw);seed=key}
  function face(points,hex,width,height,role,bays=1,rows=1,key=seed){
    const n=positions.length/3
    ink.setHex(hex)
    for(let i=0;i<4;i++){
      const [u,y,v]=points[i]
      positions.push(a+c*u+s*v,y,b+c*v-s*u)
      colour.push(ink.r,ink.g,ink.b)
      uv.push(i===0||i===3?0:bays,i<2?0:rows)
      pitch.push(width/bays,height/rows)
      finish.push(role===1?.26:.72,role===1?.64:.04,role,key)
    }
    indices.push(n,n+1,n+2,n,n+2,n+3)
  }
  // Extrude a convex plan with constant window pitch along each elevation.
  function envelope(plan,base,y,colour,role,span=3.6,story=3.45){
    const rows=max(1,round((y-base)/story))
    for(let i=0;i<plan.length;i++){
      const [x,z]=plan[i],[X,Z]=plan[(i+1)%plan.length]
      const width=Math.hypot(x-X,z-Z)
      face([[x,base,z],[X,base,Z],[X,y,Z],[x,y,z]],colour,width,y-base,role,
        max(1,round(width/span)),rows,seed+i*73)
    }
  }
  function shell(x,z,w,d,base,y,col,role,bay=3.45,story=3.4){
    envelope([[x-w,z+d],[x+w,z+d],[x+w,z-d],[x-w,z-d]],base,y,col,role,bay,story)
  }
  function emit(){
    if(!positions.length)return
    const geometry=new T.BufferGeometry()
    for(const [name,data,n] of [['position',positions,3],['color',colour,3],['uv',uv,2],['uv1',pitch,2],['_finish',finish,4]]){
      geometry.setAttribute(name,new T.Float32BufferAttribute(data,n))
    }
    geometry.setIndex(indices)
    geometry.computeVertexNormals()
    geometry.computeBoundingSphere()
    return geometry
  }
  return {pose,shell,envelope,face,emit}
}

export function parkingStructure(kit,p,top){
  const {lit,metal,close,neon,plate}=kit.pose(p),{w,d}=p
  const n=Math.round(top/3.25),step=top/n
  lit.box(0,top/2,0,w*2-2,top,d*2-2,0x302e32)
  for(let k=0;k<=n;k++){
    const y=k*step
    lit.box(0,y+.31,0,2*w,.82,2*d,0xbbb3a6)
    if(k===n)break
    for(const side of pair){
      metal.box(0,y+1.02,side*(d-.14),2*w,.085,.058,chrome)
      metal.box(side*(w-.14),y+1.02,0,.058,.085,2*d,chrome)
    }
  }
  for(let side=0;side<4;side++){
    const frame=kit.pose(p,(p.yaw??0)+side*PI/2)
    const W=side%2?d:w,Z=side%2?w:d
    const count=Math.max(2,Math.round(W/3.8))
    for(let j=0;j<=count;j++){
      const x=(2*j/count-1)*(W-.23)
      frame.lit.box(x,top/2,Z-.31,.45,top,.57,chalk)
      if(j<count)for(let level=0;level<n;level++)
        frame.neon.box(x+W/count,(level+1)*step-.28,Z-.66,1.7,.043,.18,0xceccba)
    }
    frame.close.box(0,1.5,Z+.07,5.4,3,.14,graphite)
    frame.plate('PARKING',0,2.1,Z+.15,4.96,1.14)
  }
}

export { elevations }
