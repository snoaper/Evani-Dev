// An opt-in meter for frames actually submitted by the application. Sample
// the interval between the first render pass and the first screen pass on
// the same GPU clock. Never wait for the queue on the animation thread.
export class FrameMeter {
  constructor() {
    this.intervals=[]
    this.generation=0
    this.reset()
  }

  reset() {
    this.generation++
    this.first=this.last=this.nextQuery=null
    this.observer=null
    this.invalid=0
    this.intervals.length=this.cpu=this.gpu=this.samples=0
    this.latest=null
    this.active=false
  }

  // Call before encoding the frame. Keep at most one pair in flight.
  // For a readout, sample up to ten frames a second. A pacing decision
  // can request a short burst of samples without maintaining a readout.
  begin(device,now,observer=null) {
    this.active=false
    if(!device?.features?.has('timestamp-query')||this.pending||this.invalid>=2||
       (!observer&&this.nextQuery!==null&&now<this.nextQuery))return
    if(!this.pair){
      const label='Evani frame timing'
      this.pair=device.createQuerySet({label,type:'timestamp',count:2})
      this.result=device.createBuffer({label,size:16,usage:GPUBufferUsage.QUERY_RESOLVE|GPUBufferUsage.COPY_SRC})
      this.read=device.createBuffer({label,size:16,usage:GPUBufferUsage.MAP_READ|GPUBufferUsage.COPY_DST})
    }
    this.nextQuery=now+100
    this.armedAt=now
    this.observer=observer
    this.record=!observer
    this.active=true
    this.started=this.ended=false
  }

  // A true result means that the GPU clock is handling this measurement.
  // While a mapping is outstanding the caller should keep drawing. Fall
  // back to the caller's clock on unsupported, stalled or invalid timers.
  sample(device,now,observer) {
    if(this.pending)return now-this.armedAt<250
    if(this.active){
      if(this.started)return false
      this.observer=observer
    }else this.begin(device,now,observer)
    return this.active
  }

  pass(desc,screen) {
    if(!this.active||this.ended||desc.timestampWrites)return
    if(this.started&&!screen)return
    const timestamps=desc.timestampWrites={querySet:this.pair}
    if(!this.started)timestamps.beginningOfPassWriteIndex=0
    if(screen)timestamps.endOfPassWriteIndex=1
    this.started=true
    this.ended=!!screen
  }

  resolve(encoder) {
    if(!this.active||!this.ended)return false
    this.active=false
    encoder.resolveQuerySet(this.pair,0,2,this.result,0)
    encoder.copyBufferToBuffer(this.result,0,this.read,0,16)
    return true
  }

  // Start mapping only once the command buffer has been submitted. An old
  // device or background tab may retire a pending sample at any point.
  async submitted() {
    const read=this.read,generation=this.generation
    const observer=this.observer,record=this.record
    this.observer=null
    this.pending=true
    let ms=0
    try {
      await read.mapAsync(GPUMapMode.READ)
      if(this.generation!==generation)return
      const times=new BigUint64Array(read.getMappedRange())
      const ns=times[1]-times[0]
      if(times[0]&&ns>0n)ms=Number(ns)*1e-6
    } catch {
      // Timestamp readback is optional, including during device loss.
    } finally {
      if(read===this.read){
        if(read.mapState==='mapped')read.unmap()
        this.pending=false
      }
    }
    if(this.generation!==generation)return
    if(!ms){this.invalid++;return}
    this.invalid=0
    if(record){this.gpu+=ms;this.samples++}
    observer?.(ms)
  }

  end(now,cpuMs) {
    this.active=false
    if(!Number.isFinite(now)||!Number.isFinite(cpuMs)||cpuMs<0)return null
    if(this.last===null||now<this.last) {
      if(this.last!==null)this.reset()
      this.first=this.last=now
      return null
    }
    if(this.last===now)return null
    this.intervals.push(now-this.last)
    this.last=now
    this.cpu+=cpuMs
    const elapsed=now-this.first
    if(elapsed<1000)return null
    const n=this.intervals.length
    this.intervals.sort((a,b)=>a-b)
    const snapshot={
      frames:n,elapsed,rate:n*1000/elapsed,
      p95:this.intervals[Math.ceil(.95*n)-1],
      longest:this.intervals[n-1],cpu:this.cpu/n,
      gpu:this.samples?this.gpu/this.samples:null,samples:this.samples,
    }
    this.first=now
    this.intervals.length=this.cpu=this.gpu=this.samples=0
    return this.latest=snapshot
  }

  dispose() {
    this.reset()
    this.pair?.destroy()
    this.result?.destroy()
    this.read?.destroy()
    this.pair=this.result=this.read=null
    this.pending=false
  }
}
