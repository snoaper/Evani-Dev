import {Texture,HalfFloatType,RGFormat} from './surfaces.mjs'

// Each 256-byte output row group covers 64 RG16 texels. Double the
// stride and offset for the RGBA16 input. This keeps both copies aligned
// and lets one compute dispatch process every mip, including narrow tails.
function layout(texture){
 const levels=[]
 let bytes=0
 for(let mipLevel=0;mipLevel<texture.mipLevelCount;mipLevel++){
  const w=Math.max(1,texture.width>>mipLevel),h=Math.max(1,texture.height>>mipLevel)
  const row=256*Math.ceil(w/64)
  levels.push({mipLevel,size:[w,h],offset:bytes,row})
  bytes+=row*h
 }
 return {levels,bytes}
}

function pipeline(maps,pair){
 const key='channels-'+pair
 if(!maps.filters.has(key)){
  // Keep the original f16 bit patterns, including signed zero and tiny
  // values. No conversion through floating point or re-filtering of mips.
  const module=maps.device.createShaderModule({label:key,code:`
@group(0) @binding(0) var<storage,read> rgba:array<vec2u>;
@group(0) @binding(1) var<storage,read_write> rg:array<u32>;
@compute @workgroup_size(64)
fn pack(@builtin(global_invocation_id) p:vec3u,@builtin(num_workgroups) n:vec3u){
 let i=p.x+p.y*n.x*64u;
 if(i>=arrayLength(&rg)){return;}
 let words=rgba[i];
 let lanes=vec4u(words.x,words.x>>16u,words.y,words.y>>16u).${pair};
 rg[i]=(lanes.x&65535u)|(lanes.y<<16u);
}`})
  maps.filters.set(key,maps.device.createComputePipeline({label:key,layout:'auto',compute:{module,entryPoint:'pack'}}))
 }
 return maps.filters.get(key)
}

// Snapshot any two channels of a baked RGBA16F image on the owning
// surface's command stream. The caller owns the returned texture. Dispose
// it when finished, or make a new snapshot when the source is rebaked.
export function packChannels(surface,source,pair){
 if(typeof pair!=='string'||pair.length!==2||!/^[rgba]{2}$/.test(pair))
  throw TypeError('Expected two channel names, e.g. rb')
 if(surface.current?.pass)throw Error('Pack channels between render passes')
 const {maps}=surface,device=maps.device,record=maps.record(source),src=record.texture
 if(record.dimension!=='2d'||src.format!=='rgba16float'||src.sampleCount!==1||
    src.depthOrArrayLayers!==1||!(src.usage&GPUTextureUsage.COPY_SRC))
  throw TypeError('Channel packing requires a copyable, single-sample RGBA16F 2D image')
 const {levels,bytes}=layout(src)
 if(2*bytes>Math.min(device.limits.maxStorageBufferBindingSize,device.limits.maxBufferSize))
  throw RangeError('Channel packing exceeds the device storage buffer limit')
 const program=pipeline(maps,pair),label=(source.name||'Evani channels')+' .'+pair
 const packed=new Texture({width:src.width,height:src.height})
 for(const field of ['wrapS','wrapT','magFilter','minFilter','anisotropy','colorSpace'])packed[field]=source[field]
 Object.assign(packed,{name:label,format:RGFormat,type:HalfFloatType,flipY:false,generateMipmaps:false})
 const dst=device.createTexture({label,format:'rg16float',size:[src.width,src.height],mipLevelCount:levels.length,
  usage:GPUTextureUsage.TEXTURE_BINDING|GPUTextureUsage.COPY_DST|GPUTextureUsage.COPY_SRC})
 const input=device.createBuffer({label:label+' source',size:2*bytes,usage:GPUBufferUsage.COPY_DST|GPUBufferUsage.STORAGE})
 const output=device.createBuffer({label:label+' pairs',size:bytes,usage:GPUBufferUsage.COPY_SRC|GPUBufferUsage.STORAGE})
 const group=device.createBindGroup({layout:program.getBindGroupLayout(0),entries:[
  {binding:0,resource:{buffer:input}},{binding:1,resource:{buffer:output}}]})
 const enc=surface.commands()
 for(const {mipLevel,size,offset,row} of levels)
  enc.copyTextureToBuffer({texture:src,mipLevel},{buffer:input,offset:2*offset,bytesPerRow:2*row},size)
 const pass=enc.beginComputePass({label}),x=levels[0].row/256
 pass.setPipeline(program);pass.setBindGroup(0,group)
 pass.dispatchWorkgroups(x,Math.ceil(bytes/(256*x)));pass.end()
 for(const {mipLevel,size,offset,row} of levels)
  enc.copyBufferToTexture({buffer:output,offset,bytesPerRow:row},{texture:dst,mipLevel},size)
 maps.retire(input);maps.retire(output)
 packed.externalGPU=maps.wrap(dst,packed)
 packed.externalGPU.sampler=record.sampler
 maps.observe(packed,()=>{packed.externalGPU=null;maps.retire(dst)})
 return packed
}
