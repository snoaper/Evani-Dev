import * as T from 'three'

const {PI,cos,sin}=Math

const paper=0xffefd4,ink=0x232337,brass=0xeab253,ruby=0xb52636,jade=0x206260

function clutch({box,disc}){
  box(0x651528,0,.089,0,.328,.178,.088,0,.024)
  box(ruby,0,.089,.003,.321,.175,.091,0,.021)
  box(0xd63d46,0,.126,.044,.319,.089,.021,0,.012)
  box(brass,0,.085,.057,.293,.005,.003)
  box(0x70182e,0,.182,0,.294,.011,.047,0,.005)
  for(const s of [-1,1]){
    disc(0x693324,s*.074,.091,.058,.017,.006)
    disc(brass,s*.074,.091,.062,.014,.005)
    disc(0xffeac5,s*.074,.094,.065,.006)
    box(brass,s*.151,.123,.052,.003,.063,.003)
  }
  for(let i=-8;i<=8;i++)box(0xffaba0,i*.016,.029,.049,.008,.0015,.002)
}

function print({box,disc,add}){
  box(paper,0,0,0,.178,.205,.004)
  box(0x2b4963,0,.012,.002,.157,.153,.002)
  box(0xe99356,0,-.023,.003,.157,.072,.001)
  for(let i=0;i<7;i++){
    const height=.029+i%4*.011
    box(ink,(i-3)*.022,-.062+height*.5,.004,.021,height,.001)
  }
  for(let i=0;i<6;i++)box(paper,.021,.043,.005,.069,.001,.001,i*PI/6)
  add(new T.TorusGeometry(.036,.0024,4,24),0xffd581,.021,.043,.005)
  for(const s of [-1,1]){
    const x=s*.027
    box(s<0?jade:ruby,x,-.044,.007,.055,.039,.003,-s*.11)
    disc(ink,x,-.008,.008,.025)
    disc(s<0?0xc48051:0xf1bb8e,x,-.014,.01,.019)
  }
  box(0xc4a77b,0,.099,.009,.072,.019,.008,.066)
}

function stamp(box,x,y,z,number){
  const bars=['abcdef','bc','abdeg','abcdg','bcfg','acdfg','acdefg']
  const parts=[[0,1,0],[.5,.5,1],[.5,-.5,1],[0,-1,0],[-.5,-.5,1],[-.5,.5,1],[0,0,0]]
  for(const letter of bars[number]){
    const [u,v,vertical]=parts[letter.charCodeAt(0)-97]
    box(ink,x+u*.018,y+v*.018,z,vertical?.004:.019,vertical?.018:.004,.001)
  }
}

function ledge({box,disc}){
  box(jade,0,-.076,0,1.04,.19,.075,0,.012)
  box(0xc9854d,0,.025,.072,1.12,.061,.271,0,.018)
  box(0xe0d8c3,0,.062,.072,1.122,.022,.273)
  box(brass,0,.042,.21,1.091,.033,.006)
  for(const s of [-1,1]){
    const x=s*.147
    box(ink,x,.186,.021,.205,.232,.036)
    box(paper,x,.177,.044,.176,.195,.008)
    box(ruby,x,.248,.05,.134,.009,.002)
    box(brass,x,.274,.056,.072,.02,.017)
    stamp(box,x-.047,.204,.049,4)
    stamp(box,x+.009,.204,.049,s<0?0:3)
    stamp(box,x+.044,.204,.049,s<0?6:0)
    for(const k of [-1,1])disc(ink,x-.02,.204+k*.009,.049,.003)
    for(let i=0;i<4;i++)box(0x916551,x,.16-.018*i,.049,i===2?.068:.124,.004,.002)
  }
}

function intercom({box,disc}){
  box(ink,0,0,0,.171,.258,.059,0,.009)
  box(brass,0,0,.031,.157,.246,.006)
  box(jade,0,0,.037,.14,.227,.007)
  for(let i=0;i<5;i++)box(ink,0,.083-.017*i,.042,.101,.008,.004)
  for(const x of [-.033,.033]){
    disc(brass,x,-.046,.046,.024,.01)
    disc(paper,x,-.046,.055,.016,.01)
    disc(paper,x-.006,-.089,.042,.005)
    if(x>0)disc(paper,x+.006,-.089,.042,.005)
  }
}

function mask({add,box},smile){
  const hue=smile?0xffba32:0x3894bf
  const shell=new T.SphereGeometry(1,14,8,0,PI).scale(.21,.265,.08)
  add(shell,hue,0,0,0)
  for(const s of [-1,1]){
    const eye=new T.CircleGeometry(1,10).scale(.046,.021,1)
    add(eye,ink,s*.078,.051,.078,s*(smile?-.21:.21))
    box(ink,s*.081,.105,.071,.091,.014,.01,s*(smile?.19:-.36))
  }
  // The missing tooth and tear are Kit's two clues, cut into the mouth
  // or moulded below one eye, both readable against the glazed plaster.
  const lips=new T.Shape()
  lips.moveTo(-.116,0)
  lips.quadraticCurveTo(0,-.076,.116,0)
  lips.quadraticCurveTo(0,-.168,-.116,0)
  add(new T.ShapeGeometry(lips,7),ink,0,smile?-.057:-.132,.078,smile?0:PI)
  if(smile){
    for(const s of [-1,1])box(paper,s*.031,-.107,.081,.035,.025,.004,s*.11)
  }else{
    const drop=new T.Shape()
    drop.moveTo(0,.043)
    drop.quadraticCurveTo(.044,-.025,0,-.031)
    drop.quadraticCurveTo(-.044,-.025,0,.043)
    add(new T.ShapeGeometry(drop,6),paper,.098,-.025,.077)
  }
}

function foldedPlane({add,disc},blue){
  // Creased display ticket with a raised centre fold and upturned wingtips.
  const tone=blue?0x2586d5:0xf06722,shade=blue?0x134792:0xaf3518
  function facet(c,a,b,d){
    const g=new T.BufferGeometry().setFromPoints([a,b,d].map(p=>new T.Vector3(...p)))
    g.computeVertexNormals()
    add(g,c,0,0,0,.33)
  }
  const tip=[.352,0,.013],spine=[-.24,0,.087]
  for(const s of [-1,1]){
    const inner=[-.2,s*.055,.002],outer=[-.307,s*.192,.002],lip=[-.305,s*.219,.041]
    const wing=(c,a,b)=>s>0?facet(c,tip,b,a):facet(c,tip,a,b)
    wing(shade,spine,inner)
    wing(tone,inner,outer)
    wing(paper,outer,lip)
  }
  disc(brass,.095,.034,.059,.017,.024)
}

export { clutch, print, stamp, ledge, intercom, mask, foldedPlane }
