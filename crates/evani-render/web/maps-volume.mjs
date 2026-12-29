// R8 and RG8 are filterable on all WebGPU adapters, but storage writes to
// these formats are optional. A compact, padded buffer lets each invocation
// pack one 32-bit word and copy it straight into the next level. The
// original one/two-channel volume stays compact for every material read.
const storage=128,copySource=4
export function packedVolume(maps,enc,texture){
 const device=maps.device,t=texture,bpp=t.format==='r8unorm'?1:2
 const name='volume-'+t.format
 let pipeline=maps.filters.get(name)
 if(!pipeline){
  const module=device.createShaderModule({label:'Evani '+name,code:`
@group(0) @binding(0) var source:texture_3d<f32>;
@group(0) @binding(1) var bilinear:sampler;
@group(0) @binding(2) var<storage,read_write> dest:array<u32>;
@compute @workgroup_size(4,4,4) fn down(@builtin(global_invocation_id) p:vec3u){
 let dims=max(textureDimensions(source)/2u,vec3u(1));
 let texels=${4/bpp}u;
 let words=(dims.x+texels-1u)/texels;
 if(p.x>=words||p.y>=dims.y||p.z>=dims.z){return;}
 var value:vec4f;
 for(var i=0u;i<texels;i++){
   let uv=(vec3f(vec3u(p.x*texels+i,p.yz))+.5)/vec3f(dims);
   let v=textureSampleLevel(source,bilinear,uv,0);
   ${bpp===1?'value[i]=v.r;':'value[i*2u]=v.r;value[i*2u+1u]=v.g;'}
 }
 let rowWords=((words+63u)/64u)*64u;
 dest[p.x+rowWords*(p.y+p.z*dims.y)]=pack4x8unorm(value);
}`})
  pipeline=device.createComputePipeline({label:'Evani '+name,layout:'auto',compute:{module,entryPoint:'down'}})
  maps.filters.set(name,pipeline)
 }
 let scratch
 for(let level=1;level<t.mipLevelCount;level++){
  const w=Math.max(1,t.width>>level),h=Math.max(1,t.height>>level),d=Math.max(1,t.depthOrArrayLayers>>level)
  const stride=Math.ceil(w*bpp/256)*256
  scratch??=device.createBuffer({label:'Evani packed mip scratch',size:stride*h*d,usage:storage|copySource})
  const view=t.createView({dimension:'3d',baseMipLevel:level-1,mipLevelCount:1})
  const group=device.createBindGroup({layout:pipeline.getBindGroupLayout(0),entries:[
   {binding:0,resource:view},{binding:1,resource:maps.filterSampler},{binding:2,resource:{buffer:scratch}}]})
  const pass=enc.beginComputePass({label:'Evani '+name})
  pass.setPipeline(pipeline);pass.setBindGroup(0,group)
  pass.dispatchWorkgroups(Math.ceil(w*bpp/16),Math.ceil(h/4),Math.ceil(d/4));pass.end()
  enc.copyBufferToTexture({buffer:scratch,bytesPerRow:stride,rowsPerImage:h},{texture:t,mipLevel:level},[w,h,d])
 }
 if(scratch)maps.retire(scratch)
}
