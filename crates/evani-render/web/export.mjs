// Self-contained binary glTF writer for static props and animated scenes.
// Keep editor texture orientation, distinct material ranges and morph curves.
// GPU resources are never read back. Export the original authoring streams.
const semantics={position:'POSITION',normal:'NORMAL',uv:'TEXCOORD_0',uv1:'TEXCOORD_1',tangent:'TANGENT',color:'COLOR_0',skinIndex:'JOINTS_0',skinWeight:'WEIGHTS_0'}
const kinds={1:'SCALAR',2:'VEC2',3:'VEC3',4:'VEC4',16:'MAT4'}
const paths={position:'translation',scale:'scale',quaternion:'rotation',morphTargetInfluences:'weights'}
const align=n=>Math.ceil(n/4)*4
function block(data,n,type=5126){
 const bytes=data.BYTES_PER_ELEMENT
 if(data.length%n||!kinds[n])throw Error('Invalid accessor size')
 return {data,n,bytes,type}
}

export class GLTFExporter{
 async parseAsync(root,{binary=true,animations=[],onlyVisible=true,maxTextureSize=4096}={}){
  if(!binary)throw Error('Choose a self-contained glTF binary')
  const json={asset:{version:'2.0',generator:'Evani.dev'},scene:0,scenes:[{nodes:[]}],nodes:[],meshes:[],materials:[],
   buffers:[],bufferViews:[],accessors:[],animations:[],images:[],textures:[],skins:[],samplers:[]}
  const chunks=[],nodes=new Map(),indexByName=new Map(),surfaces=new Map(),geometry=new Map(),images=new Map(),rigs=[]
  let cursor=0
  function bytes(view){
   const slice=new Uint8Array(view.buffer,view.byteOffset,view.byteLength)
   chunks.push({offset:cursor,slice})
   const n=json.bufferViews.push({buffer:0,byteOffset:cursor,byteLength:slice.byteLength})-1
   cursor+=align(slice.byteLength);return n
  }
  function access({data,n,type},bounds=false){
   const item={bufferView:bytes(data),componentType:type,type:kinds[n],count:data.length/n}
   if(bounds){
    item.min=Array(n).fill(Infinity);item.max=Array(n).fill(-Infinity)
    for(let i=0;i<data.length;i++){
     item.min[i%n]=Math.min(item.min[i%n],data[i]);item.max[i%n]=Math.max(item.max[i%n],data[i])
    }
   }
   return json.accessors.push(item)-1
  }
  function vector(a,k,base){
   const C=k==='skinIndex'?Uint16Array:Float32Array,n=a.itemSize,out=new C(a.count*n)
   for(let i=0;i<a.count;i++)for(let j=0;j<n;j++)out[i*n+j]=a.getComponent(i,j)-(base?base.getComponent(i,j):0)
   return access(block(out,n,k==='skinIndex'?5123:5126),k==='position')
  }
  async function image(t){
   if(images.has(t))return images.get(t)
   const source=t.image,scale=Math.min(1,maxTextureSize/Math.max(source.width,source.height))
   const canvas=document.createElement('canvas')
   canvas.width=Math.max(1,Math.round(source.width*scale));canvas.height=Math.max(1,Math.round(source.height*scale))
   const ctx=canvas.getContext('2d')
   if(t.flipY){ctx.translate(0,canvas.height);ctx.scale(1,-1)}
   ctx.drawImage(source,0,0,canvas.width,canvas.height)
   const blob=await new Promise((ok,fail)=>canvas.toBlob(data=>data?ok(data):fail(Error('PNG encoding failed')),'image/png'))
   const ref=json.images.push({mimeType:'image/png',bufferView:bytes(new Uint8Array(await blob.arrayBuffer()))})-1
   const sampler=json.samplers.push({wrapS:t.wrapS===1000?10497:33071,wrapT:t.wrapT===1000?10497:33071,minFilter:9987,magFilter:9729})-1
   const link={index:json.textures.push({sampler,source:ref})-1}
   images.set(t,link);return link
  }
  async function material(m){
   if(surfaces.has(m))return surfaces.get(m)
   const p={baseColorFactor:[...m.color.toArray().map(x=>Math.max(0,Math.min(x,1))),m.opacity],roughnessFactor:m.roughness??1,metallicFactor:m.metalness??0}
   const item={name:m.name,pbrMetallicRoughness:p,doubleSided:m.side===2}
   if(m.map)p.baseColorTexture=await image(m.map)
   if(m.normalMap)item.normalTexture=await image(m.normalMap)
   if(m.emissiveMap)item.emissiveTexture=await image(m.emissiveMap)
   if(m.emissive){
    const c=m.emissive.toArray().map(x=>x*m.emissiveIntensity),k=Math.max(1,...c)
    item.emissiveFactor=c.map(x=>Math.max(0,x/k))
    if(k>1){
     item.extensions={KHR_materials_emissive_strength:{emissiveStrength:k}}
     json.extensionsUsed=['KHR_materials_emissive_strength']
    }
   }
   if(m.alphaTest>0){item.alphaMode='MASK';item.alphaCutoff=m.alphaTest}
   else if(m.transparent)item.alphaMode='BLEND'
   const id=json.materials.push(item)-1;surfaces.set(m,id);return id
  }
  async function draw(node){
   const g=node.geometry,primitives=[]
   if(!geometry.has(g)){
    const attributes={}
    for(const [k,a] of Object.entries(g.attributes))if(semantics[k])attributes[semantics[k]]=vector(a,k)
    const targets=[]
    for(const [key,list] of Object.entries(g.morphAttributes))if(semantics[key])for(let i=0;i<list.length;i++){
     const target=targets[i]??={}
     target[semantics[key]]=vector(list[i],key,g.morphTargetsRelative?null:g.attributes[key])
    }
    geometry.set(g,{attributes,targets})
   }
   const {attributes,targets}=geometry.get(g)
   const groups=Array.isArray(node.material)?g.groups:[{start:0,count:g.index?.count??g.attributes.position.count,materialIndex:0}]
   for(const group of groups){
    const mat=Array.isArray(node.material)?node.material[group.materialIndex]:node.material
    if(!mat||!mat.visible)continue
    const primitive={attributes,material:await material(mat)}
    const a=group.start,b=a+group.count
    if(g.index||groups.length>1){
     const idx=g.index?g.index.array.slice(a,b):Uint32Array.from({length:group.count},(_,i)=>a+i)
     primitive.indices=access(block(idx,1,idx instanceof Uint16Array?5123:idx instanceof Uint8Array?5121:5125))
    }
    if(targets.length)primitive.targets=targets
    primitives.push(primitive)
   }
   const mesh={name:node.name,primitives}
   if(targets.length){
    mesh.weights=node.morphTargetInfluences??targets.map(()=>0)
    const names=Object.keys(node.morphTargetDictionary??{})
    if(names.length===targets.length)mesh.extras={targetNames:names.sort((a,b)=>node.morphTargetDictionary[a]-node.morphTargetDictionary[b])}
   }
   return json.meshes.push(mesh)-1
  }
  async function visit(o){
   const index=json.nodes.length
   let name=o.name||o.uuid
   if(indexByName.has(name))name+='_'+index
   const n={name,translation:o.position.toArray(),rotation:o.quaternion.toArray(),scale:o.scale.toArray()}
   if(!o.matrixAutoUpdate){
    const p=o.position.clone(),q=o.quaternion.clone(),s=o.scale.clone();o.matrix.decompose(p,q,s)
    n.translation=p.toArray();n.rotation=q.toArray();n.scale=s.toArray()
   }
   json.nodes.push(n);nodes.set(o,index);indexByName.set(name,index);indexByName.set(o.uuid,index)
   if(o.isMesh){n.mesh=await draw(o);if(o.skeleton)rigs.push([n,o.skeleton])}
   for(const child of o.children)if(!onlyVisible||child.visible)(n.children??=[]).push(await visit(child))
   return index
  }
  json.scenes[0].nodes.push(await visit(root))
  for(const [node,rig] of rigs){
   const joints=rig.bones.map(b=>nodes.get(b))
   if(joints.includes(undefined))throw Error('Joint outside exported hierarchy')
   const data=new Float32Array(joints.length*16)
   rig.boneInverses.forEach((v,i)=>v.toArray(data,i*16))
   node.skin=json.skins.push({joints,inverseBindMatrices:access(block(data,16))})-1
  }
  for(const clip of animations){
   const item={name:clip.name,channels:[],samplers:[]}
   for(const track of clip.tracks){
    const k=track.name.lastIndexOf('.'),path=paths[track.name.slice(k+1)],node=indexByName.get(track.name.slice(0,k))
    if(node===undefined||!path)throw Error('Unbound animation track '+track.name)
    const input=access(block(track.times,1),true),output=access(block(track.values,path==='weights'?1:track.getValueSize()))
    const sampler=item.samplers.push({input,output,interpolation:track.interpolation})-1
    item.channels.push({target:{node,path},sampler})
   }
   json.animations.push(item)
  }
  json.buffers.push({byteLength:cursor})
  for(const [key,items] of Object.entries(json))if(Array.isArray(items)&&!items.length)delete json[key]
  const text=new TextEncoder().encode(JSON.stringify(json)),size=align(text.length),header=28+size
  const result=new Uint8Array(header+cursor),dv=new DataView(result.buffer)
  const word=(i,v)=>dv.setUint32(i,v,true)
  word(0,0x46546c67);word(4,2);word(8,result.length);word(12,size);word(16,0x4e4f534a)
  result.fill(32,20,20+size);result.set(text,20)
  word(20+size,cursor);word(24+size,0x004e4942)
  for(const {slice,offset} of chunks)result.set(slice,header+offset)
  return result.buffer
 }
}
