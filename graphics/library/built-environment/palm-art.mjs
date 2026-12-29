function varyCrowns(grove){
  const rows=new Map()
  for(const p of grove){
    if(!rows.has(p.x))rows.set(p.x,[])
    rows.get(p.x).push(p)
  }
  for(const row of rows.values()){
    row.sort((a,b)=>a.z-b.z)
    for(let i=0;i<row.length;i++){
      const p=row[i]
      if(p.height<12.4||Math.abs(p.z)<120)continue
      const before=p.z-row[i-1]?.z<24?row[i-1].form:-1
      const after=row[i+1]?.z-p.z<24?row[i+1].form:-1
      if(p.form!==before&&p.form!==after)continue
      const habit=(p.form+(p.angle>1.6?2:1))%3
      p.form=habit!==before&&habit!==after?habit:3-p.form-habit
    }
  }
}

export { varyCrowns }
