export const SIDE=768,WIDE=256,TALL=48,ACROSS=3,TILES=42,PALETTE_ROW=672,RISE=.1875
const FINE=6
export function patternTile(fields,length){
  const out=new Uint8Array(WIDE*TALL*4),cover=new Float32Array(WIDE*TALL*4),scale=.1*WIDE/length
  // Where the edges of each tone cross the fine lines of the tile.
  const cuts=Array.from({length:4*TALL*FINE},()=>[])
  for(const f of fields??[]){
    const p=f.split(' ').map(Number),first=(p[0]-1)*TALL*FINE
    for(let i=1,j=p.length-2;i<p.length;j=i,i+=2){
      const x=p[i]*scale+WIDE/2,z=p[i+1]*scale,dx=p[j]*scale+WIDE/2-x,dz=p[j+1]*scale-z
      if(!dz)continue
      const low=Math.max(0,Math.ceil(Math.min(z,z+dz)*FINE-.5)),high=Math.min(TALL*FINE-1,Math.ceil(Math.max(z,z+dz)*FINE-.5)-1)
      for(let n=low;n<=high;n++)cuts[first+n].push(x+((n+.5)/FINE-z)/dz*dx)
    }
  }
  cuts.forEach((row,n)=>{
    if(!row.length)return
    row.sort((a,b)=>a-b)
    const tone=Math.floor(n/(TALL*FINE)),at=Math.floor(n%(TALL*FINE)/FINE)*WIDE
    for(let k=0;k+1<row.length;k+=2){
      const from=Math.max(0,row[k]),to=Math.min(WIDE,row[k+1])
      for(let x=Math.floor(from);x<to;x++)cover[(at+x)*4+tone]+=(Math.min(to,x+1)-Math.max(from,x))/FINE
    }
  })
  for(let n=0;n<cover.length;n++)out[n]=Math.round(255*Math.min(1,cover[n]))
  return out
}
