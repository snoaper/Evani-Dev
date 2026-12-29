import {KIND} from './fx-puffs.js';

// What a ship gives off: funnel smoke, diesel exhaust, fires and the screens
// she lays. Everything here only reads the simulation.
const clamp=(v,lo=0,hi=1)=>Math.max(lo,Math.min(hi,v));
const NO_FUNNEL=new Set(['ice','shore','plane','raft','buoy','pt','boat']);
const COAL=new Set(['cargo','transport']);
// Warships whose white chemical smoke is on record. Off Samar "RAYMOND continues to
// make white chemical FM and black funnel smoke" (http://www.bosamar.com/pages/bosc08).
// Black smoke soaks up the sun and climbs. The white was brought in because it lies on
// the water (https://en.wikipedia.org/wiki/Smoke_screen, "Naval methods").
const CHEMICAL=a=>a?.nation==='US'&&(a.kind==='destroyer'||a.kind==='escort');
// Seven puffs in eight die young. The rest carry the trail on, wider and thinner,
// so a plume is dense at the funnel and a mile long for a hundred puffs.
const LADDER=[1,.17,.32,.17,.58,.17,.32,.17];

// A point fixed in the hull, x forward, y to port, z up, in world axes.
export function onShip(a,x,y,z,out){
  const c=Math.cos(a.heading),s=Math.sin(a.heading),list=(a.roll||0)+(a.damageHeel||0);
  const u=Math.cos(list)*y-Math.sin(list)*z;
  out.x=a.x+c*x+s*u;out.y=a.y+s*x-c*u;
  out.z=(a.altitude||0)-(a.depth||0)-(a.squat||0)-(a.settlement||0)+Math.sin(list)*y+Math.cos(list)*z+Math.tan((a.pitch||0)+(a.damageTrim||0))*x;
  return out;
}

// Funnel mouths as x, y, z, length, width. The model reports its own. A torn hull
// is a new mesh without them, so the last known set is kept. The estimate serves
// a ship drawn without a model.
export function funnelsOf(a){
  const own=a.renderMesh?.vents;
  if(own?.length){
    if(guessed.get(a)!==own)guessed.set(a,own);
    return own;
  }
  let at=guessed.get(a);
  if(at)return at;
  if(a.kind==='submarine')return SUBMARINE(a);
  const cargo=a.kind==='cargo'||a.kind==='tanker',deck=a.kind==='carrier'||a.kind==='escortCarrier';
  guessed.set(a,at=[a.length*(cargo?-.25:-.085),deck?-a.beam*.37:0,a.height*.61,a.beam*.2,a.beam*.15]);
  return at;
}
// Diesels blow through the casing on both quarters, just above the water.
const exhausts=new Map(),guessed=new WeakMap();
function SUBMARINE(a){
  let at=exhausts.get(a.length);
  if(!at)exhausts.set(a.length,at=[-.3*a.length,.3*a.beam,1.1,.6,.5,-.3*a.length,-.3*a.beam,1.1,.6,.5]);
  return at;
}

// Whether anything of her still burns. A boat that dives puts her fires out. Over a
// sinking ship each seat burns until the water reaches it.
export const alight=a=>a.fire>.015&&a.kind!=='buoy'&&!(a.kind==='submarine'&&a.depth>2.7);
// Where she burns, the fiercest part first: x, y and z in the world and how fierce, from
// 0 to 1. Every compartment on fire counts. A ship that is not divided into any burns in
// more places the larger the fire. Returns how many. The list holds until the next call.
export const HEARTHS=6,hearths=new Float32Array(HEARTHS*4);
const fierce=new Float32Array(HEARTHS),site=new Uint8Array(HEARTHS),point={x:0,y:0,z:0};
export function burning(a){
  const zones=a.flooding?.zones,deck=a.free||a.height*(a.kind==='carrier'?.47:.19),all=clamp(a.fire||0);
  let n=0;
  if(zones)for(let j=0;j<zones.length;j++){
    const f=zones[j].fire;
    if(!(f>.012)||n===HEARTHS&&f<=fierce[n-1])continue;
    let k=n<HEARTHS?n++:n-1;
    for(;k>0&&fierce[k-1]<f;k--){fierce[k]=fierce[k-1];site[k]=site[k-1]}
    fierce[k]=f;site[k]=j;
  }
  const parted=n>0;
  if(!parted&&all>.015){
    n=Math.min(HEARTHS,1+Math.floor(all*(a.length>150?4:2.6)));
    for(let k=0;k<n;k++)fierce[k]=all*(1-.1*k);
  }
  for(let k=0,o=0;k<n;k++,o+=4){
    if(parted)onShip(a,zones[site[k]].x,zones[site[k]].y*.6,deck,point);
    else onShip(a,a.length*.27*Math.sin(a.id*13.53+k*2.4+.3),a.beam*.14*Math.sin(k*2.1+a.id),deck,point);
    hearths[o]=point.x;hearths[o+1]=point.y;hearths[o+2]=point.z;hearths[o+3]=fierce[k];
  }
  return n;
}

// How black the smoke is, 0 to 1. Oil that burns well leaves a light brown haze
// (https://www.mcq.marinesite.info/2022/11/Steam208.html, question 208). It browns for a
// quarter of a minute while the stokers catch up with a new order, and darkens when
// damage starves the boilers of air. Coal always shows.
export function sootOf(a,force){
  const power=clamp(Math.abs(a.speed)/(a.maxSpeed||12));
  if(a.kind==='submarine')return clamp(.16+.3*power+.5*force);
  if(COAL.has(a.kind))return clamp(.42+.22*power+.35*force);
  return clamp(.08+.11*power*power+.46*force+.45*clamp(.9-(a.engine??1)));
}

export function makeShipSmoke(p){
  const states=new Map(),spot={x:0,y:0,z:0};
  const state=a=>{
    let q=states.get(a.id);
    if(!q)states.set(a.id,q={n:0,due:p.random(),force:0,trim:0,flame:0,smoke:0,engine:a.engine??1,steam:0,jet:0});
    return q;
  };

  function funnel(a,q,dt,windX,windY,range,detail){
    if(NO_FUNNEL.has(a.kind)||a.sunk||!a.maxSpeed)return;
    const under=a.kind==='submarine';
    if(under&&(a.depth>.6||a.electric))return;
    const power=clamp(Math.abs(a.speed)/a.maxSpeed),wanted=clamp(Math.abs(a.throttle??power)),laying=smoke.laying.has(a.id);
    if(power<.02&&wanted<.02)return;
    // Asked for more than she makes, she smokes until the stokers have trimmed the fires.
    const short=clamp(wanted-power);
    q.trim+=(short-q.trim)*-Math.expm1(-dt/(short>q.trim?9:6));
    q.force+=((laying?1:clamp((short-q.trim)*2.6))-q.force)*-Math.expm1(-dt*(laying?1.6:.6));
    const soot=laying?Math.max(sootOf(a,q.force),q.force):sootOf(a,q.force),vents=funnelsOf(a);
    const c=Math.cos(a.heading),s=Math.sin(a.heading),vx=a.speed*c,vy=a.speed*s;
    // A ship far off needs fewer, wider puffs for the same line of smoke.
    const coarse=clamp(1+(range-900)/1700,1,7),wide=Math.sqrt(coarse);
    const stacks=vents.length/5,each=coarse>2.4?1:stacks;
    const width=Math.max(.8,vents[4]*.46)*wide*(each<stacks?1.25:1);
    const flow=Math.sqrt((windX-vx)**2+(windY-vy)**2)+3.5;
    const rate=clamp(flow/(width*.66),1.2,13)*each*detail;
    // Smoke of a screen is choked and heavy. It rolls down off the funnel into the bank astern.
    const life=(under?7:laying?15:13+30*soot)*(1+.12*(coarse-1));
    const kind=under?KIND.diesel:COAL.has(a.kind)?KIND.coal:soot>.66?KIND.stack:KIND.haze;
    const lift=under?.6:laying?1.2:5.5+6*power,dense=under?.5+soot:.2+(laying?4.2:3.2)*soot*soot+(kind===KIND.coal?.6:0);
    // A clean funnel shows nothing from a few miles off.
    const seen=(kind===KIND.haze||under)&&soot<.34?clamp((5200-range)/2400):1;
    if(seen<=0)return;
    for(q.due+=Math.min(rate*dt*seen,24);q.due>=1;q.due--){
      const n=q.n++,ago=(q.due-1)/rate,v=(n%each)*5,share=LADDER[(n/each|0)&7];
      onShip(a,vents[v],vents[v+1],vents[v+2]-width*.35,spot);
      const angle=p.random()*6.2832,off=Math.sqrt(p.random()),side=Math.cos(angle)*off,up=Math.sin(angle)*off;
      const i=p.add(kind,spot.x-vx*ago-s*side*width*.4,spot.y-vy*ago+c*side*width*.4,spot.z+up*width*.25,
        width*(.82+.3*p.random()),life*share*(.8+.4*p.random()),
        vx+p.signed()*.7,vy+p.signed()*.7,lift*(.8+.4*p.random()),dense*(.75+.5*p.random()));
      if(i<0)return;
      p.age[i]=ago;
      p.grow[i]=(under?.7:1.35+.85*share)*(1.1+.5*p.random())*wide*(.6+.13*width);
      p.nx[i]=-s*side*.8;p.ny[i]=c*side*.8;p.nz[i]=up*.8;
    }
  }

  // Boilers or steam pipes hit under way: a white roar from the casing and the
  // safety valves until the pressure is gone.
  function vent(a,q,dt,range,detail){
    const engine=a.engine??1,lost=q.engine-engine;
    q.engine-=lost*-Math.expm1(-dt*.3);
    if(NO_FUNNEL.has(a.kind)||a.kind==='submarine'||!a.maxSpeed||a.sunk)return;
    if(lost>.16)q.steam=Math.max(q.steam,6+16*lost);
    if(q.steam<=0)return;
    q.steam-=dt;
    const c=Math.cos(a.heading),s=Math.sin(a.heading),vents=funnelsOf(a),coarse=clamp(1+(range-1200)/2200,1,5);
    for(q.jet+=dt*(4+9*clamp(q.steam*.2))*detail/coarse;q.jet>=1;q.jet--){
      const n=q.n++,v=(n%(vents.length/5))*5,low=n%3===0;
      onShip(a,vents[v]+(low?a.beam*.4*p.signed():vents[v+3]*.6),vents[v+1]+(low?a.beam*.2*p.signed():0),low?vents[v+2]*.55:vents[v+2],spot);
      const r=(low?1.3:.8)*Math.sqrt(coarse)*(.8+.5*p.random());
      const i=p.add(KIND.steam,spot.x,spot.y,spot.z,r,4+4.5*p.random(),a.speed*c+2*p.signed(),a.speed*s+2*p.signed(),(low?7:17)*(.7+.6*p.random()),1.3);
      if(i<0)return;
      p.grow[i]=2.6+1.6*p.random();p.nx[i]=p.signed()*.6;p.ny[i]=p.signed()*.6;p.nz[i]=.4;
    }
  }

  // Where the next puff of a fire rises, the fiercest seats most often.
  function seat(sites,load){
    let k=0;
    for(let r=p.random()*load-hearths[3];r>0&&k<sites-1;r-=hearths[k*4+3])k++;
    return k*4;
  }
  function burn(a,q,dt,range,detail){
    if(!alight(a))return;
    const plane=a.kind==='plane';
    const hit=a.flooding?.lastImpact;
    // The column of a torpedo hit drowns the first of the fire.
    if(hit?.type==='torpedo'&&a.flooding.elapsed-hit.time<2.4)return;
    const all=burning(a),sites=plane?1:all,coarse=clamp(1+(range-1200)/2200,1,5);
    let load=0;
    for(let k=0;k<sites;k++)load+=hearths[k*4+3];
    const c=Math.cos(a.heading),s=Math.sin(a.heading),vx=a.vx??a.speed*c,vy=a.vy??a.speed*s;
    const base=plane?.7:clamp(a.beam*.115,.9,3.4);
    const flames=(5*sites+8*load)*detail/coarse,smokes=(plane?16:2.4*sites+3.4*load)*detail/Math.sqrt(coarse);
    for(q.flame+=Math.min(flames*dt,12);q.flame>=1;q.flame--){
      const o=seat(sites,load),fire=hearths[o+3],r=base*(.55+.85*fire)*(.6+.8*p.random())*Math.sqrt(coarse);
      if(hearths[o+2]<.4)continue;
      const i=p.add(KIND.flame,hearths[o]+p.signed()*base*1.5*c+p.signed()*base*.8,hearths[o+1]+p.signed()*base*1.5*s+p.signed()*base*.8,hearths[o+2]+r*.7,
        r,.42+.5*p.random()+.25*fire,vx*.9,vy*.9,plane?1:4+5*fire,1.5);
      if(i<0)break;
      p.tall[i]=1.35+.7*p.random();p.heat[i]=.8+.5*fire+.2*p.random();p.grow[i]=r*.35;
      p.nx[i]=.12*p.signed()-(plane?c:0);p.ny[i]=.12*p.signed()-(plane?s:0);p.nz[i]=plane?.2:1;
    }
    for(q.smoke+=Math.min(smokes*dt,12);q.smoke>=1;q.smoke--){
      const n=q.n++,o=seat(sites,load),fire=hearths[o+3],share=LADDER[n&7];
      if(hearths[o+2]<.4)continue;
      const angle=p.random()*6.2832,off=Math.sqrt(p.random()),side=Math.cos(angle)*off,up=Math.sin(angle)*off;
      const r=base*(.75+.6*fire)*(.8+.4*p.random())*Math.sqrt(coarse);
      const i=p.add(KIND.pyre,hearths[o]-s*side*base,hearths[o+1]+c*side*base,hearths[o+2]+r*1.3,r,(plane?5:24+44*fire)*share*(.8+.4*p.random()),
        vx,vy,plane?.5:4.5+6*fire+p.random()*2,1.4+2.6*fire);
      if(i<0)break;
      p.heat[i]=(.35+.45*fire)*p.random();p.grow[i]=(plane?.9:1.5+1.9*share)*(.75+.6*fire)*(.6+.16*base)*Math.sqrt(coarse);
      p.nx[i]=-s*side*.8;p.ny[i]=c*side*.8;p.nz[i]=up*.8;
    }
  }

  const smoke={
    // Numbers of the ships that are laying a screen. Their funnels go black.
    laying:new Set(),
    clear(){states.clear()},
    step(a,dt,windX,windY,range,detail){
      if(!a.alive&&!a.sunk||a.role==='waiting'||a.role==='reserve')return;
      const q=state(a);
      funnel(a,q,dt,windX,windY,range,detail);
      vent(a,q,dt,range,detail);
      burn(a,q,dt,range,detail);
    },
    // The glare of her fires, for this frame alone. dark is 1 at night, eye the camera.
    standing(a,clock,range,dark,eye){
      if((a.fire||0)<.03||!alight(a))return;
      const n=a.kind==='plane'?Math.min(1,burning(a)):burning(a),large=clamp(a.beam/18,.2,1.3);
      let x=0,y=0,z=0,load=0;
      for(let k=0,o=0;k<n;k++,o+=4){
        if(hearths[o+2]<.4)continue;
        const fire=hearths[o+3],flicker=.8+.13*Math.sin(clock*11.3+a.id+k*1.9)+.1*Math.sin(clock*23.7+a.id*2.7+k);
        x+=hearths[o]*fire;y+=hearths[o+1]*fire;z+=hearths[o+2]*fire;load+=fire;
        glow(hearths[o],hearths[o+1],hearths[o+2]+2+3*fire,Math.max(range*.004,(12+34*fire)*large),.2*flicker*(.4+.6*fire));
      }
      // By night a ship on fire is the brightest thing at sea. From afar all of her glows, with
      // the smoke above her, and the light runs down the water towards the eye.
      const far=dark*clamp((range-700)/2600);
      if(far<=0||load<.05||a.kind==='plane')return;
      const across=Math.abs((a.x-eye.x)*Math.sin(a.heading)-(a.y-eye.y)*Math.cos(a.heading))/Math.max(1,range);
      const R=Math.max(range*.042,a.length*(.5+.5*across)),strong=far*Math.min(1.3,.25+.6*load)*(.9+.07*Math.sin(clock*6.1+a.id)+.05*Math.sin(clock*13.7));
      // It is laid over her smoke, which would be drawn in front of it from most sides.
      const nearer=Math.min(.3,a.length*1.5/range),i=glow(x/load+(eye.x-a.x)*nearer,y/load+(eye.y-a.y)*nearer,z/load+R*.1,R,.62*strong);
      if(i>=0){p.tall[i]=.75;p.ny[i]=.8*strong;p.nz[i]=clamp((n>1?.3:.1)*a.length*across/R,.05,.5)}
    },
    // Screens stand where the simulation hides ships behind them: a long low bank astern
    // of the ship that lays it. The white lies on the sea, the black rolls along above it,
    // and both thin out as the wind carries them off. maker(cloud) is who laid it.
    screens(list,maker,eye){
      for(const cloud of list??[]){
        const age=cloud.maxLife-cloud.life,u=clamp(age/cloud.maxLife),own=(cloud.id*.6180339)%1,white=CHEMICAL(maker(cloud));
        // Grown clouds overlap many times over, so half of them can bow out.
        const old=clamp((u-.16)*5),part=own>.5?1+.45*old:1-old;
        if(part<=.02)continue;
        const thin=Math.pow(1-u,.75)*part,R=cloud.radius*(1+.2*u);
        // Black smoke left the funnel, so it starts high and only comes down some way astern.
        const down=clamp(age*.15-.1),range=Math.sqrt((cloud.x-eye.x)**2+(cloud.y-eye.y)**2);
        const steep=clamp(eye.z/Math.sqrt(range*range+eye.z*eye.z+1));
        for(let k=0;k<4;k++){
          const low=k<2,black=!low||!white,lot=(own*(k+3)*7.13)%1,thick=(low?2.9:2.1)*thin*(black?Math.min(1,down*5):1);
          if(thick<=.02)continue;
          const flat=low?.3:.42,a=cloud.id*2.39996+k*3.1416+(low?0:1.3),off=R*.42*(black?down:1),r=R*(low?.66:.6)*(.84+.32*lot)*(black?.3+.7*down:1);
          const z=r*flat*.6+(low?0:7+R*.13*lot)+(black?15*(1-down)*(1-down):0);
          const i=p.add(black?KIND.stack:KIND.screen,cloud.x+off*Math.cos(a),cloud.y+off*Math.sin(a),z,r,cloud.maxLife*1.04,0,0,0,thick);
          if(i<0)return;
          const seed=(own+k*.2718)%1;
          // A flat cloud, seen from above as wide as it is long.
          p.tall[i]=Math.sqrt(flat*flat*(1-steep*steep)+steep*steep);
          p.seed[i]=seed;p.turn[i]=(.16+steep*4)*(seed-.5)+u*(seed-.5)*.25;p.grow[i]=0;p.age[i]=age+.3;
          p.picture[i]=5+(cloud.id+k*3)%4;p.heat[i]=0;
          p.nx[i]=.5*Math.cos(a);p.ny[i]=.5*Math.sin(a);p.nz[i]=low?-.15:.45;
        }
      }
    },
    // A screen that no longer hides anything drifts on as a thin haze.
    fray(list,maker,dt,windX,windY){
      for(const cloud of list??[]){
        if(cloud.life>3||cloud.life+dt<=3)continue;
        for(let k=0;k<2;k++){
          const a=p.random()*6.2832,off=cloud.radius*.5*p.random(),r=cloud.radius*.8;
          const i=p.add(k&&CHEMICAL(maker(cloud))?KIND.screen:KIND.haze,cloud.x+off*Math.cos(a),cloud.y+off*Math.sin(a),r*.3,r,26+22*p.random(),windX*.67,windY*.67,0,.34);
          if(i<0)return;
          p.grow[i]=r*.13;p.tall[i]=.4;p.turn[i]=.16*p.signed();p.spin[i]=0;p.picture[i]=5+Math.floor(p.random()*4);
        }
      }
    }
  };
  function glow(x,y,z,r,strength){
    const i=p.add(KIND.glow,x,y,z,r,1,0,0,0,strength);
    if(i>=0){p.heat[i]=1;p.nx[i]=1;p.age[i]=.001;p.turn[i]=0}
    return i;
  }
  return smoke;
}
