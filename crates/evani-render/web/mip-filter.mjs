import {packedVolume} from './maps-volume.mjs'

// Colour volumes can write an entire level per dispatch. Single/dual channel
// 8- and 16-bit formats and sRGB lack core storage support.
export const storageVolume=format=>format==='rgba8unorm'||format==='rgba16float'||format.endsWith('32float')||format.endsWith('32uint')
const storageBinding=8
const oddAxis=(w,h,d)=>!!((w&(w-1))|(h&(h-1))|(d&(d-1)))

// A packed buffer saves a render pass per slice on deep R8/RG8 fields.
// Its centred taps only cover all texels for power-of-two dimensions.
function canPack(device,t){
 const {width:w,height:h,depthOrArrayLayers:d,format}=t
 if((format!=='r8unorm'&&format!=='rg8unorm')||w<4||d<4||oddAxis(w,h,d))return false
 const row=Math.ceil((w>>1)*(format==='r8unorm'?1:2)/256)*256
 const bytes=row*Math.max(1,h>>1)*(d>>1)
 return bytes<=Math.min(device.limits.maxStorageBufferBindingSize,device.limits.maxBufferSize)
}

const vertex=`
struct Corner { @builtin(position) clip:vec4f, @location(0) uv:vec2f, @location(1) @interpolate(flat) slice:u32 }
@vertex fn corner(@builtin(vertex_index) k:u32,@builtin(instance_index) slice:u32)->Corner{
 let uv=vec2f(f32((k<<1u)&2u),f32(k&2u));
 return Corner(vec4f(uv*vec2f(2,-2)+vec2f(-1,1),0,1),uv,slice);
}`

// A centred blit of 3 pixels onto 1 would keep only the middle pixel.
// Along an odd axis of 2n+1 pixels, pixel i in the result covers weights
// (n-i, n, i+1)/(2n+1). Two equally weighted linear taps cover all three.
function area(volume){
 const v=volume?'vec3':'vec2'
 const common=`
 let size=textureDimensions(source);
 let odd=(size>${v}u(1))&((size&${v}u(1))!=${v}u(0));
 if(!any(odd)){return textureSampleLevel(source,bilinear,uv,0);}
 let d=${v}f(size);
 let n=${v}f(size/2u);
 let i=${v}f(p);
 let center=i*2.+1.5;
 let a=select(uv,(center-2.*(n-i)/d)/d,odd);
 let b=select(uv,(center+2.*(i+1.)/d)/d,odd);
 let pair=textureSampleLevel(source,bilinear,a,0)+textureSampleLevel(source,bilinear,b,0);
`
 if(!volume)return common+`
 if(!all(odd)){return pair*.5;}
 return (pair+textureSampleLevel(source,bilinear,vec2f(a.x,b.y),0)
             +textureSampleLevel(source,bilinear,vec2f(b.x,a.y),0))*.25;`
 return common+`
 if(u32(odd.x)+u32(odd.y)+u32(odd.z)==1u){return pair*.5;}
 // Flip one odd axis to obtain the two remaining corners of a plane.
 let axis=vec3<bool>(odd.x,!odd.x,false);
 let plane=pair+textureSampleLevel(source,bilinear,select(a,b,axis),0)
               +textureSampleLevel(source,bilinear,select(b,a,axis),0);
 if(!all(odd)){return plane*.25;}
 return (plane+textureSampleLevel(source,bilinear,vec3f(a.x,b.y,a.z),0)
              +textureSampleLevel(source,bilinear,vec3f(b.x,a.y,b.z),0)
              +textureSampleLevel(source,bilinear,vec3f(a.x,a.y,b.z),0)
              +textureSampleLevel(source,bilinear,vec3f(b.x,b.y,a.z),0))*.125;`
}

// A float32 texture is loadable even on devices without float32-filterable.
function boxLoads(volume){
 const v=volume?'vec3':'vec2'
 return `
 let size=textureDimensions(source);
 let span=${v}f(size)/${v}f(max(size/2u,${v}u(1)));
 let lo=${v}f(p)*span;
 let hi=lo+span;
 let first=p*2u;
 let count=min(size,2u+(size&${v}u(1)));
 var sum=vec4f(0.);
 ${volume?'for(var z=0u;z<count.z;z++){':''}
 for(var y=0u;y<count.y;y++){
  for(var x=0u;x<count.x;x++){
   let c=first+${v}u(x,y${volume?',z':''});
   let w=(min(hi,${v}f(c)+1.)-max(lo,${v}f(c)))/span;
   sum+=textureLoad(source,c,0)*(w.x*w.y${volume?'*w.z':''});
  }
 }
 ${volume?'}':''}
 return sum;`
}

function shader(format,volume,compute,filtered,odd){
 const v=volume?'vec3':'vec2',integer=format.endsWith('uint'),type=integer?'vec4u':'vec4f'
 const sample=integer?`return textureLoad(source,min(p*2u+1u,textureDimensions(source)-1u),0);`:
  !filtered?boxLoads(volume):odd?area(volume):'return textureSampleLevel(source,bilinear,uv,0);'
 const source=`
@group(0) @binding(0) var source:texture_${volume?'3d':'2d'}<${integer?'u32':'f32'}>;
${filtered?'@group(0) @binding(1) var bilinear:sampler;':''}
fn reduce(p:${v}u,uv:${v}f)->${type}{
 ${sample}
}`
 if(compute)return source+`
@group(0) @binding(2) var toLevel:texture_storage_${volume?'3d':'2d'}<${format},write>;
@compute @workgroup_size(${volume?'4,4,4':'8,8,1'}) fn down(@builtin(global_invocation_id) id:vec3u){
 let p=${volume?'id':'id.xy'};
 let dims=textureDimensions(toLevel);
 if(any(p>=dims)){return;}
 textureStore(toLevel,p,reduce(p,(${v}f(p)+.5)/${v}f(dims)));
}`
 return source+vertex+`
@fragment fn down(input:Corner)->@location(0) ${type}{
 ${volume?`let z=(f32(input.slice)+.5)/f32(max(1u,textureDimensions(source).z/2u));
 return reduce(vec3u(vec2u(input.clip.xy),input.slice),vec3f(input.uv,z));`:
 'return reduce(vec2u(input.clip.xy),input.uv);'}
}`
}

function chain(maps,t){
 const {device,filters,filterSampler}=maps,{format,width,height,depthOrArrayLayers:depth,mipLevelCount:levels}=t
 const volume=t.dimension==='3d',compute=!!(t.usage&storageBinding),size=volume?4:8
 const filtered=!format.endsWith('uint')&&(!format.endsWith('32float')||device.features.has('float32-filterable'))
 const nonPowerOfTwo=oddAxis(width,height,volume?depth:1)
 const odd=filtered&&nonPowerOfTwo
 const key=format+'-'+volume+'-'+compute+'-'+odd
 let filter=filters.get(key)
 if(!filter){
  const module=device.createShaderModule({label:'Evani mip filter',code:shader(format,volume,compute,filtered,odd)})
  const pipeline=compute?device.createComputePipeline({layout:'auto',compute:{module,entryPoint:'down'}}):
   device.createRenderPipeline({layout:'auto',vertex:{module,entryPoint:'corner'},fragment:{module,entryPoint:'down',targets:[{format}]}})
  filter={pipeline,layout:pipeline.getBindGroupLayout(0)}
  filters.set(key,filter)
 }
 // A blank array can receive its first patch in any layer. Build that
 // layer's views and bind groups on demand, then reuse them on later writes.
 const layers=[]
 function layer(z){
  if(layers[z])return layers[z]
  const steps=[]
  const level=m=>t.createView({dimension:t.dimension,baseMipLevel:m,mipLevelCount:1,baseArrayLayer:z,arrayLayerCount:1})
  let prior=level(0)
  for(let i=1;i<levels;i++){
   const target=level(i)
   const entries=[{binding:0,resource:prior}]
   if(filtered)entries.push({binding:1,resource:filterSampler})
   if(compute)entries.push({binding:2,resource:target})
   const group=device.createBindGroup({layout:filter.layout,entries})
   const slices=volume?Math.max(1,depth>>i):1
   if(compute)steps.push({group,x:Math.ceil(Math.max(1,width>>i)/size),y:Math.ceil(Math.max(1,height>>i)/size),z:Math.ceil(slices/size)})
   else{
    const attachment={view:target,loadOp:'clear',storeOp:'store'}
    steps.push({group,descriptor:{colorAttachments:[attachment]},slices})
   }
   prior=target
  }
  return layers[z]=steps
 }
 // A layer's first use always builds its entire chain, even in a blank array.
 return {layer,pipeline:filter.pipeline,compute,volume,
  canPatch:z=>!volume&&!nonPowerOfTwo&&width*height>=2048&&!!layers[z]}
}

// Power-of-two reductions never straddle a 2x2 cell. Round half-open
// bounds outwards. A one-pixel axis stays covered at every level.
function project(dirty,area){
 dirty.left>>=1;dirty.right=(dirty.right+1)>>1
 dirty.top>>=1;dirty.bottom=(dirty.bottom+1)>>1
 // Loading a tile can cost more than clearing it. Keep full passes on
 // dense levels and the small tail, where little shading would be saved.
 return (dirty.right-dirty.left)*(dirty.bottom-dirty.top)*4<=area
}

export function downsample(maps,enc,r,layers,dirty){
 const t=r.texture
 if(t.mipLevelCount<=1)return
 if(t.dimension==='3d'&&canPack(maps.device,t))return packedVolume(maps,enc,t)
 const {layer,pipeline,compute,volume,canPatch}=r.chain??=chain(maps,t)
 if(compute){
  // Each dispatch is a separate WebGPU usage scope. Rebind the next pair of
  // levels without closing the pass or rebinding its pipeline.
  const steps=layer(0),pass=enc.beginComputePass()
  pass.setPipeline(pipeline)
  for(const s of steps){pass.setBindGroup(0,s.group);pass.dispatchWorkgroups(s.x,s.y,s.z)}
  pass.end()
  return
 }
 const n=volume?1:layers?.length??t.depthOrArrayLayers
 if(dirty&&(n!==1||!canPatch(layers?.[0]??0)))dirty=undefined
 let w=t.width,h=t.height
 for(let j=0;j<n;j++){
  for(const s of layer(volume?0:layers?.[j]??j)){
   if(dirty){
    w=Math.max(1,w>>1);h=Math.max(1,h>>1)
    if(w*h<1024||!project(dirty,w*h))dirty=undefined
   }
   s.descriptor.colorAttachments[0].loadOp=dirty?'load':'clear'
   for(let z=0;z<s.slices;z++){
    if(volume)s.descriptor.colorAttachments[0].depthSlice=z
    const pass=enc.beginRenderPass(s.descriptor)
    pass.setPipeline(pipeline);pass.setBindGroup(0,s.group)
    if(dirty){
     const {left,right,top,bottom}=dirty
     pass.setScissorRect(left,top,right-left,bottom-top)
     pass.draw(3)
    }else pass.draw(3,1,0,z)
    pass.end()
   }
  }
 }
}
