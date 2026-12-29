import * as T from 'three'

// Orthogonal coordinates in the driver's torso frame. D goes up the web,
// W across it. The elbow can lift the shoulder of a jacket considerably
// at full lock, so the contact envelope must follow the posed garment.
const length=Math.hypot(.369,.557),sn=.369/length,cs=.557/length
const steps=24
const U=[],V=[]
for(let i=0;i<=steps;i++){
  const angle=(1.5*i/steps-.5)*Math.PI
  U.push(Math.sin(angle))
  V.push(-Math.cos(angle))
}

// Retain only jacket, collar and sleeve cap triangles for the moving
// shoulder. The forearm may reach across the front of the belt.
function garment({geometry,rest,binding}){
  const order=geometry.index.array,ids=[],faces=[]
  const map=new Map()
  function track(i){
    if(!map.has(i)){
      map.set(i,ids.length*3)
      ids.push(3*i)
    }
    return map.get(i)
  }
  function onCoat(i){
    const k=3*i,y=rest[k+1]
    return binding[k]===0&&y>-.065 || binding[k]===10&&y>.431
  }
  for(let j=0;j<order.length;j+=3){
    const a=order[j],b=order[j+1],c=order[j+2]
    if(onCoat(a)||onCoat(b)||onCoat(c))faces.push(track(a),track(b),track(c))
  }
  return {ids,faces}
}

export function restraintPath(model,size){
  const {ids,faces}=garment(model)
  const xyz=model.geometry.attributes.position.array
  const local=new Float32Array(ids.length*3)
  const inverse=new T.Matrix4(),m=inverse.elements
  const H=new Float64Array(steps+1)
  const margin=.023/size+.001
  const centres=Array.from({length:steps},()=>new T.Vector3())
  const across=new T.Vector3()

  // Each tangent supports the whole strip including edges of triangles
  // which straddle the strap without a single vertex inside its width.
  function support(d,z){
    if(d<0||z>.155)return
    for(let k=0;k<=steps;k++)H[k]=Math.max(H[k],d*U[k]+z*V[k])
  }
  function clip(i,j){
    const a=local[i+2],b=local[j+2]
    if(a===b)return
    for(let side=-1;side<=1;side+=2){
      const t=(side*margin-a)/(b-a)
      if(t>0&&t<1)support(local[i]+t*(local[j]-local[i]),local[i+1]+t*(local[j+1]-local[i+1]))
    }
  }
  function update(torso,hip){
    inverse.copy(torso).invert()
    // Inboard buckle and the rear guide behind the shoulder.
    for(let k=0;k<=steps;k++)H[k]=Math.max(-.132*V[k],length*U[k]+.173*V[k])
    for(let i=0;i<ids.length;i++){
      const j=ids[i],x=xyz[j],y=xyz[j+1],z=xyz[j+2]
      const u=m[0]*x+m[4]*y+m[8]*z+m[12]-.229
      const v=m[1]*x+m[5]*y+m[9]*z+m[13]+.017
      const d=cs*v-sn*u,w=cs*u+sn*v,h=m[2]*x+m[6]*y+m[10]*z+m[14]
      local[3*i]=d
      local[3*i+1]=h
      local[3*i+2]=w
      if(Math.abs(w)<=margin)support(d,h)
    }
    for(let i=0;i<faces.length;i+=3){
      const a=faces[i],b=faces[i+1],c=faces[i+2]
      const x=local[a+2],y=local[b+2],z=local[c+2]
      if(Math.min(x,y,z)>margin||Math.max(x,y,z)<-margin)continue
      clip(a,b);clip(b,c);clip(c,a)
    }
    // Intersect successive support lines after adding a webbing gap.
    // Even adjacent tangents at a sharp seam produce a rounded section.
    for(let i=0;i<steps;i++){
      const a=H[i]+.0038/size,b=H[i+1]+.0038/size
      const det=U[i]*V[i+1]-V[i]*U[i+1]
      const d=(a*V[i+1]-b*V[i])/det,z=(U[i]*b-U[i+1]*a)/det
      centres[i].set(.229-sn*d,cs*d-.017,z).applyMatrix4(torso).multiplyScalar(size).add(hip)
    }
    across.set(cs,sn,0).transformDirection(torso)
  }
  return {centres,across,update}
}
