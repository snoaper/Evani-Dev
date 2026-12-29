import {BufferAttribute,BufferGeometry,Sphere} from 'three'

export function compactFaces(source,corners,end,snap){
  const remap=new Uint32Array(source.attributes.position.count)
  let vertices=0
  for(let i=0;i<end;i++){
    const id=corners[i]
    if(!remap[id])remap[id]=++vertices
    corners[i]=remap[id]-1
  }
  const g=new BufferGeometry()
  g.name=source.name
  const Index=vertices<=65536?Uint16Array:Uint32Array
  g.setIndex(new BufferAttribute(new Index(corners.subarray(0,end)),1))
  for(const [name,a] of Object.entries(source.attributes)){
    const width=a.itemSize,values=new a.array.constructor(vertices*width)
    const position=snap&&name==='position'
    for(let i=0;i<remap.length;i++)if(remap[i]){
      const to=(remap[i]-1)*width,from=(position?snap[i]:i)*width
      for(let j=0;j<width;j++)values[to+j]=a.array[from+j]
    }
    g.setAttribute(name,new BufferAttribute(values,width,a.normalized))
  }
  g.boundingSphere=source.boundingSphere.clone()
  return g
}

const fixtures=new Set(['signal-mast','signal-side-mast','street-lamp-post','sidewalk-lantern-bracket'])

const curb=new Set(['curb-transport','parked-motorcycle','curb-cruiser','curb-news',
  'curb-dolly','corner-service','street-furniture','sidewalk-scene'])

function reduce(source){
  const a=source.attributes.position,p=a.array,indices=source.index?.array
  const count=indices?.length??a.count
  if(count<4800||a.itemSize!==3||a.normalized||source.drawRange.start||
      source.drawRange.count!==Infinity||Object.values(source.attributes).some(v=>v.isInterleavedBufferAttribute))return source
  if(!source.boundingSphere)source.computeBoundingSphere()
  if(source.boundingSphere.radius>24)return source
  const cells=new Map(),snap=new Uint32Array(a.count)
  for(let i=0,j=0;i<a.count;i++,j+=3){
    const key=Math.round(p[j]/.022)+4096*Math.round(p[j+1]/.022)+16777216*Math.round(p[j+2]/.022)
    let id=cells.get(key)
    if(id===undefined){id=i;cells.set(key,id)}
    snap[i]=id
  }
  const corners=new Uint32Array(count)
  let end=0
  for(let i=0;i<count;i+=3){
    const a=indices?indices[i]:i,b=indices?indices[i+1]:i+1,c=indices?indices[i+2]:i+2
    if(snap[a]===snap[b]||snap[a]===snap[c]||snap[b]===snap[c])continue
    corners[end++]=a;corners[end++]=b;corners[end++]=c
  }
  if(!end||end>count*.6)return source
  return compactFaces(source,corners,end,snap)
}

export function propStore(){
  const cache=new WeakMap(),bounds=new Sphere()
  function select(node,material,g,slot,eye){
    if(slot>=11||material.transparent||material.alphaTest)return g
    const {streetPart,semantic,finish}=node.userData
    const fixed=fixtures.has(streetPart)||material.userData.welcomeSign||material.name?.startsWith('Gateway / ')
    const parked=curb.has(semantic)||semantic==='curbside'&&(finish==='paint'||finish==='trim')
    if(!fixed&&!parked)return g
    // A 38 mm upper bound on displacement projects to <0.4 px in the
    // normal 720p camera at 65 m. Keep complete lamp banks in the eye.
    if(!slot){
      if(node.isInstancedMesh)return g
      if(!g.boundingSphere)g.computeBoundingSphere()
      bounds.copy(g.boundingSphere).applyMatrix4(node.matrixWorld)
      if(bounds.distanceToPoint(eye)<65)return g
    }
    if(cache.has(g))return cache.get(g)
    const reduced=reduce(g)
    cache.set(g,reduced)
    if(reduced!==g){
      const dispose=()=>{
        g.removeEventListener('dispose',dispose)
        cache.delete(g)
        reduced.dispose()
      }
      g.addEventListener('dispose',dispose)
    }
    return reduced
  }
  return select
}

export { reduce }
