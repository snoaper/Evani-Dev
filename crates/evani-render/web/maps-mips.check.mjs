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
 // Reserve the first KiB for individual pixels, then read all levels of
 // three RGBA8 layers and their independently rebuilt references.
 const read=device.createBuffer({size:256*1024,usage:GPUBufferUsage.MAP_READ|GPUBufferUsage.COPY_DST})
 const pairs=[]
 let next=1024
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
 function compareMips(name,actual,reference){
  for(let mipLevel=1;mipLevel<actual.mipLevelCount;mipLevel++){
   const w=Math.max(1,actual.width>>mipLevel),h=Math.max(1,actual.height>>mipLevel),d=actual.depthOrArrayLayers
   const bytesPerRow=Math.ceil(w*4/256)*256,size=bytesPerRow*h*d
   pairs.push({name,mipLevel,w,h,d,bytesPerRow,size,offset:next})
   for(const texture of [actual,reference]){
    enc.copyTextureToBuffer({texture,mipLevel},{buffer:read,offset:next,bytesPerRow,rowsPerImage:h},[w,h,d])
    next+=size
   }
  }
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
  // Compare every byte, including untouched surroundings and a second
  // layer. Unaligned and edge patches exercise outward rounding.
  const w=128,h=128,stride=w*4
  const original=new Uint8Array(stride*h*2).map((_,i)=>(i*31+(i>>7)*7)%251)
  const patched=new DataArrayTexture(original,w,h,2),result=upload(patched)
  patched.partialMipmaps=true
  const expected=original.slice()
  for(const [x,y] of [[61,29],[121,123]]){
   const patch=new Uint8Array(7*5*4).fill(240)
   maps.copy(new DataTexture(patch,7,5),patched,{x,y,z:1})
   for(let j=0;j<5;j++)expected.set(patch.subarray(j*28,j*28+28),(h+y+j)*stride+x*4)
  }
  const edits=[]
  for(const [x,y,c] of [[17,19,33],[20,20,170],[30,35,11]]){
   const patch=new Uint8Array(7*5*4).fill(c)
   edits.push({source:new DataTexture(patch,7,5),x,y})
   for(let j=0;j<5;j++)expected.set(patch.subarray(j*28,j*28+28),(y+j)*stride+x*4)
  }
  maps.copyPatches(edits,patched,0)
  compareMips('array patch',result,upload(new DataArrayTexture(expected,w,h,2)))
  const rows=new DataTexture(original.slice(0,h*stride),w,h)
  rows.partialMipmaps=rows.flipY=true
  const updated=upload(rows)
  for(const y of [1,9,15]){
   rows.image.data.fill(y+111,y*stride,(y+1)*stride)
   rows.addUpdateRange(y*stride,stride)
  }
  rows.needsUpdate=true
  maps.record(rows)
  const rebuilt=new DataTexture(rows.image.data,w,h)
  rebuilt.flipY=true
  compareMips('flipped rows',updated,upload(rebuilt))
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
  const bytesRead=new Uint8Array(data)
  for(const {name,mipLevel,w,h,d,bytesPerRow,size,offset} of pairs){
   for(let row=0;row<h*d;row++)for(let x=0;x<w*4;x++){
    const i=offset+row*bytesPerRow+x
    if(bytesRead[i]!==bytesRead[i+size])throw Error(name+' mip '+mipLevel+' layer '+Math.floor(row/h)+
     ' row '+row%h+' byte '+x+' expected '+bytesRead[i+size]+' got '+bytesRead[i])
   }
  }
  return {compared:checks.length+pairs.length}
 }finally{
  const error=await device.popErrorScope()
  read.destroy()
  for(const t of textures)t.dispose()
  if(own)device.destroy()
  if(error)throw Error(error.message)
 }
}
