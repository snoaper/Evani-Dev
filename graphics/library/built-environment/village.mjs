import * as T from 'three'

const {abs,sin,cos,PI,atan2,hypot,round,min,max}=Math

const sides=[-1,1]

const limestone=0xe6d5b8,plaster=0xdbc9a5,chalk=0xf2e4cb,umber=0x66473b

const rust=0x9c5035,oxblood=0x863b2b,oak=0x966641,patina=0x397379,sage=0x71836a

const zinc=0xa7a295,steel=0x514d49,iron=0x373633,shade=0x44403b,rubber=0x262729

const dusk=0x3c5861,amber=0xe6a54a

const tints=[0x405b62,0x566966,0x354b56,0xa57645,0x384954,0x576468]

const walls=[0xd3a275,0xbdc2ad,0xe4cdad,0xc6906e,0xc8bcad,0xac8b6e]

const doors=[patina,0x844936,0x745444,0x52695a,0x78503d,0x3b5962]

const clay=[0x88533c,0xa15b3a,0x714938,0x765b4e,0x926849]

function profile(name,points){
  const data=[]
  for(let i=0;i<points.length;i++){
    const [x,y]=points[i],[a,b]=points[(i+1)%points.length]
    data.push(x,y,-.5,a,b,-.5,a,b,.5,x,y,-.5,a,b,.5,x,y,.5)
    if(i===0||i===points.length-1)continue
    data.push(...points[0],-.5,a,b,-.5,x,y,-.5,...points[0],.5,x,y,.5,a,b,.5)
  }
  const g=new T.BufferGeometry()
  g.setAttribute('position',new T.Float32BufferAttribute(data,3))
  g.computeVertexNormals()
  g.name=name
  return g
}

function nameboard({box,trim,sign},u,y,v,width,height,colour){
  box(u,y,v-.14,width+.287,height+.194,.296,colour)
  trim(u,y+height*.5+.09,v-.158,width+.44,.101,.354,limestone)
  sign(u,y,v-.301,width,height,colour)
}

function grounds(l,k){
  const {slab,trim,box,agave,tree,wedge}=k
  const {depth,w,gateU,gateWidth,bayV,seed,width,style}=l
  const home=style==='house'
  // The edge of each house garden dissolves back into native soil.
  slab(0,-.078,depth*.492,width-.286,.102,depth*.977,home?0xba9470:0xa98568)
  if(home||['trail','common','chapel'].includes(style)){
    wedge(w*.26,-.022,depth*.61,width*.671,.1,depth*.727,home?0xa29669:0x85915c)
    wedge(-w*.293,-.019,depth*.677,width*.568,.1,depth*.546,home?0xc1a77a:0x8c8851,0,0,PI)
  }
  for(const p of l.paving){
    const paved=p.kind==='apron'||p.kind==='court'
    const colour=paved?(home?0x9d8b77:0x746f68):
      p.kind==='court-sport'?0x54817b:p.kind==='haul'?0x8f7865:
      p.kind==='walk'?0xbeaf94:p.kind==='rails'?0x99765a:0xcbbaa0
    slab(p.u,-.056,p.v,p.width,.112,p.depth,colour)
  }
  if(!home){
    const lo=gateU-gateWidth*.5,hi=gateU+gateWidth*.5
    for(const [a,b] of [[-w,lo],[hi,w]]){
      slab((a+b)*.5,.013,-l.verge+.119,b-a,.086,.217,limestone)
      const n=max(1,round((b-a)/4.185))
      for(let i=1;i<n;i++)trim(a+(b-a)*i/n,.003,-l.verge*.5,.03,.006,l.verge-.426,0x88725a)
    }
    for(let i=0;i<=l.bays.length;i++)
      trim(gateU+l.pitch*(i-l.bays.length*.5),.006,bayV,.113,.012,6.46,0xe1cfac)
    for(const p of l.bays)trim(p.u,.009,p.v+3.21,2.8,.018,.132,0xe0bb77)
    const side=l.gateU+l.court*.5
    slab(side-.66,.005,l.end*.5,1.184,.01,l.end,0xc7a977)
  }
  // Native planting between the pickets, side steps and the dry verges.
  for(const s of sides){
    const count=home?4:7
    for(let i=0;i<count;i++){
      const u=s*(w-.626-.27*cos(seed+i)),v=depth*(.1+i*.121)
      if(l.walls.some(p=>abs(u-p.u)<p.w+.81&&abs(v-p.v)<p.d+.8))continue
      const size=.37+abs(sin(seed+i))*.447
      agave(u,-.03,v,size,size*.89,size,0xebdaac,0,0,i*1.75)
    }
  }
  for(const p of l.trees){
    const a=p.size
    box(p.u,.189,p.v,.72,.521,.72,0x825d42)
    trim(p.u,.432,p.v,.801,.086,.801,0xb59160)
    tree(p.u,.456,p.v,a,a*1.094,a,seed%3?0xf4eece:0xceefce,0,0,seed*.01+p.u)
  }
}

function windowBay(k,x,y,v,w,h,tint=0x425963,side=0,back=false){
  const {pane,trim}=k
  const dir=back?1:-1
  const place=(draw,t,dy,q,b,z,d,col)=>
    draw(x+(side?side*q:t),y+dy,v+(side?t:dir*q),side?d:b,z,side?b:d,col)
  place(pane,0,0,.04,w,h,.094,tint)
  for(const s of sides)place(trim,0,s*h*.5,.091,w+.164,.107,.203,s>0?umber:limestone)
  const n=max(2,round(w/1.476))
  for(let i=1;i<n;i++)place(trim,w*(i/n-.5),0,.101,.075,h,.101,umber)
  if(w<3.71)place(trim,0,h*.16,.104,w,.081,.102,umber)
}

function door(k,x,v,colour,wide=false){
  const {box,pane,trim}=k
  const b=wide?1.768:1.04
  box(x,1.19,v-.051,b+.224,2.38,.128,umber)
  box(x,1.106,v-.132,b,2.211,.069,colour)
  const n=wide?2:1
  for(let i=0;i<n;i++){
    const q=x+b*((i+.5)/n-.5)
    pane(q,1.607,v-.177,b/n-.215,.861,.038,dusk)
    trim(q,.621,v-.189,b/n-.218,.749,.067,0x8c6847)
    trim(q+.303,1.076,v-.238,.066,.378,.106,amber)
  }
  trim(x,2.396,v-.097,b+.49,.157,.244,limestone)
  pane(x+b*.5+.374,2.08,v-.162,.208,.438,.243,0xf5c574)
}

function pitched(k,p,col,rise,along=false){
  const {box,trim,gable}=k
  const {u,v,width:b,depth:d,height:h}=p
  const run=along?d:b,length=along?b:d
  const twist=along?PI*.5:0
  gable(u,h,v,run+.798,rise,length+.719,col,0,0,twist)
  box(u,h+.014,v,b+.864,.191,d+.774,limestone)
  box(u,h+rise+.02,v,.182,.161,length+.872,umber,0,0,twist)
  for(const s of sides){
    trim(u+(along?0:s*(b*.5+.381)),h-.103,v+(along?s*(d*.5+.351):0),
      .129,.127,length+.797,steel,0,0,twist)
    for(let i=1;i<5;i++){
      const t=i*.2,a=s*t*(run+.798)*.5
      trim(u+(along?0:a),h+(1-t)*rise+.011,v+(along?a:0),.09,.061,length+.726,0x674735,0,0,twist)
    }
  }
}

function shell(k,p,col){
  const {u,v,width:b,depth:d,height:h}=p
  k.box(u,(h-.093)*.5,v,b,h+.093,d,col)
  k.box(u,.22,v,b+.058,.526,d+.082,0x94755c)
}

function cottage(l,k,p){
  const {box,trim,roof}=k
  const {u,front:f,width:b,depth:d,height:h,part}=p
  const s=l.seed,variant=(s>>>5)%5
  const colour=doors[(s>>>8)%doors.length],tile=clay[(s>>>11)%clay.length]
  shell(k,p,walls[(s>>>4)%walls.length])
  if(variant===0||part==='kitchen')roof(u,h,p.v,b+.882,1.783,d+.746,tile)
  else pitched(k,p,tile,variant===2?2.751:2.115,variant!==4)
  for(const side of sides){
    windowBay(k,u+side*b*.5,1.668,p.v,2.167,1.287,dusk,side)
    if(h>5)windowBay(k,u+side*b*.5,4.438,p.v,2.167,1.287,dusk,side)
  }
  windowBay(k,u,1.543,p.back,b*.489,1.275,tints[s%6],0,true)
  if(part==='kitchen')return
  door(k,u,f,colour)
  const porch=b*.638
  box(u,.031,f-1.163,porch,.115,2.3,0xac8c68)
  box(u,2.836,f-1.236,porch+.393,.168,2.653,tile,0,-.151)
  trim(u,2.652,f-2.494,porch+.513,.166,.21,limestone)
  for(const side of sides){
    const x=u+side*b*.312
    windowBay(k,x,1.552,f,1.77,1.319,tints[(s+(side>0?3:1))%6])
    if(h>5)windowBay(k,u+side*b*.233,4.342,f,2.041,1.318,tints[(s+1)%6])
    for(const j of sides)trim(x+j*1.059,1.577,f-.121,.335,1.49,.197,colour)
    trim(u+side*(b*.5-.091),h*.5,f-.086,.124,h,.144,steel)
  }
  if(variant!==0){
    const x=u-b*.294
    box(x,h+1.738,p.v-.631,.727,3.427,.772,0xa6644b)
    box(x,h+3.487,p.v-.631,.904,.146,.924,0x655345)
  }
}

function bicycles(k,p){
  const {u,v,width:b}=p
  const {wheel,trim,beam}=k
  const count=b>6?3:2
  trim(u,.056,v+.197,b,.111,.259,steel)
  for(let i=0;i<count;i++){
    const x=u+b*((i+.5)/count-.5),z=v+(i%2?.241:-.162)
    const col=[rust,patina,amber][i]
    const rear=[x-.562,.34,z],front=[x+.562,.34,z],crank=[x-.092,.289,z]
    const seat=[x-.266,.801,z],head=[x+.336,.782,z]
    for(const a of [rear,front]){
      wheel(a[0],.34,z,1,1,1,rubber)
      for(let j=0;j<6;j++)trim(a[0],.34,z,.59,.013,.013,zinc,j*PI/6)
      trim(a[0],.34,z,.082,.082,.153,steel)
    }
    for(const [a,c] of [[rear,seat],[rear,crank],[seat,crank],[crank,head],[seat,head],[front,head]])
      beam(a,c,.043,col)
    beam(seat,[x-.313,.926,z],.04,steel)
    trim(x-.31,.94,z,.246,.069,.121,rubber)
    beam(head,[x+.308,.993,z],.039,steel)
    trim(x+.308,1,z,.034,.039,.53,rubber)
    trim(x-.091,.278,z,.103,.104,.29,steel)
    trim(x-.58,.231,v+.21,.156,.461,.093,zinc)
  }
}

function tank(k,p){
  const {tank,trim,box}=k
  const {u,v,height:h,width:b}=p
  tank(u,.149,v,b,.426,b,0x8d785f)
  tank(u,h*.496,v,b-.453,h-.484,b-.453,0xcac3ab)
  tank(u,h-.138,v,b-.672,.292,b-.672,zinc)
  for(const y of [.612,h*.341,h*.669,h-.491])
    tank(u,y,v,b-.384,.135,b-.384,steel)
  const edge=u+b*.5-.138
  for(const s of sides)box(edge,h*.5,v+s*.284,.052,h+.14,.063,iron)
  for(let i=.396;i<h;i+=.321)trim(edge,i,v,.078,.044,.604,steel)
  box(u,h+.235,v,.847,.592,.879,shade)
}

function church(l,k,p){
  const {u,front:f,width:b,depth:d,height:h,part}=p
  const {box,trim,arch,spire}=k
  shell(k,p,limestone)
  if(part==='vestry'){
    pitched(k,p,0x705445,1.301,true)
    windowBay(k,u,1.65,f,b*.45,1.526,dusk)
  }else if(part==='belfry'){
    spire(u,h+4.51,p.v,5.02,9.314,5.02,0x596563)
    box(u,h,p.v,4.847,.416,4.847,umber)
    box(u,h+9.77,p.v,.112,2.171,.109,iron)
    box(u,h+10.19,p.v,1.141,.119,.118,iron)
    for(let i=0;i<4;i++){
      const a=i*PI*.5
      arch(u+sin(a)*2.266,h-3.848,p.v-cos(a)*2.266,1.786,3.046,.101,shade,0,0,-a)
      for(let j=0;j<5;j++)trim(u+sin(a)*2.32,h-3.575+j*.407,p.v-cos(a)*2.32,1.477,.148,.094,oak,0,0,-a)
    }
    for(const s of sides)box(u+s*(b*.5-.146),h*.5,f-.093,.302,h,.24,plaster)
    arch(u,0,f-.097,2.541,3.11,.218,umber)
    door(k,u,f-.163,0x8e5337,true)
    nameboard(k,u,3.902,f,4.237,.666,0x573c32)
    k.tank(u,6.092,f-.069,1.93,.157,1.93,patina,0,PI/2)
    for(let i=0;i<4;i++)trim(u,6.092,f-.168,1.823,.075,.094,limestone,i*PI/4)
  }else{
    pitched(k,p,0x7d5140,4.249)
    for(const s of sides){
      for(let i=0;i<5;i++){
        const z=f+(i+.5)*d/5
        arch(u+s*(b*.5+.036),1.758,z,1.365,3.747,.141,i%2?0x576d80:0x7a5a56,0,0,PI/2)
        trim(u+s*(b*.5+.121),3.122,z,.113,2.923,.071,plaster)
        trim(u+s*(b*.5+.121),3.82,z,.111,.091,1.306,plaster)
        trim(u+s*(b*.5+.103),1.72,z,.493,.147,1.584,limestone)
      }
      for(let i=0;i<6;i++)box(u+s*b*.5,2.962,f+.214+(d-.428)*i/5,.635,5.924,.431,0xbdac91)
    }
    arch(u,1.521,p.back+.035,2.314,4.388,.187,dusk)
  }
}

function school(l,k,p){
  const {u,v,front:f,back,width:b,depth:d,height:h,part}=p
  const {box,trim,pane}=k
  shell(k,p,part==='gym'?0xba976f:0xa76b53)
  box(u,h+.05,v,b+.439,.51,d+.493,limestone)
  box(u,h+.32,v,b-.33,.078,d-.312,0x70665c)
  const n=part==='school'?2:1
  for(let i=0;i<n;i++){
    const y=part==='gym'?5.668:1.805+3.592*i
    if(i===0&&n===2){
      windowBay(k,-5.131,y,f,22.481,1.63,dusk)
      windowBay(k,13.69,y,f,4.921,1.63,dusk)
    }else windowBay(k,u,y,f,b-3.1,1.612,tints[i])
    windowBay(k,u,y,back,b-3.1,1.612,dusk,0,true)
    for(const s of sides)windowBay(k,u+s*b*.5,y,v,d*.74,1.612,dusk,s)
  }
  if(part==='school'){
    const x=l.doorU
    door(k,x,f,patina,true)
    box(x,3.216,f-.613,6.326,.297,1.582,patina)
    nameboard(k,x,3.904,f-1.228,8.43,1.078,0x26473e)
    for(let i=0;i<=6;i++)box(u+(i-3)*5.842,3.597,f-.079,.252,7.194,.291,plaster)
    const court=l.paving.find(q=>q.kind==='court-sport')
    for(const s of sides){
      trim(court.u,.005,court.v+s*6.18,19.28,.011,.103,chalk)
      trim(court.u+s*9.59,.005,court.v,.103,.011,12.441,chalk)
      for(const j of sides)trim(court.u+s*7.006,.005,court.v+j*2.046,5.21,.011,.098,chalk)
      trim(court.u+s*4.45,.005,court.v,.094,.011,4.186,chalk)
    }
    trim(court.u,.005,court.v,.098,.011,12.44,chalk)
    for(let i=0;i<20;i++){
      const a=i*PI/10
      trim(court.u+1.771*cos(a),.006,court.v+1.771*sin(a),.1,.012,.573,chalk,0,0,-a)
    }
  }else if(part==='gym'){
    box(u,1.373,f-.073,3.68,2.746,.159,patina)
    pane(u,1.97,f-.166,3.332,.439,.074,dusk)
  }
}

function headframe(k,p){
  const {box,beam,trim,pane,tank}=k
  const {u,v,width:b,depth:d,height:h}=p
  box(u,1.875,v,b,3.86,d,0xa86b4c)
  function leg(s,j,y){return [u+s*(b*.483-y*.133),y,v+j*(d*.483-y*.133)]}
  for(const s of sides)for(const j of sides){
    beam(leg(s,j,3.55),leg(s,j,h),.477,0x6b4031,box)
    for(let i=0;i<3;i++){
      const a=3.81+i*4.416
      beam(leg(s,j,a),leg(-s,j,a+4.416),.196,0x764737,box)
      beam(leg(s,j,a),leg(s,-j,a+4.416),.193,0x895441,box)
    }
  }
  for(let i=0;i<3;i++)box(u,3.81+i*4.416,v,b-i*1.174,.247,d-i*1.174,steel)
  box(u,h-1.583,v,5.721,3.345,5.728,rust)
  k.gable(u,h+.09,v,6.14,1.463,6.16,zinc)
  for(const s of sides){
    pane(u,h-1.423,v+s*2.886,4.017,1.142,.11,dusk)
    tank(u+s*2.987,h-1.583,v,2.283,.316,2.283,iron,PI*.5)
    for(let i=0;i<5;i++)trim(u+s*3.165,h-1.583,v,.142,.134,2.169,amber,0,i*PI/5)
  }
}

function conveyor(k,from,to,width){
  const {beam,box}=k
  const x=to[0]-from[0],y=to[1]-from[1],z=to[2]-from[2]
  const yaw=atan2(-z,x),length=hypot(x,y,z)
  const at=(t,v,h)=>[from[0]+t*x+sin(yaw)*v,from[1]+y*t+h,from[2]+t*z+cos(yaw)*v]
  box(...at(.5,0,0),length,.267,width,steel,atan2(y,hypot(x,z)),0,yaw)
  const n=round(length/2.916)
  for(const s of sides){
    const v=width*.486*s
    beam(at(0,v,1.277),at(1,v,1.277),.142,0xb56538,box)
    for(let i=0;i<n;i++){
      beam(at(i/n,v,.126),at(i/n,v,1.277),.088,iron)
      beam(at(i/n,v,i%2?1.277:.12),at((i+1)/n,v,i%2?.12:1.277),.124,rust,box)
    }
  }
}

function works(k){
  for(const s of sides)k.box(-10.59,.062,10.53+s*.86,15.89,.119,.121,steel)
  for(let i=0;i<18;i++)k.trim(-18.185+i*.885,.027,10.53,.243,.06,2.51,umber)
  conveyor(k,[-23.39,15.58,48.346],[2.71,9.311,63.13],2.161)
  conveyor(k,[15.791,11.45,59.42],[15.791,18.353,47.657],1.82)
  conveyor(k,[6.521,8.452,73.11],[-1.36,5.912,92.657],2.231)
}

export { profile, grounds, windowBay, door, pitched, cottage, bicycles, tank, church, school, headframe, conveyor, works }
