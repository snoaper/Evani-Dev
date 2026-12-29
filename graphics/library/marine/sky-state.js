// What stands in the sky and how the film is exposed for it.
const clamp=(a,b,c)=>Math.max(b,Math.min(a,c));
const ramp=(a,b,x)=>{const t=clamp((x-a)/(b-a),0,1);return t*t*(3-2*t)};

// Strength of sunlight on film by the height of the Sun in degrees. A camera
// opens up as the light goes, but by less than the light fails.
const FILM=[[-14,3.4],[-9,3.05],[-6,2.4],[-4,1.92],[-2,1.5],[0,1.13],[2,.78],[5,.48],[10,.24],[20,.06],[35,0],[90,0]];
export function film(degrees){
  let i=1;
  while(i<FILM.length-1&&degrees>FILM[i][0])i++;
  const [a,p]=FILM[i-1],[b,q]=FILM[i],f=clamp((degrees-a)/(b-a),0,1);
  return 10**(p+(q-p)*f);
}
// Clouds from cover, humidity, warmth and rain. Their base lies where rising
// air grows damp enough to form them, 125 m for every degree between the
// temperature and the dew point.
export function cloudsFor(w,out){
  const damp=clamp(w.humidity??.76,.4,.98),tropic=1-ramp(20,36,Math.abs(w.latitude??40));
  const heap=clamp(1.12-1.02*w.cover+.38*tropic,.1,1);
  out.cover=clamp(w.cover*1.02-.02,0,1.06);
  out.base=clamp(.025*(1-damp)*100,.3,1.5)*(1-.25*w.rain);
  out.heap=heap;
  out.depth=.75+1.25*heap+1.1*w.rain;
  out.water=13*(1+.9*w.rain+.35*w.storm);
  out.ice=.62*(1-ramp(.72,.98,w.cover));
  out.fleece=.5*(1-ramp(.78,.98,w.cover))*(1-.55*tropic);
  return out;
}
