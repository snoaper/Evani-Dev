import * as T from 'three'
const V=T.Vector3,{sin,cos,min,max,exp,PI}=Math
// The Chinook uses non-indexed, coloured triangle soup. Clip the few
// triangles that cross the break and retain the original paint and normals
// on both sections. A centroid split would leave long sheets joining them.
export function sever(source,side){
 const p=source.attributes.position,vertices=[],edges=[]
 for(let i=0;i<p.count;i+=3){
   const start=vertices.length
   for(let j=0;j<3;j++){
     const a=i+j,b=i+(j+1)%3,u=p.getZ(a)*side,v=p.getZ(b)*side
     if(u>=0)vertices.push(a)
     if(u*v<0){
       vertices.push(~edges.length)
       edges.push([a,b,u/(u-v)])
     }
   }
   if(vertices.length-start<3)vertices.length=start
   if(vertices.length-start===4){
     const d=vertices.pop()
     vertices.push(vertices[start],vertices[start+2],d)
   }
 }
 const g=new T.BufferGeometry()
 for(const key of ['position','normal','color']){
   const values=source.attributes[key].array,out=new Float32Array(vertices.length*3)
   for(let i=0;i<vertices.length;i++){
     const row=vertices[i],k=i*3
     if(row>=0){
       out[k]=values[row*3];out[k+1]=values[row*3+1];out[k+2]=values[row*3+2]
     }else{
       const [a,b,t]=edges[~row]
       for(let j=0;j<3;j++)out[k+j]=values[a*3+j]*(1-t)+values[b*3+j]*t
     }
   }
   g.setAttribute(key,new T.BufferAttribute(out,3))
 }
 const color=g.attributes.color,pos=g.attributes.position
 for(let i=0;i<pos.count;i++){
   const heat=min(1,.131+.45*Math.abs(pos.getZ(i))+.06*sin(pos.getX(i)*8+pos.getY(i)*5))
   if(heat<1)color.setXYZ(i,color.getX(i)*heat,color.getY(i)*heat*.91,color.getZ(i)*heat*.78)
 }
 return g
}
