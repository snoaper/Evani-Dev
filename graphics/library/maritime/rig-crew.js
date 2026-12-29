// Where the men stand, what they do there and what they wear. The generator
// calls crew() beside each fitting, settleCrew() plants every man on real
// plating, and packCrew() writes the stream deck-crew.js draws. Positions are
// hull metres like the mesh. A man at a mounting carries its joint and trains
// with it. They stand for a crew and are never a roster of the real men.
// Dress is representative for the navy, the season and the latitude.
const {cos,sin,PI,hypot,min,max,floor,abs,round}=Math
export const Role=Object.freeze({
  watch:0,lookout:1,talker:2,wheel:3,clip:4,shell:5,shoulder:6,tube:7,charge:8,lamp:9,
  halyard:10,hose:11,walk:12,rest:13,rail:14,work:15,push:16,helm:17,bearing:18,paddles:19
})
// When a station is manned. The renderer hides the rest without a redraw.
export const Need=Object.freeze({always:0,action:1,cruise:2,rescue:3,fire:4,calm:5,gun:6})
export const CREW_LIMIT=255,CREW_STRIDE=32,CREW_BINS=8

// ---- Dress ----------------------------------------------------------------
// Linear colours. Rows: coat + length of skirt, trousers + flare (below zero
// for shorts), headgear + pattern, lifejacket + bulk.
const rgb=(r,g,b)=>[r,g,b].map(v=>{v/=255;return v<.04045?v/12.92:((v+.055)/1.055)**2.4})
const cloth={
  chambray:rgb(118,137,160),denim:rgb(47,57,80),blues:rgb(29,33,47),kapok:rgb(98,107,112),
  khaki:rgb(163,144,104),jungle:rgb(84,81,60),duffel:rgb(168,143,104),overall:rgb(62,72,94),
  oilskin:rgb(33,34,33),white:rgb(214,211,199),flash:rgb(202,197,182),serge:rgb(34,38,52),
  leather:rgb(92,95,85),drill:rgb(122,126,117),rifle:rgb(112,104,72),olive:rgb(88,91,66),
  jersey:rgb(39,45,60),tweed:rgb(95,84,70),yellow:rgb(196,158,52),red:rgb(142,42,36),
  green:rgb(58,98,66),blue:rgb(52,84,132),orange:rgb(186,96,44),grey:rgb(112,119,122),
  haze:rgb(84,95,110),steelhat:rgb(92,98,96),bronze:rgb(80,83,66),rust:rgb(116,74,52)
}
export const Hat=Object.freeze({
  none:0,brodie:1,pot:2,stahl:3,type90:4,adrian:5,round:6,peak:7,dixie:8,knit:9,hood:10,field:11,talker:12,helmetCloth:13
})
const outfits=[]
const outfit=(coat,skirt,legs,flare,hat,pattern,vest=null,bulk=0,extra={})=>
  outfits.push({coat:cloth[coat],skirt,legs:cloth[legs],flare,hat:cloth[hat],pattern,vest:cloth[vest??coat],bulk,...extra})-1
export const Kit=Object.freeze({
  usGun:outfit('chambray',0,'denim',.8,'haze',Hat.pot,'kapok',1),
  usDeck:outfit('chambray',0,'denim',.8,'haze',Hat.pot,'haze',.35),
  usOfficer:outfit('khaki',0,'khaki',.3,'haze',Hat.pot,'kapok',.8),
  usCap:outfit('khaki',0,'khaki',.3,'khaki',Hat.peak),
  usWork:outfit('chambray',0,'denim',.8,'white',Hat.dixie),
  usCold:outfit('jungle',.14,'denim',.7,'blues',Hat.knit),
  usColdGun:outfit('jungle',.14,'denim',.7,'haze',Hat.pot,'kapok',1),
  usTalker:outfit('chambray',0,'denim',.8,'haze',Hat.talker,'kapok',1),
  usSub:outfit('chambray',0,'denim',.7,'blues',Hat.field),
  deckBlue:outfit('blue',0,'denim',.7,'blue',Hat.helmetCloth),
  deckYellow:outfit('yellow',0,'denim',.7,'yellow',Hat.helmetCloth),
  deckGreen:outfit('green',0,'denim',.7,'green',Hat.helmetCloth),
  deckRed:outfit('red',0,'denim',.7,'red',Hat.helmetCloth),
  gbGun:outfit('overall',0,'overall',.6,'grey',Hat.brodie,'serge',.45,{hood:1,gloves:1}),
  gbDuffel:outfit('duffel',.52,'serge',.8,'serge',Hat.peak),
  gbHood:outfit('duffel',.52,'serge',.8,'duffel',Hat.hood),
  gbOilskin:outfit('oilskin',.66,'oilskin',.7,'grey',Hat.brodie,'serge',.35),
  gbRating:outfit('serge',0,'serge',1.2,'serge',Hat.round,'serge',.4),
  gbTropicGun:outfit('white',0,'white',-1,'grey',Hat.brodie,'serge',.45,{hood:1}),
  gbTropic:outfit('white',0,'white',-1,'white',Hat.peak),
  gbKnit:outfit('jersey',.1,'serge',.9,'serge',Hat.knit,'serge',.4),
  deGun:outfit('drill',.1,'drill',.5,'steelhat',Hat.stahl,'olive',.5),
  deLeather:outfit('leather',.46,'leather',.6,'serge',Hat.field),
  deCommander:outfit('leather',.46,'leather',.6,'white',Hat.peak),
  dePea:outfit('serge',.24,'serge',1,'serge',Hat.round),
  deOfficer:outfit('serge',.5,'serge',.4,'serge',Hat.peak),
  jpGun:outfit('rifle',.12,'rifle',.35,'bronze',Hat.type90,'olive',.7),
  jpField:outfit('rifle',.12,'rifle',.35,'rifle',Hat.field),
  jpWork:outfit('white',.1,'white',.6,'white',Hat.field),
  jpOfficer:outfit('olive',.14,'olive',.3,'olive',Hat.field),
  itGun:outfit('drill',.1,'drill',.6,'steelhat',Hat.adrian,'olive',.4),
  itSub:outfit('overall',0,'overall',.6,'serge',Hat.field),
  frGun:outfit('overall',0,'overall',.6,'haze',Hat.adrian,'serge',.4),
  frRating:outfit('serge',0,'serge',1.1,'white',Hat.round),
  mnJersey:outfit('jersey',0,'tweed',.6,'tweed',Hat.field),
  mnCoat:outfit('tweed',.4,'serge',.6,'serge',Hat.knit),
  mnDuffel:outfit('duffel',.5,'serge',.7,'serge',Hat.peak),
  mnVest:outfit('jersey',0,'denim',.6,'jersey',Hat.knit,'orange',.9),
  jpMerchant:outfit('rifle',.08,'rifle',.5,'rifle',Hat.field)
})
export const OUTFITS=outfits.length
export function kitTable(out,offset){
  for(const [i,k] of outfits.entries()){
    const at=offset+i*16
    out.set([...k.coat,k.skirt,...k.legs,k.flare,...k.hat,k.pattern+(k.hood?32:0)+(k.gloves?64:0),...k.vest,k.bulk],at)
  }
}
// Eight rings from the brim upward: radius, height over the middle of the
// skull, shift forward and the depth of a peak. Metres.
const pot=[[.127,-.004,.004,.022],[.127,.012,.003,.009],[.121,.052,0,0],[.112,.088,0,0],[.092,.124,0,0],[.064,.146,0,0],[.03,.158,0,0],[.002,.16,0,0]]
export const hats=[
  /* none   */[[.089,-.03,-.012,-.014],[.092,.0,-.01,-.012],[.091,.04,-.008,-.006],[.084,.075,-.006,0],[.067,.101,-.004,0],[.045,.114,-.002,0],[.02,.12,0,0],[.001,.121,0,0]],
  /* brodie */[[.104,.03,0,0],[.152,.027,0,.008],[.15,.038,0,.007],[.113,.052,0,0],[.106,.086,0,0],[.088,.119,0,0],[.052,.138,0,0],[.001,.143,0,0]],
  /* pot    */pot,
  /* stahl  */[[.138,-.036,-.008,.012],[.132,-.006,-.004,.012],[.118,.02,0,0],[.115,.06,0,0],[.104,.097,0,0],[.078,.127,0,0],[.038,.145,0,0],[.001,.148,0,0]],
  /* type90 */[[.134,.0,0,.006],[.124,.016,0,0],[.117,.05,0,0],[.108,.084,0,0],[.089,.115,0,0],[.06,.135,0,0],[.028,.146,0,0],[.001,.148,0,0]],
  /* adrian */[[.106,.02,0,0],[.138,.012,0,.022],[.119,.03,0,0],[.112,.066,0,0],[.097,.102,0,0],[.068,.129,0,0],[.03,.148,0,0],[.001,.152,0,0]],
  /* round  */[[.096,.03,0,0],[.097,.074,0,0],[.107,.08,0,0],[.131,.094,-.004,0],[.13,.104,-.006,0],[.09,.111,-.006,0],[.045,.113,-.004,0],[.001,.114,-.004,0]],
  /* peak   */[[.094,.028,0,.062],[.095,.034,0,.01],[.097,.07,0,0],[.128,.094,.002,.012],[.127,.107,0,.008],[.088,.116,-.002,0],[.045,.12,-.002,0],[.001,.121,-.002,0]],
  /* dixie  */[[.096,.024,0,0],[.112,.028,0,0],[.122,.078,0,0],[.112,.081,0,0],[.097,.05,0,0],[.09,.096,0,0],[.056,.12,0,0],[.001,.126,0,0]],
  /* knit   */[[.098,.012,-.004,-.008],[.101,.022,-.004,-.006],[.1,.05,-.003,0],[.098,.076,-.002,0],[.087,.104,0,0],[.062,.127,0,0],[.03,.139,0,0],[.001,.142,0,0]],
  /* hood   */[[.13,-.15,-.03,-.03],[.118,-.09,-.026,-.034],[.121,-.03,-.022,-.026],[.122,.03,-.016,-.006],[.113,.082,-.014,0],[.085,.123,-.018,0],[.042,.146,-.024,0],[.001,.152,-.028,0]],
  /* field  */[[.095,.026,0,.05],[.096,.033,0,.008],[.098,.066,0,0],[.103,.09,0,0],[.1,.106,0,0],[.075,.116,0,0],[.036,.12,0,0],[.001,.121,0,0]],
  /* talker */pot.map(([r,z,x,p])=>[r*1.2,z*1.08+.006,x-.004,p]),
  /* cloth  */[[.1,-.06,-.02,-.03],[.099,-.02,-.014,-.02],[.098,.02,-.008,-.004],[.095,.06,-.004,0],[.083,.092,0,0],[.058,.114,0,0],[.028,.124,0,0],[.001,.126,0,0]]
]
export function hatTable(out,offset){
  for(const [i,rings] of hats.entries())for(const [j,r] of rings.entries())out.set(r,offset+(i*8+j)*4)
}

const allied=['GB','NO','CA','AU','NL']
// What to wear for this day and latitude. Null dresses for a mild day.
export function season(when){
  if(!when)return {warm:false,cold:false,action:true}
  const month=new Date(when.epoch).getUTCMonth(),lat=abs(when.lat)
  const summer=when.lat<0?month<3||month>10:month>3&&month<10
  return {warm:lat<26||lat<41&&summer&&month!==9,cold:lat>64||lat>47&&!summer||lat>40&&(month<2||month===11),action:true}
}
// One outfit for this duty in this navy, in the season and latitude of the
// watch. Men on one ship were never dressed alike, so draw by weight.
export function dressFor(ship,role,roll,{warm=false,cold=false,action=true}={}){
  const {nation,kind}=ship
  const K=Kit,pick=(...list)=>list[min(list.length-1,floor(roll*list.length))]
  const guns=[Role.wheel,Role.clip,Role.shell,Role.shoulder,Role.tube,Role.charge,Role.hose].includes(role)
  const bridge=[Role.helm,Role.bearing].includes(role)||role===Role.watch&&roll<.3
  const merchant=['cargo','tanker','trawler','boat'].includes(kind)
  if(merchant&&!guns)return nation==='JP'?K.jpMerchant:pick(K.mnJersey,K.mnCoat,K.mnDuffel,K.mnVest,K.mnJersey)
  if(role===Role.push||role===Role.paddles)return nation==='US'?
    role===Role.paddles?K.deckYellow:pick(K.deckBlue,K.deckBlue,K.deckGreen,K.deckBlue,K.deckRed,K.deckYellow):pick(K.jpWork,K.jpField)
  if(nation==='US'){
    // Submariners wore neither helmets nor white hats on a night bridge.
    if(kind==='submarine')return cold?K.usCold:pick(K.usSub,K.usSub,bridge||role===Role.watch?K.usCap:K.usSub)
    if(role===Role.talker)return cold?K.usColdGun:K.usTalker
    if(guns)return cold?K.usColdGun:pick(K.usGun,K.usGun,K.usDeck)
    if(bridge)return cold?pick(K.usColdGun,K.usCold):action?K.usOfficer:K.usCap
    if(!action)return cold?K.usCold:K.usWork
    return cold?pick(K.usCold,K.usColdGun):pick(K.usDeck,K.usGun,K.usDeck,K.usWork)
  }
  if(allied.includes(nation)){
    if(guns)return warm?K.gbTropicGun:kind==='submarine'?K.gbKnit:pick(K.gbGun,K.gbGun,K.gbGun,cold?K.gbOilskin:K.gbGun)
    if(warm)return pick(K.gbTropic,K.gbTropicGun,K.gbTropic)
    if(bridge)return pick(K.gbDuffel,K.gbDuffel,K.gbHood)
    return cold?pick(K.gbHood,K.gbDuffel,K.gbOilskin,K.gbKnit):pick(K.gbKnit,K.gbRating,K.gbDuffel,K.gbGun)
  }
  if(nation==='DE'){
    if(kind==='submarine')return role===Role.watch&&roll<.12?K.deCommander:pick(K.deLeather,K.deLeather,K.dePea)
    if(guns)return K.deGun
    return bridge?pick(K.deOfficer,K.deOfficer,K.dePea):pick(K.dePea,K.deGun,K.dePea,K.deLeather)
  }
  if(nation==='JP'){
    if(kind==='submarine')return pick(K.jpField,K.jpWork,K.jpField)
    if(guns)return pick(K.jpGun,K.jpGun,K.jpField)
    return bridge?pick(K.jpOfficer,K.jpField):action?pick(K.jpGun,K.jpField,K.jpField):pick(K.jpWork,K.jpField)
  }
  if(nation==='IT')return kind==='submarine'?pick(K.itSub,K.itSub,K.dePea):guns?K.itGun:K.itSub
  if(nation==='FR')return guns?K.frGun:pick(K.frRating,K.frGun)
  return pick(K.mnJersey,K.mnCoat,K.mnDuffel)
}

// ---- Stations -------------------------------------------------------------
// reach and height place the thing a man's hands are on, in metres ahead of
// him and above his boots. seat is a saddle height, path a length to walk.
export function crew(b,role,x,y,z,facing=0,o={}){
  if(!b.crew||b.crew.length>=400)return
  let joint=o.joint??b.joint??0
  while(joint&&!['gun','tube'].includes(b.rig[joint-1].type))joint=b.rig[joint-1].parent??0
  const t=b.tr
  if(t){
    const u=x*t.cos-y*t.sin,v=x*t.sin+y*t.cos
    x=t.x+u;y=t.y+v;z=t.z+z*t.s;facing+=Math.atan2(t.sin,t.cos)
  }
  b.crew.push({role,x,y,z,facing,joint,need:o.need??Need.always,seat:o.seat??0,reach:o.reach??0,
    height:o.height??0,span:o.span??0,path:o.path??0,rank:o.rank??1,fixed:!!o.fixed,zone:o.zone??0,kit:o.kit??-1})
}

const LINE=12,CLOTH=7
// Put every man on the plating under his boots. A man whose body would pass
// through steel is moved to the nearest clear spot on the same deck, or left
// out. Cost follows the triangles close to a station, not the whole ship.
export function settleCrew(b,v,idx){
  const men=b.crew
  if(!men?.length)return []
  const reach=1.7,cells=new Map(),near=men.map(()=>[])
  const key=(i,j)=>(i+2048)*4096+j+2048
  for(const [n,m] of men.entries()){
    const span=reach+abs(m.path)*.5
    for(let i=floor(m.x-span);i<=floor(m.x+span);i++)for(let j=floor(m.y-span);j<=floor(m.y+span);j++){
      const k=key(i,j)
      let list=cells.get(k)
      if(!list)cells.set(k,list=[])
      list.push(n)
    }
  }
  let mark=0
  const seen=new Int32Array(men.length)
  let x0=Infinity,x1=-Infinity
  for(const m of men){x0=min(x0,m.x-reach-abs(m.path));x1=max(x1,m.x+reach+abs(m.path))}
  for(let t=0;t<idx.length;t+=3){
    const a=idx[t]*12,c=idx[t+1]*12,d=idx[t+2]*12,tag=v[a+11]
    if(tag>=32768)continue
    const finish=tag&255
    if(finish===LINE||finish===CLOTH)continue
    const minX=min(v[a],v[c],v[d]),maxX=max(v[a],v[c],v[d])
    if(maxX<x0||minX>x1)continue
    const minY=min(v[a+1],v[c+1],v[d+1]),maxY=max(v[a+1],v[c+1],v[d+1])
    const minZ=min(v[a+2],v[c+2],v[d+2]),maxZ=max(v[a+2],v[c+2],v[d+2])
    mark++
    for(let i=floor(minX);i<=floor(maxX);i++)for(let j=floor(minY);j<=floor(maxY);j++){
      const list=cells.get(key(i,j))
      if(!list)continue
      for(const n of list){
        if(seen[n]===mark)continue
        seen[n]=mark
        const m=men[n]
        if(maxZ<m.z-1.1||minZ>m.z+1.9)continue
        near[n].push(a,c,d)
      }
    }
  }
  const spot={deck:0,free:true}
  function probe(list,m,x,y){
    let deck=-Infinity
    for(let t=0;t<list.length;t+=3){
      const a=list[t],c=list[t+1],d=list[t+2]
      const ax=v[a]-x,ay=v[a+1]-y,cx=v[c]-x,cy=v[c+1]-y,dx=v[d]-x,dy=v[d+1]-y
      const u=cx*dy-cy*dx,w=dx*ay-dy*ax,q=ax*cy-ay*cx,sum=u+w+q
      if(abs(sum)<1e-7||u*sum<0||w*sum<0||q*sum<0)continue
      const z=(u*v[a+2]+w*v[c+2]+q*v[d+2])/sum
      if(z<=m.z+.42&&z>deck)deck=z
    }
    spot.deck=deck;spot.free=deck>m.z-.75
    if(!spot.free)return spot
    const lo=deck+.3,hi=deck+1.62,r=.17,own=m.joint
    for(let t=0;t<list.length;t+=3){
      const a=list[t],c=list[t+1],d=list[t+2]
      if(own&&((v[a+11]>>8)&127)>0)continue
      if(max(v[a+2],v[c+2],v[d+2])<lo||min(v[a+2],v[c+2],v[d+2])>hi)continue
      if(gap(v[a]-x,v[a+1]-y,v[c]-x,v[c+1]-y)<r||gap(v[c]-x,v[c+1]-y,v[d]-x,v[d+1]-y)<r||
        gap(v[d]-x,v[d+1]-y,v[a]-x,v[a+1]-y)<r){spot.free=false;return spot}
      const s1=(v[a]-x)*(v[c+1]-y)-(v[a+1]-y)*(v[c]-x),s2=(v[c]-x)*(v[d+1]-y)-(v[c+1]-y)*(v[d]-x),s3=(v[d]-x)*(v[a+1]-y)-(v[d+1]-y)*(v[a]-x)
      if((s1>0&&s2>0&&s3>0)||(s1<0&&s2<0&&s3<0)){
        const z=(v[a+2]+v[c+2]+v[d+2])/3
        if(z>lo&&z<hi){spot.free=false;return spot}
      }
    }
    return spot
  }
  const placed=[]
  for(const [n,m] of men.entries()){
    const list=near[n]
    if(m.fixed){
      // His place is set by the mounting. He needs a floor there and stands
      // on it, unless he sits.
      const {deck}=probe(list,m,m.x,m.y)
      if(deck<m.z-.72)continue
      if(!m.seat&&abs(deck-m.z)<.45)m.z=deck
      placed.push(m)
      continue
    }
    let ok=probe(list,m,m.x,m.y).free,deck=spot.deck
    if(!ok&&!m.joint)search:for(const r of [.3,.6,.95])for(let k=0;k<8;k++){
      const x=m.x+r*cos(k*PI/4),y=m.y+r*sin(k*PI/4)
      if(probe(list,m,x,y).free){m.x=x;m.y=y;deck=spot.deck;ok=true;break search}
    }
    if(!ok&&m.joint&&deck>m.z-.75)ok=true
    if(!ok||placed.some(q=>q.joint===m.joint&&abs(q.z-m.z)<.8&&hypot(q.x-m.x,q.y-m.y)<.42))continue
    m.z=deck
    if(m.path){
      // Keep the part of a beat that stays level and clear of steel. The step
      // is shorter than a man is wide, so he cannot stride through a bulkhead.
      const c=cos(m.facing),s=sin(m.facing)
      let a=0,z=0
      for(const sign of [-1,1])for(let q=.3;q<=m.path*.5;q+=.3){
        const x=m.x+c*q*sign,y=m.y+s*q*sign
        if(!probe(list,m,x,y).free||abs(spot.deck-deck)>.16)break
        if(sign<0)a=q;else z=q
      }
      m.x+=c*(z-a)*.5;m.y+=s*(z-a)*.5;m.path=a+z
      if(m.path<2.4){m.role=Role.watch;m.path=0}
    }
    placed.push(m)
  }
  return placed
}
function gap(ax,ay,bx,by){
  const dx=bx-ax,dy=by-ay,l=dx*dx+dy*dy
  const t=l>1e-9?max(0,min(1,-(ax*dx+ay*dy)/l)):0
  return hypot(ax+t*dx,ay+t*dy)
}

const half=new Float32Array(1),bits=new Uint32Array(half.buffer)
// IEEE half, enough for metres on a deck. Values here are finite and small.
export function toHalf(value){
  half[0]=value
  const f=bits[0],sign=f>>>16&0x8000,e=(f>>>23&255)-112
  if(e<=0)return sign
  return e>30?sign|0x7bff:sign|e<<10|f>>>13&0x3ff
}
// 32 bytes a man, fore to aft. The renderer adds the ship's row in place.
export function packCrew(ship,men,weather){
  const list=men.slice().sort((a,b)=>b.x-a.x).slice(0,CREW_LIMIT)
  const n=list.length
  const data=new ArrayBuffer(n*CREW_STRIDE),f=new Float32Array(data),u=new Uint32Array(data)
  const bins=new Uint16Array(CREW_BINS+1),L=ship.length
  let seed=2166136261
  for(const c of ship.key??'')seed=Math.imul(seed^c.charCodeAt(0),16777619)>>>0
  const roll=()=>{seed=(Math.imul(1664525,seed)+1013904223)>>>0;return seed/4294967296}
  for(const [i,m] of list.entries()){
    const at=i*8,dress=m.kit>=0?m.kit:dressFor(ship,m.role,roll(),weather)
    f[at]=m.x;f[at+1]=m.y;f[at+2]=m.z;f[at+3]=m.facing
    u[at+4]=(m.joint<<7|m.role<<14|dress<<19|m.need<<25|(m.joint?1:0)<<28)>>>0
    u[at+5]=(floor(roll()*65535)|m.zone<<16|round(max(0,min(1,m.rank))*255)<<24)>>>0
    u[at+6]=(toHalf(m.seat)|toHalf(m.reach)<<16)>>>0
    u[at+7]=(toHalf(m.path||m.height)|toHalf(m.span)<<16)>>>0
    const bin=min(CREW_BINS-1,max(0,floor((.5-m.x/L)*CREW_BINS)))
    for(let k=bin+1;k<=CREW_BINS;k++)bins[k]=i+1
  }
  return {data:u,count:n,bins}
}

