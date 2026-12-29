// Pipeline specialization and reflection. Input is authored material GLSL
// or a built-in Evani surface. Output is a pair of WGSL modules and an
// explicit WebGPU resource layout. The compiler runs only on a cache miss.
import {lightBlock,tilesBlock} from './shading.mjs'
import {normalize,integer} from './material-source.mjs'
// A field called light.color is not a request for a vertex colour stream.
// Ignore structure members when inferring built-ins and active resources.
function words(source){
 const globals=source.includes('struct')?source.replace(/\bstruct\s+\w+\s*\{[^{}]*\}/g,''):source
 return new Set(globals.replace(/\.\s*\b[A-Za-z_]\w*/g,' ').match(/\b[A-Za-z_]\w*/g))
}
const shape={
 mat4:[16,4],mat3:[12,4],vec4:[4,4],vec3:[3,4],vec2:[2,2],float:[1,1],
 uvec4:[4,4],uvec3:[3,4],uvec2:[2,2],ivec4:[4,4],ivec3:[3,4],ivec2:[2,2],int:[1,1],uint:[1,1],bool:[1,1]
}
const builtin={
 modelMatrix:'mat4',modelViewMatrix:'mat4',projectionMatrix:'mat4',viewMatrix:'mat4',normalMatrix:'mat3',
 cameraPosition:'vec3',toneMappingExposure:'float',evViewport:'vec2',isOrthographic:'bool'
}
const materialFields={
 diffuse:'vec3',emissive:'vec3',opacity:'float',roughness:'float',metalness:'float',
 alphaTest:'float',mapTransform:'mat3',normalScale:'vec2',aoMapIntensity:'float',envMapIntensity:'float',
 evCoat:'vec2',evSpecular:'vec3',evWeights:'vec4',evBind:'mat4',evBindInv:'mat4',evReceives:'float',
 evClip:'vec4',evRotation:'float',evCenter:'vec2',evPoint:'vec2',fogDensity:'float',fogColor:'vec3',
 map:'sampler2D',normalMap:'sampler2D',roughnessMap:'sampler2D',metalnessMap:'sampler2D',aoMap:'sampler2D',emissiveMap:'sampler2D',alphaMap:'sampler2D'
}
const inputs={position:'vec3',normal:'vec3',tangent:'vec4',uv:'vec2',color:'vec4',skinWeight:'vec4',skinIndex:'vec4',evMorph0:'vec3',evMorph1:'vec3',evMorph2:'vec3',evMorph3:'vec3'}
const variable=/\b((?:(?:flat|smooth|noperspective|centroid|sample)\s+)*)(varying|attribute|in|out)\s+(\w+)\s+((?:\w+\s*,\s*)*\w+)\s*;/g
const uniform=/\buniform\s+(\w+)\s+([^;{}]+);/g
const align=(x,n)=>Math.ceil(x/n)*n
function layout(fields){
 let cursor=0
 const list=[...fields.values()]
 const order=f=>f.count||shape[f.type]?.[1]===4?4:shape[f.type]?.[1]
 list.sort((a,b)=>order(b)-order(a))
 for(const f of list){
  if(!shape[f.type])throw Error('Unrecognised material parameter '+f.type+' '+f.name)
  const [size,alignment]=shape[f.type]
  cursor=align(cursor,f.count?4:alignment)
  f.offset=cursor
  f.stride=f.count?align(size,4):size
  cursor+=f.stride*(f.count||1)
 }
 return {fields:list,bytes:Math.max(16,align(cursor,4)*4)}
}

function declarations(text,vertex,uniforms,attributes,vary,outputs){
 const sizes=new Map()
 for(const m of text.matchAll(/\bconst\s+int\s+(\w+)\s*=\s*(\d+)\s*;/g))sizes.set(m[1],Number(m[2]))
 const body=text.replace(uniform,(_,type,list)=>{
  for(const entry of list.split(',')){
   const m=/^(\w+)(?:\s*\[\s*([^\]]+)\s*\])?$/.exec(entry.trim())
   if(!m)throw Error('Invalid parameter '+entry)
   const name=m[1],count=m[2]?integer(m[2],sizes):0
   if(m[2]&&count<=0)throw Error('Invalid array length '+entry)
   if(uniforms.has(name)&&uniforms.get(name).type!==type)throw Error('Conflicting parameter '+name)
   uniforms.set(name,{type,name,count})
  }
  return ''
 })
 const raw=body.replace(/layout\s*\(\s*location\s*=\s*(\d+)\s*\)\s*out\s+(\w+)\s+(\w+)\s*;/g,(_,n,type,name)=>{
  outputs.set(name,{type,location:+n});return ''
 })
 return raw.replace(variable,(_,qualifiers,kind,type,names)=>{
  // Sampling without explicit interpolation is lost by some GLSL
  // frontends. Mark perspective interpolation on both sides of the link.
  const interpolation=qualifiers.trim()
  const qualifier=/^(?:centroid|sample)$/.test(interpolation)?'smooth '+interpolation:interpolation
  for(const name of names.split(/\s*,\s*/)){
   if(kind==='attribute'||(vertex&&kind==='in'))attributes.set(name,{name,type})
   else if(!vertex&&kind==='out')outputs.set(name,{type,location:outputs.size})
   else{
    const old=vary.get(name)
    if(old&&old.type!==type)throw Error('Varying mismatch '+name)
    const v=old??{name,type,qualifier}
    if(qualifier)v.qualifier=qualifier
    v[vertex?'vs':'fs']=true
    vary.set(name,v)
   }
  }
  return ''
 })
}

function textureBindings(f,binding){
 const {name,type}=f,shadow=type.endsWith('Shadow'),prefix=type.startsWith('u')?'u':type.startsWith('i')?'i':''
 const dim=type.includes('Array')?'2DArray':type.includes('3D')?'3D':type.includes('Cube')?'Cube':'2D'
 f.dimension=dim==='2DArray'?'2d-array':dim.toLowerCase();f.shadow=shadow;f.integer=prefix;f.binding=binding
 const target='evImage_'+name,sampler='evSampler_'+name
 return 'layout(set=1,binding='+binding+') uniform '+prefix+'texture'+dim+' '+target+';\n'+
  'layout(set=1,binding='+(binding+1)+') uniform sampler'+(shadow?'Shadow':'')+' '+sampler+';\n'
}
// GLSL allows texture + sampler pairs as function parameters. Split those
// into separate resources to match the browser's binding model.
function splitSamplers(source,textures){
 if(!textures.size&&!source.includes('sampler'))return source
 let s=source.replace(/\btexture(?:2D|Cube)\b/g,'texture')
 const functions=[]
 if(s.includes('sampler'))s=s.replace(/\b(\w+)\s+(\w+)\s*\(([^{}();]*\bsampler(?:2D|3D)\b[^{}();]*)\)\s*\{/g,(_,ret,fn,args)=>{
  const params=args.split(','),indexes=[]
  for(let i=0;i<params.length;i++){
   const m=/\bsampler(2D|3D)\s+(\w+)/.exec(params[i])
   if(!m)continue
   const [,dim,name]=m
   params[i]='texture'+dim+' evImage_'+name+', sampler evSampler_'+name
   textures.set(name,{type:'sampler'+dim,local:true,name})
   indexes.push(i)
  }
  functions.push({fn,indexes})
  return ret+' '+fn+'('+params.join(',')+'){'
 })
 for(const {fn,indexes} of functions){
  // Calls can have nested constructors and function calls after the
  // sampler arguments. Split only at commas at this call's own depth.
  const changes=[]
  for(const match of s.matchAll(new RegExp('\\b'+fn+'\\s*\\(','g'))){
   let start=match.index+match[0].length,level=1,slot=0
   for(let j=start;j<s.length&&level;j++){
    const c=s[j]
    if(level===1&&(c===','||c===')')){
     const arg=s.slice(start,j).trim()
     if(indexes.includes(slot)&&textures.has(arg))changes.push({start,end:j,arg})
     slot++;start=j+1
    }
    if(c==='('||c==='[')level++
    if(c===')'||c===']')level--
   }
  }
  changes.sort((a,b)=>b.start-a.start)
  for(const {start,end,arg} of changes)s=s.slice(0,start)+'evImage_'+arg+',evSampler_'+arg+s.slice(end)
 }
 return s.replace(/\b(texture(?:Grad|Lod|Size|Offset)?|texelFetch)\s*\(\s*(\w+)\s*,/g,(call,op,name)=>{
  const f=textures.get(name)
  if(!f)return call
  if(op==='textureSize')return op+'(evImage_'+name+','
  return op+'('+f.type+'(evImage_'+name+',evSampler_'+name+'),'
 })
}

function patchDepth(text,texture){
 const name='evImage_'+texture.name
 let s=text.replace(new RegExp('var '+name+'(:\\s*)texture_2d<f32>'), 'var '+name+'$1texture_depth_2d')
 const pattern=new RegExp('\\b(textureLoad|textureSampleLevel|textureSample)\\('+name+',','g')
 const changes=[]
 for(const m of s.matchAll(pattern)){
  let i=m.index+m[0].length,n=1,last=0
  while(n&&i<s.length){
   const ch=s[i++]
   if(ch==='(')n++
   else if(ch===')')n--
   else if(ch===','&&n===1)last=i
  }
  const call=m[1]==='textureSampleLevel'?
   s.slice(m.index,last)+' i32('+s.slice(last,i-1).trim()+'))':s.slice(m.index,i)
  changes.push({i:m.index,end:i,call})
 }
 for(const c of changes.reverse())s=s.slice(0,c.i)+'vec4<f32>('+c.call+')'+s.slice(c.end)
 return s
}

function translate(api,source,vertex,textures){
 let result
 try{result=api.material(source,vertex)}catch(cause){
  const err=Error((vertex?'Vertex':'Fragment')+' material failed\n'+String(cause))
  err.source=source
  throw err
 }
 if(!vertex)result='diagnostic(off, derivative_uniformity);\n'+result
 for(const f of textures)if(f.depth&&!f.shadow)result=patchDepth(result,f)
 return result
}

// Vertex shaders have no implicit texture derivatives. A level-zero
// lookup preserves the behaviour of authored vertex displacement maps.
function vertexSamples(s){
 if(!s.includes('texture'))return s
 const calls=[]
 for(const match of s.matchAll(/\b(?:texture2D|texture)\s*\(/g)){
  let i=match.index+match[0].length,level=1,separators=0
  for(;i<s.length&&level;i++){
   if(s[i]==='(')level++
   else if(s[i]===')')level--
   else if(s[i]===','&&level===1)separators++
  }
  if(separators===1)calls.push(i-1)
 }
 for(const i of calls.reverse())s=s.slice(0,i)+',0.'+s.slice(i)
 return s.replace(/\b(?:texture2D|texture)\s*\(/g,'textureLod(')
}
// std140 pads scalar and two-component arrays to a 16-byte stride. Use
// matching four-component WGSL storage and unpack only at the indexed read.
const paddedArray={float:'vec4',int:'ivec4',uint:'uvec4',bool:'ivec4',vec2:'vec4',ivec2:'ivec4',uvec2:'uvec4'}
function translateFields(s,f){
 if(!f.count||!paddedArray[f.type]||!s.includes(f.name))return s
 const flag=f.type==='bool'
 const prefix=(flag?'(':'')+'evArray_'+f.name+'['
 const suffix=flag?'.x!=0)':f.type.endsWith('2')?'.xy':'.x'
 const edits=[]
 for(const m of s.matchAll(new RegExp('\\b'+f.name+'\\s*\\[','g'))){
  const start=m.index+m[0].length
  let end=start,level=1
  while(end<s.length&&level){
   const ch=s[end++]
   if(ch==='[')level++
   if(ch===']')level--
  }
  if(level)throw Error('Unclosed material index '+f.name)
  edits.push({at:m.index,to:start,text:prefix},{at:end,to:end,text:suffix})
 }
 // Apply the inner and outer reads independently, even for table[table[i]].
 for(const e of edits.sort((a,b)=>b.at-a.at))s=s.slice(0,e.at)+e.text+s.slice(e.to)
 return s
}
function line(f){
 if(f.count&&paddedArray[f.type])return paddedArray[f.type]+' evArray_'+f.name+'['+f.count+'];'
 if(f.type==='bool')return 'int evBool_'+f.name+';'
 return f.type+' '+f.name+(f.count?'['+f.count+']':'')+';'
}
const hasWord=(s,name)=>new RegExp('\\b'+name+'\\b').test(s)
function stageSource(source,flags){
 // Inactive directives and padded macro values should not force another
 // translation of the same stage. Keep whitespace between operator tokens.
 return normalize(source,flags).replace(/\r?\n(?:[ \t]*\r?\n)+/g,'\n')
  .replace(/([=(,]) +([\w.]+) +(?=[,;)])/g,'$1$2')
}
export function compilePair(api,spec,settings={}){
 const vary=new Map(),outputs=new Map(),layoutInputs=new Map(),params=new Map()
 let v=declarations(stageSource(spec.vs,spec.flags),true,params,layoutInputs,vary,outputs)
 let f=declarations(stageSource(spec.fs,spec.flags),false,params,layoutInputs,vary,outputs)
 const screen=settings.screen,point=spec.points,custom=spec.mode==='custom'
 if(hasWord(f,'gl_FragColor')){
  outputs.set('evOut',{type:'vec4',location:0})
  f=f.replace(/\bgl_FragColor\b/g,'evOut')
 }
 if(!outputs.size&&!settings.depthOnly)throw Error('Missing colour output')
 let vsHeader='',fsHeader='',shared='#version 450\n',init='',end=''
 if(point){
  vary.set('evPointST',{name:'evPointST',type:'vec2',fs:true,vs:true})
  vsHeader+='float evDiameter=1.;\n'
  v=v.replace(/\bgl_PointSize\b/g,'evDiameter')
  f=f.replace(/\bgl_PointCoord\b/g,'evPointST')
  end+='vec2 evQuad=vec2(float(gl_VertexIndex&1),float((gl_VertexIndex>>1)&1));evPointST=vec2(evQuad.x,1.-evQuad.y);gl_Position.xy+=(evQuad*2.-1.)*max(1.,evDiameter)*gl_Position.w/evViewport;\n'
 }else if(v.includes('gl_PointSize'))vsHeader+='float gl_PointSize;\n'
 v=v.replace(/\bgl_InstanceID\b/g,'int(gl_InstanceIndex)').replace(/\bgl_VertexID\b/g,point?'int(gl_InstanceIndex)':'int(gl_VertexIndex)')
 if(screen&&f.includes('gl_FragCoord'))f=f.replace(/\bgl_FragCoord\b/g,'(vec4(gl_FragCoord.x,evViewport.y-gl_FragCoord.y,gl_FragCoord.zw))')
 if(!screen)end+='gl_Position.y=-gl_Position.y;\n'
 end+='gl_Position.z=.5*(gl_Position.z+gl_Position.w);'
 const vWords=words(v+' '+end),fWords=words(f)
 // Absolute target frames must feed the entire vertex program, including
 // authored suspension, skinning, clipping and depth hooks. The same weights
 // also drive Mesh.getVertexPosition on the CPU for hit detection.
 const absolute=vWords.has('position')?spec.flags.EV_ABSOLUTE_POSES||0:0
 if(absolute){
  vWords.add('evWeights')
  for(let i=0;i<absolute;i++)vWords.add('evMorph'+i)
 }
 const fields=custom?builtin:{...builtin,...materialFields}
 for(const [name,type] of Object.entries(fields)){
  if((vWords.has(name)||fWords.has(name))&&!params.has(name))params.set(name,{name,type,count:0})
 }
 if(vWords.has('evBones'))params.set('evBones',{type:'mat4',name:'evBones',count:settings.joints||64})
 const standard={...inputs}
 if(custom)standard.color=settings.colorSize===4?'vec4':'vec3'
 if(settings.instanced)standard.instanceMatrix='mat4'
 if(settings.tinted)standard.instanceColor='vec3'
 for(const [name,type] of Object.entries(standard))if(vWords.has(name)&&!layoutInputs.has(name)){
  layoutInputs.set(name,{name,type})
 }
 const attributes=[]
 let loc=0
 for(const a of layoutInputs.values()){
  if(!vWords.has(a.name))continue
  a.location=loc
  if(a.type==='mat4'){
   const cols=[]
   for(let j=0;j<4;j++){
    const name='evCol'+loc
    vsHeader+='layout(location='+(loc++)+') in vec4 '+name+';\n';cols.push(name)
   }
   vsHeader+='mat4 '+a.name+';\n'
   init+=a.name+'=mat4('+cols.join(',')+');\n'
  }else if(absolute&&a.name==='position'){
   vsHeader+='layout(location='+(loc++)+') in vec3 evBasePosition;\nvec3 position;\n'
   init+='position=evBasePosition;\n'
   for(let i=0;i<absolute;i++)init+='position+=(evMorph'+i+'-evBasePosition)*evWeights['+i+'];\n'
  }else vsHeader+='layout(location='+(loc++)+') in '+a.type+' '+a.name+';\n'
  a.size=shape[a.type][0]
  attributes.push(a)
 }
 // Feed the same column-major, float32 view and inverse-transpose
 // matrices to stock vertices. Keep the public shader expressions and
 // operation order intact, including nonuniform scales and shear.
 if(settings.batch)for(const [name,n] of [['modelViewMatrix',4],['normalMatrix',3]]){
  if(!params.delete(name))continue
  const type='mat'+n,columns=[]
  attributes.push({name,type,location:loc,size:n*n,perObject:true})
  for(let col=0;col<n;col++){
   const input='evObject'+loc
   vsHeader+='layout(location='+(loc++)+') in vec'+n+' '+input+';\n'
   columns.push(input)
  }
  // Object-space normal maps read normalMatrix in the fragment. Forward
  // the per-object columns without interpolation instead of a draw uniform.
  if(fWords.has(name))vary.set(name,{name,type,qualifier:'flat',vs:true,fs:true})
  else vsHeader+=type+' '+name+';\n'
  init+=name+'='+type+'('+columns.join(',')+');\n'
 }
 let next=0,fragmentInit=''
 for(const {name,type,qualifier,vs,fs} of vary.values()){
  if(!fs||!fWords.has(name)){
   if(vs&&vWords.has(name))vsHeader+=type+' '+name+';\n'
   continue
  }
  if(!vs)throw Error('Unlinked varying '+name)
  const matrix=/^mat([234])(?:x([234]))?$/.exec(type)
  const columns=matrix?+matrix[1]:1
  const columnType=matrix?'vec'+(matrix[2]??matrix[1]):type
  if(matrix){
   // A matrix varying is several independently interpolated columns.
   // WGSL stage I/O may contain only numeric scalars and vectors.
   vsHeader+=type+' '+name+';\n'
   fsHeader+=type+' '+name+';\n'
  }
  for(let i=0;i<columns;i++){
   const symbol=matrix?'evVary'+next:name
   const slot='layout(location='+(next++)+') '+(qualifier?qualifier+' ':'')
   vsHeader+=slot+'out '+columnType+' '+symbol+';\n'
   fsHeader+=slot+'in '+columnType+' '+symbol+';\n'
   if(matrix){
    end+=symbol+'='+name+'['+i+'];\n'
    fragmentInit+=name+'['+i+']='+symbol+';\n'
   }
  }
 }
 for(const [name,q] of outputs)fsHeader+='layout(location='+q.location+') out '+q.type+' '+name+';\n'
 if(settings.batch==='paint'){
  for(const name of ['diffuse','roughness','emissive','metalness'])params.delete(name)
  for(const name of ['evAlbedoRough','evEmissionMetal']){
   attributes.push({name,type:'vec4',location:loc,size:4,perObject:true})
   vsHeader+='layout(location='+(loc++)+') in vec4 '+name+'Input;\n'
   const binding='layout(location='+(next++)+') flat '
   vsHeader+=binding+'out vec4 '+name+';\n'
   fsHeader+=binding+'in vec4 '+name+';\n'
   init+=name+'='+name+'Input;\n'
  }
  // Only the stock standard fragment uses this entry point. Keep the
  // same PBR, texture and colour math, including ambient occlusion.
  fsHeader+='vec3 diffuse,emissive; float roughness,metalness;\n'
  fragmentInit+='diffuse=evAlbedoRough.xyz;roughness=evAlbedoRough.w;emissive=evEmissionMetal.xyz;metalness=evEmissionMetal.w;\n'
 }
 if(fragmentInit)f=f.replace(/\bvoid\s+main\s*\(\s*(?:void)?\s*\)\s*\{/,x=>x+fragmentInit)
 const textures=new Map(),values=new Map()
 let binding=0
 for(const field of params.values()){
  const name=field.name
  if(!vWords.has(name)&&!fWords.has(name))continue
  if(field.type.includes('sampler')){
   textures.set(name,field)
   field.depth=settings.depthNames?.has(name)??false
   field.stages=(vWords.has(name)?1:0)|(fWords.has(name)?2:0)
   const decl=textureBindings(field,binding);binding+=2
   if(field.stages&1)vsHeader+=decl
   if(field.stages&2)fsHeader+=decl
   continue
  }
  values.set(name,field)
  v=translateFields(v,field);f=translateFields(f,field)
  if(field.type==='bool'&&!field.count){
   const pattern=new RegExp('\\b'+name+'\\b','g')
   v=v.replace(pattern,'(evBool_'+name+'!=0)');f=f.replace(pattern,'(evBool_'+name+'!=0)')
  }
 }
 const pack=layout(values)
 if(pack.fields.length)shared+='layout(set=0,binding=0,std140) uniform Draw{\n'+pack.fields.map(line).join('\n')+'\n};\n'
 const maps=Array.from(textures.values())
 v=splitSamplers(vertexSamples(v),new Map(textures));f=splitSamplers(f,new Map(textures))
 const vertex=shared+vsHeader+v.replace(/\bvoid\s+main\s*\(\s*(?:void)?\s*\)/,'void evVertex()')+'\nvoid main(){'+init+'evVertex();'+end+'}\n'
 const fragment=shared+(spec.lit?lightBlock:'')+(spec.flags.EV_TILED?tilesBlock:'')+fsHeader+f
 if(settings.inspect)settings.inspect({vertex,fragment})
 const vert=translate(api,vertex,true,maps),frag=translate(api,fragment,false,maps)
 return {attributes,textures:maps,pack,vert,frag,locations:loc,interstage:next,outputCount:outputs.size}
}
