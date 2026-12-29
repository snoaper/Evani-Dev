export const pi=Math.PI,tau=2*pi
export const iron=0x29363e,slate=0x4c6168,ink=0x1b1120,soot=0x342c32,brick=0x9a5743,stone=0xb6a28e,ash=0x6f6360
export const ivory=0xd9cba9,white=0xcfcdbd,navy=0x16465b,blue=0x1c8498,orange=0xc4501f,rubber=0x1b2022,granite=0x887f7b,steel=0x8c9290
export const shell=0x442d46,vein=0x7d446d,bone=0xb994b7,plum=0x241d35
// Light: what the growth gives off, and the displays and lamps people brought.
export const cold=0x19bfff,violet=0x9a6bff,signal=0x4fd8e8,amber=0xffb347
export function noise(i){
 const n=Math.sin(87.612*i+15.03)*37928.247
 return n-Math.floor(n)
}
export const smooth=(a,b,x)=>{const t=Math.min(1,Math.max(0,(x-a)/(b-a)));return t*t*(3-2*t)}
