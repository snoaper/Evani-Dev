// Deck details in metres. Supply a builder implementing box, rod and face.
import {Finish} from './rig.js'
export const sides = [-1,1]
export function run(a,b,intervals) {
  const n = Math.max(1,Math.round(intervals))
  return Array.from({length:n+1}, (_,i) => a+(b-a)*(i/n))
}
export function ring(n,f) {
  return Array.from({length:n}, (_,i) => {
    const theta = i*Math.PI*2/n
    return f(Math.cos(theta),Math.sin(theta))
  })
}
export const clamp = (x,lo=0,hi=1) => Math.min(hi,Math.max(lo,x))
export function tint(c,f) {
  const out = [...c]
  if(c[0]>=8) out[1]*=f
  else for(let i=0;i<3;i++) out[i]*=f
  return out
}
export const steel = [.18,.20,.21,.45,.55,Finish.bright]
export const iron = [.07,.076,.08,.56,.42,Finish.gun]
export const shade = [.011,.016,.022,.79,.03,Finish.gun]
export const brass = [.38,.26,.082,.34,.75,Finish.bright]
export const cord = [.059,.052,.048,.81,.02,Finish.line]
export const glass = [.031,.075,.096,.17,.21,Finish.glass]
export const canvas = [.24,.22,.16,.87,.01,Finish.cloth]
export function door(b,x,y,z,side,w=.7,h=1.7) {
  b.box(x,y+.04*side,z+h/2,w,.08,h,iron)
  b.box(x,y+.09*side,z+h/2,w*.89,.025,h*.94,steel)
  b.box(x+.3*w,y+.13*side,z+h*.49,.14,.06,.035,brass)
}
export function vent(b,x,y,z,side,w,h) {
  b.box(x,y+.04*side,z,w,.07,h,shade)
  const count = Math.max(2,Math.ceil(h/.11))
  for(let i=0;i<count;i++) b.box(x,y+.1*side,z+h*((i+.5)/count-.5),w,.09,h/count*.32,steel)
}
export function windowRun(b,p,q,z,h,step=.86,coat=steel) {
  const dx=q[0]-p[0],dy=q[1]-p[1],length=Math.hypot(dx,dy)
  if(length<.01)return
  const n=Math.max(1,Math.round(length/Math.max(.25,step)))
  const v = (i,r) => [p[0]+dx*i/n+.024*dy/length,p[1]+dy*i/n-.024*dx/length,z+r*h]
  for(let i=0;i<n;i++) {
    const corners=[v(i+.08,.07),v(i+.92,.07),v(i+.92,.93),v(i+.08,.93)]
    b.face(corners,glass)
    if(b.hi) for(let j=0;j<4;j++)b.rod(corners[j],corners[(j+1)%4],.018,coat,.018,4)
  }
}
export function incline(b,p,q,w=.74) {
  const x=q[0]-p[0],y=q[1]-p[1],l=Math.hypot(x,y)||1
  const pt=(t,s)=>[p[0]+x*t-y/l*s*w/2,p[1]+y*t+x/l*s*w/2,p[2]+(q[2]-p[2])*t]
  for(const s of sides)b.rod(pt(0,s),pt(1,s),.044,steel,.044,5)
  for(const t of run(0,1,Math.ceil(Math.abs(q[2]-p[2])/.21)))b.rod(pt(t,-1),pt(t,1),.048,steel,.048,4)
}
