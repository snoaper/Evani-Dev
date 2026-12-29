// The sea lifts and rolls a hull on the GPU. A copy of the player's solved
// heave, pitch and roll comes back a few frames later for a camera that
// stands aboard. Nothing waits for it and the simulation never reads it.
export function makePoseReader(device,fleet){
  const slots=[0,1,2,3].map(n=>({busy:false,time:0,buffer:device.createBuffer({
    label:'Own ship pose '+n,size:32,usage:GPUBufferUsage.MAP_READ|GPUBufferUsage.COPY_DST})}));
  const pose={wanted:false,valid:false,time:0,z:0,pitch:0,roll:0,dz:0,dpitch:0,droll:0};
  const now={z:0,pitch:0,roll:0};
  let pending=null,watch=0;
  function arrive(q,run){
    if(run===watch){
      const v=new Float32Array(q.buffer.getMappedRange());
      const gap=q.time-pose.time,z=v[2],pitch=Math.atan(v[6]),roll=v[7];
      if(pose.valid&&gap>.001&&gap<.3){
        pose.dz=(z-pose.z)/gap;pose.dpitch=(pitch-pose.pitch)/gap;pose.droll=(roll-pose.roll)/gap;
      }else if(gap)pose.dz=pose.dpitch=pose.droll=0;
      if(gap||!pose.valid){pose.z=z;pose.pitch=pitch;pose.roll=roll;pose.time=q.time}
      pose.valid=true;
    }
    q.buffer.unmap();q.busy=false;
  }
  return {
    pose,
    reset(){watch++;pose.valid=false},
    copy(encoder,s){
      pending=null;
      if(!pose.wanted)return;
      for(const q of slots)if(!q.busy){
        encoder.copyBufferToBuffer(fleet,0,q.buffer,0,32);
        q.time=s.elapsed;q.busy=true;pending=q;return;
      }
    },
    read(){
      const q=pending,run=watch;
      pending=null;
      if(q)q.buffer.mapAsync(GPUMapMode.READ).then(()=>arrive(q,run),()=>{q.busy=false});
    },
    // The copy is a few frames old, so carry its motion on to this one.
    at(time){
      if(!pose.valid)return null;
      const t=Math.max(0,Math.min(.12,time-pose.time));
      now.z=pose.z+pose.dz*t;now.pitch=pose.pitch+pose.dpitch*t;now.roll=pose.roll+pose.droll*t;
      return now;
    }
  };
}
