const {PI,abs,sin,cos,max,min,round}=Math

function crown({lit,close},x,y,z,w,h,d,n){
  const palette=[0x385c43,0x416849,0x53734b,0x66884b,0x799154,0x8fa857,0xa2ad62]
  const count=8,rim=[],upper=[]
  for(let i=0;i<count;i++){
    const a=i*PI*2/count+n*.17,r=1+.11*sin(i*2.729+n)
    rim.push([x+w*r*cos(a),y+h*sin(a*3+n)*.23,z+d*r*sin(a)])
    upper.push([x+w*cos(a+.28)*.68,y+h*(.71+.09*cos(a*2+n)),z+d*sin(a+.28)*.75])
  }
  for(let i=0;i<count;i++){
    const j=(i+1)%count,a=rim[i],b=rim[j],u=upper[i],v=upper[j]
    lit.face([a,b,[x,y-h*.78,z]],palette[(i+n)%2])
    lit.face([a,u,v,b],palette[1+(i*3+n)%4])
    lit.face([u,[x-.08,y+h,z],v],palette[4+(i+n)%3])
    const t=sin(i*1.7+n)
    const p=[a[0]+.18*t,a[1]-.34,a[2]-.096]
    close.face([a,p,[(a[0]+b[0])*.5,(a[1]+b[1])*.5-.08,(a[2]+b[2])*.5]],palette[(i+n)%4])
    close.face([u,[u[0]-.167,t*.21+u[1]+.177,u[2]+.133],v],palette[3+(i+n)%4])
  }
}

export { crown }
