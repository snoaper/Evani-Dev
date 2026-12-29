import {KIND,WATER} from './fx-puffs.js';

// Water thrown up by shells, bombs, depth charges, torpedoes and rammings. The
// sizes are drawn to match photographs. They are not measurements.
const tau=Math.PI*2;
// Height of the column a shell throws up, in metres.
export const splashHeight=calibre=>140*Math.pow(calibre,.9);
// Height of the plumes over a depth charge. Deep ones only heave the surface.
export const plumeHeight=(depth,power=.75)=>66*Math.exp(-Math.max(2,depth)/36)*Math.sqrt(power/.75);
export const domeRadius=(depth,power=.75)=>(11+.4*Math.min(45,Math.max(2,depth)))*Math.sqrt(power/.75);
// Height of the column beside a torpedoed ship.
export const hitHeight=power=>84*Math.sqrt(power);

export function makeWater(p,glow){
  // One standing piece. share is its height against H, lean how far it tilts towards angle.
  function pillar(kind,x,y,H,share,wide,lean,angle,wait,dense,row,shoveX=0,shoveY=0){
    const v=Math.sqrt(19.62*H*share),i=p.add(kind,x,y,0,wide,v*.25,0,0,v,dense);
    if(i<0)return false;
    p.age[i]=-wait;p.grow[i]=wide*(kind===KIND.curtain?.62:.4);p.row[i]=row;
    p.nx[i]=Math.cos(angle)*lean+shoveX*.02;p.ny[i]=Math.sin(angle)*lean+shoveY*.02;p.nz[i]=1;
    return true;
  }
  // Drizzle that hangs where the column stood and goes off down the wind.
  function mist(x,y,H,w,n,wait,row,dense=.15,shoveX=0,shoveY=0){
    for(let k=0;k<n;k++){
      const up=.12+.62*p.random();
      const i=p.add(KIND.spray,x+p.signed()*w,y+p.signed()*w,H*up,w*(1.1+.6*p.random()),2+2.4*p.random()+H*.03,shoveX,shoveY,.4,dense);
      if(i<0)return;
      p.age[i]=-wait-Math.sqrt(H*.204)*(.9+.9*p.random());p.grow[i]=w*(.7+.5*p.random());p.row[i]=row;p.nz[i]=.3;p.tall[i]=1.25;p.turn[i]=.5*p.signed();
    }
  }
  // Spray that runs out along the surface from the foot.
  function skirt(x,y,w,n,speed,wait,row,shoveX=0,shoveY=0,life=1.7){
    for(let k=0;k<n;k++){
      const a=(k+p.random())/n*tau,out=speed*(.7+.6*p.random());
      const i=p.add(KIND.spray,x+Math.cos(a)*w,y+Math.sin(a)*w,w*.2,w*(.6+.3*p.random()),life*(1+.9*p.random()),
        Math.cos(a)*out+shoveX,Math.sin(a)*out+shoveY,1.5+2*p.random(),1.1);
      if(i<0)return;
      p.age[i]=-wait;p.grow[i]=w*.75;p.row[i]=row;p.tall[i]=.6;p.turn[i]=.3*p.signed();
    }
  }

  // A shell in the water: a column with a feathered head, lesser spouts leaning
  // out of its foot, then the curtain it falls back as and mist down the wind.
  function splash(x,y,calibre,range,row=WATER.clear,shoveX=0,shoveY=0,wait=0){
    const H=splashHeight(calibre)*(.86+.28*p.random()),w=.05*H+.3,near=range<2600,far=range>8000;
    if(!pillar(KIND.column,x,y,H,1,w*(far?1.25:1),.03*p.random(),p.random()*tau,wait,3.4,row,shoveX,shoveY))return;
    const spouts=near?5:far?0:2;
    for(let k=0;k<spouts;k++){
      const a=(k+p.random())/spouts*tau,off=w*(.35+.5*p.random());
      pillar(KIND.column,x+Math.cos(a)*off,y+Math.sin(a)*off,H,.3+.5*p.random(),w*(.4+.32*p.random()),.07+.17*p.random(),a,wait+.12*p.random(),2.2,row,shoveX,shoveY);
    }
    for(let k=0;k<(near?4:1);k++)
      pillar(KIND.curtain,x+p.signed()*w*.7,y+p.signed()*w*.7,H,.6+.4*p.random(),w*(1.1+.6*p.random()),.05*p.signed(),p.random()*tau,wait+.3+.7*p.random(),.7,row,shoveX,shoveY);
    mist(x,y,H,w,near?4:far?1:2,wait,row,.15,shoveX,shoveY);
    if(range<1800)skirt(x,y,w,8,3.9*Math.sqrt(H/20),wait,row,shoveX,shoveY);
  }

  // A depth charge: the surface heaves up in a white dome, and as the gas comes
  // through, ragged plumes break out of it on every side.
  function charge(x,y,depth,power,range){
    const near=range<2200,H=plumeHeight(depth,power),R=domeRadius(depth,power),rise=.2+.026*Math.min(60,depth);
    const lumps=near?8:4;
    for(let k=0;k<lumps;k++){
      const a=(k+.6*p.random())/lumps*tau,off=k?R*(.3+.22*p.random()):0;
      const i=p.add(KIND.dome,x+Math.cos(a)*off,y+Math.sin(a)*off,-R*.06,R*(.3+.12*p.random()),1.5+.7*p.random(),0,0,1.6+R*.24*(k?1:1.5),3.2);
      if(i<0)return;
      p.age[i]=-.03-.05*p.random();p.grow[i]=R*.36;p.tall[i]=.62;p.nx[i]=Math.cos(a)*.5*(k?1:0);p.ny[i]=Math.sin(a)*.5*(k?1:0);p.nz[i]=.5;
    }
    if(H<5)return;
    const w=.14*H+1.6;
    for(let k=0;k<(near?5:3);k++)
      pillar(KIND.column,x+p.signed()*R*.26,y+p.signed()*R*.26,H,.66+.34*p.random(),w*(1+.5*p.random()),.03+.12*p.random(),p.random()*tau,rise+.18*p.random(),3.4,WATER.clear);
    const fan=near?11:4;
    for(let k=0;k<fan;k++){
      const a=(k+p.random())/fan*tau,off=R*(.14+.26*p.random());
      pillar(KIND.column,x+Math.cos(a)*off,y+Math.sin(a)*off,H,.38+.45*p.random(),w*(.55+.4*p.random()),.2+.36*p.random(),a,rise+.2*p.random(),2.7,WATER.clear);
    }
    for(let k=0;k<(near?7:3);k++)
      pillar(KIND.curtain,x+p.signed()*R*.55,y+p.signed()*R*.55,H,.45+.45*p.random(),w*(1.6+.8*p.random()),.08*p.signed(),p.random()*tau,rise+.35+.8*p.random(),1,WATER.clear);
    mist(x,y,H,R*.45,near?6:2,rise,WATER.clear,.24);
    if(near)skirt(x,y,R*.55,10,5+H*.12,rise,WATER.clear);
  }

  // A torpedo against a hull. The column stands off the side, dark with smoke and
  // oil at the foot, and falls back over the deck. (dx,dy) points away from the plating.
  function strike(x,y,dx,dy,power,range,gentle){
    const near=range<3200,H=hitHeight(power)*(.92+.16*p.random()),w=.095*H+1.4,free=!dx&&!dy,out=free?0:Math.atan2(dy,dx);
    const aim=wide=>free?p.random()*tau:out+wide*p.signed(),rx=x+dx*w*.7,ry=y+dy*w*.7;
    glow(x+dx*2,y+dy*2,3,Math.max(range*.007,H*.3),gentle?.6:.26,gentle?.35:1.5,1);
    for(let k=0;k<(near?4:3);k++){
      const s=k?p.signed()*w*1.1:0;
      if(!pillar(KIND.column,rx-dy*s+dx*w*.3*p.random(),ry+dx*s+dy*w*.3*p.random(),H,k?.66+.3*p.random():1,w*(1.15+.35*p.random())*(near?1:1.2),
        .03+.09*p.random(),aim(.9),.05*k,4.4,k&1?WATER.clear:WATER.dirty))return;
    }
    const fan=near?11:4;
    for(let k=0;k<fan;k++){
      const a=free?(k+p.random())/fan*tau:out+(k+.5-fan/2)/fan*2.9+.2*p.signed();
      pillar(KIND.column,rx+Math.cos(a)*w*.5,ry+Math.sin(a)*w*.5,H,.28+.5*p.random(),w*(.42+.4*p.random()),.2+.36*p.random(),a,.1*p.random(),2.8,k%3?WATER.clear:WATER.dirty);
    }
    // Smoke of the charge and of what it set alight stands in the water as a stalk.
    const stalk=near?10:4;
    for(let k=0;k<stalk;k++){
      const up=(k+p.random())/stalk;
      const i=p.add(KIND.pyre,rx+p.signed()*w*.8,ry+p.signed()*w*.8,2+3*p.random(),w*(.5+.3*p.random()),7+8*p.random(),dx*3+p.signed()*2,dy*3+p.signed()*2,H*(.03+.24*up),.85);
      if(i<0)return;
      p.age[i]=k<3?-.05:-.35-1.2*p.random();p.grow[i]=w*(.95+.5*p.random());p.heat[i]=k<3&&!gentle?.9:0;p.nx[i]=p.signed()*.5;p.ny[i]=p.signed()*.5;p.nz[i]=.4;
    }
    for(let k=0;k<(near?8:3);k++)
      pillar(KIND.curtain,rx+p.signed()*w*1.5,ry+p.signed()*w*1.5,H,.45+.5*p.random(),w*(1.5+.9*p.random()),.07*p.signed(),p.random()*tau,.5+1.3*p.random(),.95,k%3?WATER.clear:WATER.dirty);
    mist(rx,ry,H,w*1.6,near?9:3,.3,WATER.clear,.26,dx,dy);
    if(near)skirt(rx,ry,w*1.3,14,9+H*.09,.04,WATER.clear,dx*2,dy*2,2.6);
  }

  // A bomb in the sea: a flash at the foot, then a wide column fouled by the burst.
  function bomb(x,y,power,range,gentle){
    const near=range<3000,H=64*Math.sqrt(power/.54)*(.85+.3*p.random()),w=.075*H+.6;
    glow(x,y,2,Math.max(range*.005,H*.2),gentle?.4:.16,gentle?.3:1.2);
    for(let k=0;k<(near?3:2);k++)
      if(!pillar(KIND.column,x+p.signed()*w*.6,y+p.signed()*w*.6,H,k?.7+.25*p.random():1,w*(1+.4*p.random()),.03+.06*p.random(),p.random()*tau,.04*k,4,k?WATER.clear:WATER.dirty))return;
    const fan=near?9:3;
    for(let k=0;k<fan;k++){
      const a=(k+p.random())/fan*tau;
      pillar(KIND.column,x+Math.cos(a)*w*.4,y+Math.sin(a)*w*.4,H,.3+.45*p.random(),w*(.4+.35*p.random()),.16+.32*p.random(),a,.08*p.random(),2.6,k%3?WATER.clear:WATER.dirty);
    }
    for(let k=0;k<(near?6:2);k++){
      const i=p.add(KIND.earth,x+p.signed()*w*.8,y+p.signed()*w*.8,1+2*p.random(),w*(.4+.25*p.random()),3+3.5*p.random(),p.signed()*3,p.signed()*3,H*(.03+.2*p.random()),.8);
      if(i<0)return;
      p.age[i]=-.25*p.random();p.grow[i]=w*.95;p.nx[i]=p.signed()*.5;p.ny[i]=p.signed()*.5;p.nz[i]=.3;
    }
    for(let k=0;k<(near?5:2);k++)
      pillar(KIND.curtain,x+p.signed()*w,y+p.signed()*w,H,.5+.4*p.random(),w*(1.3+.7*p.random()),.06*p.signed(),p.random()*tau,.4+.9*p.random(),.8,WATER.clear);
    mist(x,y,H,w*1.3,near?6:2,.2,WATER.clear,.2);
    if(range<1800)skirt(x,y,w,11,5+H*.09,.02,WATER.clear);
  }

  // Two hulls meeting: water driven up between them and dust shaken out of the
  // broken plates. The accounts of rammings speak of no explosion, so there is none.
  function ram(x,y,z,power,range,vx,vy){
    if(range>5000)return;
    const near=range<1800,size=2.2+3.4*Math.sqrt(power);
    for(let k=0;k<(near?9:4);k++){
      const a=p.random()*tau;
      pillar(KIND.column,x+Math.cos(a)*size*.5,y+Math.sin(a)*size*.5,6+9*power,.35+.65*p.random(),size*(.2+.2*p.random()),.2+.42*p.random(),a,.3*p.random(),1.9,WATER.clear);
    }
    for(let k=0;k<(near?8:3);k++){
      const a=p.random()*tau,out=2+5*p.random();
      const i=p.add(KIND.spray,x+Math.cos(a)*size*.4,y+Math.sin(a)*size*.4,.6+size*.5*p.random(),size*(.36+.3*p.random()),1.6+1.7*p.random(),vx*.6+Math.cos(a)*out,vy*.6+Math.sin(a)*out,3+5*p.random(),.8);
      if(i<0)return;
      p.age[i]=-.35*p.random();p.grow[i]=size*.55;
    }
    for(let k=0;k<(near?6:2);k++){
      const i=p.add(KIND.earth,x+p.signed()*size*.4,y+p.signed()*size*.4,Math.max(2.5,z+3)+2*p.random(),size*(.2+.2*p.random()),2.5+3*p.random(),vx+p.signed()*2,vy+p.signed()*2,1+2*p.random(),.7);
      if(i<0)return;
      p.grow[i]=size*.42;p.nx[i]=p.signed()*.6;p.ny[i]=p.signed()*.6;p.nz[i]=.3;
    }
  }
  // A lone jet, where a sinking ship lets go of her air.
  function spout(x,y,H,lean){
    const w=.06*H+.35;
    pillar(KIND.column,x,y,H,1,w,lean,p.random()*tau,0,2.2,WATER.clear);
    pillar(KIND.curtain,x,y,H,.8,w*1.5,lean,p.random()*tau,.3,.6,WATER.clear);
  }
  return {splash,charge,strike,bomb,ram,spout};
}

