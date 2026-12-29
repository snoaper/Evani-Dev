function landscape(l,x,z,w,i,{light,ridge}){
  const u=x-w/2
  l.rect(x,2.374,z,w,2.56,light,[1.05,1.16,.39,.28])
  for(let j=0;j<3;j++){
    const at=k=>{
      const t=i+k/12
      return 2.96-j*.517+.197*Math.sin(6.46*t+j)+.165*Math.cos(13.9*t-2*j)+.081*Math.sin(33*t)
    }
    const d=z-Math.sign(z)*(.004+j*.003)
    for(let k=0;k<12;k++){
      const left=u+w*k/12,right=u+w*(k+1)/12
      l.quad([left,1.094,d],[right,1.094,d],[right,at(k+1),d],[left,at(k),d],ridge[j],[.54,.54,.99,1])
    }
  }
}

export { landscape }
