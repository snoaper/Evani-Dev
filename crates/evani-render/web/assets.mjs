import {Matrix4,NoColorSpace,SRGBColorSpace} from './math.mjs'
import {BufferGeometry,BufferAttribute} from './buffers.mjs'
import {Mesh,Group} from './nodes.mjs'
import {MeshStandardMaterial,MeshPhysicalMaterial,MeshBasicMaterial,Texture,DoubleSide,RepeatWrapping,ClampToEdgeWrapping,FloatType,HalfFloatType} from './surfaces.mjs'
import {SkinnedMesh,Bone,Skeleton,AnimationClip,QuaternionKeyframeTrack,NumberKeyframeTrack,VectorKeyframeTrack} from './animation.mjs'

const widths={SCALAR:1,VEC2:2,VEC3:3,VEC4:4,MAT4:16}
const components={5120:Int8Array,5121:Uint8Array,5122:Int16Array,5123:Uint16Array,5125:Uint32Array,5126:Float32Array}
const attrs={POSITION:'position',NORMAL:'normal',TANGENT:'tangent',TEXCOORD_0:'uv',TEXCOORD_1:'uv1',TEXCOORD_2:'uv2',TEXCOORD_3:'uv3',COLOR_0:'color',JOINTS_0:'skinIndex',WEIGHTS_0:'skinWeight'}
const properties={translation:'position',rotation:'quaternion',scale:'scale',weights:'morphTargetInfluences'}

function range(bytes,start,size){
 if(!Number.isSafeInteger(start)||!Number.isSafeInteger(size)||start<0||size<0||start+size>bytes.length)throw Error('Invalid binary view')
 return bytes.subarray(start,start+size)
}
function binaryScene(input){
 const bytes=ArrayBuffer.isView(input)?new Uint8Array(input.buffer,input.byteOffset,input.byteLength):new Uint8Array(input)
 const header=new DataView(bytes.buffer,bytes.byteOffset,bytes.byteLength)
 const u32=i=>header.getUint32(i,true)
 if(bytes.byteLength<20||u32(0)!==0x46546c67||u32(4)!==2||u32(8)!==bytes.length)throw Error('Expected binary glTF 2.0')
 let schema,data
 for(let i=12;i<bytes.length;){
  const n=u32(i),type=u32(i+4),part=range(bytes,i+8,n)
  if(type===0x4e4f534a)schema=JSON.parse(new TextDecoder().decode(part))
  else if(type===0x004e4942)data=part
  i+=n+8
 }
 if(!schema||!data)throw Error('Missing binary glTF payload')
 return {schema,data}
}

// KHR_texture_transform scales UVs before rotating. Retain that order when
// a loaded texture is edited or cloned, including unequal repeat factors.
class RotatedTexture extends Texture{
 updateMatrix(){
  const {x,y}=this.center,{x:sx,y:sy}=this.repeat
  const c=Math.cos(this.rotation),s=Math.sin(this.rotation)
  const a=c*sx,b=s*sy,d=-s*sx,e=c*sy
  this.matrix.set(a,b,this.offset.x+x-a*x-b*y,d,e,this.offset.y+y-d*x-e*y,0,0,1)
 }
}

function textureLookup(g,images){
 // glTF texture indices identify image/sampler pairs. Each reference can
 // choose its own UVs and decoding, even within a single material.
 const cache=new Map()
 return (ref,colorSpace=NoColorSpace)=>{
  if(!ref)return null
  const x=ref.extensions?.KHR_texture_transform
  const channel=x?.texCoord??ref.texCoord??0,rotation=x?.rotation??0
  const [u,v]=x?.offset??[0,0],[sx,sy]=x?.scale??[1,1]
  const key=[ref.index,colorSpace,channel,u,v,sx,sy,rotation].join('/')
  const found=cache.get(key)
  if(found)return found
  const item=g.textures[ref.index],s=g.samplers?.[item.sampler]
  const source=item.extensions?.EXT_texture_webp?.source??item.source
  const Type=rotation?RotatedTexture:Texture
  const t=new Type(images[source])
  t.flipY=false;t.colorSpace=colorSpace;t.channel=channel
  t.wrapS=s?.wrapS===33071?ClampToEdgeWrapping:RepeatWrapping
  t.wrapT=s?.wrapT===33071?ClampToEdgeWrapping:RepeatWrapping
  if(x){
   t.offset.set(u,v);t.repeat.set(sx,sy);t.rotation=rotation
   t.updateMatrix()
  }
  t.needsUpdate=true
  cache.set(key,t)
  return t
 }
}

function surface(m,tex){
 const p=m.pbrMetallicRoughness||{},ext=m.extensions||{}
 const physical=ext.KHR_materials_specular||ext.KHR_materials_transmission||ext.KHR_materials_sheen
 const Mat=ext.KHR_materials_unlit?MeshBasicMaterial:physical?MeshPhysicalMaterial:MeshStandardMaterial
 const tint=p.baseColorFactor??[1,1,1,1]
 const mat=new Mat({name:m.name??'',roughness:p.roughnessFactor??1,metalness:p.metallicFactor??1,opacity:tint[3],
  transparent:m.alphaMode==='BLEND',alphaTest:m.alphaMode==='MASK'?m.alphaCutoff??.5:0,
  depthWrite:m.alphaMode!=='BLEND',side:m.doubleSided?DoubleSide:0})
 mat.color.fromArray(tint)
 mat.map=tex(p.baseColorTexture,SRGBColorSpace)
 mat.normalMap=tex(m.normalTexture);mat.normalScale.setScalar(m.normalTexture?.scale??1)
 mat.roughnessMap=mat.metalnessMap=tex(p.metallicRoughnessTexture)
 mat.aoMap=tex(m.occlusionTexture);mat.aoMapIntensity=m.occlusionTexture?.strength??1
 mat.emissiveMap=tex(m.emissiveTexture,SRGBColorSpace);mat.emissive.fromArray(m.emissiveFactor??[0,0,0])
 mat.emissiveIntensity=ext.KHR_materials_emissive_strength?.emissiveStrength??1
 if(physical){
  const spec=ext.KHR_materials_specular
  mat.specularIntensity=spec?.specularFactor??1
  mat.specularColor.fromArray(spec?.specularColorFactor??[1,1,1])
  mat.transmission=ext.KHR_materials_transmission?.transmissionFactor??0
  if(ext.KHR_materials_sheen){
   const sheen=ext.KHR_materials_sheen
   mat.sheen=1;mat.sheenColor=mat.color.clone().fromArray(sheen.sheenColorFactor??[0,0,0])
   mat.sheenRoughness=sheen.sheenRoughnessFactor??0
  }
 }
 return mat
}

export class GLTFLoader{
 setMeshoptDecoder(decoder){this.decoder=decoder;return this}
 async loadAsync(address){
  const response=await fetch(address)
  if(!response.ok)throw Error('Missing model '+response.status)
  return this.parseAsync(await response.arrayBuffer())
 }
 async parseAsync(input){
  const {schema:g,data}=binaryScene(input)
  const views=await Promise.all(g.bufferViews.map(async v=>{
   const enc=v.extensions?.EXT_meshopt_compression
   if(!enc)return range(data,v.byteOffset||0,v.byteLength)
   if(!this.decoder)throw Error('Supply a meshoptimizer decoder to load compressed meshes')
   const source=range(data,enc.byteOffset||0,enc.byteLength)
   if(v.byteLength!==enc.count*enc.byteStride||v.byteLength>0x10000000)throw Error('Invalid mesh stream length')
   const output=new Uint8Array(v.byteLength)
   await this.decoder.ready
   this.decoder.decodeGltfBuffer(output,enc.count,enc.byteStride,source,enc.mode,enc.filter)
   return output
  }))
  const maps=await Promise.all((g.images??[]).map(async image=>{
   if(image.bufferView===undefined)throw Error('Embed the glTF images in the binary file')
   const raw=views[image.bufferView],blob=new Blob([raw],{type:image.mimeType})
   if(this.decodeImage)return this.decodeImage(blob)
   if(typeof createImageBitmap==='function')return createImageBitmap(blob,{premultiplyAlpha:'none',colorSpaceConversion:'none'})
   if(typeof Image==='undefined')throw Error('Set decodeImage for offline model inspection')
   const im=new Image();im.src=URL.createObjectURL(blob)
   try{await im.decode();return im}finally{URL.revokeObjectURL(im.src)}
  }))
  const tex=textureLookup(g,maps)
  const accessors=g.accessors.map(acc=>{
   const C=components[acc.componentType],n=widths[acc.type],l=acc.count*n
   if(!C||!n||acc.sparse||l>0x4000000)throw Error('Unsupported or invalid glTF accessor')
   if(acc.bufferView===undefined)return new BufferAttribute(new C(l),n,!!acc.normalized)
   const size=C.BYTES_PER_ELEMENT*n,stride=g.bufferViews[acc.bufferView].byteStride||size
   const r=range(views[acc.bufferView],acc.byteOffset||0,acc.count?stride*(acc.count-1)+size:0)
   let a
   if(stride===size&&r.byteOffset%C.BYTES_PER_ELEMENT===0)a=new C(r.buffer,r.byteOffset,l)
   else{
    a=new C(l);const dst=new Uint8Array(a.buffer)
    for(let i=0;i<acc.count;i++)dst.set(r.subarray(i*stride,i*stride+size),i*size)
   }
   return new BufferAttribute(a,n,!!acc.normalized)
  })
  const materials=(g.materials||[]).map(m=>surface(m,tex)),defaultMaterial=new MeshStandardMaterial({metalness:1})
  const geometries=(g.meshes||[]).map(m=>m.primitives.map(prim=>{
   if((prim.mode??4)!==4)throw Error('The model must use triangles')
   const geo=new BufferGeometry()
   for(const [key,id] of Object.entries(prim.attributes))if(attrs[key])geo.setAttribute(attrs[key],accessors[id])
   if(prim.indices!==undefined)geo.setIndex(accessors[prim.indices])
   if(!geo.attributes.normal)geo.computeVertexNormals()
   if(prim.targets){
    geo.morphTargetsRelative=true
    prim.targets.forEach((shape,i)=>{
     for(const [tag,id] of Object.entries(shape)){
      const sample=accessors[id];sample.name=m.extras?.targetNames?.[i]??String(i)
      ;(geo.morphAttributes[attrs[tag]]??=[]).push(sample)
     }
    })
   }
   return {g:geo,m:materials[prim.material]??defaultMaterial}
  }))
  const joints=new Set((g.skins||[]).flatMap(s=>s.joints))
  const nodes=g.nodes.map((item,k)=>{
   const list=geometries[item.mesh],MeshType=item.skin===undefined?Mesh:SkinnedMesh
   let o
   if(joints.has(k))o=new Bone()
   else if(list?.length===1)o=new MeshType(list[0].g,list[0].m)
   else o=new Group()
   o.name=item.name||g.meshes?.[item.mesh]?.name||'node_'+k
   if(item.extras)o.userData={...item.extras}
   if(list&&!o.isMesh)for(const part of list)o.add(new MeshType(part.g,part.m))
   if(item.matrix)o.applyMatrix4(new Matrix4().fromArray(item.matrix))
   if(item.translation)o.position.fromArray(item.translation)
   if(item.rotation)o.quaternion.fromArray(item.rotation)
   if(item.scale)o.scale.fromArray(item.scale)
   if(o.morphTargetInfluences&&item.weights)o.morphTargetInfluences=item.weights.slice()
   return o
  })
  for(let i=0;i<nodes.length;i++)for(const child of g.nodes[i].children||[])nodes[i].add(nodes[child])
  const pick=g.scenes[g.scene||0],scene=new Group()
  scene.name=pick.name??''
  for(const id of pick.nodes||[])scene.add(nodes[id])
  scene.updateMatrixWorld(true)
  const rigs=(g.skins||[]).map(skin=>new Skeleton(skin.joints.map(i=>nodes[i]),skin.joints.map((_,i)=>{
   const m=new Matrix4()
   return skin.inverseBindMatrices===undefined?m:m.fromArray(accessors[skin.inverseBindMatrices].array,16*i)
  })))
  for(let i=0;i<nodes.length;i++){
   const rig=rigs[g.nodes[i].skin]
   if(!rig)continue
   const bind=new Matrix4()
   for(const m of nodes[i].isMesh?[nodes[i]]:nodes[i].children)if(m.isSkinnedMesh)m.bind(rig,bind)
  }
  const animations=(g.animations||[]).map(clip=>{
   const tracks=clip.channels.map(({target,sampler})=>{
    const sam=clip.samplers[sampler]
    const name=nodes[target.node].name+'.'+properties[target.path]
    const Track=target.path==='rotation'?QuaternionKeyframeTrack:target.path==='weights'?NumberKeyframeTrack:VectorKeyframeTrack
    const t=new Track(name,accessors[sam.input].array,accessors[sam.output].array)
    t.interpolation=sam.interpolation||'LINEAR';return t
   })
   return new AnimationClip(clip.name,-1,tracks)
  })
  return {scene,scenes:[scene],animations}
 }
}

// Radiance RGBE. Keep HDR lighting in linear half floats all the way to
// the prefiltered reflection map. Decode both packed and RLE scanlines.
const one=new Float32Array(1),bits=new Uint32Array(one.buffer)
function half(x){
 one[0]=Math.min(65504,x)
 const b=bits[0],exp=(b>>>23)-127,man=b&0x7fffff
 if(exp< -24)return 0
 if(exp< -14)return (man|0x800000)>>> (-exp-1)
 return (exp+15)*1024+(man>>>13)
}
export class HDRLoader{
 type=HalfFloatType
 setDataType(type){this.type=type;return this}
 parse(input){
  const bytes=new Uint8Array(input)
  const text=new TextDecoder('ascii').decode(bytes.subarray(0,4096)),match=/[-+]Y\s+(\d+)\s+[+-]X\s+(\d+)\s*?\n/.exec(text)
  if(!match)throw Error('Invalid HDR size header')
  const width=Number(match[2]),height=Number(match[1]),n=width*height
  if(!n||n>0x4000000)throw Error('Invalid HDR dimensions')
  let start=match.index+match[0].length
  const pixels=new Uint8Array(n*4)
  if(width<8||width>32767||bytes[start]!==2||bytes[start+1]!==2||bytes[start+2]&128){
   pixels.set(range(bytes,start,n*4))
  }else for(let y=0;y<height;y++){
   if(bytes[start]!==2||bytes[start+1]!==2||bytes[start+2]*256+bytes[start+3]!==width)throw Error('Invalid HDR row')
   start+=4
   for(let c=0;c<4;c++){
    let i=0
    while(i<width){
     const len=bytes[start++],repeat=len>128,count=repeat?len-128:len
     if(!count||i+count>width||start+(repeat?1:count)>bytes.length)throw Error('Invalid HDR run')
     for(let j=0;j<count;j++)pixels[4*(y*width+i++)+c]=bytes[start+(repeat?0:j)]
     start+=repeat?1:count
    }
   }
  }
  const floating=this.type===FloatType
  const data=floating?new Float32Array(n*4):new Uint16Array(n*4)
  const factors=Array.from({length:256},(_,e)=>2**(e-128)/255)
  for(let i=0;i<n*4;i+=4){
   const f=factors[pixels[i+3]]
   for(let k=i;k<i+3;k++)data[k]=floating?pixels[k]*f:half(pixels[k]*f)
   data[i+3]=floating?1:15360
  }
  return {data,width,height,type:this.type}
 }
}
