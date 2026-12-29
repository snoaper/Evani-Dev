import {KIND} from './fx-puffs.js';
import {onShip,funnelsOf} from './fx-ships.js';

// What the sea does as a ship goes down, and what she leaves on it: air and steam
// driven out of her, water boiling over the place, things that float free, oil.
// Then it is quiet. The hull moves as the simulation says. This only follows it.
const clamp=(v,lo=0,hi=1)=>Math.max(lo,Math.min(hi,v));
export const FLOAT_LIMIT=80,SLICK_LIMIT=8;
// Rafts, timber and casks that come up, by kind of ship.
const LEAVES={battleship:[6,20,7],cruiser:[5,16,6],destroyer:[4,10,4],escort:[3,9,3],carrier:[6,22,8],escortCarrier:[5,16,7],
  cargo:[3,18,14],transport:[6,18,10],tanker:[3,9,9],submarine:[0,4,3]};
const NO_STEAM=new Set(['submarine','pt','boat','plane']);
// Model in effects.wgsl, half width and length in metres, colour.
export const FLOATS=[
  {model:4,wide:.85,long:3.1,rgb:[.31,.30,.27]},
  {model:5,wide:.15,long:3.4,rgb:[.21,.15,.095]},
  {model:6,wide:.29,long:.9,rgb:[.13,.14,.15]}
];
// Oil burning on the water: x, y, height and strength. lamps.js lights the sea with it.
export const pools={count:0,at:new Float32Array(16)};
const SEATS=6;

export function makeSinking(p,water,scar){
  const wrecks=new Map(),slicks=[],spot={x:0,y:0,z:0};
  const column=()=>new Float32Array(FLOAT_LIMIT);
  const floats={count:0,x:column(),y:column(),turn:column(),size:column(),seed:column(),shape:new Uint8Array(FLOAT_LIMIT)};
  function strew(shape,x,y){
    if(floats.count>=FLOAT_LIMIT)return;
    const i=floats.count++;
    floats.shape[i]=shape;floats.x[i]=x;floats.y[i]=y;floats.turn[i]=6.283*p.random();
    floats.size[i]=shape===1?.35+.9*p.random():.85+.3*p.random();floats.seed[i]=p.random();
  }
  function release(a,w,wide){
    const total=w.left[0]+w.left[1]+w.left[2];
    if(!total)return false;
    let pick=Math.floor(p.random()*total),shape=0;
    while(pick>=w.left[shape])pick-=w.left[shape++];
    w.left[shape]--;
    onShip(a,(p.random()-.5)*a.length*.9,p.signed()*(a.beam*.55+wide*p.random()),0,spot);
    strew(shape,spot.x,spot.y);
    return true;
  }
  function begin(a,clock){
    // One already gone when the watch begins has left her traces and nothing moves.
    const old=(a.sinkTime||0)>90,w={fire:a.fire||0,left:(LEAVES[a.kind]??[1,6,3]).slice(),old,done:old,over:0,air:0,jet:0,boil:0,drop:0,flame:0,smoke:0,slick:null};
    wrecks.set(a.id,w);
    if(old){spill(a,w,clock-240);while(release(a,w,a.length*.4));}
    return w;
  }
  function spill(a,w,born){
    w.slick={x:a.x,y:a.y,born,size:clamp(a.length*.5+(a.kind==='tanker'?50:0),24,125),thick:a.kind==='submarine'?.5:1,seed:p.random()};
    slicks.push(w.slick);
    if(slicks.length>SLICK_LIMIT)slicks.shift();
  }
  const radiusOf=(o,clock)=>o.size*(.1+.9*-Math.expm1(-(clock-o.born)/70));

  function step(a,dt,clock,range,detail){
    const w=wrecks.get(a.id)??begin(a,clock);
    if(w.fire>.2&&w.slick&&!w.old&&a.kind!=='submarine')blaze(w,dt,clock,range,detail);
    if(w.done||!(dt>0))return;
    const deck=a.free||a.height*.2,L=a.length,B=a.beam,near=range<5000;
    let high=-1e9,low=1e9;
    for(let i=-2;i<=2;i++){onShip(a,i*.235*L,0,deck,spot);high=Math.max(high,spot.z);low=Math.min(low,spot.z)}
    if(!w.slick&&low<1)spill(a,w,clock);
    if(low<1.5)for(w.drop+=dt*(high<0?1.6:.7);w.drop>=1;w.drop--)release(a,w,high<0?10:5);
    // Air whistles out where the deck meets the water.
    const rush=clamp(.4+(a.foundering?.verticalSpeed||.3)*.8,.4,1.4);
    if(near&&low<2&&high>-6)for(w.air+=dt*15*rush*detail;w.air>=1;w.air--){
      const x=(p.random()-.5)*.95*L;
      onShip(a,x,(p.random()<.5?-1:1)*B*.47*(1-Math.abs(2*x/L)**3),deck*(.6+.6*p.random()),spot);
      if(spot.z>1.7||spot.z<-8)continue;
      if(spot.z<-1.4){heave(spot.x,spot.y,1.4+2*p.random());continue}
      if(p.random()<.09)water.spout(spot.x,spot.y,4+7*p.random()*rush,.2*p.random());
      const i=p.add(KIND.spray,spot.x,spot.y,Math.max(.3,spot.z),.6+.8*p.random(),1.2+1.5*p.random(),(a.vx||0)*.4+2.4*p.signed(),(a.vy||0)*.4+2.4*p.signed(),(4+8*p.random())*rush,1);
      if(i<0)break;
      p.grow[i]=1.5+p.random();p.tall[i]=1.3;
    }
    // The sea comes to the boilers and she blows off all her steam at once.
    if(near&&!NO_STEAM.has(a.kind)){
      const vents=funnelsOf(a);
      for(let v=0;v<vents.length;v+=5){
        onShip(a,vents[v],vents[v+1],deck+1,spot);
        if(spot.z>3||spot.z<-9)continue;
        const force=clamp(1-Math.abs(spot.z+2)/8);
        onShip(a,vents[v],vents[v+1],vents[v+2],spot);
        const out=spot.z>1,x=spot.x,y=spot.y,z=Math.max(.5,spot.z);
        for(w.jet+=dt*(out?16:8)*force*detail;w.jet>=1;w.jet--){
          const i=p.add(KIND.steam,x+p.signed()*vents[v+3]*.4,y+p.signed()*vents[v+3]*.4,z,(out?1.2:2.4)+1.2*p.random(),4+5*p.random(),3*p.signed(),3*p.signed(),(out?18:9)*(.6+.6*p.random()),1.5);
          if(i<0)break;
          p.grow[i]=3+2*p.random();p.nx[i]=p.signed()*.5;p.ny[i]=p.signed()*.5;p.nz[i]=.4;
        }
      }
    }
    // Over her the water boils for a while, less and less.
    if(high<0){
      if(!w.over)w.over=clock;
      const left=1-(clock-w.over)/(20+L*.16);
      if(left<=0){if(!release(a,w,14))w.done=true;return}
      for(w.boil+=dt*(.5+6*left*left)*detail;w.boil>=1;w.boil--){
        onShip(a,(p.random()-.5)*L*(.3+.55*left),p.signed()*B*.5,0,spot);
        heave(spot.x,spot.y,1.6+(1.5+B*.12)*left*p.random());
        if(p.random()<.45)scar(spot.x,spot.y,4+(4+B*.3)*left*p.random());
        if(p.random()<.12*left)water.spout(spot.x,spot.y,3+8*left*p.random(),.2*p.random());
      }
    }
  }
  function heave(x,y,r){
    const i=p.add(KIND.dome,x,y,-r*.1,r*.7,1+.7*p.random(),0,0,1.4+r*.3,1.8);
    if(i>=0){p.grow[i]=r*.6;p.tall[i]=.5;p.nz[i]=.5}
  }
  // She was alight when she went, so the oil that came up burns.
  function blaze(w,dt,clock,range,detail){
    const o=w.slick,t=clock-o.born,k=w.fire*clamp(t/7)*clamp(1-t/(70+130*w.fire));
    if(k<=.02)return;
    // It draws together into fewer places as it dies.
    const R=radiusOf(o,clock)*.72,coarse=clamp(1+(range-1200)/2200,1,5),seats=Math.max(1,Math.round(SEATS*clamp(k*2.6)));
    const seat=n=>{
      const a=n*2.39996+o.seed*6.283,r=R*Math.sqrt((n+.5)/SEATS);
      spot.x=o.x+Math.cos(a)*r;spot.y=o.y+Math.sin(a)*r;
    };
    if(pools.count<4){
      seat(1);
      const i=pools.count++*4;
      pools.at[i]=spot.x;pools.at[i+1]=spot.y;pools.at[i+2]=3.5;pools.at[i+3]=k*(.84+.1*Math.sin(clock*8.7+o.seed*9)+.08*Math.sin(clock*19.1));
    }
    // Low sheets of flame over the water with tongues standing up out of them.
    for(w.flame+=dt*seats*11*(.4+k)*detail/coarse;w.flame>=1;w.flame--){
      seat(Math.floor(p.random()*seats));
      const low=p.random()<.5,r=(1.1+2.2*k)*(.45+.9*p.random())*Math.sqrt(coarse)*(low?1.8:1);
      const i=p.add(KIND.flame,spot.x+p.signed()*R*.3,spot.y+p.signed()*R*.3,r*(low?.2:.6),r,.4+.6*p.random(),0,0,(low?.6:2)+3*k*p.random(),1.4);
      if(i<0)return;
      p.tall[i]=low?.42+.3*p.random():1+1.1*p.random();p.heat[i]=(low?.6:.75)+.5*p.random();p.grow[i]=r*.35;p.nx[i]=.3*p.signed();p.ny[i]=.3*p.signed();p.nz[i]=1;
    }
    // As the fire dies its smoke thins to grey wisps.
    for(w.smoke+=dt*seats*1.9*(.45+k)*detail/Math.sqrt(coarse);w.smoke>=1;w.smoke--){
      seat(Math.floor(p.random()*seats));
      const r=(2+2.3*k)*(.8+.4*p.random())*Math.sqrt(coarse),i=p.add(KIND.pyre,spot.x+p.signed()*R*.16,spot.y+p.signed()*R*.16,r*1.2,r,(10+34*k)*(.35+.65*p.random()),0,0,4+4*k,.1+4*k);
      if(i<0)return;
      p.heat[i]=.5*k*p.random();p.grow[i]=(2+2*k)*(.7+.6*p.random())*Math.sqrt(coarse);p.nx[i]=p.signed()*.6;p.ny[i]=p.signed()*.6;p.nz[i]=.2;
    }
  }
  // Wind and stream carry the wreckage and, more slowly, the oil.
  function drift(dt,windX,windY,flowX=0,flowY=0){
    pools.count=0;
    if(!(dt>0))return;
    for(let i=0;i<floats.count;i++){
      const lee=floats.shape[i]?.017:.031;
      floats.x[i]+=(flowX+windX*lee)*dt;floats.y[i]+=(flowY+windY*lee)*dt;
      floats.turn[i]+=(floats.seed[i]-.5)*.05*dt;
    }
    for(const o of slicks){o.x+=(flowX+windX*.012)*dt;o.y+=(flowY+windY*.012)*dt}
  }
  return {step,drift,floats,slicks,radiusOf,clear(){wrecks.clear();slicks.length=0;floats.count=pools.count=0}};
}
