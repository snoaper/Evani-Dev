const {PI,sin,cos,round,abs,min,max}=Math

const sides=[-1,1]

function showcase({trim},u,v,b,index,colour,ink){
  const bronze=0x675446
  for(const s of sides)trim(u+s*b*.473,1.525,v-.162,.091,2.34,.34,bronze)
  trim(u,2.192,v-.103,b,.082,.119,0xe0d4bc)
  trim(u,.357,v-.169,b+.134,.134,.411,0xccbfa9)
  if(index%3===2){
    trim(u,1.529,v-.116,.076,2.193,.114,bronze)
    return
  }
  const x=u+b*(index%2?.101:-.086),paper=min(1.126,b*.524)
  trim(x,1.361,v-.125,paper+.145,1.511,.083,ink)
  trim(x,1.361,v-.174,paper,1.389,.022,0xf1dfbf)
  // Screen-printed diagonals with a cropped abstract sun and a caption.
  trim(x,1.48,v-.204,paper*.581,paper*.581,.025,colour,index%2?.334:-.338)
  trim(x-.103,1.437,v-.225,paper*.334,paper*.334,.018,ink,.785)
  for(const s of sides)trim(x,.894+s*.062,v-.207,paper*(s>0?.73:.488),.042,.022,bronze)
}

export { showcase }
