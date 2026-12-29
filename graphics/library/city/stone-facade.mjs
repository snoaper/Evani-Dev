import * as T from 'three'

// A street-facing arcade with Ionic columns and sash windows. Dimensions in
// metres, front facing +Z. Local geometry is shared across repeated bays.
export function stoneFacade(bays=3, storeys=2) {
  if (![bays,storeys].every(n=>Number.isInteger(n)&&n>=1&&n<=64))
    throw RangeError('Use 1 to 64 bays and upper storeys')
  const root=new T.Group(), unit=new T.BoxGeometry(), paints=new Map()
  const stone=0xccbfa9, portland=0xf1dfbf, ashlar=0xb8a894, reveal=0x756859
  const frame=0xe0d4bc, steel=0x353c3e, glass=0x254058, bronze=0x526755, gold=0xe4be67
  function part(parent,g,color,x,y,z,w=1,h=1,d=1,angle=0){
    if(!paints.has(color))paints.set(color,new T.MeshStandardMaterial({
      color,roughness:color===glass?.16:.73,metalness:[steel,bronze,gold].includes(color)?.58:0
    }))
    const p=new T.Mesh(g,paints.get(color))
    p.position.set(x,y,z);p.scale.set(w,h,d);p.rotation.z=angle
    p.castShadow=true;p.receiveShadow=true
    parent.add(p)
    return p
  }
  const box=(parent,...args)=>part(parent,unit,...args)
  function sash(){
    const group=new T.Group(), b=(...args)=>box(group,...args)
    b(reveal,0,0,.027,2.38,4.31,.28)
    b(glass,0,.036,.188,2.115,3.98,.076)
    b(portland,0,-2.116,.24,2.63,.197,.585)
    b(ashlar,0,2.156,.116,2.536,.281,.393)
    for(const x of [-1,1]) {
      b(frame,1.076*x,0,.243,.132,4.128,.162)
      b(frame,.513*x,.027,.244,.034,3.96,.053)
      b(portland,1.206*x,0,.172,.143,4.33,.278)
      b(stone,.918*x,-2.353,.197,.376,.283,.33)
    }
    for(const y of [-1.94,.104,2.0])b(frame,0,y,.264,2.091,.084,.144)
    for(const y of [-1.231,-.593,.749,1.341])b(frame,0,y,.246,2.039,.042,.076)
    b(frame,0,.017,.244,.056,3.923,.093)
    b(portland,0,2.327,.221,2.816,.113,.591)
    return group
  }
  function arch(){
    const group=new T.Group(), b=(...args)=>box(group,...args)
    const shape=new T.Shape()
    shape.moveTo(-1.53,0);shape.lineTo(1.53,0);shape.lineTo(1.53,4.21)
    shape.absarc(0,4.21,1.53,0,Math.PI,false);shape.closePath()
    part(group,new T.ExtrudeGeometry(shape,{depth:.08,bevelEnabled:false}),glass,0,0,.106)
    for(let j=0;j<13;j++){
      const a=(j+.5)*Math.PI/13
      b(j===6?portland:stone,1.723*Math.cos(a),4.219+1.723*Math.sin(a),.219,j===6?.663:.467,.411,j===6?.761:.452,Math.PI/2+a)
    }
    for(let i=1;i<8;i++){
      const a=i*Math.PI/8
      b(steel,.745*Math.cos(a),4.21+.745*Math.sin(a),.217,1.49,.049,.05,a)
    }
    for(let i=-2;i<=2;i++)b(steel,i*.716,2.093,.218,.088,4.172,.104)
    for(const y of [.191,2.851,4.177])b(steel,0,y,.226,2.994,.121,.133)
    for(const x of [-1.716,1.716]){
      b(stone,x,2.078,.172,.402,4.157,.454)
      b(portland,x,4.059,.279,.623,.262,.67)
      b(ashlar,x,.236,.258,.567,.449,.62)
    }
    b(bronze,0,3.45,.342,2.87,.867,.173)
    for(const side of [-1,1])b(gold,side*.117,1.42,.361,.056,.524,.071)
    return group
  }
  const profile=[[0,1.061],[.231,1.061],[.361,.929],[.52,.962],[.684,.772],[.804,.834],[.918,.743],[7.948,.654],[8.46,.601],[8.591,.817],[8.67,.85],[8.921,.832],[9.473,.934]]
  const shaft=new T.LatheGeometry(profile.map(([y,r])=>new T.Vector2(r,y)),20)
  const pitch=5.6, width=bays*pitch+1.8, height=7.1+storeys*5.55
  box(root,stone,0,height/2,-.4,width,height,.8)
  for(let i=0;i<=bays;i++){
    const x=(i-bays/2)*pitch
    part(root,shaft,portland,x,.25,.74,.67,.65,.67)
    box(root,ashlar,x,.14,.74,1.49,.28,1.49)
    box(root,portland,x,6.5,.74,1.49,.32,1.49)
  }
  box(root,ashlar,0,6.86,.44,width,.4,2.12)
  const doorway=arch(), window=sash()
  for(let i=0;i<bays;i++){
    const x=(i-(bays-1)/2)*pitch
    const a=doorway.clone();a.position.x=x;root.add(a)
    for(let j=0;j<storeys;j++){
      const w=window.clone();w.position.set(x,9.9+j*5.55,0);root.add(w)
    }
  }
  box(root,portland,0,height,.05,width+.48,.39,1.61)
  return root
}
