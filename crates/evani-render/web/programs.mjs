import {specialize} from './shading.mjs'
import {compilePair} from './compile.mjs'
import {lightBytes} from './view.mjs'
import {NoBlending,AdditiveBlending,CustomBlending,OneFactor,OneMinusSrcAlphaFactor,GreaterDepth} from './surfaces.mjs'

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
const hashFlags=(o,m,v,r)=>+!!o.isInstancedMesh+2*!!o.instanceColor+4*!!(m.vertexColors&&o.geometry.attributes.color)+
 8*!!v.screen+16*!!v.world?.fog+32*!!v.clip+64*!!v.depthOnly+128*!!o.isPoints+256*!!o.isSprite+
 512*!!m.map+1024*!!(m.alphaTest>0)+2048*!!m.alphaMap+4096*!!m.normalMap+8192*!!m.roughnessMap+
 16384*!!m.metalnessMap+32768*!!m.emissiveMap+65536*!!m.aoMap+131072*!!(m.clearcoat>0)+
 262144*!!m.transparent+524288*!!(m.side===1)+1048576*!!(r.toneMapping)+2097152*!!(m.side===2)
function flags(o,m,v,r){
 const n=hashFlags(o,m,v,r)+4194304*!!(m.isShaderMaterial&&o.geometry.attributes.color?.itemSize===4)
 if(!o.isSkinnedMesh&&!o.morphTargetInfluences)return n
 return n+'-'+(o.skeleton?.bones.length??0)+'-'+(o.morphTargetInfluences?.length??0)+'-'+(o.geometry.morphTargetsRelative?1:0)
}

export class UniformArena{
 pages=[];slot=0;limit=8*1024*1024
 constructor(device,layout,tiles){this.device=device;this.layout=layout;this.tiles=tiles;this.begin()}
 begin(){this.slot=0;for(const p of this.pages)p.used=0}
 allocate(bytes){
  const n=Math.ceil(bytes/256)*256
  let page=this.pages[this.slot]
  if(page&&page.used+n+drawBytes>this.limit)page=this.pages[++this.slot]
  if(!page){
   const buffer=this.device.createBuffer({label:'Evani view and draw arena',size:this.limit,usage:64|8})
   const data=new ArrayBuffer(this.limit)
   page={used:0,buffer,floats:new Float32Array(data),ints:new Int32Array(data),uints:new Uint32Array(data),groups:new Map()}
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
 const t=name==='evAtlas'?view.atlas:program.uniforms[name]?.value??m[name]
 if(!t?.isTexture)return maps.placeholder(field.dimension,field.shadow||field.depth?'depth':field.integer?'uint':'float')
 if(t.target&&t.target===view.target)return maps.placeholder(field.dimension,field.shadow||field.depth?'depth':'float')
 return maps.record(t)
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
let pipelineID=0
export class Programs{
 materials=new WeakMap();cache=new Map();modules=new Map();bindings=[];pipelines=new Map()
 constructor(r,api){
  this.r=r;this.api=api
  this.device=r.device
  this.drawLayout=r.device.createBindGroupLayout({label:'Evani parameter blocks',entries:[
   {binding:0,visibility:3,buffer:{type:'uniform',hasDynamicOffset:true}},
   {binding:1,visibility:2,buffer:{type:'uniform',hasDynamicOffset:true}},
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
 find(o,m,g,v){
  let record=this.materials.get(m)
  if(!record||record.version!==m.version){
   record={version:m.version,cards:new Map()}
   this.materials.set(m,record)
  }
  const key=flags(o,m,v,this.r)
  let program=record.cards.get(key)
  if(program)return program
  const config={fog:!!v.world?.fog,back:m.side===1,instanced:!!o.isInstancedMesh,tinted:!!o.instanceColor,clip:!!v.clip,colorSize:g.attributes.color?.itemSize,tiled:this.r.options?.tiled,
   screen:!!v.screen,depthOnly:!!v.depthOnly,tone:!!this.r.toneMapping,joints:o.skeleton?.bones.length,depthNames:this.r.depthUniforms}
  const source=specialize(m,o,g,config,this.r)
  const codeKey=key+'|'+JSON.stringify(source.flags)+'|'+source.vs+'\n///\n'+source.fs
  let compiled=this.cache.get(codeKey)
  if(!compiled){
   const label=(m.name||o.name||m.type)+' / '+this.cache.size
   try{
    if(this.r.debugShaders)config.inspect=files=>this.r.inspect?.(label,files)
    const result=compilePair(this.api,source,config)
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
  const fields=program.textures,values=this.bindings,n=fields.length
  for(let i=0;i<n;i++)values[i]=textureFor(fields[i],program,m,this.r,v)
  outer:for(let j=0;j<program.sets.length;j++){
   const saved=program.sets[j]
   for(let i=0;i<n;i++)if(saved.values[i]!==values[i])continue outer
   return saved.group
  }
  const entries=[]
  for(let i=0;i<n;i++){
   const f=fields[i],record=values[i]
   entries.push({binding:f.binding,resource:record.view},{binding:f.binding+1,resource:f.shadow?this.r.maps.comparison:record.sampler})
  }
  const group=this.device.createBindGroup({label:program.label,layout:program.layout,entries})
  if(program.sets.length>=6)program.sets.pop()
  program.sets.unshift({values:values.slice(0,n),group})
  return group
 }
 pipeline(program,m,o,streams,pass,inverted,prewarm=false,solid=false){
  const flags=+inverted+2*!!m.colorWrite+4*!!m.depthTest+8*!!m.depthWrite+16*m.side+64*m.depthFunc+1024*m.blending+16777216*solid
  const slot=+m.colorWrite
  let pair=program.bindingCache.get(streams)
  let record=pair?.[slot]
  if(record?.flags===flags&&record.target===pass.signature&&record.pipeline&&
     !m.polygonOffset&&!m.transparent)return record.pipeline
  const mode=o.isPoints?'triangle-strip':o.isLineLoop?'line-strip':o.isLine?'line-list':'triangle-list'
  const side=m.side===2||o.isPoints||o.isSprite||o.isLine?'none':m.side===1?'front':'back'
  const face=inverted!==!pass.screen?'cw':'ccw'
  const mask=m.colorWrite?15:0
  const bias=m.polygonOffset?Math.round(m.polygonOffsetUnits):0,slope=m.polygonOffset?m.polygonOffsetFactor:0
  const signature=pass.signature+'/'+mode+side+face+mask+Number(m.depthTest)+Number(m.depthWrite)+m.depthFunc+m.blending+'/'+bias+'/'+slope+(solid?'/solid':'')
  if(record?.pipeline?.signature===signature&&!m.transparent&&(record.pipeline.pipeline||prewarm))return record.pipeline
  const k=program.id+':'+signature+':'+streams.key+(m.transparent?JSON.stringify(blend(m)):'')
  record=this.pipelines.get(k)
  if(!record){
   const desc={
    label:program.label,layout:program.pipelineLayout,
    vertex:{module:program.vertex,entryPoint:'main',buffers:streams.buffers},
    fragment:{module:fragmentFor(this,program,signature),entryPoint:'main',targets:pass.formats.map(format=>({format,blend:blend(m),writeMask:mask}))},
    primitive:{topology:mode,frontFace:face,cullMode:side},
    multisample:{count:pass.samples||1}
   }
   if(mode==='line-strip'&&o.geometry.index)desc.primitive.stripIndexFormat=o.geometry.index.array instanceof Uint32Array?'uint32':'uint16'
   if(pass.depth)desc.depthStencil={format:'depth32float',depthWriteEnabled:m.depthWrite&&m.depthTest,
    depthCompare:!m.depthTest?'always':m.depthFunc===GreaterDepth?'greater':'less-equal',depthBias:bias,depthBiasSlopeScale:slope}
   record=this.prepare(k,signature,desc,program,prewarm)
  }
  if(!prewarm&&!record.pipeline)record.pipeline=this.device.createRenderPipeline(record.desc)
  if(!m.transparent){
   if(!pair){pair=[null,null];program.bindingCache.set(streams,pair)}
   pair[slot]={target:pass.signature,flags:m.polygonOffset?-1:flags,pipeline:record.pipeline?record:null}
  }
  return record
 }
}
