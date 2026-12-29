import * as T from 'three'

// Aster 42. Local +Z runs from the radome to the exhaust cone. The
// aircraft share two indexed draws including the lettering and glazing.
// The second, short-range draw carries the inlet vanes and small fittings.
const {sin,cos,PI,sqrt,max,min,abs}=Math
const pearl=0xf5edda,white=0xfffaee,alloy=0xb0baba,rim=0xe1e4df
const indigo=0x16283c,lagoon=0x167b83,sea=0x23adb1,gold=0xfcb655
const coral=0xdf6540,night=0x142637,rubber=0x191b24,shadow=0x090e15
const sides=[-1,1]
const row=(n,fn)=>Array.from({length:n+1},(_,i)=>fn(i/n,i))
const blend=(a,b,t)=>a+(b-a)*t

// A continuous triangle strip with independently coloured stations.
// The complete airliner is compiled at scene construction, never in cull.
function batch(name,roughness,detailRange){
  const positions=[],colours=[],indices=[],colour=new T.Color()
  function vertex(p,c){
    const i=positions.length/3
    positions.push(...p)
    colour.setHex(c).toArray(colours,colours.length)
    return i
  }
  function patch(rows,dye,flip=false){
    const first=positions.length/3,n=rows[0].length
    for(let i=0;i<rows.length;i++)for(let j=0;j<n;j++){
      const p=rows[i][j]
      const k=vertex(p,typeof dye==='function'?dye(i,j,p):dye)
      if(k<first+n||!j)continue
      const a=k-n-1,b=k-n,d=k-1
      if(flip)indices.push(a,k,b,a,d,k)
      else indices.push(a,b,k,a,k,d)
    }
  }
  function cap(circle,centre,dye,flip=false){
    const o=vertex(centre,dye)
    let prev=vertex(circle[0],dye)
    for(let i=1;i<circle.length;i++){
      const k=vertex(circle[i],dye)
      if(flip)indices.push(o,k,prev)
      else indices.push(o,prev,k)
      prev=k
    }
  }
  function rod(a,b,r,dye,n=6){
    const from=new T.Vector3(...a),to=new T.Vector3(...b)
    const axis=to.clone().sub(from).normalize()
    const u=new T.Vector3(abs(axis.x)>.8?0:1,abs(axis.x)>.8?1:0,0)
      .cross(axis).normalize()
    const v=axis.clone().cross(u)
    patch([from,to].map(p=>row(n,t=>p.clone().addScaledVector(u,r*cos(t*2*PI))
      .addScaledVector(v,r*sin(t*2*PI)).toArray())),dye)
  }
  function finish(){
    const g=new T.BufferGeometry()
    g.setAttribute('position',new T.Float32BufferAttribute(positions,3))
    g.setAttribute('color',new T.Float32BufferAttribute(colours,3))
    g.setIndex(indices)
    g.computeVertexNormals()
    g.computeBoundingSphere()
    const mat=new T.MeshStandardMaterial({vertexColors:true,roughness,metalness:.14,side:T.DoubleSide})
    mat.name=name
    if(detailRange)mat.userData.detailRange=detailRange
    return [mat,g]
  }
  return {patch,cap,rod,finish}
}

// Longitudinal stations. Offset the livery bands up the tail without
// affecting the camber of the belly, the cockpit or window centreline.
// Z, axis height, half beam, vertical radius, colour break angle.
const body=[
  [-12.85,2.391,.046,.039,-.31],[-12.72,2.409,.414,.314,-.31],
  [-12.36,2.457,.747,.582,-.31],[-11.82,2.501,.968,.786,-.31],
  [-11.29,2.558,1.129,.923,-.31],[-10.56,2.737,1.267,1.191,-.31],
  [-9.86,2.807,1.343,1.351,-.31],[-8.80,2.824,1.36,1.395,-.31],
  [2.9,2.824,1.36,1.395,-.31],[4.52,2.824,1.357,1.391,-.29],
  [6.08,2.848,1.299,1.334,-.15],[7.53,2.923,1.157,1.197,.18],
  [9.02,3.071,.934,.955,.49],[10.46,3.264,.643,.672,.61],
  [11.84,3.468,.343,.338,.69],[12.43,3.532,.141,.141,.69]
]
function surface(side,y,z,raise=.012){
  const i=body.findIndex(p=>p[0]>=z)
  const a=body[i-1],b=body[i],t=(z-a[0])/(b[0]-a[0])
  const x=blend(a[2],b[2],t),v=(y-blend(a[1],b[1],t))/blend(a[3],b[3],t)
  return [side*(x*sqrt(max(.001,1-v*v))+raise),y,z]
}
function fuselage(main,detail){
  const colours=[indigo,indigo,indigo,lagoon,sea,sea,gold,gold,pearl,pearl,white,white,white,white,white]
  const sections=body.map(([z,y,w,h,band])=>{
    const a=[-PI/2,blend(-PI/2,band,.30),blend(-PI/2,band,.61),band-.17,
      band-.13,band-.045,band-.033,band,band+.009]
    for(let i=1;i<=6;i++)a.push(blend(band+.009,PI/2,i/6))
    return a.concat(a.slice(0,-1).reverse().map(t=>PI-t)).map(t=>[w*cos(t),y+h*sin(t),z])
  })
  main.patch(sections,(_,j)=>colours[min(j,28-j)])
  main.cap(sections[0],[0,body[0][1],body[0][0]],pearl,true)
  main.cap(sections.at(-1),[0,body.at(-1)[1],12.43],shadow)
  for(const s of sides){
    const at=(y,z,depth)=>surface(s,y,z,depth)
    const pane=(y,z,h,w,rise)=>{
      const ring=(u,lift)=>row(10,t=>{
        const a=t*2*PI
        return at(y+u*h*Math.sign(sin(a))*abs(sin(a))**.7,z+u*w*Math.sign(cos(a))*abs(cos(a))**.7,lift)
      })
      const outer=ring(1,.009),inset=ring(.85,.015)
      main.patch([outer,inset],(i,j)=>i?night:j<5?0x77919a:rim,s>0)
      main.cap(inset,at(y,z,.020),rise?0x315263:night,s>0)
    }
    for(let i=0;i<16;i++)pane(3.21,-7.095+.748*i,.199,.149,i%5!==2)
    // Six raked cockpit panes wrap onto the sloping nose. Widen the
    // frames towards the pillars so the windows stay distinct at distance.
    for(const [z0,z1,y0,y1,z2,z3,y2,y3] of [
      [-11.62,-11.26,3.215,3.188,-10.82,-10.63,3.815,3.73],
      [-11.18,-10.44,3.185,3.143,-10.57,-10.087,3.72,3.678],
      [-10.36,-9.92,3.142,3.135,-10.008,-9.794,3.665,3.575]
    ]){
      main.patch(row(4,u=>row(3,v=>at(
        blend(blend(y0,y1,v),blend(y2,y3,v),u),
        blend(blend(z0,z1,v),blend(z2,z3,v),u),.023))),
      i=>[0x122333,0x162936,0x1c3546,0x335362,0x142331][i],s>0)
    }
    // Door gasket and pressure handle at the passenger and service doors.
    for(const z of [-8.33,5.23]){
      const outline=(w,h)=>row(20,t=>{
        const a=2*PI*t
        return at(2.838+h*Math.sign(sin(a))*abs(sin(a))**.32,
          z+w*Math.sign(cos(a))*abs(cos(a))**.32,.016)
      })
      detail.patch([outline(.441,.895),outline(.421,.873)],0x616c6e,s>0)
      detail.rod(at(2.803,z-.262,.026),at(2.803,z-.089,.026),.022,indigo)
      pane(3.183,z,.159,.119,true)
    }
    // Hand-drawn block logotype on both sides. Read left to right from
    // the apron, including on the opposite side of the aeroplane.
    const glyphs=[
      [[[0,0],[.42,1],[.86,0]],[[.17,.36],[.69,.36]]],
      [[[.78,.88],[.59,1],[.18,.97],[.04,.77],[.16,.58],[.65,.43],[.77,.22],[.64,.04],[.18,0],[0,.13]]],
      [[[0,1],[.83,1]],[[.415,1],[.415,0]]],
      [[[.73,1],[0,1],[0,0],[.73,0]],[[0,.5],[.61,.5]]],
      [[[0,0],[0,1],[.54,1],[.74,.83],[.74,.62],[.55,.48],[0,.48]],[[.39,.48],[.79,0]]]
    ]
    for(const [i,letter] of glyphs.entries())for(const line of letter){
      for(let j=1;j<line.length;j++){
        const [x,y]=line[j-1],[X,Y]=line[j]
        const scale=.054/Math.hypot(X-x,Y-y)
        detail.patch([[x,y],[X,Y]].map(([u,v])=>sides.map(k=>
          at(3.586+.348*(v+k*scale*(X-x)),-5.913-s*.420*(i-2.47+u-k*scale*(Y-y)),.022))),indigo)
      }
    }
  }
}

// Each wing is a closed airfoil from the root to the raked tip. Narrow
// inset stations separate the slat, main box, spoilers and flap panels.
function wings(main,detail,s,tail=false){
  const data=tail?[
    [.04,7.305,9.26,11.92,.163],[2.91,7.348,10.59,12.39,.096],[4.88,7.403,11.63,12.75,.053]
  ]:[
    [.73,1.773,-2.75,2.70,.351],[2.70,1.849,-2.13,2.61,.286],
    [5.90,1.992,-.839,2.721,.185],[9.33,2.165,.612,2.925,.121],
    [11.88,2.34,1.71,3.15,.081],[12.075,2.527,1.819,3.15,.064],
    [12.2,3.355,2.602,3.15,.029]
  ]
  const profile=[[0,0,alloy],[.022,.45,rim],[.108,.84,alloy],[.119,.86,0x899294],
    [.127,.87,pearl],[.31,1,pearl],[.704,.56,0xd6d6cf],[.712,.55,0x616871],
    [.722,.54,alloy],[.97,.08,pearl],[1,0,0x6b7476],[.72,-.204,alloy],
    [.21,-.536,0x909b9c],[.049,-.387,0x9ca4a3],[0,0,alloy]]
  const bands=data.map(([x,y,front,aft,t])=>profile.map(([u,v])=>[s*x,y+t*v,blend(front,aft,u)]))
  main.patch(bands,(i,j)=>!tail&&i>=5?i===5?lagoon:gold:profile[j][2],s<0)
  const [x,y,front,aft]=data.at(-1)
  main.cap(bands.at(-1),[s*x,y,(front+aft)*.5],tail?indigo:s<0?0xb72529:0x0eab7d,s>0)
  if(!tail)for(const [u,v,z] of [[4.14,1.765,2.65],[6.78,1.937,2.775],[9.02,2.06,2.918]]){
    detail.rod([s*u,v,z-.932],[s*u,v+.06,z+.233],.068,alloy,7)
  }
}
function tailFin(main,detail){
  const rows=[[3.51,6.33,11.76,.235],[4.15,7.411,11.901,.195],
    [4.39,8.262,11.948,.163],[6.989,9.99,12.202,.088],[7.439,10.134,12.231,.064]]
  for(const s of sides){
    main.patch(rows.map(([y,a,b,w])=>[0,.063,.401,.763,.777,.993,1].map((t,i)=>
      [s*w*[0,.82,1,.72,.71,.069,0][i],y,blend(a,b,t)])),
    (_,j)=>[alloy,lagoon,lagoon,lagoon,indigo,indigo,indigo][j],s>0)
    // Sunset roundel split by three stepped, indigo ridgelines.
    const logo=(x,y)=>{
      const z=10.473+x
      const i=rows.findIndex(p=>p[0]>=y),a=rows[i-1],b=rows[i]
      const t=(y-a[0])/(b[0]-a[0])
      return [s*(blend(a[3],b[3],t)+.009),y,z]
    }
    const disk=row(20,t=>logo(.659*cos(t*2*PI),5.729+.659*sin(t*2*PI)))
    detail.cap(disk,logo(0,5.729),gold,s>0)
    for(const [j,height] of [.135,-.083,-.31].entries()){
      detail.patch([[-.87,-.28],[-.332,.081],[-.063,-.022],[.288,.19],[.89,-.188]].map(([a,b])=>
        [0,.126].map(c=>{
          const p=logo(a,5.718+b+height+c)
          p[0]+=s*.008
          return p
        })),[coral,indigo,pearl][j],s>0)
    }
  }
}
function fan(main,detail,s){
  const x=s*2.16,y=3.476
  const circle=(r,z,n=16)=>row(n,t=>[x+r*cos(t*2*PI),y+r*sin(t*2*PI),z])
  // Rounded intake lips, annular bypass, fan, hot nozzle and inner cone.
  const profile=[[7.055,.643,shadow],[6.805,.677,night],[6.719,.684,alloy],
    [6.70,.717,rim],[6.749,.758,alloy],[6.986,.770,pearl],[7.24,.77,pearl],
    [7.291,.77,coral],[7.383,.769,gold],[7.408,.768,lagoon],[8.862,.727,indigo],
    [9.164,.674,indigo],[9.195,.653,alloy],[9.583,.534,0x626c72],
    [9.608,.504,night],[9.361,.485,shadow]]
  main.patch(profile.map(([z,r])=>circle(r,z)),i=>profile[i][2])
  main.cap(circle(.643,7.055),[x,y,7.055],shadow,true)
  main.cap(circle(.485,9.361),[x,y,9.361],shadow)
  main.patch([circle(.411,9.36),circle(.312,9.881),circle(.108,10.20)],i=>[night,0x605d5e,alloy][i])
  main.cap(circle(.108,10.20),[x,y,10.2],night)
  for(let j=0;j<12;j++){
    const a=j*PI/6
    detail.patch([[.131,.0,6.923],[.365,.09,6.975],[.633,.357,7.017]].map(([r,u,z])=>
      [0,.304].map(t=>[x+r*cos(a+u+t),y+r*sin(a+u+t),z+t*.084])),(_,j)=>j?0x29333b:0x738083)
  }
  detail.cap(circle(.143,6.933,12),[x,y,6.816],alloy,true)
  const fairing=[[.781,3.377,6.79,8.895],[1.623,3.465,7.35,8.978]]
  main.patch(fairing.map(([x,y,a,b])=>[[0,0],[.18,.127],[1,.033],[1,-.041],[.18,-.103],[0,0]]
    .map(([u,h])=>[s*x,y+h,blend(a,b,u)])),pearl,s<0)
}
function gear(main,detail,x,z,r){
  const y=.05+r,nose=!x
  const lift=nose?1.748:1.825
  main.rod([x,y,z],[x,lift,z],nose?.078:.115,alloy,8)
  detail.rod([x,y+.27,z],[x,lift,z],nose?.103:.135,0xc7cdcb,8)
  detail.rod([x,y+.306,z],[x,nose?1.652:1.607,z+.712],.046,alloy)
  if(!nose)detail.rod([x,y+.411,z],[x*.511,1.585,z-.168],.058,alloy)
  for(const s of sides){
    const dx=nose?.124:.167
    const ring=(u,k)=>row(12,t=>[x+s*(dx+u),y+r*k*cos(2*PI*t),z+r*k*sin(2*PI*t)])
    const w=nose?.098:.139
    const profile=[[-w,.55,night],[-w,.839,rubber],[-w*.73,1,rubber],
      [w*.73,1,rubber],[w,.839,rubber],[w,.563,rubber],[w*.92,.521,alloy]]
    main.patch(profile.map(([u,k])=>ring(u,k)),i=>profile[i][2],s<0)
    main.cap(ring(w*.92,.521),[x+s*(dx+w),y,z],0x88929a,s<0)
    main.cap(ring(-w,.55),[x+s*(dx-w),y,z],night,s>0)
    detail.cap(ring(w+.003,.227),[x+s*(dx+w+.037),y,z],rim,s<0)
  }
}

export function installAirfieldFleet({instance},stands){
  if(!stands.length)return
  const main=batch('Aster 42 • airframe',.396)
  const detail=batch('Aster 42 • fittings',.431,260)
  fuselage(main,detail)
  tailFin(main,detail)
  for(const s of sides){
    wings(main,detail,s)
    wings(main,detail,s,true)
    fan(main,detail,s)
    gear(main,detail,s*2.32,1,.407)
  }
  gear(main,detail,0,-8.55,.31)
  for(const [mat,g] of [main.finish(),detail.finish()]){
    for(const {x,z,yaw=0} of stands)instance(mat,g,x,0,z,1,1,1,0xffffff,yaw)
  }
}
