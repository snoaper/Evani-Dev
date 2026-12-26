// Evani browser linear algebra. CPU transforms use double precision until
// the frame encoder packs them into the device uniform arena.
const {sqrt,abs,min,max,sin,cos,acos,asin,atan2,PI}=Math
const clamp=(n,lo,hi)=>max(lo,min(hi,n))
const lerp=(a,b,t)=>a+(b-a)*t
export const MathUtils={
 clamp,lerp,degToRad:v=>v*(PI/180),radToDeg:v=>v*(180/PI),
 damp:(a,b,k,dt)=>lerp(a,b,-Math.expm1(-k*dt)),
 euclideanModulo:(a,n)=>((a%n)+n)%n,
 smoothstep(x,a,b){const t=clamp((x-a)/(b-a),0,1);return t*t*(3-2*t)}
}

export class Vector2{
 constructor(x=0,y=0){this.x=x;this.y=y}
 get width(){return this.x} set width(n){this.x=n}
 get height(){return this.y} set height(n){this.y=n}
 set(x,y){this.x=x;this.y=y;return this}
 setScalar(n){return this.set(n,n)}
 setX(n){this.x=n;return this} setY(n){this.y=n;return this}
 clone(){return new Vector2(this.x,this.y)}
 copy(a){return this.set(a.x,a.y)}
 fromArray(a,i=0){return this.set(a[i],a[i+1])}
 toArray(a=[],i=0){a[i]=this.x;a[i+1]=this.y;return a}
 fromBufferAttribute(a,i){return this.set(a.getX(i),a.getY(i))}
 add(v){return this.set(this.x+v.x,this.y+v.y)}
 addScalar(k){return this.set(this.x+k,this.y+k)}
 addScaledVector(v,k){return this.set(this.x+v.x*k,this.y+v.y*k)}
 addVectors(a,b){return this.set(a.x+b.x,a.y+b.y)}
 sub(v){return this.set(this.x-v.x,this.y-v.y)}
 subVectors(a,b){return this.set(a.x-b.x,a.y-b.y)}
 multiply(v){return this.set(this.x*v.x,this.y*v.y)}
 multiplyScalar(k){return this.set(this.x*k,this.y*k)}
 divideScalar(k){return this.multiplyScalar(1/k)}
 negate(){return this.multiplyScalar(-1)}
 dot(v){return this.x*v.x+this.y*v.y}
 cross(v){return this.x*v.y-this.y*v.x}
 lengthSq(){return this.dot(this)}
 length(){return sqrt(this.lengthSq())}
 normalize(){return this.divideScalar(this.length()||1)}
 setLength(l){return this.normalize().multiplyScalar(l)}
 distanceToSquared(v){return (v.x-this.x)**2+(v.y-this.y)**2}
 distanceTo(v){return sqrt(this.distanceToSquared(v))}
 lerp(v,t){return this.lerpVectors(this,v,t)}
 lerpVectors(a,b,t){return this.set(lerp(a.x,b.x,t),lerp(a.y,b.y,t))}
 min(v){return this.set(min(this.x,v.x),min(this.y,v.y))}
 max(v){return this.set(max(this.x,v.x),max(this.y,v.y))}
 floor(){return this.set(Math.floor(this.x),Math.floor(this.y))}
 round(){return this.set(Math.round(this.x),Math.round(this.y))}
 angle(){return atan2(-this.y,-this.x)+PI}
 rotateAround(p,r){const x=this.x-p.x,y=this.y-p.y;return this.set(p.x+x*cos(r)-y*sin(r),p.y+y*cos(r)+x*sin(r))}
 equals(v){return v.x===this.x&&v.y===this.y}
 applyMatrix3(m){const e=m.elements,{x,y}=this;return this.set(e[0]*x+e[3]*y+e[6],e[1]*x+e[4]*y+e[7])}
 *[Symbol.iterator](){yield this.x;yield this.y}
}
Vector2.prototype.isVector2=true

const channels=['x','y','z','w']
export class Vector3{
 constructor(x=0,y=0,z=0){this.x=x;this.y=y;this.z=z}
 set(x,y,z=this.z){this.x=x;this.y=y;this.z=z;return this}
 setX(n){this.x=n;return this} setY(n){this.y=n;return this} setZ(n){this.z=n;return this}
 setScalar(n){return this.set(n,n,n)}
 setComponent(i,n){this[channels[i]]=n;return this}
 getComponent(i){return this[channels[i]]}
 clone(){return new Vector3(this.x,this.y,this.z)}
 copy(v){this.x=v.x;this.y=v.y;this.z=v.z;return this}
 fromArray(a,i=0){return this.set(a[i],a[i+1],a[i+2])}
 toArray(a=[],i=0){a[i]=this.x;a[i+1]=this.y;a[i+2]=this.z;return a}
 fromBufferAttribute(a,i){return this.set(a.getX(i),a.getY(i),a.getZ(i))}
 add(v){this.x+=v.x;this.y+=v.y;this.z+=v.z;return this}
 addScalar(k){this.x+=k;this.y+=k;this.z+=k;return this}
 addScaledVector(v,k){this.x+=v.x*k;this.y+=v.y*k;this.z+=v.z*k;return this}
 addVectors(a,b){return this.set(a.x+b.x,a.y+b.y,a.z+b.z)}
 sub(v){this.x-=v.x;this.y-=v.y;this.z-=v.z;return this}
 subScalar(k){return this.addScalar(-k)}
 subVectors(a,b){return this.set(a.x-b.x,a.y-b.y,a.z-b.z)}
 multiply(v){return this.set(this.x*v.x,this.y*v.y,this.z*v.z)}
 multiplyVectors(a,b){return this.set(a.x*b.x,a.y*b.y,a.z*b.z)}
 multiplyScalar(k){this.x*=k;this.y*=k;this.z*=k;return this}
 divide(v){return this.set(this.x/v.x,this.y/v.y,this.z/v.z)}
 divideScalar(k){return this.multiplyScalar(1/k)}
 negate(){return this.multiplyScalar(-1)}
 dot(v){return this.x*v.x+this.y*v.y+this.z*v.z}
 cross(v){return this.crossVectors(this,v)}
 crossVectors(a,b){return this.set(a.y*b.z-a.z*b.y,a.z*b.x-a.x*b.z,a.x*b.y-a.y*b.x)}
 lengthSq(){return this.x*this.x+this.y*this.y+this.z*this.z}
 length(){return sqrt(this.lengthSq())}
 normalize(){return this.divideScalar(this.length()||1)}
 setLength(n){return this.normalize().multiplyScalar(n)}
 clampLength(a,b){const l=this.length();return this.divideScalar(l||1).multiplyScalar(clamp(l,a,b))}
 angleTo(v){const l=sqrt(this.lengthSq()*v.lengthSq());return l?acos(clamp(this.dot(v)/l,-1,1)):PI/2}
 distanceToSquared(v){const x=v.x-this.x,y=v.y-this.y,z=v.z-this.z;return x*x+y*y+z*z}
 distanceTo(v){return sqrt(this.distanceToSquared(v))}
 manhattanDistanceTo(v){return abs(this.x-v.x)+abs(this.y-v.y)+abs(this.z-v.z)}
 lerp(v,t){this.x+=(v.x-this.x)*t;this.y+=(v.y-this.y)*t;this.z+=(v.z-this.z)*t;return this}
 lerpVectors(a,b,t){return this.set(lerp(a.x,b.x,t),lerp(a.y,b.y,t),lerp(a.z,b.z,t))}
 min(v){return this.set(min(this.x,v.x),min(this.y,v.y),min(this.z,v.z))}
 max(v){return this.set(max(this.x,v.x),max(this.y,v.y),max(this.z,v.z))}
 clamp(a,b){return this.max(a).min(b)}
 clampScalar(a,b){return this.set(clamp(this.x,a,b),clamp(this.y,a,b),clamp(this.z,a,b))}
 round(){return this.set(Math.round(this.x),Math.round(this.y),Math.round(this.z))}
 floor(){return this.set(Math.floor(this.x),Math.floor(this.y),Math.floor(this.z))}
 equals(v){return v.x===this.x&&v.y===this.y&&v.z===this.z}
 projectOnVector(v){const t=this.dot(v)/(v.lengthSq()||1);return this.copy(v).multiplyScalar(t)}
 projectOnPlane(n){return this.addScaledVector(n,-this.dot(n)/(n.lengthSq()||1))}
 reflect(n){return this.addScaledVector(n,-2*this.dot(n))}
 setFromSpherical(s){return this.setFromSphericalCoords(s.radius,s.phi,s.theta)}
 setFromSphericalCoords(r,p,t){const k=r*sin(p);return this.set(k*sin(t),r*cos(p),k*cos(t))}
 setFromMatrixPosition(m){return this.fromArray(m.elements,12)}
 setFromMatrixColumn(m,c){return this.fromArray(m.elements,c*4)}
 setFromMatrixScale(m){const x=this.setFromMatrixColumn(m,0).length(),y=this.setFromMatrixColumn(m,1).length();return this.set(x,y,this.setFromMatrixColumn(m,2).length())}
 applyMatrix3(m){
  const e=m.elements,{x,y,z}=this
  return this.set(e[0]*x+e[3]*y+e[6]*z,e[1]*x+e[4]*y+e[7]*z,e[2]*x+e[5]*y+e[8]*z)
 }
 applyNormalMatrix(m){return this.applyMatrix3(m).normalize()}
 applyMatrix4(m){
  const e=m.elements,{x,y,z}=this
  const k=1/(e[3]*x+e[7]*y+e[11]*z+e[15])
  return this.set((e[0]*x+e[4]*y+e[8]*z+e[12])*k,(e[1]*x+e[5]*y+e[9]*z+e[13])*k,(e[2]*x+e[6]*y+e[10]*z+e[14])*k)
 }
 transformDirection(m){
  const e=m.elements,{x,y,z}=this
  return this.set(e[0]*x+e[4]*y+e[8]*z,e[1]*x+e[5]*y+e[9]*z,e[2]*x+e[6]*y+e[10]*z).normalize()
 }
 applyQuaternion(q){
  const {x,y,z}=this,a=q.x,b=q.y,c=q.z,w=q.w
  const i=2*(b*z-c*y),j=2*(c*x-a*z),k=2*(a*y-b*x)
  return this.set(x+w*i+b*k-c*j,y+w*j+c*i-a*k,z+w*k+a*j-b*i)
 }
 applyAxisAngle(a,t){return this.applyQuaternion(spin.setFromAxisAngle(a,t))}
 applyEuler(r){return this.applyQuaternion(spin.setFromEuler(r))}
 project(c){return this.applyMatrix4(c.matrixWorldInverse).applyMatrix4(c.projectionMatrix)}
 unproject(c){return this.applyMatrix4(c.projectionMatrixInverse).applyMatrix4(c.matrixWorld)}
 *[Symbol.iterator](){yield this.x;yield this.y;yield this.z}
}
Vector3.prototype.isVector3=true

export class Vector4{
 constructor(x=0,y=0,z=0,w=1){this.x=x;this.y=y;this.z=z;this.w=w}
 get width(){return this.z} set width(x){this.z=x}
 get height(){return this.w} set height(x){this.w=x}
 set(x,y,z,w){this.x=x;this.y=y;this.z=z;this.w=w;return this}
 copy(v){return this.set(v.x,v.y,v.z,v.w??1)}
 clone(){return new Vector4().copy(this)}
 setScalar(n){return this.set(n,n,n,n)}
 setComponent(i,n){this[channels[i]]=n;return this}
 getComponent(i){return this[channels[i]]}
 toArray(a=[],i=0){a[i]=this.x;a[i+1]=this.y;a[i+2]=this.z;a[i+3]=this.w;return a}
 fromArray(a,i=0){return this.set(a[i],a[i+1],a[i+2],a[i+3])}
 fromBufferAttribute(a,i){return this.set(a.getX(i),a.getY(i),a.getZ(i),a.getW(i))}
 dot(v){return this.x*v.x+this.y*v.y+this.z*v.z+this.w*v.w}
 multiplyScalar(k){return this.set(this.x*k,this.y*k,this.z*k,this.w*k)}
 add(v){return this.set(this.x+v.x,this.y+v.y,this.z+v.z,this.w+v.w)}
 sub(v){return this.set(this.x-v.x,this.y-v.y,this.z-v.z,this.w-v.w)}
 lerp(v,t){return this.set(lerp(this.x,v.x,t),lerp(this.y,v.y,t),lerp(this.z,v.z,t),lerp(this.w,v.w,t))}
 equals(v){return this.x===v.x&&this.y===v.y&&this.z===v.z&&this.w===v.w}
 applyMatrix4(m){
  const e=m.elements,{x,y,z,w}=this
  return this.set(e[0]*x+e[4]*y+e[8]*z+e[12]*w,e[1]*x+e[5]*y+e[9]*z+e[13]*w,e[2]*x+e[6]*y+e[10]*z+e[14]*w,e[3]*x+e[7]*y+e[11]*z+e[15]*w)
 }
 *[Symbol.iterator](){yield this.x;yield this.y;yield this.z;yield this.w}
}
Vector4.prototype.isVector4=true

export class Spherical{
 constructor(radius=1,phi=0,theta=0){this.set(radius,phi,theta)}
 set(radius,phi,theta){this.radius=radius;this.phi=phi;this.theta=theta;return this}
 setFromVector3(v){const l=v.length();return this.set(l,l?acos(clamp(v.y/l,-1,1)):0,l?atan2(v.x,v.z):0)}
 makeSafe(){this.phi=clamp(this.phi,1e-6,PI-1e-6);return this}
}

// For a Tait–Bryan order i,j,k, parity controls the handedness of the
// middle sine. This keeps the six orders consistent near a pole.
const rotations={XYZ:[0,1,2,1],XZY:[0,2,1,-1],YZX:[1,2,0,1],YXZ:[1,0,2,-1],ZXY:[2,0,1,1],ZYX:[2,1,0,-1]}
function quiet(){}
class Rotation{
 _x=0;_y=0;_z=0;_changed=quiet
 get x(){return this._x} set x(x){this._x=x;this._changed()}
 get y(){return this._y} set y(y){this._y=y;this._changed()}
 get z(){return this._z} set z(z){this._z=z;this._changed()}
 _onChange(fn){this._changed=fn;return this}
}
const angles=[0,0,0]
export class Euler extends Rotation{
 constructor(x=0,y=0,z=0,order='XYZ'){super();this.set(x,y,z,order)}
 get order(){return this._order} set order(x){this._order=x;this._changed()}
 set(x,y,z,order=this._order,notify=true){
  this._x=x;this._y=y;this._z=z;this._order=order;if(notify)this._changed();return this
 }
 clone(){return new Euler().copy(this)}
 copy(v){return this.set(v.x,v.y,v.z,v.order)}
 fromArray(a){return this.set(a[0],a[1],a[2],a[3]??this.order)}
 toArray(a=[],i=0){a[i]=this.x;a[i+1]=this.y;a[i+2]=this.z;a[i+3]=this.order;return a}
 setFromVector3(v,order){return this.set(v.x,v.y,v.z,order)}
 setFromRotationMatrix(m,order=this.order,notify=true){
  const axes=rotations[order],i=axes[0],j=axes[1],k=axes[2],s=axes[3],a=m.elements
  const p=s*a[k*4+i]
  angles[j]=asin(clamp(p,-1,1))
  if(abs(p)<.9999999){
   angles[i]=atan2(-s*a[k*4+j],a[k*4+k])
   angles[k]=atan2(-s*a[j*4+i],a[i*4+i])
  }else if(s>0){
   angles[i]=atan2(a[j*4+k],a[j*4+j]);angles[k]=0
  }else{
   angles[i]=0;angles[k]=atan2(-a[i*4+j],a[j*4+j])
  }
  return this.set(angles[0],angles[1],angles[2],order,notify)
 }
 setFromQuaternion(q,order,notify){return this.setFromRotationMatrix(basis.makeRotationFromQuaternion(q),order,notify)}
 reorder(order){return this.setFromQuaternion(spin.setFromEuler(this),order)}
 equals(v){return this.x===v.x&&this.y===v.y&&this.z===v.z&&this.order===v.order}
}
Euler.prototype.isEuler=true

export class Quaternion extends Rotation{
 constructor(x=0,y=0,z=0,w=1){super();this.set(x,y,z,w)}
 get w(){return this._w} set w(w){this._w=w;this._changed()}
 set(x,y,z,w,notify=true){this._x=x;this._y=y;this._z=z;this._w=w;if(notify)this._changed();return this}
 clone(){return new Quaternion(this._x,this._y,this._z,this._w)}
 copy(q){return this.set(q.x,q.y,q.z,q.w)}
 identity(){return this.set(0,0,0,1)}
 random(){
  const u=Math.random(),a=Math.random()*2*PI,b=Math.random()*2*PI
  return this.set(sqrt(1-u)*sin(a),sqrt(1-u)*cos(a),sqrt(u)*sin(b),sqrt(u)*cos(b))
 }
 equals(q){return this.x===q.x&&this.y===q.y&&this.z===q.z&&this.w===q.w}
 fromArray(a,i=0){return this.set(a[i],a[i+1],a[i+2],a[i+3])}
 toArray(a=[],i=0){a[i]=this.x;a[i+1]=this.y;a[i+2]=this.z;a[i+3]=this.w;return a}
 dot(q){return this.x*q.x+this.y*q.y+this.z*q.z+this.w*q.w}
 lengthSq(){return this.dot(this)}
 length(){return sqrt(this.lengthSq())}
 normalize(){const l=this.length();return l?this.set(this.x/l,this.y/l,this.z/l,this.w/l):this.identity()}
 conjugate(){return this.set(-this.x,-this.y,-this.z,this.w)}
 invert(){return this.conjugate()}
 multiply(q){return this.multiplyQuaternions(this,q)}
 premultiply(q){return this.multiplyQuaternions(q,this)}
 multiplyQuaternions(a,b){
  const i=a.x,j=a.y,k=a.z,s=a.w,x=b.x,y=b.y,z=b.z,w=b.w
  return this.set(i*w+x*s+j*z-k*y,j*w+y*s+k*x-i*z,k*w+z*s+i*y-j*x,s*w-i*x-j*y-k*z)
 }
 setFromAxisAngle(axis,r){const v=sin(.5*r);return this.set(axis.x*v,axis.y*v,axis.z*v,cos(.5*r))}
 setFromEuler(r,notify=true){
  const axes=rotations[r.order],i=axes[0],j=axes[1],k=axes[2],p=axes[3]
  angles[0]=r.x*.5;angles[1]=r.y*.5;angles[2]=r.z*.5
  const u=angles[i],v=angles[j],w=angles[k],a=cos(u),b=cos(v),c=cos(w),d=sin(u),e=sin(v),f=sin(w)
  angles[i]=d*b*c+p*a*e*f
  angles[j]=a*e*c-p*d*b*f
  angles[k]=a*b*f+p*d*e*c
  return this.set(angles[0],angles[1],angles[2],a*b*c-p*d*e*f,notify)
 }
 setFromUnitVectors(a,b){
  const d=1+a.dot(b)
  if(d<1e-14){
   if(abs(a.x)>abs(a.z))this.set(-a.y,a.x,0,0,false)
   else this.set(0,-a.z,a.y,0,false)
  }else this.set(a.y*b.z-a.z*b.y,a.z*b.x-a.x*b.z,a.x*b.y-a.y*b.x,d,false)
  return this.normalize()
 }
 setFromRotationMatrix(m){
  const a=m.elements,t=a[0]+a[5]+a[10]
  if(t>0){const s=2*sqrt(1+t);return this.set((a[6]-a[9])/s,(a[8]-a[2])/s,(a[1]-a[4])/s,s*.25)}
  const i=a[0]>a[5]?(a[0]>a[10]?0:2):(a[5]>a[10]?1:2),j=(i+1)%3,k=(i+2)%3
  const s=2*sqrt(1+a[5*i]-a[5*j]-a[5*k])
  angles[i]=s*.25;angles[j]=(a[i*4+j]+a[j*4+i])/s;angles[k]=(a[i*4+k]+a[k*4+i])/s
  return this.set(angles[0],angles[1],angles[2],(a[j*4+k]-a[k*4+j])/s)
 }
 angleTo(q){return 2*acos(min(1,abs(this.dot(q))))}
 rotateTowards(q,r){const d=this.angleTo(q);return d?this.slerp(q,min(1,r/d)):this}
 slerp(q,t){return this.slerpQuaternions(this,q,t)}
 slerpQuaternions(a,b,t){
  if(t<=0)return this.copy(a)
  if(t>=1)return this.copy(b)
  const d=a.dot(b),k=abs(d),r=k<.999999?acos(k):0
  const p=r?sin((1-t)*r)/sin(r):1-t,f=(d<0?-1:1)*(r?sin(t*r)/sin(r):t)
  this.set(p*a.x+f*b.x,p*a.y+f*b.y,p*a.z+f*b.z,p*a.w+f*b.w,!!r)
  return r?this:this.normalize()
 }
 *[Symbol.iterator](){yield this.x;yield this.y;yield this.z;yield this.w}
}
Quaternion.prototype.isQuaternion=true
const spin=new Quaternion()

class Matrix{
 fromArray(a,i=0){const v=this.elements;for(let j=0;j<v.length;j++)v[j]=a[i+j];return this}
 toArray(a=[],i=0){const v=this.elements;for(let j=0;j<v.length;j++)a[i+j]=v[j];return a}
 multiplyScalar(v){const e=this.elements;for(let j=0;j<e.length;j++)e[j]*=v;return this}
 copy(m){return this.fromArray(m.elements)}
 equals(m){for(let j=0;j<this.elements.length;j++)if(this.elements[j]!==m.elements[j])return false;return true}
 multiply(m){return this.multiplyMatrices(this,m)}
 premultiply(m){return this.multiplyMatrices(m,this)}
}
const temp9=Array(9).fill(0)
export class Matrix3 extends Matrix{
 elements=[1,0,0,0,1,0,0,0,1]
 constructor(...rows){super();if(rows.length)this.set(...rows)}
 set(a,b,c,d,e,f,g,h,i){
  const v=this.elements
  v[0]=a;v[1]=d;v[2]=g;v[3]=b;v[4]=e;v[5]=h;v[6]=c;v[7]=f;v[8]=i;return this
 }
 identity(){return this.set(1,0,0,0,1,0,0,0,1)}
 clone(){return new Matrix3().copy(this)}
 setFromMatrix4(m){const e=m.elements;return this.set(e[0],e[4],e[8],e[1],e[5],e[9],e[2],e[6],e[10])}
 determinant(){const e=this.elements;return e[0]*(e[4]*e[8]-e[7]*e[5])+e[3]*(e[7]*e[2]-e[1]*e[8])+e[6]*(e[1]*e[5]-e[4]*e[2])}
 invert(){
  const m=this.elements,k=this.determinant()
  if(!k){m.fill(0);return this}
  const i=1/k
  return this.set((m[4]*m[8]-m[5]*m[7])*i,(m[6]*m[5]-m[3]*m[8])*i,(m[3]*m[7]-m[4]*m[6])*i,
   (m[2]*m[7]-m[1]*m[8])*i,(m[0]*m[8]-m[2]*m[6])*i,(m[6]*m[1]-m[0]*m[7])*i,
   (m[1]*m[5]-m[2]*m[4])*i,(m[2]*m[3]-m[0]*m[5])*i,(m[0]*m[4]-m[1]*m[3])*i)
 }
 transpose(){const e=this.elements;return this.set(e[0],e[1],e[2],e[3],e[4],e[5],e[6],e[7],e[8])}
 getNormalMatrix(input){
  // Preserve the initial rounding in caller-provided typed arrays.
  if(!Array.isArray(this.elements))return this.setFromMatrix4(input).invert().transpose()
  // The cofactor matrix divided by the determinant is the inverse
  // transpose. Write directly in column order without two temporaries.
  const m=input.elements
  const a=m[0],b=m[4],c=m[8],d=m[1],e=m[5],f=m[9],g=m[2],h=m[6],i=m[10]
  const x=e*i-f*h,y=g*f-d*i,z=d*h-g*e,k=a*x+b*y+c*z
  if(!k){this.elements.fill(0);return this}
  const s=1/k
  const out=this.elements
  out[0]=x*s;out[1]=(c*h-b*i)*s;out[2]=(b*f-e*c)*s
  out[3]=y*s;out[4]=(a*i-g*c)*s;out[5]=(c*d-a*f)*s
  out[6]=z*s;out[7]=(g*b-a*h)*s;out[8]=(a*e-d*b)*s
  return this
 }
 multiplyMatrices(a,b){
  const l=a.elements,r=b.elements
  for(let col=0;col<9;col+=3)for(let y=0;y<3;y++)temp9[col+y]=l[y]*r[col]+l[y+3]*r[col+1]+l[y+6]*r[col+2]
  return this.fromArray(temp9)
 }
 setUvTransform(tx,ty,sx,sy,r,x,y){
  const a=cos(r)*sx,b=sin(r)*sx,c=-sin(r)*sy,d=cos(r)*sy
  return this.set(a,b,tx+x-a*x-b*y,c,d,ty+y-c*x-d*y,0,0,1)
 }
}
Matrix3.prototype.isMatrix3=true


// Matrices are column-major. Keep the CPU view volume symmetric for ray
// tests. Remap clip Z at the graphics boundary, once per vertex.
const xAxis=new Vector3(),yAxis=new Vector3(),zAxis=new Vector3()
const zero=new Vector3(),unit=new Vector3(1,1,1)
const minors=Array(12).fill(0)
function blocks(a){
 const m=minors
 for(let k=0,b=0;k<16;k+=8)for(let i=0;i<3;i++)for(let j=i+1;j<4;j++)m[b++]=a[k+i]*a[k+j+4]-a[k+j]*a[k+i+4]
 return m[0]*m[11]-m[1]*m[10]+m[2]*m[9]+m[3]*m[8]-m[4]*m[7]+m[5]*m[6]
}
export class Matrix4 extends Matrix{
 elements=[1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1]
 constructor(...rows){super();if(rows.length)this.set(...rows)}
 set(a,b,c,d,e,f,g,h,i,j,k,l,m,n,o,p){
  const v=this.elements
  v[0]=a;v[4]=b;v[8]=c;v[12]=d
  v[1]=e;v[5]=f;v[9]=g;v[13]=h
  v[2]=i;v[6]=j;v[10]=k;v[14]=l
  v[3]=m;v[7]=n;v[11]=o;v[15]=p;return this
 }
 identity(){return this.set(1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1)}
 clone(){return new Matrix4().copy(this)}
 setPosition(x,y,z){
  const e=this.elements
  if(typeof x==='number'){e[12]=x;e[13]=y;e[14]=z}
  else {e[12]=x.x;e[13]=x.y;e[14]=x.z}
  return this
 }
 copyPosition(m){const e=m.elements;return this.setPosition(e[12],e[13],e[14])}
 makeBasis(x,y,z){return this.set(x.x,y.x,z.x,0,x.y,y.y,z.y,0,x.z,y.z,z.z,0,0,0,0,1)}
 extractBasis(x,y,z){x.setFromMatrixColumn(this,0);y.setFromMatrixColumn(this,1);z.setFromMatrixColumn(this,2);return this}
 extractRotation(m){
  m.extractBasis(xAxis,yAxis,zAxis)
  return this.makeBasis(xAxis.normalize(),yAxis.normalize(),zAxis.normalize())
 }
 makeTranslation(x,y,z){return this.identity().setPosition(x,y,z)}
 makeScale(x,y,z){return this.set(x,0,0,0,0,y,0,0,0,0,z,0,0,0,0,1)}
 makeRotationX(r){const a=cos(r),b=sin(r);return this.set(1,0,0,0,0,a,-b,0,0,b,a,0,0,0,0,1)}
 makeRotationY(r){const a=cos(r),b=sin(r);return this.set(a,0,b,0,0,1,0,0,-b,0,a,0,0,0,0,1)}
 makeRotationZ(r){const a=cos(r),b=sin(r);return this.set(a,-b,0,0,b,a,0,0,0,0,1,0,0,0,0,1)}
 makeRotationAxis(axis,r){return this.makeRotationFromQuaternion(spin.setFromAxisAngle(axis,r))}
 makeRotationFromEuler(r){return this.makeRotationFromQuaternion(spin.setFromEuler(r))}
 makeRotationFromQuaternion(q){return this.compose(zero,q,unit)}
 compose(p,q,s){
  const x=q.x,y=q.y,z=q.z,w=q.w,a=x+x,b=y+y,c=z+z
  const xy=x*b,xz=x*c,yz=y*c,xx=x*a,yy=y*b,zz=z*c,u=w*a,v=w*b,r=w*c
  const e=this.elements
  e[0]=(1-(yy+zz))*s.x;e[1]=(xy+r)*s.x;e[2]=(xz-v)*s.x;e[3]=0
  e[4]=(xy-r)*s.y;e[5]=(1-(xx+zz))*s.y;e[6]=(yz+u)*s.y;e[7]=0
  e[8]=(xz+v)*s.z;e[9]=(yz-u)*s.z;e[10]=(1-(xx+yy))*s.z;e[11]=0
  e[12]=p.x;e[13]=p.y;e[14]=p.z;e[15]=1;return this
 }
 decompose(p,q,s){
  p.setFromMatrixPosition(this);s.setFromMatrixScale(this)
  if(this.determinant()<0)s.x=-s.x
  const e=decomposition.copy(this).elements
  for(let i=0;i<3;i++){e[i]/=s.x||1;e[i+4]/=s.y||1;e[i+8]/=s.z||1}
  q.setFromRotationMatrix(decomposition)
  return this
 }
 makePerspective(l,r,t,b,n,f){
  const z=f===Infinity?-1:-(f+n)/(f-n),d=f===Infinity?-2*n:-2*f*n/(f-n)
  return this.set(2*n/(r-l),0,(r+l)/(r-l),0,0,2*n/(t-b),(t+b)/(t-b),0,0,0,z,d,0,0,-1,0)
 }
 makeOrthographic(l,r,t,b,n,f){
  return this.set(2/(r-l),0,0,-(r+l)/(r-l),0,2/(t-b),0,-(t+b)/(t-b),0,0,-2/(f-n),-(f+n)/(f-n),0,0,0,1)
 }
 lookAt(from,to,up){
  const z=zAxis.subVectors(from,to).normalize()
  if(!z.lengthSq())z.z=1
  const x=xAxis.crossVectors(up,z)
  if(!x.lengthSq()){
   if(abs(up.z)===1)z.x+=.0001;else z.z+=.0001
   x.crossVectors(up,z.normalize())
  }
  x.normalize()
  const y=yAxis.crossVectors(z,x),e=this.elements
  x.toArray(e,0);y.toArray(e,4);z.toArray(e,8);return this
 }
 determinant(){return blocks(this.elements)}
 invert(){
  const a=this.elements,d=blocks(a),m=minors
  if(!d){a.fill(0);return this}
  return this.set(
   a[5]*m[11]-a[6]*m[10]+a[7]*m[9],-a[4]*m[11]+a[6]*m[8]-a[7]*m[7],a[4]*m[10]-a[5]*m[8]+a[7]*m[6],-a[4]*m[9]+a[5]*m[7]-a[6]*m[6],
   -a[1]*m[11]+a[2]*m[10]-a[3]*m[9],a[0]*m[11]-a[2]*m[8]+a[3]*m[7],-a[0]*m[10]+a[1]*m[8]-a[3]*m[6],a[0]*m[9]-a[1]*m[7]+a[2]*m[6],
   a[13]*m[5]-a[14]*m[4]+a[15]*m[3],-a[12]*m[5]+a[14]*m[2]-a[15]*m[1],a[12]*m[4]-a[13]*m[2]+a[15]*m[0],-a[12]*m[3]+a[13]*m[1]-a[14]*m[0],
   -a[9]*m[5]+a[10]*m[4]-a[11]*m[3],a[8]*m[5]-a[10]*m[2]+a[11]*m[1],-a[8]*m[4]+a[9]*m[2]-a[11]*m[0],a[8]*m[3]-a[9]*m[1]+a[10]*m[0]
  ).multiplyScalar(1/d)
 }
 transpose(){const e=this.elements;for(let i=0;i<4;i++)for(let j=0;j<i;j++){const a=i+4*j,b=j+4*i,c=e[a];e[a]=e[b];e[b]=c}return this}
 scale(s){const e=this.elements;for(let i=0;i<4;i++){e[i]*=s.x;e[i+4]*=s.y;e[i+8]*=s.z}return this}
 getMaxScaleOnAxis(){const e=this.elements;return sqrt(max(e[0]**2+e[1]**2+e[2]**2,e[4]**2+e[5]**2+e[6]**2,e[8]**2+e[9]**2+e[10]**2))}
 multiplyMatrices(a,b){
  const l=a.elements,r=b.elements,v=this.elements
  const a0=l[0],a1=l[1],a2=l[2],a3=l[3],a4=l[4],a5=l[5],a6=l[6],a7=l[7]
  const a8=l[8],a9=l[9],a10=l[10],a11=l[11],a12=l[12],a13=l[13],a14=l[14],a15=l[15]
  for(let j=0;j<16;j+=4){
   const x=r[j],y=r[j+1],z=r[j+2],w=r[j+3]
   v[j]=a0*x+a4*y+a8*z+a12*w;v[j+1]=a1*x+a5*y+a9*z+a13*w
   v[j+2]=a2*x+a6*y+a10*z+a14*w;v[j+3]=a3*x+a7*y+a11*z+a15*w
  }
  return this
 }
}
Matrix4.prototype.isMatrix4=true
const basis=new Matrix4(),decomposition=new Matrix4()

export const SRGBColorSpace='srgb',LinearSRGBColorSpace='srgb-linear',NoColorSpace=''
// Match the existing asset pipeline's ten-decimal colour calibration.
const toLinear=n=>n<=.04045?n*.0773993808:(n*.9478672986+.0521327014)**2.4
const toSrgb=n=>n<=.0031308?n*12.92:1.055*n**(1/2.4)-.055
const colors={white:0xffffff,black:0,red:0xff0000,green:0x008000,blue:0xff,orange:0xffa500,grey:0x808080,gray:0x808080,yellow:0xffff00}
function channel(v){return Math.round(clamp(toSrgb(v),0,1)*255)}
export class Color{
 constructor(...args){this.r=1;this.g=1;this.b=1;if(args.length)this.set(...args)}
 set(a,b,c){
  if(b!==undefined)return this.setRGB(a,b,c)
  if(a?.isColor)return this.copy(a)
  if(typeof a==='string')return this.setStyle(a)
  if(typeof a==='number')return this.setHex(a)
  return this
 }
 setStyle(s){
  if(s[0]==='#')return this.setHex(parseInt(s.length===4?s.slice(1).replace(/./g,c=>c+c):s.slice(1),16))
  const parts=s.match(/[\d.]+/g)
  if(parts?.length>=3)return this.setRGB(+parts[0]/255,+parts[1]/255,+parts[2]/255,SRGBColorSpace)
  return this.setHex(colors[s.toLowerCase()]??0xffffff)
 }
 setHex(h,space=SRGBColorSpace){return this.setRGB(((h>>16)&255)/255,((h>>8)&255)/255,(h&255)/255,space)}
 setRGB(r,g,b,space){this.r=r;this.g=g;this.b=b;return space===SRGBColorSpace?this.convertSRGBToLinear():this}
 setScalar(n){return this.setRGB(n,n,n)}
 setHSL(h,s,l,space){
  s=clamp(s,0,1);l=clamp(l,0,1)
  const a=min(l,1-l)*s
  function c(i){const n=MathUtils.euclideanModulo(i+12*h,12);return l-a*max(-1,min(n-3,9-n,1))}
  return this.setRGB(c(0),c(8),c(4),space)
 }
 getHSL(out){
  const {r,g,b}=this,hi=max(r,g,b),lo=min(r,g,b),d=hi-lo,l=.5*(hi+lo)
  out.l=l;out.s=d?d/(1-abs(2*l-1)):0
  out.h=d?MathUtils.euclideanModulo((hi===r?(g-b)/d:hi===g?(b-r)/d+2:(r-g)/d+4)/6,1):0;return out
 }
 offsetHSL(h,s,l){const v=this.getHSL({});return this.setHSL(v.h+h,v.s+s,v.l+l)}
 getHex(space=SRGBColorSpace){
  const op=space===SRGBColorSpace?channel:v=>Math.round(clamp(v,0,1)*255)
  return op(this.r)*65536+op(this.g)*256+op(this.b)
 }
 getHexString(space){return this.getHex(space).toString(16).padStart(6,'0')}
 getStyle(){return 'rgb('+channel(this.r)+','+channel(this.g)+','+channel(this.b)+')'}
 convertSRGBToLinear(){return this.setRGB(toLinear(this.r),toLinear(this.g),toLinear(this.b))}
 convertLinearToSRGB(){return this.setRGB(toSrgb(this.r),toSrgb(this.g),toSrgb(this.b))}
 clone(){return new Color(this.r,this.g,this.b)}
 copy(v){return this.setRGB(v.r,v.g,v.b)}
 add(c){return this.setRGB(this.r+c.r,this.g+c.g,this.b+c.b)}
 addScalar(k){return this.setRGB(this.r+k,this.g+k,this.b+k)}
 multiply(c){return this.setRGB(this.r*c.r,this.g*c.g,this.b*c.b)}
 multiplyScalar(s){return this.setRGB(this.r*s,this.g*s,this.b*s)}
 lerp(v,t){return this.lerpColors(this,v,t)}
 lerpColors(a,b,t){return this.setRGB(lerp(a.r,b.r,t),lerp(a.g,b.g,t),lerp(a.b,b.b,t))}
 equals(v){return this.r===v.r&&this.g===v.g&&this.b===v.b}
 fromArray(a,i=0){return this.setRGB(a[i],a[i+1],a[i+2])}
 fromBufferAttribute(a,i){return this.setRGB(a.getX(i),a.getY(i),a.getZ(i))}
 toArray(a=[],i=0){a[i]=this.r;a[i+1]=this.g;a[i+2]=this.b;return a}
 *[Symbol.iterator](){yield this.r;yield this.g;yield this.b}
}
Color.prototype.isColor=true
