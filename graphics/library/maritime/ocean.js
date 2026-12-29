import source from './ocean.wgsl';
import common from './common.wgsl';
import {seaState,TILE_BANDS} from './sea-state.js';
// Both programs have to agree on the size and the turn of the tiles.
const tiles=/fn seaTile[^]*?\n}\n/.exec(common)[0];
const N=256,LAYERS=TILE_BANDS.length,LEVELS=9;

// Displacement holds north, east and up in metres with the speed of the rise,
// surface the slopes north and east, the strain and the foam. Read .surface
// after step(): it swaps between two textures.
export function makeOcean(device,seed=306){
  const input=new Float32Array(24);
  const uniforms=device.createBuffer({label:'Sea state',size:input.byteLength,usage:GPUBufferUsage.UNIFORM|GPUBufferUsage.COPY_DST});
  const scratch=device.createBuffer({label:'Wave coefficients',size:N*N*LAYERS*16,usage:GPUBufferUsage.STORAGE});
  const sheet=(label,mipLevelCount)=>device.createTexture({label,size:[N,N,LAYERS],format:'rgba16float',mipLevelCount,
    usage:GPUTextureUsage.STORAGE_BINDING|GPUTextureUsage.TEXTURE_BINDING|GPUTextureUsage.COPY_SRC});
  const shift=sheet('Sea displacement',1),displacement=shift.createView({dimension:'2d-array'});
  const maps=['Sea surface A','Sea surface B'].map(label=>sheet(label,LEVELS));
  const views=maps.map(t=>t.createView({dimension:'2d-array'}));
  const slices=maps.map(t=>Array.from({length:LEVELS},(_,baseMipLevel)=>t.createView({dimension:'2d-array',baseMipLevel,mipLevelCount:1})));
  const module=device.createShaderModule({label:'Wind sea and swell',code:tiles+source});
  const pipe=entryPoint=>device.createComputePipeline({label:'Sea '+entryPoint,layout:'auto',compute:{module,entryPoint}});
  const bind=(p,items)=>device.createBindGroup({layout:p.getBindGroupLayout(0),entries:items.map(([binding,resource])=>({binding,resource}))});
  const rows=pipe('rows'),columns=pipe('columns'),surface=pipe('surface'),mip=pipe('mip');
  const rowGroup=bind(rows,[[0,{buffer:uniforms}],[1,{buffer:scratch}]]);
  const columnGroup=bind(columns,[[1,{buffer:scratch}],[2,displacement]]);
  const surfaceGroups=slices.map((s,i)=>bind(surface,[[0,{buffer:uniforms}],[3,displacement],[4,slices[1-i][0]],[5,s[0]]]));
  const mipGroups=slices.map(s=>s.slice(1).map((out,i)=>bind(mip,[[6,s[i]],[7,out]])));
  new Uint32Array(input.buffer)[3]=seed;
  const state={};
  let current=0,last=-Infinity;
  return {displacement,get surface(){return views[current]},get texture(){return maps[current]},state,
    step(encoder,w,dt,reset=false){
      const jump=reset||w.time<last||w.time-last>4;
      seaState(w,state);
      input[0]=w.time;input[1]=w.time===last?0:Math.min(.25,Math.max(0,dt));input[2]=+jump;
      input[4]=w.windX;input[5]=w.windY;input[6]=w.wind;input[7]=.018*w.wind;
      input[8]=state.density;input[9]=state.peak;input[10]=state.sharp;input[11]=state.chop;
      input[12]=w.swellX;input[13]=w.swellY;input[14]=w.swell*w.swell/16;input[15]=2*Math.PI/Math.max(4,w.swellPeriod);
      for(let i=0;i<LAYERS;i++){input[16+i]=state.breaking[i];input[20+i]=state.strain[i]}
      device.queue.writeBuffer(uniforms,0,input);
      last=w.time;current=1-current;
      const pass=encoder.beginComputePass({label:'Waves and whitecaps'});
      pass.setPipeline(rows);pass.setBindGroup(0,rowGroup);pass.dispatchWorkgroups(N,LAYERS);
      pass.setPipeline(columns);pass.setBindGroup(0,columnGroup);pass.dispatchWorkgroups(N,LAYERS);
      pass.setPipeline(surface);pass.setBindGroup(0,surfaceGroups[current]);pass.dispatchWorkgroups(N/8,N/8,LAYERS);
      pass.setPipeline(mip);
      for(let i=0;i<LEVELS-1;i++){
        const n=Math.ceil((N>>i+1)/8);
        pass.setBindGroup(0,mipGroups[current][i]);pass.dispatchWorkgroups(n,n,LAYERS);
      }
      pass.end();
    }};
}
