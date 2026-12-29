const eps=1e-7

function split(polygon,side){
  const inside=[],outside=[]
  let a=polygon.at(-1),f=side(...a)
  for(const b of polygon){
    const g=side(...b)
    if(f>eps&&g< -eps||f< -eps&&g>eps){
      const t=f/(f-g)
      const p=[a[0]+t*(b[0]-a[0]),a[1]+t*(b[1]-a[1])]
      inside.push(p);outside.push(p)
    }
    if(g>=-eps)inside.push(b)
    if(g<=eps)outside.push(b)
    a=b;f=g
  }
  return [inside,outside]
}

function subtract(poly,planes){
  if(planes.some(test=>poly.every(p=>test(...p)<=eps)))return [poly]
  const pieces=[]
  for(const test of planes){
    const [inside,outside]=split(poly,test)
    if(outside.length>=3)pieces.push(outside)
    if(inside.length<3)break
    poly=inside
  }
  return pieces
}

export { split, subtract }
