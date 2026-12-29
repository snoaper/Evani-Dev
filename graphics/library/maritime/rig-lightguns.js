// Automatic guns by make, each with the men who served it. Crews of the
// pom-poms, the Type 96 and the twin 3.7 cm follow navweaps.com, the pages
// WNBR_2pounder_m8 (twelve and eight men), WNJAP_25mm-60_mg (nine, seven and
// three) and WNGER_37mm-83_skc30 (six and the passers). The others are
// representative. Local axes at every mount: x along the barrels, y to the
// layer's left, z up.
import {Finish as M} from './rig.js'
import {crew,Role,Need} from './rig-crew.js'
import {run,ring,sides,steel,iron,shade,brass} from './rig-linework.js'
const {cos,sin,PI,max,min,abs}=Math
const gun=[.052,.061,.07,.42,.45,M.gun],canvas=[.2,.19,.145,.86,.02,M.cloth]

// axis is the height of the trunnions, reach the radius the crew needs.
const guns={
  bofors4:{caliber:.04,bores:[[.88],[.64],[-.64],[-.88]],length:2.62,axis:1.42,reach:2.35,rest:.3,arc:2.3},
  bofors2:{caliber:.04,bores:[[.125],[-.125]],length:2.62,axis:1.34,reach:1.95,rest:.32,arc:2.3},
  bofors1:{caliber:.04,bores:[[0]],length:2.62,axis:1.24,reach:1.7,rest:.3,arc:2.2},
  oerlikon1:{caliber:.02,bores:[[0]],length:1.58,axis:1.42,reach:1.25,rest:.5,arc:2.1},
  oerlikon2:{caliber:.02,bores:[[.13],[-.13]],length:1.58,axis:1.42,reach:1.3,rest:.45,arc:2.1},
  pompom8:{caliber:.04,bores:[-.54,-.18,.18,.54].flatMap(y=>[[y,-.2],[y,.2]]),length:1.86,axis:1.62,reach:2.2,rest:.28,arc:2.1},
  pompom4:{caliber:.04,bores:[-.18,.18].flatMap(y=>[[y,-.2],[y,.2]]),length:1.86,axis:1.5,reach:1.85,rest:.3,arc:2.1},
  pompom1:{caliber:.04,bores:[[0]],length:1.86,axis:1.36,reach:1.4,rest:.3,arc:2},
  vickers4:{caliber:.013,bores:[[.1,-.24],[.03,-.08],[-.03,.08],[-.1,.24]],length:1.3,axis:1.36,reach:1.15,rest:.4,arc:2.2},
  browning:{caliber:.013,bores:[[0]],length:1.55,axis:1.32,reach:.95,rest:.5,arc:2.4},
  onepoint1:{caliber:.028,bores:[[.45],[.15],[-.15],[-.45]],length:2.05,axis:1.36,reach:2,rest:.3,arc:2.1},
  type96x3:{caliber:.025,bores:[[.3],[0],[-.3]],length:1.86,axis:1.18,reach:1.6,rest:.38,arc:2.1},
  type96x2:{caliber:.025,bores:[[.15],[-.15]],length:1.86,axis:1.18,reach:1.45,rest:.38,arc:2.1},
  type96x1:{caliber:.025,bores:[[0]],length:1.86,axis:1.3,reach:1.15,rest:.5,arc:2.2},
  sk37:{caliber:.037,bores:[[.17],[-.17]],length:3.32,axis:1.52,reach:1.8,rest:.26,arc:2.1},
  flak20:{caliber:.02,bores:[[0]],length:1.72,axis:1.36,reach:1.2,rest:.48,arc:2.2},
  vierling:{caliber:.02,bores:[[.42,-.14],[.42,.14],[-.42,-.14],[-.42,.14]],length:1.7,axis:1.36,reach:1.6,rest:.36,arc:2.2},
  breda2:{caliber:.02,bores:[[.12],[-.12]],length:1.5,axis:1.24,reach:1.3,rest:.42,arc:2.1}
}
export const lightGuns=Object.keys(guns)

// What a mount of so many barrels was in this navy and class. d is the room
// the layout leaves for it.
export function lightType(b,count,d=2){
  const {nation:n,variant:v}=b
  if(b.fit?.light?.[count])return b.fit.light[count]
  if(n==='US'||n==='FR')return count>=4?(v==='Yorktown'?'onepoint1':'bofors4'):count>1?'bofors2':
    v==='Clemson'||v==='Lapwing'&&d<1.3?'oerlikon1':'oerlikon1'
  if(n==='JP')return count>2?'type96x3':count>1?'type96x2':'type96x1'
  if(n==='DE')return count>2?'vierling':count>1?'sk37':'flak20'
  if(n==='IT')return 'breda2'
  return count>4?'pompom8':count>2?(d<1.95&&v!=='Hunt'?'vickers4':'pompom4'):count>1?(d>1.9?'pompom4':'oerlikon2'):
    v==='V and W'||v==='1917 S class'?'pompom1':'oerlikon1'
}

function carriage(b,type,g){
  const hi=b.hi,paint=b.paint,dark=b.dark,A=g.axis
  const seat=(x,y,h)=>{
    b.box(x,y,h,.34,.36,.06,gun)
    if(hi){b.rod([x,y,h-.03],[x+.12,y*.72,.3],.045,dark);b.box(x-.19,y,h+.2,.05,.32,.3,gun)}
  }
  const wheel=(x,y,h)=>{
    if(!hi)return
    const rim=ring(8,(u,v)=>[x+.14*u,y,h+.14*v])
    b.pipe(rim,.013,steel,true,4)
    b.rod(rim[0],rim[4],.011,gun,.011,4);b.rod(rim[2],rim[6],.011,gun,.011,4)
  }
  const sight=(x,y,h)=>{
    if(!hi)return
    b.rod([x-.5,y,h-.25],[x,y,h],.018,gun,.018,4)
    b.pipe(ring(8,(u,v)=>[x,y+.12*u,h+.12*v]),.01,steel,true,3)
    b.rod([x,y-.12,h],[x,y+.12,h],.006,steel,.006,3);b.rod([x,y,h-.12],[x,y,h+.12],.006,steel,.006,3)
  }
  switch(type){
    case 'bofors4':case 'bofors2':{
      const w=type==='bofors4'?1.36:.62
      b.post(0,0,0,.2,w*.72+.12,dark,w*.7+.1,hi?18:7,true)
      b.box(-.05,0,.34,1.7,w*2,.26,paint,b.deckPaint,.2)
      b.box(-1.16,0,.5,.72,w*2.02,.07,dark,b.deckPaint)
      for(const s of sides){
        b.box(.05,s*w*.5,A*.62,.86,.09,A*.74,paint,dark)
        if(type==='bofors4')b.box(.05,s*w*.94,A*.62,.86,.09,A*.74,paint,dark)
        const y=s*(w+.22)
        b.box(.02,y,.36,1.3,.34,.07,dark,b.deckPaint)
        seat(-.12,y,.68);wheel(.36,y,1.02);sight(.72,y,1.62)
        if(hi){
          b.box(.74,s*w*.52,A*.72,.05,w*.86,.72,paint,dark,.04)
          b.rail([[-1.5,s*w*.96,.53],[-1.5,s*w*.1,.53]],.95,.02,iron)
        }
      }
      break
    }
    case 'onepoint1':
      b.post(0,0,0,.24,1.02,dark,.98,hi?18:7,true)
      b.box(-.1,0,.42,1.9,1.5,.36,paint,b.deckPaint,.3)
      b.box(-1.2,0,.5,.6,1.9,.06,dark,b.deckPaint)
      for(const s of sides){
        b.box(0,s*.74,A*.66,.9,.1,A*.7,paint,dark)
        seat(-.1,s*1.05,.68);wheel(.38,s*1.05,1.02);sight(.7,s*1.05,1.56)
      }
      break
    case 'bofors1':
      b.post(0,0,0,.16,.62,dark,.58,hi?14:6,true)
      b.box(-.2,0,.34,1.7,.9,.2,paint,b.deckPaint,.2)
      for(const s of sides){
        b.box(0,s*.24,A*.62,.6,.07,A*.7,paint,dark)
        seat(-.1,s*.62,.62);wheel(.3,s*.62,.96);sight(.62,s*.62,1.5)
        if(hi)b.box(.62,s*.42,A*.86,.04,.62,.8,paint,dark,.03)
      }
      break
    case 'oerlikon1':case 'oerlikon2':case 'flak20':case 'type96x1':case 'browning':{
      const slim=type==='browning'
      b.post(0,0,0,.09,slim?.24:.36,dark,slim?.22:.33,hi?10:6,true)
      b.post(0,0,.06,A-.32,slim?.1:.19,paint,slim?.06:.1,hi?9:5)
      b.post(0,0,A-.32,.26,.13,gun,.12,hi?8:5,true)
      if(!slim&&type!=='type96x1')for(const s of sides){
        // Flat armour each side of the barrel, sloped back.
        const y=s*.37,w=.56
        b.face([[.42,y-s*w*.44,A-.5],[.42,y+s*w*.5,A-.5],[.3,y+s*w*.5,A+.42],[.3,y-s*w*.44,A+.42]],paint)
        if(hi)b.pipe([[.42,y-s*w*.44,A-.5],[.42,y+s*w*.5,A-.5],[.3,y+s*w*.5,A+.42],[.3,y-s*w*.44,A+.42]],.014,dark,true,4)
        if(hi)b.rod([.36,y,A-.02],[0,s*.1,A-.1],.022,gun,.022,4)
      }
      if(hi&&!slim)b.pipe(ring(8,(u,v)=>[-.32+.0*u,.17*u,A-.42+.17*v]),.013,steel,true,4)
      break
    }
    case 'pompom8':case 'pompom4':{
      const w=type==='pompom8'?.86:.5
      b.post(0,0,0,.3,w+.42,dark,w+.38,hi?20:8,true)
      b.box(-.14,0,.42,2.3,2*w+.62,.26,paint,b.deckPaint,.5)
      for(const s of sides){
        b.box(-.05,s*(w+.06),A*.6,1.1,.12,A*.72,paint,dark)
        // Belt boxes outboard of the guns
        b.box(-.16,s*(w+.42),A-.12,1.16,.52,.86,dark,paint,.05)
        if(hi)for(const u of [-.4,-.16,.08])b.box(u-.0,s*(w+.42),A+.33,.05,.54,.05,steel)
        seat(-.62,s*(w+.36),.78);wheel(-.2,s*(w+.36),1.1)
        sight(.7,s*(w+.4),A+.32)
      }
      break
    }
    case 'pompom1':
      b.post(0,0,0,.1,.5,dark,.46,hi?12:6,true)
      b.post(0,0,.08,A-.4,.3,paint,.18,hi?10:5)
      b.box(-.05,0,A-.26,.5,.5,.3,gun)
      b.box(.06,.33,A-.04,.42,.24,.36,dark,paint)
      if(hi){wheel(-.36,.36,A-.24);wheel(-.36,-.36,A-.24);sight(.4,.34,A+.24)}
      break
    case 'vickers4':
      b.post(0,0,0,.1,.5,dark,.46,hi?12:6,true)
      b.post(0,0,.08,.72,.3,paint,.22,hi?10:5)
      for(const s of sides)b.box(-.02,s*.26,A-.12,.4,.08,.94,paint,dark)
      b.box(-.1,.0,A-.56,.7,.62,.12,gun)
      sight(.42,.34,A+.36)
      break
    case 'type96x3':case 'type96x2':{
      const w=type==='type96x3'?.5:.36
      b.post(0,0,0,.14,w+.36,dark,w+.32,hi?16:7,true)
      b.box(-.12,0,.26,1.2,2*w+.3,.2,paint,b.deckPaint,.18)
      for(const s of sides){
        b.box(0,s*(w+.02),A*.6,.6,.07,A*.76,paint,dark)
        seat(-.3,s*(w+.3),.5);wheel(.12,s*(w+.3),.82)
        // The Japanese mounts carried a computing box sight, not rings.
        if(hi){b.box(.24,s*(w+.24),A+.3,.3,.17,.2,gun,steel);b.rod([.2,s*(w+.02),A+.06],[.24,s*(w+.24),A+.22],.026,gun,.026,4)}
      }
      break
    }
    case 'sk37':
      b.post(0,0,0,.24,.78,dark,.7,hi?16:7,true)
      b.post(0,0,.2,.6,.6,paint,.46,hi?12:6)
      b.box(-.1,0,.92,1.24,.98,.26,paint,b.deckPaint,.12)
      for(const s of sides){
        b.box(.05,s*.42,A-.1,.7,.09,.8,paint,dark)
        b.face([[.62,s*.3,A-.62],[.62,s*1.12,A-.62],[.5,s*1.12,A+.5],[.5,s*.3,A+.5]],paint)
        seat(-.42,s*.76,.72);wheel(-.02,s*.76,1.06);sight(.44,s*.7,A+.34)
      }
      break
    case 'vierling':
      b.post(0,0,0,.2,.7,dark,.62,hi?14:7,true)
      b.box(-.1,0,.46,1.2,1.1,.4,paint,b.deckPaint,.14)
      for(const s of sides){
        b.box(0,s*.24,A-.1,.6,.08,.7,paint,dark)
        b.face([[.5,s*.12,A-.6],[.5,s*.96,A-.6],[.34,s*.96,A+.5],[.34,s*.12,A+.5]],paint)
      }
      seat(-.66,0,.74)
      break
    default:
      b.post(0,0,0,.12,.4,dark,.36,hi?12:6,true)
      b.post(0,0,.1,A-.36,.24,paint,.16,hi?9:5)
      for(const s of sides)b.box(0,s*.24,A-.16,.4,.07,.5,paint,dark)
      seat(-.55,0,.58)
  }
}
// Everything that elevates, drawn level about the trunnions.
function weapon(b,type,g){
  const hi=b.hi,n=hi?7:b.low?3:4,L=g.length,r=max(.013,g.caliber*.7)
  const water=['pompom8','pompom4','pompom1','vickers4','browning'].includes(type)
  const forty=type.startsWith('bofors')||type==='onepoint1'
  for(const [y,z=0] of g.bores){
    if(b.low){b.rod([-.2,y,z],[L,y,z],r*2,gun,r*1.4,3);continue}
    b.rod([.1,y,z],[L-.16,y,z],water?r*1.9+.012:r*1.5,gun,water?r*1.8+.012:r,n)
    if(!hi){continue}
    if(water){
      b.rod([L-.16,y,z],[L,y,z],r*1.1,iron,r*2.1,7)
      b.rod([.08,y,z],[.2,y,z],r*2.6+.012,steel,r*2.4+.012,7)
    }else{
      b.rod([.12,y,z],[.12+L*.34,y,z],r*2.15,iron,r*2.0,7)
      if(forty)for(const u of [.2,.32,.44])b.rod([u,y,z],[u+.03,y,z],r*2.55,steel,r*2.55,7)
      b.rod([L-.24,y,z],[L-.02,y,z],r*1.15,iron,r*(forty?2.3:1.9),7)
    }
    b.rod([L-.02,y,z],[L,y,z],r*(water?1.9:1.7),shade,r*(water?1.9:1.7),7,true)
  }
  const box=(x,y,z,l,w,h,c=gun,t=c)=>b.box(x,y,z,l,w,h,c,t)
  switch(type){
    case 'bofors4':case 'bofors2':for(const y of type==='bofors4'?[.76,-.76]:[0]){
      box(-.32,y,-.02,1.24,.5,.34)
      if(hi)for(const u of [-.125,.125]){
        box(-.24,y+u,.32,.34,.12,.42,iron,brass)
        box(-.24,y+u,.55,.26,.07,.08,brass)
        box(-.98,y+u,-.06,.3,.13,.16,iron)
      }
    }break
    case 'bofors1':box(-.3,0,0,1.2,.24,.32);if(hi){box(-.24,0,.3,.34,.12,.4,iron,brass);box(-.24,0,.53,.26,.07,.08,brass)}break
    case 'onepoint1':for(const [y] of g.bores){box(-.3,y,0,1.1,.2,.26);if(hi)box(-.2,y,.26,.24,.1,.36,iron,brass)}break
    case 'oerlikon1':case 'oerlikon2':case 'flak20':for(const [y] of g.bores){
      box(-.24,y,0,.86,.12,.15)
      if(type==='flak20')box(-.12,y+.16,.02,.22,.2,.1,iron)
      else b.rod([-.28,y,.21],[-.06,y,.21],.165,iron,.165,hi?12:6,true)
      if(hi&&y===g.bores.at(-1)[0])for(const s of sides){
        b.pipe([[-.62,s*.04,-.02],[-.72,s*.2,.02],[-.9,s*.21,.05],[-.93,s*.2,-.16]],.024,iron,false,5)
        b.rod([-.66,s*.05,-.04],[-.72,s*.16,-.12],.016,steel,.016,4)
      }
    }break
    case 'browning':box(-.22,0,0,.62,.13,.17);if(hi){box(-.1,.19,-.02,.26,.2,.2,iron);b.rod([-.5,-.12,-.02],[-.5,.12,-.02],.016,steel,.016,4)}break
    case 'pompom8':box(-.42,0,0,1.05,1.5,.78,gun,iron);if(hi)for(const y of [-.54,-.18,.18,.54])box(-.42,y,.41,.7,.2,.08,steel);break
    case 'pompom4':box(-.42,0,0,1.05,.8,.78,gun,iron);if(hi)for(const y of [-.18,.18])box(-.42,y,.41,.7,.2,.08,steel);break
    case 'pompom1':box(-.4,0,0,1,.26,.34,gun,iron);break
    case 'vickers4':for(const [y,z] of g.bores){box(-.28,y,z,.6,.11,.13);if(hi)b.rod([-.16,y+(y>0?.2:-.2),z],[-.16,y+(y>0?.3:-.3),z],.11,iron,.11,8,true)}break
    case 'type96x3':case 'type96x2':case 'type96x1':for(const [y] of g.bores){
      box(-.3,y,0,.92,.15,.17)
      if(!b.low)box(-.12,y,.24,.13,.09,.36,iron)
      if(hi)b.box(-.8,y,-.02,.12,.12,.13,steel)
    }break
    case 'sk37':for(const [y] of g.bores){box(-.42,y,0,1.16,.24,.3);if(hi)b.rod([.1,y,.14],[1.1,y,.14],.04,steel,.036,6)}break
    case 'vierling':for(const [y,z] of g.bores){box(-.26,y,z,.8,.12,.13);if(hi)box(-.12,y+.14*Math.sign(y),z,.22,.18,.09,iron)}break
    default:for(const [y] of g.bores){box(-.26,y,0,.8,.13,.16);if(hi)box(-.12,y,.2,.12,.09,.26,iron)}
  }
}
// The party at each mount: role, x, y, facing, then where the hands go.
// Seated men turn with the gun. Loaders walk round with it.
function party(b,type,g){
  const A=g.axis,put=(role,x,y,face=0,o={})=>crew(b,role,x,y,o.z??0,face,{fixed:true,...o})
  const layers=(x,y,seat,reach,height,z)=>{for(const s of sides)put(Role.wheel,x,s*y,0,{seat,reach,height,z,rank:1})}
  switch(type){
    case 'bofors4':{
      layers(-.12,1.58,.68,.48,1.02,0)
      for(const [i,y] of [.9,.62,-.62,-.9].entries())put(Role.clip,-1.12,y,0,{z:.535,reach:.62,height:1.32,rank:i%2?1:.8})
      for(const [i,y] of [1.1,.36,-.36,-1.1].entries())put(Role.clip,-1.98,y,.1*y,{reach:.6,height:1.5,rank:.45-i*.05})
      put(Role.talker,-1.62,0,0,{z:.535,rank:.9})
      break
    }
    case 'bofors2':
      layers(-.12,.84,.68,.48,1.02,0)
      put(Role.clip,-1.12,.27,0,{z:.535,reach:.62,height:1.24});put(Role.clip,-1.12,-.3,0,{z:.535,reach:.62,height:1.24,rank:.8})
      put(Role.clip,-1.95,.5,-.15,{reach:.6,height:1.45,rank:.5});put(Role.clip,-1.98,-.42,.2,{reach:.6,height:1.45,rank:.4})
      put(Role.talker,-1.2,-1.25,.4,{rank:.7})
      break
    case 'bofors1':
      layers(-.1,.62,.62,.4,.96,0)
      put(Role.clip,-.95,.1,0,{reach:.6,height:1.5});put(Role.clip,-1.5,-.55,.2,{reach:.6,height:1.45,rank:.5});put(Role.talker,-1.45,.7,-.2,{rank:.4})
      break
    case 'onepoint1':
      layers(-.1,1.05,.68,.48,1.02,0)
      put(Role.clip,-1.2,.48,0,{z:.53,reach:.7,height:1.24});put(Role.clip,-1.2,-.48,0,{z:.53,reach:.7,height:1.24,rank:.8})
      put(Role.clip,-1.92,.8,-.2,{reach:.6,height:1.4,rank:.5});put(Role.talker,-1.95,-.5,.1,{rank:.6})
      break
    case 'oerlikon1':case 'oerlikon2':case 'flak20':case 'type96x1':
      put(Role.shoulder,-1.2,0,0,{reach:.54,height:A-.05})
      put(Role.clip,-.42,-.86,.9,{reach:.5,height:A+.1,rank:.8})
      if(type.startsWith('oerlikon'))put(Role.talker,-1.05,.92,-.35,{rank:.45})
      break
    case 'browning':
      put(Role.shoulder,-.98,0,0,{reach:.46,height:A-.02});put(Role.clip,-.4,.72,-1,{reach:.5,height:A,rank:.5})
      break
    case 'pompom8':
      for(const s of sides){
        put(Role.wheel,-.62,s*1.22,0,{seat:.78,reach:.42,height:1.1})
        for(const [i,x] of [-.05,-.62,-1.18].entries())put(Role.clip,x,s*(1.98-.05*i),-s*(PI*.5-.12*i),{reach:.5,height:1.62,rank:.9-i*.15})
        put(Role.clip,-.7,s*2.62,-s*1.4,{reach:.5,height:1.5,rank:.35})
      }
      put(Role.talker,-1.75,.4,0,{rank:.9});put(Role.watch,-1.7,-.5,.1,{rank:.7})
      break
    case 'pompom4':
      for(const s of sides){
        put(Role.wheel,-.62,s*.86,0,{seat:.78,reach:.42,height:1.1});put(Role.clip,-.2,s*1.6,-s*PI*.5,{reach:.5,height:1.55,rank:.8})
      }
      for(const s of sides)put(Role.clip,-.85,s*1.62,-s*1.35,{reach:.5,height:1.5,rank:.5})
      put(Role.wheel,-1.3,-.2,0,{reach:.36,height:1.05,rank:.75});put(Role.talker,-1.65,.55,0,{rank:.7})
      break
    case 'pompom1':
      put(Role.wheel,-.78,.36,0,{reach:.42,height:A-.24});put(Role.wheel,-.78,-.36,0,{reach:.42,height:A-.24})
      put(Role.clip,.1,1,-1.6,{reach:.5,height:A,rank:.7});put(Role.watch,-1.3,-.2,0,{rank:.45})
      break
    case 'vickers4':
      put(Role.shoulder,-.92,0,0,{reach:.46,height:A-.12});put(Role.clip,-.2,-.86,1.4,{reach:.45,height:A,rank:.7})
      break
    case 'type96x3':case 'type96x2':{
      // A pointer, a trainer, a sight setter and two loaders to each gun
      const w=type==='type96x3'?.8:.66
      layers(-.3,w,.5,.42,.82,0)
      for(const [i,[y]] of g.bores.entries()){
        put(Role.clip,-1.12-.12*(i%2),y*1.45,0,{reach:.62,height:A+.32,rank:1-i*.15})
        put(Role.clip,-1.74+.1*(i%2),y*1.9,-.2*y,{reach:.5,height:1.3,rank:.45-i*.1})
      }
      put(Role.watch,-.34,-w-.5,.3,{reach:.36,height:A,rank:.7})
      break
    }
    case 'sk37':
      layers(-.42,.76,.72,.4,1.06,0)
      put(Role.clip,-1.14,.2,0,{reach:.56,height:A+.1});put(Role.clip,-1.16,-.3,0,{reach:.56,height:A+.1,rank:.8})
      put(Role.wheel,-1.02,-.95,.5,{reach:.36,height:1.05,rank:.7});put(Role.talker,-1.62,.55,-.2,{rank:.6})
      put(Role.clip,-1.95,-.35,.1,{reach:.5,height:1.3,rank:.4})
      break
    case 'vierling':
      put(Role.wheel,-.66,0,0,{seat:.74,reach:.4,height:1.16})
      for(const s of sides)put(Role.clip,-.3,s*1.12,-s*1.35,{reach:.5,height:A,rank:.8})
      put(Role.talker,-1.4,-.4,.2,{rank:.5})
      break
    default:
      put(Role.wheel,-.55,0,0,{seat:.58,reach:.4,height:1.1});put(Role.clip,-.5,-.82,1,{reach:.5,height:A,rank:.7})
  }
}
// A splinter shield round the working circle, open behind for the crew.
export function gunTub(b,x,y,z,r,heading,height=.92,gap=.5){
  if(b.low)return
  const n=b.hi?18:9,wall=run(-PI+gap,PI-gap,n).map(a=>[x+r*cos(heading+a),y+r*sin(heading+a),z])
  const top=wall.map(([u,v,h])=>[u,v,h+height])
  b.strip(wall,top,b.paint,false)
  if(!b.hi)return
  b.pipe(top,.026,b.dark,false,4)
  // Ready ammunition clipped round the inside
  for(let i=2;i<n-1;i+=3){
    const a=heading-PI+gap+(2*PI-2*gap)*i/n,q=r-.14
    b.box(x+q*cos(a),y+q*sin(a),z+.52,.26,.26,.42,b.dark,steel)
  }
}
export function lightGun(b,type,x,y,z,heading,{rest,arc,manned=true,tub=0}={}){
  const g=guns[type],pivot=[x,y,z+g.axis],level=rest??g.rest
  if(tub)gunTub(b,x,y,z,tub,heading)
  b.part('gun',pivot,{home:heading,rest:level,group:'light',weapon:'tracer',caliber:g.caliber,make:type,
    arc:arc??g.arc,rate:g.bores.length>2?1.9:2.7,tips:g.bores.map(([u,h=0])=>[g.length,u,h])},parent=>{
    b.place(x,y,z,heading,1,()=>{
      if(b.low)b.box(0,0,g.axis*.5,.8,.8,g.axis,b.paint)
      else carriage(b,type,g)
      if(manned)party(b,type,g)
    })
    b.part('barrel',pivot,{parent,recoil:g.caliber*2.4},()=>
      b.place(x,y,pivot[2],heading,1,()=>weapon(b,type,g),level,0))
  })
  return g
}
