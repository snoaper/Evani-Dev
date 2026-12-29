// Periodic stone relief. RG encodes a signed gradient, B holds mineral deposits,
// and A records pitting. Upload as a linear, repeating RGBA8 texture.
export function mineralDetail(seed,n=512) {
  if(!Number.isInteger(seed)||!Number.isInteger(n)||n<32||n>2048||(n&(n-1)))
    throw RangeError('Supply an integer seed and power-of-two size, 32 to 2048')
  const area=n*n,data=new Uint8Array(4*area)
  const h=new Float32Array(area),deposit=new Float32Array(area),pits=new Float32Array(area)
  const random=()=>((seed=(Math.imul(seed,1664525)+1013904223)>>>0)/4294967296)
  for(let m=4;m<=n/2;m*=2){
    const grid=Float32Array.from({length:m*m},random)
    const weight=1/Math.pow(m/4,.78)
    for(let j=0;j<n;j++){
      const v=j*m/n,l=Math.floor(v),t=v-l,y=t*t*(3-2*t)
      const a=l*m,b=(l+1)%m*m
      for(let i=0;i<n;i++){
        const u=i*m/n,k=Math.floor(u),r=u-k,x=r*r*(3-2*r),q=(k+1)%m
        const f=(grid[a+k]*(1-x)+grid[a+q]*x)*(1-y)+(grid[b+k]*(1-x)+grid[b+q]*x)*y-.5
        const id=n*j+i
        h[id]+=f*weight
        if(m<=32)deposit[id]+=f*weight
        else pits[id]+=f*.32
      }
    }
  }
  for(let k=0;k<1520*area/262144;k++){
    const x=random()*n,y=random()*n,r=.51+random()**3*3.25,d=.025+.068*random()
    for(let i=Math.floor(x-r);i<x+r+1;i++)for(let j=Math.floor(y-r);j<y+r+1;j++){
      const m=Math.max(0,1.-((x-i)**2+(y-j)**2)/(r*r))
      const q=((j+n)%n)*n+(i+n)%n
      h[q]-=m*d;pits[q]-=m*.33
    }
  }
  const byte=x=>Math.round(Math.max(0,Math.min(x,255)))
  for(let j=0;j<n;j++)for(let i=0;i<n;i++){
    const id=j*n+i
    data[id*4]=byte(128+(h[j*n+(i+n-1)%n]-h[j*n+(i+1)%n])*1330)
    data[id*4+1]=byte(128+(h[((j+n-1)%n)*n+i]-h[((j+1)%n)*n+i])*1330)
    data[id*4+2]=byte(128+300*deposit[id])
    data[id*4+3]=byte(156+300*pits[id])
  }
  return data
}
