import * as T from 'three'

// Seeded leaf litter or verge grass. Use a double-sided vertex-colour material.
export function fallenLeaves(seed, grass=false) {
  if(!Number.isInteger(seed))throw TypeError('Pass an integer seed')
  const next=()=>((seed=(Math.imul(seed,1664525)+1013904223)>>>0)/4294967296)
  const p=[],col=[],tone=new T.Color()
  const colors=[0x704126,0xb3904e,0x806131,0x615539,0x423a2b,0x775946,0xb96736,0x6a6d3d]
  function triangle(a,b,c,shade){
    p.push(...a,...b,...c)
    for(let j=0;j<3;j++)col.push(tone.r*shade,tone.g*shade,tone.b*shade)
  }
  for(let i=0;i<(grass?42:16);i++){
    const a=next()*6.283,c=Math.cos(a),s=Math.sin(a)
    const R=.18+.94*Math.sqrt(next()),u=next()*6.283
    const x=grass?Math.cos(u)*R:(next()-.5)*1.69
    const z=grass?Math.sin(u)*R:(next()-.5)*(.31+next()*.39)
    const at=(d,h,q)=>[x+c*d-s*q,h,z+s*d+c*q]
    if(grass&&i%3!==1){
      const height=.053+.16*next()
      for(let j=0;j<3;j++){
        const width=.009+next()*.009,offset=.032*(j-1)
        tone.set(j===2?0x77703d:0x5c672e)
        triangle(at(-width,0,offset),at(width,0,offset),at((j-1.6)*.071,height*(.46+.47*next()),offset-.038),.71+next()*.51)
      }
    }else{
      const r=.034+.063*next()
      tone.set(colors[Math.floor(next()*colors.length)])
      const base=at(-r,.004,0),tip=at(r,.014,0),ridge=at(0,.026,0)
      for(const sign of [-1,1]){
        const wing=at(-r*.21,.016,sign*r*.64)
        triangle(base,ridge,wing,.64+.23*next());triangle(tip,wing,ridge,1.)
      }
    }
  }
  const g=new T.BufferGeometry()
  g.setAttribute('position',new T.Float32BufferAttribute(p,3))
  g.setAttribute('color',new T.Float32BufferAttribute(col,3))
  const normals=new Float32Array(p.length)
  for(let i=1;i<p.length;i+=3)normals[i]=1
  g.setAttribute('normal',new T.BufferAttribute(normals,3))
  return g
}
