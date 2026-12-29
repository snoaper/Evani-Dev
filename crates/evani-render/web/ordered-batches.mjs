// A moving eye can reveal one new instance in a large ordered batch.
// Keep unaffected sections reusable even when that insertion shifts every
// following entry. Section boundaries are based on the source instance
// number. Each complete run still issues exactly the same draw as before.
function matches(part,src,first,end){
 if(!part||part.length!==end-first)return false
 const a=part.commands
 for(let i=first,j=0;i<end;i++,j++)if(a[j]!==src[i])return false
 return true
}

function record(part,src,first,end,make,divisor){
 const enc=make()
 const length=end-first
 if(!part.commands||part.commands.length<length)part.commands=new Uint32Array(length)
 part.length=length;part.calls=part.triangles=0
 for(let i=first;i<end;){
  const start=src[i],count=src[i+1],id=src[i+2]
  let n=1
  for(i+=3;i<end&&src[i]===start&&src[i+1]===count&&src[i+2]===id+n;i+=3)n++
  if(count){
   enc.drawIndexed(count,n,start/divisor,0,id)
   part.calls++;part.triangles+=n*count/3
  }
 }
 part.commands.set(src.subarray(first,end))
 part.bundle=enc.finish()
}

export function orderedBatches(item,make,width,divisor,reset){
 const state=reset?{parts:new Map(),active:[]}:item.bundle
 const batch=item.batch,src=batch.commands,end=batch.length*3
 state.active.length=0
 for(let first=0;first<end;){
  const key=Math.floor(src[first+2]/width),limit=(key+1)*width
  let next=first+3
  while(next<end){
   if(src[next+2]>=limit&&(src[next]!==src[next-3]||src[next+1]!==src[next-2]||src[next+2]!==src[next-1]+1))break
   next+=3
  }
  let part=state.parts.get(key)
  if(!matches(part,src,first,next)){
   if(!part){part={};state.parts.set(key,part)}
   record(part,src,first,next,make,divisor)
  }
  batch.calls+=part.calls;batch.triangles+=part.triangles
  state.active.push(part.bundle)
  first=next
 }
 return state
}
