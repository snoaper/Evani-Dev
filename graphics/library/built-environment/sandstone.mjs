const {abs,cos,sin,max,min,PI,pow}=Math

const ramp=(a,b,x)=>{const t=max(0,min(1,(x-a)/(b-a)));return t*t*(3-2*t)}

function stain(rock,variant){
  const [a,b,c]=variant
  for(let i=0;i<rock.xyz.length;i+=3){
    const x=rock.xyz[i],y=rock.xyz[i+1],z=rock.xyz[i+2]
    const dip=y+.19*(z+340)+.048*(x+3140)+2.5*sin(x*.031+z*.011)
    const broad=.5+.5*sin(dip*.108+.96*sin(x*.014-z*.021))
    const washed=.76*ramp(.48,.96,broad)
    const seam=.63*ramp(.79,1,cos(dip*.43+.42*sin(z*.061)))*(.41+.59*broad)
    const light=min(1.45,rock.rgb[i]*1.96)
    const colour=(r,s,t)=>light*((r+washed*(s-r))*(1-seam)+t*seam)
    rock.rgb[i]=colour(a.r,b.r,c.r)
    rock.rgb[i+1]=colour(a.g,b.g,c.g)
    rock.rgb[i+2]=colour(a.b,b.b,c.b)
  }
}

function calicoArch(rock,fields){
  const steps=148,corner=9
  rock.grid(steps,corner*4,(i,j)=>{
    const u=-83+i*177/steps,q=(j%corner)/corner,side=Math.floor(j/corner)
    const s=[2*q-1,1,1-2*q,-1][side],t=[0,q,1,1-q][side]
    const lip=abs((u-2)/34)
    const erosion=fields(.073*u+.4*s,1.73*s)
    const roof=32*pow(max(0,1-lip**1.8),.49)-2
    const heel=ramp(-83,-49,u)*(1-ramp(54,94,u))
    const crown=57+11*sin(.077*u-1.5)+6*cos(.117*u+.86)-.16*u
    const ridge=crown+7.4*fields(u*.071,s*.5)+.8*sin(1.62*u)-6.4*s**4
    const height=roof+ramp(-1,8,roof)*(2.8*erosion+2.9*s**4)
    const shelf=height+(max(height+5,ridge)-height)*t
    const h=-4+heel*(shelf+4)+.24*sin(t*PI*2)
    const dip=h+.19*u
    const notch=ramp(.49,1,sin(.28*dip+.63*sin(u*.25)))
    const joint=fields(.089*u+.33*s,h*.12+s)
    const span=9+9.4*ramp(19,42,abs(u))+2.2*cos(.09*u)
    const width=span*(.92+.31*(1-ramp(-1,15,h))-.23*t**4)+2.4*joint-1.54*notch
    const x=-3140+s*width+.11*h+4.9*sin(.041*u)+1.8*erosion
    const z=-340+u+1.2*joint+.021*h
    const ao=(.43+.57*ramp(-2,8,h))*(.57+.43*ramp(.01,.27,t))
    rock.point(x,h,z,ao*(.92+.35*joint-.17*notch+.19*erosion),.3)
  },{reverse:true})
}

export { stain, calicoArch }
