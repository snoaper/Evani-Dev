// The cascaded map is anchored in world coordinates. Reuse an already
// exposed shadow atlas on tiny view changes, preserving both cascades and
// their full resolutions. The colour, motion and contact passes stay live.
import * as T from 'three'

// The near map follows the player's own hull closely. The far one covers
// long streets and has room to spare around the view (see sun-pass.js).
const rules=[
 {step:.29**2,turn:Math.cos(3*Math.PI/180),far:.8**2,swing:Math.cos(7*Math.PI/180)},
 {step:2**2,turn:Math.cos(4.5*Math.PI/180),far:2.5**2,swing:Math.cos(9*Math.PI/180)}
]
export function sunCache(shadow){
 const maps=rules.map(()=>({eye:new T.Vector3(),forward:new T.Vector3(),time:-Infinity})),look=new T.Vector3()
 let stamp=-1,revision=-1,clip=0,angle=0
 function drawn(k,camera,time){maps[k].eye.copy(camera.position);maps[k].forward.copy(look);maps[k].time=time}
 return function refresh(camera,map,quality,time,active,shake,enabled){
   if(!enabled){shadow.autoUpdate=false;stamp=-1;return}
   const damage=map.controller.damageRevision,turns=shadow.turns
   const force=!active||quality==='cinematic'||Math.abs(camera.fov-angle)>.05||
      Math.abs(camera.aspect-clip)>.0001||stamp!==damage||revision!==map.revision||time<maps[0].time||
      !turns&&(shake>.024||map.damage?.falling)
   look.setFromMatrixColumn(camera.matrixWorld,2)
   let near=force,far=force
   if(!force&&turns){
      // Each map has its own turn. When both could do with a new picture,
      // the older one goes first and the other waits for the next frame,
      // unless the view is about to leave what it covers.
      const falling=map.damage?.falling,due=[false,false],late=[false,false]
      for(let k=0;k<2;k++){
        const m=maps[k],r=rules[k],moved=camera.position.distanceToSquared(m.eye),turned=look.dot(m.forward),age=time-m.time
        due[k]=!!falling||age>.034||moved>r.step||turned<r.turn
        late[k]=age>.09||moved>r.far||turned<r.swing
      }
      const first=maps[1].time<maps[0].time?1:0
      near=due[0]&&(!due[1]||late[0]||first===0)
      far=due[1]&&(!due[0]||late[1]||first===1)
   }else if(!force)
      near=far=camera.position.distanceToSquared(maps[0].eye)>.29**2||time-maps[0].time>.034||look.dot(maps[0].forward)<.9994
   shadow.autoUpdate=!!(near||far)
   if(turns){turns[0]=near;turns[1]=far}
   if(near)drawn(0,camera,time)
   if(far)drawn(1,camera,time)
   if(near||far){angle=camera.fov;clip=camera.aspect;stamp=damage;revision=map.revision}
 }
}
