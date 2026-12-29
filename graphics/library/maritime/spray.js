import source from './spray.wgsl';

// The player's own sheet has the finest mesh; the ships around her get the
// same sheet with fewer arcs.
const FINE=[88,10],COARSE=[30,6];
export async function makeSpray(device,module,base,buf,resources){
 const {frame,repeat,fft,motion,profile,keel,fleet,shipWaves,rates,lines,seaNoise,sky,env,wake}=resources;
 const program=await module('Bow sheets, wind-blown spray and green water',base+'\n'+source);
 const capacity=512*40;
 const film=buf(512*48,GPUBufferUsage.STORAGE|GPUBufferUsage.COPY_SRC,'Water at the rails');
 const spray=buf(capacity*48,GPUBufferUsage.STORAGE,'Spray parcels');
 const objects={0:frame,6:motion,7:profile,8:keel,9:fleet,18:film,19:spray,20:shipWaves.transit,21:spray,22:film,23:wake.plot,24:rates,28:lines.buffer};
 const fields=new Map();
 // Groups follow the buffers that swap places every frame.
 function bind(pipeline,bindings){
    let byWave=fields.get(pipeline);
    if(!byWave)fields.set(pipeline,byWave=new Map());
    let byWake=byWave.get(shipWaves.view);
    if(!byWake)byWave.set(shipWaves.view,byWake=[]);
    return byWake[wake.index]??=device.createBindGroup({layout:pipeline.getBindGroupLayout(0),entries:bindings.map(binding=>({
       binding,resource:{1:repeat,2:fft.displacement,4:sky.texture,5:env,14:wake.view,17:shipWaves.view,27:seaNoise}[binding]||{buffer:objects[binding]}
    }))});
 }
 const stages=[
    ['sampleRail',[0,1,2,6,7,8,9,17,18,20],8],
    ['flyDrops',[0,1,2,9,14,17,18,19,20,23,24,27,28],capacity/128]
 ].map(([entryPoint,bindings,count])=>({
    pipeline:device.createComputePipeline({label:entryPoint,layout:'auto',compute:{module:program,entryPoint}}),
    bindings,count
 }));
 const pipeline=(name,constants={})=>device.createRenderPipeline({label:'Bow water · '+name,layout:'auto',
    vertex:{module:program,entryPoint:name+'VS',constants},
    fragment:{module:program,entryPoint:name+'PS',targets:[{format:'rgba16float',blend:{
       color:{srcFactor:'one',dstFactor:'one-minus-src-alpha',operation:'add'},
       alpha:{srcFactor:'zero',dstFactor:'one',operation:'add'}
    }}]},
    primitive:{topology:'triangle-list',cullMode:'none'},
    depthStencil:{format:'depth32float',depthWriteEnabled:false,depthCompare:'greater'}
 });
 const paint=pipeline('spray'),sheets=[FINE,COARSE].map(([ALONG,ACROSS])=>pipeline('sheet',{ALONG,ACROSS}));
 const add={operation:'add',srcFactor:'one',dstFactor:'one'};
 const deposits=device.createRenderPipeline({label:'Air entrainment',layout:'auto',
    vertex:{module:program,entryPoint:'splashVS'},
    fragment:{module:program,entryPoint:'splashPS',targets:[{format:'rgba16float',blend:{color:add,alpha:add}}]},
    primitive:{topology:'triangle-list',cullMode:'none'}
 });
 const foamSource=device.createBindGroup({layout:deposits.getBindGroupLayout(0),entries:[[0,frame],[21,spray]].map(([binding,buffer])=>({binding,resource:{buffer}}))});
 function step(encoder){
    const pass=encoder.beginComputePass({label:'Waterline sample and ballistic spray'});
    for(const {pipeline,bindings,count} of stages){
       pass.setPipeline(pipeline);pass.setBindGroup(0,bind(pipeline,bindings));pass.dispatchWorkgroups(count);
    }
    pass.end();
    const landing=encoder.beginRenderPass({label:'Returning splash',colorAttachments:[
       {view:shipWaves.view,loadOp:'load',storeOp:'store'}
    ]});
    landing.setPipeline(deposits);landing.setBindGroup(0,foamSource);landing.draw(6,capacity);
    landing.end();
 }
 const sheetFields=[0,1,2,4,5,9,14,17,22,23,24,27,28];
 function draw(pass){
    const near=wake.near;
    if(near){
       pass.setPipeline(sheets[0]);pass.setBindGroup(0,bind(sheets[0],sheetFields));pass.draw(FINE[0]*FINE[1]*12,1);
       if(near>1){pass.setPipeline(sheets[1]);pass.setBindGroup(0,bind(sheets[1],sheetFields));pass.draw(COARSE[0]*COARSE[1]*12,near-1,0,1);}
    }
    pass.setPipeline(paint);pass.setBindGroup(0,bind(paint,[0,1,4,5,21,27]));pass.draw(6,capacity);
 }
 return {step,draw,film};
}
