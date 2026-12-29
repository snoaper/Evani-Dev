// The southern gate of the Normandie dock at St Nazaire: a hollow steel caisson,
// 51 m long and 11 m thick, that slides across the entrance between two stone
// quays (https://en.wikipedia.org/wiki/Louis_Joubert_Lock). The quays, the
// winding house and the pump house are outlines after the reports of the raid,
// not a survey. X runs along the gate, positive Y is the seaward side.
const steel=[.196,.207,.205,.71,.31],rib=[.151,.16,.158,.76,.28],rust=[.247,.158,.101,.83,.12];
const stone=[.176,.168,.147,.93,.004],coping=[.231,.223,.198,.91,.004],damp=[.081,.089,.068,.62,.01];
const brick=[.171,.098,.074,.92,.004],slate=[.106,.112,.121,.63,.02],timber=[.137,.103,.071,.9,.005];
const pane=[.043,.052,.061,.22,.1],iron=[.071,.075,.077,.58,.44];
const QUAY=4.7,GATE=4.3,HALF=25.7;

export function lockGate(b){
  const half=b.length*.5,depth=172;
  // Caisson. Its skin is stiffened by girders, and a roadway runs along the top.
  b.box(0,0,(GATE-9)*.5,2*HALF,11,GATE+9,steel);
  b.box(0,0,GATE+.16,2*HALF,10.2,.34,rib,timber);
  if(!b.low){
    for(let i=0;i<=16;i++){
      const x=-HALF+.6+i*(2*HALF-1.2)/16;
      b.box(x,5.62,(GATE-1.2)*.5,.34,.36,GATE+1.2,rib);
    }
    for(const z of [.55,2.2,3.75])b.box(0,5.66,z,2*HALF,.42,.26,z<1?rust:rib);
    for(const y of [-4.8,4.8])b.rail([[-HALF+.4,y,GATE+.33],[HALF-.4,y,GATE+.33]],1.06);
  }
  // Quays on both sides, open to the dock behind the gate.
  for(const s of [-1,1]){
    const inner=s*(HALF+.4),outer=s*half,x=(inner+outer)*.5,w=Math.abs(outer-inner);
    b.box(x,-depth*.5+13,(QUAY-10)*.5,w,depth,QUAY+10,stone);
    b.box(x,-depth*.5+13,QUAY+.14,w+.5,depth+.5,.32,coping,coping,.2);
    if(b.low)continue;
    b.box(x,13.06,.35,w,.18,1.7,damp);
    // Timber fenders, bollards and a ladder on the face towards the river.
    for(let i=0;i<7;i++){
      const q=inner+s*(1.6+i*(w-3)/6);
      b.box(q,13.3,(QUAY-2.4)*.5,.52,.5,QUAY+2,timber);
      if(i%3===1){
        b.post(q,11.4,QUAY+.28,.62,.29,iron,.24,b.hi?10:6,true);
        b.post(q,11.4,QUAY+.86,.16,.42,iron,.38,b.hi?10:6,true);
      }
    }
    for(const dx of [-.24,.24])b.post(inner+s*9+dx,13.62,-1.4,QUAY+2.2,.04,iron);
    for(let i=0;i<14;i++)b.rod([inner+s*9-.24,13.62,-1.1+i*.43],[inner+s*9+.24,13.62,-1.1+i*.43],.028,iron);
    // Quay lamps, dark in wartime.
    for(const q of [6,w-5]){
      b.post(inner+s*q,8.6,QUAY+.28,6.1,.11,iron,.07);
      b.rod([inner+s*q,8.6,QUAY+6.3],[inner+s*q,10,QUAY+6.5],.06,iron);
      b.box(inner+s*q,10.1,QUAY+6.42,.34,.5,.2,iron);
    }
  }
  // Winding house on the western side, pump house on the eastern.
  house(b,-(HALF+11),-7,13,9.4,5.6,3);
  house(b,HALF+12.5,-6.4,17,10.6,8.2,4);
  // Sheds along the sides of the dock.
  house(b,-(HALF+15),-52,19,12,6.4,4);house(b,-(HALF+13),-118,15,24,7.2,3);
  house(b,HALF+15,-64,20,30,7.6,4);house(b,HALF+16,-128,16,18,5.4,3);
  if(b.low)return;
  b.box(HALF+17.4,-6.4,QUAY+13.2,1.7,1.7,5.4,brick,slate,.1);
  // The gear that hauls the caisson into its camber.
  for(const y of [-1.5,1.5])b.rod([-(HALF+5),y,QUAY+.7],[-HALF+4,y,GATE+.62],.09,iron);
  b.rod([-(HALF+5.2),-2.4,QUAY+1.1],[-(HALF+5.2),2.4,QUAY+1.1],.62,rust,.62,b.hi?14:8,true);
}
function house(b,x,y,l,w,h,windows){
  const z=QUAY+.28,ridge=z+h+w*.27;
  b.box(x,y,z+h*.5,l,w,h,brick);
  const a=l*.5+.35,c=w*.5+.4;
  for(const s of [-1,1]){
    const roof=[[x-a,y+s*c,z+h-.06],[x+a,y+s*c,z+h-.06],[x+a,y,ridge],[x-a,y,ridge]];
    b.face(s>0?roof:roof.reverse(),slate);
    const gable=[[x+s*l*.5,y-w*.5,z+h],[x+s*l*.5,y+w*.5,z+h],[x+s*l*.5,y,ridge-.1]];
    b.face(s>0?gable:gable.reverse(),brick);
    if(b.low)continue;
    for(let i=0;i<windows;i++){
      const q=x-l*.5+l*(i+.5)/windows;
      b.box(q,y+s*(w*.5+.03),z+h*.58,1.5,.12,h*.36,pane);
      b.box(q,y+s*(w*.5+.07),z+h*.58,.1,.12,h*.36,stone);
      b.box(q,y+s*(w*.5+.08),z+h*.375,1.8,.2,.16,stone);
    }
  }
  b.box(x+l*.5+.04,y,z+1.25,.12,2.1,2.5,timber);
}
