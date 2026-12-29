// Hands that belong to no single fitting: repair and hose parties, the men who
// go to the rail for survivors, the watch below sunning itself and the
// messenger who never stops walking. rig-crew.js plants each on clear plating,
// so a station here is a wish and never puts a man inside a deckhouse.
import {crew,Role,Need} from './rig-crew.js'
import {sides} from './rig-linework.js'
const {PI,floor,min,max,abs}=Math

export const ZONES=12
// Damage zones run from the bow aft in six pairs, port before starboard.
export const zoneSide=k=>k%2?-1:1
export const zoneStation=(k,length)=>length*(.5-(floor(k/2)+.5)/6)

function parties(b,floorAt,{edge=1.25,repair=3,rail=6,idle=4}={}){
  const L=b.length
  const put=(role,x,y,facing,o)=>crew(b,role,x,y,floorAt(x),facing,o)
  const out=(x,s,inset=edge)=>s*max(0,b.w(x)-inset)
  for(let k=0;k<ZONES;k++){
    // Hoses come from amidships and are led toward the fire.
    const s=zoneSide(k),c=zoneStation(k,L),ahead=c>0,back=ahead?-1:1
    const x=c+back*min(4.6,L*.045),face=ahead?-.12*s:PI+.12*s
    for(let i=0;i<2;i++)put(Role.hose,x+back*i*1.15,out(x+back*i*1.15,s),face,{need:Need.fire,zone:k,rank:1-i*.1})
    if(L>150)put(Role.talker,x+back*3,out(x+back*3,s),face,{need:Need.fire,zone:k,rank:.7})
  }
  for(const s of sides){
    for(const [t,n] of [[.095,repair],[-.125,repair]])for(let i=0;i<n;i++)
      put(i===0?Role.talker:i%2?Role.rest:Role.watch,t*L-i*.95,out(t*L-i*.95,s,edge+.35*(i%2)),s*(i%2?-PI*.5:PI*.46),{need:Need.action,rank:.86-i*.09})
    for(let i=0;i<rail;i++){
      const x=(i-(rail-1)*.5)*1.55-.03*L
      put(i===1?Role.halyard:Role.rail,x,out(x,s,.62),s*PI*.5,{need:Need.rescue,rank:1-i*.05})
    }
    for(let i=0;i<idle;i++){
      const x=[.31,-.3,.05,-.4,.38,-.2][i%6]*L+s*1.4
      put([Role.rest,Role.work,Role.rest,Role.rest,Role.work,Role.watch][i%6],x,out(x,s,1.5+.5*(i%2)),s*(.4+i*.7),{need:Need.calm,rank:.9-i*.08})
    }
    put(Role.walk,-.045*L*s,out(-.045*L*s,s,1.05),0,{path:min(15,L*.12),rank:.8})
  }
}
function merchantHands(b){
  const L=b.length,put=(role,x,y,facing,o)=>crew(b,role,x,y,b.at(x),facing,o)
  for(const s of sides){
    const y=x=>s*max(0,b.w(x)-1.3)
    put(Role.walk,.2*L,y(.2*L),0,{path:min(16,.14*L),rank:.9})
    put(Role.rest,-.21*L,y(-.21*L),-s*PI*.5,{rank:.8});put(Role.rest,-.215*L-1.2,y(-.22*L),-s*PI*.4,{rank:.6})
    put(Role.lookout,.43*L,s*.9,s*.3,{rank:1})
    put(Role.work,.27*L,y(.27*L)-s*.4,s*2.1,{need:Need.calm,rank:.7})
    for(let k=0;k<ZONES;k++)if(zoneSide(k)===s){
      const c=zoneStation(k,L),back=c>0?-1:1,x=c+back*4
      for(let i=0;i<2;i++)put(Role.hose,x+back*i*1.15,y(x),c>0?0:PI,{need:Need.fire,zone:k})
    }
    for(let i=0;i<5;i++){const x=(i-2)*1.6-.02*L;put(Role.rail,x,s*(b.w(x)-.6),s*PI*.5,{need:Need.rescue,rank:1-i*.06})}
  }
}
// Handlers at a parked aircraft: one at each wing and one by the wheels.
export function planeParty(b,span,length){
  for(const s of sides)crew(b,Role.push,-.06*length,s*span*.3,0,0,{reach:.42,height:1.35,rank:s>0?.9:.55})
  crew(b,Role.rest,.02*length,span*.14,0,-PI*.5,{rank:.5})
}
function flightDeck(b){
  const L=b.length,z=b.exposedDeck+.04,W=b.beam*.36
  const put=(role,x,y,facing,o)=>crew(b,role,x,y,z,facing,o)
  for(let k=0;k<ZONES;k++){
    const s=zoneSide(k),c=zoneStation(k,L),back=c>0?-1:1,x=c+back*5
    for(let i=0;i<3;i++)put(Role.hose,x+back*i*1.2,s*W*.62,c>0?-.1*s:PI+.1*s,{need:Need.fire,zone:k})
  }
  for(let i=0;i<10;i++)put([Role.watch,Role.push,Role.rest,Role.watch,Role.walk][i%5],(.06-.028*i)*L,-W*(.52-.06*(i%3)),PI*(.5+.17*(i%4)),{path:i%5===4?12:0,reach:.4,height:1.2,rank:.95-.05*i})
  put(Role.paddles,-.468*L,W*.86,0,{need:Need.calm})
  for(const s of sides)for(let i=0;i<8;i++)put(Role.rail,(i-3.5)*1.5-.04*L,s*(W+.6),s*PI*.5,{need:Need.rescue,rank:1-i*.05})
}
// Lookouts at the shears, the officer of the deck forward and the gun crews
// who came up only for gun action.
export function manFleetBoat(b){
  const put=(role,x,y,z,facing,o)=>crew(b,role,x,y,z,facing,{fixed:true,...o})
  const top=4.405
  put(Role.lookout,12.72,.42,top,.16);put(Role.watch,12.3,-.56,top,-.2)
  put(Role.talker,11.86,.83,top,.5,{rank:.8})
  for(const s of sides)put(Role.lookout,10.83,s*.78,6.93,s*1.15,{rank:1})
  put(Role.lookout,8.2,.32,top,PI,{rank:.9})
  const gun=Need.gun
  for(const s of sides)put(Role.wheel,19.536-.75,s*.58,b.tangDeck,0,{seat:.62,reach:.4,height:.92,need:gun})
  for(const [x,y,r] of [[-1.75,.1,1],[-2.35,-.4,.9],[-2.95,.35,.8],[-3.6,-.1,.6]])put(Role.shell,19.536+x,y,b.tangDeck,0,{span:.8,need:gun,rank:r})
  for(const f of sides){
    const x=f>0?14.85:6.246
    put(Role.shoulder,x-1.05*f,0,top,f>0?0:PI,{reach:.44,height:1.42,need:gun})
    put(Role.clip,x-.35*f,.78,top,f>0?-1:PI+1,{reach:.5,height:1.5,need:gun,rank:.8})
  }
}
export function manStations(b){
  const {kind,length:L}=b
  if(!b.crew||!b.at||!b.w||L<34)return
  if(kind==='carrier'||kind==='escortCarrier')return flightDeck(b)
  if(['cargo','tanker','transport'].includes(kind))return merchantHands(b)
  if(kind==='battleship')return parties(b,b.at,{edge:1.7,repair:5,rail:9,idle:6})
  if(kind==='cruiser')return parties(b,b.at,{edge:1.35,repair:4,rail:8,idle:6})
  if(['destroyer','escort'].includes(kind))return parties(b,b.at)
  if(['tug','trawler','landing'].includes(kind)&&abs(L)>40)return parties(b,b.at,{edge:1,repair:2,rail:4,idle:3})
}
