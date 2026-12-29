// Store the other adult's eye line in the viewer's own metre frame.
// No model references are retained. A partner can leave the camera or
// change detail without affecting this person's focus or movement.
import { Matrix4, Vector3 } from 'three'
const {abs,atan2,cos,sin,max,min,hypot}=Math
const clamp=(x,a,b)=>max(a,min(b,x))
const smooth=t=>{t=clamp(t,0,1);return t*t*(3-2*t)}

function anchor(viewer,partner){
  const {x,z,size,yaw,look=0,height=.12}=partner
  const shoulder=partner.activity==='evening'?.048:.031*partner.side
  // Midpoint of the corneal caps relative to the supporting hip. Include
  // the small forward offset of the turned head and the resting weight shift.
  const reach=.104,neck=partner.activity==='evening'?.039:.058
  const dx=x-viewer.x+size*(shoulder*cos(yaw)-neck*sin(yaw)-reach*sin(yaw+look))
  const dz=z-viewer.z-size*(shoulder*sin(yaw)+neck*cos(yaw)+reach*cos(yaw+look))
  const c=cos(viewer.yaw),s=sin(viewer.yaw),scale=1/viewer.size
  return {x:(c*dx-s*dz)*scale,y:(height+1.688*size-(viewer.elevation??0))*scale,
    z:(s*dx+c*dz)*scale,homeX:viewer.x,homeZ:viewer.z}
}

export function pairEyes(a,b){
  a.partnerEyes=anchor(a,b)
  b.partnerEyes=anchor(b,a)
}

const inverse=new Matrix4(),target=new Vector3(),ray=new Vector3()
export function cabFocus(model,bones,p,time){
  const point=p.partnerEyes
  if(!point||!model.expression?.films||point.homeX!==p.x||point.homeZ!==p.z)return
  const {films}=model.expression,data=model.mesh.userData
  const cab=p.activity==='evening'||p.activity==='dispatch'
  target.copy(point).applyMatrix4(inverse.copy(bones[1]).invert())
  const theta=atan2(bones[1].elements[8],bones[1].elements[10])
  // Release the eyes as the whole head turns to watch traffic. Preserve
  // the individually timed saccades, with less drift when looking at a face.
  const turn=abs(theta-(p.look??0))
  const tracking=cab?1-smooth((turn-.033)/.134):1
  const drift=1-tracking*.953
  const lever=10.7/films[0].radius
  let x=0,y=0,focus=0
  const offset=.007*sin(.87*time+p.phase)
  for(const eye of films){
    // Use the unmoving film origin. The animated mesh centre itself follows
    // the eyelid during closure, which would pull focus down during a blink.
    ray.set(eye.x,eye.y,model.rest[3*eye.eye+2]).sub(target)
    const d=max(.25,hypot(ray.x,ray.y,ray.z))
    const aimX=(offset-ray.x)*lever/d
    x+=aimX
    y-=ray.y*lever/d
    focus+=eye===films[0]?-aimX:aimX
  }
  data.gazeX=clamp(.5*x*tracking+drift*(data.gazeX??0),-.54,.54)
  data.gazeY=clamp(.5*y*tracking+drift*(data.gazeY??0),-.52,.38)
  data.convergence=.5*focus*tracking
}
