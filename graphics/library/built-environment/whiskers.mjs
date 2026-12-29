const {PI,cos,sin,max,min,sqrt}=Math

function whiskers({finish,surface},p,style,face){
  finish(.69,0,2,0)
  function point(x,y,amount,depth=0){
    const t=min(1,max(0,(y-634)/57)),u=min(1,max(0,(634-y)/26))
    const width=52+21*t-26*u,d=69+27*t-33*u
    const z=-46+18*t-19*u-d*sqrt(max(0,1-(x/width)**2))
    return [...face(x,y,z-1.5-depth),p.brow,amount]
  }
  if(style==='burns'){
    for(const s of [-1,1]){
      const strip=[[.97,.93,682],[.99,.91,702],[.99,.9,723]].map(([a,b,y])=>{
        const w=73+3*(y-691)/39
        return [a,b].map(v=>[...face(s*w*v,y,-27-97*sqrt(1-v*v)),p.brow,.83])
      })
      surface(1,s>0?strip:strip.reverse())
    }
    return
  }
  const thick=style==='full'?4:style==='short'?0:2
  const upper=[[-27,657,654],[-20,667,658],[-10,672,662],[-4,673,663],[0,670,664],
    [4,673,663],[10,672,662],[20,667,658],[27,657,654]]
  surface(1,upper.map(([x,hi,lo])=>[point(x,hi,.91),point(x,lo,.68,thick)]))
  if(style==='moustache')return
  const jaw=[[0,642,608],[13,641,612],[22,649,617],[29,661,622]]
  if(style!=='circle')jaw.push([40,664+thick,631],[51,671+thick,648],[61,681+thick,668])
  const span=jaw.slice(1).reverse().map(([x,...ys])=>[-x,...ys]).concat(jaw)
  surface(1,span.map(([x,hi,lo])=>[
    point(x,hi,1),point(x,(hi+lo)*.5,.85,thick),point(x,lo,.61,thick)
  ]))
}

export { whiskers }
