import {Box3,BufferGeometry,Float32BufferAttribute,Vector3} from 'three'

export function groundChunks(surface){
  const p=surface.attributes.position.array,index=surface.index.array
  const tile=384
  const cells=new Map(),sparse=new Map()
  const owners=new Uint16Array(index.length/3)
  function cell(map,x,y){
    const key=x+65536*y
    let group=map.get(key)
    if(!group){
      group={id:map.size,x,y,count:0,box:new Box3()}
      map.set(key,group)
    }
    return group
  }
  for(let i=0;i<index.length;i+=3){
    const a=3*index[i],b=3*index[i+1],c=3*index[i+2]
    const x=Math.floor((p[a]+p[b]+p[c])/(3*tile))
    const y=Math.floor((p[a+1]+p[b+1]+p[c+1])/(3*tile))
    const region=cell(cells,x,y)
    region.count+=3
    owners[i/3]=region.id
  }
  // Keep dense roads independent while merging adjacent lightly tessellated
  // outskirts. Traverse each row in alternating order for longer draw runs.
  const order=[]
  const regions=Array.from(cells.values(),r=>{
    if(r.count>3*1800){order.push(r);return r}
    const parent=cell(sparse,Math.floor(r.x/2),Math.floor(r.y/2))
    parent.count+=r.count
    return parent
  })
  for(const r of sparse.values()){
    r.x*=2;r.y*=2
    order.push(r)
  }
  order.sort((a,b)=>a.y-b.y||(a.y&1?b.x-a.x:a.x-b.x))
  let start=0
  for(const r of order){
    r.start=r.write=start
    start+=r.count
  }
  const point=new Vector3()
  const sorted=new index.constructor(index.length)
  for(let i=0;i<index.length;i+=3){
    const region=regions[owners[i/3]]
    for(let j=i;j<i+3;j++){
      sorted[region.write++]=index[j]
      region.box.expandByPoint(point.fromArray(p,3*index[j]))
    }
  }
  index.set(sorted)
  surface.index.needsUpdate=true
  return order.map(({start,count,box})=>({start,count,box}))
}
