import {sharedOrm,specialize,stockSurface,uvKey} from './shading.mjs'
import {compilePair} from './compile.mjs'
import {lightBytes} from './view.mjs'
import {Material,NoBlending,NormalBlending,AdditiveBlending,CustomBlending} from './surfaces.mjs'
import {nativePoints} from './streams.mjs'
import {probeLevels} from './cube-lights.mjs'
import {primeable,primeVertex,primeDescription} from './depth-prime.mjs'

export const drawBytes=16384
// Use only for an explicitly solid mesh in a colour-masked prepass.
// Keep the original vertex module, including all deformation and skinning.
// A clipped, perforated, blended, or fragment-depth surface must retain
// its real fragment shader even when all colour channels are masked.
export function solidPrepass(o,m,clip){
 return o.solidCoverage===true&&!clip&&!m.colorWrite&&m.depthTest&&m.depthWrite&&
  !m.transparent&&!m.alphaTest&&!m.alphaMap&&!m.alphaToCoverage
}
export function fragmentFor(programs,program,signature){
 return signature.endsWith('/solid')?programs.module('@fragment fn main() {}','Solid depth'):program.fragment
}
const compares=['never','always','less','less-equal','equal','greater-equal','greater','not-equal']
const factors=['zero','one','src','one-minus-src','src-alpha','one-minus-src-alpha','dst-alpha',
 'one-minus-dst-alpha','dst','one-minus-dst','src-alpha-saturated','constant','one-minus-constant','constant','one-minus-constant']
const ops=['add','subtract','reverse-subtract','min','max']
function component(src,dst,op){
 const operation=ops[op-100]??'add'
 if(operation==='min'||operation==='max')return {operation,srcFactor:'one',dstFactor:'one'}
 return {operation,srcFactor:factors[src-200]??'src-alpha',dstFactor:factors[dst-200]??'one-minus-src-alpha'}
}
// Blend state and draw order are independent. An opaque queue may use
// destination colour or preserve the alpha channel in a later lighting pass.
export function blend(m){
 if(m.blending===NoBlending||!m.transparent&&m.blending===NormalBlending)return undefined
 if(m.blending===CustomBlending)return {
  color:component(m.blendSrc,m.blendDst,m.blendEquation),
  alpha:component(m.blendSrcAlpha??m.blendSrc,m.blendDstAlpha??m.blendDst,m.blendEquationAlpha??m.blendEquation)
 }
 if(m.blending===4)return {
  color:{srcFactor:'dst',dstFactor:m.premultipliedAlpha?'one-minus-src-alpha':'zero'},
  alpha:{srcFactor:'zero',dstFactor:'one'}
 }
 if(m.blending===3)return {
  color:{srcFactor:'zero',dstFactor:'one-minus-src'},alpha:{srcFactor:'zero',dstFactor:'one'}
 }
 const dstFactor=m.blending===AdditiveBlending?'one':'one-minus-src-alpha'
 return {color:{srcFactor:m.premultipliedAlpha?'one':'src-alpha',dstFactor},alpha:{srcFactor:'one',dstFactor}}
}
// Keep target creation on the miss path. A closure inside pipeline would
// allocate a capture for each draw, even when the pipeline is already live.
function colorTargets(formats,m){
 const writeMask=m.colorWrite?15:0
 return formats.map(format=>({format,blend:blend(m),writeMask}))
}
function sameBlend(b,m){
 return b.src===m.blendSrc&&b.dst===m.blendDst&&b.op===m.blendEquation&&
  b.srcAlpha===m.blendSrcAlpha&&b.dstAlpha===m.blendDstAlpha&&b.opAlpha===m.blendEquationAlpha
}
const joints=o=>o.skeleton?.bones?.length||o.skeleton?.boneMatrices?.length/16||0
// Only the low 22 bits use bitwise operators. Authored layer libraries
// observe the raw fog and tone settings, including on custom materials.
const hashFlags=(o,m,v,r,authored)=>
 (o.isInstancedMesh?1:0)|(o.instanceColor?2:0)|(m.vertexColors&&o.geometry.attributes.color?4:0)|
 (v.screen?8:0)|(v.world?.fog&&(authored||m.fog)?16:0)|(v.clip?32:0)|(v.depthOnly?64:0)|(o.isPoints?128:0)|(o.isSprite?256:0)|
 (m.map?512:0)|(m.alphaTest>0?1024:0)|(m.alphaMap?2048:0)|(m.normalMap?4096:0)|(m.roughnessMap?8192:0)|
 (m.metalnessMap?16384:0)|(m.emissiveMap?32768:0)|(m.aoMap?65536:0)|(m.clearcoat>0?131072:0)|
 (m.transparent?262144:0)|(m.side===1?524288:0)|(r.toneMapping&&(authored||m.toneMapped)?1048576:0)|(m.side===2?2097152:0)
const geometryFlags=o=>
 (o.isBatchedMesh&&o._matricesTexture?1:0)|(o._colorsTexture?2:0)|(nativePoints(o)?4:0)|
 (o.gpuInstanceIdStream?8:0)|(o.skeleton?.boneTexture&&!o.skeleton.bones.length?16:0)

// A moving actor visits both shadow cameras and several colour passes.
// Keep the exact archive key strings across those visits, without keeping
// a material, program or GPU resource alive. Check the layout on every use.
const animationKeys=new WeakMap(),noMorphTexture=Symbol()
function animationKey(o,n){
 const bones=joints(o),weights=o.morphTargetInfluences?.length??0
 const relative=o.geometry.morphTargetsRelative?1:0,normals=o.geometry.morphAttributes?.normal?.length??0
 const width=o.morphTexture?o.morphTexture.image.width:noMorphTexture
 let a=animationKeys.get(o)
 if(!a||a.bones!==bones||a.weights!==weights||a.relative!==relative||a.normals!==normals||a.width!==width){
  const suffix='-'+bones+'-'+weights+'-'+relative+'-'+normals+(width===noMorphTexture?'':'-I'+width)
  animationKeys.set(o,a={bones,weights,relative,normals,width,suffix,keys:[]})
 }
 // Keep only recent pass variants, even on an actor whose material flags
 // change throughout a long session. Dropped strings rebuild identically.
 const keys=a.keys
 for(let i=0;i<keys.length;i++)if(keys[i].flags===n)return keys[i].key
 if(keys.length===4)keys.pop()
 const key=n+a.suffix
 keys.unshift({flags:n,key})
 return key
}

export class UniformArena{
 pages=[];slot=0;limit=8*1024*1024;initial=64*1024
 constructor(device,layout,tiles){this.device=device;this.layout=layout;this.tiles=tiles;this.begin()}
 begin(){this.slot=0;for(const p of this.pages)p.used=0}
 estimate(draws,packedBytes=0){
  // Most draws take one or two 256-byte slots. Reserve the binding window
  // past the final dynamic offset too. Custom packs can spill onto more pages.
  const block=64*1024
  this.initial=Math.ceil((draws*512+packedBytes+lightBytes+drawBytes)/block)*block
 }
 allocate(bytes){
  const n=Math.ceil(bytes/256)*256
  let page=this.pages[this.slot]
  while(page&&page.used+n+drawBytes>page.floats.byteLength)page=this.pages[++this.slot]
  if(!page){
   // Keep small surfaces small. Successive pages grow to 8 MiB and
   // never move, so encoded offsets and light bindings remain valid.
   const size=Math.max(n+drawBytes,Math.min(this.limit,this.slot?this.pages[this.slot-1].floats.byteLength*4:this.initial))
   const buffer=this.device.createBuffer({label:'Evani view and draw arena',size,usage:64|32|8})
   const data=new ArrayBuffer(size)
   // A direct draw can now reference the light page of a transient eye.
   page={used:0,buffer,floats:new Float32Array(data),ints:new Int32Array(data),uints:new Uint32Array(data),groups:new WeakMap()}
   this.pages.push(page)
  }
  page.at=page.used;page.used+=n
  return page
 }
 bind(draw,lights,offset=0){
  // Fixed offsets belong to individual replay slots. Only the dynamically
  // addressed binding is shared by the entire draw page.
  let group=offset?null:draw.groups.get(lights)
  if(!group){
   group=this.device.createBindGroup({layout:this.layout,entries:[
    {binding:0,resource:{buffer:draw.buffer,offset,size:drawBytes}},
    {binding:1,resource:{buffer:lights.buffer,size:lightBytes}},
    ...(this.tiles?[{binding:2,resource:{buffer:this.tiles.buffer}}]:[])
   ]})
   if(!offset)draw.groups.set(lights,group)
  }
  return group
 }
 flush(){for(const p of this.pages)if(p.used)this.device.queue.writeBuffer(p.buffer,0,p.floats.buffer,0,p.used);this.begin()}
 dispose(){for(const page of this.pages)page.buffer.destroy();this.pages.length=0}
}

function textureFor(field,program,m,r,view,node){
 const maps=r.maps,name=field.name
 if(name==='evProbe')return view.environment??=(!view.world?.environment&&field.dimension==='cube'?
  maps.placeholder('cube','float'):maps.environment(view.world?.environment))
 if(name==='evAtlas'&&!view.atlas&&field.shadow&&field.dimension==='2d')
  return view.emptyAtlas??=maps.placeholder('2d','depth')
 const t=name==='evAtlas'?view.atlas:name==='boneTexture'?node?.skeleton?.boneTexture:
  name==='batchingTexture'?node?._matricesTexture:name==='batchingColorTexture'?node?._colorsTexture:
  program.uniforms[name]?.value??m[name]
 if(!t?.isTexture||view.target&&(t.target??t.renderTarget)===view.target)
  return maps.placeholder(field.dimension,sampleType(field))
 return maps.record(t)
}
function sampleType(f){return f.shadow||f.depth?'depth':f.integer==='u'?'uint':f.integer==='i'?'sint':f.unfiltered?'unfilterable-float':'float'}
function sameTextures(saved,values,n){
 for(let i=0;i<n;i++)if(saved.values[i]!==values[i])return false
 return true
}
function remember(sets,saved){
 if(sets.length>=6)sets.pop()
 sets.unshift(saved)
}
function mapLayout(device,program){
 const entries=[]
 for(const field of program.textures){
  const visibility=field.stages
  entries.push({binding:field.binding,visibility,texture:{sampleType:sampleType(field),viewDimension:field.dimension}})
  entries.push({binding:field.binding+1,visibility,sampler:{type:field.shadow?'comparison':field.integer||field.unfiltered||field.depth?'non-filtering':'filtering'}})
 }
 return device.createBindGroupLayout({entries})
}
// Adjacent variants often differ in only one stage. Retain the last
// translation of each exact source before applying depth-texture fixups.
function stageCompiler(api){
 const stages=[{},{}]
 return {material(source,vertex){
  const stage=stages[+vertex]
  if(stage.source===source)return stage.code
  const code=api.material(source,vertex)
  stage.source=source;stage.code=code
  return code
 }}
}
let pipelineID=0
export class Programs{
 archiveHits=0;evictions=0
 scene=0;sequence=0;nextID=0
 materials=new WeakMap();cache=new Map();modules=new Map();pipelines=new Map()
 constructor(r,api){
  this.r=r;this.api=stageCompiler(api)
  this.device=r.device
  this.drawLayout=r.device.createBindGroupLayout({label:'Evani parameter blocks',entries:[
   {binding:0,visibility:3,buffer:{type:'uniform',hasDynamicOffset:true}},
   {binding:1,visibility:3,buffer:{type:'uniform',hasDynamicOffset:true}},
   ...(r.options?.tiled?[{binding:2,visibility:2,buffer:{type:'read-only-storage'}}]:[])
  ]})
 }
 // Scene boundaries are opt-in. The previous scene can still be on screen
 // or supplying a transition while hidden variants of the next one warm.
 beginScene(){return ++this.scene}
 touch(program){
  if(!this.scene)return
  const state=program.residency
  state.scene=this.scene
  state.last=++this.sequence
 }
 trimScenes(budget=Infinity){
  if(budget===Infinity)return 0
  if(!Number.isSafeInteger(budget)||budget<0)throw RangeError('Invalid material program budget')
  const excess=this.cache.size-budget
  if(excess<=0||this.scene<2)return 0
  const older=[]
  for(const entry of this.cache)if(entry[1].residency.scene<this.scene-1)older.push(entry)
  if(!older.length)return 0
  older.sort((a,b)=>a[1].residency.last-b[1].residency.last)
  const retired=new Set()
  for(let i=0;i<Math.min(excess,older.length);i++){
   const [key,p]=older[i]
   // Material records keep only this small token. Dropping its weak table
   // releases every card's bind groups and stream cache, even on live meshes.
   p.residency.cards=null
   this.cache.delete(key)
   retired.add(p.id)
  }
  const used=new Set()
  for(const p of this.cache.values()){used.add(p.vertex);used.add(p.fragment)}
  for(const [key,p] of this.pipelines){
   if(retired.has(p.programID))this.pipelines.delete(key)
   else{
    used.add(p.desc.vertex.module)
    used.add(p.desc.fragment.module)
   }
  }
  // Keep the diagnostics array stable for users of renderer.info. A material
  // can also hold the last warm-up record, so shed its GPU references here.
  const info=this.r.info.programs
  let count=0
  for(const p of info){
   if(retired.has(p.programID)){
    p.retired=true
    p.desc=p.layout=p.pipeline=p.activated=null
   }else info[count++]=p
  }
  info.length=count
  for(const [source,module] of this.modules)if(!used.has(module))this.modules.delete(source)
  this.evictions+=retired.size
  this.r.options?.materialArchive?.trimDecoded?.(this.modules)
  return retired.size
 }
 module(source,label){
  let module=this.modules.get(source)
  if(!module){
   module=this.device.createShaderModule({label,code:source})
   this.modules.set(source,module)
   if(this.r.debugShaders)module.getCompilationInfo().then(info=>{
    const issues=info.messages.filter(x=>x.type==='error')
    if(issues.length)this.r.reportShader?.(label,source,issues)
   })
  }
  return module
 }
 link(result,label){
  if(result.pack.bytes>drawBytes)throw Error('Uniform block exceeds '+drawBytes+' bytes')
  const layout=mapLayout(this.device,result)
  // Geometry layouts are keyed by this id and can outlive a scene. A
  // restored program must never inherit an evicted program's layout.
  const residency={scene:this.scene,last:++this.sequence,cards:new WeakMap()}
  return {...result,label,id:this.nextID++,residency,layout,
   pipelineLayout:this.device.createPipelineLayout({bindGroupLayouts:[this.drawLayout,layout]}),
   vertex:this.module(result.vert,label+' vertex'),fragment:this.module(result.frag,label+' fragment'),
   outputCount:result.outputCount??(result.frag.split('@fragment')[0].match(/@location\(/g)||[]).length}
 }
 prepare(k,signature,desc,program,prewarm){
  // Keep reflection for first-use warmup without retaining a mesh's live
  // uniforms, texture sets, or any of the scene they reference.
  const {id:programID,layout,textures,pack,label,frag}=program
  const record={id:++pipelineID,programID,signature,desc,layout,textures,getUniforms:()=>pack.fields,
   isReady(){return !!(this.pipeline||this.failure||this.retired)}}
  this.pipelines.set(k,record);this.r.info.programs.push(record)
  if(prewarm){
   record.pending=this.device.createRenderPipelineAsync(desc).then(p=>{if(!record.retired)record.pipeline=p},e=>{
    if(record.retired)return
    record.failure=e
    this.r.reportShader?.(label,frag,[{message:e.message}])
   })
  }
  return record
 }
 emptyMapGroup(record){
  const entries=[]
  for(const field of record.textures){
   const blank=this.r.maps.placeholder(field.dimension,sampleType(field))
   entries.push({binding:field.binding,resource:blank.view},{binding:field.binding+1,resource:field.shadow?this.r.maps.comparison:blank.sampler})
  }
  return this.device.createBindGroup({label:'Evani warmup maps',layout:record.layout,entries})
 }
 find(o,m,g,v,batch=false){
  const r=this.r,authored=!!r.options?.materialLayers
  let record=this.materials.get(m)
  if(!record||record.version!==m.version||record.hook!==m.onBeforeCompile){
   const plain=!authored&&!r.options?.transformShader&&m.onBeforeCompile===Material.prototype.onBeforeCompile&&stockSurface(m)
   const lit=!!(m.isMeshStandardMaterial||m.isMeshLambertMaterial||m.isMeshPhysicalMaterial)
   const tint=plain&&(!m.defines||!Object.hasOwn(m.defines,'USE_COLOR'))
   record={version:m.version,hook:m.onBeforeCompile,cards:new Map(),lit,stock:plain&&lit,tint}
   this.materials.set(m,record)
  }
  const base=hashFlags(o,m,v,r,authored),extra=geometryFlags(o)
  const lit=record.lit&&!authored
  const cubeProbe=lit?probeLevels(v.world?.environment):0
  // Authored archives omit lighting state from their keys. When a library
  // falls back to stock layers, keep both slots across light changes, just
  // as in stand-alone compilers. Empty slots bind placeholder textures.
  const standalone=authored||(!r.shadowMap&&!v.world?.isScene)
  const environment=standalone?undefined:!!v.world?.environment,shadows=standalone?undefined:!!r.shadowMap?.enabled
  const sunOnly=!!v.sunOnly&&record.stock,multiHemi=lit&&!!v.multiHemi
  const uv=!authored&&!m.isShaderMaterial&&(base&(512|2048|4096|8192|16384|32768|65536))?uvKey(m,lit,g):0
  const sharedProjection=!!(v.sharedProjection&&record.stock&&
   (uv&0x124924||base&(16|32|4096|131072)||o.isSkinnedMesh||o.morphTargetInfluences)&&
   v.eye.projectionMatrix.equals(v.sharedProjection))
  // Geometry-only differences belong to the stream layout for stock
  // surfaces. In particular a batch can contain a missing-normal mesh
  // together with a mesh using a normal stream. Preserve authored keys
  // and reserve their normal bit for stand-alone lighting on stock draws.
  const rgba=(authored||m.isShaderMaterial)&&g.attributes.color?.itemSize===4
  let mask=base+4194304*!!rgba+268435456*(authored?!!g.attributes.normal:lit&&standalone)
  // Keep the original archive spelling for authored layers. Stock surfaces
  // use bits 23..27 for light/ORM state, 29..49 for UV layout and 50..51
  // for hemisphere and projection. Large or extended layouts get suffixes.
  if(lit)mask+=8388608*!!environment+16777216*!!m.flatShading+33554432*sharedOrm(m)+
   134217728*!!shadows+2**50*multiHemi+2**51*sharedProjection
  else mask+=8388608*extra
  mask+=536870912*uv
  let flatTint=false,key=sunOnly?-mask-1:mask
  if((base&7)===3&&record.tint){
   const color=o.instanceColor.data??o.instanceColor
   if(!(v.destination?.samples>1)&&(color.isInstancedBufferAttribute||color.isInstancedInterleavedBuffer))flatTint=true
   else key='smooth/'+key
  }
  if(o.isSkinnedMesh||o.morphTargetInfluences||o.morphTexture)key=animationKey(o,key)
  if(lit&&extra)key+='/g'+extra
  if(cubeProbe)key+='/p'+cubeProbe
  if(batch)key=(batch==='paint'?'paint/':'batch/')+key
  const variant=!v.depthOnly&&authored?o.gpuMaterialVariant??0:0
  // A shared material can visit both authored and derivative tangent frames.
  // UV selection and normal encoding change the shader, unlike texture
  // identity, UV transforms and normal strength. Keep other archive keys intact.
  if(m.normalMap){
   const frame=m.flatShading?'f':g.attributes.tangent?.itemSize===4?'t':'d'
   key+='/n'+frame+(m.normalMapType??0)+'/'+(m.normalMap.format??0)+'/'+(m.normalMap.channel??0)+'/'+(m.map?.channel??0)
  }
  if(variant!==0){
   if(!Number.isInteger(variant)||variant<=0||variant>65535)throw new RangeError('Invalid gpuMaterialVariant')
   key=key+'@'+variant
  }
  let program=record.cards.get(key)?.cards?.get(record)
  if(program){this.touch(program);return program}
  const config={fog:!!v.world?.fog,back:m.side===1,instanced:!!o.isInstancedMesh,tinted:!!o.instanceColor,clip:!!v.clip,colorSize:g.attributes.color?.itemSize,tiled:this.r.options?.tiled,
   screen:!!v.screen,depthOnly:!!v.depthOnly,tone:!!this.r.toneMapping,joints:joints(o),depthNames:this.r.depthUniforms,cubeProbe,materialVariant:variant,
   environment,shadows,flatTint,sharedProjection,multiHemi,sunOnly}
  if(batch)config.batch=batch
  const source=specialize(m,o,g,config,this.r)
  const prefix=this.depthKey??=(this.r.depthUniforms?.size?[...this.r.depthUniforms].sort().join(',')+'|':'')
  const codeKey=prefix+key+'|'+JSON.stringify(source.flags)+'|'+source.vs+'\n///\n'+source.fs
  let compiled=this.cache.get(codeKey)
  if(!compiled){
   const label=(m.name||o.name||m.type)+' / '+this.nextID
   try{
    // A closure here would capture this on every find, even warm hits.
    if(this.r.debugShaders)config.inspect=this.r.inspect?.bind(this.r,label)
    const saved=this.r.options?.materialArchive?.(codeKey)
    if(saved)this.archiveHits++
    const result=saved??compilePair(this.api,source,config)
    if(source.uvMatrices)for(const f of result.pack.fields)if(source.uvMatrices[f.name])f.uvMap=source.uvMatrices[f.name]
    for(const field of result.textures)if(!this.device.features.has('float32-filterable')&&
      (source.uniforms[field.name]?.value?.type===1015||field.name==='boneTexture'||field.name==='batchingTexture'||
       field.name==='batchingColorTexture'||this.r.unfilteredUniforms.has(field.name)))field.unfiltered=true
    compiled=this.link(result,label)
   }catch(e){
    this.r.reportShader?.(label,e.source||source.fs,[{message:e.message}])
    throw Error(label+' '+e.message,{cause:e})
   }
   this.cache.set(codeKey,compiled)
  }
  this.touch(compiled)
  program={...compiled,uniforms:source.uniforms,sets:[],bindingCache:new WeakMap()}
  compiled.residency.cards.set(record,program)
  record.cards.set(key,compiled.residency)
  const properties=this.r.properties.get(m)
  if(properties.currentProgram?.retired)properties.currentProgram=undefined
  properties.uniforms=source.uniforms
  return program
 }
 textures(program,m,v,node){
  // An upload callback can render another view during this lookup.
  const fields=program.textures,values=v.textureValues??=[],n=fields.length*2
  for(let i=0;i<fields.length;i++){
   const f=fields[i],record=textureFor(f,program,m,this.r,v,node)
   // External textures can replace a view or sampler on the same record.
   values[i*2]=record.view
   values[i*2+1]=f.shadow?this.r.maps.comparison:record.sampler
  }
  // Neighbouring materials can differ in their uniforms yet sample the
  // same images. Resolve every live texture first, including replacements.
  const prior=v.textureSet,sets=program.sets
  if(prior&&prior.layout===program.layout&&sameTextures(prior,values,n)){
   // The next view can visit these materials in the opposite order.
   if(sets[0]!==prior&&!sets.includes(prior))remember(sets,prior)
   return prior.group
  }
  for(let j=0;j<sets.length;j++){
   const saved=sets[j]
   if(!sameTextures(saved,values,n))continue
   v.textureSet=saved
   return saved.group
  }
  const entries=[]
  for(let i=0;i<fields.length;i++){
   const f=fields[i]
   entries.push({binding:f.binding,resource:values[i*2]},{binding:f.binding+1,resource:values[i*2+1]})
  }
  const group=this.device.createBindGroup({label:program.label,layout:program.layout,entries})
  v.textureSet={layout:program.layout,values:values.slice(0,n),group}
  remember(sets,v.textureSet)
  return group
 }
 pipeline(program,m,o,streams,pass,inverted,prewarm=false,solid=false,allowPrime=false){
  if(program.residency?.cards===null)throw Error('Retired material program')
  const coverage=!!m.alphaToCoverage&&pass.samples>1
  const prime=allowPrime===true&&o.gpuDepthPrime===true&&!solid&&primeable(o,m,program,pass)
  const flags=+inverted+2*!!m.colorWrite+4*!!m.depthTest+8*!!m.depthWrite+16*m.side+64*m.depthFunc+1024*m.blending+
   8192*coverage+16384*!!m.premultipliedAlpha+32768*!!m.transparent+65536*!!o.isLine+131072*!!o.isLineLoop+16777216*solid+33554432*prime
  const slot=prime?2:+m.colorWrite
  const custom=m.blending===CustomBlending
  const bias=m.polygonOffset?Math.round(m.polygonOffsetUnits):0,slope=m.polygonOffset?m.polygonOffsetFactor:0
  let pair=program.bindingCache.get(streams)
  const cached=pair?.[slot]
  const mode=nativePoints(o)?'point-list':o.isPoints?'triangle-strip':o.isLineLoop?'line-strip':o.isLine?'line-list':'triangle-list'
  const strip=mode==='line-strip'&&o.geometry.index?(o.geometry.index.array instanceof Uint32Array?'uint32':'uint16'):''
  // Mutable state must be checked before either reusing or prewarming a
  // pipeline. A draw might arrive before its asynchronous warmup is ready.
  if(cached?.flags===flags&&cached.target===pass.signature&&cached.mode===mode&&cached.strip===strip&&
     cached.bias===bias&&cached.slope===slope&&(!custom||sameBlend(cached.custom,m))&&
     (prewarm||cached.record.pipeline&&(!prime||cached.record.prime.pipeline)))return cached.record
  const blendID=custom?m.blendSrc+','+m.blendDst+','+m.blendEquation+','+m.blendSrcAlpha+','+m.blendDstAlpha+','+m.blendEquationAlpha:''
  const side=m.side===2||o.isPoints||o.isSprite||o.isLine?'none':m.side===1?'front':'back'
  const face=inverted!==!pass.screen?'cw':'ccw'
  const signature=pass.signature+'/'+mode+strip+side+face+'/'+flags+'/'+blendID+'/'+bias+'/'+slope+(solid?'/solid':'')
  const k=program.id+':'+signature+':'+streams.key
  let record=this.pipelines.get(k)
  if(!record){
   const desc={
    label:program.label,layout:program.pipelineLayout,
    vertex:{module:prime?primeVertex(this,program):program.vertex,entryPoint:'main',buffers:streams.buffers},
    fragment:{module:fragmentFor(this,program,signature),entryPoint:'main',targets:colorTargets(pass.formats,m)},
    primitive:{topology:mode,frontFace:face,cullMode:side},
    multisample:{count:pass.samples||1,alphaToCoverageEnabled:coverage}
   }
   if(strip)desc.primitive.stripIndexFormat=strip
   if(pass.depth)desc.depthStencil={format:'depth32float',depthWriteEnabled:m.depthWrite&&m.depthTest,
    depthCompare:!m.depthTest?'always':compares[m.depthFunc]??'less-equal',depthBias:bias,depthBiasSlopeScale:slope}
   record=this.prepare(k,signature,desc,program,prewarm)
   if(prime)record.prime=this.prepare(k+'/prime',signature+'/prime',primeDescription(this,desc),program,prewarm)
  }
  if(!prewarm&&record.prime&&!record.prime.pipeline)record.prime.pipeline=this.device.createRenderPipeline(record.prime.desc)
  if(!prewarm&&!record.pipeline)record.pipeline=this.device.createRenderPipeline(record.desc)
  if(!pair){pair=[null,null];program.bindingCache.set(streams,pair)}
  const blendState=custom?{src:m.blendSrc,dst:m.blendDst,op:m.blendEquation,
   srcAlpha:m.blendSrcAlpha,dstAlpha:m.blendDstAlpha,opAlpha:m.blendEquationAlpha}:null
  pair[slot]={target:pass.signature,flags,mode,strip,bias,slope,custom:blendState,record}
  return record
 }
}
