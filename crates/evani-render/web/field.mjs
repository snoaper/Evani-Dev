import {BufferGeometry,BufferAttribute} from './buffers.mjs'

// A surface net for an offline, closed scalar field. Each mixed cell gets
// a vertex at its average edge crossing. Its incident quads share the
// identical index, including at the join between neighbouring slices.
export function surfaceNet(samples,n,level=0){
 if(!Number.isInteger(n)||n<2||samples.length!==n*n*n)throw RangeError('Expected a cubic scalar lattice')
 const strides=[1,n,n*n],offsets=[0,1,n,n+1,n*n,n*n+1,n*n+n,n*n+n+1]
 const cells=new Int32Array(samples.length).fill(-1),positions=[],indices=[]
 for(let z=0;z<n-1;z++)for(let y=0;y<n-1;y++)for(let x=0;x<n-1;x++){
  const first=x+n*(y+n*z)
  let mask=0
  for(let i=0;i<8;i++)if(samples[first+offsets[i]]>=level)mask|=1<<i
  if(mask===0||mask===255)continue
  let sx=0,sy=0,sz=0,edges=0
  for(let axis=0;axis<3;axis++)for(let i=0;i<8;i++){
   const h=1<<axis
   if((i&h)||!(((mask>>i)^(mask>>(i+h)))&1))continue
   const v=samples[first+offsets[i]],b=samples[first+offsets[i+h]]
   const t=(level-v)/(b-v)
   sx+=axis===0?t:i&1;sy+=axis===1?t:(i>>1)&1;sz+=axis===2?t:i>>2
   edges++
  }
  const id=cells[first]=positions.length/3
  positions.push(2*(x+sx/edges)/n-1,2*(y+sy/edges)/n-1,2*(z+sz/edges)/n-1)
  for(let axis=0;axis<3;axis++){
   if(!((mask^(mask>>(1<<axis)))&1))continue
   if((axis!==0&&!x)||(axis!==1&&!y)||(axis!==2&&!z))continue
   const a=strides[(axis+1)%3],b=strides[(axis+2)%3]
   const u=cells[first-a],v=cells[first-a-b],w=cells[first-b]
   if(u<0||v<0||w<0)continue
   if(mask&1)indices.push(id,u,v,id,v,w);else indices.push(id,w,v,id,v,u)
  }
 }
 const g=new BufferGeometry()
 g.setAttribute('position',new BufferAttribute(new Float32Array(positions),3))
 g.setIndex(indices);g.computeVertexNormals()
 return g
}
