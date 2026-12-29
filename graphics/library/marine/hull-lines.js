// The waterline of every drawn hull, measured on its own mesh, so that bow
// waves, foam and wash follow the plating of each class.
export const LINE_FLOATS=32,LINE_STATIONS=28;
const FLOAT_STRIDE=12;

// x of the stem and of the stern at the waterline, tangent of half the angle
// at which the bow opens, greatest half-breadth, then half-breadths from stem
// to stern at (n/27)^1.5 of the length, closest together at the bow.
export function waterline({v,i,length,beam}){
  const N=480,cut=new Float32Array(N+1).fill(-1),limit=.56*beam;
  const cell=x=>(x/length+.5)*N;
  let stem=-Infinity,stern=Infinity;
  const xs=[0,0],ys=[0,0];
  for(let t=0;t<i.length;t+=3){
    let n=0;
    for(let k=0;k<3&&n<2;k++){
      const a=i[t+k]*FLOAT_STRIDE,b=i[t+(k+1)%3]*FLOAT_STRIDE,za=v[a+2],zb=v[b+2];
      if(za>0===zb>0)continue;
      const f=za/(za-zb);
      xs[n]=v[a]+(v[b]-v[a])*f;ys[n++]=Math.abs(v[a+1]+(v[b+1]-v[a+1])*f);
    }
    if(n<2||Math.max(ys[0],ys[1])>limit)continue;
    stem=Math.max(stem,xs[0],xs[1]);stern=Math.min(stern,xs[0],xs[1]);
    const from=xs[0]<xs[1]?0:1,to=1-from,c0=Math.max(0,Math.ceil(cell(xs[from]))),c1=Math.min(N,Math.floor(cell(xs[to])));
    for(let c=c0;c<=c1;c++){
      const x=(c/N-.5)*length,f=(x-xs[from])/Math.max(1e-6,xs[to]-xs[from]);
      cut[c]=Math.max(cut[c],ys[from]+(ys[to]-ys[from])*f);
    }
  }
  const out=new Float32Array(LINE_FLOATS);
  if(!(stem-stern>.4*length)){
    // Nothing drawn at the waterline: fall back to a plain ship form.
    stem=.48*length;stern=-.49*length;
    for(let c=0;c<=N;c++){
      const u=(.48-(c/N-.5))/.97;
      cut[c]=u<0||u>1?-1:.5*beam*(1-Math.max(0,1-u/.42)**1.75)*(1-.6*Math.max(0,(u-.7)/.3)**2.4);
    }
  }
  const half=x=>{
    if(x>=stem||x<=stern)return 0;
    const at=Math.max(0,Math.min(N,cell(x)));
    let lo=Math.floor(at),hi=Math.ceil(at);
    while(lo>0&&cut[lo]<0)lo--;
    while(hi<N&&cut[hi]<0)hi++;
    const a=Math.max(0,cut[lo]),b=Math.max(0,cut[hi]);
    return hi>lo?a+(b-a)*(at-lo)/(hi-lo):a;
  };
  const span=stem-stern;
  out[0]=stem;out[1]=stern;
  out[2]=Math.max(.05,Math.min(.45,(half(stem-.12*span)-half(stem-.02*span))/(.1*span)));
  for(let n=0;n<LINE_STATIONS;n++){
    out[4+n]=half(stem-span*(n/(LINE_STATIONS-1))**1.5);
    out[3]=Math.max(out[3],out[4+n]);
  }
  return out;
}
export function makeHullLines(device,buf,ships=128){
  const data=new Float32Array(ships*LINE_FLOATS);
  const buffer=buf(data.byteLength,GPUBufferUsage.STORAGE,'Waterlines of the fleet');
  return {buffer,
    set(index,line){if(line)data.set(line,index*LINE_FLOATS)},
    flush(count){device.queue.writeBuffer(buffer,0,data,0,count*LINE_FLOATS)}};
}
