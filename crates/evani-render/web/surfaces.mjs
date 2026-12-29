import {Color,Vector2,Vector4,Matrix3,NoColorSpace} from './math.mjs'
import {Events,unique} from './buffers.mjs'

export const FrontSide=0,BackSide=1,DoubleSide=2,NoBlending=0,NormalBlending=1,AdditiveBlending=2,CustomBlending=5,
 AddEquation=100,ZeroFactor=200,OneFactor=201,SrcAlphaFactor=204,OneMinusSrcAlphaFactor=205,LessEqualDepth=3,GreaterDepth=6,
 ConstantColorFactor=211,OneMinusConstantColorFactor=212,ConstantAlphaFactor=213,OneMinusConstantAlphaFactor=214,
 RepeatWrapping=1000,ClampToEdgeWrapping=1001,NearestFilter=1003,LinearFilter=1006,LinearMipmapLinearFilter=1008,
 UnsignedByteType=1009,UnsignedIntType=1014,FloatType=1015,HalfFloatType=1016,RGBAFormat=1023,DepthFormat=1026,
 RedFormat=1028,RedIntegerFormat=1029,RGFormat=1030,RGIntegerFormat=1031,CubeReflectionMapping=301,EquirectangularReflectionMapping=303,
 RGBADepthPacking=3201,ACESFilmicToneMapping=4,PCFShadowMap=1,GLSL3='300 es'

let texID=0,matID=0
export class Uniform{
 constructor(value){this.value=value}
 clone(){return new Uniform(this.value?.clone?.()??this.value)}
}
export class Texture extends Events{
 id=++texID;uuid=unique();name='';userData={};version=0
 mapping=300;channel=0;wrapS=ClampToEdgeWrapping;wrapT=ClampToEdgeWrapping;minFilter=LinearMipmapLinearFilter;magFilter=LinearFilter
 generateMipmaps=true;mipmaps=[];format=RGBAFormat;type=UnsignedByteType
 colorSpace=NoColorSpace;flipY=true;premultiplyAlpha=false;anisotropy=1;unpackAlignment=4
 offset=new Vector2();repeat=new Vector2(1,1);center=new Vector2();rotation=0;matrix=new Matrix3();matrixAutoUpdate=true
 updateRanges=[]
 constructor(image=null){super();this.image=image;this.source={data:image,uuid:unique()}}
 set needsUpdate(value){if(value)this.version++}
 addUpdateRange(start,count){this.updateRanges.push({start,count})}
 clearUpdateRanges(){this.updateRanges.length=0}
 updateMatrix(){this.matrix.setUvTransform(this.offset.x,this.offset.y,this.repeat.x,this.repeat.y,this.rotation,this.center.x,this.center.y)}
 clone(){return new this.constructor().copy(this)}
 copy(t){
  for(const key of Object.keys(t)){
   if(['id','uuid','listeners','version','updateRanges'].includes(key))continue
   const value=t[key]
   this[key]=value?.clone?value.clone():value
  }
  this.needsUpdate=true
  return this
 }
}
Texture.prototype.isTexture=true
export class CanvasTexture extends Texture{
 constructor(canvas){super(canvas);this.needsUpdate=true}
}
CanvasTexture.prototype.isCanvasTexture=true
export class TextureLoader{
 async loadAsync(url){
  const image=new Image()
  image.crossOrigin='anonymous';image.src=url;await image.decode()
  const t=new Texture(image);t.needsUpdate=true;return t
 }
 load(url,ready,_,failed){const t=new Texture();this.loadAsync(url).then(v=>{t.copy(v);ready?.(t)},failed);return t}
}
export class DataTexture extends Texture{
 // Opt in for frequent local edits on large, power-of-two textures.
 partialMipmaps=false
 constructor(data=null,width=1,height=1,format=RGBAFormat,type=UnsignedByteType){
  super({data,width,height})
  this.type=type;this.format=format;this.minFilter=this.magFilter=NearestFilter
  this.flipY=false;this.generateMipmaps=false;this.unpackAlignment=1
 }
}
DataTexture.prototype.isDataTexture=true
export class Data3DTexture extends DataTexture{
 constructor(data,width,height,depth){super(data,width,height);this.image.depth=depth;this.wrapR=ClampToEdgeWrapping}
}
Data3DTexture.prototype.isData3DTexture=true
export class DataArrayTexture extends Data3DTexture{
 layerUpdates=new Set()
 addLayerUpdate(i){this.layerUpdates.add(i)}
 clearLayerUpdates(){this.layerUpdates.clear()}
}
DataArrayTexture.prototype.isData3DTexture=false
DataArrayTexture.prototype.isDataArrayTexture=true
export class DepthTexture extends Texture{
 constructor(width,height,type=UnsignedIntType){
  super({width,height});this.type=type;this.format=DepthFormat
  this.flipY=this.generateMipmaps=false;this.minFilter=this.magFilter=NearestFilter
 }
}
DepthTexture.prototype.isDepthTexture=true
export class RenderTarget extends Events{
 constructor(width=1,height=1,opts={}){
  super()
  this.width=width;this.height=height;this.samples=opts.samples??0
  this.depthBuffer=opts.depthBuffer!==false;this.depthTexture=opts.depthTexture??null
  this.viewport=new Vector4(0,0,width,height)
  this.textures=Array.from({length:opts.count||1},(_,i)=>{
   const t=new Texture({width,height,depth:1})
   t.isRenderTargetTexture=true;t.target=this;t.index=i
   t.flipY=false;t.minFilter=LinearFilter;t.generateMipmaps=false
   for(const k of ['type','format','wrapS','wrapT','minFilter','magFilter','generateMipmaps','colorSpace','anisotropy'])
    if(k in opts)t[k]=opts[k]
   return t
  })
  if(this.depthTexture)this.depthTexture.target=this
 }
 get texture(){return this.textures[0]}
 setSize(w,h){
  if(this.width===w&&this.height===h)return
  this.width=w;this.height=h
  this.viewport.set(0,0,w,h)
  for(const t of this.textures)Object.assign(t.image,{width:w,height:h})
  if(this.depthTexture)Object.assign(this.depthTexture.image,{width:w,height:h})
  this.dispose()
 }
}
RenderTarget.prototype.isRenderTarget=true

function copyValue(v){
 if(v?.isTexture)return v
 if(v?.clone)return v.clone()
 if(Array.isArray(v))return v.map(copyValue)
 return v
}
export class Material extends Events{
 id=++matID;uuid=unique();name='';type='Material';version=0;userData={}
 visible=true;allowOverride=true;side=FrontSide;opacity=1;transparent=false;alphaTest=0;alphaHash=false;fog=true
 depthTest=true;depthWrite=true;depthFunc=LessEqualDepth;colorWrite=true;blending=NormalBlending
 blendColor=new Color(0,0,0);blendAlpha=0
 polygonOffset=false;polygonOffsetFactor=0;polygonOffsetUnits=0;toneMapped=true;premultipliedAlpha=false
 forceSinglePass=false;vertexColors=false;wireframe=false;map=null;alphaMap=null;shadowSide=null
 setValues(o){
  if(o)for(const k of Object.keys(o)){
   const v=o[k];if(v===undefined)continue
   if(this[k]?.isColor)this[k].set(v)
   else if(v?.isVector2&&this[k]?.isVector2)this[k].copy(v)
   else this[k]=v
  }
  return this
 }
 set needsUpdate(v){if(v)this.version++}
 onBeforeCompile(){}
 onBeforeRender(){}
 customProgramCacheKey(){return this.onBeforeCompile.toString()}
 copy(other){
  for(const k of Object.keys(other)){
   if(k==='id'||k==='uuid'||k==='version'||k==='listeners'||typeof other[k]==='function')continue
   const v=other[k]
   if(k==='uniforms'){
    const u=this.uniforms={}
    for(const [name,item] of Object.entries(v))u[name]={...item,value:copyValue(item.value)}
   }else if(k==='userData'||k==='defines'||k==='extensions')this[k]={...v}
   else this[k]=copyValue(v)
  }
  return this
 }
 clone(){return new this.constructor().copy(this)}
}
Material.prototype.isMaterial=true
class Surface extends Material{
 color=new Color();emissive=new Color(0);emissiveIntensity=1
 normalMap=null;normalScale=new Vector2(1,1);aoMap=null;aoMapIntensity=1
 emissiveMap=null;envMap=null;envMapIntensity=1;flatShading=false
}
export class MeshBasicMaterial extends Surface{
 constructor(options){super();this.type='MeshBasicMaterial';this.setValues(options)}
}
MeshBasicMaterial.prototype.isMeshBasicMaterial=true
export class MeshLambertMaterial extends Surface{
 constructor(options){super();this.type='MeshLambertMaterial';this.setValues(options)}
}
MeshLambertMaterial.prototype.isMeshLambertMaterial=true
export class MeshStandardMaterial extends Surface{
 roughness=1;metalness=0;roughnessMap=null;metalnessMap=null;defines={STANDARD:''}
 constructor(options){super();this.type='MeshStandardMaterial';this.setValues(options)}
}
MeshStandardMaterial.prototype.isMeshStandardMaterial=true
export class MeshPhysicalMaterial extends MeshStandardMaterial{
 clearcoat=0;clearcoatRoughness=0;transmission=0;thickness=0;ior=1.5;specularIntensity=1;specularColor=new Color()
 constructor(options){super();this.type='MeshPhysicalMaterial';this.defines.PHYSICAL='';this.setValues(options)}
}
MeshPhysicalMaterial.prototype.isMeshPhysicalMaterial=true
export class MeshDepthMaterial extends Material{
 constructor(options){super();this.type='MeshDepthMaterial';this.depthPacking=3200;this.setValues(options)}
}
MeshDepthMaterial.prototype.isMeshDepthMaterial=true
export class ShaderMaterial extends Material{
 defines={};uniforms={};extensions={};forceSinglePass=true;fog=false
 vertexShader='void main(){gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);}'
 fragmentShader='void main(){gl_FragColor=vec4(1.);}'
 constructor(options){super();this.type='ShaderMaterial';this.setValues(options)}
}
ShaderMaterial.prototype.isShaderMaterial=true
export class RawShaderMaterial extends ShaderMaterial{type='RawShaderMaterial'}
RawShaderMaterial.prototype.isRawShaderMaterial=true
export class LineBasicMaterial extends Surface{
 constructor(options){super();this.type='LineBasicMaterial';this.linewidth=1;this.setValues(options)}
}
LineBasicMaterial.prototype.isLineBasicMaterial=true
export class PointsMaterial extends Surface{
 constructor(options){super();this.type='PointsMaterial';this.size=1;this.sizeAttenuation=true;this.setValues(options)}
}
PointsMaterial.prototype.isPointsMaterial=true
export class SpriteMaterial extends Surface{
 constructor(options){super();this.type='SpriteMaterial';this.rotation=0;this.sizeAttenuation=true;this.transparent=true;this.setValues(options)}
}
SpriteMaterial.prototype.isSpriteMaterial=true
