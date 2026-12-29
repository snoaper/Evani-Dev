// A skin over a function of two parameters. Its normals come from the function
// itself, so every swelling, ridge and groove is lit as what it is.
export function skin(k,colour,cols,rows,at,flip=false){
 const e=.002,side=flip?-1:1
 k.patch(colour,cols,rows,(u,v)=>{
   const p=at(u,v),w=Math.min(1-e,Math.max(e,v))
   const a=at(u+e,w),b=at(u-e,w),c=at(u,w+e),d=at(u,w-e)
   const ax=a[0]-b[0],ay=a[1]-b[1],az=a[2]-b[2],bx=c[0]-d[0],by=c[1]-d[1],bz=c[2]-d[2]
   return [p[0],p[1],p[2],side*(ay*bz-az*by)||1e-9,side*(az*bx-ax*bz),side*(ax*by-ay*bx)]
 },flip)
}
