import * as T from 'three'

// A torn corner of paper for one stretch of gutter. The leaves around it are
// the 'litter' shape in trees/clipped.js, at the same places along the kerb.
export function paperCorner(){
 const a=[-.26,.005,-.09],b=[-.119,.014,-.153],c=[-.064,.011,.035],d=[-.21,.018,.088],p=[],col=[],tone=new T.Color(0xc3b7a4)
 for(const [corners,shade] of [[[a,b,d],.93],[[b,c,d],.71]])for(const q of corners){p.push(...q);col.push(tone.r*shade,tone.g*shade,tone.b*shade)}
 const g=new T.BufferGeometry()
 g.setAttribute('position',new T.Float32BufferAttribute(p,3))
 g.setAttribute('color',new T.Float32BufferAttribute(col,3))
 // Small curled edges never turn black when seen from a high camera.
 g.setAttribute('normal',new T.Float32BufferAttribute(p.map((_,i)=>i%3===1?1:0),3))
 return g
}
