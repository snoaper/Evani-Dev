import {CAST,smokeDepth} from './fx-puffs.js';

// The shade that smoke throws on the sea, on ships and on itself. The puffs are laid,
// nearest to the sun first, on a square of cells at right angles to the sunlight. What
// already lies in a cell is the shade on the next puff there. The sum is the shade on
// everything below. The work is spread over some frames, so the shade is a tenth of a
// second old. lamps.js sends it with the lamps and lamps.wgsl reads it.
export const SHADE_SIDE=160;
const CELL=6,HALF=SHADE_SIDE*CELL/2,BINS=256,DEEP=2600,CHUNK=130,ROWS=32,STEPS=512,FINE=80;
const clamp=(v,lo,hi)=>Math.max(lo,Math.min(hi,v));

// ways: x and y of the level axis, x and y of the axis up the light for a point of the
// sea, where the square begins on both, cells in a metre, 1 when there is shade at all.
export const shade={turn:0,ways:new Float32Array(8),light:new Uint8Array(SHADE_SIDE**2).fill(255)};
const DIM=Uint8Array.from({length:STEPS},(_,i)=>Math.round(255*Math.exp(-i/FINE)));
// The shaders ask cloudShadow() how much sun there is. With this the smoke counts too.
export const smoky=wgsl=>wgsl.replace('fn cloudShadow(','fn clearSun(')+'fn cloudShadow(xy:vec2f)->f32{return clearSun(xy)*smokeShade(xy);}\n';

export function makeShade(p){
  const cells=SHADE_SIDE**2,veil=new Float32Array(cells),next=new Uint8Array(cells).fill(255);
  // Rows that smoke lies over in this round and in the last. The others stay as they are.
  const used=new Uint8Array(SHADE_SIDE),before=new Uint8Array(SHADE_SIDE);
  const list=new Uint16Array(p.limit),bin=new Uint8Array(p.limit),order=new Uint16Array(p.limit),starts=new Uint32Array(BINS+1);
  let phase=0,count=0,done=0,ax=1,ay=0,rise=1,flat=0,u0=0,v0=0;

  function begin(sun,at){
    flat=Math.hypot(sun.x,sun.y);rise=sun.z;
    ax=flat>1e-4?sun.x/flat:1;ay=flat>1e-4?sun.y/flat:0;
    const mid=at.x*ax+at.y*ay;
    u0=Math.round((at.y*ax-at.x*ay)/CELL)*CELL-HALF;
    v0=Math.round((mid*rise-14*flat)/CELL)*CELL-HALF;
    veil.fill(0);starts.fill(0);before.set(used);used.fill(0);count=done=0;
    const {x,y,z,age,kind}=p,edge=2*HALF+60;
    for(let i=0;i<p.count;i++){
      if(!CAST[kind[i]]||age[i]<0)continue;
      const a=x[i]*ax+y[i]*ay,u=y[i]*ax-x[i]*ay-u0,v=a*rise-z[i]*flat-v0;
      if(!(u>-60&&v>-60&&u<edge&&v<edge))continue;
      const b=clamp((.5-((a-mid)*flat+z[i]*rise)/DEEP)*BINS,0,BINS-1)|0;
      bin[count]=b;list[count++]=i;starts[b+1]++;
    }
    for(let b=0;b<BINS;b++)starts[b+1]+=starts[b];
    for(let n=0;n<count;n++)order[starts[bin[n]]++]=list[n];
    phase=1;
  }
  function lay(){
    const {x,y,z,r,grow,age,kind}=p,end=Math.min(count,done+CHUNK);
    for(;done<end;done++){
      const i=order[done];
      // The pool has moved on a little since the list was made.
      if(i>=p.count||!CAST[kind[i]]||age[i]<0)continue;
      const size=r[i]+grow[i]*Math.sqrt(age[i]),u=(y[i]*ax-x[i]*ay-u0)/CELL,v=((x[i]*ax+y[i]*ay)*rise-z[i]*flat-v0)/CELL;
      const cx=Math.floor(u),cy=Math.floor(v);
      if(cx>=0&&cy>=0&&cx<SHADE_SIDE&&cy<SHADE_SIDE)p.shade[i]+=(1-Math.exp(-.7*veil[cy*SHADE_SIDE+cx])-p.shade[i])*.6;
      const thick=CAST[kind[i]]*smokeDepth(p,i,size);
      if(thick<.015)continue;
      const wide=size*.85/CELL;
      if(wide<.9){
        // Less than a cell: what it takes from the light goes to the four around it.
        const all=thick*1.57*wide*wide,fx=u-.5,fy=v-.5,x0=Math.floor(fx),y0=Math.floor(fy),sx=fx-x0,sy=fy-y0;
        if(x0<0||y0<0||x0>=SHADE_SIDE-1||y0>=SHADE_SIDE-1)continue;
        const o=y0*SHADE_SIDE+x0;
        used[y0]=used[y0+1]=1;
        veil[o]+=all*(1-sx)*(1-sy);veil[o+1]+=all*sx*(1-sy);veil[o+SHADE_SIDE]+=all*(1-sx)*sy;veil[o+SHADE_SIDE+1]+=all*sx*sy;
        continue;
      }
      const x0=Math.max(0,Math.floor(u-wide)),x1=Math.min(SHADE_SIDE-1,Math.floor(u+wide)),y0=Math.max(0,Math.floor(v-wide)),y1=Math.min(SHADE_SIDE-1,Math.floor(v+wide)),s=1/wide;
      for(let yy=y0;yy<=y1;yy++){
        const dy=(yy+.5-v)*s,left=1-dy*dy,o=yy*SHADE_SIDE;
        used[yy]=1;
        for(let xx=x0;xx<=x1;xx++){
          const dx=(xx+.5-u)*s,q=left-dx*dx;
          if(q>0)veil[o+xx]+=thick*q;
        }
      }
    }
    if(done>=count){phase=2;done=0}
  }
  function show(){
    for(let left=ROWS;done<SHADE_SIDE&&left>0;done++){
      if(!used[done]&&!before[done])continue;
      left--;
      const o=done*SHADE_SIDE,rim=done<1||done>SHADE_SIDE-2;
      for(let x=0;x<SHADE_SIDE;x++)next[o+x]=rim||x<1||x>SHADE_SIDE-2?255:DIM[Math.min(STEPS-1,veil[o+x]*FINE|0)];
    }
    if(done<SHADE_SIDE)return;
    shade.light.set(next);
    shade.ways.set([-ay,ax,ax*rise,ay*rise,u0,v0,1/CELL,count?1:0]);
    shade.turn++;phase=0;
  }
  function clear(){phase=0;shade.ways.fill(0);shade.turn++}
  return {
    // One frame's share of the work. sun is the way to it, at the ship the square lies over.
    step(sun,at){
      if(!(sun?.z>.035)){if(shade.ways[7])clear();return}
      if(phase===0)begin(sun,at);
      else if(phase===1)lay();
      else show();
    },
    clear
  };
}
