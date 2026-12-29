// Opt-in for indexed triangle lists with private, static geometry. The author
// guarantees that the two materials are equivalent over any triangle whose
// three vertices pass the predicate (including texture and noise bounds).
// Keeping discard out of those draws lets tile GPUs reject hidden fragments
// before shading. No vertices are duplicated, removed or re-quantized.
export function specializeCoverage(mesh,solid,inside) {
  const g=mesh.geometry,cutout=mesh.material,index=g?.index
  const n=g?.attributes?.position?.count,ids=index?.array
  if(!mesh.isMesh||!n||!ids?.length||ids.length%3||index.count!==ids.length||
     g.groups.length||g.drawRange.start!==0||g.drawRange.count<ids.length||
     Array.isArray(cutout)||!cutout||!solid||cutout.transparent||solid.transparent||
     mesh.isBatchedMesh||mesh.isSkinnedMesh||mesh.isInstancedMesh||g.morphAttributes?.position)return 0
  const safe=new Uint8Array(n)
  let all=true
  for(let i=0;i<n;++i) {
    if(inside(i))safe[i]=1
    else all=false
  }
  if(all) {
    mesh.material=solid
    return ids.length/3
  }
  // Keep the entire one-ring next to uncertain vertices on the original
  // shader as a margin for rasterization and off-centre MSAA interpolation.
  const interior=safe.slice()
  for(let i=0;i<ids.length;i+=3) {
    const a=ids[i],b=ids[i+1],c=ids[i+2]
    if(!(safe[a]&&safe[b]&&safe[c]))interior[a]=interior[b]=interior[c]=0
  }
  let count=0
  for(let i=0;i<ids.length;i+=3)
    if(interior[ids[i]]&&interior[ids[i+1]]&&interior[ids[i+2]])count+=3
  if(!count)return 0
  if(count===ids.length)mesh.material=solid
  else {
    const ordered=new ids.constructor(ids.length)
    let a=0,b=count
    for(let i=0;i<ids.length;i+=3) {
      const x=ids[i],y=ids[i+1],z=ids[i+2]
      if(interior[x]&&interior[y]&&interior[z]) {
        ordered[a++]=x;ordered[a++]=y;ordered[a++]=z
      } else {
        ordered[b++]=x;ordered[b++]=y;ordered[b++]=z
      }
    }
    ids.set(ordered)
    index.needsUpdate=true
    g.addGroup(0,count,0)
    g.addGroup(count,ids.length-count,1)
    mesh.material=[solid,cutout]
  }
  return count/3
}
