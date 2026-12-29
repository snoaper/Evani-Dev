// The yard: deckhouses, bridges, funnels, masts, directors, aerials and deck gear.
// fleet-classes.js puts each class together from these parts. Hull axes in metres.
// An outline is given as its port half, from forward to aft: [[x,y],...].
import {Finish as M} from './rig.js'
import {sides,run,ring,clamp,tint,door,vent,windowRun,incline,shade,steel,iron,cord,glass,canvas,brass} from './rig-linework.js'
import {searchPod} from './rig-bridge.js'
import {crew,Role} from './rig-crew.js'
const {cos,sin,min,max,abs,hypot,sqrt,sign,PI}=Math

const level=v=>typeof v==='function'?v:()=>v
const same=(a,c)=>abs(a[0]-c[0])<.004&&abs(a[1]-c[1])<.004
const at=(path,z)=>path.map(([x,y])=>[x,y,typeof z==='function'?z(x):z])

/** The whole outline, counterclockwise from above. */
export function around(half){
  const all=[...half,...half.filter(p=>p[1]>.01).reverse().map(([x,y])=>[x,-y])]
  return all.filter((p,i)=>!same(p,all[(i+1)%all.length]))
}
/** Half breadth of an outline at x. */
export function flank(half,x){
  let w=0
  for(let i=1;i<half.length;i++){
    const [a,p]=half[i-1],[d,q]=half[i]
    if((a-x)*(d-x)<=0)w=max(w,abs(a-d)<.004?max(p,q):p+(q-p)*(x-a)/(d-a))
  }
  return w
}
/** The outline moved outwards by d. */
export function spread(path,d,closed=true){
  const n=path.length
  const out=(a,c)=>{const x=c[0]-a[0],y=c[1]-a[1],l=hypot(x,y)||1;return [y/l,-x/l]}
  return path.map((p,i)=>{
    let u=i||closed?out(path[(i+n-1)%n],p):null,v=i<n-1||closed?out(p,path[(i+1)%n]):null
    u??=v;v??=u
    const k=d/max(.45,1+u[0]*v[0]+u[1]*v[1])
    return [p[0]+(u[0]+v[0])*k,p[1]+(u[1]+v[1])*k]
  })
}
/** A round front: a quarter of an ellipse from (x,0) to (x-l,w). */
export const nose=(b,x,l,w)=>run(0,PI/2,b.hi?8:b.low?2:4).map(t=>[x-l*(1-cos(t)),w*sin(t)])
/** A square front with its corners taken off. */
export const front=(x,w,cut=.4)=>[[x,0],[x,w-cut],[x-cut,w]]
const dense=(half,step)=>half.flatMap((p,i)=>{
  const q=half[i+1]
  if(!q)return [p]
  const n=max(1,Math.round(hypot(q[0]-p[0],q[1]-p[1])/step))
  return run(0,1,n).slice(0,-1).map(t=>[p[0]+(q[0]-p[0])*t,p[1]+(q[1]-p[1])*t])
})

function cover(b,half,z,c){
  for(let i=1;i<half.length;i++){
    const [a,p]=half[i-1],[d,q]=half[i]
    if(a-d<.004)continue
    const A=[a,p,z(a)],D=[d,q,z(d)]
    if(p<.01)b.face([A,D,[d,-q,z(d)]],c)
    else if(q<.01)b.face([A,D,[a,-p,z(a)]],c)
    else b.face([A,D,[d,-q,z(d)],[a,-p,z(a)]],c)
  }
}
// A round scuttle in a wall that may face anywhere.
function scuttle(b,x,y,z,nx,ny,r){
  const n=b.hi?9:5
  const rim=(k,d)=>ring(n,(u,v)=>[x-ny*r*k*u+nx*d,y+nx*r*k*u+ny*d,z+r*k*v])
  if(b.hi){b.strip(rim(1.16,.012),rim(1,.052),b.dark);b.strip(rim(1,.052),rim(.76,.058),steel)}
  b.face(rim(b.hi?.76:1,.055),shade)
}
// Walk edges i0 to i1 of an outline and call out evenly spaced places with the normal.
function along(half,i0,i1,pitch,visit){
  for(let i=i0;i<=i1;i++){
    const [a,p]=half[i],[d,q]=half[i+1]??half[i],l=hypot(d-a,q-p)
    if(l<.02)continue
    const n=max(1,Math.round(l/pitch)),nx=(q-p)/l,ny=(a-d)/l
    for(let k=0;k<n;k++){
      const t=(k+.5)/n,x=a+(d-a)*t,y=p+(q-p)*t
      visit(x,y,nx,ny)
      if(y>.02)visit(x,-y,nx,-ny)
    }
  }
}

/** A bulwark or wind screen along a path, leaning out by lean at the top. */
export function screen(b,path,z,h,{coat=b.paint,closed=false,lean=0}={}){
  const foot=at(path,z),top=at(lean?spread(path,lean,closed):path,typeof z==='function'?x=>z(x)+h:z+h)
  b.strip(foot,top,coat,closed)
  if(!b.hi)return
  b.pipe(top,.034,b.dark,closed,4)
  for(let i=0;i<path.length-(closed?0:1);i++){
    const p=foot[i],q=foot[(i+1)%foot.length],u=top[i],v=top[(i+1)%top.length],n=Math.floor(hypot(q[0]-p[0],q[1]-p[1])/1.35)
    for(let k=1;k<n;k++){
      const m=(a,c)=>a.map((w,j)=>w+(c[j]-w)*k/n)
      b.rod(m(p,q),m(u,v),.026,b.dark,.026,3)
    }
  }
}
export function railing(b,path,z,closed=false,h=.96){
  if(b.low)return
  const points=[]
  const ends=closed?path.length:path.length-1
  for(let i=0;i<ends;i++){
    const p=path[i],q=path[(i+1)%path.length],n=max(1,Math.round(hypot(q[0]-p[0],q[1]-p[1])/(b.hi?1.7:4)))
    for(let k=0;k<n;k++)points.push([p[0]+(q[0]-p[0])*k/n,p[1]+(q[1]-p[1])*k/n])
  }
  points.push(closed?points[0]:path.at(-1))
  b.rail(at(points,z),h,.021,b.dark)
}

/** A deckhouse. lo and hi are heights, or functions of x for one that follows the sheer.
 * glass [first edge, last edge, sill, height, step] · eyes [first, last, z, pitch] · doors [x...]
 * vents [[x,z,length,height]...] · wall height of a bulwark round the top · rail true · lip overhang */
export function house(b,half,lo,hi,o={}){
  const foot=level(lo),head=level(hi),coat=o.coat??b.paint
  const bent=!b.low&&(typeof lo==='function'||typeof hi==='function')
  const outline=bent?dense(half,b.hi?4.5:12):half,path=around(outline)
  b.strip(at(path,foot),at(path,head),coat)
  if(o.roof!==false)cover(b,outline,head,o.roof??b.deckPaint)
  if(b.low)return
  if(b.hi&&o.lip!==0){
    const rim=spread(path,o.lip??.08)
    b.strip(at(rim,x=>head(x)-.1),at(rim,x=>head(x)+.05),b.dark)
    b.strip(at(rim,x=>head(x)+.05),at(path,x=>head(x)+.05),b.dark)
  }
  if(o.glass){
    const [i0,i1,sill,tall,step=.8]=o.glass
    for(let i=i0;i<=i1;i++){
      const p=half[i],q=half[i+1]
      windowRun(b,p,q,sill,tall,step,coat)
      windowRun(b,[q[0],-q[1]],[p[0],-p[1]],sill,tall,step,coat)
    }
  }
  if(o.eyes){
    const [i0,i1,z,pitch,r=.15]=o.eyes
    along(half,i0,i1,b.hi?pitch:pitch*2,(x,y,nx,ny)=>scuttle(b,x,y,z,nx,ny,r))
  }
  if(o.wall)screen(b,path,x=>head(x),o.wall,{coat,closed:true,lean:o.lean??0})
  if(o.rail)railing(b,path,head,true)
  if(!b.hi)return
  for(const x of o.doors??[])for(const s of sides){
    const y=flank(half,x)
    door(b,x,s*y,foot(x)+.1,s,.68,min(1.66,head(x)-foot(x)-.3))
  }
  for(const [x,z,l,h] of o.vents??[])for(const s of sides)vent(b,x,s*flank(half,x),z,s,l,h)
}
/** A platform: a deck plate with an edge, brackets below and a rail or wall on top. */
export function platform(b,half,z,o={}){
  house(b,half,z-(o.thick??.13),z,{coat:o.edge??b.dark,roof:o.roof,lip:0})
  const path=around(half)
  if(o.wall)screen(b,path,z,o.wall,{coat:o.coat??b.paint,closed:true,lean:o.lean??0})
  else if(o.rail!==false)railing(b,path,z,true)
  if(!b.hi)return
  for(const [x,y,down] of o.knees??[])for(const s of sides){
    const w=flank(half,x)
    b.rod([x,s*y,z-down],[x,s*(w-.12),z-.14],.06,b.dark,.05,5)
    b.face([[x,s*y,z-.13],[x,s*y,z-down*.6],[x,s*(w-.1),z-.13]],b.paint)
  }
}
/** Four legs and crossed braces under a platform that stands clear of the deck. */
export function trestle(b,x0,x1,y0,y1,z0,z1){
  if(b.low)return
  for(const x of [x0,x1])for(const y of [y0,y1])b.rod([x,y,z0],[x,y,z1],.065,b.dark,.065,b.hi?5:3)
  if(!b.hi)return
  for(const y of [y0,y1]){b.rod([x0,y,z0],[x1,y,z1],.034,iron,.034,4);b.rod([x1,y,z0],[x0,y,z1],.034,iron,.034,4)}
}
export function ladder(b,x,y,z0,z1,facing=1){
  if(!b.hi)return
  for(const s of sides)b.rod([x,y+s*.2,z0],[x,y+s*.2,z1],.022,iron,.022,4)
  for(const z of run(z0+.2,z1-.1,max(2,Math.round((z1-z0)/.34))))b.rod([x+.02*facing,y-.2,z],[x+.02*facing,y+.2,z],.016,steel,.016,3)
}

const shapes={
  // height, girth, lean of the rim, shift aft, 1 above the band
  us:[[0,1.1,0,0],[.09,1.02,0,0],[.5,1,.12,0],[.81,1,.42,0],[.812,1.05,.42,0],[.85,1.05,.44,0],[.852,1,.45,0,1],[.93,.985,.74,-.02,1],[.98,.93,.95,-.05,1],[1,.86,1,-.06,1]],
  plain:[[0,1.08,0,0],[.07,1.01,0,0],[.5,1,.4,0],[.955,1,.95,0],[.957,1.035,.95,0,1],[1,1.035,1,0,1]],
  cap:[[0,1.08,0,0],[.07,1.01,0,0],[.5,1,.2,0],[.84,1,.6,0],[.845,1.07,.62,0,1],[.9,1.1,.8,0,1],[1,1.02,1,0,1]],
  black:[[0,1.08,0,0],[.07,1.01,0,0],[.5,1,.4,0],[.82,1,.8,0],[.822,1.02,.8,0,1],[1,1.02,1,0,1]]
}
/** A funnel of length l and width w, from z to top. rake is how far it leans aft over its height, slant how
 * much higher the forward edge of the mouth is. */
export function funnel(b,x,z,top,l,w,o={}){
  const {y=0,rake=0,slant=0,shape='plain',coat=b.paint}=o,h=top-z,n=b.hi?26:b.low?7:12
  const dark=o.band??(shape==='us'?coat:shape==='plain'?tint(coat,.82):iron),square=2/(o.square??2)
  const oval=ring(n,(u,v)=>[sign(u)*abs(u)**square,sign(v)*abs(v)**square])
  const rim=([t,m,k,d])=>oval.map(([u,v])=>[x-rake*t+d*l+u*l*.5*m,y+v*w*.5*m,z+h*t+slant*u*.5*k])
  let rows=shapes[shape]
  if(b.low)rows=[rows[0],rows.at(-1)]
  else if(!b.hi)rows=rows.filter((_,i)=>i%2===0||i===rows.length-1)
  for(let i=1;i<rows.length;i++)b.strip(rim(rows[i-1]),rim(rows[i]),rows[i][4]?dark:coat)
  const last=rows.at(-1),mouth=[last[0]-.004,last[1]*.9,last[2],last[3]],throat=[last[0]-.1,last[1]*.86,last[2],last[3]]
  b.vents.push(x-rake+last[3]*l,y,top,l,w)
  if(b.low){b.face(rim(last),shade);return}
  b.strip(rim(last),rim(mouth),b.dark)
  b.strip(rim(mouth),rim(throat),shade)
  b.face(rim(throat),shade)
  if(!b.hi)return
  const spot=(u,v,t,out=0)=>{const k=slant*u*.5*t;return [x-rake*t+u*l*.5,y+v*w*.5+sign(v)*out,z+h*t+k]}
  for(const t of [.28,.53])b.pipe(rim([t,1.012,t*.4,0]),.028,b.dark,true,3)
  for(const s of sides){
    // Steam pipes on the after side, rungs up the side and wire guys.
    for(const u of [-.9,-.72])b.pipe([[x+u*l*.5,y+s*w*.2,z],spot(u,s*.44,.86),spot(u-.04,s*.42,1.03)],.07,b.house,false,5)
    if(o.guys!==false)for(const u of [-.4,.5])b.stay(spot(u,s*.98,.8),[x+u*l*1.1,y+s*w*1.15,z],.012,.01)
    for(const t of run(.05,.8,max(4,Math.round(h/.42))))b.rod(spot(.1,s*1.01,t,.05),spot(.24,s*.98,t,.05),.017,steel,.017,3)
  }
  for(const u of [-.55,-.28,0,.28,.55]){
    const v=sqrt(1-u*u)*last[1]*.88
    b.rod([x-rake+last[3]*l+u*l*.5,y-v*w*.5,top+slant*u*.5],[x-rake+last[3]*l+u*l*.5,y+v*w*.5,top+slant*u*.5],.024,iron,.024,3)
  }
  if(o.siren!==false){
    const p=spot(1,0,.8);p[0]+=.28
    b.box(p[0],y,p[2]-.12,.62,.9,.07,b.dark)
    b.post(p[0],y,p[2]-.1,.5,.09,brass,.05,7);b.rod([p[0],y,p[2]+.36],[p[0]+.34,y,p[2]+.46],.06,brass,.14,8)
  }
}

/** A mast. rake leans it aft over its height. yards [[share of the height, half length]...], legs
 * [metres abaft, metres to the side, share where they join], tops [[share, radius]...]. */
export function pole(b,x,z,top,o={}){
  const {rake=0,y=0,yards=[],legs=null,tops=[],coat=b.plain}=o,h=top-z,r=o.r??max(.1,h*.0112)
  const p=(t,dy=0,dx=0)=>[x-rake*t+dx,y+dy,z+h*t]
  b.part('mast',[x,y,z],{height:h,rake},()=>{
    b.rod(p(0),p(.62),r,coat,r*.74,b.low?4:b.hi?9:6)
    b.rod(p(.62),p(1),r*.7,coat,r*.36,b.low?3:b.hi?7:5)
    if(legs){
      const [back,side,join]=legs,foot=s=>[x-back,y+s*side,z]
      const leg=(s,t)=>foot(s).map((v,i)=>v+(p(join)[i]-v)*t)
      for(const s of sides)b.rod(foot(s),p(join),r*.82,coat,r*.55,b.low?3:6)
      if(!b.low&&o.lattice)for(let i=0;i<o.lattice;i++){
        const a=i/o.lattice,c=(i+1)/o.lattice
        for(const s of sides){
          b.rod(leg(s,a),leg(-s,c),r*.2,coat,r*.2,3)
          b.rod(leg(s,a),p(join*c),r*.2,coat,r*.2,3)
        }
        if(b.hi&&i)b.rod(leg(-1,a),leg(1,a),r*.2,coat,r*.2,3)
      }
    }
    for(const [t,half,dx=0] of yards){
      for(const s of sides){
        b.rod(p(t,0,dx),p(t,s*half,dx),r*.4,coat,r*.22,b.hi?5:3)
        if(b.hi){
          b.stay(p(t,s*half*.94,dx),p(min(1,t+.09)),.012,0)
          for(const u of [.35,.6,.85])b.post(...p(t,s*half*u,dx).map((v,i)=>i===2?v-.16:v),.15,.03,iron,.03,4)
        }
      }
    }
    for(const [t,radius] of b.low?[]:tops){
      const [u,v,w]=p(t)
      b.oval(u,v,w-.06,.12,radius*2,radius*2,b.dark,b.deckPaint,b.hi?14:7)
      if(b.hi){const edge=ring(12,(a,d)=>[u+radius*.94*a,v+radius*.94*d,w+.06]);b.rail([...edge,edge[0]],.8,.018,iron)}
    }
    if(b.hi&&o.ladder!==false){
      const reach=o.ladder??.78
      for(const s of sides)b.rod(p(.01,s*.18,-r-.07),p(reach,s*.18,-r*.8-.07),.018,iron,.018,3)
      for(const t of run(.02,reach,Math.round(h*reach/.42)))b.rod(p(t,-.18,-r-.07),p(t,.18,-r-.07),.014,steel,.014,3)
    }
  })
  return p
}
/** Shrouds from a mast head to the deck edge and a fore and aft stay. */
export function shrouds(b,head,feet,r=.016){
  if(b.low)return
  for(const [x,y,z] of feet)for(const s of y?sides:[0])b.stay(head,[x,s*y,z],r,.006)
}

// ---- Aerials ---------------------------------------------------------------
// Fixed arrays look ahead. The others turn with the ship's search radar.
export function aerial(b,kind,x,y,z,o={}){
  if(b.low)return
  const n=b.hi?4:3,rod=(p,q,r=.024,c=iron)=>b.rod(p,q,r,c,r,n)
  const spin=draw=>b.part('radar',[x,y,z],{style:kind},draw)
  // A flat frame of w by h metres facing forward, with its dipoles.
  const mattress=(w,h,cols,rows,deep=.3)=>{
    const g=(u,v,d=0)=>[x+d,y+(u-.5)*w,z+v*h]
    if(!b.hi){for(const v of [0,.5,1])rod(g(0,v),g(1,v),.05);for(const u of run(0,1,4))rod(g(u,0),g(u,1),.05);return}
    for(const v of run(0,1,rows))rod(g(0,v),g(1,v),v===0||v===1?.034:.016)
    for(const u of run(0,1,cols))rod(g(u,0),g(u,1),u===0||u===1?.034:.02)
    for(let i=0;i<cols;i++)for(let j=0;j<rows;j++){
      const u=(i+.5)/cols,v=(j+.5)/rows
      rod(g(u,v),g(u,v,deep),.016);rod(g(u,v-.36/rows,deep),g(u,v+.36/rows,deep),.018,steel)
    }
    b.rod(g(.5,-.12),g(.5,1),.055,b.dark,.05,6)
    for(const s of [0,1])rod(g(.5,.1,-.4),g(s*.8+.1,.75),.022)
  }
  switch(kind){
    case 'sc':spin(()=>mattress(4.6,1.4,6,2));break
    case 'sa':spin(()=>mattress(2.7,1.5,4,2));break
    case 'sk':spin(()=>mattress(5.2,5.2,6,6));break
    case 'sg':spin(()=>{
      b.post(x,y,z,.42,.3,b.dark,.26,b.hi?10:6,true)
      const g=(u,v)=>[x+.1+.34*(1-u*u)-.34,y+u*.66,z+.44+v*.36]
      b.strip(run(-1,1,b.hi?8:4).map(u=>g(u,0)),run(-1,1,b.hi?8:4).map(u=>g(u,1)),steel,false)
      if(b.hi){rod([x-.1,y,z+.4],[x+.42,y,z+.6],.03);b.box(x+.44,y,z+.62,.1,.2,.14,iron)}
    });break
    case '271':case '273':{
      const k=kind==='273'?1.35:1,r=.82*k,h=1.75*k
      b.post(x,y,z,.16,r*1.08,b.dark,r*1.08,b.hi?14:7,true)
      b.post(x,y,z+.16,h,r,[.2,.19,.13,.22,.1,M.glass],r,b.hi?14:7)
      for(const a of run(0,2*PI,b.hi?14:7).slice(1))b.rod([x+r*1.01*cos(a),y+r*1.01*sin(a),z+.16],[x+r*1.01*cos(a),y+r*1.01*sin(a),z+.16+h],.022*k,b.house,.022*k,3)
      for(const t of [.33,.66])if(b.hi)b.pipe(ring(14,(a,d)=>[x+r*1.01*a,y+r*1.01*d,z+.16+h*t]),.02,b.house,true,3)
      b.post(x,y,z+.16+h,.13,r*1.12,b.dark,r*.5,b.hi?14:7,true)
      break}
    case '286':case '291':{
      const draw=()=>{
        b.rod([x,y,z-.1],[x,y,z+1.1],.05,iron,.03,n)
        const arms=kind==='291'?[[1,.75],[1,-.75],[-1,.75],[-1,-.75]]:[[1,.3],[-1,.3]]
        for(const [u,v] of arms){
          const q=[x,y+u*1.05,z+.5+v*.62]
          rod([x,y,z+.5],q,.03)
          for(const d of kind==='291'?[-.32,.32]:[-.1,.45])rod([q[0]+d,q[1],q[2]-.62],[q[0]+d,q[1],q[2]+.62],.02,steel)
          rod([q[0]-.34,q[1],q[2]],[q[0]+.46,q[1],q[2]],.022)
        }
      }
      if(kind==='286')draw();else spin(draw)
      break}
    case '281':case '279':
      for(const v of [0,.62])for(const s of sides){
        rod([x-.5,y+s*.9,z+v],[x+.9,y+s*.9,z+v],.03,steel)
        rod([x,y,z+v],[x,y+s*.95,z+v],.034)
      }
      rod([x,y,z-.3],[x,y,z+1],.06)
      break
    case 'fumo':{
      const {w=4,h=2}=o
      mattress(w,h,b.hi?max(4,Math.round(w/.55)):4,b.hi?max(2,Math.round(h/.6)):2,.12)
      break}
    case '22':
      for(const v of [0,.74]){
        b.rod([x,y,z+v],[x+.55,y,z+v],.13,b.dark,.34,b.hi?9:5);b.face(ring(b.hi?9:5,(a,d)=>[x+.552,y+.33*a,z+v+.33*d]),shade)
      }
      b.box(x-.1,y,z+.37,.3,.34,1.2,b.dark)
      break
    case '13':
      for(const s of sides)rod([x,y+s*.32,z],[x,y+s*.32,z+4.2],.03)
      for(const t of run(0,1,b.hi?9:4))rod([x,y-.62,z+t*4.2],[x,y+.62,z+t*4.2],.02,steel)
      break
    case '285':
      // Five fishbones over a high-angle director.
      for(const u of run(-1,1,b.hi?4:2)){
        rod([x-.3,y+u*(o.w??1),z],[x+1.7,y+u*(o.w??1),z+.12],.028)
        if(b.hi)for(const t of run(0,1,7))rod([x-.3+2*t,y+u*(o.w??1)-.01,z+.12*t-.2],[x-.3+2*t,y+u*(o.w??1),z+.12*t+.2],.012,steel)
      }
      break
    case 'mk4':
      // Two parabolic troughs, one over the other, on a trestle.
      for(const v of [0,.92]){
        const g=(u,q)=>[x+.62-1.05*q*(1-q)*2.1+.1*v,y+u*.98,z+.42+v+(q-.5)*.9]
        const m=b.hi?6:3
        for(let j=0;j<m;j++)if(b.hi)b.rod(g(-1,j/(m-1)),g(1,j/(m-1)),.021,steel,.021,3)
        for(const u of run(-1,1,b.hi?6:3))b.pipe(run(0,1,m).map(q=>g(u,q)),.022,iron,false,3)
        rod([x+.34,y-.85,z+.42+v],[x+.34,y+.85,z+.42+v],.05,b.dark)
      }
      for(const s of sides){rod([x-.5,y+s*.6,z],[x+.1,y+s*.6,z+1.5],.036);rod([x+.6,y+s*.6,z],[x+.1,y+s*.6,z+1.2],.036)}
      break
  }
}

// ---- Directors -------------------------------------------------------------
const control={home:0,rest:0,group:'control',weapon:'director',arc:2.706,rate:1.53}
/** The American Mark 37 with its rangefinder ears and, from 1942, a Mark 4 radar. */
export function mark37(b,x,z,{radar=true,home=0}={}){
  const h=1.95,c=z+h*.5
  b.post(x,0,z-.12,.14,1.62,b.dark,1.62,b.hi?18:7,true)
  if(b.low){b.box(x,0,c,3,2.9,h,b.paint);return}
  b.part('gun',[x,0,c],{...control,home},()=>b.place(x,0,c,home,1,()=>{
    const side=[[1.62,-.97],[1.62,-.1],[1.36,.36],[.62,.93],[-1.55,.97],[-1.6,-.97]]
    const wall=s=>side.map(([u,v],i)=>[u,s*(i>1&&i<4?1.38:1.5),v])
    b.loft([wall(-1),wall(1)],b.paint)
    b.rod([-.7,-2.42,.24],[-.7,2.42,.24],.27,b.house,.27,b.hi?10:5,true)
    if(b.hi){
      for(const s of sides){
        b.rod([-.42,s*2.2,.24],[-.4,s*2.2,.24],.17,glass,.17,9,true)
        b.box(1.05,s*.62,.68,.34,.42,.26,b.dark,b.paint,.05)
        b.rod([1.19,s*.62,.7],[1.25,s*.62,.72],.09,glass,.09,8,true)
        b.box(-.2,s*.7,1.02,.8,.62,.08,b.dark,b.paint,.05)
        b.box(.1,s*1.51,-.1,.62,.05,1.25,b.dark)
      }
      b.pipe(wall(1),.024,b.dark,true,3);b.pipe(wall(-1),.024,b.dark,true,3)
    }
    if(radar)aerial(b,'mk4',-.35,0,.97)
  }))
}

// ---- The bridge ------------------------------------------------------------
/** Binnacle with its two iron spheres. */
export function binnacle(b,x,y,z){
  if(!b.hi)return
  b.post(x,y,z,.86,.17,b.house,.14,9);b.post(x,y,z+.86,.16,.2,brass,.15,10,true)
  for(const s of sides)b.oval(x,y+s*.27,z+.78,.17,.17,.17,iron,iron,8)
}
/** A bearing repeater on its stand, for a bridge wing. */
export function pelorus(b,x,y,z){
  if(!b.hi)return
  b.post(x,y,z,1.02,.09,b.dark,.07,7);b.post(x,y,z+1.02,.13,.17,brass,.17,10,true)
  b.rod([x-.14,y,z+1.22],[x+.14,y,z+1.22],.02,steel,.02,4)
}
/** A ten inch signalling lamp with a man at the shutter. */
export function signalLamp(b,x,y,z,s,manned=true){
  if(b.low)return
  b.post(x,y,z,1.06,.06,b.dark,.05,b.hi?6:4)
  b.rod([x-.14,y,z+1.24],[x+.18,y+s*.1,z+1.26],.17,b.dark,.19,b.hi?10:5,true)
  if(b.hi)b.rod([x+.18,y+s*.1,z+1.26],[x+.2,y+s*.106,z+1.26],.165,glass,.165,10,true)
  if(manned)crew(b,Role.lamp,x-.42,y-s*.08,z,s*.35,{reach:.42,height:1.2})
}
/** Flag lockers with the bunting rolled in their pigeon holes. */
export function flagBag(b,x,y,z,s,l=1.9){
  if(b.low)return
  b.box(x,y,z+.55,l,.5,1.1,b.house,b.dark,.04)
  if(!b.hi)return
  const bunting=[[.42,.03,.025],[.03,.06,.2],[.55,.52,.44],[.55,.42,.06]]
  for(let i=0;i<8;i++)for(let j=0;j<3;j++)
    b.box(x+(i-3.5)*l*.115,y+s*.256,z+.24+j*.31,l*.08,.03,.2,[...bunting[(i*3+j*2)%4],.85,.02,M.cloth])
}
export {searchPod}
