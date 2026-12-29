import * as T from 'three'

// Street lettering, drawn once with real type at about 280 texels a metre. The upper half of
// the sheet is enamel on steel (it chips black), the lower half is paper (it yellows).
const W=2048,H=1024,sans='"Helvetica Neue",Helvetica,Arial,sans-serif',serif='Didot,"Bodoni 72",Georgia,serif'
const slots={
  LUXEMBOURG:[4,4,1092,172],VAVIN:[4,184,632,192],METRO:[644,184,452,108],HOME:[644,300,452,108],SOINS:[4,384,632,118],BUS:[1104,4,256,256],
  route:[1104,268,424,68],plaque:[1104,344,424,150],secours:[1368,4,160,256],
  hours:[4,520,340,498],map:[352,520,648,498],opera:[1008,520,340,498],salon:[1356,520,340,498],notice:[1704,520,340,240],lost:[1704,768,340,250]
}
let sheet=null
function draw(){
  const canvas=document.createElement('canvas');canvas.width=W;canvas.height=H
  const c=canvas.getContext('2d'),blue='#14384e',cream='#f0e8d4',green='#1f5c50'
  const tile=(id,fill,fn)=>{
    const [x,y,w,h]=slots[id]
    c.save();c.beginPath();c.rect(x-3,y-3,w+6,h+6);c.clip();c.translate(x,y)
    c.fillStyle=fill;c.fillRect(-3,-3,w+6,h+6)
    c.textAlign='center';c.textBaseline='middle';c.lineJoin='round'
    fn(w,h);c.restore()
  }
  const word=(text,x,y,font,fill,max,space='0px')=>{c.font=font;c.fillStyle=fill;c.letterSpacing=space;c.fillText(text,x,y,max);c.letterSpacing='0px'}
  // Station plates: white capitals on blue enamel inside a fired white line.
  for(const [id,size,space] of [['LUXEMBOURG',118,'14px'],['VAVIN',132,'20px']])tile(id,blue,(w,h)=>{
    c.strokeStyle=cream;c.lineWidth=5;c.beginPath();c.roundRect(11,11,w-22,h-22,14);c.stroke()
    word(id,w/2+6,h/2+5,'700 '+size+'px '+sans,cream,w-70,space)
  })
  tile('METRO','#1c4a3e',(w,h)=>{
    c.strokeStyle='#d8c48a';c.lineWidth=4;c.beginPath();c.roundRect(8,8,w-16,h-16,10);c.stroke()
    word('MÉTRO',w/2+6,h/2+4,'700 74px '+serif,'#e8d9a6',w-50,'12px')
  })
  for(const [id,size] of [['HOME',76],['SOINS',84]])tile(id,green,(w,h)=>{
    c.strokeStyle=cream;c.lineWidth=5;c.strokeRect(9,9,w-18,h-18)
    word(id,w/2+(id==='SOINS'?44:4),h/2+4,'700 '+size+'px '+sans,cream,w-60,'10px')
    if(id==='SOINS'){c.fillStyle=cream;c.fillRect(66,h/2-9,54,18);c.fillRect(84,h/2-27,18,54)}
  })
  tile('BUS',green,(w,h)=>{
    c.strokeStyle=cream;c.lineWidth=17;c.beginPath();c.arc(w/2,h/2,w/2-13,0,7);c.stroke()
    word('BUS',w/2+2,h/2+4,'800 86px '+sans,cream,w-70,'2px')
  })
  tile('route',cream,(w,h)=>{
    for(const [i,[n,fill,ink]] of [['21','#b5432f','#fff'],['27','#6d4b85','#fff'],['38','#2b6a93','#fff'],['82','#c8963a','#1c1c1c'],['84','#3d7c52','#fff'],['89','#a6507b','#fff']].entries()){
      c.fillStyle=fill;c.beginPath();c.roundRect(9+i*68,8,62,h-16,7);c.fill()
      word(n,40+i*68,h/2+2,'700 38px '+sans,ink,56)
    }
  })
  tile('plaque','#1b3f78',(w,h)=>{
    c.strokeStyle='#e9e6da';c.lineWidth=5;c.strokeRect(8,8,w-16,h-16)
    c.strokeStyle='#2f6b46';c.lineWidth=5;c.strokeRect(3,3,w-6,h-6)
    word('6ᵉ Arrᵗ',w/2,38,'600 24px '+sans,'#f2efe4',w-60)
    word('RUE DE VAUGIRARD',w/2,92,'700 40px '+sans,'#f2efe4',w-40,'1px')
  })
  tile('secours','#efeadb',(w,h)=>{c.fillStyle='#a8231d';c.fillRect(w/2-20,38,40,124);c.fillRect(w/2-62,80,124,40);word('SECOURS',w/2,214,'700 28px '+sans,'#a8231d',w-16)})
  // Timetable: a heading, the stop, and rows of hours nobody will keep.
  tile('hours','#ece5d2',(w,h)=>{
    c.fillStyle='#1d4f63';c.fillRect(0,0,w,74)
    c.textAlign='left';word('38',16,40,'800 52px '+sans,'#f4ecd8',70);word('Porte d’Orléans',92,26,'600 23px '+sans,'#f4ecd8',230);word('Gare du Nord',92,54,'400 21px '+sans,'#d5e0dc',230)
    word('Luxembourg',16,102,'700 28px '+sans,'#22302f',300)
    c.textAlign='center'
    for(let r=0;r<17;r++){
      const y=134+r*19
      if(r%2){c.fillStyle='#ddd6c1';c.fillRect(8,y-9,w-16,19)}
      word(String(5+r).padStart(2,'0'),28,y+1,'700 14px '+sans,'#1d4f63',30)
      for(let k=0;k<8;k++)if((r*7+k*3)%11!==4)word(String((r*13+k*7+(k*k*r)%5)%60).padStart(2,'0'),70+k*33,y+1,'400 13px '+sans,'#333733',28)
    }
    c.fillStyle='#b13d2c';c.fillRect(8,464,w-16,26);word('SERVICE SUSPENDU',w/2,478,'700 17px '+sans,'#fff',w-30,'1px')
  })
  // Network map: the river, its islands, and the lines that crossed it.
  tile('map','#e9e4d3',(w,h)=>{
    c.fillStyle='#d3dcc0';for(const [x,y,a,b] of [[330,330,72,48],[70,190,58,44],[560,110,60,70],[210,400,44,30]]){c.beginPath();c.ellipse(x,y,a,b,.3,0,7);c.fill()}
    c.strokeStyle='#a9c6cf';c.lineWidth=26;c.lineCap='round';c.beginPath();c.moveTo(-10,330);c.bezierCurveTo(60,250,90,130,210,160);c.bezierCurveTo(330,190,400,250,470,270);c.bezierCurveTo(560,300,600,380,670,470);c.stroke()
    c.fillStyle='#e9e4d3';c.beginPath();c.ellipse(424,254,26,7,.4,0,7);c.fill()
    c.strokeStyle='#cbc4b0';c.lineWidth=2
    for(let i=0;i<34;i++){const a=i*2.4,x=w*(.5+.46*Math.sin(i*7.1)),y=h*(.5+.44*Math.cos(i*4.3));c.beginPath();c.moveTo(x-70*Math.cos(a),y-70*Math.sin(a));c.lineTo(x+70*Math.cos(a),y+70*Math.sin(a));c.stroke()}
    c.lineWidth=6
    for(const [i,col] of ['#b5432f','#6d4b85','#2b6a93','#c8963a','#3d7c52','#a6507b'].entries()){
      const p=[[20,60+i*70],[150+i*30,120+i*52],[330-i*8,300-i*26],[460+i*12,180+i*40],[630,90+i*62]]
      c.strokeStyle=col;c.beginPath();c.moveTo(...p[0]);for(const q of p.slice(1))c.lineTo(...q);c.stroke()
      for(const q of p){c.fillStyle='#fff';c.beginPath();c.arc(...q,6,0,7);c.fill();c.lineWidth=2.5;c.stroke();c.lineWidth=6}
    }
    c.fillStyle='#1d4f63';c.fillRect(0,0,w,40);c.textAlign='left';word('RÉSEAU DES AUTOBUS  ·  RIVE GAUCHE',14,22,'700 22px '+sans,'#f4ecd8',w-30,'1px')
    c.fillStyle='#a8231d';c.beginPath();c.arc(330,318,9,0,7);c.fill();word('Vous êtes ici',346,318,'700 17px '+sans,'#a8231d',140)
  })
  tile('opera','#7c1f27',(w,h)=>{
    c.fillStyle='#d6a24a';c.beginPath();c.arc(w/2,196,112,0,7);c.fill()
    c.fillStyle='#2a1418';c.beginPath();c.moveTo(w/2-26,310);c.quadraticCurveTo(w/2-60,210,w/2-6,140);c.arc(w/2+4,120,22,2.6,8.2);c.quadraticCurveTo(w/2+64,220,w/2+118,322);c.quadraticCurveTo(w/2+20,344,w/2-26,310);c.fill()
    word('LE CHANT',w/2,376,'700 54px '+serif,'#f2ddb0',w-30,'2px');word('DES TOITS',w/2,424,'700 48px '+serif,'#f2ddb0',w-30,'2px')
    word('Théâtre de l’Odéon  ·  20 h 30',w/2,466,'italic 400 19px '+serif,'#f2ddb0',w-30)
    word('RELÂCHE',w/2,40,'800 34px '+sans,'#f2ddb0',w-60,'8px')
  })
  tile('salon','#e6dcc2',(w,h)=>{
    for(const [x,y,a,b,col] of [[0,0,200,230,'#27506b'],[200,0,140,150,'#c9572f'],[200,150,140,80,'#e3b044'],[0,230,120,110,'#2f6b5a'],[120,230,220,110,'#1f2a33']]){c.fillStyle=col;c.fillRect(x,y,a,b)}
    c.fillStyle='#e6dcc2';c.beginPath();c.arc(118,124,64,0,7);c.fill();c.fillStyle='#1f2a33';c.beginPath();c.moveTo(214,330);c.lineTo(262,170);c.lineTo(318,330);c.fill()
    word('SALON',w/2,384,'800 66px '+sans,'#1f2a33',w-40,'4px');word('D’AUTOMNE',w/2,430,'300 38px '+sans,'#1f2a33',w-40,'5px');word('Grand Palais  ·  12 oct. – 30 nov.',w/2,470,'400 17px '+sans,'#1f2a33',w-40)
  })
  tile('notice','#efe9d9',(w,h)=>{
    c.fillStyle='#a8231d';c.fillRect(0,0,w,54);word('ÉVACUATION',w/2,29,'800 34px '+sans,'#fff',w-30,'3px')
    word('RASSEMBLEMENT ICI',w/2,88,'700 24px '+sans,'#1e1e1c',w-30);c.textAlign='left'
    for(const [i,t] of ['Un seul bagage par personne.','Gardez les enfants par la main.','Suivez les gilets jaunes.','Prochain départ :'].entries())word(t,20,124+i*24,'400 17px '+sans,'#2a2a27',w-40)
    word('17 h 40',182,197,'700 24px "Bradley Hand","Comic Sans MS",cursive','#1c3b6b',140)
    c.fillStyle='#1e1e1c';c.fillRect(20,218,w-40,2)
  })
  tile('lost','#f1eee2',(w,h)=>{
    word('PERDU',w/2,32,'800 40px '+sans,'#1e1e1c',w-30,'6px')
    c.fillStyle='#b9b2a3';c.fillRect(24,60,122,146);c.fillStyle='#6a5b4d';c.beginPath();c.arc(85,116,30,0,7);c.fill();c.fillStyle='#4a4f57';c.beginPath();c.ellipse(85,190,46,36,0,Math.PI,0);c.fill();c.fillStyle='#33271f';c.beginPath();c.arc(85,104,31,Math.PI,0);c.fill()
    c.textAlign='left';for(const [i,t] of ['Lucie, 7 ans','manteau rouge','vue près de','la fontaine'].entries())word(t,160,82+i*28,'400 21px "Bradley Hand","Comic Sans MS",cursive','#1c3b6b',170)
    word('01 43 26 —',160,206,'700 20px '+sans,'#1e1e1c',160)
  })
  const t=new T.CanvasTexture(canvas)
  t.colorSpace=T.SRGBColorSpace;t.anisotropy=8;t.name='Props · lettering'
  return t
}
export const lettering=()=>sheet??=typeof document==='undefined'||!document.createElement('canvas').getContext?new T.DataTexture(new Uint8Array([90,90,90,255]),1,1):draw()
// A flat sign face showing one slot of the sheet, facing +Z. round: a disc.
export function face(id,w,h,round=false){
  const g=round?new T.CircleGeometry(w/2,40):new T.PlaneGeometry(w,h),uv=g.attributes.uv,[x,y,a,b]=slots[id]
  for(let i=0;i<uv.count;i++)uv.setXY(i,(x+uv.getX(i)*a)/W,1-(y+(1-uv.getY(i))*b)/H)
  return g
}
