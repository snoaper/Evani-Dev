const {PI,sin,cos,asin,ceil}=Math

const tau=PI*2,rad=PI/180

const ceramic=0xede9d8,ash=0xbdbdb4,limestone=0xd2b18b,clay=0xa76648,umber=0x794833

const gold=0xefaf52,saffron=0xffb060,red=0xf3442e,opal=0xffd4a1,ice=0x96d9d9

function ring(batch,point,r,h,R,H,n,tint){
  for(let i=0;i<n;i++){
    const a=i*tau/n,b=(i+1)*tau/n
    const dye=typeof tint==='function'?tint(i):tint
    if(R===0)batch.face([point(r,a,h),point(r,b,h),point(0,0,H)],dye)
    else batch.face([point(r,a,h),point(r,b,h),point(R,b,H),point(R,a,H)],dye)
  }
}

function meridian(b,x,y,z,r){
  const pt=(a,R,offset=0)=>[x+r*R*cos(a),y+r*R*sin(a),z+offset]
  for(let i=0;i<16;i++){
    const a=i*PI/8,beta=(i+1)*PI/8
    b.face([pt(a,1),pt(beta,1),pt(beta,.92),pt(a,.92)],gold)
  }
  for(let i=0;i<4;i++){
    const a=i*PI/2+.32
    b.face([pt(a-PI/4,.244,.009),pt(a,i%2?1.24:.74,.009),pt(a+PI/4,.244,.009),pt(a+PI,.17,.009)],ceramic)
  }
}

export { ring, meridian }
