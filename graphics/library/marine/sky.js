import source from './sky.wgsl';
import {film,cloudsFor} from './sky-state.js';
const VOLUME=128,CLEAR=[256,96],ECHO=[32,32],DOME=[1024,256],VIEW=[1720,720];
const deg=180/Math.PI;

// Clear air, clouds and the light they give. .texture is the dome that is
// mirrored in the sea, .picture what the eye sees of the sky. The light is
// written into the frame, four vectors from the given offset on.
export function makeSky(device,seaNoise,frame,offset){
  const FL=GPUTextureUsage,sampled=FL.STORAGE_BINDING|FL.TEXTURE_BINDING;
  const sheet=(label,size,mipLevelCount=1)=>device.createTexture({label,size,format:'rgba16float',mipLevelCount,usage:sampled});
  const params=new Float32Array(76);
  const uniform=device.createBuffer({label:'Sky state',size:params.byteLength,usage:GPUBufferUsage.UNIFORM|GPUBufferUsage.COPY_DST});
  const light=device.createBuffer({label:'Light of the sky',size:80,usage:GPUBufferUsage.STORAGE|GPUBufferUsage.COPY_SRC});
  const wrap=device.createSampler({addressModeU:'repeat',addressModeV:'repeat',addressModeW:'repeat',magFilter:'linear',minFilter:'linear',mipmapFilter:'linear'});
  const edge=device.createSampler({addressModeU:'repeat',addressModeV:'clamp-to-edge',magFilter:'linear',minFilter:'linear',mipmapFilter:'linear'});
  const module=device.createShaderModule({label:'Sky',code:source});
  const pipes={},pipe=entryPoint=>pipes[entryPoint]??=device.createComputePipeline({label:'Sky '+entryPoint,layout:'auto',compute:{module,entryPoint}});
  const bind=(entryPoint,items)=>device.createBindGroup({layout:pipe(entryPoint).getBindGroupLayout(0),entries:items.map(([binding,resource])=>({binding,resource}))});

  // The noise that clouds are cut from is made once.
  const levels=6;
  const noise=device.createTexture({label:'Cloud noise',dimension:'3d',size:[VOLUME,VOLUME,VOLUME],format:'rgba8unorm',mipLevelCount:levels,usage:sampled});
  const level=n=>noise.createView({baseMipLevel:n,mipLevelCount:1});
  {
    const encoder=device.createCommandEncoder({label:'Cloud noise'}),pass=encoder.beginComputePass();
    for(let n=0;n<levels;n++){
      const name=n?'halve':'bake',groups=(VOLUME>>n)/4;
      pass.setPipeline(pipe(name));
      pass.setBindGroup(0,bind(name,n?[[2,wrap],[10,level(n)],[11,level(n-1)]]:[[10,level(0)]]));
      pass.dispatchWorkgroups(groups,groups,groups);
    }
    pass.end();device.queue.submit([encoder.finish()]);
  }
  const volume=noise.createView();
  const echoes=sheet('Light scattered on',ECHO).createView(),none=sheet('No echo yet',[1,1]).createView();
  const clear=sheet('Clear air',CLEAR).createView();
  const domeLevels=8,domeMap=sheet('Dome of the sky',DOME,domeLevels),texture=domeMap.createView();
  const domeLevel=Array.from({length:domeLevels},(_,n)=>domeMap.createView({baseMipLevel:n,mipLevelCount:1}));
  const fresh=sheet('Clouds of this frame',VIEW.map(n=>n/2)).createView();
  const views=['Clouds in view A','Clouds in view B'].map(label=>sheet(label,VIEW).createView());
  const state=[0,{buffer:uniform}],cloud=[state,[1,volume],[2,wrap],[3,edge],[5,clear],[6,seaNoise],[7,{buffer:light}]];
  const groups={
    scatterMore:bind('scatterMore',[state,[3,edge],[4,none],[9,echoes]]),
    clearAir:bind('clearAir',[state,[3,edge],[4,echoes],[9,clear]]),
    weigh:bind('weigh',[state,[3,edge],[5,clear],[7,{buffer:light}]]),
    domeSky:bind('domeSky',[...cloud,[9,domeLevel[0]]]),
    halve:domeLevel.slice(1).map((out,n)=>bind('halveSky',[[3,edge],[8,domeLevel[n]],[9,out]])),
    gather:bind('gather',[state,[3,edge],[7,{buffer:light}],[8,texture]]),
    viewSky:bind('viewSky',[...cloud,[9,fresh]]),
    settle:views.map((out,n)=>bind('settle',[state,[3,edge],[9,out],[12,fresh],[13,views[1-n]]]))
  };
  pipe('halveSky');
  const clouds={};
  let slot=0,current=0,lost=true,clearKey='',echoKey='',air=0;
  const near=(a,b,step)=>Math.round(a/step)+','+b;

  // view is the frame as the shaders have it: eye, axes and field of view.
  function step(encoder,w,view,reset){
    const {sun,moon,dusk,lit}=w.astronomy,height=Math.asin(clampUnit(sun[2]))*deg;
    cloudsFor(w,clouds);
    const cloudy=Math.max(0,Math.min(1,(w.cover-.55)/.4)),strength=film(height)*(1+.45*cloudy);
    // The Moon takes over as the Sun's glow fades.
    const moonlight=moon[2]>-.01?Math.min(1,Math.max(0,(dusk-.35)/.5))*(.12+.88*lit**1.2)*1.05:0;
    const byDay=w.sun.x===sun[0]&&w.sun.y===sun[1]||sun[2]>.004;
    params.set(sun,0);params[3]=strength;
    params.set(moon,4);params[7]=moonlight;
    params[8]=w.sun.x;params[9]=w.sun.y;params[10]=w.sun.z;params[11]=byDay?(sun[2]>-.012?strength:0):moonlight;
    air+=(w.mist-air)*(reset?1:.02);
    params[12]=w.time;params[13]=.045+.27*air;params[14]=1.2-.65*Math.min(1,Math.max(0,(air-.35)/.7));params[15]=.05*dusk;
    params[16]=w.drift.x*.00115;params[17]=w.drift.y*.00115;
    const jet=(w.jet??1.2);
    params[18]=Math.cos(jet)*w.time*.027;params[19]=Math.sin(jet)*w.time*.027;
    params[20]=clouds.cover;params[21]=clouds.base;params[22]=clouds.depth;params[23]=clouds.heap;
    params[24]=clouds.ice;params[25]=clouds.fleece;params[26]=clouds.water;params[27]=w.rain;
    params[28]=view[0]*.001;params[29]=view[1]*.001;params[30]=Math.max(.001,view[2]*.001);
    const all=reset||lost;
    params[31]=all?-1:slot;
    if(!all)params.copyWithin(44,32,44);
    params[32]=view[16];params[33]=view[17];params[34]=view[18];params[35]=view[19];
    params[36]=view[20];params[37]=view[21];params[38]=view[22];params[39]=view[23];
    params[40]=view[24];params[41]=view[25];params[42]=view[26];
    if(all)params.copyWithin(44,32,44);
    params[56]=w.bolt.x;params[57]=w.bolt.y;params[58]=w.flash;params[59]=jet;
    for(let i=0;i<4;i++){
      const c=w.squalls?.[i];
      params[60+4*i]=c?c.x*.001:0;params[61+4*i]=c?c.y*.001:0;params[62+4*i]=c?c.radius*.001:1;params[63+4*i]=c?c.strength:0;
    }
    device.queue.writeBuffer(uniform,0,params);
    const pass=encoder.beginComputePass({label:'Air, clouds and light'});
    const run=(name,group,x,y=1)=>{pass.setPipeline(pipes[name]);pass.setBindGroup(0,group);pass.dispatchWorkgroups(x,y)};
    const haze=near(params[13],near(params[14],'',.02),.004);
    if(haze!==echoKey||reset){echoKey=haze;clearKey='';run('scatterMore',groups.scatterMore,ECHO[0]/8,ECHO[1]/8)}
    const key=[0,1,2,4,5,6].map(i=>Math.round(params[i]*1400)).join()+near(Math.log(strength),near(moonlight,'',.01),.01);
    if(key!==clearKey||reset){clearKey=key;run('clearAir',groups.clearAir,CLEAR[0]/8,CLEAR[1]/8);if(all)run('weigh',groups.weigh,1);}
    const part=all?8:32;
    run('domeSky',groups.domeSky,DOME[0]/part,DOME[1]/part);
    for(let n=1;n<domeLevels;n++)run('halveSky',groups.halve[n-1],Math.ceil((DOME[0]>>n)/8),Math.ceil((DOME[1]>>n)/8));
    run('gather',groups.gather,1);
    // Nothing to do below the surface or while the eye looks at the sea.
    const top=view[18]+view[26]*view[19];
    if(view[2]>-1&&top>-.02){
      run('viewSky',groups.viewSky,Math.ceil(VIEW[0]/16),Math.ceil(VIEW[1]/16));
      current=1-current;
      run('settle',groups.settle[current],VIEW[0]/8,VIEW[1]/8);
      lost=false;
    }else lost=true;
    pass.end();
    encoder.copyBufferToBuffer(light,0,frame,offset,64);
    slot=slot+1&15;
  }
  return {step,texture,clear,light,get picture(){return views[current]},views};
}
const clampUnit=x=>Math.max(-1,Math.min(1,x));
