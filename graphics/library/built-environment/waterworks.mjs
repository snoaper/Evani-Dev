const {sin,cos,min,PI}=Math

const brass=0xb98b51,iron=0x3b4443,shadow=0x293031,teal=0x34716c

const limestone=0xd5b895,cream=0xf2dfbf,white=0xe6dfcd

function rescueRing(kit,x,y,z){
  const at=(i,j)=>{
    const a=i*PI/12,b=j*PI/3
    const r=.379+.095*cos(b)
    return [x+r*cos(a),y+r*sin(a),z+.095*sin(b)]
  }
  for(let i=0;i<24;i++)for(let j=0;j<6;j++){
    const colour=i%6<2?0xf4e8cf:0xe55024
    kit.pebble(at(i,j),at(i+1,j),at(i+1,j+1),at(i,j+1),colour,.85+.19*cos(j*PI/3))
  }
}

function launch(kit,x,z,paint,direction){
  const point=(u,y,v)=>[x+u*direction,y,z+v]
  const box=(u,y,v,w,h,d,colour)=>kit.box(x+u*direction,y,z+v,w,h,d,colour)
  const lines=[[-4.1,1.06],[-2.86,1.25],[1.1,1.32],[2.65,1.07],[3.8,.5],[4.6,.04]]
  const courses=[[-1.08,.44,0x322e30],[-.55,.84,paint],[-.19,.966,0xe5dcc7],
    [.093,1,0x292d30],[.175,1.01,0xddd2b7],[.277,.967,white]]
  const p=(i,j,side)=>{
    const [u,width]=lines[i],[y,ratio]=courses[j]
    return point(u,y+.037*min(7,Math.max(0,u-1)**2),side*width*ratio)
  }
  for(let i=1;i<lines.length;i++){
    for(let j=1;j<courses.length;j++)for(const s of [-1,1]){
      kit.face(p(i-1,j-1,s),p(i,j-1,s),p(i,j,s),p(i-1,j,s),courses[j-1][2],.87+.084*s)
    }
    kit.face(p(i-1,5,-1),p(i-1,5,1),p(i,5,1),p(i,5,-1),i<3?0x9f927c:white)
  }
  for(let j=1;j<courses.length;j++)for(const i of [0,5]){
    kit.face(p(i,j-1,-1),p(i,j-1,1),p(i,j,1),p(i,j,-1),courses[j-1][2])
  }
  box(.31,.615,0,2.25,.69,1.93,white)
  box(.28,1.22,0,2.06,.648,1.82,0x305354)
  for(const side of [-1,1]){
    for(const u of [-.733,.177,1.265])box(u,1.23,side*.916,.057,.697,.077,cream)
    box(-2.36,.501,side*.92,1.92,.413,.346,paint)
    box(-2.36,.719,side*.92,1.94,.09,.374,0xf3e6cd)
    for(const u of [-3.47,2.72])box(u,.42,side*.928,.287,.08,.061,iron)
  }
  box(.28,1.61,0,2.37,.147,2.012,white)
  box(.04,1.737,0,.527,.11,.379,paint)
  box(-4.253,.03,0,.652,.729,.56,iron)
  box(-4.394,-.421,0,.275,.671,.323,shadow)
  box(-4.253,.214,0,.665,.077,.577,0xb8b9ac)
  // Taut mooring lines terminate at the jetty edge.
  const side=z<370?1:-1
  for(const u of [-3.47,2.72]){
    const end=side*(Math.abs(370-z)-2.94)
    const q=(a,b)=>point(u+a,.42-b*.329,side*.928+(end-side*.928)*b)
    kit.pebble(q(-.022,0),q(.022,0),q(.022,1),q(-.022,1),0xd9bd92)
  }
}

function intake(kit,x,z,top,r){
  const courses=[
    [-3.85,1.04,0x9e7f65],[-.56,1.03,0x6f5c4d],[-.22,1,0x96775e],
    [.085,1,0xc4a581],[.34,.96,0xe1c39d],[top-4.18,.89,0x8b705a],
    [top-3.95,1.015,0x665747],[top-3.61,1.04,0xdfc095],[top-3.34,.881,teal],
    [top-1.71,.878,0x745839],[top-1.53,1,0xc09b72],[top-1.25,1,cream],
    [top-.96,.866,brass],[top-.82,.73,teal],[top-.34,.64,0x355752],[top,.57],
  ]
  const at=(i,y,scale)=>{
    const a=(i+.5)*PI/6
    return [x+cos(a)*r*scale,y,z+sin(a)*r*scale]
  }
  for(let i=0;i<12;i++){
    for(let j=1;j<courses.length;j++){
      const [a,b,colour]=courses[j-1],[c,d]=courses[j]
      kit.face(at(i,a,b),at(i,c,d),at(i+1,c,d),at(i+1,a,b),colour,.974+.063*cos(i*2.18))
    }
    for(const [base,peak,start,end,colour] of [
      [.342,top-4.18,.978,.913,0xe8c99d],[top-3.36,top-1.71,.906,.905,cream],
    ]){
      const low=at(i-.075,base,start),high=at(i-.075,peak,end)
      const u=at(i+.075,base,start),v=at(i+.075,peak,end)
      kit.face(low,high,v,u,colour)
      kit.face(at(i-.075,base,start-.04),at(i-.075,peak,end-.04),high,low,0x977358)
      kit.face(u,v,at(i+.075,peak,end-.04),at(i+.075,base,start-.04),0x9a7659)
    }
  }
  for(let i=1;i<=9;i+=2)kit.face(at(0,top,.57),at(i+2,top,.57),at(i+1,top,.57),at(i,top,.57),teal)
  kit.box(x,top+.34,z,.26,.68,.26,brass)
}

export { rescueRing, launch, intake }
