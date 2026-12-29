// Carved stone, zinc and joinery for the near Paris fronts. A profile is swept
// round an opening with true mitres, so a surround is one continuous moulding
// instead of a stack of boxes. Everything here is authored in metres.
import * as T from 'three'
import {opening,bayMetres as X,storeyMetres as Y} from './haussmann.js'

// Surface codes read by the trim shader: 1 stone, 2 louvred leaf, 5 joinery,
// 12 wrought iron, 17 zinc, 18 fired clay, 19 window glass.
export const STONE=1,LEAF=2,WOOD=5,IRON=12,ZINC=17,CLAY=18,GLASS=19

function carver(sx=X,sy=Y){
  const pos=[],nor=[],rgb=[],shift=[],ix=[],tint=new T.Color(1,1,1)
  let code=STONE
  function vertex(p,n,tone){
    pos.push(p[0]/sx,p[1]/sy,p[2])
    // A covector takes the opposite scale, so instancing restores it exactly.
    const a=n[0]*sx,b=n[1]*sy,c=n[2],l=Math.hypot(a,b,c)||1
    nor.push(a/l,b/l,c/l)
    rgb.push(tint.r*tone,tint.g*tone,tint.b*tone);shift.push(0,0,0,code)
  }
  const cross=(a,b,c)=>[(b[1]-a[1])*(c[2]-a[2])-(b[2]-a[2])*(c[1]-a[1]),(b[2]-a[2])*(c[0]-a[0])-(b[0]-a[0])*(c[2]-a[2]),(b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0])]
  function face(points,normals,tones){
    const k=pos.length/3,n=normals[0],c=cross(points[0],points[1],points[2])
    points.forEach((p,i)=>vertex(p,normals[i]??n,tones[i]??tones[0]))
    const out=c[0]*n[0]+c[1]*n[1]+c[2]*n[2]>0
    for(let i=2;i<points.length;i++)out?ix.push(k,k+i-1,k+i):ix.push(k,k+i,k+i-1)
  }
  // Profile rows are [outward, depth, tone]. Shallow turns share a normal, so
  // a cyma catches the light as a curve and an arris stays crisp.
  function normals(profile,limit=.72){
    const seg=profile.slice(1).map(([o,z],k)=>{const d=o-profile[k][0],e=z-profile[k][1],l=Math.hypot(d,e)||1;return [-e/l,d/l]})
    return seg.map((n,k)=>[k&&seg[k-1][0]*n[0]+seg[k-1][1]*n[1]>limit?seg[k-1]:null,k+1<seg.length&&seg[k+1][0]*n[0]+seg[k+1][1]*n[1]>limit?seg[k+1]:null].map(m=>{
      if(!m)return n
      const a=n[0]+m[0],b=n[1]+m[1],l=Math.hypot(a,b);return [a/l,b/l]
    }))
  }
  function sweep(path,profile,limit){
    const N=normals(profile,limit),dir=path.slice(1).map((p,i)=>{const a=p[0]-path[i][0],b=p[1]-path[i][1],l=Math.hypot(a,b);return [-b/l,a/l]})
    const mitre=path.map((_,i)=>{
      const a=dir[i-1]??dir[i],b=dir[i]??a,k=1+a[0]*b[0]+a[1]*b[1]
      return [(a[0]+b[0])/k,(a[1]+b[1])/k]
    })
    const at=(i,k)=>[path[i][0]+mitre[i][0]*profile[k][0],path[i][1]+mitre[i][1]*profile[k][0],profile[k][1]]
    for(let i=0;i<dir.length;i++)for(let k=0;k<N.length;k++){
      const [a,b]=N[k].map(n=>[dir[i][0]*n[0],dir[i][1]*n[0],n[1]]),s=profile[k][2]??1,t=profile[k+1][2]??1
      face([at(i,k),at(i+1,k),at(i+1,k+1),at(i,k+1)],[a,a,b,b],[s,s,t,t])
    }
  }
  // A straight run along the wall. Rows are [height, depth, tone].
  function bar(x0,x1,profile,y=0,ends=true){
    const rows=profile.map(([h,...r])=>[h+y,...r])
    sweep([[x0,0],[x1,0]],rows)
    if(!ends)return
    const outline=rows.map(r=>new T.Vector2(r[0],r[1])),back=Math.min(...rows.map(r=>r[1]),-.01)
    if(rows.at(-1)[1]>back+.001)outline.push(new T.Vector2(rows.at(-1)[0],back))
    if(rows[0][1]>back+.001)outline.push(new T.Vector2(rows[0][0],back))
    for(const tri of T.ShapeUtils.triangulateShape(outline,[]))for(const [x,s] of [[x0,-1],[x1,1]])
      face(tri.map(i=>[x,outline[i].x,outline[i].y]),[[s,0,0]],[.9])
  }
  // Five faces of a block. The back is always against something.
  function block(x,y,z,w,h,d,tone=1,back=false){
    const a=x-w/2,b=x+w/2,c=y-h/2,e=y+h/2,f=z-d/2,g=z+d/2
    face([[a,c,g],[b,c,g],[b,e,g],[a,e,g]],[[0,0,1]],[tone])
    face([[a,c,f],[a,c,g],[a,e,g],[a,e,f]],[[-1,0,0]],[tone*.94]);face([[b,c,f],[b,c,g],[b,e,g],[b,e,f]],[[1,0,0]],[tone*.94])
    face([[a,e,f],[b,e,f],[b,e,g],[a,e,g]],[[0,1,0]],[tone]);face([[a,c,f],[b,c,f],[b,c,g],[a,c,g]],[[0,-1,0]],[tone*.72])
    if(back)face([[a,c,f],[b,c,f],[b,e,f],[a,e,f]],[[0,0,-1]],[tone])
  }
  function barrel(x,y0,y1,z,r0,r1,sides=9,tone=1,cap=true){
    const ring=(r,y)=>Array.from({length:sides+1},(_,i)=>{const a=i/sides*Math.PI*2;return [x+r*Math.sin(a),y,z+r*Math.cos(a)]})
    const lo=ring(r0,y0),hi=ring(r1,y1)
    for(let i=0;i<sides;i++){
      const n=[i,i+1].map(j=>{const a=j/sides*Math.PI*2;return [Math.sin(a),0,Math.cos(a)]})
      face([lo[i],lo[i+1],hi[i+1],hi[i]],[n[0],n[1],n[1],n[0]],[tone*.9,tone*.9,tone,tone])
    }
    if(cap)face(hi.slice(0,-1),[[0,1,0]],[tone*.3])
  }
  function finish(){
    const g=new T.BufferGeometry()
    for(const [k,v,n] of [['position',pos,3],['normal',nor,3],['color',rgb,3],['reliefShift',shift,4]])g.setAttribute(k,new T.Float32BufferAttribute(v,n))
    g.setAttribute('faJoin',new T.BufferAttribute(new Float32Array(pos.length),3))
    g.setAttribute('uv',new T.BufferAttribute(new Float32Array(pos.length/3*2),2))
    g.setIndex(ix);g.computeBoundingSphere()
    return g
  }
  const use=(c,hex=0xffffff)=>{code=c;tint.set(hex);return api}
  const api={sweep,bar,block,barrel,face,use,finish}
  return api
}
const half=opening.half*X,head=opening.head*Y,sill=opening.sill*Y
const around=[[-half,sill-.02],[-half,head],[half,head],[half,sill-.02]]
// Reveal edge, two fascias, a cyma and an outer fillet.
const architrave=[[0,-.03,.66],[0,.052,.93],[.011,.063],[.066,.063,.98],[.07,.05,.7],[.076,.079,.95],[.118,.081],[.13,.092,.93],[.144,.108],[.16,.112],[.17,.1,.9],[.173,-.012,.6]]
const drip=[[-.155,-.012,.5],[-.15,.045,.62],[-.112,.062,.72],[-.09,.115,.66],[-.082,.178,.7],[-.068,.206,.93],[-.018,.218],[-.004,.212,1.04],[0,-.04,.9]]
const reeded=[[-.15,-.01,.6],[-.143,.036,.86],[-.1,.043],[-.09,.058,.95],[-.05,.066],[-.034,.061,1.03],[-.03,-.01,.85]]
const swell=[[-.3,.012,.6],[-.285,.06,.84],[-.235,.088],[-.19,.076,.86],[-.158,.1,.8],[-.13,.168,.78],[-.112,.176,.6]]

export function stoneWindow(){
  const c=carver()
  c.sweep(around,architrave)
  const wide=half+.215
  c.bar(-wide,wide,drip,sill)
  for(const s of [-1,1]){
    c.bar(s*(half+.085)-.055,s*(half+.085)+.055,swell,sill)
    // The course that ties the sills together, one half on each side.
    c.bar(s<0?-X/2:wide,s<0?-wide:X/2,reeded,sill,false)
  }
  // Agrafe: a small waisted keystone laid over the head moulding.
  c.bar(-.082,.082,[[-.035,.05,.6],[-.028,.112,.86],[.03,.15],[.09,.136,.96],[.15,.147],[.2,.182],[.235,.178,1.04],[.245,-.01,.8]],head)
  return c.finish()
}
// The same outline for rows too far off to show a cyma.
export function reveal(){
  const c=carver()
  c.sweep(around,[[0,-.02,.62],[0,.06,.95],[.078,.08],[.165,.11],[.173,-.012,.6]],2)
  c.bar(-half-.215,half+.215,[[-.15,-.012,.5],[-.08,.17,.68],[-.068,.216,.95],[0,.212,1.03],[0,-.03,.9]],sill,false)
  return c.finish()
}
const crown=[[0,.02,.55],[.004,.066,.72],[.032,.078,.9],[.052,.118,.72],[.062,.192,.66],[.078,.212,.94],[.118,.216],[.132,.236,.96],[.158,.246],[.172,.232,1.05],[.19,-.01,.95]]
const console_=[[-.34,.02,.6],[-.325,.058,.8],[-.27,.082,.96],[-.22,.07,.88],[-.15,.078,.9],[-.07,.13,.95],[-.02,.168,.8],[0,.17,.6]]
const lift=head+.265
export function hood(){
  const c=carver()
  c.bar(-half-.05,half+.05,[[.17,.03,.8],[.262,.03,.62]],head,false)
  c.bar(-half-.31,half+.31,crown,lift)
  for(const s of [-1,1])c.bar(s*(half+.2)-.066,s*(half+.2)+.066,console_,lift)
  return c.finish()
}
export function pediment(round=false){
  const c=carver(),w=half+.31,rise=round?.27:.36
  c.bar(-half-.05,half+.05,[[.17,.03,.8],[.262,.03,.62]],head,false)
  c.bar(-w,w,crown.slice(0,7).concat([[.12,.05,.8]]),lift)
  for(const s of [-1,1])c.bar(s*(half+.2)-.066,s*(half+.2)+.066,console_,lift)
  const top=x=>lift+.1+(round?rise*Math.sqrt(Math.max(0,1-(x/w)**2*.93))-.07:rise*(1-Math.abs(x)/w))
  const line=round?Array.from({length:11},(_,i)=>{const x=-w+i/10*2*w;return [x,top(x)]}):[[-w,top(-w)],[0,top(0)],[w,top(w)]]
  c.sweep(line,[[-.012,.06,.55],[.008,.15,.62],[.026,.19,.8],[.07,.2],[.092,.238],[.12,.25],[.134,.236,1.05],[.15,-.01,.95]])
  const field=line.map(([x,y])=>[x,y,.055]);field.push([w,lift+.1,.055],[-w,lift+.1,.055])
  c.face(field,[[0,0,1]],[.8])
  c.bar(-.17,.17,[[.13,.05,.6],[.15,.11,.9],[.2,.125],[.26,.115,.96],[.29,.05,.8]],lift)
  return c.finish()
}
const deck=.517
const ledge=[[-.137,-.01,.42],[-.137,.55,.5],[-.128,.62,.6],[-.108,.668,.86],[-.08,.7,.8],[-.066,.768,.74],[-.052,.788,.96],[-.014,.798],[-.002,.79,1.05],[0,.73,1],[0,-.01,.78]]
const volute=[[-.71,0,.6],[-.695,.07,.85],[-.65,.118],[-.59,.132],[-.54,.112,.86],[-.5,.1,.76],[-.44,.128,.86],[-.36,.2,.95],[-.28,.34],[-.23,.48],[-.2,.575],[-.175,.612],[-.15,.6,.8],[-.137,.52,.5]]
function balustrade(c,posts){
  c.use(IRON,0x26282b)
  c.bar(-X/2,X/2,[[.868,.756,.6],[.872,.79,.9],[.893,.803],[.912,.79,1.15],[.916,.758,1.1],[.9,.744,.8]],deck,false)
  for(const y of [.13,.8])c.bar(-X/2,X/2,[[y-.014,.768,.6],[y-.014,.788,.8],[y+.012,.788],[y+.012,.768,1.1]],deck,false)
  for(const x of posts)c.block(x*X,deck+.44,.774,.026,.87,.026,1,true)
}
export function balcon(){
  const c=carver()
  c.bar(-X/2,X/2,ledge,deck,false)
  for(const s of [-1,1])c.bar(s*.965-.082,s*.965+.082,volute,deck)
  balustrade(c,[-.5,-.1667,.1667])
  return c.finish()
}
export function farBalcony(){
  const c=carver()
  c.bar(-X/2,X/2,[[-.137,-.01,.42],[-.137,.6,.5],[-.06,.77,.8],[0,.795],[0,-.01,.8]],deck,false)
  for(const s of [-1,1])c.bar(s*.965-.082,s*.965+.082,[[-.7,0,.7],[-.6,.13],[-.34,.21,.9],[-.137,.6,.7]],deck,false)
  balustrade(c,[-.5])
  return c.finish()
}
// Runs of unit length, scaled along the wall by the instance.
export function cornice(){
  const c=carver(1,1)
  c.bar(-.5,.5,[[-.4,-.012,.6],[-.394,.045,.85],[-.342,.056],[-.325,.032,.8],[-.2,.032,.8],[-.182,.075,.66],[-.15,.112,.8],[-.138,.13,.62],[-.13,.36,.5],[-.12,.42,.62],[-.108,.436,.95],[-.036,.44],[-.02,.462,.9],[.012,.5,.98],[.036,.55],[.052,.56,1.04]])
  c.use(ZINC,0xa9b0b4).bar(-.5,.5,[[.05,.5,.6],[.056,.566,.8],[.088,.592],[.134,.594],[.15,.58,1.1],[.142,.54,.7],[.1,.4,.62],[.115,-.06,.8]])
  return c.finish()
}
export function modillion(){
  const c=carver(X,1),n=5
  for(let i=0;i<n;i++){
    const x=((i+.5)/n-.5)*X
    c.bar(x-.07,x+.07,[[-.262,.03,.66],[-.25,.09,.88],[-.214,.112,.96],[-.18,.16,.86],[-.158,.27,.92],[-.145,.345],[-.13,.35,.7]])
  }
  return c.finish()
}
export function band(){
  const c=carver(1,1)
  c.bar(-.5,.5,[[-.135,-.012,.5],[-.128,.04,.72],[-.08,.05,.92],[-.06,.09,.78],[-.04,.118,.9],[.026,.126],[.04,.15,.94],[.07,.156],[.084,.144,1.05],[.1,-.012,.9]])
  return c.finish()
}
// Half the width of the opening, as a folded leaf really is. The slats are cut
// by the trim shader, which can thin them out with distance.
export const leafHalf=.0985
export function louver(){
  const c=carver().use(LEAF),w=leafHalf*X,lo=sill+.01,hi=head-.012,h=hi-lo,y=(lo+hi)/2
  c.block(0,y,.047,w*2,h,.034)
  for(const s of [-1,1])c.block(s*(w-.026),y,.062,.052,h,.03)
  for(const v of [lo+.045,lo+h*.42,hi-.036])c.block(0,v,.0615,w*2-.1,v<lo+.1?.09:.07,.028)
  return c.finish()
}
// Heights in the pitch of the roof, depth in units of 1.53 m.
export function dormer(){
  const Z=1.53,H=3.7,c=carver(X,H),w=.56,lo=.42,hi=2.05,d=z=>z/Z
  const quad=(p,n,t)=>c.face(p.map(([x,y,z])=>[x,y,d(z)]),[n],t)
  // Zinc cheeks and a bowed lead roof.
  c.use(ZINC,0xa3aaae)
  for(const s of [-1,1])quad([[s*w,lo-.2,-1.1],[s*w,lo-.2,.36],[s*w,hi,.36],[s*w,hi,-1.1]],[s,0,0],[.74,.86,.95,.8])
  const bow=Array.from({length:7},(_,i)=>{const a=(i/6-.5)*1.5;return [Math.sin(a)*(w+.12)/Math.sin(.75),hi+.02+(Math.cos(a)-Math.cos(.75))*.62,a]})
  for(let i=0;i<6;i++){
    const [x,y,a]=bow[i],[u,v,b]=bow[i+1]
    c.face([[x,y,d(-1.2)],[u,v,d(-1.2)],[u,v,d(.5)],[x,y,d(.5)]],[[Math.sin(a),Math.cos(a),0],[Math.sin(b),Math.cos(b),0],[Math.sin(b),Math.cos(b),0],[Math.sin(a),Math.cos(a),0]],[.8,.8,1,1])
    c.face([[x,y,d(.5)],[u,v,d(.5)],[u,v-.075,d(.5)],[x,y-.075,d(.5)]],[[0,0,1]],[1.04])
  }
  // Painted timber front with the sash well behind it.
  c.use(WOOD,0xc9c5b8)
  const front=[[0,d(.2),.5],[0,d(.385),.9],[.02,d(.4)],[.09,d(.4)],[.11,d(.43),.95],[.135,d(.43)],[.14,d(.3),.7]]
  c.sweep([[-w+.13,lo],[-w+.13,hi-.16],[w-.13,hi-.16],[w-.13,lo]],front)
  c.face([...bow.map(([x,y])=>[x*.97,y-.06,d(.385)]),[w,hi-.06,d(.385)],[-w,hi-.06,d(.385)]],[[0,0,1]],[.92])
  c.bar(-w-.05,w+.05,[[-.11,d(.3),.5],[-.1,d(.44),.8],[-.02,d(.47)],[0,d(.46),1.05],[0,d(.2),.8]],lo)
  c.block(0,(lo+hi-.16)/2,d(.245),.07,hi-.16-lo,d(.05))
  for(const v of [.36,.68])c.block(0,lo+(hi-.16-lo)*v,d(.24),w*2-.26,.032,d(.035))
  c.use(GLASS,0x121a20)
  quad([[-w+.12,lo,.215],[w-.12,lo,.215],[w-.12,hi-.15,.215],[-w+.12,hi-.15,.215]],[0,0,1],[1])
  return c.finish()
}
// A carriage door: two panelled leaves with glazed heads behind iron.
export function door(){
  const c=carver().use(WOOD),top=2.5,w=1.02
  c.block(0,top/2+.03,.02,w*2,top,.05,.62)
  for(const s of [-1,1]){
    const x=s*.51
    c.block(x,top/2+.03,.05,.94,top-.02,.03,.9)
    // Raised and fielded panels.
    for(const [y,h] of [[.42,.5],[1.02,.46]]){
      const a=x-.33,b=x+.33,l=y-h/2,u=y+h/2
      c.sweep([[a,l],[a,u],[b,u],[b,l],[a,l]],[[-.05,.066,.55],[-.036,.092],[-.018,.088,.95],[0,.066,.7]])
      c.block(x,y,.072,.5,h-.16,.026)
    }
    c.use(GLASS,0x10161b);c.face([[x-.31,1.36,.068],[x+.31,1.36,.068],[x+.31,2.36,.068],[x-.31,2.36,.068]],[[0,0,1]],[1])
    c.use(IRON,0x24262a)
    for(let i=-2;i<=2;i++)c.block(x+i*.115,1.86,.085,.016,1,.016,1)
    for(const y of [1.5,1.86,2.22])c.block(x,y,.087,.6,.018,.016,1)
    c.use(WOOD)
    c.sweep([[x-.31,1.36],[x-.31,2.36],[x+.31,2.36],[x+.31,1.36],[x-.31,1.36]],[[0,.066,.6],[.006,.096],[.034,.096],[.045,.064,.7]])
    c.use(IRON,0xa8854a);c.block(s*.1,1.2,.1,.03,.3,.045,1);c.use(WOOD)
  }
  c.block(0,top/2+.03,.074,.075,top-.02,.05,1.04)
  return c.finish()
}
// The stone that carries the door: rusticated jambs, a hood on consoles, a step.
export function entry(){
  const c=carver(),w=1.03,top=2.54
  c.sweep([[-w,0],[-w,top],[w,top],[w,0]],[[0,-.03,.55],[0,.15,.9],[.014,.165],[.09,.166],[.1,.14,.7],[.11,.18,.95],[.17,.186],[.2,.2,.98],[.216,-.012,.6]])
  c.bar(-w-.34,w+.34,crown.map(([y,z,t])=>[y*1.15,z*1.24,t]),top+.24)
  for(const s of [-1,1])c.bar(s*(w+.17)-.085,s*(w+.17)+.085,console_.map(([y,z,t])=>[y,z*1.28,t]),top+.24)
  c.bar(-.13,.13,[[-.04,.12,.6],[-.03,.2,.88],[.05,.235],[.16,.22,.96],[.24,.24,.9]],top)
  c.bar(-w-.12,w+.12,[[0,.42,.7],[.1,.42,.9],[.118,.408,1.05],[.12,-.02,1]])
  return c.finish()
}
