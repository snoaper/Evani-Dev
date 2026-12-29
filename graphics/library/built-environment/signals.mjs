export function signalMotion(shell){
  const left=shell.getObjectByName('Left indicator')
  const right=shell.getObjectByName('Right indicator')
  const backing=shell.getObjectByName('Reverse lamps')
  let turn=0,elapsed=0
  return (state,dt)=>{
    const speed=state.speed||0,steer=state.steer||0
    const active=speed>.5&&speed<19&&!state.foot&&!state.parked
    const side=active&&Math.abs(steer)>(turn?.27:.59)?-Math.sign(steer):0
    if(side!==turn){turn=side;elapsed=0}
    if(side)elapsed+=dt
    const flash=elapsed>=.18&&(elapsed-.18)%.74<.37
    left.visible=turn<0&&flash
    right.visible=turn>0&&flash
    backing.visible=speed<-.12&&!state.foot&&!state.parked
  }
}
