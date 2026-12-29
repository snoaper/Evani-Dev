import * as T from 'three'

const {abs,PI,sin,cos,min,max,hypot}=Math

export function streetBatch(){
  const vertices=[],colors=[],index=[],uv=[]
  const color=new T.Color()
  let x=0,y=0,z=0,c=1,s=0
  function pose(X,Y,Z,yaw=0){
    x=X;y=Y;z=Z;c=cos(yaw);s=sin(yaw)
  }
  function point(a,b,d){return [x+c*a+s*d,y+b,z+c*d-s*a]}
  function face(points,tint,coords){
    const i=vertices.length/3
    color.setHex(tint)
    for(const [j,p] of points.entries()){
      vertices.push(...point(...p))
      colors.push(color.r,color.g,color.b)
      if(coords)uv.push(...coords[j])
    }
    for(let j=2;j<points.length;j++)index.push(i,i+j-1,i+j)
  }
  function box(a,b,d,w,h,l,tint){
    const p=[]
    for(let i=0;i<8;i++)p.push([a+(i&1?w:-w)*.5,b+(i&2?h:-h)*.5,d+(i&4?l:-l)*.5])
    for(const ids of [[4,5,7,6],[1,0,2,3],[5,1,3,7],[0,4,6,2],[6,7,3,2],[0,1,5,4]]){
      face(ids.map(i=>p[i]),tint)
    }
  }
  // A tapered tube with closed ends. Even thin cables have depth when
  // seen in a mirror or against a low sun.
  function rod(a,b,r,tint,n=6,endRadius=r){
    const axis=new T.Vector3().fromArray(b).sub(new T.Vector3().fromArray(a)).normalize()
    const u=abs(axis.y)>.93?new T.Vector3(1,0,0):new T.Vector3(0,1,0)
    u.cross(axis).normalize()
    const v=new T.Vector3().crossVectors(axis,u)
    const lo=[],hi=[]
    for(let j=0;j<n;j++){
      const theta=2*PI*j/n
      const dir=u.clone().multiplyScalar(cos(theta)).addScaledVector(v,sin(theta)).toArray()
      lo.push(a.map((p,i)=>p+r*dir[i]))
      hi.push(b.map((p,i)=>p+endRadius*dir[i]))
    }
    for(let i=0;i<n;i++){
      const next=(i+1)%n
      face([lo[i],lo[next],hi[next],hi[i]],tint)
    }
    face(hi,tint);face(lo.reverse(),tint)
  }
  function finish(){
    if(!index.length)return
    const g=new T.BufferGeometry()
    g.setAttribute('position',new T.Float32BufferAttribute(vertices,3))
    g.setAttribute('color',new T.Float32BufferAttribute(colors,3))
    if(uv.length){
      if(uv.length*3!==vertices.length*2)throw Error('Incomplete sign face UVs')
      g.setAttribute('uv',new T.Float32BufferAttribute(uv,2))
    }
    g.setIndex(index)
    g.computeVertexNormals()
    g.computeBoundingBox()
    g.computeBoundingSphere()
    return g
  }
  return {pose,point,box,face,rod,finish}
}

export function wirePath(a,b){
  const length=hypot(b[0]-a[0],b[2]-a[2]),drop=min(1.59,length*.018)
  const path=[a]
  for(let i=1;i<6;i++){
    const t=i/6
    path.push([a[0]+(b[0]-a[0])*t,a[1]+(b[1]-a[1])*t-4*drop*t*(1-t),a[2]+(b[2]-a[2])*t])
  }
  path.push(b)
  return path
}

function groundBoxes(group,walls,kind,split=false){
  const p=new T.Vector3()
  const boxes=split?[new T.Box3(),new T.Box3()]:[new T.Box3()]
  group.updateWorldMatrix(true,true)
  for(const child of group.children){
    if(!child.isMesh||child.userData.receiveOnly||child.userData.finish==='contact')continue
    const vertices=child.geometry.attributes.position
    for(let i=0;i<vertices.count;i++){
      if(vertices.getY(i)>1.73)continue
      const box=boxes[split&&vertices.getX(i)>0?1:0]
      box.expandByPoint(p.fromBufferAttribute(vertices,i).applyMatrix4(child.matrixWorld))
    }
  }
  for(const box of boxes){
    if(box.isEmpty())continue
    const {min:a,max:b}=box
    walls.push({kind,x:(a.x+b.x)*.5,z:(a.z+b.z)*.5,w:(b.x-a.x)*.5,d:(b.z-a.z)*.5,h:b.y})
  }
}

export { groundBoxes }
