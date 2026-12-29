import * as T from 'three'

// Wear fields for every armoured vehicle, at the scale a chase camera can
// see: 1.5 to 30 cm. armourCoat.webp holds grey planes (see the bake in
// scripts/bake-armour-coat.mjs). They become two mipmapped textures:
//   wear  R paint loss  G grime  B run-off  A thrown mud   (rank equalised)
//   skin  RG slope of rolled or cast plate  B scuffs  A caked mud
const cache=new WeakMap()
let plain

function texture(data,n,name){
 const map=new T.DataTexture(data,n,n,T.RGBAFormat,T.UnsignedByteType)
 map.name=name
 map.wrapS=map.wrapT=T.RepeatWrapping
 map.minFilter=T.LinearMipmapLinearFilter;map.magFilter=T.LinearFilter
 map.generateMipmaps=true;map.anisotropy=8
 map.needsUpdate=true
 return map
}
// plane(k,i) reads one byte. Slopes come from a 3 x 3 kernel, which also
// removes the last of the compression blocks from the relief.
function pack(n,plane){
 const wear=new Uint8Array(n*n*4),skin=new Uint8Array(n*n*4),m=n-1
 const h=(x,y)=>plane(4,(y&m)*n+(x&m)),gain=n/1024*3.1
 for(let y=0;y<n;y++)for(let x=0;x<n;x++){
   const i=y*n+x,k=4*i
   wear[k]=plane(0,i);wear[k+1]=plane(1,i);wear[k+2]=plane(2,i);wear[k+3]=plane(3,i)
   const l=h(x-1,y-1)+2*h(x-1,y)+h(x-1,y+1),r=h(x+1,y-1)+2*h(x+1,y)+h(x+1,y+1)
   const t=h(x-1,y-1)+2*h(x,y-1)+h(x+1,y-1),b=h(x-1,y+1)+2*h(x,y+1)+h(x+1,y+1)
   skin[k]=Math.max(0,Math.min(255,128+(r-l)*gain*.5))
   skin[k+1]=Math.max(0,Math.min(255,128+(b-t)*gain*.5))
   skin[k+2]=plane(5,i);skin[k+3]=plane(6,i)
 }
 return {wear:texture(wear,n,'Armour wear'),skin:texture(skin,n,'Armour skin')}
}

// Missions that never fetch the pack still get believable, softer wear.
function sketch(n=128){
 let seed=0x3c71a9
 const random=()=>((seed=Math.imul(seed,1664525)+1013904223>>>0)/4294967296)
 const smooth=x=>x*x*(3-2*x)
 function noise(a,b){
   const g=Float32Array.from({length:a*b},random)
   return (x,y)=>{
     const u=x*a/n,v=y*b/n,i=Math.floor(u),j=Math.floor(v),p=smooth(u-i),q=smooth(v-j)
     const at=(c,r)=>g[c%a+a*(r%b)]
     return (at(i,j)*(1-p)+at(i+1,j)*p)*(1-q)+(at(i,j+1)*(1-p)+at(i+1,j+1)*p)*q
   }
 }
 function field(parts){
   const v=new Float32Array(n*n)
   for(let i=0;i<v.length;i++)for(const [f,w] of parts)v[i]+=w*f(i%n,Math.floor(i/n))
   const order=Array.from(v.keys()).sort((a,b)=>v[a]-v[b]),out=new Uint8Array(n*n)
   order.forEach((i,k)=>{out[i]=255*k/v.length})
   return out
 }
 const fine=noise(64,64),mid=noise(23,23),slow=noise(7,7),tall=noise(61,3),wide=noise(17,2)
 const planes=[field([[fine,.6],[mid,.5],[slow,.3]]),field([[slow,.7],[mid,.35],[fine,.1]]),
   field([[tall,.7],[wide,.4]]),field([[mid,.5],[fine,.5],[slow,.3]]),field([[fine,.5],[mid,.4]]),
   new Uint8Array(n*n),field([[fine,.5],[mid,.5]])]
 return pack(n,(k,i)=>planes[k][i])
}

/** @param {import('three').Texture} [sheet] photos.armourCoat */
export function coatMaps(sheet,low=false){
 const image=sheet?.image
 if(!image?.width||typeof document==='undefined')return plain??=sketch()
 if(cache.has(image))return cache.get(image)
 const n=low?512:1024,canvas=document.createElement('canvas')
 canvas.width=4*n;canvas.height=2*n
 const c=canvas.getContext('2d',{willReadFrequently:true})
 c.drawImage(image,0,0,4*n,2*n)
 const {data}=c.getImageData(0,0,4*n,2*n)
 const maps=pack(n,(k,i)=>data[4*(((k>>2)*n+Math.floor(i/n))*4*n+(k&3)*n+i%n)])
 canvas.width=canvas.height=1
 cache.set(image,maps)
 return maps
}
