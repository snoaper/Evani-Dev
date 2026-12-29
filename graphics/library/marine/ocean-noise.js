// One tiling texture that the sea reads instead of hashing noise in every
// pixel. R soft grain, G foam lace, B bubble foam, A streaks along U.
// G, B and A are equalised: a share c of their texels lies above 1-c, so foam
// that thins out breaks into threads at exactly the coverage it still has.
export const NOISE_SIZE=512;
const N=NOISE_SIZE,TEXELS=N*N;

function generator(seed){
  let a=seed>>>0;
  return ()=>{
    a=a+0x6d2b79f5>>>0;
    let t=Math.imul(a^a>>>15,1|a);
    t=t+Math.imul(t^t>>>7,61|t)^t;
    return ((t^t>>>14)>>>0)/4294967296;
  };
}
const ease=t=>t*t*t*(t*(t*6-15)+10);
// Periodic value noise with its own cell count along each side.
function addGrain(out,random,cellsX,cellsY,weight){
  const grid=Float32Array.from({length:cellsX*cellsY},random);
  for(let y=0;y<N;y++){
    const v=y*cellsY/N,j=Math.floor(v),fy=ease(v-j),row=j*cellsX,next=(j+1)%cellsY*cellsX;
    for(let x=0;x<N;x++){
      const u=x*cellsX/N,i=Math.floor(u),fx=ease(u-i),k=(i+1)%cellsX;
      const top=grid[row+i]+(grid[row+k]-grid[row+i])*fx,low=grid[next+i]+(grid[next+k]-grid[next+i])*fx;
      out[y*N+x]+=weight*(top+(low-top)*fy-.5);
    }
  }
}
// Distance from the wall between the two nearest cells, bent by a soft field.
function addWalls(out,random,bend,cells,width,weight){
  const px=Float32Array.from({length:cells*cells},random),py=Float32Array.from({length:cells*cells},random);
  const pull=.9;
  for(let y=0;y<N;y++)for(let x=0;x<N;x++){
    const at=y*N+x;
    const u=x*cells/N+pull*bend[at]+cells,v=y*cells/N+pull*bend[(y+211)%N*N+(x+89)%N]+cells;
    const i=Math.floor(u),j=Math.floor(v);
    let near=9,second=9;
    for(let b=j-1;b<=j+1;b++)for(let a=i-1;a<=i+1;a++){
      const k=b%cells*cells+a%cells,dx=a+px[k]-u,dy=b+py[k]-v,d=dx*dx+dy*dy;
      if(d<near){second=near;near=d}else if(d<second)second=d;
    }
    out[at]+=weight*Math.exp((Math.sqrt(near)-Math.sqrt(second))/width);
  }
}
function equalise(field){
  let low=Infinity,high=-Infinity;
  for(const v of field){if(v<low)low=v;if(v>high)high=v}
  const bins=8191,scale=bins/(high-low),rank=new Float32Array(bins+1);
  for(const v of field)rank[(v-low)*scale|0]++;
  for(let i=0,sum=0;i<=bins;i++){const n=rank[i];rank[i]=(sum+.5*n)/field.length;sum+=n}
  for(let i=0;i<field.length;i++)field[i]=rank[(field[i]-low)*scale|0];
}
export function bakeNoise(seed=0x5ea){
  const random=generator(seed);
  const field=()=>new Float32Array(TEXELS);
  const grain=field(),lace=field(),bubbles=field(),streaks=field();
  addGrain(grain,random,7,7,.5);addGrain(grain,random,15,15,.27);
  addGrain(grain,random,33,33,.15);addGrain(grain,random,71,71,.08);
  addWalls(lace,random,grain,8,.13,.52);addWalls(lace,random,grain,21,.17,.34);
  addWalls(lace,random,grain,53,.24,.17);
  addWalls(bubbles,random,grain,39,.2,.5);addWalls(bubbles,random,grain,97,.3,.38);
  addGrain(streaks,random,2,37,.42);addGrain(streaks,random,5,83,.33);addGrain(streaks,random,11,149,.25);
  for(let i=0;i<TEXELS;i++){lace[i]+=.62*grain[i];bubbles[i]+=.5*grain[i];streaks[i]+=.2*grain[i]}
  for(const f of [lace,bubbles,streaks])equalise(f);
  let level=new Uint8Array(TEXELS*4);
  for(let i=0;i<TEXELS;i++){
    level[i*4]=Math.max(0,Math.min(255,Math.round((.5+1.25*grain[i])*255)));
    level[i*4+1]=Math.round(lace[i]*255);
    level[i*4+2]=Math.round(bubbles[i]*255);
    level[i*4+3]=Math.round(streaks[i]*255);
  }
  const levels=[level];
  for(let size=N/2;size>=1;size/=2){
    const next=new Uint8Array(size*size*4),wide=size*8;
    for(let y=0;y<size;y++)for(let x=0;x<size;x++)for(let c=0;c<4;c++){
      const k=y*2*wide+x*8+c;
      next[(y*size+x)*4+c]=level[k]+level[k+4]+level[k+wide]+level[k+wide+4]+2>>2;
    }
    levels.push(level=next);
  }
  return levels;
}
export function makeOceanNoise(device){
  const levels=bakeNoise();
  const texture=device.createTexture({label:'Foam and grain',size:[N,N],format:'rgba8unorm',mipLevelCount:levels.length,
    usage:GPUTextureUsage.TEXTURE_BINDING|GPUTextureUsage.COPY_DST});
  levels.forEach((data,mipLevel)=>{
    const size=N>>mipLevel;
    device.queue.writeTexture({texture,mipLevel},data,{bytesPerRow:size*4},[size,size]);
  });
  return texture.createView();
}
