import * as T from 'three'

// The seed chooses a branching habit and an autumn colour. Output is a group
// of two meshes, wood and foliage, with its origin at the foot of the tree.
// The leaf clusters use solid geometry so no private texture atlas is needed.
export function streetPlane(seed,height=11,width=9) {
  if(!Number.isInteger(seed)||!(width>0&&height>0&&Number.isFinite(width+height)))
    throw RangeError('Supply an integer seed and positive finite dimensions')
  const V=T.Vector3, tau=2*Math.PI, {cos,sin}=Math
  const radial=(a,r,y)=>new V(cos(a)*r,y,sin(a)*r)
  const rng=()=>((seed=(Math.imul(seed,1664525)+1013904223)>>>0)/4294967296)
  const span=[1,.94,1.08,.85,1.04,.97][(seed>>>0)%6]
  const tones=[0x92a05d,0x809253,0x8c9551,0x9ca351,0x859652,0x8b9b5b,0x888949,0xa29956,0x829252,0x8a9b5a,0xac9651,0x949e5d]
  const tint=new T.Color(tones[(Math.imul(seed+1,0x9e3779b1)>>>12)%tones.length])
  const bend=rng()*.042-.021, root=new T.Group()
  const pos=[],index=[],clusters=[]
  function branch(points,radii,sides){
    let prev
    const ref=new V(0,0,1)
    for(let j=0;j<points.length;j++){
      const p=points[j],r=radii[j]
      const dir=points[Math.min(points.length-1,j+1)].clone().sub(points[Math.max(0,j-1)]).normalize()
      if(Math.abs(ref.dot(dir))>.971)ref.set(1,0,0)
      const u=ref.clone().cross(dir).normalize(),v=dir.clone().cross(u).normalize()
      const ring=[]
      for(let k=0;k<sides;k++){
        const a=tau*k/sides
        const n=u.clone().multiplyScalar(cos(a)).addScaledVector(v,sin(a))
        const ridge=1+.088*sin(3*a+.8*j)+.045*cos(5*a-.27*j)
        const q=p.clone().addScaledVector(n,r*ridge)
        ring.push(pos.length/3)
        pos.push(q.x,q.y,q.z)
      }
      if(j)for(let k=0;k<sides;k++){
        const next=(k+1)%sides
        index.push(prev[k],prev[next],ring[next],prev[k],ring[next],ring[k])
      }
      prev=ring
    }
  }
  const collar=.251+rng()*.063,foot=new V(),fork=new V(bend,collar,.009)
  const head=new V(bend+.012,.523,-.018),high=new V(bend-.021,.704,.023)
  branch([foot,new V(0,.035,0),new V(.004,.139,-.004),fork,head,high,new V(.052,.832,.04)],
    [.048,.032,.025,.023,.016,.009,.002],10)
  const tilt=rng()*tau
  for(let j=0;j<10;j++){
    const h=j/10,a=tilt+j*2.39996+rng()*.43
    const base=h<.6?fork.clone().lerp(head,h/.6):head.clone().lerp(high,(h-.6)/.4)
    const reach=span*(.248+.107*rng())*(1-.49*h*h)
    const tip=radial(a,reach,base.y+.236+.119*rng()-.092*h)
    const elbow=base.clone().lerp(tip,.39).add(radial(a+1.24,.047,.012*sin(j*6.79)-.006))
    const hand=elbow.clone().lerp(tip,.58).add(radial(a-.62,.036,-.018))
    branch([base,elbow,hand,tip],[.0142-.007*h,.0101-.004*h,.006,.0017],5)
    for(let k=0;k<3;k++){
      const phi=a+(k===2?0:(k?1:-1)*(.93+.51*rng()))
      const start=k===2?tip:k?hand:elbow
      const end=k===2?tip.clone():start.clone().add(radial(phi,(.098+.065*rng())*span,.09+.083*rng()-.056*h))
      if(k!==2)branch([start,start.clone().lerp(end,.58).add(radial(phi,.014,-.02)),end],[.0057,.003,.00077],3)
      clusters.push([end,(.108+.061*rng())*(k===2?1.18:.934)])
    }
  }
  clusters.push([new V(.032,.845,.035),.158])
  const bark=new T.BufferGeometry()
  bark.setAttribute('position',new T.Float32BufferAttribute(pos,3))
  bark.setIndex(index);bark.computeVertexNormals()
  const trunk=new T.Mesh(bark,new T.MeshStandardMaterial({color:0x766452,roughness:.93}))
  const crown=new T.InstancedMesh(new T.IcosahedronGeometry(1,1),
    new T.MeshStandardMaterial({flatShading:true,roughness:.86}),clusters.length)
  const m=new T.Object3D()
  clusters.forEach(([p,r],i)=>{
    m.position.copy(p);m.scale.set(r,r*(.76+.23*rng()),r*(.81+.23*rng()))
    m.rotation.set(rng(),tau*rng(),rng());m.updateMatrix()
    crown.setMatrixAt(i,m.matrix)
    crown.setColorAt(i,tint.clone().multiplyScalar(.59+.24*rng()+.33*p.y))
  })
  trunk.castShadow=crown.castShadow=true
  trunk.receiveShadow=crown.receiveShadow=true
  root.scale.set(width,height,width)
  root.add(trunk,crown)
  return root
}
