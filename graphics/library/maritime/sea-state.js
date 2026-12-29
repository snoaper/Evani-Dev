// What the wind has made of the sea: height and period of the waves, how far
// their crests are squeezed and how much of the water is white.
const G0=9.80665;
// Wavelengths in metres that each tile of ocean.wgsl carries.
export const TILE_BANDS=[[16.5,1021],[3.2,16.5],[.61,3.2],[.075,.61]];

// Wind sea in open water, held back where land lies upwind. The growth with
// fetch is that of the JONSWAP experiment.
export function windSea(wind,fetch=Infinity){
  const U=Math.max(.5,wind);
  let height=.0215*U*U/(1+(U/24)**2),period=Math.max(1.2,.86*U/Math.sqrt(1+(U/16)**2));
  if(fetch<2e6){
    const x=G0*Math.max(300,fetch)/(U*U);
    height=Math.min(height,.0016*Math.sqrt(x)*U*U/G0);
    period=Math.min(period,U*x**.33/(3.5*G0));
  }
  return {height,period:Math.max(.9,period)};
}
// Share of the sea that is white in a steady wind at 10 m, after Monahan and
// O'Muircheartaigh (1980).
export const whitecaps=wind=>Math.min(.45,3.84e-6*Math.max(0,wind)**3.41);

const shape=(x,sharp)=>{
  const i4=1/x**4,hump=(x-1)/(x<1?.07:.09);
  return i4*Math.exp(-i4+sharp*Math.exp(-.5*hump*hump))*Math.min(1,3.2/x);
};
// Number of standard deviations above which a share p of a bell curve lies.
export function beyond(p){
  const t=Math.sqrt(-2*Math.log(Math.max(1e-9,Math.min(.5,p))));
  return t-(2.30753+.27061*t)/(1+.99229*t+.04481*t*t);
}
// White water outlasts the crest that made it: LASTS turns the share of
// breaking crests on each tile into the share of white behind them. SHARE is
// how the breaking is split between the tiles when all of them are steep, and
// no crest breaks that is squeezed by less than LEAST.
const LASTS=[2.25,2.3,1.3,1],SHARE=[.55,.38,.07,0],LEAST=.12;
const steps=48;
export function seaState(w,out={}){
  const {height,period}=windSea(w.wind,w.fetch);
  const long=2*Math.PI/Math.max(4,w.swellPeriod||10),key=(w.wind*200|0)*7919+(height*1000|0)*31+(w.swell*200|0)+(long*1e4|0)*17;
  if(out.key===key)return out;
  out.key=key;
  // A young sea, outrun by its wind, is more sharply peaked than a grown one.
  const peak=2*Math.PI/period,young=Math.min(1,Math.max(0,w.wind*peak/G0-.8)/1.4);
  const sharp=Math.log(1.7+1.6*young);
  let sum=0;
  for(let i=0;i<160;i++){const x=.5+i*.05;sum+=shape(x,sharp)*.05}
  out.height=height;out.period=period;out.peak=peak;out.sharp=sharp;out.chop=1;
  out.density=height*height/16/(sum*peak);
  out.breaking??=[0,0,0,0];out.strain??=[0,0,0,0];
  let shares=0;
  TILE_BANDS.forEach(([least,most],n)=>{
    // Strain is slope turned on its side, so its variance is that of slope.
    const from=Math.sqrt(2*Math.PI*G0/most),to=Math.sqrt(2*Math.PI*G0/least),d=(to-from)/steps;
    let variance=0;
    for(let i=0;i<steps;i++){const o=from+(i+.5)*d;variance+=o**4/G0**2*out.density*shape(o/peak,sharp)*d}
    const wind=Math.sqrt(variance)*(n?1.08:1.25),swell=n?0:1.25*w.swell/4*long*long/G0;
    out.strain[n]=Math.max(.004,Math.hypot(wind,swell));
    out.breaking[n]=SHARE[n]*Math.min(1,(wind/.07)**2);shares+=out.breaking[n];
  });
  const white=whitecaps(w.wind);
  for(let n=0;n<TILE_BANDS.length;n++){
    const share=white*out.breaking[n]/(LASTS[n]*Math.max(1e-9,shares));
    out.breaking[n]=1-Math.max(LEAST,out.strain[n]*beyond(share));
  }
  return out;
}
