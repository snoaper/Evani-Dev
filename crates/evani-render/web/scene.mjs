// Evani.Dev browser scene submission for application-owned GPU devices.
// The adapter owns material compilation and GPU resources. The scene
// encoder owns the pass graph, selection, ordering and per-view submission.
// Each nesting level retains its scratch, including for probe rendering.

const front=(a,b)=>a.groupOrder-b.groupOrder||a.renderOrder-b.renderOrder||
  a.material.id-b.material.id||a.materialVariant-b.materialVariant||a.z-b.z||a.id-b.id
const back=(a,b)=>a.groupOrder-b.groupOrder||a.renderOrder-b.renderOrder||b.z-a.z||a.id-b.id

// When objects enter or leave a camera, later pool slots shift. Recover
// the previous order by ID, using only live rows from this view. A hash
// collision or a duplicate ID leaves the unmatched draw in the new tail.
function align(rows,prior,queue){
  const n=rows.length,capacity=2**Math.ceil(Math.log2(n*2)),mask=capacity-1
  let slots=queue.idSlots
  if(!slots||slots.length<capacity)queue.idSlots=slots=new Int32Array(capacity)
  else slots.fill(0,0,capacity)
  for(let i=0;i<n;i++){
    const row=rows[i]
    if(row.slot!==i||typeof row.id!=='number')return 0
    slots[row.id&mask]=i+1
  }
  let count=0
  for(let i=0;i<prior.length;i++){
    const id=prior[i].orderId
    if(typeof id!=='number')continue
    const key=id&mask,slot=slots[key]
    if(slot>0&&rows[slot-1].id===id){
      prior[count++]=rows[slot-1]
      slots[key]=-slot
    }
  }
  // Keep the permutation valid if a material getter throws while sorting.
  // Only refresh the saved IDs after reading the entire previous order.
  let end=count
  for(let i=0;i<n;i++){
    const row=rows[i]
    row.orderId=row.id
    if(slots[row.id&mask]!==-i-1)prior[end++]=row
  }
  prior.length=n
  return count
}

// The tail is in traversal order. Stable sort it independently and
// merge using this frame's slots even when two draw keys are identical.
function mergeAdded(rows,prior,keep,compare){
  const added=prior.slice(keep).sort(compare)
  let a=0,b=0,i=0
  try{
    while(a<keep&&b<added.length){
      const x=prior[a],y=added[b]
      rows[i++]=(compare(x,y)||x.slot-y.slot)<0?prior[a++]:added[b++]
    }
  }catch(error){
    // A material getter can throw after we have written part of the list.
    for(const row of prior)rows[row.slot]=row
    throw error
  }
  while(a<keep)rows[i++]=prior[a++]
  while(b<added.length)rows[i++]=added[b++]
  for(i=0;i<rows.length;i++)prior[i]=rows[i]
}

// As the camera moves, a few neighbours can swap depth. Repair the last
// order with a bounded insertion sort, using this frame's slots to break
// ties. A cut or a custom comparator uses the original list.
function sortRows(rows,compare,prior,queue){
  const n=rows.length
  if(n<2)return
  if(n<64||!prior){rows.sort(compare);return}
  repair: if(prior.length){
    let keep=n
    if(prior.length!==n||rows[prior[0].slot]!==prior[0]||n>=256&&queue.shifted){
      if(n<256||Math.abs(prior.length-n)>n/8)break repair
      keep=align(rows,prior,queue)
      if(keep<n-n/8)break repair
    }
    let tail=prior[0],moved=0
    for(let i=1;i<keep;i++){
      const row=prior[i]
      if(rows[row.slot]!==row)break repair
      if((compare(tail,row)||tail.slot-row.slot)<0){tail=row;continue}
      // Stop early on a reversal. Keep the permutation intact if a
      // user-defined property getter throws during the search.
      let j=i-1
      while(j>0){
        const left=prior[j-1]
        if((compare(left,row)||left.slot-row.slot)<0)break
        --j
      }
      moved+=i-j
      if(moved>i+64)break repair
      for(let k=i;k>j;k--)prior[k]=prior[k-1]
      prior[j]=row
    }
    if(keep<n)mergeAdded(rows,prior,keep,compare)
    else for(let i=0;i<n;i++)rows[i]=prior[i]
    return
  }
  rows.sort(compare)
  prior.length=n
  for(let i=0;i<n;i++){prior[i]=rows[i];rows[i].orderId=rows[i].id}
}

export class ViewQueue {
  opaque=[]
  transparent=[]
  transmissive=[]
  casters=[]
  pool=[]
  opaqueOrder=[]
  blendOrder=[]
  shifted=false
  idSlots=null
  used=0
  begin(){
    this.used=0
    this.shifted=false
    this.opaque.length=this.transparent.length=this.transmissive.length=this.casters.length=0
  }
  add(object,geometry,material,groupOrder,z,group){
    const row=this.pool[this.used]??=( {id:0,orderId:0,slot:-1,object:null,geometry:null,material:null,
      groupOrder:0,renderOrder:0,materialVariant:0,z:0,group:null} )
    this.used++
    row.object=object
    const id=object.id
    if(row.id!==id)this.shifted=true
    row.id=id;row.geometry=geometry;row.material=material
    row.renderOrder=object.renderOrder;row.groupOrder=groupOrder;row.group=group
    row.materialVariant=(object.isInstancedMesh?2:0)+(object.isSkinnedMesh?1:0)
    row.z=z
    return row
  }
  push(node,g,m,order,z,group){
    const lane=m.transmission>0?this.transmissive:m.transparent?this.transparent:this.opaque
    const row=this.add(node,g,m,order,z,group)
    row.slot=lane.length
    lane.push(row)
  }
  unshift(node,g,m,order,z,group){
    const lane=m.transmission>0?this.transmissive:m.transparent?this.transparent:this.opaque
    const row=this.add(node,g,m,order,z,group)
    row.slot=-1
    lane.unshift(row)
  }
  sort(solid=front,blend=back){
    sortRows(this.opaque,solid||front,!solid||solid===front?this.opaqueOrder:null,this)
    sortRows(this.transparent,blend||back,!blend||blend===back?this.blendOrder:null,this)
    if(this.transmissive.length>1)this.transmissive.sort(blend||back)
  }
  end(){
    // Release only entries that ceased to be visible this pass.
    for(let i=this.used;i<this.pool.length;i++){
      const row=this.pool[i]
      if(!row.object)break
      row.object=row.geometry=row.material=row.group=null
    }
    this.casters.length=0
  }
}

export function viewQueues(){
  let storage=new WeakMap()
  return {get(world,level=0){
    let stack=storage.get(world)
    if(!stack){stack=[];storage.set(world,stack)}
    return stack[level]??=new ViewQueue()
  },dispose(){storage=new WeakMap()}}
}

// Only the clip-space Z coordinate participates in sorting. The affine
// world transform has an implicit final row [0,0,0,1].
export function sortDepth(node,geometry,clip){
  const m=node.matrixWorld.elements
  let x=m[12],y=m[13],z=m[14]
  if(!node.isSprite){
    const source=node.boundingSphere===undefined?geometry:node
    if(source.boundingSphere===null)source.computeBoundingSphere()
    const p=source.boundingSphere.center
    x+=m[0]*p.x+m[4]*p.y+m[8]*p.z
    y+=m[1]*p.x+m[5]*p.y+m[9]*p.z
    z+=m[2]*p.x+m[6]*p.y+m[10]*p.z
  }
  return clip[2]*x+clip[6]*y+clip[10]*z+clip[14]
}

// Opt-in for long meshes such as strips of terrain. A bounding sphere
// can intersect the eye while the entire shelf lies beyond one clip
// plane. Project each plane onto the local box axes without allocating
// or transforming eight corners for each camera. For skinned actors use
// only an authored box that covers the animation, never the rest pose.
function intersects(node,volume){
  if(!node.intersectsFrustum(volume))return false
  if(!node.userData?.tight||node.isInstancedMesh||node.isBatchedMesh)return true
  const g=node.geometry,m=node.matrixWorld.elements
  if(node.isSkinnedMesh&&!g.boundingBox)return true
  if(!g.boundingBox)g.computeBoundingBox()
  const {min,max}=g.boundingBox
  for(const p of volume.planes){
    const n=p.normal
    const x=n.x*m[0]+n.y*m[1]+n.z*m[2]
    const y=n.x*m[4]+n.y*m[5]+n.z*m[6]
    const z=n.x*m[8]+n.y*m[9]+n.z*m[10]
    const d=n.x*m[12]+n.y*m[13]+n.z*m[14]+p.constant
    if(d+x*(x>0?max.x:min.x)+y*(y>0?max.y:min.y)+z*(z>0?max.z:min.z)<-.002)return false
  }
  return true
}

// Selection deliberately precedes camera clipping for the shadow list.
// A building behind the viewer may still cast a shadow in front of it.
// Never cache visibility across cameras, cuts, or destruction events.
function collect(node,order,v){
  if(node.visible===false)return
  const mesh=node.isMesh||node.isLine||node.isPoints
  if(v.shadows&&mesh&&(node.castShadow||v.receivers&&node.receiveShadow))v.queue.casters.push(node)
  if(node.layers.mask&v.mask){
    if(node.isGroup)order=node.renderOrder
    else if(node.isLight){
      v.lights.pushLight(node)
      if(node.castShadow)v.lights.pushShadow(node)
    }else if(node.isLOD){
      if(node.autoUpdate)node.update(v.camera)
    }else if((mesh||node.isSprite)&&(!node.frustumCulled||intersects(node,v.frustum))){
      const m=node.material
      if(m.visible!==false){
        const g=v.geometry.update(node)
        const z=v.sorted?sortDepth(node,g,v.clip)*v.sign:0
        if(Array.isArray(m)){
          for(let i=0;i<g.groups.length;i++){
            const part=g.groups[i],mat=m[part.materialIndex]
            if(mat?.visible)v.queue.push(node,g,mat,order,z,part)
          }
        }else v.queue.push(node,g,m,order,z,null)
      }
    }
  }
  const children=node.children
  for(let i=0;i<children.length;i++)collect(children[i],order,v)
}

export function shadowPass(queue,mask,frustum,emit){
  // Replay only casters for each cascade. Their draw order and transforms
  // are shared with the colour pass. The light owns its own clipping volume.
  const list=queue.casters
  for(let i=0;i<list.length;i++){
    const node=list[i]
    if(!(mask&node.layers.mask))continue
    if(node.frustumCulled&&!intersects(node,frustum))continue
    emit(node)
  }
}

export function submit(queue,world,eye,draw,batch){
  const override=world.overrideMaterial,mask=eye.layers.mask
  for(let i=0;i<queue.length;i++){
    const item=queue[i],node=item.object,material=item.material
    if(!(mask&node.layers.mask))continue
    if(batch&&!override){
      const end=batch(queue,i,world,eye,mask)
      if(end>i){i=end-1;continue}
    }
    draw(node,world,eye,item.geometry,override&&material.allowOverride?override:material,item.group)
  }
}

export function scenePipeline(device){
  const stack=[]
  let depth=0
  const stats={passes:0,shadowViews:0,visibleDraws:0}
  // Ordered layers share a view, light set, parent group ordering, geometry
  // collection and attachments. A mesh on two layers is drawn twice. The
  // scene hooks run once for the pass, object hooks for each matching layer.
  function render(world,camera,layers,afterShadow){
    if(!camera?.isCamera)throw new TypeError('Expected a camera')
    if(device.lost())return
    const saved=camera.layers.mask
    if(layers&&(!layers.length||camera.isArrayCamera))throw new TypeError('Expected ordered masks and a single camera')
    const index=depth++
    const v=stack[index]??=device.createView()
    try{
      if(layers)camera.layers.mask=layers[0]
      if(world.matrixWorldAutoUpdate)world.updateMatrixWorld()
      if(!camera.parent&&camera.matrixWorldAutoUpdate)camera.updateMatrixWorld()
      device.begin(v,world,camera,index)
      const queue=v.queue
      queue.begin()
      v.camera=camera
      v.mask=camera.layers.mask
      if(layers)for(let i=1;i<layers.length;i++)v.mask|=layers[i]
      v.sign=camera.reversedDepth?-1:1
      collect(world,0,v)
      if(v.sorted)queue.sort(v.opaqueSort,v.blendSort)
      device.background(v,world)
      stats.passes++
      stats.visibleDraws+=queue.opaque.length+queue.transparent.length+queue.transmissive.length
      if(v.shadows&&v.lights.state.shadowsArray.length)device.depth(v,world,camera)
      // The atlas is ready and the main colour pass is still closed.
      // Secondary views may sample it now, using their own view stack.
      if(afterShadow)afterShadow()
      device.light(v)
      if(queue.transmissive.length)device.transmit(v,world,camera)
      device.clear(v,world)
      if(camera.isArrayCamera){
        for(const eye of camera.cameras)drawView(v,world,eye,eye.viewport)
      }else drawView(v,world,camera,undefined,layers)
      device.resolve(v,world,camera)
    }finally{
      try{
        if(v.active)device.end(v,index)
      }finally{
        v.queue?.end()
        v.camera=v.queue=v.lights=v.geometry=null
        if(layers)camera.layers.mask=saved
        depth--
      }
    }
  }
  function drawView(v,world,camera,viewport,layers){
    device.bind(v,camera,viewport)
    if(layers){
      for(let i=0;i<layers.length;i++){
        if(i)device.layer?.(v)
        camera.layers.mask=layers[i]
        drawQueues(v.queue,world,camera)
      }
    }else drawQueues(v.queue,world,camera)
    device.unbind(v)
  }
  function drawQueues(q,world,camera){
    if(q.opaque.length)submit(q.opaque,world,camera,device.draw,device.batch)
    if(q.transmissive.length)submit(q.transmissive,world,camera,device.draw)
    if(q.transparent.length)submit(q.transparent,world,camera,device.draw)
  }
  function shadow(mask,frustum,emit){
    if(!depth)throw Error('Shadow pass outside an Evani view')
    stats.shadowViews++
    shadowPass(stack[depth-1].queue,mask,frustum,emit)
  }
  return {render,shadow,stats}
}
