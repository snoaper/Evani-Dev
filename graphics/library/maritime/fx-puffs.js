// Every soft puff in the battle: smoke, steam, spray, flame and glow. The pool
// is a set of fixed columns, so a frame moves, sorts and packs it without
// creating an object. fx-soft.wgsl draws what pack() writes.
export const PUFF_LIMIT=4096,PUFF_FLOATS=16;

// Palette rows and pictures match PALETTE in fx-soft.wgsl and CLOUDS in fx-soft.js.
// drag and settle are rates per second at which a puff takes up the wind and
// loses its climb. lift is the climb it keeps. thin is how optical depth drops
// with width. wear runs from birth to death, and spend is the time in seconds in
// which fresh colour turns to spent. A column stands on the sea and rises to the
// height its launch speed vz gives it.
const KINDS={
  stack:   {row:0, from:0, span:9,drag:1.1,settle:.55,lift:.9,thin:.95,wear:[.04,.74],spend:26,show:.1,cool:0},
  coal:    {row:1, from:0, span:6,drag:1.1,settle:.5,lift:1,thin:.86,wear:[0,.68],spend:34,show:.1,cool:0},
  haze:    {row:2, from:5, span:7,drag:1.1,settle:.6,lift:.9,thin:.95,wear:[.16,.82],spend:12,show:.14,cool:0},
  diesel:  {row:3, from:5, span:7,drag:1.4,settle:1.1,lift:.35,thin:1.05,wear:[.2,.9],spend:4,show:.1,cool:0},
  cordite: {row:4, from:0, span:9,drag:2.4,settle:1.3,lift:.42,thin:1.2,wear:[0,.9],spend:5,show:.03,cool:5},
  pyre:    {row:5, from:0, span:6,drag:.85,settle:.3,lift:3.1,thin:.74,wear:[0,.7],spend:40,show:.12,cool:1.5},
  steam:   {row:6, from:0, span:9,drag:1.6,settle:.8,lift:1.5,thin:1.05,wear:[.04,.95],spend:3,show:.05,cool:0},
  screen:  {row:7, from:3, span:7,drag:1.3,settle:1.4,lift:.1,thin:.7,wear:[.05,.7],spend:30,show:.3,cool:0},
  spray:   {row:8, from:9, span:3,drag:.9,settle:.8,lift:-.7,thin:1,wear:[.2,.98],spend:4,show:.12,cool:0},
  column:  {row:8, from:12,span:1,drag:0,settle:0,lift:0,thin:.5,wear:[0,1],spend:6,show:.03,cool:0,streak:1,column:1},
  curtain: {row:8, from:13,span:1,drag:0,settle:0,lift:0,thin:.8,wear:[.05,1],spend:6,show:.5,cool:0,streak:1,column:1},
  dome:    {row:8, from:0, span:5,drag:1.2,settle:1.3,lift:-7,thin:.7,wear:[.02,.95],spend:4,show:.03,cool:0},
  earth:   {row:9, from:0, span:9,drag:1.1,settle:.7,lift:.1,thin:.9,wear:[0,.84],spend:6,show:.04,cool:5},
  flame:   {row:10,from:14,span:2,drag:1.7,settle:.7,lift:7,thin:.4,wear:[.02,.95],spend:1,show:.06,cool:.9,streak:1},
  flash:   {row:10,from:14,span:2,drag:7,settle:7,lift:0,thin:.2,wear:[0,.7],spend:1,show:.004,cool:5,streak:1},
  fireball:{row:5, from:0, span:5,drag:2.1,settle:.9,lift:4.4,thin:.6,wear:[0,.72],spend:30,show:.02,cool:1.25},
  flak:    {row:11,from:0, span:5,drag:2.6,settle:2.6,lift:.1,thin:.8,wear:[0,.8],spend:9,show:.02,cool:9},
  glow:    {row:0, from:0, span:1,drag:3,settle:3,lift:0,thin:0,wear:[0,0],spend:1,show:0,cool:0,glow:1}
};
const NAMES=Object.keys(KINDS);
export const KIND=Object.freeze(Object.fromEntries(NAMES.map((name,i)=>[name,i])));
// Palette rows for thrown water: clean, coloured by dye, or fouled by the burst.
export const WATER=Object.freeze({clear:8,red:12,pink:13,blue:14,yellow:15,black:16,dirty:17});
const column=read=>Float32Array.from(NAMES,name=>read(KINDS[name]));
const ROW=column(k=>k.row),FROM=column(k=>k.from),SPAN=column(k=>k.span),DRAG=column(k=>k.drag),SETTLE=column(k=>k.settle),
  LIFT=column(k=>k.lift),THIN=column(k=>k.thin),WORN=column(k=>k.wear[0]),SPENT=column(k=>k.wear[1]),SPEND=column(k=>k.spend),
  SHOW=column(k=>k.show),COOL=column(k=>k.cool),STREAK=column(k=>k.streak||0),GLOW=column(k=>k.glow||0),STANDS=column(k=>k.column||0),
  SMOKE=Float32Array.from(NAMES,name=>['stack','coal','haze','diesel','cordite','pyre','screen','steam'].includes(name)?1:0);
// How much of the sunlight each kind takes, for fx-shade.js. Water and flame let it by.
const TAKES={stack:1.1,coal:1.1,haze:.9,diesel:.8,cordite:1,pyre:1.1,steam:.45,screen:.9,earth:1,fireball:.9,flak:.9};
export const CAST=Float32Array.from(NAMES,name=>TAKES[name]||0);
const G=9.80665;
const clamp=(v,lo,hi)=>Math.max(lo,Math.min(hi,v));
// Height of a thrown column: up at its launch speed, then a slower fall as it turns to spray.
export function columnTop(speed,t){
  const peak=speed/G,H=speed*speed/(2*G);
  return Math.max(0,t<peak?speed*t-G*t*t/2:H-.26*G*(t-peak)*(t-peak));
}

const FIELDS=['x','y','z','vx','vy','vz','r','grow','life','age','turn','spin','dense','heat','seed','nx','ny','nz','tall','picture','row','shade'];
const BUCKETS=1088;
// Optical depth through the middle of a puff that has grown to size.
export function smokeDepth(p,i,size){
  const k=p.kind[i],t=p.age[i],u=t/p.life[i];
  return p.dense[i]*Math.min(1,(t+.004)/(SHOW[k]+.004))*(1-u*u*u)*Math.pow(p.r[i]/size,THIN[k]);
}

export function makePuffs(limit=PUFF_LIMIT){
  const p={count:0,limit,shown:0,area:0};
  for(const name of FIELDS)p[name]=new Float32Array(limit);
  p.kind=new Uint8Array(limit);
  // Set mine to 1 while the captain's own ship adds her smoke.
  p.mine=0;p.own=new Uint8Array(limit);
  const columns=[...FIELDS.map(name=>p[name]),p.kind,p.own];
  const soft=new Float32Array(NAMES.length),rise=new Float32Array(NAMES.length);
  const starts=new Uint32Array(BUCKETS+1),keys=new Uint16Array(limit),near=new Uint32Array(limit),order=new Uint32Array(limit);
  const real=new Float32Array(1),bits=new Uint32Array(real.buffer);
  let state=0x51f3a2c7;

  // Looks only. The simulation keeps its own generator, which this never touches.
  p.random=()=>{
    state=(Math.imul(state,1664525)+1013904223)>>>0;
    return state/4294967296;
  };
  p.signed=()=>p.random()*2-1;
  p.clear=()=>{p.count=p.shown=p.area=0;state=0x51f3a2c7};

  // Returns the slot, whose columns the caller may adjust, or -1 when full. A
  // negative age holds a puff back until its moment.
  p.add=(kind,x,y,z,r,life,vx=0,vy=0,vz=0,dense=1)=>{
    if(p.count>=limit)return -1;
    const i=p.count++,seed=p.random();
    p.kind[i]=kind;p.own[i]=p.mine;p.x[i]=x;p.y[i]=y;p.z[i]=z;p.vx[i]=vx;p.vy[i]=vy;p.vz[i]=vz;
    p.r[i]=r;p.grow[i]=r*.5;p.life[i]=life;p.age[i]=0;p.dense[i]=dense;p.heat[i]=0;p.seed[i]=seed;
    p.turn[i]=seed*47;p.spin[i]=(p.random()-.5)*.3;p.nx[i]=p.ny[i]=p.nz[i]=p.shade[i]=0;p.tall[i]=1;
    p.picture[i]=FROM[kind]+Math.floor(p.random()*SPAN[kind]);p.row[i]=ROW[kind];
    return i;
  };
  function drop(i){
    const last=--p.count;
    if(i!==last)for(const c of columns)c[i]=c[last];
  }

  p.step=(dt,windX,windY)=>{
    if(!(dt>0))return;
    for(let k=0;k<NAMES.length;k++){soft[k]=-Math.expm1(-dt*DRAG[k]);rise[k]=-Math.expm1(-dt*SETTLE[k])}
    const {x,y,z,vx,vy,vz,age,life,turn,spin,kind,r}=p;
    for(let i=p.count-1;i>=0;i--){
      const k=kind[i];
      age[i]+=dt;
      if(age[i]>=life[i]||z[i]< -r[i]*.8-1){drop(i);continue}
      if(STANDS[k]||age[i]<0)continue;
      vx[i]+=(windX-vx[i])*soft[k];
      vy[i]+=(windY-vy[i])*soft[k];
      vz[i]+=(LIFT[k]-vz[i])*rise[k];
      x[i]+=vx[i]*dt;y[i]+=vy[i]*dt;z[i]+=vz[i]*dt;
      turn[i]+=spin[i]*dt;
    }
  };

  // Write the puffs in view, farthest first. Returns how many.
  // Smoke nearer than open metres is thinned, so that a captain can see his own ship.
  // His own smoke also keeps clear of the line from the eye to aim, the ship he fights.
  p.pack=(out,eye,look,half,aspect,offset=0,open=0,aim=null)=>{
    const len=Math.hypot(look.x,look.y)||1,rx=-look.y/len,ry=look.x/len;
    const ux=-look.x*look.z/len,uy=-look.y*look.z/len;
    const wide=half*aspect,sideways=Math.hypot(1,wide),upright=Math.hypot(1,half);
    const {x,y,z,r,grow,life,age,turn,dense,heat,seed,nx,ny,nz,tall,picture,row,shade,kind,own,vx,vy,vz}=p;
    let ax=0,ay=0,az=0,reach=0;
    if(aim){
      ax=aim.x-eye.x;ay=aim.y-eye.y;az=aim.z-eye.z;reach=Math.sqrt(ax*ax+ay*ay+az*az)||1;
      ax/=reach;ay/=reach;az/=reach;
    }
    starts.fill(0);
    let seen=0,area=0;
    for(let i=0;i<p.count;i++){
      if(age[i]<0)continue;
      const dx=x[i]-eye.x,dy=y[i]-eye.y,dz=z[i]-eye.z-(dx*dx+dy*dy)/12742000;
      const depth=dx*look.x+dy*look.y+dz*look.z;
      if(depth< -160)continue;
      const wideness=r[i]+grow[i]*Math.sqrt(age[i]),square=dx*dx+dy*dy+dz*dz;
      // Right on the lens a puff is clear, so it need not be drawn.
      if(square<wideness*wideness*.2&&!GLOW[kind[i]])continue;
      const size=STANDS[kind[i]]?columnTop(vz[i],age[i]):wideness*Math.max(1,tall[i]);
      if(depth< .4-size)continue;
      if(Math.abs(dx*rx+dy*ry)>depth*wide+size*sideways||Math.abs(dx*ux+dy*uy+dz*len)>depth*half+size*upright)continue;
      real[0]=square+.25;
      // Exponent and five mantissa bits of the squared range: a logarithm for free.
      const key=BUCKETS-1-Math.min(BUCKETS-1,Math.max(0,(bits[0]>>>18)-4000));
      keys[seen]=key;near[seen++]=i;starts[key+1]++;
      const s=size/(Math.max(size*.5,depth)*half);
      area+=s*s*.785/aspect;
    }
    for(let k=0;k<BUCKETS;k++)starts[k+1]+=starts[k];
    for(let n=0;n<seen;n++)order[starts[keys[n]]++]=near[n];
    let o=offset*PUFF_FLOATS;
    const room=out.length/PUFF_FLOATS-offset;
    // When the buffer is short the farthest are the ones to miss.
    for(let n=Math.max(0,seen-room);n<seen;n++,o+=PUFF_FLOATS){
      const i=order[n],k=kind[i],t=age[i],u=t/life[i];
      const size=r[i]+grow[i]*Math.sqrt(t);
      out[o]=x[i];out[o+1]=y[i];out[o+2]=z[i];out[o+3]=size;
      out[o+4]=STREAK[k]?-100:turn[i];out[o+5]=tall[i];
      if(STANDS[k]){
        const half=Math.max(.2,columnTop(vz[i],t)*.53);
        out[o+2]=half-.35;out[o+5]=half/size;
      }
      if(GLOW[k]){
        out[o+6]=-dense[i];out[o+7]=nx[i];out[o+10]=heat[i]*(1-u)*(1-u);
        // How bright and how wide its path on the water is.
        out[o+12]=ny[i];out[o+13]=nz[i];out[o+14]=0;
      }else{
        let thin=0;
        out[o+6]=smokeDepth(p,i,size);
        if(open>0&&SMOKE[k]){
          const dx=x[i]-eye.x,dy=y[i]-eye.y,dz=z[i]-eye.z,square=dx*dx+dy*dy+dz*dz,far=square/(open*open);
          let keep=far<1?.14+.86*far*far:1;
          const along=dx*ax+dy*ay+dz*az;
          if(own[i]&&along>0&&along<reach){
            // From the line of sight to the edge of the puff, against a gap that opens with the range.
            const gap=clamp((Math.sqrt(Math.max(0,square-along*along))-size*.55)/(along*half*.3+4),0,1);
            keep*=.08+.92*gap*gap*(3-2*gap);
          }
          out[o+6]*=keep;
          thin=1-keep;
        }
        // Smoke that has been thinned is torn as well, or it would show as pale discs.
        out[o+7]=Math.min(.95,WORN[k]+(SPENT[k]-WORN[k])*u+.4*thin);
        out[o+10]=heat[i]>0?heat[i]*Math.exp(-t*COOL[k]):0;
        if(STREAK[k]&&nx[i]===0&&ny[i]===0&&nz[i]===0){out[o+12]=vx[i];out[o+13]=vy[i];out[o+14]=vz[i]}
        else{out[o+12]=nx[i];out[o+13]=ny[i];out[o+14]=nz[i]}
      }
      // The picture is a whole number and the shade the puff stands in rides behind the point.
      out[o+8]=picture[i]+Math.min(.98,shade[i]);out[o+9]=row[i];out[o+11]=seed[i];out[o+15]=Math.min(1,t/SPEND[k]);
    }
    p.area=area;
    return p.shown=Math.min(seen,room);
  };
  return p;
}
