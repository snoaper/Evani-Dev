import {Maps} from './maps.mjs'
import {DataTexture,Data3DTexture,DataArrayTexture,RedFormat,RedIntegerFormat,
 RGBAFormat,HalfFloatType,UnsignedByteType,UnsignedIntType,FloatType,LinearFilter} from './surfaces.mjs'

// Hardware check from the repository root:
// python3 -m http.server 8000 --bind 127.0.0.1 --directory crates/evani-render/web
// Open http://127.0.0.1:8000/ and run in the browser console:
// await (await import('./maps-mips.check.mjs')).checkMaps()
// A host can also pass its existing WebGPU device as in pages.check.mjs.
export async function checkMaps(device){
 const own=!device
 if(own){
  const adapter=await navigator.gpu?.requestAdapter()
  if(!adapter||adapter.info?.isFallbackAdapter||adapter.isFallbackAdapter)throw Error('Hardware WebGPU is required')
  device=await adapter.requestDevice()
 }
 // Enable readback for the lighting probe without adding a copy usage in games.
 const readable=new Proxy(device,{get(target,key){
  if(key==='createTexture')return d=>target.createTexture({...d,usage:d.usage|GPUTextureUsage.COPY_SRC})
  const value=target[key]
  return typeof value==='function'?value.bind(target):value
 }})
 const maps=new Maps(readable,t=>t.destroy()),checks=[],textures=[]
 device.pushErrorScope('validation')
 const enc=device.createCommandEncoder()
 const read=device.createBuffer({size:1024,usage:GPUBufferUsage.MAP_READ|GPUBufferUsage.COPY_DST})
 function upload(t){
  textures.push(t)
  t.generateMipmaps=true
  return maps.record(t).texture
 }
 function pixel(name,texture,expected,tolerance=1,C=Uint8Array,mipLevel=texture.mipLevelCount-1,origin=[0,0,0]){
  const offset=checks.length*16
  enc.copyTextureToBuffer({texture,mipLevel,origin},{buffer:read,offset},[1,1,1])
  checks.push({name,offset,expected,tolerance,C})
 }
 try{
  // One corner texel must contribute its area even when no tap is centred
  // on it. sRGB averages in linear light and encodes the result again.
  for(const [w,h,srgb] of [[3,3,false],[3,3,true],[5,3,false],[1,3,false],[7,4,false],[4,7,false]]){
   const t=new DataTexture(new Uint8Array(w*h*4).fill(255,0,4),w,h)
   if(srgb)t.colorSpace='srgb'
   const light=1/(w*h)
   pixel('corner '+[w,h,srgb],upload(t),255*(srgb?1.055*light**(1/2.4)-.055:light),2)
  }
  const bytes=new Uint8Array(3*64).fill(7),array=new DataArrayTexture(bytes,4,4,3)
  array.flipY=true
  const layers=upload(array)
  for(let i=0;i<4;i++)bytes.fill(10*(i+1),64+i*16,80+i*16)
  bytes.fill(255,128)
  array.addLayerUpdate(1);array.needsUpdate=true
  maps.record(array)
  pixel('flipped first row',layers,40,0,Uint8Array,0,[0,0,1])
  pixel('updated layer',layers,25,1,Uint8Array,2,[0,0,1])
  pixel('untouched layer',layers,7,0,Uint8Array,2,[0,0,2])
  const dst=new DataTexture(null,4,4),target=upload(dst)
  maps.copy(new DataTexture(new Uint8Array(16).fill(255),2,2),dst,{x:2,y:2})
  pixel('copy',target,255/4)
  // First use a high layer, then a lower one, then revisit the cached layer.
  const sparse=new DataArrayTexture(null,8,8,8),atlas=upload(sparse)
  const tile=new DataTexture(new Uint8Array(64).fill(255),4,4)
  maps.copy(tile,sparse,{z:7})
  maps.copy(tile,sparse,{z:2})
  maps.copy(tile,sparse,{x:4,y:4,z:7})
  pixel('sparse layer reused',atlas,255/2,1,Uint8Array,3,[0,0,7])
  pixel('sparse layer independent',atlas,255/4,1,Uint8Array,3,[0,0,2])
  pixel('sparse layer untouched',atlas,0,0,Uint8Array,3,[0,0,3])
  for(const [format,type,C,channels,white,expected] of [
   [RGBAFormat,UnsignedByteType,Uint8Array,4,255,255/8],
   [RedFormat,UnsignedByteType,Uint8Array,1,255,255/8],
   [RGBAFormat,HalfFloatType,Uint16Array,4,0x3c00,0x3000],
   [RedFormat,FloatType,Float32Array,1,1,1/8],
   [RedIntegerFormat,UnsignedIntType,Uint32Array,1,42,42]
  ]){
   const data=new C(8*channels).fill(white,0,type===UnsignedIntType?8:channels)
   const t=new Data3DTexture(data,1,1,8)
   t.type=type;t.format=format
   const volume=upload(t)
   if(volume.mipLevelCount!==4)throw Error('Missing volume levels in '+volume.format)
   pixel(volume.format,volume,expected,type===UnsignedByteType?1:0,C)
  }
  for(const [w,h,d] of [[3,1,1],[1,1,3],[3,3,1],[3,1,3],[1,3,3],[3,3,3],[5,4,3]]){
   for(const k of [1,4]){
    const t=new Data3DTexture(new Uint8Array(w*h*d*k).fill(255,0,k),w,h,d)
    t.format=k===1?RedFormat:RGBAFormat
    pixel('volume corner '+[w,h,d,k],upload(t),255/(w*h*d),2)
   }
  }
  // A uniform HDR sky must remain constant in the sharp, roughest and
  // diffuse bands, including the corner of the final partial workgroup.
  for(const [type,data] of [[HalfFloatType,new Uint16Array(19*9*4).fill(0x4000)],[FloatType,new Float32Array(19*9*4).fill(2)]]){
   const sky=new DataTexture(data,19,9,RGBAFormat,type)
   sky.minFilter=sky.magFilter=LinearFilter
   textures.push(sky)
   const probe=maps.environment(sky).texture
   for(const band of [0,7,8])pixel('illumination '+[type,band],probe,0x4000,1,Uint16Array,0,[18,8,band])
  }
  device.queue.submit([enc.finish()])
  await read.mapAsync(GPUMapMode.READ)
  const data=read.getMappedRange()
  for(const {name,offset,expected,tolerance,C} of checks){
   const actual=new C(data,offset,1)[0]
   if(!(Math.abs(actual-expected)<=tolerance))throw Error(name+' expected '+expected+' got '+actual)
  }
  return {compared:checks.length}
 }finally{
  const error=await device.popErrorScope()
  read.destroy()
  for(const t of textures)t.dispose()
  if(own)device.destroy()
  if(error)throw Error(error.message)
 }
}
