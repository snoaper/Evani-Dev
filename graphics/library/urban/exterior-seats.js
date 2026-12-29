import * as T from 'three'

// Upholstery follows the hip, lumbar, shoulder and head envelopes of the
// dressed drivers. Each horizontal ring starts at the front centreline,
// rounds the outer bolster and returns across the back. The close pair of
// vertices on the rolled edge is a welt, coloured in the existing draw.
function shell(batch,x,sections,profile){
  const vertices=[],indices=[],dyes=[]
  let n
  for(const section of sections){
    const y=section[0],half=profile(section)
    const ring=half.concat(half.slice(1,-1).reverse().map(([u,z,dye])=>[-u,z,dye]))
    n=ring.length
    const start=dyes.length
    for(const [u,z,dye] of ring){
      vertices.push(x+u,y,z)
      dyes.push(dye)
    }
    if(start)for(let k=0;k<n;k++){
      const a=start+k,b=start+(k+1)%n
      indices.push(a-n,a,b,b,b-n,a-n)
    }
  }
  // The front is concave. A fan at the middle of the foam closes both
  // caps without a chord running across either side bolster.
  for(const start of [0,dyes.length-n]){
    const end=dyes.length
    vertices.push(x,vertices[3*start+1],(vertices[3*start+2]+vertices[3*(start+n/2)+2])*.5)
    dyes.push(dyes[start])
    for(let k=0;k<n;k++){
      const a=start+k,b=start+(k+1)%n
      if(start)indices.push(end,b,a)
      else indices.push(end,a,b)
    }
  }
  const g=new T.BufferGeometry()
  g.setAttribute('position',new T.Float32BufferAttribute(vertices,3))
  g.setIndex(indices)
  g.computeVertexNormals()
  batch.part(g,i=>dyes[i])
}

export function bucketSeat(batch,model,x,belt,top,cushion,leather,fabric){
  const seam=[0x995339,0xb26147,0x9d8c6b][model]
  const piping=0x18171b,shoulder=model===1?.052:0
  const offset=[.004,-.009,.014][model]
  // Y, half width, centre depth and outer pad lift. The jacket projects
  // furthest at the collar, so the top row curls back behind the driver.
  const back=[
    [cushion-.025,.183,.211,.034],
    [cushion+.029,.208,.198,.054],
    [belt-.305,.228,.198,.071],
    [belt-.155,.233,.211,.060],
    [belt-.055,.238,.218,.047],
    [belt-.011+shoulder,.235,.247,.069],
    [belt+.058+shoulder,.227,.256,.084],
    [belt+.123+shoulder,.202,.255,.082],
    [belt+.158+shoulder,.166,.249,.048],
    [belt+.169+shoulder,.142,.258,.022]
  ]
  shell(batch,x,back,([,w,depth,lift])=>{
    const z=depth+offset
    return [
      [0,z,fabric],[w*.34,z+.001,fabric],[w*.55,z-.005,fabric],
      [w*.64,z-.008,piping],[w*.70,z-.13*lift,leather],
      [w*.82,z-.39*lift,leather],[w*.92,z-lift,seam],
      [w*.937,z-lift+.001,seam],[w*.989,z-lift+.009,leather],
      [w,z+.015,leather],[w*.97,z+.067,leather],[w*.81,z+.086,piping],
      [0,z+.098,piping]
    ]
  })
  const bottom=top-(model===1?.184:.152)
  for(const side of [-1,1]){
    const u=x+.069*side,y=back.at(-1)[0]
    batch.pipe(0x929098,[u,y-.013,.305],[u,bottom+.014,.31],.008,8)
    batch.pipe(piping,[u,y-.004,.305],[u,y+.008,.305],.015,8)
  }
  // Sculpt the restraint separately, leaving daylight between its two
  // stalks. Roll the upper corners under the coupe's sloping headliner.
  const w=model===1?.131:.121
  shell(batch,x,[
    [bottom,.76,.278,.361],[bottom+.008,.93,.264,.374],
    [bottom+.028,1,.254,.381],[top-.057,.98,.252,.379],
    [top-.022,.91,.257,.369],[top-.006,.76,.268,.358],[top,.58,.285,.340]
  ],([,scale,z,rear])=>{
    const a=w*scale
    return [[0,z,fabric],[a*.54,z+.002,fabric],[a*.74,z+.005,piping],
      [a*.84,z+.008,seam],[a*.86,z+.009,seam],[a*.96,z+.018,leather],
      [a,z+(rear-z)*.48,leather],[a*.94,rear-.015,leather],
      [a*.76,rear-.004,leather],[0,rear,piping]]
  })
}
