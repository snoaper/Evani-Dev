const rad=Math.PI/180

export function localHour(value){
  return Number.isFinite(value)?(value%24+24)%24:18
}

export function daylightRig(reference,key){
  const bearing=Math.atan2(reference[0],reference[2])/rad
  const elevation=Math.atan2(reference[1],Math.hypot(reference[0],reference[2]))/rad
  // Hour, bearing, elevation, clear day, night, key RGB, sky fill RGB.
  // Linear RGB is upstream of the existing Evani filmic resolve.
  const keys=[
    [0,   148, 31, 0,1,    .125,.171,.277, .053,.078,.149],
    [3,   116, 22, 0,1,    .11,.154,.248,  .05,.074,.143],
    [4.6,  98,  8, 0,.96,  .073,.099,.175, .067,.091,.188],
    [5.3,  90,  3, 0,.63,  .26,.143,.15,   .152,.175,.32],
    [6,    82,  7, 0,.13,  1.23,.498,.258, .249,.301,.51],
    [7.5,  67, 24,.46,0,   1.96,1.39,.957, .344,.418,.61],
    [9,    48, 42,.84,0,   2.22,1.92,1.56, .404,.487,.69],
    [12,    0, 69, 1,0,    2.38,2.21,1.98, .444,.539,.776],
    [15,  -75, 44,.8,0,    2.21,1.84,1.49, .394,.474,.672],
    [17, -139, 22,.29,0,   2.03,1.37,.829, .332,.397,.56],
    [18,bearing,elevation,0,0, key[0],key[1],key[2], .28,.342,.485],
    [18.9,-182, 3, 0,.61,  .42,.16,.135,   .157,.173,.323],
    [19.6,-187, 6, 0,.91,  .138,.124,.193, .084,.107,.209],
    [21, -194, 17, 0,1,    .103,.14,.24,   .054,.081,.159],
  ]
  // Periodic, shape-preserving cubic interpolation. Extend the bearing
  // through one complete turn instead of rotating back at midnight.
  const wrap=(row,offset)=>[row[0]+offset*24,row[1]-offset*360,...row.slice(2)]
  const rows=[wrap(keys.at(-1),-1),...keys,wrap(keys[0],1),wrap(keys[1],1)]
  const slopes=rows.map((row,i)=>{
    if(!i||i===rows.length-1)return
    const a=rows[i-1],b=rows[i+1]
    return row.map((v,k)=>{
      const prior=(v-a[k])/(row[0]-a[0]),next=(b[k]-v)/(b[0]-row[0])
      return prior*next>0?2*prior*next/(prior+next):0
    })
  })
  const values=new Float64Array(keys[0].length)
  const direction=new Float32Array(3)
  const result={hour:18,exposure:1,scatter:.09,apply}
  function sample(h){
    result.hour=h
    if(h===18){
      result.exposure=1
      result.scatter=.09
      return
    }
    let index=1
    while(rows[index+1][0]<=h)index++
    const start=rows[index],end=rows[index+1],span=end[0]-start[0]
    const t=(h-start[0])/span,s=t*t*(3-2*t)
    for(let i=1;i<values.length;i++)
      values[i]=start[i]+(end[i]-start[i])*s+span*t*(1-t)*((1-t)*slopes[index][i]-t*slopes[index+1][i])
    const a=values[1]*rad,e=values[2]*rad
    direction[0]=Math.sin(a)*Math.cos(e)
    direction[1]=Math.sin(e)
    direction[2]=Math.cos(a)*Math.cos(e)
    result.exposure=1-.34*values[3]+.115*values[4]
    result.scatter=.09*(1-.96*values[4])
  }
  // Called once per frame after the authored key, local fog and camera
  // basis are packed. The camera direction vectors use XYZ only. Their
  // unused W components also reach reflected views in the frame group.
  function apply(frame,hour){
    const h=localHour(hour)
    if(result.hour!==h)sample(h)
    frame[43]=frame[47]=0
    if(h===18)return
    const day=values[3],night=values[4]
    frame[43]=day
    frame[47]=night
    frame.set(direction,20)
    for(let i=0;i<3;i++){
      frame[24+i]=values[5+i]
      frame[28+i]=values[8+i]
    }
    // Preserve the existing gradient into the Mojave on every clock setting.
    const twilight=1-day-night
    frame[32]=frame[32]*(twilight+.16*day+.017*night)+.56*day+.017*night
    frame[33]=frame[33]*(twilight+.21*day+.024*night)+.71*day+.035*night
    frame[34]=frame[34]*(twilight+.22*day+.038*night)+.906*day+.076*night
  }
  return result
}
