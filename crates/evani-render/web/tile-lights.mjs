import {lightBytes} from './view.mjs'

// A work item classifies a 16 by 16 pixel tile. Each bit stands for one
// point or spot light. Cull by a conservative view-space sphere against
// the four side planes. Per-pixel distance, cone and BRDF stay unchanged.
export const tileShader=`
struct Lights {
 _transform:array<vec4f,14>,
 counts:vec4f,
 _hemi:array<vec4f,11>,
 lamps:array<vec4f,256>,
 clip:vec4f,
 size:vec4f,
}
@group(0) @binding(0) var<uniform> src:Lights;
@group(0) @binding(1) var<storage,read_write> tiles:array<vec2u>;

// Factor the 3D light list into an XY mask and 256 logarithmic depth
// masks. A fragment intersects the two bit sets before fetching any
// full light records. The end slices are open towards the eye and infinity.
fn depthMask(i:u32,count:u32)->vec2u{
 let near=exp2((f32(i)-64.)*.0625);
 let far=exp2((f32(i)-63.)*.0625);
 var mask=vec2u(0);
 for(var j=0u;j<count;j++){
  let sphere=src.lamps[4u*j];
  if(sphere.w>0.){
   let r=sphere.w+.005+abs(sphere.z)*.00001;
   if(i>0u&& -sphere.z+r<near){continue;}
   if(i<255u&& -sphere.z-r>far){continue;}
  }
  mask[j>>5u]|=1u<<(j&31u);
 }
 return mask;
}
@compute @workgroup_size(8,8,1)
fn lights(@builtin(global_invocation_id) id:vec3u){
 let count=u32(src.counts.x+src.counts.y);
 if(src.size.w>1.&&all(id.xy<vec2u(16))){
  let i=id.x+id.y*16u;
  tiles[u32(src.size.w)-1u+i]=depthMask(i,count);
 }
 let pixel=id.xy*16u;
 if(any(pixel>=vec2u(src.size.xy))){return;}
 let scale=2./src.size.xy;
 let low=(vec2f(pixel)-1.)*scale-1.+src.clip.zw;
 let high=(vec2f(pixel)+17.)*scale-1.+src.clip.zw;
 let focal=src.clip.xy;
 let marginLo=sqrt(low*low+focal*focal);
 let marginHi=sqrt(high*high+focal*focal);
 var bits=vec2u(0);
 for(var j=0u;j<count;j++){
  let sphere=src.lamps[4u*j];
  let p=sphere.xy*focal;
  let r=sphere.w+.005;
  if(sphere.w>0.){
   if(sphere.z>r){continue;}
   if(any(p+low*sphere.z < -r*marginLo)||any(p+high*sphere.z>r*marginHi)){continue;}
  }
  bits[j>>5u]|=1u<<(j&31u);
 }
 tiles[id.y*u32(src.size.z)+id.x]=bits;
}
`

// A single scratch buffer can serve all sequential scene passes. Its
// usage alternates between compute-write and fragment-read in the same
// command encoder, with no CPU synchronization.
export class LightTiles{
 groups=new WeakMap()
 constructor(device,readable=false){
  this.device=device
  const side=Math.ceil(device.limits.maxTextureDimension2D/16)
  this.buffer=device.createBuffer({label:'Forward light masks',size:(side*side+256)*8,usage:128|(readable?4:0)})
  const module=device.createShaderModule({label:'Evani tiled lights',code:tileShader})
  this.layout=device.createBindGroupLayout({entries:[
   {binding:0,visibility:4,buffer:{type:'uniform',hasDynamicOffset:true,minBindingSize:lightBytes}},
   {binding:1,visibility:4,buffer:{type:'storage'}}
  ]})
  this.pipeline=device.createComputePipeline({layout:device.createPipelineLayout({bindGroupLayouts:[this.layout]}),compute:{module,entryPoint:'lights'}})
 }
 encode(encoder,v){
  const page=v.lightPage
  let group=this.groups.get(page)
  if(!group){
   group=this.device.createBindGroup({layout:this.layout,entries:[
    {binding:0,resource:{buffer:page.buffer,size:lightBytes}},
    {binding:1,resource:{buffer:this.buffer}}
   ]})
   this.groups.set(page,group)
  }
  const pass=encoder.beginComputePass({label:'Screen light lists'})
  pass.setPipeline(this.pipeline)
  pass.setBindGroup(0,group,[v.lightOffset])
  pass.dispatchWorkgroups(Math.max(2,Math.ceil(v.width/128)),Math.max(2,Math.ceil(v.height/128)))
  pass.end()
 }
 dispose(){this.buffer.destroy()}
}
