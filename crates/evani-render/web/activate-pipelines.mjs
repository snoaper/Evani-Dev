// Some backends defer final pipeline linking until the first draw. Exercise
// every ready pipeline on a private 1×1 surface before opening an interactive
// view. All vertex data, texture samples and parameters are zero placeholders.
// No actor callback, game buffer, active render pass or canvas is touched.
import {drawBytes} from './programs.mjs'
import {lightBytes} from './view.mjs'

function partition(records){
 const groups=new Map()
 for(const p of records){
  if(!p.pipeline||p.activated===p.pipeline||p.failure)continue
  const {fragment,multisample,depthStencil}=p.desc
  const colors=fragment.targets.map(t=>t?.format),depth=depthStencil?.format
  const count=multisample?.count??1
  const signature=colors.join(',')+'/'+(depth??'')+'/'+count
  let group=groups.get(signature)
  if(!group){
   group={colors,depth,count,list:[]}
   groups.set(signature,group)
  }
  group.list.push(p)
 }
 return groups
}

// Submits eagerly. The game can prepare the remaining chapter assets in
// parallel. A caller needing a barrier can await queue.onSubmittedWorkDone.
export function activatePipelines(r,records=r.programs.pipelines.values()){
 const groups=partition(records)
 if(!groups.size)return 0
 const {device}=r,temporary=[],materialGroups=new Map()
 const offsets=new Uint32Array(2)
 let draws=0
 try{
  const size=Math.max(drawBytes,lightBytes,4*(device.limits.maxVertexBufferArrayStride??2048))
  const buffer=device.createBuffer({label:'Evani warmup zeros',size,usage:32|64})
  temporary.push(buffer)
  const page={buffer,groups:new Map()},drawGroup=r.arena.bind(page,page)
  const encoder=device.createCommandEncoder({label:'Evani pipeline warmup'})
  for(const {colors,depth,count,list} of groups.values()){
   const view=format=>{
    const texture=device.createTexture({label:'Evani warmup '+format,size:[1,1],format,sampleCount:count,usage:16})
    temporary.push(texture)
    return texture.createView()
   }
   const descriptor={
    label:'Evani pipeline warmup',
    colorAttachments:colors.map(format=>format?{view:view(format),loadOp:'clear',storeOp:'discard'}:null),
   }
   if(depth)descriptor.depthStencilAttachment={view:view(depth),depthClearValue:1,depthLoadOp:'clear',depthStoreOp:'discard'}
   const pass=encoder.beginRenderPass(descriptor)
   for(const p of list){
    let maps=materialGroups.get(p.layout)
    if(!maps){
     maps=r.programs.emptyMapGroup(p)
     materialGroups.set(p.layout,maps)
    }
    pass.setPipeline(p.pipeline)
    pass.setBindGroup(0,drawGroup,offsets)
    pass.setBindGroup(1,maps)
    const inputs=p.desc.vertex.buffers
    for(let i=0;i<inputs.length;i++)if(inputs[i])pass.setVertexBuffer(i,buffer)
    pass.draw(3)
    draws++
   }
   pass.end()
  }
  device.queue.submit([encoder.finish()])
  for(const group of groups.values())for(const p of group.list)p.activated=p.pipeline
  return draws
 }finally{
  // Destruction is deferred by WebGPU until all submitted references retire.
  for(const resource of temporary)resource.destroy()
 }
}
