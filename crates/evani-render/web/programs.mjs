import {sharedOrm,specialize,stockSurface,uvKey} from './shading.mjs'
import {compilePair} from './compile.mjs'
import {lightBytes} from './view.mjs'
import {Material,NoBlending,AdditiveBlending,CustomBlending,OneFactor,OneMinusSrcAlphaFactor,GreaterDepth} from './surfaces.mjs'

const drawBytes=16384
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
function factor(code){return code===OneFactor?'one':code===OneMinusSrcAlphaFactor?'one-minus-src-alpha':'src-alpha'}
function blend(m){
 if(!m.transparent||m.blending===NoBlending)return undefined
 if(m.blending===CustomBlending)return {
  color:{srcFactor:factor(m.blendSrc),dstFactor:factor(m.blendDst)},
  alpha:{srcFactor:factor(m.blendSrcAlpha??m.blendSrc),dstFactor:factor(m.blendDstAlpha??m.blendDst)}
 }
 const dstFactor=m.blending===AdditiveBlending?'one':'one-minus-src-alpha'
 return {color:{srcFactor:m.premultipliedAlpha?'one':'src-alpha',dstFactor},alpha:{srcFactor:'one',dstFactor}}
}
// Low 22 bits only. Keep the higher UV descriptor out of bitwise operations.
const hashFlags=(o,m,v,r)=>
 (o.isInstancedMesh?1:0)|(o.instanceColor?2:0)|(m.vertexColors&&o.geometry.attributes.color?4:0)|
 (v.screen?8:0)|(v.world?.fog&&m.fog?16:0)|(v.clip?32:0)|(v.depthOnly?64:0)|(o.isPoints?128:0)|(o.isSprite?256:0)|
 (m.map?512:0)|(m.alphaTest>0?1024:0)|(m.alphaMap?2048:0)|(m.normalMap?4096:0)|(m.roughnessMap?8192:0)|
 (m.metalnessMap?16384:0)|(m.emissiveMap?32768:0)|(m.aoMap?65536:0)|(m.clearcoat>0?131072:0)|
 (m.transparent?262144:0)|(m.side===1?524288:0)|(r.toneMapping&&m.toneMapped?1048576:0)|(m.side===2?2097152:0)
const projectionFlag=268435456,multiHemiFlag=2**50
function flags(o,m,v,r){
 // Changing the probe or unpacking an ORM map can change the binding
 // layout even when all individual texture slots remain populated.
 const lit=m.isMeshStandardMaterial||m.isMeshLambertMaterial||m.isMeshPhysicalMaterial
 // Bits 29..49 encode the UV layout, still an exact integer. Skip all
 // texture inspection when the material has no map flags.
 const base=hashFlags(o,m,v,r)
 const mapped=base&(512|2048|4096|8192|16384|32768|65536)
 const uv=mapped&&!m.isShaderMaterial?uvKey(m,lit):0
 // Small lit draws already fit one aligned slot. The high bit of each
 // three-bit UV descriptor marks a transform. Fog, clipping, normal maps,
 // clearcoat and animated geometry can also push a draw past 256 bytes.
 // A hook changing projection mid-pass must use the live per-draw value.
 const shared=v.sharedProjection&&lit&&(uv&0x124924||base&(16|32|4096|131072)||o.isSkinnedMesh||o.morphTargetInfluences)&&
  m.onBeforeCompile===Material.prototype.onBeforeCompile&&v.eye.projectionMatrix.equals(v.sharedProjection)
 return base+projectionFlag*!!shared+4194304*!!(m.isShaderMaterial&&o.geometry.attributes.color?.itemSize===4)+
  (lit?8388608*!!v.world?.environment+16777216*!!m.flatShading+33554432*sharedOrm(m)+134217728*!!r.shadowMap?.enabled:0)+
  536870912*uv+(lit&&v.multiHemi?multiHemiFlag:0)
}
function variant(o,n){
 if(!o.isSkinnedMesh&&!o.morphTargetInfluences)return n
 return n+'-'+(o.skeleton?.bones.length??0)+'-'+(o.morphTargetInfluences?.length??0)+'-'+(o.geometry.morphTargetsRelative?1:0)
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
 bind(draw,lights){
  let group=draw.groups.get(lights)
  if(!group){
   group=this.device.createBindGroup({layout:this.layout,entries:[
    {binding:0,resource:{buffer:draw.buffer,size:drawBytes}},
    {binding:1,resource:{buffer:lights.buffer,size:lightBytes}},
    ...(this.tiles?[{binding:2,resource:{buffer:this.tiles.buffer}}]:[])
   ]})
   draw.groups.set(lights,group)
  }
  return group
 }
 flush(){for(const p of this.pages)if(p.used)this.device.queue.writeBuffer(p.buffer,0,p.floats.buffer,0,p.used);this.begin()}
 dispose(){for(const page of this.pages)page.buffer.destroy();this.pages.length=0}
}

function textureFor(field,program,m,r,view){
 const maps=r.maps,name=field.name
 if(name==='evProbe')return view.environment??=maps.environment(view.world.environment)
 if(name==='evAtlas'&&!view.atlas&&field.shadow&&field.dimension==='2d')
  return view.emptyAtlas??=maps.placeholder('2d','depth')
 const t=name==='evAtlas'?view.atlas:program.uniforms[name]?.value??m[name]
 if(!t?.isTexture)return maps.placeholder(field.dimension,field.shadow||field.depth?'depth':field.integer?'uint':'float')
 if(t.target&&t.target===view.target)return maps.placeholder(field.dimension,field.shadow||field.depth?'depth':'float')
 return maps.record(t)
}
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
  const sampleType=field.shadow||field.depth?'depth':field.integer==='u'?'uint':field.integer==='i'?'sint':field.unfiltered?'unfilterable-float':'float'
  const visibility=field.stages
  entries.push({binding:field.binding,visibility,texture:{sampleType,viewDimension:field.dimension}})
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
  return {...result,label,id:this.cache.size,layout,
   pipelineLayout:this.device.createPipelineLayout({bindGroupLayouts:[this.drawLayout,layout]}),
   vertex:this.module(result.vert,label+' vertex'),fragment:this.module(result.frag,label+' fragment'),
   outputCount:result.outputCount??(result.frag.split('@fragment')[0].match(/@location\(/g)||[]).length}
 }
 prepare(k,signature,desc,program,prewarm){
  const record={id:++pipelineID,signature,desc,getUniforms:()=>program.pack.fields,isReady(){return !!this.pipeline||!!this.failure}}
  this.pipelines.set(k,record);this.r.info.programs.push(record)
  if(prewarm){
   record.pending=this.device.createRenderPipelineAsync(desc).then(p=>{record.pipeline=p},e=>{
    record.failure=e
    this.r.reportShader?.(program.label,program.frag,[{message:e.message}])
   })
  }
  return record
 }
 find(o,m,g,v,batch=false){
  let record=this.materials.get(m)
  if(!record||record.version!==m.version){
   const plain=m.onBeforeCompile===Material.prototype.onBeforeCompile&&stockSurface(m)
   const stock=plain&&(m.isMeshStandardMaterial||m.isMeshLambertMaterial||m.isMeshPhysicalMaterial)
   const tint=plain&&(!m.defines||!Object.hasOwn(m.defines,'USE_COLOR'))
   record={version:m.version,cards:new Map(),stock,tint}
   this.materials.set(m,record)
  }
  const sunOnly=v.sunOnly&&record.stock
  // Keep the common directional-only variant in the signed small
  // integer range. The full mask is nonnegative, including zero.
  const mask=flags(o,m,v,this.r),n=sunOnly?-mask-1:mask
  // A stock instanced mesh with a tint and no vertex colours can pass
  // a constant RGB. Keep interpolation for per-vertex inputs and MSAA,
  // where sample coverage at triangle edges can round differently.
  let flatTint=false,code=n
  if((mask&7)===3&&record.tint){
   const color=o.instanceColor.data??o.instanceColor
   if(!(v.destination?.samples>1)&&(color.isInstancedBufferAttribute||color.isInstancedInterleavedBuffer))flatTint=true
   else code='smooth/'+n
  }
  const key=batch?(batch==='paint'?'paint/':'batch/')+n:variant(o,code)
  let program=record.cards.get(key)
  if(program)return program
  const config={fog:!!v.world?.fog,back:m.side===1,instanced:!!o.isInstancedMesh,tinted:!!o.instanceColor,clip:!!v.clip,colorSize:g.attributes.color?.itemSize,tiled:this.r.options?.tiled,
   screen:!!v.screen,depthOnly:!!v.depthOnly,tone:!!this.r.toneMapping,environment:!!v.world?.environment,shadows:!!this.r.shadowMap?.enabled,
   flatTint,sharedProjection:!!(mask&projectionFlag),multiHemi:mask>=multiHemiFlag,sunOnly,
   joints:o.skeleton?.bones.length,depthNames:this.r.depthUniforms}
  if(batch)config.batch=batch
  const source=specialize(m,o,g,config,this.r)
  const codeKey=key+'|'+JSON.stringify(source.flags)+'|'+source.vs+'\n///\n'+source.fs
  let compiled=this.cache.get(codeKey)
  if(!compiled){
   const label=(m.name||o.name||m.type)+' / '+this.cache.size
   try{
    if(this.r.debugShaders)config.inspect=files=>this.r.inspect?.(label,files)
    const result=compilePair(this.api,source,config)
    if(source.uvMatrices)for(const f of result.pack.fields)if(source.uvMatrices[f.name])f.uvMap=source.uvMatrices[f.name]
    for(const field of result.textures)if(!this.device.features.has('float32-filterable')&&
      (source.uniforms[field.name]?.value?.type===1015||this.r.unfilteredUniforms.has(field.name)))field.unfiltered=true
    compiled=this.link(result,label)
   }catch(e){
    this.r.reportShader?.(label,e.source||source.fs,[{message:e.message}])
    throw Error(label+' '+e.message,{cause:e})
   }
   this.cache.set(codeKey,compiled)
  }
  program={...compiled,uniforms:source.uniforms,sets:[],bindingCache:new WeakMap()}
  record.cards.set(key,program)
  this.r.properties.get(m).uniforms=source.uniforms
  return program
 }
 textures(program,m,v){
  // An upload callback can render another view during this lookup.
  const fields=program.textures,values=v.textureValues??=[],n=fields.length*2
  for(let i=0;i<fields.length;i++){
   const f=fields[i],record=textureFor(f,program,m,this.r,v)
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
 pipeline(program,m,o,streams,pass,inverted,prewarm=false,solid=false){
  const flags=+inverted+2*!!m.colorWrite+4*!!m.depthTest+8*!!m.depthWrite+16*m.side+64*m.depthFunc+1024*m.blending+
   16777216*solid+33554432*!!m.transparent+67108864*!!m.premultipliedAlpha
  const slot=+m.colorWrite
  let pair=program.bindingCache.get(streams)
  const cached=pair?.[slot]
  const mode=o.isPoints?'triangle-strip':o.isLineLoop?'line-strip':o.isLine?'line-list':'triangle-list'
  const strip=mode==='line-strip'&&o.geometry.index?(o.geometry.index.array instanceof Uint32Array?'uint32':'uint16'):''
  const bias=m.polygonOffset?Math.round(m.polygonOffsetUnits):0,slope=m.polygonOffset?m.polygonOffsetFactor:0
  // Check mutable blend and depth state before allocating a pipeline key.
  // A prewarmed pipeline can still be pending on the first real draw.
  if(cached?.flags===flags&&cached.target===pass.signature&&cached.mode===mode&&cached.strip===strip&&
     cached.bias===bias&&cached.slope===slope&&(cached.record.pipeline||prewarm)&&
     (m.blending!==CustomBlending||cached.src===m.blendSrc&&cached.dst===m.blendDst&&
      cached.srcAlpha===m.blendSrcAlpha&&cached.dstAlpha===m.blendDstAlpha))return cached.record
  const side=m.side===2||o.isPoints||o.isSprite||o.isLine?'none':m.side===1?'front':'back'
  const face=inverted!==!pass.screen?'cw':'ccw'
  const mask=m.colorWrite?15:0
  const signature=pass.signature+'/'+mode+strip+side+face+mask+Number(m.depthTest)+Number(m.depthWrite)+m.depthFunc+m.blending+'/'+bias+'/'+slope+(solid?'/solid':'')
  const k=program.id+':'+signature+':'+streams.key+(m.transparent?JSON.stringify(blend(m)):'')
  let record=this.pipelines.get(k)
  if(!record){
   const desc={
    label:program.label,layout:program.pipelineLayout,
    vertex:{module:program.vertex,entryPoint:'main',buffers:streams.buffers},
    fragment:{module:fragmentFor(this,program,signature),entryPoint:'main',targets:pass.formats.map(format=>({format,blend:blend(m),writeMask:mask}))},
    primitive:{topology:mode,frontFace:face,cullMode:side},
    multisample:{count:pass.samples||1}
   }
   if(strip)desc.primitive.stripIndexFormat=strip
   if(pass.depth)desc.depthStencil={format:'depth32float',depthWriteEnabled:m.depthWrite&&m.depthTest,
    depthCompare:!m.depthTest?'always':m.depthFunc===GreaterDepth?'greater':'less-equal',depthBias:bias,depthBiasSlopeScale:slope}
   record=this.prepare(k,signature,desc,program,prewarm)
  }
  if(!prewarm&&!record.pipeline)record.pipeline=this.device.createRenderPipeline(record.desc)
  if(!pair){pair=[null,null];program.bindingCache.set(streams,pair)}
  pair[slot]={target:pass.signature,flags,mode,strip,bias,slope,record,
   src:m.blendSrc,dst:m.blendDst,srcAlpha:m.blendSrcAlpha,dstAlpha:m.blendDstAlpha}
  return record
 }
}
