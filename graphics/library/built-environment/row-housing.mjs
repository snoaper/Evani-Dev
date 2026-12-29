const {min,max,round,ceil,atan,hypot}=Math

const sides=[-1,1]

const cream=0xe6d6b6,iron=0x574e46,graphite=0x363638,zinc=0xbab8a9

const shells=[0xd4ad8e,0xd2c5a7,0xad785e,0xc4b392,0xb8b7a1,0xd7c8af,0xbe9e85]

const trims=[0x863c2a,0x3d6462,0x9d663a,0x625849,0x394f61,0x804839]

const glass=[0x466365,0x353f47,0x587072,0x745e49,0x34474e,0xa5865c,0x33444b]

const livery=[
  [0xb15339,0x542d25,0xf39d40],[0x3e7a78,0x224743,0xe6c768],
  [0x537883,0x294354,0xc87d4a],[0xa54130,0x612b31,0xe5b665],
  [0x5d6955,0x343d2e,0xefae62],[0x936348,0x564438,0xe5c884],
]

function shell({box},p,wall,base){
  const {u,v,width:b,height:h,depth:d}=p
  box(u,(h-.08)*.5,v,b,h+.08,d,wall)
  box(u,.238,v,b+.044,.53,d+.085,base)
}

function coping({box},p,col=cream){
  const {u,v,width:b,height:h,depth:d}=p
  box(u,h+.114,v,b+.29,.236,d+.34,col)
  box(u,h+.243,v,b-.29,.04,d-.29,0x796f65)
}

function plate({box,trim,sign},u,y,v,w,h,colour){
  box(u,y,v-.149,w+.27,h+.18,.302,colour)
  trim(u,y+h*.5+.08,v-.185,w+.46,.095,.376,cream)
  sign(u,y,v-.315,w,h,colour)
}

function terraces(site,kit,opening,entry){
  const {units,seed}=site
  const {box,pane,trim,roof}=kit
  const tiled=(seed>>>4)%4!==1
  const tile=[0x9f5137,0x874a3b,0x84563c,0x90553b][(seed>>>8)%4]
  for(const [i,p] of units.entries()){
    const {u,front:v,width:b,height:h}=p
    const k=(seed>>>4)+i*13
    const wall=shells[k%shells.length],accent=trims[k%trims.length]
    const flip=(i+(seed>>>9))%2?1:-1,door=u-flip*b*.289
    shell(kit,p,wall,0x97775d)
    if(tiled){
      box(u,h+.052,p.v,b,.13,p.depth+.61,cream)
      roof(u,h+.117,p.v,b,min(p.depth*.33,1.33),p.depth+.58,tile)
      trim(u,h+min(p.depth*.33,1.33)+.103,p.v,b*.548,.126,.21,tile)
    }else{
      box(u,h+.146,p.v,b,.294,p.depth+.08,accent)
      box(u,h+.314,p.v,b,.055,p.depth+.24,cream)
    }
    entry({doorU:door,doorV:v,kind:'house'},kit,{side:wall,accent})
    box(door,2.768,v-.614,2.24,.17,1.38,accent)
    if(tiled)roof(door,2.85,v-.622,2.23,.3,1.413,tile)
    else for(const s of sides)trim(door+s*.874,2.546,v-.373,.086,.091,.841,iron,0,.471)
    opening(kit,u+flip*b*.146,1.63,v,b*.444,1.424,0,-1,glass[(k+1)%7])
    trim(u+flip*b*.146,2.421,v-.287,b*.472,.123,.618,cream)
    box(u,3.22,v-.054,b,.136,.153,cream)
    for(const [j,a] of [.211,.508,.813].entries()){
      const x=u+flip*b*(a-.5)
      pane(x,4.82,v-.049,b*.184,1.65,.105,glass[(k+j*2)%7])
      trim(x,3.984,v-.105,b*.217,.086,.265,cream)
      if((j+i)%3===1)trim(x,5.267,v-.113,b*.186,.069,.063,iron)
    }
    // A return window and a shared service-side upper light keep both
    // ends of the block readable on a turn off the main avenue.
    const end=i===0?-1:i===units.length-1?1:0
    if(end)for(const y of [1.71,4.82]){
      const count=max(1,round(p.depth/5.2))
      for(let n=0;n<count;n++){
        const z=v+(n+.5)*p.depth/count
        opening(kit,u+end*b*.5,y,z,min(1.61,p.depth*.52),1.33,end,0,glass[k%7],false)
      }
    }
    pane(u,4.771,p.back+.04,b*.44,1.41,.09,glass[(k+3)%7])
    trim(u-flip*(b*.5-.142),h*.5,v-.085,.103,h,.134,iron)
  }
}

function apartmentsAndOffice(site,kit,entry,mechanical){
  const {style,units,seed,level,floors,flip}=site
  const {box,pane,trim}=kit
  const office=style==='office',lobby=units[0]
  const [accent,ink,gold]=livery[(seed>>>6)%livery.length]
  const stone=shells[(seed>>>12)%shells.length]
  for(const [i,p] of units.entries()){
    const {u,v,front:f,back,width:b,depth:d,height:h}=p
    const side=i===1?-1:1
    const tint=office?glass[(i*2+(seed>>>6))%3]:glass[(i*3+seed)%7]
    shell(kit,p,i===0?accent:stone,iron)
    coping(kit,p,office?zinc:cream)
    if(i===0){
      const a=b*.72,glazed=h-3.83
      const n=round(a/1.5)
      pane(u,3.92+glazed*.5,f-.043,a,glazed,.098,tint)
      for(let j=0;j<=n;j++)trim(u+a*(j/n-.5),3.92+glazed*.5,f-.124,.118,glazed,.211,zinc)
      for(let y=3.84+level;y<h-.5;y+=level)box(u,y,f-.112,a+.11,.443,.214,ink)
      for(const s of sides){
        box(u+s*b*.411,h*.5,f-.162,b*.086,h,.345,office?cream:iron)
        pane(u+s*b*.231,1.73,f-.039,b*.232,2.57,.084,tint)
      }
      entry({doorU:u,doorV:f},kit,{side:stone,accent})
      const eave=b*.68
      box(u,3.031,f-1.36,eave,.213,2.86,ink)
      trim(u,3.147,f-1.36,eave+.14,.067,2.96,gold)
      pane(u,2.896,f-1.631,eave*.72,.07,.182,0xffd9a0)
      if(office)plate(kit,u,3.789,f-2.665,eave-.132,1.146,ink)
      else for(const s of sides)trim(u+s*b*.3,3.51,f-1.13,.084,.086,2.48,graphite,0,.37)
      mechanical(kit,u,h+.268,v,2.74)
    }else{
      const count=max(2,round(b/(office?4.4:5.36))),pitch=(b-.692)/count
      for(let j=0;j<=count;j++){
        const x=u+pitch*(j-count*.5)
        box(x,h*.5,f-.11,.263,h,.232,office?cream:accent)
      }
      for(let k=0;k<floors;k++){
        const y=3.4+(k-1)*level
        const base=k>0?y:0
        const mid=office?k*level+1.97:base+(k===0?1.81:1.63)
        if(office){
          pane(u,mid,f-.041,b-.78,2.64,.094,k===1?glass[(seed>>>5)%3]:tint)
          box(u,mid+1.456,f-.27,b-.08,.175,.637,cream)
          for(let j=0;j<count;j++){
            const x=u+pitch*(j+.5-count*.5)
            for(const s of sides)trim(x+s*pitch/6,mid,f-.098,.055,2.72,.127,zinc)
          }
        }else{
          for(let j=0;j<count;j++){
            const x=u+pitch*(j+.5-count*.5)
            const balcony=k>0&&(j+i)%3!==2
            pane(x,mid-(balcony?.274:0),f-.052,pitch*.67,balcony?2.266:1.582,.116,glass[(k+j+seed)%7])
            trim(x,mid,f-.125,.064,2.168,.103,iron)
            if(balcony){
              box(x,base+.068,f-.64,pitch*.91,.158,1.43,cream)
              box(x,base+.566,f-1.249,pitch*.886,.822,.14,accent)
              trim(x,base+1.032,f-1.26,pitch*.916,.116,.211,iron)
              for(const s of sides)trim(x+s*pitch*.435,base+.592,f-.68,.116,.894,1.231,stone)
            }else trim(x,mid-.836,f-.12,pitch*.72,.13,.287,cream)
          }
        }
        pane(u+side*(b*.5+.039),mid,v,.093,office?2.173:1.544,d*.69,tint)
        trim(u+side*(b*.5+.112),mid+1.261,v,.316,.113,d*.786,cream)
      }
      if(side===flip)mechanical(kit,u,h+.27,v,2.214)
    }
    // Shallow horizontal service lights turn the rear elevation into an
    // occupied building when viewed from a neighbouring car park.
    for(let j=0;j<floors;j++){
      pane(u,1.904+j*level,back+.03,b*.766,office?1.83:1.38,.077,tint)
      trim(u,1.058+j*level,back+.093,b*.804,.117,.218,iron)
    }
  }
}

function repairYard(site,kit,ink,accent){
  const {box,pane,trim}=kit
  const {span:b,flip}=site
  const {height:h,depth:d,v,front:f}=site.units[0]
  const n=round(b/5.42),pitch=b/n,rise=1.235
  for(let i=0;i<n;i++){
    const x=(i+.5-n/2)*pitch
    box(x,h+rise*.5,v,hypot(pitch,rise)+.11,.172,d+.51,0x766f61,atan(rise/pitch))
    pane(x+pitch*.5,h+rise*.5,v,.082,rise,d,0x557074)
    trim(x+pitch*.5,h+rise*.5,f-.068,.144,rise,.193,ink)
    // Sloped liner closes the front and back of the light well.
    for(const s of sides)box(x+.056,h-.011,v+s*(d*.5-.052),pitch-.19,rise,.177,0x847d70,atan(rise/pitch))
  }
  const count=b>37?3:2
  for(let i=0;i<count;i++){
    const x=flip*b*(-.405+(i+.5)*.548/count)
    const width=min(b*.548/count-.65,5.52)
    box(x,2.039,f-.079,width+.273,4.083,.168,graphite)
    trim(x,1.946,f-.178,width,3.89,.092,zinc)
    for(let j=1;j<9;j++)trim(x,j*.432,f-.234,width,.045,.043,0x7b766b)
    pane(x,3.382,f-.269,width*.856,.544,.064,0x3c505a)
    box(x,4.279,f-.425,width+.71,.232,1.064,accent)
  }
}

function commercial(site,kit,entry,mechanical){
  const {seed,style,flip,doorU:u,span:b}=site
  const {box,pane,trim}=kit
  const p=site.units[0],{height:h,front:f,depth:d,back}=p
  const diner=style==='diner',market=style==='market',arcade=style==='arcade',depot=style==='depot'
  const [accent,ink,gold]=livery[(seed>>>7)%livery.length]
  const wall=shells[(seed>>>11)%shells.length]
  const tone=diner?cream:depot?0xb4b2a7:wall
  shell(kit,p,tone,ink)
  if(depot)repairYard(site,kit,ink,accent)
  else{
    coping(kit,p,diner?accent:cream)
    mechanical(kit,-flip*b*.218,h+.268,p.v,min(2.456,d*.58))
    const radius=market?4.91:arcade?5.2:diner?3.334:4.24
    for(const [a,c] of [[-b*.5+.483,u-1.46],[u+1.46,b*.5-.483]]){
      const count=max(1,round((c-a)/radius)),pitch=(c-a)/count
      for(let i=0;i<count;i++){
        const x=a+(i+.5)*pitch
        const door=arcade&&i%3===2
        const tint=glass[(i*2+seed)%7]
        pane(x,door?1.452:1.691,f-.049,pitch-.209,door?2.705:2.193,.108,tint)
        trim(x,.548,f-.118,pitch-.11,.109,.253,cream)
        trim(x,door?1.452:1.688,f-.127,.087,door?2.701:2.191,.123,iron)
        trim(x,2.273,f-.113,pitch-.192,.063,.145,zinc)
        box(x-pitch*.5,1.465,f-.147,.192,2.942,.322,arcade?iron:accent)
        if(arcade){
          const colour=i%2?accent:ink
          box(x,3.083,f-.94,pitch-.058,.141,2.042,colour,0,-.224)
          trim(x,2.776,f-1.914,pitch-.078,.232,.123,colour)
          if(i%2)for(let j=-2;j<=2;j++)
            trim(x+j*pitch*.186,3.166,f-.94,pitch*.093,.052,2.051,cream,0,-.224)
        }else if(!diner&&(i+seed)%3===1)trim(x,2.26,f-.167,pitch*.744,.481,.055,0xb3a18a)
      }
    }
    if(!arcade){
      const shade=diner?2.886:market?2.125:1.414
      box(0,3.133,f-shade*.5,b+.42,.231,shade+.129,accent)
      box(0,3.122,f-shade-.041,b+.53,.112,.162,gold)
      for(let x=-b*.5+2.177;x<b*.5;x+=4.4)pane(x,3.002,f-.799,1.26,.049,.344,0xeec987)
    }
    if(diner){
      // A folded metal return, two horizontal bands and a projecting
      // blade mark the late-night counters seen from a side street.
      for(const s of sides){
        box(s*(b*.5+.618),3.13,p.v,1.54,.226,d+.182,accent)
        trim(s*(b*.5+1.345),3.13,p.v,.111,.122,d+.182,gold)
        trim(0,4.213+s*.154,f-.064,b,.119,.16,accent)
      }
      const x=-flip*b*.386
      box(x,h+.345,f-.316,.428,4.526,1.82,ink)
      for(let j=0;j<3;j++)trim(x,h+1.69-j*.47,f-.37,.562,.176,2.089,gold)
    }else if(market){
      const x=-flip*b*.21
      box(x,h*.75,f-.208,b*.42,h*.45,.437,tone)
      pane(x,h*.692,f-.445,b*.329,1.633,.07,0x466065)
      const n=ceil(b*.329/2.126)
      for(let i=0;i<=n;i++)trim(x+(i/n-.5)*b*.329,h*.692,f-.511,.127,1.726,.168,zinc)
      box(x,h*.834,f-.659,b*.379,.214,1.532,accent)
    }
  }
  entry({doorU:u,doorV:f},kit,{accent,side:ink})
  const tower=market||arcade
  const w=min(11.31,b*.294,max(6.27,site.name.length*.681))
  const plateY=depot?4.452:market?5.373:diner?3.923:4.107
  if(tower){
    const height=market?h+.92:h+.656
    box(u,(3.208+height)*.5,f-.223,w+.867,height-3.208,.48,accent)
    box(u,height+.09,f-.231,w+1.25,.214,.849,cream)
    if(market)box(u,3.572,f-1.52,w+1.593,.394,3.417,ink)
  }
  if(arcade||depot)box(u,2.959,f-.799,3.611,.18,1.73,ink)
  plate(kit,u,plateY,f-(tower?.49:diner?.185:0),w,market?1.438:diner?.955:1.097,ink)
  // Each side return looks into either a display, a diner or a workshop.
  for(const s of sides){
    const x=s*(b*.5+.052)
    pane(x,depot?4.391:1.691,p.v,.127,depot?1.036:2.193,d*.692,glass[(seed+1)%7])
    trim(x,depot?3.814:.55,p.v,.299,.116,d*.745,cream)
    const cuts=max(1,round(d/4.23))
    for(let i=0;i<cuts;i++)trim(x+s*.088,depot?4.382:1.671,p.v+d*.673*((i+.5)/cuts-.5),.126,depot?1.16:2.3,.088,iron)
  }
  box(-u,1.228,back+.057,1.704,2.462,.144,iron)
  trim(-u,2.583,back+.453,2.343,.164,1.093,accent)
  for(const s of sides)pane(s*b*.218,3.451,back+.052,b*.316,.79,.117,0x505953)
}

export { terraces, apartmentsAndOffice, repairYard, commercial }
