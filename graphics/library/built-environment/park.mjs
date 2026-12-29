import * as T from 'three'

const sides=[-1,1]

const bone=0xe3d6bd,bronze=0x564c47,rubber=0x302e32,steel=0x928c80,glass=0x344c55

function hipRoof(){
  const geometry=new T.BufferGeometry()
  const a=[-.5,0,-.5],b=[.5,0,-.5],c=[.5,0,.5],d=[-.5,0,.5]
  const e=[-.26,1,0],f=[.26,1,0]
  const vertices=[a,e,f,a,f,b,b,f,c,c,f,e,c,e,d,d,e,a,a,b,c,a,c,d]
  geometry.setAttribute('position',new T.Float32BufferAttribute(vertices.flat(),3))
  geometry.computeVertexNormals()
  geometry.name='Hipped roof'
  return geometry
}

function mechanical({box,trim},u,y,v,size){
  box(u,y+.085,v,size+.3,.17,size*.8+.33,bronze)
  box(u,y+.51,v,size,.7,size*.8,0xaaa696)
  trim(u,y+.88,v,size+.08,.07,size*.81,0xc4bead)
  for(let i=0;i<4;i++)trim(u,y+.297+i*.132,v-size*.4-.013,size*.76,.067,.028,0x574f47)
}

function neighbourhoodPark(lot,kit,palette){
  const {box,trim,wedge,agave,sign}=kit
  const {width,depth,pavilion:v,seed}=lot
  // A broad street end opens onto a narrowing common. The diagonal edges
  // are geometric, leaving graded corners for the native plant beds.
  wedge(0,-.012,depth*.5,width-.58,.1,depth-.65,0x898b53)
  for(const s of sides){
    const u=(s*.5+.125)*(width-.58)*.5
    const dx=(.125-s*.5)*(width-.58)
    const length=Math.hypot(depth-.65,dx)
    trim(u,.002,depth*.5,.355,.028,length,bone,0,0,Math.atan2(dx,depth-.65))
    for(let i=0;i<5;i++){
      const t=.2+i*.117
      const x=(s*.5+(.125-s*.5)*t)*(width-.58)
      agave(x+s*1.43,-.021,t*depth,.84,.81,.84,0xe1c9ad,0,0,(i+seed)%6)
    }
  }
  box(0,3.365,v,6.04,.15,4.58,palette.accent)
  for(let i=-3;i<=3;i++)trim(i*.89,3.485,v,.686,.106,4.69,0xc8b38b)
  box(0,2.935,v-2.225,5.1,.82,.144,bronze)
  sign(0,2.935,v-2.303,4.9,.684,0x263f36)
}

export { hipRoof, mechanical, neighbourhoodPark }
