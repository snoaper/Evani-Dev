import {SPARK} from './fx-sparks.js';
import {onShip} from './fx-ships.js';

// Anti-aircraft fire. The simulation decides the fight with a few aimed bursts. This
// fills the sky around them, as when every gun in the group fires. It is only drawn.
// Heavy bursts in a second and light mounts in use, by kind of ship.
const HEAVY={battleship:1.1,carrier:.9,cruiser:.8,destroyer:.6,escortCarrier:.25,escort:.25};
const LIGHT={battleship:4,carrier:4,cruiser:3,destroyer:2,escortCarrier:3,escort:2};
const SPEED=800,SPARE=2300;
const clamp=(v,lo=0,hi=1)=>Math.max(lo,Math.min(hi,v));

export function makeBarrage(sparks,guns){
  const {random,signed}=sparks,crews=new Map(),spot={x:0,y:0,z:0};
  const flying=a=>a.kind==='plane'&&a.alive&&!a.sunk&&a.role!=='waiting'&&a.role!=='reserve'&&a.altitude>4;
  function closest(a,fleet){
    let near=null,best=8500**2;
    for(const b of fleet){
      if(b.side===a.side||!flying(b))continue;
      const d=(b.x-a.x)**2+(b.y-a.y)**2;
      if(d<best){best=d;near=b}
    }
    return near;
  }
  // One light round with its tracer, led and never quite right.
  function round(a,b,q,clock,from,gentle){
    const mounts=LIGHT[a.kind],m=Math.floor(random()*mounts);
    const side=Math.sin(Math.atan2(b.y-a.y,b.x-a.x)-a.heading)>0?-1:1;
    onShip(a,a.length*(-.3+.6*(m+.5)/mounts),side*a.beam*.42,(a.free||a.height*.2)+3.5,spot);
    const r=Math.hypot(b.x-spot.x,b.y-spot.y,b.altitude-spot.z),t=r/SPEED;
    const slip=.026*Math.sin(clock*.8+m*2.1+q.phase)+.006*signed(),rise=.02*Math.sin(clock*1.1+m*1.3+q.phase*2)+.005*signed();
    const bearing=Math.atan2(b.y+(b.vy||0)*t-spot.y,b.x+(b.vx||0)*t-spot.x)+slip;
    const up=(b.altitude-spot.z)/r+rise,flat=Math.sqrt(Math.max(.01,1-up*up));
    const o=sparks.add(SPARK.TRACE,spot.x,spot.y,spot.z,.14,11,clamp(t*1.3,.4,3.2),
      Math.cos(bearing)*flat*SPEED,Math.sin(bearing)*flat*SPEED,up*SPEED+4.9*t,.9,1,.3,.05,1.05);
    if(o<0)return;
    sparks.data[o+18]=9.81;sparks.data[o+19]=.12;
    if(from<2600&&random()<.4)guns.glow(spot.x,spot.y,spot.z,Math.max(1.6,from*.0016),gentle?.12:.06,gentle?.4:1.1);
  }
  function step(fleet,dt,clock,eye,gentle,detail){
    if(!(dt>0)||!fleet.some(flying))return;
    for(const a of fleet){
      const heavy=HEAVY[a.kind];
      if(!heavy||!a.alive||a.sunk||a.role==='waiting'||a.role==='reserve')continue;
      const from=Math.hypot(a.x-eye.x,a.y-eye.y);
      if(from>14000)continue;
      let q=crews.get(a.id);
      if(!q)crews.set(a.id,q={look:0,mark:null,on:0,off:random(),due:0,burst:random(),phase:a.id*1.7});
      if((q.look-=dt)<=0||q.mark&&!flying(q.mark)){q.look=.35+.2*random();q.mark=closest(a,fleet)}
      const b=q.mark;
      if(!b)continue;
      const range=Math.hypot(b.x-a.x,b.y-a.y,b.altitude);
      if(range<2700&&sparks.count<SPARE){
        if(q.on>0){
          q.on-=dt;
          for(q.due+=dt*7*LIGHT[a.kind]*detail*(from>5000?.5:1);q.due>=1;q.due--)round(a,b,q,clock,from,gentle);
        }else if((q.off-=dt)<0){q.on=.7+1.6*random();q.off=.25+1.1*random()}
      }
      if(range>800&&b.altitude>55)for(q.burst+=dt*heavy*detail;q.burst>=1;q.burst--){
        const wide=45+range*.022,ahead=.5*signed();
        const x=b.x+(b.vx||0)*ahead+signed()*wide,y=b.y+(b.vy||0)*ahead+signed()*wide,z=Math.max(45,b.altitude+signed()*wide*.6);
        guns.flak(x,y,z,5.5+3*random(),Math.hypot(x-eye.x,y-eye.y,z-eye.z),gentle);
      }
    }
  }
  return {step,clear(){crews.clear()}};
}
